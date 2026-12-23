//! servoを動かす・休ませる・止める判断。firmwareの出力の口（[`ServoPort`]）を1つ所有する。
//!
//! | 終わり方 | その後 |
//! |---|---|
//! | 列の終わり、時間の上限 | 休み（[`RunLimits::min_rest_ms`]）が過ぎれば、次の動きを受ける |
//! | [`Drive::stop`]（通信断、sessionの置き換え、`tick`の失敗）、`stop`の失敗、再開の失敗 | ESP32を起動し直すまで動かない |
//!
//! **時間は[`ServoRunner::poll`]が見る。`tick`では見ない。**`tick`は、間引きや目標なしで早く戻るためである。
//! 休みはPi sessionが替わっても消えない（このmoduleはsessionを知らない）。
//! 動きの終わりと時間の上限の手前[`OutputTiming::settle_ms`]の間は、新しい位置を出さない。止めるときに、出力の口が
//! 前の更新を待ってCPUを止めないためである。**止める時刻は変えない。**[`Drive::stop`]では待ちが残る。時刻を取ってから`tick`までに遅れたときも、その分だけ残りうる。
//! 時間の上限が効かない場合は[`crate::safety::run_gate`]のmodule docが持つ。
//!
//! # 動き出しで、速度の制限が効かない場合
//!
//! 次の動きは、最後に出した位置から始める。**休みの間（出力が無い）に、手、頭の重さ、線のばねなどで首が動いていても、分からない。**
//! そのときは最初の出力で、`Limiter`の速度・加速度の制限を受けずに、最後に出した位置へ戻りうる。
//! 開放loopでは防げないので、出力を有効にする前に、起きてよいかを判断する。

