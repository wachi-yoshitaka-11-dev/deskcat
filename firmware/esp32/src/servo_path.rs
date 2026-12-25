//! 製品buildで、Piの`play_motion`とdebugの指示、`tick`／`stop`、`status`の`servo.limiter`が通る経路。
//!
//! 動かす・休ませる・止める判断は`deskcat_core::safety::ServoRunner`が持つ（host testがある）。
//! ここが持つのは、[`LimitedServo`]と[`Stopped`]の持ち替え（[`LimitedServoPort`]）と、値の置き場だけである。
//!
//! **値は[`LINK_LOSS_TIMEOUT_MS`]・[`TOUCH_CLEAR_MS`]・[`TOUCH_MAX_READ_GAP_MS`]・[`MAX_HOLD_MS`]・[`play_limits`]のほかは持たない。**制限・制御周期・初期位置・動きの時間・点の列は、HW-TBD-010／011／019／020と
//! PROTO-TBD-008が決まるまで`None`であり、[`product`]は`None`を返す（`LimitedServo`を作らない）。[`output_off_at_start`]も`None`を返し、
//! LEDC timer・channel・GPIO27を設定しない。**この経路の中で、サーボ出力を有効にする
//! 条件（`servo-safety-limits.md`の`サーボ出力を有効化してよい条件`）を変えない。**
//!
//! 動きの終わりと時間の上限と、途中で画面に触れたか、触れたか読めなくなって止めた後は、休みが過ぎれば`resume`する。通信断・sessionの置き換え・`tick`の失敗・
//! `stop`の失敗の後は`resume`せず、ESP32を起動し直すまで動かない。`stop`が失敗した間は、成功するまで試し直す。
//!
//! # 起動の順（値が全部決まった後）
//!
//! 1. [`output_off_at_start`]が、`main()`の初めにLEDCをduty 0で設定する。前の起動がdutyを残したままresetしても、LCDやI2Cの
//!    初期化を待たずに止めるためである。
//! 2. main taskをtask watchdogへ登録する。
//! 3. `crate::servo_task`が、登録できたときだけ[`ServoPath`]を作り、首のthreadを起こして、そのthreadも登録する。できなければ手放す。最初の出力は、起動の休みの後に受けた動きからである。
//!
//! **GPIO27。**1より前は、このfirmwareは設定しない。1では、ESP-IDF v5.5.3の`ledc_channel_config`（`ledc.c`）が、duty 0を
//! 書いてからpinをLEDCへつなぐ。新しいdutyが効くのは次のPWM周期からなので、前の起動のdutyが残っていれば、古いpulseが1回出うる。
//! 1が失敗したら、信号が残っている恐れがある（`servo_output_off_failed`）。人が電源を切る。**resetから1までの出力は、codeからは
//! 決まらず、実機で確かめていない**（`crate::servo`のmodule docの「実機での実現は保証しない」）。

// 製品buildは`product()`が`None`を返すため、`ServoPath`の中身は呼ばれない。
#![allow(dead_code)]

#[cfg(deskcat_product_mode)]
use deskcat_core::safety::HoldLimits;
use deskcat_core::safety::{
    is_run_shorter_than_link_loss, Applied, ControlPeriod, LimiterCounters, MotionCatalog,
    MotionPlan, MotionRequest, OutputTiming, PlayLimits, Rejection, RunLimits, ServoLimits,
    ServoPort, ServoRunner,
};
#[cfg(deskcat_product_mode)]
use esp_idf_svc::hal::{
    gpio::Gpio27,
    ledc::{CHANNEL0, TIMER0},
};
use esp_idf_svc::sys::EspError;

#[cfg(deskcat_product_mode)]
use crate::servo::Sg90;
use crate::servo::{LimitedServo, LimitedServoError, Stopped, TickError};
#[cfg(deskcat_product_mode)]
use crate::task_wdt::ServoPermit;

/// 製品buildの制御周期の公称（ms）。**firmwareの制御周期であり、servoの実測値ではない。TBD。**
pub const CONTROL_PERIOD_NOMINAL_MS: Option<u32> = None;
/// 製品buildの制御周期の許容幅（ms）。TBD。
pub const CONTROL_PERIOD_TOLERANCE_MS: Option<u32> = None;

