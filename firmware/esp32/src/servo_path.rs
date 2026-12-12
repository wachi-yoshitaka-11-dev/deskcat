//! 製品buildで、Piの`play_motion`とdebugの指示、`tick`／`stop`、`status`の`servo.limiter`が通る経路。
//!
//! **値は[`LINK_LOSS_TIMEOUT_MS`]のほかは持たない。**制限・制御周期・初期位置・name→targetの表は、HW-TBD-010／011／019／020と
//! PROTO-TBD-008が決まるまで`None`であり、[`product`]は`None`を返す（`LimitedServo`を作らない。
//! `Sg90`も、LEDC timer・channel・GPIO27も取らない）。**この経路の中で、サーボ出力を有効にする
//! 条件（`servo-safety-limits.md`の`サーボ出力を有効化してよい条件`）を変えない。**
//!
//! `stop`の後は[`ServoPath`]を`Stopped`のままにし、`resume`しない（再開は人の承認の後の別の手順）。
//! `stop`が失敗した間は`Stopped`でも止まったと扱わず、成功するまで`stop`を試し直す（[`ServoPath::stop_pending`]）。

// 製品buildは`product()`が`None`を返すため、`ServoPath`の中身は呼ばれない。
#![allow(dead_code)]

use deskcat_core::safety::{
    Applied, ControlPeriod, Drive, LimiterCounters, MotionRequest, MotionSink, Rejection, StopLatch,
};
use esp_idf_svc::sys::EspError;

use crate::servo::{LimitedServo, Stopped, TickError};

/// 製品buildの制御周期の公称（ms）。**firmwareの制御周期であり、servoの実測値ではない。TBD。**
pub const CONTROL_PERIOD_NOMINAL_MS: Option<u32> = None;
/// 製品buildの制御周期の許容幅（ms）。TBD。
pub const CONTROL_PERIOD_TOLERANCE_MS: Option<u32> = None;

/// Piからの受信が途切れたと判定するまでの時間（ms。HW-TBD-017）。
///
/// 7000 msは、EXP-066で測った定常の到着の間隔の最大（3380 ms、Piが1000 msごとに送る条件）の約2倍である。
/// 根拠の水準はAとして扱い、満たすのは下限側（誤って断と判定しない側）だけである。上限側（`HW-TBD-020`の
/// 連続動作時間の上限より十分短いこと）は、servo出力の有効化の前に確かめる
/// （`docs/hardware/servo-safety-limits.md`の「通信断時動作」）。
/// 見張りは`boot`のACKでsessionが確立してから始める（`PiLink`）。
///
/// 何を「受信」とみなすか（heartbeatの方式。PROTO-TBD-010）は案であり、`PiLink`の仮置きである。
pub const LINK_LOSS_TIMEOUT_MS: Option<u32> = Some(7_000);

/// `tick`を刻む周期（ms）。**公称と許容幅の両方が決まるまで`None`**（`ControlPeriod`が作れない間は刻まない）。
#[must_use]
pub fn tick_period_ms() -> Option<u32> {
    control_period()?;
    CONTROL_PERIOD_NOMINAL_MS
}

/// 製品buildの`ControlPeriod`。値が無い間は`None`。
#[must_use]
pub fn control_period() -> Option<ControlPeriod> {
    let nominal = CONTROL_PERIOD_NOMINAL_MS?;
    let tolerance = CONTROL_PERIOD_TOLERANCE_MS?;
    ControlPeriod::new(nominal as f32 / 1000.0, tolerance as f32 / 1000.0).ok()
}

/// Piの`play_motion`の名前からtargetを引く表。**表は無い**（PROTO-TBD-008とHW-TBD-010の後）。
#[must_use]
pub fn resolve_target(_name: &str) -> Option<f32> {
    None
}

/// 製品buildが持つ`ServoPath`。**値が無い間は`None`（`LimitedServo`を作らない）。**
#[must_use]
pub fn product() -> Option<ServoPath<'static>> {
    None
}

