//! servoを動かす・休ませる・止める判断。firmwareの出力の口（[`ServoPort`]）を1つ所有する。
//!
//! | 終わり方 | その後 |
//! |---|---|
//! | 列の終わり、時間の上限 | 休み（[`RunLimits::min_rest_ms`]）が過ぎれば、次の動きを受ける |
//! | [`Drive::stop`]（通信断、sessionの置き換え）、`tick`の失敗、`stop`の失敗、再開の失敗 | ESP32を起動し直すまで動かない |
//!
//! **時間は[`ServoRunner::poll`]が見る。`tick`では見ない。**`tick`は、間引きや目標なしで早く戻るためである。
//! 休みはPi sessionが替わっても消えない（このmoduleはsessionを知らない）。
//!
//! # 動きの段階
//!
//! | 段階 | 次へ移る時 |
//! |---|---|
//! | 出力待ち | この点を最初に出力した |
//! | 保持 | 点の時間（最初に出力した周の`poll`の時刻から数える。下の「最後の出力」も同じ）が過ぎた。次の点の出力待ちか、終わり待ちへ移る |
//! | 終わり待ち | 最後の出力から[`OutputTiming::settle_ms`]が過ぎたか、時間の上限に達した。止める |
//!
//! - **一度も出力していない点は、終わったことにならない。**
//! - **時間の上限は、どの段階でも動き始めから数える。**上限の手前[`OutputTiming::settle_ms`]からは、どの段階でも終わり待ちへ移る。
//! - 終わり待ちでは新しい位置を出さない。止めるときに、出力の口が前の更新を待ってCPUを止めないためである。
//!   新しい位置を計算しないので、`tick`の間隔が乱れても速度の制限は破れない（間隔の検査も要らない）。
//! - [`Drive::stop`]は、どの段階でもすぐ止める。出力の直後なら、その待ちが残る。
//!
//! 時間の上限が効かない場合は[`crate::safety::run_gate`]のmodule docが持つ。
//!
//! # 動き出しで、速度の制限が効かない場合
//!
//! 次の動きは、最後に出した位置から始める。**休みの間（出力が無い）に、手、頭の重さ、線のばねなどで首が動いていても、分からない。**
//! そのときは最初の出力で、`Limiter`の速度・加速度の制限を受けずに、最後に出した位置へ戻りうる。
//! 開放loopでは防げないので、出力を有効にする前に、起きてよいかを判断する。

use crate::safety::{
    Applied, Drive, LimiterCounters, MotionRequest, MotionSink, OutputTiming, PlanRequest,
    Rejection, RunGate, RunLimits, ServoLimits, StopLatch, check_command_delta,
};

/// `Limiter`を通る出力の口。firmwareは`LimitedServo`を包み、host testは偽物を渡す。
pub trait ServoPort {
    /// `tick`の失敗。
    type TickError;
    /// `stop`の失敗。
    type StopError;
    /// `resume`の失敗。
    type ResumeError;

    /// 口の中の`Limiter`が強制している制限。
    fn limits(&self) -> ServoLimits;

    /// 新しい位置を出す間隔と、落ち着くまでの時間。
    fn timing(&self) -> OutputTiming;

    /// `Limiter::admit`を通して目標を置き換える。出力はしない。
    ///
    /// # Errors
    ///
    /// `Limiter::admit`のreject。
    fn retarget(&mut self, request: &MotionRequest<'_>) -> Result<(), Rejection>;

    /// 1 tick進める（[`Drive::tick`]と同じ約束）。
    ///
    /// # Errors
    ///
    /// 出力できず、以後も出さない失敗。
    fn tick(&mut self) -> Result<Option<Applied>, Self::TickError>;

    /// 出力を0にする。失敗した後は、もう一度呼べる。
    ///
    /// # Errors
    ///
    /// 止められなかった失敗。
    fn stop(&mut self) -> Result<(), Self::StopError>;

    /// `stop`の後、最後に出した位置から速度0で作り直す。出力はしない。
    ///
    /// # Errors
    ///
    /// 作り直せなかった失敗。止まったままである。
    fn resume(&mut self) -> Result<(), Self::ResumeError>;

    /// 最後に出した位置。一度も出していなければ起動時の初期位置。**動いていない間だけ読む。**
    fn last_position(&self) -> f32;

    /// 今の`Limiter`の累計。`stop`の後は、止める直前の値。`resume`の後は0から始まる。
    fn counters(&self) -> LimiterCounters;
}

/// 動きが終わった理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunEnd {
    /// 全部の点を出力し、点の時間を終えた。debugの1点の指示では、出力した後に時間の上限が来た。
    Completed,
    /// 出力していない点か、時間の残った点があるまま、時間の上限が来た。
    TimeLimit,
    /// 途中の点を`Limiter`が拒んだ。始める前に全部の点を確かめるので、起きないはずである。戻さない。
    PointRejected(Rejection),
}