/// Piからの受信が途切れたと判定するまでの時間（ms。HW-TBD-017）。
///
/// 7000 msは、EXP-066で測った定常の到着の間隔の最大（3380 ms、Piが1000 msごとに送る条件）の約2倍である。
/// 根拠の水準はAとして扱い、満たすのは下限側（誤って断と判定しない側）だけである。`HW-TBD-020`の
/// 連続動作時間の上限（[`MAX_ON_MS`]）がこれより短くなければ、buildを失敗させる
/// （`docs/hardware/servo-safety-limits.md`の「動作制限」）。
/// 見張りは`hello`でPi sessionが確立してから始める（`PiLink`）。判定は首のthreadが行う（`crate::servo_task`）。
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

/// 1回の動きの時間の上限（ms。HW-TBD-020）。TBD。上限より長くなる分は`deskcat_core::safety::run_gate`のmodule doc。
pub const MAX_ON_MS: Option<u32> = None;
/// 動きの後に必ず取る休み（ms。HW-TBD-020）。TBD。
pub const MIN_REST_MS: Option<u32> = None;
const _: () = assert!(
    is_run_shorter_than_link_loss(MAX_ON_MS, LINK_LOSS_TIMEOUT_MS),
    "MAX_ON_MS must be shorter than LINK_LOSS_TIMEOUT_MS"
);

/// 首を動かし始める前に、画面に触れていない状態が続くことを求める時間（ms）。[`ServoRunner::new`]へ渡す。
///
/// **暫定の一般値であり、安全制限ではない。この値があっても出力は有効にならない**（[`product`]は`None`のまま）。
/// なぞっている間に接触の判定は短く切れるので、離れた判定ですぐ始めると、撫でている途中で動き出す。
/// 実機で、撫でている間に判定が切れる長さの最大を数え、それより長くする。長いほど、手を離してから動くまでが遅れる。
pub const TOUCH_CLEAR_MS: u32 = 1000;

/// 触れていない状態が続いているとみなす、接触の読みの間隔の上限（ms）。[`ServoRunner::new`]へ渡す。
///
/// **暫定の一般値であり、安全制限ではない。この値があっても出力は有効にならない**（[`product`]は`None`のまま）。
/// 始める前なら数え直すだけだが、**動いている間に読みがこれより古くなったら止める**（main loopが固まったときも、これで止まる）。
/// 接触の読みの間は、読む間隔20 ms、2つの周にまたがる処理（109 ms × 2）、待ちの切り上げ10 msの和で、最大248 msと見積もった。
/// 109 msは`max_read_gap_ms`（`crate::health`）の観測した最大である（EXP-066）。touchの読み出しとLEDの更新を含まないbuildの
/// 記録から計算したもので、上限の保証ではない。実機で、touchを読む製品buildの`max_read_gap_ms`の2倍＋30 msが収まるかを見て決め直す。
/// 長いほど、間に触れて離れた手を見落としやすい。短すぎると、数え直しが続いて首が動き始めず、動いても途中で止まる。
pub const TOUCH_MAX_READ_GAP_MS: u32 = 250;
const _: () = assert!(TOUCH_MAX_READ_GAP_MS < TOUCH_CLEAR_MS);

/// 触れている間に受けた動きを、預かってから捨てるまでの時間（ms）。[`ServoRunner::new`]へ渡す。
///
/// **暫定の一般値であり、安全制限ではない。この値があっても出力は有効にならない**（[`product`]は`None`のまま）。過ぎたら動かさないだけである。`PROTO-TBD-013`が決まれば、その値に替える。
/// 実機で、撫で始めてから手を離すまでの長さを数えて確かめる。短すぎると、長く撫でた後に首を振らない。
pub const MAX_HOLD_MS: u32 = 10_000;
const _: () = assert!(MAX_HOLD_MS > TOUCH_CLEAR_MS);

/// 動きの時間の上限と休み。**どちらかの値が無い間は`None`**（`ServoPath`を作れない）。
#[must_use]
pub fn run_limits() -> Option<RunLimits> {
    RunLimits::new(MAX_ON_MS?, MIN_REST_MS?)
}

