//! Piの`play_motion`とdebugの指示が同じ入口（[`MotionSink`]）へ届く共通の関数と、
//! `tick`のエラーで必ず`stop`を呼ぶ関数。
//!
//! [`crate::safety::ServoRunner`]と、host testの[`LimiterSink`]が[`MotionSink`]を実装する。
//! **このmoduleは値を持たない。**名前→点の列の表と、`speed`・`repeat`の上限は呼び出し側が渡す
//! （値はPROTO-TBD-008とHW-TBD-010の後）。sinkが無い（`None`）ときは、catalogが空でないbuildでも`UnknownMotion`で拒否する。

use crate::protocol::PlayMotion;

use crate::safety::{
    AdmittedTarget, Applied, CommandSource, DebugRefusal, Limiter, LimiterCounters, MotionDecision,
    MotionDispatch, MotionPlan, MotionRequest, MotionSession, Rejection, Waypoint,
};

/// 点の列を動かす要求。名前は列が持つ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanRequest {
    /// 点の列。
    pub plan: MotionPlan,
    /// 列を繰り返す回数。
    pub repeat: u32,
    /// commandの出所。
    pub source: CommandSource,
}

impl PlanRequest {
    /// 列の1点を目標にする要求。
    #[must_use]
    pub const fn at(&self, point: Waypoint) -> MotionRequest<'static> {
        MotionRequest {
            name: self.plan.name(),
            target: point.target,
            source: self.source,
        }
    }
}

/// `play_motion`の`speed`と`repeat`の上限（`PROTO-TBD-008`）。
///
/// **`speed`は範囲を検査するだけで、動きの速さを変えない。**速さは`Limiter`と点の列が決める。
/// ACKが成功でも、`speed`の値で速さは変わらない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayLimits {
    speed_max: f32,
    repeat_max: u32,
}

impl PlayLimits {
    /// 上限から作る。`speed_max`が有限の正の数でない、または`repeat_max`が0なら`None`。
    #[must_use]
    pub fn new(speed_max: f32, repeat_max: u32) -> Option<Self> {
        (speed_max.is_finite() && speed_max > 0.0 && repeat_max > 0).then_some(Self {
            speed_max,
            repeat_max,
        })
    }

    /// `speed`が`0`より大きく上限以下で、`repeat`が1以上で上限以下か。
    ///
    /// # Errors
    ///
    /// 外れていれば[`Rejection::PlayOutOfRange`]。
    pub fn check(self, command: &PlayMotion) -> Result<(), Rejection> {
        let speed = command.speed.get();
        if speed > 0.0 && speed <= self.speed_max && (1..=self.repeat_max).contains(&command.repeat)
        {
            Ok(())
        } else {
            Err(Rejection::PlayOutOfRange)
        }
    }
}

/// motion commandを`Limiter::admit`へ通す入口。Piとdebugは同じ実装へ届く。
pub trait MotionSink {
    /// 1点の指示（debug）。`Limiter::admit`の結果をそのまま返す。出力はしない。
    ///
    /// # Errors
    ///
    /// `Limiter::admit`のreject、またはsinkが新しいcommandを受けられない状態でのreject。
    fn admit(&mut self, request: &MotionRequest<'_>) -> Result<(), Rejection>;

    /// 点の列（Piの`play_motion`）。出力はしない。
    ///
    /// # Errors
    ///
    /// [`MotionSink::admit`]と同じ。列のどれかの点か全体の時間が制限を外れるときも、動かさずに拒む。
    fn admit_plan(&mut self, request: &PlanRequest) -> Result<(), Rejection>;

    /// ここへ渡す前の検査（[`PlayLimits`]）での拒否を、[`MotionSink::counters`]に加える。
    fn record_refusal(&mut self, rejection: Rejection);

    /// 累計counter（`status`の`servo.limiter`へ渡す）。
    fn counters(&self) -> LimiterCounters;
}

/// host test用の[`MotionSink`]。`Limiter`と受理したtargetを持つ。**時間を見ず、列は最初の点だけを受ける。**
#[derive(Debug)]
pub struct LimiterSink {
    limiter: Limiter,
    target: Option<AdmittedTarget>,
    refused: LimiterCounters,
}

impl LimiterSink {
    /// `Limiter`を所有して作る。
    #[must_use]
    pub fn new(limiter: Limiter) -> Self {
        Self {
            limiter,
            target: None,
            refused: LimiterCounters::default(),
        }
    }

    /// 最後に受理したtarget。
    #[must_use]
    pub const fn target(&self) -> Option<AdmittedTarget> {
        self.target
    }
}

impl MotionSink for LimiterSink {
    fn admit(&mut self, request: &MotionRequest<'_>) -> Result<(), Rejection> {
        self.target = Some(self.limiter.admit(request)?);
        Ok(())
    }

    fn admit_plan(&mut self, request: &PlanRequest) -> Result<(), Rejection> {
        self.admit(&request.at(request.plan.first()))
    }

    fn record_refusal(&mut self, rejection: Rejection) {
        self.refused.record_rejection(rejection);
    }