use crate::safety::{
    Applied, CommandSource, Drive, LimiterCounters, MotionPlan, MotionRequest, MotionSink,
    OutputTiming, PlanRequest, Rejection, RunGate, RunLimits, ServoLimits, StopLatch,
    check_command_delta,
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
    /// 列の終わりまで動いた。debugの1点の指示では、時間の上限に達した。
    Completed,
    /// 列の途中で時間の上限に達した。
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

/// 実行中の列。
#[derive(Debug, Clone, Copy)]
struct Playing {
    plan: MotionPlan,
    repeat: u32,
    source: CommandSource,
    /// 今の点の番号（繰り返しを通した番号）。
    index: u64,
    /// 今の点を終える時刻（動き始めからのms）。
    point_ends_ms: u64,
}

/// [`ServoPort`]を所有し、[`MotionSink`]と[`Drive`]を実装する。
#[derive(Debug)]
pub struct ServoRunner<P> {
    port: P,
    run: RunLimits,
    gate: RunGate,
    /// 列を動かしている間だけ`Some`。debugの1点の指示では`None`のまま、上限まで動く。
    playing: Option<Playing>,
    /// `port`が`stop`の後で、次の動きの前に`resume`が要るか。
    needs_resume: bool,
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
    pub fn new(port: P, run: RunLimits) -> Self {
        Self {
            port,
            run,
            gate: RunGate::new(run),
            playing: None,
            needs_resume: false,
            stop_latch: StopLatch::new(),
            carried: LimiterCounters::default(),
            time_stops: 0,
            late_ends: 0,
            resume_failures: 0,
            has_admitted: false,
        }
    }

    /// main loopの1周ごとに、指令を渡す前に呼ぶ。時間の上限と列の終わりを見て止め、次の点へ移す。
    ///
    /// 動きを終えたときだけ`Some`を返す。1回の呼び出しで移る点は1つまでである（main loopが遅れても、
    /// 次の点を選び飛ばさない。遅れた分は時間の上限が切る）。
    /// **遅れた後は、時間の過ぎた点を、呼ぶたびに続けて移る。**間に`tick`が無ければ、その点は出力されない。
    #[must_use = "止めた理由と、止めの失敗をlogへ残す"]
    pub fn poll(&mut self, now_ms: u64) -> Option<Ended<P::StopError>> {
        let expired = self.gate.poll(now_ms);
        let elapsed = self.gate.elapsed_ms()?;
        let Some(playing) = self.playing else {
            return expired.then(|| self.end(RunEnd::Completed, elapsed));
        };
        let index = playing.index.saturating_add(1);
        let next = playing.plan.point(index, playing.repeat);
        // 上限より前に終わる列でも、`poll`が遅れると、上限を過ぎてから終わりに気づく。それは時間切れでなく`late_ends`に数える。
        if next.is_none() && elapsed >= playing.point_ends_ms {
            if elapsed > u64::from(self.run.max_on_ms()) {
                self.late_ends = self.late_ends.saturating_add(1);
            }
            return Some(self.end(RunEnd::Completed, elapsed));
        }
        if expired {
            return Some(self.end(RunEnd::TimeLimit, elapsed));
        }
        let point = next.filter(|_| elapsed >= playing.point_ends_ms)?;
        let request = MotionRequest {
            name: playing.plan.name(),
            target: point.target,
            source: playing.source,
        };
        if let Err(rejection) = self.port.retarget(&request) {
            return Some(self.end(RunEnd::PointRejected(rejection), elapsed));
        }
        self.playing = Some(Playing {
            index,
            point_ends_ms: playing
                .point_ends_ms
                .saturating_add(u64::from(point.dwell_ms)),
            ..playing
        });
        None
    }

    /// 動きの終わりか時間の上限の手前で、新しい位置を出さない間か。
    fn is_settling(&self) -> bool {
        let Some(elapsed) = self.gate.elapsed_ms() else {
            return false;
        };
        let limit = u64::from(self.run.max_on_ms());
        let end = match self.playing {
            Some(Playing {
                plan,
                repeat,
                index,
                point_ends_ms,
                ..
            }) if plan.point(index.saturating_add(1), repeat).is_none() => point_ends_ms.min(limit),
            _ => limit,
        };
        elapsed.saturating_add(self.port.timing().settle_ms.into()) > end
    }

    fn end(&mut self, reason: RunEnd, ran_ms: u64) -> Ended<P::StopError> {
        if reason == RunEnd::TimeLimit {
            self.time_stops = self.time_stops.saturating_add(1);
        }
        let stop = self.stop_port();
        if stop.is_err() || matches!(reason, RunEnd::PointRejected(_)) {
            self.gate.latch();
        } else {
            self.gate.finish();
        }
        Ended {
            reason,
            ran_ms,
            over_ms: ran_ms.saturating_sub(self.run.max_on_ms().into()),
            stop,
        }
    }

    fn stop_port(&mut self) -> Result<(), P::StopError> {
        self.playing = None;
        self.needs_resume = true;
        let result = self.port.stop();
        self.stop_latch.record(&result);
        result
    }

    /// 検査を通った後に、最初の目標を渡して動き始める。
    fn start(
        &mut self,
        request: &MotionRequest<'_>,
        playing: Option<Playing>,
    ) -> Result<(), Rejection> {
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
        self.playing = playing;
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

    /// 列の途中で時間の上限に達した回数。
    #[must_use]
    pub const fn time_stops(&self) -> u32 {
        self.time_stops
    }

    /// 終わりまで動いたが、気づいたのが時間の上限を過ぎた後だった列の回数（出力は上限より長く続いた）。
    /// 1点の指示は、いつも上限で終わるので数えない（[`Ended::over_ms`]で見る）。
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
        // 1点の指示は上限で終わる。上限が短すぎて一度も出力されないなら、受けない。
        if self.run.max_on_ms() < self.port.timing().min_last_dwell_ms() {
            self.carried.record_rejection(Rejection::PointTooShort);
            return Err(Rejection::PointTooShort);
        }
        let from = self.port.last_position();
        if let Err(rejection) = check_command_delta(from, request.target, &self.port.limits()) {
            self.carried.record_rejection(rejection);
            return Err(rejection);
        }
        self.start(request, None)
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
        let first = request.plan.first();
        self.start(
            &MotionRequest {
                name: request.plan.name(),
                target: first.target,
                source: request.source,
            },
            Some(Playing {
                plan: request.plan,
                repeat: request.repeat,
                source: request.source,
                index: 0,
                point_ends_ms: u64::from(first.dwell_ms),
            }),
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
        if self.gate.is_running() && !self.is_settling() {
            self.port.tick()
        } else {
            Ok(None)
        }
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