/// 可動域・速度・加速度・単一commandの最大変化量（HW-TBD-010／011／020）。TBD。
#[must_use]
pub fn servo_limits() -> Option<ServoLimits> {
    None
}

/// 起動時の初期位置（HW-TBD-019）。TBD。
pub const INITIAL_POSITION: Option<f32> = None;

/// `play_motion`の`speed`と`repeat`の上限（PROTO-TBD-008）。
///
/// **暫定の値であり、この値があっても出力は有効にならない**（[`product`]と[`resolve_plan`]は`None`のまま）。`speed`は正規化した値の
/// 全体を許す。検査だけで、速さを変えない。繰り返しは点の列に書けるので、`repeat`は1とする。どちらも、時間の上限を延ばさない。
#[must_use]
pub fn play_limits() -> Option<PlayLimits> {
    PlayLimits::new(1.0, 1)
}

/// Piの`play_motion`の名前から点の列を引く表。**表は無い**（PROTO-TBD-008とHW-TBD-010の後）。
#[must_use]
pub fn resolve_plan(_name: &str) -> Option<MotionPlan> {
    None
}

/// 受けるmotion名。**空であり、どの動きも断る**（PROTO-TBD-008）。`crate::pi_link`の入口と`Limiter`が同じ表を使う。
/// 名前を足すときは、[`resolve_plan`]にも足す。
#[must_use]
pub fn motion_catalog() -> MotionCatalog {
    MotionCatalog::empty()
}

/// [`ServoPath`]を作るのに要る値の全部。
struct Values {
    limits: ServoLimits,
    period: ControlPeriod,
    run: RunLimits,
    initial_position: f32,
    catalog: MotionCatalog,
}

/// **1つでも決まっていなければ`None`。**名前が1つも無いときも同じである。
fn values() -> Option<Values> {
    let catalog = motion_catalog();
    if catalog.is_empty() {
        return None;
    }
    Some(Values {
        limits: servo_limits()?,
        period: control_period()?,
        run: run_limits()?,
        initial_position: INITIAL_POSITION?,
        catalog,
    })
}

/// [`ServoPath`]を作るのに要る値が揃っているか。
#[must_use]
pub fn has_values() -> bool {
    values().is_some()
}

/// `main()`の初めに、LEDCをduty 0で設定する（module docの「起動の順」）。**値が無い間は`None`を返し、LEDCにもGPIO27にも触れない。**
/// 失敗したら`None`を返す（servoを動かさない）。**信号が止まったとは限らない。**
#[cfg(deskcat_product_mode)]
pub fn output_off_at_start(
    timer: TIMER0<'static>,
    channel: CHANNEL0<'static>,
    pin: Gpio27<'static>,
) -> Option<Sg90<'static>> {
    values()?;
    Sg90::new(timer, channel, pin)
        .inspect_err(|err| log::error!("servo_output_off_failed error={err}. servoは動かさない。前の信号が残っている恐れがある"))
        .ok()
}