    fn counters(&self) -> LimiterCounters {
        self.refused.saturating_add(self.limiter.counters())
    }
}

/// Piから受けた`play_motion`1件（envelopeの`sid`・`id`）。
#[derive(Debug, Clone, Copy)]
pub struct PiMotion<'a> {
    /// envelopeの`sid`。
    pub sid: u32,
    /// envelopeの`id`。
    pub id: u32,
    /// payload。
    pub command: &'a PlayMotion,
}

/// Piの`play_motion`を`MotionDispatch::handle`へ通し、受理したものを`sink`へ渡す。
///
/// `resolve`は名前から点の列を引く表である（`PlayMotion`は角度を持たない）。引けなければ
/// `UnknownMotion`。`limits`か`sink`が`None`でも`UnknownMotion`で拒否する（動かさない）。
pub fn admit_pi(
    dispatch: &mut MotionDispatch,
    session: MotionSession,
    motion: PiMotion<'_>,
    limits: Option<PlayLimits>,
    resolve: impl FnOnce(&str) -> Option<MotionPlan>,
    sink: Option<&mut dyn MotionSink>,
) -> MotionDecision {
    let PiMotion { sid, id, command } = motion;
    dispatch.handle(session, sid, id, command, |command| {
        let (Some(sink), Some(limits), Some(plan)) = (sink, limits, resolve(&command.name)) else {
            return Err(Rejection::UnknownMotion);
        };
        if let Err(rejection) = limits.check(command) {
            sink.record_refusal(rejection);
            return Err(rejection);
        }
        sink.admit_plan(&PlanRequest {
            plan,
            repeat: command.repeat,
            source: CommandSource::Pi,
        })
    })
}

/// debugの指示を`MotionDispatch::handle_debug`へ通し、受理したものを`sink`へ渡す。
/// `sink`が`None`なら`UnknownMotion`で拒否する。
///
/// # Errors
///
/// `handle_debug`の拒否。
pub fn admit_debug(
    dispatch: &MotionDispatch,
    session_established: bool,
    name: &str,
    target: f32,
    sink: Option<&mut dyn MotionSink>,
) -> Result<(), DebugRefusal> {
    dispatch.handle_debug(session_established, name, target, |request| {
        sink.ok_or(Rejection::UnknownMotion)?.admit(request)
    })
}

/// [`drive_tick`]が駆動する対象。
pub trait Drive {
    /// `tick`の失敗。
    type TickError;
    /// `stop`の失敗。
    type StopError;

    /// 1 tick進める。`Some`は出力した値の報告（[`Applied`]。出力の口が、出力に成功した後に`Setpoint`を消費して作る約束であり、型では強制しない）。
    ///
    /// # Errors
    ///
    /// 出力できず、以後も出さない失敗。
    fn tick(&mut self) -> Result<Option<Applied>, Self::TickError>;

    /// 受けたがまだ始めていないmotionを捨てる。出力も、動いているmotionも変えない。
    fn discard_held(&mut self);

    /// 出力を止める。
    ///
    /// # Errors
    ///
    /// 止められなかった失敗。
    fn stop(&mut self) -> Result<(), Self::StopError>;
}

/// [`drive_tick`]の結果。
#[derive(Debug)]
pub enum DriveOutcome<T, S> {
    /// 出力しなかった（targetが無い、または間引いた）。
    Idle,
    /// 出力した。値は出した値の報告である。
    Output(Applied),
    /// `tick`が失敗したので`stop`を呼んだ。**`stop`の失敗は握りつぶさずここに残す。**
    Stopped {
        /// `tick`の失敗。
        tick_error: T,
        /// `stop`の結果。
        stop: Result<(), S>,
    },
}

/// `tick`を1回呼び、失敗したら**必ず**`stop`を呼ぶ。
pub fn drive_tick<D: Drive>(drive: &mut D) -> DriveOutcome<D::TickError, D::StopError> {
    match drive.tick() {
        Ok(None) => DriveOutcome::Idle,
        Ok(Some(applied)) => DriveOutcome::Output(applied),
        Err(tick_error) => DriveOutcome::Stopped {
            tick_error,
            stop: drive.stop(),
        },
    }
}

/// `stop`の結果を握りつぶさず記録する。**失敗している間は「止めた」と言わない。**
///
/// `stop`が失敗した（duty を0へ戻せなかった）後に、次の`stop`を無条件の成功にすると、
/// 出力が残ったまま「止めた」と読める。呼び出し側は、[`StopLatch::is_pending`]の間は`stop`を
/// 成功するまで試し直し、結果を[`StopLatch::record`]へ渡す。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StopLatch {
    pending: bool,
    failures: u32,
}

impl StopLatch {
    /// 失敗の記録が無い状態で作る。
    #[must_use]
    pub const fn new() -> Self {
        Self {
            pending: false,
            failures: 0,
        }
    }

    /// `stop`1回の結果を記録する。失敗は数え、成功は`pending`を下ろす。
    pub fn record<E>(&mut self, result: &Result<(), E>) {
        if result.is_err() {
            self.pending = true;
            self.failures = self.failures.saturating_add(1);
        } else {
            self.pending = false;
        }
    }

    /// 直近の`stop`が失敗したままか（試し直しが要る）。
    #[must_use]
    pub const fn is_pending(&self) -> bool {
        self.pending
    }

    /// `stop`の失敗の累計。
    #[must_use]
    pub const fn failures(&self) -> u32 {
        self.failures
    }
}