enum State<'d> {
    Running(LimitedServo<'d>),
    Stopped(Stopped<'d>),
    /// `stop`の途中の一時的な状態。
    Taken,
}

/// `LimitedServo`を所有し、`MotionSink`と`Drive`を実装する。
pub struct ServoPath<'d> {
    state: State<'d>,
    /// `stop`の直前の`Limiter`の累計（`Limiter`は`stop`で捨てるため）。
    counters_at_stop: LimiterCounters,
    /// `stop`の失敗の記録。失敗している間は、`stop`を成功するまで試し直す。
    stop_latch: StopLatch,
    /// `admit`が一度でも`Ok`を返したか。立てるのは`admit`の`Ok`の所だけで、戻す経路は無い
    /// （ESP32の起動し直しでだけ消える）。新しいPi sessionで止めるかの判定に使う。
    has_admitted: bool,
}

impl<'d> ServoPath<'d> {
    /// 作った`LimitedServo`を渡して作る。
    #[must_use]
    pub fn new(servo: LimitedServo<'d>) -> Self {
        Self {
            state: State::Running(servo),
            counters_at_stop: LimiterCounters::default(),
            stop_latch: StopLatch::new(),
            has_admitted: false,
        }
    }

    /// `admit`が一度でも`Ok`を返したか（Piと出力の口のdebugの経路を問わない）。一度も無ければ、
    /// 出力は一度も動いていない。
    #[must_use]
    pub fn has_admitted(&self) -> bool {
        self.has_admitted
    }

    /// `stop`の後か。
    #[must_use]
    pub fn is_stopped(&self) -> bool {
        !matches!(self.state, State::Running(_))
    }

    /// 直近の`stop`が失敗したままか（dutyを0へ戻せていない可能性がある）。
    #[must_use]
    pub fn stop_pending(&self) -> bool {
        self.stop_latch.is_pending()
    }

    /// `stop`の失敗の累計。
    #[must_use]
    pub fn stop_failures(&self) -> u32 {
        self.stop_latch.failures()
    }
}

impl MotionSink for ServoPath<'_> {
    fn admit(&mut self, request: &MotionRequest<'_>) -> Result<(), Rejection> {
        match &mut self.state {
            State::Running(servo) => {
                let admitted = servo.admit(request);
                self.has_admitted |= admitted.is_ok();
                admitted
            }
            // `stop`の後は新しい動作を始めない。
            State::Stopped(_) | State::Taken => Err(Rejection::Busy),
        }
    }

    fn counters(&self) -> LimiterCounters {
        match &self.state {
            State::Running(servo) => servo.counters(),
            State::Stopped(_) | State::Taken => self.counters_at_stop,
        }
    }
}

impl Drive for ServoPath<'_> {
    type TickError = TickError;
    type StopError = EspError;

    fn tick(&mut self) -> Result<Option<Applied>, TickError> {
        match &mut self.state {
            State::Running(servo) => servo.tick(),
            State::Stopped(_) | State::Taken => Ok(None),
        }
    }

    fn stop(&mut self) -> Result<(), EspError> {
        match core::mem::replace(&mut self.state, State::Taken) {
            State::Running(servo) => {
                self.counters_at_stop = servo.counters();
                let (stopped, result) = servo.stop();
                self.stop_latch.record(&result);
                self.state = State::Stopped(stopped);
                result
            }
            // 失敗した`stop`は、成功するまで試し直す。成功した後は何もしない。
            State::Stopped(mut stopped) => {
                let result = if self.stop_latch.is_pending() {
                    let retried = stopped.retry_stop();
                    self.stop_latch.record(&retried);
                    retried
                } else {
                    Ok(())
                };
                self.state = State::Stopped(stopped);
                result
            }
            State::Taken => {
                self.state = State::Taken;
                Ok(())
            }
        }
    }
}