/// 製品buildが持つ`ServoPath`。**値が無い間は`None`（`LimitedServo`を作らない）。**
///
/// `permit`は借りるだけである（この後、首のthreadが自分の登録に使う）。
/// 作らなかった`Sg90`は、dropでLEDCを止める。
#[cfg(deskcat_product_mode)]
#[must_use]
pub fn product(servo: Option<Sg90<'static>>, permit: &ServoPermit) -> Option<ServoPath<'static>> {
    let servo = servo?;
    let values = values()?;
    let port = LimitedServoPort::new(
        servo,
        permit,
        values.limits,
        values.period,
        values.catalog,
        values.initial_position,
    )
    .map_err(|(_, err)| log::error!("servo_disabled reason=limits error={err}"))
    .ok()?;
    let hold = HoldLimits {
        clear_ms: TOUCH_CLEAR_MS,
        max_read_gap_ms: TOUCH_MAX_READ_GAP_MS,
        max_hold_ms: MAX_HOLD_MS,
    };
    ServoRunner::new(port, values.run, hold)
        .map_err(|_| log::error!("servo_disabled reason=run_limit_too_short"))
        .ok()
}

/// 製品buildの出力の経路。
pub type ServoPath<'d> = ServoRunner<LimitedServoPort<'d>>;

enum State<'d> {
    Running(LimitedServo<'d>),
    Stopped(Stopped<'d>),
    /// `stop`と`resume`の途中の一時的な状態。
    Taken,
}

/// [`LimitedServo`]と[`Stopped`]を持ち替える、[`ServoPort`]の実装。**判断を持たない。**
pub struct LimitedServoPort<'d> {
    state: State<'d>,
    limits: ServoLimits,
    period: ControlPeriod,
    catalog: MotionCatalog,
    /// 最後の`stop`のときの再開の位置。`stop`の前は起動時の初期位置。
    last_position: f32,
    /// 最後の`stop`の直前の`Limiter`の累計（`Limiter`は`stop`で捨てるため）。
    counters_at_stop: LimiterCounters,
}

#[cfg(deskcat_product_mode)]
impl<'d> LimitedServoPort<'d> {
    /// `LimitedServo`を作って包む。引数は、[`ServoPermit`]のほかは[`LimitedServo::new`]と同じで、**この時点では何も出力しない。**
    /// 印を求めるので、watchdogに登録せずにこの口を作るcodeはcompileできない。
    ///
    /// # Errors
    ///
    /// [`LimitedServo::new`]と同じ。
    pub fn new(
        servo: Sg90<'d>,
        _permit: &ServoPermit,
        limits: ServoLimits,
        period: ControlPeriod,
        catalog: MotionCatalog,
        initial_position: f32,
    ) -> Result<Self, (Sg90<'d>, LimitedServoError)> {
        let servo = LimitedServo::new(servo, limits, period, catalog.clone(), initial_position)?;
        Ok(Self {
            state: State::Running(servo),
            limits,
            period,
            catalog,
            last_position: initial_position,
            counters_at_stop: LimiterCounters::default(),
        })
    }
}

impl ServoPort for LimitedServoPort<'_> {
    type TickError = TickError;
    type StopError = EspError;
    type ResumeError = LimitedServoError;

    fn limits(&self) -> ServoLimits {
        self.limits
    }

    fn timing(&self) -> OutputTiming {
        // 正の有限の値で、`as`は飽和する。f32の誤差での切り上げは、間隔を1 ms長く見積もるだけである。
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let tick_ms = (self.period.longest_s() * 1000.0).ceil() as u32;
        OutputTiming {
            interval_ms: tick_ms.saturating_mul(crate::config::SERVO_OUTPUT_DECIMATION_TICKS),
            settle_ms: crate::config::SERVO_DUTY_SETTLE_MS,
        }
    }

    fn retarget(&mut self, request: &MotionRequest<'_>) -> Result<(), Rejection> {
        match &mut self.state {
            State::Running(servo) => servo.admit(request),
            State::Stopped(_) | State::Taken => Err(Rejection::Busy),
        }
    }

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
                self.last_position = stopped.resume_position();
                self.state = State::Stopped(stopped);
                result
            }
            State::Stopped(mut stopped) => {
                let result = stopped.retry_stop();
                self.state = State::Stopped(stopped);
                result
            }
            State::Taken => Ok(()),
        }
    }

    fn resume(&mut self) -> Result<(), LimitedServoError> {
        match core::mem::replace(&mut self.state, State::Taken) {
            State::Stopped(stopped) => {
                match LimitedServo::resume(stopped, self.limits, self.period, self.catalog.clone())
                {
                    Ok(servo) => {
                        self.state = State::Running(servo);
                        Ok(())
                    }
                    Err((stopped, err)) => {
                        self.state = State::Stopped(stopped);
                        Err(err)
                    }
                }
            }
            other => {
                self.state = other;
                Ok(())
            }
        }
    }

    fn last_position(&self) -> f32 {
        self.last_position
    }

    fn counters(&self) -> LimiterCounters {
        match &self.state {
            State::Running(servo) => servo.counters(),
            State::Stopped(_) | State::Taken => self.counters_at_stop,
        }
    }
}