/// [`ServoRunner::poll`]が動きを終えたときの報告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ended<S> {
    /// 終わった理由。
    pub reason: RunEnd,
    /// 動き始めてから、終わりに気づくまでの時間（ms）。**main loopが止まっていれば、上限より長くなる。**
    pub ran_ms: u64,
    /// `ran_ms`のうち、時間の上限を超えた分（ms）。
    pub over_ms: u64,
    /// `stop`の結果。**失敗なら出力が残っている恐れがある。**呼び出し側は[`ServoRunner::stop_pending`]の間、
    /// [`Drive::stop`]を呼び直す。
    pub stop: Result<(), S>,
}

/// 動かしているもの。
#[derive(Debug, Clone, Copy)]
enum Course {
    /// debugの1点の指示。時間の上限まで保持する。
    Single,
    /// 点の列。`index`は今の点の、繰り返しを通した番号。
    Plan { request: PlanRequest, index: u64 },
}

impl Course {
    /// 今の点の時間（ms）。上限まで保持するなら`None`。
    fn dwell_ms(self) -> Option<u32> {
        match self {
            Self::Single => None,
            Self::Plan { request, index } => request
                .plan
                .point(index, request.repeat)
                .map(|point| point.dwell_ms),
        }
    }
}

/// 動きの段階（module doc）。時刻はどれも動き始めからのms。
#[derive(Debug, Clone, Copy)]
enum Stage {
    /// 今の点を、まだ出力していない。
    Waiting,
    /// 今の点を`since_ms`に最初に出力した。
    Holding { since_ms: u64 },
    /// もう出力しない。止まったら`end`と報告する。
    Settling { end: RunEnd },
}

/// 実行中の動き。
#[derive(Debug, Clone, Copy)]
struct Active {
    course: Course,
    stage: Stage,
    last_output_ms: Option<u64>,
}

impl Active {
    const fn new(course: Course) -> Self {
        Self {
            course,
            stage: Stage::Waiting,
            last_output_ms: None,
        }
    }

    fn note_output(&mut self, elapsed_ms: u64) {
        self.last_output_ms = Some(elapsed_ms);
        if matches!(self.stage, Stage::Waiting) {
            self.stage = Stage::Holding {
                since_ms: elapsed_ms,
            };
        }
    }

    /// 今の点の時間が過ぎたか。
    fn is_point_over(&self, elapsed_ms: u64) -> bool {
        match (self.stage, self.course.dwell_ms()) {
            (Stage::Holding { since_ms }, Some(dwell_ms)) => {
                elapsed_ms.saturating_sub(since_ms) >= u64::from(dwell_ms)
            }
            _ => false,
        }
    }

    /// 時間の上限が来たときの終わり方。
    const fn end_at_limit(&self) -> RunEnd {
        match (self.course, self.stage) {
            (Course::Single, Stage::Holding { .. }) => RunEnd::Completed,
            _ => RunEnd::TimeLimit,
        }
    }
}

/// [`ServoPort`]を所有し、[`MotionSink`]と[`Drive`]を実装する。
#[derive(Debug)]
pub struct ServoRunner<P> {
    port: P,
    run: RunLimits,
    gate: RunGate,
    /// 動いている間だけ`Some`。
    active: Option<Active>,
    /// `port`が`stop`の後で、次の動きの前に`resume`が要るか。
    needs_resume: bool,
    /// `tick`が失敗したか。戻さない。呼び出し側が[`Drive::stop`]を呼ばなくても、止めた後に次の動きを受けないためである。
    tick_failed: bool,
    stop_latch: StopLatch,
    /// 作り直す前の`Limiter`の累計と、ここで拒んだ数。
    carried: LimiterCounters,
    time_stops: u32,
    late_ends: u32,
    resume_failures: u32,
    has_admitted: bool,
}

