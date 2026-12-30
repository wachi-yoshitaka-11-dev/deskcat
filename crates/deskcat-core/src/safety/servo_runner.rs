//! servoを動かす・休ませる・止める判断。firmwareの出力の口（[`ServoPort`]）を1つ所有する。
//!
//! | 終わり方 | その後 |
//! |---|---|
//! | 列の終わり、時間の上限、途中で画面に触れたか、触れたか分からなくなった、[`ServoRunner::withdraw`] | 休み（[`RunLimits::min_rest_ms`]）が過ぎ、ほかの受ける条件（下の「画面に触れている間は始めない」など）も満たせば、次の動きを受ける |
//! | [`Drive::stop`]、[`RunEnd::PointRejected`]、再開（`resume`）の失敗。上の行でも、`stop`が失敗したか、前に`tick`が失敗していたとき | ESP32を起動し直すまで動かない |
//!
//! **時間は[`ServoRunner::poll`]が見る。`tick`では見ない。**`tick`は、間引きや目標なしで早く戻るためである。
//! 休みはPi sessionが替わっても消えない（このmoduleはsessionを知らない）。一度も動きを始めていなければ、
//! sessionの置き換えでは止めず、預かった列だけを捨てる（[`Drive::discard_held`]）。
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
//! - 画面に触れたか、触れたか分からなくなったら、どの段階でも終わり待ちへ移る。手が離れても戻らない。
//!   **動いている間に、最後の接触の読みが[`HoldLimits::max_read_gap_ms`]より古くなったときも、分からないとする**
//!   （読む側が固まっても、出力を続けない）。
//!   止まるのは最後の出力から[`OutputTiming::settle_ms`]の後で、それまでは最後の位置を出し続ける。
//! - [`Drive::stop`]は、どの段階でもすぐ止める。出力の直後なら、その待ちが残る。
//!
//! 時間の上限が効かない場合は[`crate::safety::run_gate`]のmodule docが持つ。
//!
//! # 画面に触れている間は始めない
//!
//! 触れていない状態が続くまで、受けた列を1つだけ預かる。debugの1点の指示は預からず[`Rejection::Busy`]で拒む。
//! 預かった列は、[`HoldLimits::max_hold_ms`]が過ぎたら捨てる（ずっと前の指令で、突然動かさない）。
//!
//! 触れたか分からない間は、預からずに[`Rejection::TouchUnavailable`]で拒み、預かっていた列も捨てる。
//! ただし、次の手は「触れていない」と読む。
//!
//! - **軽く触れた手。**今のしきい値でも起こりうる（`crate::sensor::touch`）。
//! - 頭の、画面のほかの所をつかんだ手。
//! - 接触の読みと読みの間（[`HoldLimits::max_read_gap_ms`]以下）に触れて離れた手と、最後に読んだ後で触れた手。
//!   間がそれより長く空いたら数え直し、最後の読みがそれより古ければ始めない。触れ続けていれば、動き出した後でも次の読みで止める。
//! - タッチの線が浮いて、それらしい値を返しているときの手（[`crate::sensor::touch::Sample::is_silent`]）。
//!
//! # 動き出しで、速度の制限が効かない場合
//!
//! 次の動きは、最後に出した位置から始める。**休みの間（出力が無い）に、手、頭の重さ、線のばねなどで首が動いていても、分からない。**
//! そのときは最初の出力で、`Limiter`の速度・加速度の制限を受けずに、最後に出した位置へ戻りうる。
//! 開放loopでは防げないので、出力を有効にする前に、起きてよいかを判断する。

use crate::protocol::ServoFault;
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
    /// 途中で画面に触れた。続きは動かさない。
    Touched,
    /// 途中で、画面に触れたか分からなくなった（検出の停止、読み出しの失敗、ICの無応答、読みが古い）。続きは動かさない。
    TouchUnknown,
    /// 途中の点を`Limiter`が拒んだか、預かった列を始められなかった（再開の失敗は[`Rejection::Busy`]）。
    /// 受ける前に全部の点を確かめるので、拒むことは起きないはずである。戻さない。
    PointRejected(Rejection),
}

/// 触れている間に受けた列の預かり方。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HoldLimits {
    /// 始める前に、触れていない状態が続くことを求める時間（ms）。
    pub clear_ms: u32,
    /// 続いているとみなす、接触の読みの間隔の上限（ms）。`clear_ms`より短くする。
    pub max_read_gap_ms: u32,
    /// 預かってから捨てるまでの時間（ms）。触れている間も進む。`clear_ms`以下だと、預かった列は始まらない。
    pub max_hold_ms: u32,
}

/// 預かっている列。
#[derive(Debug, Clone, Copy)]
struct Held {
    request: PlanRequest,
    /// 受ける前の最後の`poll`の時刻（実際より早い側）。
    since_ms: u64,
}

/// 画面に触れているか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Touch {
    /// 検出が、触れていないと読んだ。
    Clear,
    /// 検出が、触れていると読んだ。
    Touched,
    /// 分からない。首を動かさず、預からない。
    Unknown,
}

impl Touch {
    /// 検出の状態から作る。**検出が動いていて、直前の読み出しにICが答えたときのほかは[`Touch::Unknown`]。**
    /// 読み出しに失敗すると接触の途中の状態を捨てるので、`may_be_touching`が偽でも、触れていないとは言えない。
    #[must_use]
    pub const fn from_detection(
        enabled: bool,
        last_read_answered: bool,
        may_be_touching: bool,
    ) -> Self {
        match (enabled && last_read_answered, may_be_touching) {
            (false, _) => Self::Unknown,
            (true, true) => Self::Touched,
            (true, false) => Self::Clear,
        }
    }
}

/// [`ServoRunner::poll`]が動きを終えたときの報告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ended<S> {
    /// 終わった理由。
    pub reason: RunEnd,
    /// 動き始めてから、終わりに気づくまでの時間（ms）。**呼ぶのが遅れれば、上限より長くなる。**
    pub ran_ms: u64,
    /// `ran_ms`のうち、時間の上限を超えた分（ms）。
    pub over_ms: u64,
    /// `stop`の結果。**失敗なら出力が残っている恐れがある。**呼び出し側は[`ServoRunner::stop_pending`]の間、
    /// [`Drive::stop`]を呼び直す。
    pub stop: Result<(), S>,
}