impl<P: ServoPort> ServoRunner<P> {
    /// 出力を始めていない口から作る。最初の動きは、休みの後である。
    ///
    /// # Errors
    ///
    /// 時間の上限が、1点を出力して落ち着くまでの時間（[`OutputTiming::overhead_ms`]）**以下**。口を返す。
    /// 一度も出力しないまま終わる動きを作らせない。
    pub fn new(port: P, run: RunLimits) -> Result<Self, P> {
        if port.timing().overhead_ms(1) >= u64::from(run.max_on_ms()) {
            return Err(port);
        }
        Ok(Self {
            port,
            run,
            gate: RunGate::new(run),
            active: None,
            needs_resume: false,
            tick_failed: false,
            stop_latch: StopLatch::new(),
            carried: LimiterCounters::default(),
            time_stops: 0,
            late_ends: 0,
            resume_failures: 0,
            has_admitted: false,
        })
    }

    /// main loopの1周ごとに、指令と[`Drive::tick`]の前に、同じ時刻で呼ぶ。段階を進め、終わったら止める。
    ///
    /// 動きを終えたときだけ`Some`を返す。
    #[must_use = "止めた理由と、止めの失敗をlogへ残す"]
    pub fn poll(&mut self, now_ms: u64) -> Option<Ended<P::StopError>> {
        let expired = self.gate.poll(now_ms);
        let elapsed = self.gate.elapsed_ms()?;
        let mut active = self.active?;
        let settle_ms = u64::from(self.port.timing().settle_ms);
        let out_of_time =
            expired || elapsed.saturating_add(settle_ms) > u64::from(self.run.max_on_ms());

        if !matches!(active.stage, Stage::Settling { .. }) {
            let next = match active.course {
                Course::Plan { request, index } if active.is_point_over(elapsed) => {
                    let index = index.saturating_add(1);
                    Some((request, index, request.plan.point(index, request.repeat)))
                }
                _ => None,
            };
            active.stage = match next {
                Some((_, _, None)) => Stage::Settling {
                    end: RunEnd::Completed,
                },
                _ if out_of_time => Stage::Settling {
                    end: active.end_at_limit(),
                },
                Some((request, index, Some(point))) => {
                    if let Err(rejection) = self.port.retarget(&request.at(point)) {
                        return Some(self.end(RunEnd::PointRejected(rejection), elapsed));
                    }
                    active.course = Course::Plan { request, index };
                    Stage::Waiting
                }
                None => active.stage,
            };
        }
        self.active = Some(active);

        let Stage::Settling { end } = active.stage else {
            return None;
        };
        let settled = active
            .last_output_ms
            .is_none_or(|last| elapsed >= last.saturating_add(settle_ms));
        (settled || expired).then(|| self.end(end, elapsed))
    }

    fn end(&mut self, reason: RunEnd, ran_ms: u64) -> Ended<P::StopError> {
        let over_ms = ran_ms.saturating_sub(self.run.max_on_ms().into());
        match reason {
            RunEnd::TimeLimit => self.time_stops = self.time_stops.saturating_add(1),
            RunEnd::Completed if over_ms > 0 => self.late_ends = self.late_ends.saturating_add(1),
            RunEnd::Completed | RunEnd::PointRejected(_) => {}
        }
        let stop = self.stop_port();
        if stop.is_err() || self.tick_failed || matches!(reason, RunEnd::PointRejected(_)) {
            self.gate.latch();
        } else {
            self.gate.finish();
        }
        Ended {
            reason,
            ran_ms,
            over_ms,
            stop,
        }
    }

    fn stop_port(&mut self) -> Result<(), P::StopError> {
        self.active = None;
        self.needs_resume = true;
        let result = self.port.stop();
        self.stop_latch.record(&result);
        result
    }

    /// 検査を通った後に、最初の目標を渡して動き始める。
    fn start(&mut self, request: &MotionRequest<'_>, course: Course) -> Result<(), Rejection> {
        if self.needs_resume {
            let before = self.port.counters();
            if self.port.resume().is_err() {
                self.resume_failures = self.resume_failures.saturating_add(1);
                self.gate.latch();
                return Err(Rejection::Busy);
            }
            self.carried = self.carried.saturating_add(before);
            self.needs_resume = false;
        }
        self.port.retarget(request)?;
        if !self.gate.begin() {
            return Err(Rejection::Busy);
        }
        self.active = Some(Active::new(course));
        self.has_admitted = true;
        Ok(())
    }