impl<S> Ended<S> {
    /// 時間の上限に達していれば、Piへ送る知らせを作る。**上限で打ち切ったときと、ほかの理由で終わっても上限を超えていたときである。**
    /// debugの1点の指示も同じに扱う（上限までに終われば知らせない）。
    ///
    /// [`Drive::stop`]で止めたとき（受信の途切れなど）は`Ended`ができず、上限を超えていても知らせない。
    ///
    /// `Ended`は`stop`を呼んだ後にだけできるので、送るのはいつも止める処理の後になる。`stop`が失敗していても知らせる。
    #[must_use]
    pub fn fault(&self) -> Option<ServoFault> {
        (self.reason == RunEnd::TimeLimit || self.over_ms > 0).then(ServoFault::time_limit)
    }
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
pub struct ServoRunner<P: ServoPort> {
    port: P,
    run: RunLimits,
    gate: RunGate,
    hold: HoldLimits,
    /// 最後の`poll`の時刻と、触れているか。
    polled_at_ms: u64,
    touch: Touch,
    /// 触れていない状態が始まった時刻。触れている間は`None`。
    clear_since_ms: Option<u64>,
    /// 最後に接触を読んだ時刻。
    read_at_ms: u64,
    /// 最後の`poll`で、触れていない状態が[`HoldLimits::clear_ms`]続いていたか。
    is_clear: bool,
    /// 検査を通り、触れていない状態が続くのを待っている列。
    held: Option<Held>,
    /// 動いている間だけ`Some`。
    active: Option<Active>,
    /// `port`が`stop`の後で、次の動きの前に`resume`が要るか。
    needs_resume: bool,
    /// `tick`が失敗したか。戻さない。呼び出し側が[`Drive::stop`]を呼ばなくても、止めた後に次の動きを受けないためである。
    tick_failed: bool,
    stop_latch: StopLatch,
    /// まだ取り出していない、最後の`resume`の失敗。
    resume_error: Option<P::ResumeError>,
    /// 作り直す前の`Limiter`の累計と、ここで拒んだ数。
    carried: LimiterCounters,
    time_stops: u32,
    late_ends: u32,
    touch_refusals: u32,
    touch_unknown_refusals: u32,
    held_discards: u32,
    touch_lost_stops: u32,
    resume_failures: u32,
    has_started: bool,
    /// 最後に受けた指令が起動してから最初の動きを始め、まだ出力していないか。動きが先に終わっても残す（[`ServoRunner::withdraw`]）。
    is_first_unsent: bool,
}

impl<P: ServoPort> ServoRunner<P> {
    /// 出力を始めていない口から作る。最初の動きは、休みと、触れていない状態が[`HoldLimits::clear_ms`]続いた後である。
    ///
    /// # Errors
    ///
    /// 時間の上限が、1点を出力して落ち着くまでの時間（[`OutputTiming::overhead_ms`]）**以下**。口を返す。
    /// 一度も出力しないまま終わる動きを作らせない。
    pub fn new(port: P, run: RunLimits, hold: HoldLimits) -> Result<Self, P> {
        if port.timing().overhead_ms(1) >= u64::from(run.max_on_ms()) {
            return Err(port);
        }
        Ok(Self {
            port,
            run,
            gate: RunGate::new(run),
            hold,
            polled_at_ms: 0,
            touch: Touch::Unknown,
            clear_since_ms: None,
            read_at_ms: 0,
            is_clear: false,
            held: None,
            active: None,
            needs_resume: false,
            tick_failed: false,
            stop_latch: StopLatch::new(),
            resume_error: None,
            carried: LimiterCounters::default(),
            time_stops: 0,
            late_ends: 0,
            touch_refusals: 0,
            touch_unknown_refusals: 0,
            held_discards: 0,
            touch_lost_stops: 0,
            resume_failures: 0,
            has_started: false,
            is_first_unsent: false,
        })
    }

    /// 制御周期ごとに、[`Drive::tick`]の前に呼ぶ（[`crate::safety::ServoControl::cycle`]）。段階を進め、終わったら止める。画面に触れたら終わり待ちへ移す。
    /// 触れていない状態が続いたら、預かった列を始める。期限が過ぎたか、触れたか分からなくなったら捨てる
    /// （[`ServoRunner::held_discards`]が増える）。
    ///
    /// 動きを終えたときと、預かった列を始められなかったときだけ`Some`を返す。
    #[must_use = "止めた理由と、止めの失敗をlogへ残す"]
    pub fn poll(
        &mut self,
        now_ms: u64,
        touch: Touch,
        touch_read_at_ms: u64,
    ) -> Option<Ended<P::StopError>> {
        let expired = self.gate.poll(now_ms);
        self.watch_touch(now_ms, touch, touch_read_at_ms);
        let is_stale =
            now_ms.saturating_sub(touch_read_at_ms) > u64::from(self.hold.max_read_gap_ms);
        let touched = match touch {
            Touch::Clear if is_stale => Some(RunEnd::TouchUnknown),
            Touch::Clear => None,
            Touch::Touched => Some(RunEnd::Touched),
            Touch::Unknown => Some(RunEnd::TouchUnknown),
        };
        let Some(elapsed) = self.gate.elapsed_ms() else {
            return self.start_held();
        };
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
            active.stage = match (next, touched) {
                (Some((_, _, None)), _) => Stage::Settling {
                    end: RunEnd::Completed,
                },
                (_, Some(end)) if !expired => Stage::Settling { end },
                _ if out_of_time => Stage::Settling {
                    end: active.end_at_limit(),
                },
                (Some((request, index, Some(point))), _) => {
                    if let Err(rejection) = self.port.retarget(&request.at(point)) {
                        return Some(self.end(RunEnd::PointRejected(rejection), elapsed));
                    }
                    active.course = Course::Plan { request, index };
                    Stage::Waiting
                }
                (None, _) => active.stage,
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

    /// 触れていない時間を、読んだ時刻で数える。前の読みとの間が空きすぎたら、間に触れたかもしれないので、この読みから数え直す。
    fn watch_touch(&mut self, now_ms: u64, touch: Touch, read_at_ms: u64) {
        let read_at_ms = read_at_ms.min(now_ms);
        let max_gap_ms = u64::from(self.hold.max_read_gap_ms);
        let is_continuous = read_at_ms
            .checked_sub(self.read_at_ms)
            .is_some_and(|gap| gap <= max_gap_ms);
        self.read_at_ms = read_at_ms;
        self.polled_at_ms = now_ms;
        self.touch = touch;
        self.clear_since_ms = match (touch, self.clear_since_ms) {
            (Touch::Clear, Some(since)) if is_continuous => Some(since),
            (Touch::Clear, _) => Some(read_at_ms),
            (Touch::Touched | Touch::Unknown, _) => None,
        };
        self.is_clear = now_ms - read_at_ms <= max_gap_ms
            && self
                .clear_since_ms
                .is_some_and(|since| read_at_ms - since >= u64::from(self.hold.clear_ms));
    }

    /// 預かりを、期限が過ぎたか、触れたか分からなくなったら捨てる。時刻が戻ったときも、期限が過ぎたとする。
    fn expire_held(&mut self) {
        let Some(held) = self.held else {
            return;
        };
        let is_expired = self
            .polled_at_ms
            .checked_sub(held.since_ms)
            .is_none_or(|age| age >= u64::from(self.hold.max_hold_ms));
        if is_expired || self.touch == Touch::Unknown {
            self.discard_held();
        }
    }

    fn start_held(&mut self) -> Option<Ended<P::StopError>> {
        // 期限を先に見る。同じ周に「離れた」と重なったら、始めずに捨てる。
        self.expire_held();
        if !self.is_clear || !self.gate.is_ready() {
            return None;
        }
        let held = self.held.take()?;
        let rejection = self.start_plan(&held.request).err()?;
        Some(self.end(RunEnd::PointRejected(rejection), 0))
    }

    fn start_plan(&mut self, request: &PlanRequest) -> Result<(), Rejection> {
        self.start(
            &request.at(request.plan.first()),
            Course::Plan {
                request: *request,
                index: 0,
            },
        )
    }

    /// 動きを受けられる状態か。触れたか分からないことは、待てば変わるとは限らないので、先に返す。
    fn check_available(&mut self) -> Result<(), Rejection> {
        if self.touch == Touch::Unknown {
            self.touch_unknown_refusals = self.touch_unknown_refusals.saturating_add(1);
            return Err(Rejection::TouchUnavailable);
        }
        if !self.gate.is_ready() {
            return Err(Rejection::Busy);
        }
        Ok(())
    }

    fn refuse_for_touch(&mut self) -> Rejection {
        self.touch_refusals = self.touch_refusals.saturating_add(1);
        Rejection::Busy
    }

    fn end(&mut self, reason: RunEnd, ran_ms: u64) -> Ended<P::StopError> {
        let over_ms = ran_ms.saturating_sub(self.run.max_on_ms().into());
        match reason {
            RunEnd::TimeLimit => self.time_stops = self.time_stops.saturating_add(1),
            RunEnd::TouchUnknown => {
                self.touch_lost_stops = self.touch_lost_stops.saturating_add(1);
            }
            RunEnd::Completed | RunEnd::Touched | RunEnd::PointRejected(_) => {}
        }
        if over_ms > 0 && reason != RunEnd::TimeLimit {
            self.late_ends = self.late_ends.saturating_add(1);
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
            if let Err(err) = self.port.resume() {
                self.resume_error = Some(err);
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
        self.is_first_unsent = !self.has_started;
        self.has_started = true;
        Ok(())
    }

    /// 受けた直後で、まだ何も出力していない指令を取り消す。預かりは捨て、始めた動きは止めて休みへ移る（戻さない停止にはしない）。
    ///
    /// # Errors
    ///
    /// 止められなかった失敗。戻さない停止になる。
    pub fn withdraw(&mut self) -> Result<(), P::StopError> {
        self.discard_held();
        // 答えを渡せないうちに、動きが先に終わっていることがある。
        if self.is_first_unsent {
            self.is_first_unsent = false;
            self.has_started = false;
        }
        if self.active.is_none() {
            return Ok(());
        }
        self.end(RunEnd::Completed, 0).stop
    }

    /// 動きを一度でも始めたか（Piとdebugを問わない。預かっただけと、出力の前に取り消したものは数えない）。
    #[must_use]
    pub const fn has_started(&self) -> bool {
        self.has_started
    }

    /// 受けた列を、始めずに預かっているか。
    #[must_use]
    pub const fn is_holding(&self) -> bool {
        self.held.is_some()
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

    /// 時間の上限のほかの理由で終わったが、止めたのが上限を過ぎた後だった回数（呼ぶのが遅れた。出力は上限より長く続いた）。
    #[must_use]
    pub const fn late_ends(&self) -> u32 {
        self.late_ends
    }

    /// 触れたか分からない間に拒んだ指令の累計（[`Rejection::TouchUnavailable`]）。
    #[must_use]
    pub const fn touch_unknown_refusals(&self) -> u32 {
        self.touch_unknown_refusals
    }

    /// 途中で、触れたか分からなくなって止めた回数（[`RunEnd::TouchUnknown`]）。
    #[must_use]
    pub const fn touch_lost_stops(&self) -> u32 {
        self.touch_lost_stops
    }

    /// 始めずに捨てた預かりの累計（期限、触れたか分からない、sessionの置き換え、戻さない停止）。
    /// 始めようとして失敗した預かりは数えない（[`RunEnd::PointRejected`]で報告する）。
    #[must_use]
    pub const fn held_discards(&self) -> u32 {
        self.held_discards
    }

    /// 触れていない状態が続くのを待っている間に拒んだ指令の累計。
    #[must_use]
    pub const fn touch_refusals(&self) -> u32 {
        self.touch_refusals
    }

    /// まだ取り出していない`resume`の失敗を取り出す。ここではlogへ出さないので、呼び出し側が残す。
    pub fn take_resume_error(&mut self) -> Option<P::ResumeError> {
        self.resume_error.take()
    }

    /// `resume`の失敗の累計。
    #[must_use]
    pub const fn resume_failures(&self) -> u32 {
        self.resume_failures
    }
}

/// 動いている間、休みの間、触れていない状態が続くのを待つ間、戻さない停止の後は、指令の値を見ずに[`Rejection::Busy`]で拒む
/// （触れたか分からない間は、どの状態でも[`Rejection::TouchUnavailable`]）
/// （変化の合計は、止まっている位置からしか測れない）。待つ間の最初の列だけは、値を見て預かる。
impl<P: ServoPort> MotionSink for ServoRunner<P> {
    /// 1点の指示。時間の上限まで動いて止まる。
    fn admit(&mut self, request: &MotionRequest<'_>) -> Result<(), Rejection> {
        self.check_available()?;
        if self.held.is_some() || !self.is_clear {
            return Err(self.refuse_for_touch());
        }
        let from = self.port.last_position();
        if let Err(rejection) = check_command_delta(from, request.target, &self.port.limits()) {
            self.carried.record_rejection(rejection);
            return Err(rejection);
        }
        self.start(request, Course::Single)
    }

    fn admit_plan(&mut self, request: &PlanRequest) -> Result<(), Rejection> {
        self.check_available()?;
        if self.held.is_some() {
            return Err(self.refuse_for_touch());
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
        if self.is_clear {
            return self.start_plan(request);
        }
        self.held = Some(Held {
            request: *request,
            since_ms: self.polled_at_ms,
        });
        self.is_first_unsent = false;
        Ok(())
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
            self.is_first_unsent = false;
        }
        Ok(applied)
    }

    fn discard_held(&mut self) {
        if self.held.take().is_some() {
            self.held_discards = self.held_discards.saturating_add(1);
        }
    }

    /// **戻さない停止。**休みの間に呼ばれても同じで、預かった列も捨てる。止め終えた後は何もしない。
    fn stop(&mut self) -> Result<(), P::StopError> {
        self.gate.latch();
        self.discard_held();
        if self.needs_resume && !self.stop_latch.is_pending() {
            return Ok(());
        }
        self.stop_port()
    }
}