    /// 動きを一度でも受けたか（Piとdebugを問わない）。戻る経路は無い。
    #[must_use]
    pub const fn has_admitted(&self) -> bool {
        self.has_admitted
    }

    /// 動いているか。
    #[must_use]
    pub const fn is_running(&self) -> bool {
        self.gate.is_running()
    }

    /// ESP32を起動し直すまで動かない状態か。
    #[must_use]
    pub const fn is_latched(&self) -> bool {
        self.gate.is_latched()
    }

    /// 直近の`stop`が失敗したままか（出力が残っている恐れがある）。
    #[must_use]
    pub const fn stop_pending(&self) -> bool {
        self.stop_latch.is_pending()
    }

    /// `stop`の失敗の累計。
    #[must_use]
    pub const fn stop_failures(&self) -> u32 {
        self.stop_latch.failures()
    }

    /// 終わる前に時間の上限が来た回数（[`RunEnd::TimeLimit`]）。
    #[must_use]
    pub const fn time_stops(&self) -> u32 {
        self.time_stops
    }

    /// 終わりまで動いたが、止めたのが時間の上限を過ぎた後だった回数（main loopの遅れ。出力は上限より長く続いた）。
    #[must_use]
    pub const fn late_ends(&self) -> u32 {
        self.late_ends
    }

    /// `resume`の失敗の累計。
    #[must_use]
    pub const fn resume_failures(&self) -> u32 {
        self.resume_failures
    }
}

/// 動いている間、休みの間、戻さない停止の後は、指令の値を見ずに[`Rejection::Busy`]で拒む
/// （変化の合計は、止まっている位置からしか測れない）。
impl<P: ServoPort> MotionSink for ServoRunner<P> {
    /// 1点の指示。時間の上限まで動いて止まる。
    fn admit(&mut self, request: &MotionRequest<'_>) -> Result<(), Rejection> {
        if !self.gate.is_ready() {
            return Err(Rejection::Busy);
        }
        let from = self.port.last_position();
        if let Err(rejection) = check_command_delta(from, request.target, &self.port.limits()) {
            self.carried.record_rejection(rejection);
            return Err(rejection);
        }
        self.start(request, Course::Single)
    }

    fn admit_plan(&mut self, request: &PlanRequest) -> Result<(), Rejection> {
        if !self.gate.is_ready() {
            return Err(Rejection::Busy);
        }
        let from = self.port.last_position();
        let limits = self.port.limits();
        if let Err(rejection) =
            request
                .plan
                .check(from, request.repeat, &limits, self.run, self.port.timing())
        {
            self.carried.record_rejection(rejection);
            return Err(rejection);
        }
        self.start(
            &request.at(request.plan.first()),
            Course::Plan {
                request: *request,
                index: 0,
            },
        )
    }

    fn record_refusal(&mut self, rejection: Rejection) {
        self.carried.record_rejection(rejection);
    }

    fn counters(&self) -> LimiterCounters {
        self.carried.saturating_add(self.port.counters())
    }
}

impl<P: ServoPort> Drive for ServoRunner<P> {
    type TickError = P::TickError;
    type StopError = P::StopError;

    fn tick(&mut self) -> Result<Option<Applied>, P::TickError> {
        let Some(active) = self.active.as_mut() else {
            return Ok(None);
        };
        if matches!(active.stage, Stage::Settling { .. }) {
            return Ok(None);
        }
        let applied = self.port.tick().inspect_err(|_| self.tick_failed = true)?;
        if let (Some(_), Some(elapsed)) = (applied, self.gate.elapsed_ms()) {
            active.note_output(elapsed);
        }
        Ok(applied)
    }

    /// **戻さない停止。**休みの間に呼ばれても同じである。止め終えた後は何もしない。
    fn stop(&mut self) -> Result<(), P::StopError> {
        self.gate.latch();
        if self.needs_resume && !self.stop_latch.is_pending() {
            return Ok(());
        }
        self.stop_port()
    }
}
