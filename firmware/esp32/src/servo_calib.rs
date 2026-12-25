//! サーボの校正build（`bench-servo-calib-18` feature付きのbuildだけが持つ）。
//!
//! **動作は、このmodule（codeとこのdoc）を正とする。**[servo-safety-limits.md](../../../docs/hardware/servo-safety-limits.md)の
//! `#18の校正（案）`の`校正buildの仕様（案）`節が持つのは、回ごとの実行承認が決める値の決め方と、人が窓で使う決まりである
//! （**値の決め方と人の決まりは、ここへ写さない**）。人が窓で使う動作を変えるときは、同じPull Requestで同節の`動作`も直す。
//!
//! 実機では[EXP-060](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md)で通した（通しの10動作）。host testは無い（firmware crateはhostで動かせない）。
//! 回ごとの実行承認（`承認の状態`の項目6の(c)）なしに、このbuildで駆動しない。手順・停止基準は`docs/hardware/servo-safety-limits.md`の
//! `手順・停止基準・受け入れ条件`節による。
//!
//! # 加速度のlog（`accel-log-18` feature）
//!
//! `accel-log-18`を足したbuildだけが、`crate::accel_log_18`の別threadで加速度のraw sampleをlogへ出す（サーボの振動の材料。
//! servoの制御・limiter・露出・停止の動作と順序は変えない）。足すのは、`run`の中の起動（`session`の前）と停止の伝達（`session`の後）、
//! `run_motion`の`servo_calib_18_motion_clock`の1行（`stop`の後に出す）だけである。このfeatureのbuildだけがI2Cを持つ（下の「持たないもの」の例外）。
//!
//! # touch（`XPT2046`）
//!
//! 起動のたびに、`GO18`を待つ前に、LCDへ行く線を使わない向きに保ってから（[`hold_lcd_lines_idle`]）、`crate::touch::IdleTouch`を作り、`TOUCH-CS`をHighに保つ。
//! 失敗しても`touch_device_new_failed`のlogを出して続ける。`GO18`は止めないので、人がlogを見て、servo電源を入れずにUSBを抜く
//! （`docs/hardware/servo-safety-limits.md`の段3の`各通電の前に真であること`）。
//!
//! # 持たないもの
//!
//! Pi link（`crate::boot_session`、UART1）、heartbeat、health snapshot、I2C（`accel-log-18`のbuildを除く）、LCD、NVSを持たない。
//! `main.rs`の`servo_calib`用の`main`は、識別のlogを出してから[`run`]を呼ぶだけである。
//! **heartbeatとI2Cを持たない（I2Cは`accel-log-18`のbuildだけが持つ。上の「加速度のlog」）**。
//!
//! # servoを駆動する型
//!
//! [`crate::servo::LimitedServo`]（`Limiter`を通る）だけで出力する。
//!
//! # 値
//!
//! 値は`crate::config`の`SERVO_CALIB_18_*`が持つ。**どれも`None`であり、1つでも`None`のbuildは
//! 下の定数の評価でcompileが止まる**（`config::calib_18_required`）。回ごとの実行承認が決めた値を
//! `Some(..)`で書いたものが、その回のfirmwareの版になる。
//!
//! # 実装が選んだこと
//!
//! - **limiterの`Cap`のhard boundは承認値と同じ値にする**（位置範囲と同じ。`Limiter`は`Cap::hard`を読まない）。
//! - **`LimitedServo`は、次のcommandを待つ間も持つ**（`new`または`resume`で作ったもの。`admit`は出力せず、
//!   拒否してもdutyに触れない）。**`stop`（dutyを0にする）は、動作の終わりと回の終わりだけで呼ぶ**。動作の終わりの
//!   `stop`の後は、すぐ`resume`で作り直して次のcommandを待つ（tickの履歴を持ち越すと、間隔が許容幅の外になりlatchするため）。
//! - **`position_min_deg`／`position_max_deg`は、そのcommandの開始位置を含む。**
//! - **診断と拒否のlog**: `servo_calib_18_command_refused`（拒否の記録。`reason=`は`Refusal::name`が出す名前）、
//!   `servo_calib_18_limiter_counters`（動作中のcommandでは、counterの値を`stop`の前に取り、logは`stop`の後に出す。dutyを先に0にするため）、`servo_calib_18_tick_trace`・`servo_calib_18_wake_trace`（診断用。各tickの時刻と、待ちから戻った時刻。下の「時刻の記録」）、`servo_calib_18_refusals_dropped`（動作中に拒否した行のlogが溜める上限を超えた件数）、`servo_calib_18_motion_interrupted`（途中で終えたcommandの`motion_done`と同じ項目。`reason=`は`session_end`と同じ）。`session_end`の
//!   `reason=`は、`stop`、`end`、`max_commands`、`max_session`、`fault`、`stop_failed`、
//!   `console_failed`、`limits_rejected`のどれかである。
//! - **tickの間隔は、`delay_ms(公称周期)`で刻む。**`FreeRtos::delay_ms`はtick単位（`CONFIG_FREERTOS_HZ`。
//!   生成された`sdkconfig`で100なら10 ms）で待つ。最初のtickの前に1 tick待って、tickの境に揃えてから刻む。
//!   実機での間隔は[EXP-059](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md)で測った（commandごとに`tick_min_ms`／`tick_max_ms`をlogに出す。`CONTROL_PERIOD_TOLERANCE_MS`を
//!   決めるための値である）。
//! - **main taskをtask watchdogへ登録する**（`sdkconfig.defaults`の`CONFIG_ESP_TASK_WDT_PANIC=y`と組で、main taskが止まったまま
//!   LEDCが最後のdutyを出し続けることを、timeout（sdkconfigの値）で限る）。**登録は`Sg90::new`の後**であり、`GO18`を待つ間（期限が無い）は登録しない。
//!   登録後の待ちは`IDLE_POLL_MS`（20 ms）・制御周期・tick単位の待ちだけで、`session`・`run_motion`・`ended`の各loopの周ごとに餌付けする。
//!   tickの間隔の実測は18.44〜21.55 ms（EXP-059）で、timeout（既定5 s）より2桁小さい。実機の通し（10動作）で誤ってresetしないことは[EXP-060](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md)の(A)で確かめた。**calibがhangしたときに止まることは確かめていない。**
//! - **LEDCへの出力は、N tickに1回へ間引く**（`config::SERVO_OUTPUT_DECIMATION_TICKS`、#915 の間引きの決定。Nは`servo_calib_18_confirmed`の
//!   `output_decimation_ticks=`に出す。回ごとの実行承認の値ではない）。`Limiter`は出力するtickでだけ進み、窓（最後の出力からの時間）の間隔で制限する（`servo.rs`のmodule doc）。**`position_deg`・`position_min_deg`・
//!   `position_max_deg`・`reached`の判定・`stop`の後の位置は、出力したtickの位置だけで更新する**（間引いたtickには位置が作られない）。
//!   したがって`reached`は、出力した位置が`REACHED_TOLERANCE_DEG`の内側に`REACHED_TICKS`回続いたとき（出力の数で数える）である。
//!   **出力したtickは`servo_calib_18_output_trace`（`tick=`：`tick_trace`の何番目か、0始まり）で分かる。**そのtickの
//!   `after_tick_us − at_us`が、`set_duty`を含む`tick`の時間である。**busy-waitが消えたことの確認は、段0でこれが全部小さいことを
//!   実機側が見て行う**（閾値の案は`servo-safety-limits.md`の「#18の校正（案）」に書いた。PCでは確かめていない）。
//! - **時刻の記録（`servo_calib_18_tick_trace`・`servo_calib_18_wake_trace`）。**`tick_min_ms`／`tick_max_ms`は最小と最大だけで、
//!   どの周が伸びたかが分からないため、`motion_start`からの時刻（µs）を固定長の配列へ残し、`stop`の後にlogへ出す。
//!   `tick_trace`（`at_us=`）は各tickの時刻で、基準のtickと間隔の検査でrejectしたtickも含む。時刻は、このloopが`servo.tick()`を呼ぶ
//!   直前に取った`Instant`であり、`LimitedServo::tick`が中で取る`Instant`とは別の値である（ずれの大きさは測っていない）。`wake_trace`（`woke_us=`）は
//!   待ち（最初の`delay_ms(1)`、各周の`delay_ms(公称周期)`、残りを待つ`delay_ms`）から戻った直後の時刻で、間隔が伸びたときに
//!   「待ちから戻るのが遅れた」のか「戻った後のconsoleの処理などで時間を使った」のかを分ける。
//!   さらに、どこで時間を使ったかを分けるため、`servo_calib_18_phase_trace`（`after_tick_us=`：`servo.tick()`が返った直後、
//!   `pre_delay_us=`：`delay_ms`を呼ぶ直前。それぞれ`tick_trace`と`wake_trace`と同じ番号で対になる。`tick()`が失敗した周の
//!   `after_tick_us`も残る）と、`servo_calib_18_stop_trace`（`stop_pre_us=`：`stop`の直前、`stop_post_us=`：`stop`の直後。どれも`motion_start`からの経過時間（µs））を出す。
//!   起動時には`servo_calib_18_thread_info`（main taskとconsole読み取りthreadのcore・名前など）を1回出す。**tick数
//!   （`xTaskGetTickCount`）とtaskの優先度の実値は出さない**（取るには`unsafe`のFFIが要る。tickの境は`wake_trace`の時刻から分かる）。
//!   **診断のための記録であり、limiterの判定・許容・出力の順序は変えない。**配列は`run_motion`のstackに置くので、長さは
//!   `TRACE_CAPACITY_MAX`で切る。溢れた分は数だけ残す。
//! - **露出の期限（`EXPOSURE_MS`）は、周の始めで判定する。厳密な上限ではない。**期限の前の最後の周で、
//!   通常の待ち（`delay_ms(公称周期)`。tick単位へ切り上げる）、consoleの処理、判定の後のtick1回（limiterの計算と
//!   PWMの設定）の分だけ、期限を超えうる。残りが公称周期以下になった周は、tickの整数倍へ切り下げた時間だけ待って止める。
//! - **`MAX_ACCELERATION_DEG_S2`と速度上限・制御周期の組み合わせが`acceleration_bound_conceded`を立てないことは、
//!   この実装では確かめていない。**`Limiter::step`のdocは、許容幅の内側で立たないとする（`deskcat_core::safety`の
//!   `tests/safety_trajectory.rs`の組み合わせで1度も立たなかった）が、この校正buildの値で確かめた試験は無い。
//!   立てば`TickError::AccelerationConceded`でlatchし、回を終える（出力しない）。

use std::ops::ControlFlow;
use std::rc::Rc;
use std::time::{Duration, Instant};

use deskcat_core::safety::{
    drain::drain_bounded, parse_debug_line, Cap, CommandSource, ControlPeriod, LimiterCounters,
    LimitsError, MotionCatalog, MotionRequest, PositionRange, Rejection, ServoLimits,
};
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::gpio::{Input, InputPin, Output, OutputPin, PinDriver, Pull};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::spi::{config::DriverConfig, SpiDriver};
use esp_idf_svc::hal::task::watchdog::WatchdogSubscription;
use esp_idf_svc::sys::EspError;

use crate::config::{self, calib_18_required};
use crate::debug_motion::{ConsoleEvent, DebugConsole};
use crate::servo::{exact_pulse_width_us_for_angle, LimitedServo, Sg90, Stopped};
use crate::task_wdt;
use crate::touch::IdleTouch;

const APPROVED_MIN_DEG: f32 = calib_18_required(config::SERVO_CALIB_18_APPROVED_MIN_DEG);
const APPROVED_MAX_DEG: f32 = calib_18_required(config::SERVO_CALIB_18_APPROVED_MAX_DEG);
const START_DEG: f32 = calib_18_required(config::SERVO_CALIB_18_START_DEG);
const NEUTRAL_DEG: f32 = calib_18_required(config::SERVO_CALIB_18_NEUTRAL_DEG);
const MAX_STEP_DEG: f32 = calib_18_required(config::SERVO_CALIB_18_MAX_STEP_DEG);
const MAX_VELOCITY_DEG_S: f32 = calib_18_required(config::SERVO_CALIB_18_MAX_VELOCITY_DEG_S);
const REACHED_TOLERANCE_DEG: f32 = calib_18_required(config::SERVO_CALIB_18_REACHED_TOLERANCE_DEG);
const MAX_ACCELERATION_DEG_S2: f32 =
    calib_18_required(config::SERVO_CALIB_18_MAX_ACCELERATION_DEG_S2);
const CONTROL_PERIOD_NOMINAL_MS: u32 =
    calib_18_required(config::SERVO_CALIB_18_CONTROL_PERIOD_NOMINAL_MS);
const CONTROL_PERIOD_TOLERANCE_MS: u32 =
    calib_18_required(config::SERVO_CALIB_18_CONTROL_PERIOD_TOLERANCE_MS);
const EXPOSURE_MS: u32 = calib_18_required(config::SERVO_CALIB_18_EXPOSURE_MS);
const MAX_COMMANDS: u32 = calib_18_required(config::SERVO_CALIB_18_MAX_COMMANDS);
const MIN_COMMAND_INTERVAL_MS: u32 =
    calib_18_required(config::SERVO_CALIB_18_MIN_COMMAND_INTERVAL_MS);
const MAX_SESSION_S: u32 = calib_18_required(config::SERVO_CALIB_18_MAX_SESSION_S);
/// LEDCへの出力を間引く間隔（制御周期の数）。**回ごとの実行承認の値ではなく、設計の定数**
/// （`config::SERVO_OUTPUT_DECIMATION_TICKS`、#915 の間引きの決定）。
const OUTPUT_DECIMATION_TICKS: u32 = config::SERVO_OUTPUT_DECIMATION_TICKS;

// Nの下限の必要条件（`N × 制御周期 ≥ PWMの周期 × 2`）。十分条件は検査できない（`config::decimation_meets_pwm_floor`のdoc）。
const _: () = assert!(
    config::decimation_meets_pwm_floor(
        OUTPUT_DECIMATION_TICKS,
        CONTROL_PERIOD_NOMINAL_MS,
        config::SERVO_PWM_FREQUENCY_HZ
    ),
    "SERVO_OUTPUT_DECIMATION_TICKS × 制御周期がPWMの周期の2倍に満たない（LEDCの更新の遅れの必要条件）"
);

/// 人間がUART0のconsoleへ入力して、servoを動かしてよいと確かめる語。
const CONFIRM_TOKEN: &str = "GO18";
/// [`CONFIRM_TOKEN`]の確認として受ける行の長さの上限（byte）。超える行は`too_long`で捨てる。
const CONFIRM_MAX_LINE_BYTES: usize = 16;
/// catalogの唯一のmotion名。
const MOTION_NAME: &str = "calib";
/// consoleを待つ間（動いていないとき）の周期（ms）。人が打つ行を読むためだけの値で、
/// 安全要件の5項目に効かない。
const IDLE_POLL_MS: u32 = 20;
/// 「目標へ着いた」と判定するのに要る、続けて収まる**出力の数**（間引いた`tick`は数えない）。
const REACHED_TICKS: u32 = 2;

/// 回の終わりの後、再起動まで持ち続けるもの。dropするとLEDCがGPIO27をlowへ固定する
/// （`Sg90::stop`のdoc）ので、手放さない。
enum Held {
    /// `LimitedServo::new`が拒否した。
    Servo(Sg90<'static>),
    /// `stop`の後。
    Stopped(Stopped<'static>),
}

/// 受けた行の種類。大文字小文字を区別する。
#[derive(Debug, PartialEq)]
enum Command<'a> {
    Stop,
    End,
    Motion { name: &'a str, target: f32 },
    Unknown,
}

fn classify(line: &str) -> Command<'_> {
    match line.trim() {
        "STOP" => Command::Stop,
        "END" => Command::End,
        other => match parse_debug_line(other) {
            Ok(motion) => Command::Motion {
                name: motion.name,
                target: motion.target,
            },
            Err(_) => Command::Unknown,
        },
    }
}

/// 拒否の理由。名前は`deskcat_core::safety::Rejection`の変数名をそのまま出し、校正buildが足す3つを足す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refusal {
    Limiter(Rejection),
    UnknownCommand,
    RateLimited,
    ExceedsMaxStep,
}

impl Refusal {
    fn name(self) -> String {
        match self {
            Self::Limiter(rejection) => format!("{rejection:?}"),
            Self::UnknownCommand => "UnknownCommand".to_owned(),
            Self::RateLimited => "RateLimited".to_owned(),
            Self::ExceedsMaxStep => "ExceedsMaxStep".to_owned(),
        }
    }
}

/// `MOTION calib <deg>`を、`Limiter`へ渡す前に判定する（motion名、最短間隔、最大変化量の順。`Busy`は
/// 動いている間の判定であり、[`run_motion`]が持つ）。
///
/// `since_last_end`は前のcommandの終了からの経過（最初のcommandは`None`）、`position`は直前に出した位置
/// （回の最初は`START_DEG`）。
fn precheck(
    name: &str,
    target: f32,
    since_last_end: Option<Duration>,
    position: f32,
) -> Result<(), Refusal> {
    if name != MOTION_NAME {
        return Err(Refusal::Limiter(Rejection::UnknownMotion));
    }
    if since_last_end
        .is_some_and(|elapsed| elapsed < Duration::from_millis(MIN_COMMAND_INTERVAL_MS.into()))
    {
        return Err(Refusal::RateLimited);
    }
    // NaNは比べて偽になり、この後の`LimitedServo::admit`（`NonFiniteTarget`）へ進む。
    if (target - position).abs() > MAX_STEP_DEG {
        return Err(Refusal::ExceedsMaxStep);
    }
    Ok(())
}

fn build_limits() -> Result<(ServoLimits, ControlPeriod), LimitsError> {
    // hard boundは承認値と同じ値にする（module doc）。
    let position = PositionRange::new(
        APPROVED_MIN_DEG,
        APPROVED_MIN_DEG,
        APPROVED_MAX_DEG,
        APPROVED_MAX_DEG,
    )?;
    let limits = ServoLimits::new(
        position,
        NEUTRAL_DEG,
        Cap::new(MAX_VELOCITY_DEG_S, MAX_VELOCITY_DEG_S, "max_velocity")?,
        Cap::new(
            MAX_ACCELERATION_DEG_S2,
            MAX_ACCELERATION_DEG_S2,
            "max_acceleration",
        )?,
        Cap::new(MAX_STEP_DEG, MAX_STEP_DEG, "max_step")?,
    )?;
    let period = ControlPeriod::new(
        CONTROL_PERIOD_NOMINAL_MS as f32 / 1000.0,
        CONTROL_PERIOD_TOLERANCE_MS as f32 / 1000.0,
    )?;
    Ok((limits, period))
}

/// 回の途中で変わる値。
struct State {
    /// 受理したcommandの数。
    accepted: u32,
    /// 直前に出した位置（角度規約の度）。回の最初は`START_DEG`。
    position: f32,
    /// 前のcommandが終わった時刻。
    last_command_end: Option<Instant>,
}

/// 起動時に1回、main taskのcore・名前と、threadを作るときの既定の優先度・`CONFIG_FREERTOS_HZ`を出す（診断用）。
/// **main taskの優先度そのものは出さない**（取るには`unsafe`のFFIが要り、この crate は`forbid(unsafe_code)`）。
/// `spawn_priority`は、次に作るthreadの既定の設定であり、いま走っているtaskの優先度ではない。
fn log_main_thread_info() {
    let current = std::thread::current();
    let spawn_priority = esp_idf_svc::hal::task::thread::ThreadSpawnConfiguration::get()
        .map_or_else(|| "none".to_owned(), |conf| conf.priority.to_string());
    log::info!(
        "servo_calib_18_thread_info thread=main name={:?} core={:?} spawn_priority={spawn_priority} freertos_hz={}",
        current.name(),
        esp_idf_svc::hal::cpu::core(),
        esp_idf_svc::sys::CONFIG_FREERTOS_HZ,
    );
}

/// 校正buildの入口。**戻らない。**
pub fn run() -> ! {
    // **ここまでGPIO27を設定しない**（`GO18`の入力を受けるまで、`Sg90::new`を呼ばない）。
    let peripherals = Peripherals::take().expect("Peripherals::take must succeed exactly once");
    // `run`は戻らないので、`TOUCH-CS`のHighは再起動まで保たれる。pinは`docs/hardware/gpio-assignment.md`の`信号inventory`に従う
    // （`LCD-SCLK`=18、`LCD-MOSI`=23、`LCD-MISO`=19、`TOUCH-CS`=21）。
    // LCDへ行く残りの4本は、SPIを始める前に決める。
    let _lcd_lines = hold_lcd_lines_idle(
        peripherals.pins.gpio22,
        peripherals.pins.gpio16,
        peripherals.pins.gpio17,
        peripherals.pins.gpio4,
    )
    .inspect_err(|err| log::error!("touch_device_new_failed stage=lcd_lines error={err}"));
    let _touch = SpiDriver::new(
        peripherals.spi3,
        peripherals.pins.gpio18,
        peripherals.pins.gpio23,
        Some(peripherals.pins.gpio19),
        &DriverConfig::new(),
    )
    .and_then(|bus| IdleTouch::with_shared_bus(Rc::new(bus), peripherals.pins.gpio21))
    .inspect_err(|err| log::error!("touch_device_new_failed error={err}"));
    let console = DebugConsole::start();
    log_main_thread_info();

    match wait_for_confirmation(&console) {
        Ok(()) => {}
        Err(err) => {
            // 動かさずに終える。再起動まで何も受けない（consoleも読まない）。
            log::error!("servo_calib_18_confirmation_failed error={err}");
            park();
        }
    }

    let started = Instant::now();
    log::info!(
        "servo_calib_18_confirmed approved_min_deg={APPROVED_MIN_DEG} approved_max_deg={APPROVED_MAX_DEG} \
         start_deg={START_DEG} neutral_deg={NEUTRAL_DEG} max_step_deg={MAX_STEP_DEG} \
         max_velocity_deg_s={MAX_VELOCITY_DEG_S} reached_tolerance_deg={REACHED_TOLERANCE_DEG} \
         max_acceleration_deg_s2={MAX_ACCELERATION_DEG_S2} \
         control_period_nominal_ms={CONTROL_PERIOD_NOMINAL_MS} \
         control_period_tolerance_ms={CONTROL_PERIOD_TOLERANCE_MS} exposure_ms={EXPOSURE_MS} \
         max_commands={MAX_COMMANDS} min_command_interval_ms={MIN_COMMAND_INTERVAL_MS} \
         max_session_s={MAX_SESSION_S} output_decimation_ticks={OUTPUT_DECIMATION_TICKS}"
    );

    let servo = match Sg90::new(
        peripherals.ledc.timer0,
        peripherals.ledc.channel0,
        peripherals.pins.gpio27,
    ) {
        Ok(servo) => servo,
        Err(err) => {
            log::error!("servo_calib_18_limits_rejected error=Sg90::new failed: {err}");
            ended(&console, None, None);
        }
    };

    // main taskをtask watchdogへ登録する（`crate::task_wdt::register_main_task`）。
    // **`Sg90::new`の後、`session`の前**であり、`GO18`を待つ間（人を待つ。期限が無い）は登録していない。
    // 登録後の待ちは、全て`IDLE_POLL_MS`・制御周期・数tickの待ちであり、各loopの周ごとに`feed`する。
    // 登録できなければ、servoを動かさずに終える（`servo`をdropするとLEDCがGPIO27をlowへ固定する）。
    // 設定は`TWDTConfig::new()`＝sdkconfigの値（timeout、`CONFIG_ESP_TASK_WDT_PANIC`）である。ここでtimeoutを決めない。
    let mut twdt = None;
    let mut wdt = match task_wdt::register_main_task(&mut twdt, peripherals.twdt) {
        Ok(wdt) => wdt,
        Err(err) => {
            log::error!(
                "servo_calib_18_wdt_unavailable error={err}. main taskはtask watchdogに未登録で、servoを動かさずに終える"
            );
            drop(servo);
            ended(&console, None, None);
        }
    };

    // 加速度のlog（`accel-log-18`）。**`session`の前**に別threadで始める。起こせなくても、servoは動かす（`crate::accel_log_18::start`のdoc）。
    #[cfg(feature = "accel-log-18")]
    let accel_log = crate::accel_log_18::start(
        peripherals.i2c0,
        peripherals.pins.gpio25,
        peripherals.pins.gpio26,
        started,
        Duration::from_secs(MAX_SESSION_S.into()),
    );

    let held = session(servo, &console, started, &mut wdt);
    // 回が終わったら、加速度のlogのthreadへ終わりを伝える（待たない）。
    #[cfg(feature = "accel-log-18")]
    if let Some(accel_log) = &accel_log {
        accel_log.stop();
    }
    ended(&console, Some(held), Some(&mut wdt))
}

/// [`hold_lcd_lines_idle`]が持ち続けるpin。前は`LCD-CS`・`LCD-RST`、後ろは`LCD-DC`・`LCD-BL`。
type HeldLcdLines = (
    [PinDriver<'static, Input>; 2],
    [PinDriver<'static, Output>; 2],
);

/// LCDを使わないこのbuildで、LCDへ行く`LCD-CS`・`LCD-RST`をHighに、`LCD-DC`・`LCD-BL`をLowに保つ。
///
/// `LCD-DC`は外部pullが無く、何もしないと、LCDを挿したままの構成で`ILI9341`の入力が浮き続ける。
///
/// **`LCD-CS`と`LCD-RST`は出力にせず、入力と内部pull-upにする。**`PinDriver`は出力にした後でしかHighにできず、
/// 出力にした瞬間にLowが出る（`docs/hardware/gpio-assignment.md`の`LCD-CS`行は、出力にする前にinactiveにすると決めている）。
///
/// 返り値をdropするとこの保持が外れるので、`run`が持ち続ける。
fn hold_lcd_lines_idle(
    cs: impl InputPin + 'static,
    rst: impl InputPin + 'static,
    dc: impl OutputPin + 'static,
    bl: impl OutputPin + 'static,
) -> Result<HeldLcdLines, EspError> {
    let pulled_up = [
        PinDriver::input(cs, Pull::Up)?,
        PinDriver::input(rst, Pull::Up)?,
    ];
    let mut low = [PinDriver::output(dc)?, PinDriver::output(bl)?];
    for line in &mut low {
        line.set_low()?;
    }
    log::info!("lcd_lines_idle cs=22_pull_up rst=16_pull_up dc=17_low bl=4_low");
    Ok((pulled_up, low))
}

/// task watchdogを餌付けする。失敗は握りつぶさずlogへ出す。
fn feed(wdt: &mut WatchdogSubscription<'_>) {
    if let Err(err) = wdt.feed() {
        log::error!("servo_calib_18_wdt_feed_failed error={err}");
    }
}

/// 何もせず待ち続ける。
fn park() -> ! {
    loop {
        FreeRtos::delay_ms(1000);
    }
}

/// 回の終わりの後。届いた行は、logに出して捨てる（動かさない）。
fn ended(
    console: &DebugConsole,
    held: Option<Held>,
    mut wdt: Option<&mut WatchdogSubscription<'_>>,
) -> ! {
    // 手放さない（`Held`のdoc）。
    let _held = held;
    loop {
        if let Some(wdt) = wdt.as_deref_mut() {
            feed(wdt);
        }
        match console.try_recv() {
            Some(ConsoleEvent::Line(line)) => {
                log::info!("servo_calib_18_ignored_after_end len={}", line.len());
            }
            Some(ConsoleEvent::TooLong(len)) => {
                log::info!("servo_calib_18_ignored_after_end len={len}");
            }
            Some(ConsoleEvent::Empty) => {
                log::info!("servo_calib_18_ignored_after_end len=0");
            }
            Some(ConsoleEvent::NotUtf8(len)) => {
                log::info!("servo_calib_18_ignored_after_end len={len}");
            }
            Some(ConsoleEvent::ReadFailed(err)) => {
                log::error!("servo_calib_18_console_failed error={err}");
            }
            None => FreeRtos::delay_ms(IDLE_POLL_MS),
        }
    }
}

/// `GO18`（完全一致）を待つ。期限は置かない。
fn wait_for_confirmation(console: &DebugConsole) -> Result<(), String> {
    log::warn!(
        "servo_calib_18_waiting_for_confirmation token={CONFIRM_TOKEN}. \
         servo電源を入れ、立ち会いを確かめてから、このconsoleへ{CONFIRM_TOKEN}と入力して改行する"
    );
    if !console.is_running() {
        return Err("console read thread could not be started".to_owned());
    }
    loop {
        match console.try_recv() {
            None => FreeRtos::delay_ms(IDLE_POLL_MS),
            Some(ConsoleEvent::Line(line)) => {
                if line == CONFIRM_TOKEN {
                    return Ok(());
                }
                let reason = if line.len() > CONFIRM_MAX_LINE_BYTES {
                    "too_long"
                } else {
                    "mismatch"
                };
                log::warn!("servo_calib_18_confirmation_rejected reason={reason}");
            }
            Some(ConsoleEvent::TooLong(_)) => {
                log::warn!("servo_calib_18_confirmation_rejected reason=too_long");
            }
            Some(ConsoleEvent::Empty) => {
                log::warn!("servo_calib_18_confirmation_rejected reason=mismatch");
            }
            Some(ConsoleEvent::NotUtf8(len)) => {
                let reason = if len > CONFIRM_MAX_LINE_BYTES {
                    "too_long"
                } else {
                    "mismatch"
                };
                log::warn!("servo_calib_18_confirmation_rejected reason={reason}");
            }
            Some(ConsoleEvent::ReadFailed(err)) => return Err(err),
        }
    }
}

/// 回を進める。回が終わったら、持ち続けるものを返す。
fn session(
    servo: Sg90<'static>,
    console: &DebugConsole,
    started: Instant,
    wdt: &mut WatchdogSubscription<'_>,
) -> Held {
    let (limits, period) = match build_limits() {
        Ok(built) => built,
        Err(err) => {
            log::error!("servo_calib_18_limits_rejected error={err}");
            return Held::Servo(servo);
        }
    };
    let mut ready = match LimitedServo::new(
        servo,
        limits,
        period,
        MotionCatalog::new([MOTION_NAME]),
        START_DEG,
    ) {
        Ok(ready) => ready,
        Err((servo, err)) => {
            log::error!("servo_calib_18_limits_rejected error={err}");
            return Held::Servo(servo);
        }
    };
    let mut state = State {
        accepted: 0,
        position: START_DEG,
        last_command_end: None,
    };
    let max_session = Duration::from_secs(MAX_SESSION_S.into());

    // 受理する数が0なら、1件も受けずに終える。
    if MAX_COMMANDS == 0 {
        return finish(ready, "max_commands", None, &state);
    }

    loop {
        feed(wdt);
        if started.elapsed() >= max_session {
            return finish(ready, "max_session", None, &state);
        }
        let Some(event) = console.try_recv() else {
            FreeRtos::delay_ms(IDLE_POLL_MS);
            continue;
        };
        let line = match event {
            ConsoleEvent::Line(line) => line,
            ConsoleEvent::TooLong(_) => {
                refuse(Refusal::UnknownCommand, "too_long");
                continue;
            }
            ConsoleEvent::Empty => {
                refuse(Refusal::UnknownCommand, "empty");
                continue;
            }
            ConsoleEvent::NotUtf8(_) => {
                refuse(Refusal::UnknownCommand, "not_utf8");
                continue;
            }
            ConsoleEvent::ReadFailed(err) => {
                log::error!("servo_calib_18_console_failed error={err}");
                return finish(ready, "console_failed", Some(err), &state);
            }
        };
        match classify(&line) {
            Command::Stop => return finish(ready, "stop", None, &state),
            Command::End => return finish(ready, "end", None, &state),
            Command::Unknown => refuse(Refusal::UnknownCommand, &format!("{line:?}")),
            Command::Motion { name, target } => {
                let since_last_end = state.last_command_end.map(|end| end.elapsed());
                if let Err(refusal) = precheck(name, target, since_last_end, state.position) {
                    refuse(refusal, &format!("{line:?}"));
                    continue;
                }
                let request = MotionRequest {
                    name,
                    target,
                    source: CommandSource::Debug,
                };
                if let Err(rejection) = ready.admit(&request) {
                    refuse(Refusal::Limiter(rejection), &format!("{line:?}"));
                    continue;
                }
                state.accepted += 1;
                log::info!(
                    "servo_calib_18_command_accepted n={} target_deg={target}",
                    state.accepted
                );
                match run_motion(console, ready, target, &mut state, started, wdt) {
                    Motion::Next(next) => ready = next,
                    Motion::Ended(held) => return held,
                }
            }
        }
    }
}

/// 時刻を残す配列の長さの絶対の上限（件）。**配列は`run_motion`のstack（mainのtask）に5本置くので、`EXPOSURE_MS`などの
/// 値によらず、stackを使い切らないようにする**（1本 = この数 × 4 byte）。安全要件の5項目に効かない。
const TRACE_CAPACITY_MAX: usize = 64;
/// 時刻を残す配列の長さ（件）。最短の間隔（公称周期 − 許容）で`EXPOSURE_MS`が尽きるまでのtick数に、
/// 基準tickと期限の判定の揺れの余裕を足した値を、`TRACE_CAPACITY_MAX`で切る。
/// 溢れた分は数だけ残す。公称周期が許容以下の値でも評価が止まらないよう、分母は1以上にする。
const TRACE_CAPACITY: usize = {
    let shortest_ms = CONTROL_PERIOD_NOMINAL_MS.saturating_sub(CONTROL_PERIOD_TOLERANCE_MS);
    let shortest_ms = if shortest_ms == 0 { 1 } else { shortest_ms };
    let wanted = (EXPOSURE_MS / shortest_ms) as usize + 8;
    if wanted < TRACE_CAPACITY_MAX {
        wanted
    } else {
        TRACE_CAPACITY_MAX
    }
};
/// `servo_calib_18_tick_trace`／`servo_calib_18_wake_trace`の1行に出す時刻の数。1行が長くなりすぎないための値で、
/// 安全要件の5項目に効かない。
const TRACE_PER_LINE: usize = 16;

/// `motion_start`からの時刻（µs）の列。診断用（module docの「時刻の記録」）。
struct Trace {
    at_us: [u32; TRACE_CAPACITY],
    len: usize,
    /// 上限を超えて残さなかった件数。
    dropped: u32,
}

impl Trace {
    const fn new() -> Self {
        Self {
            at_us: [0; TRACE_CAPACITY],
            len: 0,
            dropped: 0,
        }
    }

    fn record(&mut self, elapsed: Duration) {
        self.record_raw(u32::try_from(elapsed.as_micros()).unwrap_or(u32::MAX));
    }

    /// 時刻ではない値（`servo_calib_18_output_trace`のtickの番号）を残す。
    fn record_raw(&mut self, value: u32) {
        if let Some(slot) = self.at_us.get_mut(self.len) {
            *slot = value;
            self.len += 1;
        } else {
            self.dropped = self.dropped.saturating_add(1);
        }
    }

    /// logへ出す。1行に`TRACE_PER_LINE`個まで。`first=`はその行の最初の時刻の通し番号（0始まり）。
    /// `name`は行の名前、`key`は時刻の項目名。
    fn log(&self, name: &str, key: &str, n: u32) {
        if self.len == 0 {
            log::info!("{name} n={n} count=0 dropped={}", self.dropped);
            return;
        }
        for (line, chunk) in self.at_us[..self.len].chunks(TRACE_PER_LINE).enumerate() {
            let values = chunk
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(",");
            log::info!(
                "{name} n={n} count={} dropped={} first={} {key}={values}",
                self.len,
                self.dropped,
                line * TRACE_PER_LINE,
            );
        }
    }
}

/// 動作中の1周あたりに取り出すconsoleの事象の上限（件）。queueの深さ（`debug_motion::EVENT_QUEUE_CAPACITY`＝16）と同じで、
/// 満杯のqueueを1周で空にできる。入力が続いても期限の確認が遅れない値で、servoの安全制限の値ではない
/// （出力は`Limiter`だけが出す）。
const MAX_CONSOLE_EVENTS_PER_TICK: usize = 16;

/// 動作中に拒否した行のlogを、`stop`の後まで溜める上限（件）。上限のないallocationを避けるための値で、
/// 安全要件の5項目に効かない。超えた分は件数だけ数える。
const DEFERRED_MAX: usize = 16;

/// 動作中に拒否した行（`stop`の後にlogへ出す）。
#[derive(Default)]
struct Deferred {
    kept: Vec<(Refusal, String)>,
    /// 上限を超えて溜めなかった件数。
    dropped: u32,
}

fn defer(deferred: &mut Deferred, refusal: Refusal, detail: impl FnOnce() -> String) {
    if deferred.kept.len() < DEFERRED_MAX {
        deferred.kept.push((refusal, detail()));
    } else {
        deferred.dropped = deferred.dropped.saturating_add(1);
    }
}

/// `servo_calib_18_limiter_counters`を出す。
fn log_limiter_counters(n: u32, counters: LimiterCounters) {
    log::info!(
        "servo_calib_18_limiter_counters n={n} clamped_position={} clamped_step={} clamped_velocity={} \
         clamped_braking={} clamped_acceleration={} acceleration_bound_conceded={} \
         rejected_invalid_payload={} rejected_out_of_range={}",
        counters.clamped_position,
        counters.clamped_step,
        counters.clamped_velocity,
        counters.clamped_braking,
        counters.clamped_acceleration,
        counters.acceleration_bound_conceded,
        counters.rejected_invalid_payload,
        counters.rejected_out_of_range,
    );
}

fn refuse(refusal: Refusal, detail: &str) {
    log::warn!(
        "servo_calib_18_command_refused reason={} line={detail}",
        refusal.name()
    );
}

/// 1 commandの動作の結果。
enum Motion {
    /// 次のcommandを待てる（`stop`の後、`resume`で作り直した）。
    Next(LimitedServo<'static>),
    /// 回が終わった。
    Ended(Held),
}

/// 受理した目標へ動かす。
fn run_motion(
    console: &DebugConsole,
    mut servo: LimitedServo<'static>,
    target: f32,
    state: &mut State,
    session_started: Instant,
    wdt: &mut WatchdogSubscription<'_>,
) -> Motion {
    let period = Duration::from_millis(CONTROL_PERIOD_NOMINAL_MS.into());
    let exposure = Duration::from_millis(EXPOSURE_MS.into());
    let max_session = Duration::from_secs(MAX_SESSION_S.into());
    let n = state.accepted;

    let motion_start = Instant::now();
    let mut position = state.position;
    let mut position_min = position;
    let mut position_max = position;
    let mut last_tick_at: Option<Instant> = None;
    let mut tick_min: Option<Duration> = None;
    let mut tick_max: Option<Duration> = None;
    let mut reached_ticks = 0_u32;
    // tickを呼ぶ直前の時刻と、待ち（`delay_ms`）から戻った直後の時刻（診断用）。
    let mut tick_trace = Trace::new();
    let mut wake_trace = Trace::new();
    // `servo.tick()`が返った直後の時刻と、`delay_ms`を呼ぶ直前の時刻（診断用。それぞれ`tick_trace`と`wake_trace`と同じ番号で対になる）。
    let mut after_tick_trace = Trace::new();
    let mut pre_delay_trace = Trace::new();
    // LEDCへ出力したtickの番号（`tick_trace`の何番目か。0始まり）。間引いた出力のうち、どのtickが出力かを分ける。
    let mut output_trace = Trace::new();
    let mut tick_index = 0_u32;
    // 回を途中で終える理由と、その詳細。
    let mut interrupted: Option<(&'static str, Option<String>)> = None;
    let mut done_reason: Option<&'static str> = None;
    // 動作中に受けて拒否した行。`stop`の後にlogへ出す。
    let mut deferred = Deferred::default();

    // tickの境へ揃えてから最初のtick（基準を取るだけで、出力しない）を呼ぶ（module doc）。
    pre_delay_trace.record(motion_start.elapsed());
    FreeRtos::delay_ms(1);
    wake_trace.record(motion_start.elapsed());

    while interrupted.is_none() && done_reason.is_none() {
        feed(wdt);
        // (a) console。動いている間に受けるのは`STOP`だけで、それ以外は拒否する。拒否のlogは、`stop`の後に出す
        // （logの時間だけdutyが残らないように）。
        // 1周あたりの取り出しは`MAX_CONSOLE_EVENTS_PER_TICK`件までにする。入力が続いてqueueが空にならなくても、
        // 露出とsessionの期限の確認へ戻る。残りはqueueに残り、`STOP`も次の周に届く（捨てない）。
        drain_bounded(
            MAX_CONSOLE_EVENTS_PER_TICK,
            || console.try_recv(),
            |event| {
                match event {
                    ConsoleEvent::Line(line) => match classify(&line) {
                        Command::Stop => {
                            interrupted = Some(("stop", None));
                            return ControlFlow::Break(());
                        }
                        Command::End => {
                            defer(&mut deferred, Refusal::Limiter(Rejection::Busy), || {
                                format!("{line:?}")
                            })
                        }
                        Command::Motion { name, .. } => {
                            let refusal = if name == MOTION_NAME {
                                Refusal::Limiter(Rejection::Busy)
                            } else {
                                Refusal::Limiter(Rejection::UnknownMotion)
                            };
                            defer(&mut deferred, refusal, || format!("{line:?}"));
                        }
                        Command::Unknown => defer(&mut deferred, Refusal::UnknownCommand, || {
                            format!("{line:?}")
                        }),
                    },
                    ConsoleEvent::TooLong(_) => {
                        defer(&mut deferred, Refusal::UnknownCommand, || {
                            "too_long".to_owned()
                        })
                    }
                    ConsoleEvent::Empty => defer(&mut deferred, Refusal::UnknownCommand, || {
                        "empty".to_owned()
                    }),
                    ConsoleEvent::NotUtf8(_) => {
                        defer(&mut deferred, Refusal::UnknownCommand, || {
                            "not_utf8".to_owned()
                        })
                    }
                    ConsoleEvent::ReadFailed(err) => {
                        interrupted = Some(("console_failed", Some(err)));
                        return ControlFlow::Break(());
                    }
                }

                ControlFlow::Continue(())
            },
        );
        if interrupted.is_none() && session_started.elapsed() >= max_session {
            interrupted = Some(("max_session", None));
        }
        if interrupted.is_some() {
            break;
        }

        // 期限は、周の始めで判定する。達していれば、tickせず（新しい位置を出さず）に終える。前の周の待ち
        // （tick単位へ切り上げる）とconsoleの処理で、期限を過ぎていることがある。判定の後のtick1回
        // （limiterの計算とPWMの設定）の間も、期限を超えうる。
        if motion_start.elapsed() >= exposure {
            done_reason = Some("exposure_elapsed");
            break;
        }

        // (b) tick。
        let now = Instant::now();
        tick_trace.record(now.duration_since(motion_start));
        if let Some(previous) = last_tick_at.replace(now) {
            let interval = now.duration_since(previous);
            tick_min = Some(tick_min.map_or(interval, |min| min.min(interval)));
            tick_max = Some(tick_max.map_or(interval, |max| max.max(interval)));
        }
        let tick_result = servo.tick();
        after_tick_trace.record(motion_start.elapsed());
        let this_tick = tick_index;
        tick_index = tick_index.saturating_add(1);
        match tick_result {
            // 何も出力しなかった（targetが無い、基準のtick、または間引いたtick）。位置は最後に出力した値のままにする。
            Ok(None) => {}
            Ok(Some(applied)) => {
                output_trace.record_raw(this_tick);
                // 出力したtickの位置だけを「出した位置」とする（間引いたtickでは`Limiter`は進まず、`Setpoint`も作られない）。
                position = applied.position();
                position_min = position_min.min(position);
                position_max = position_max.max(position);
                if (position - target).abs() <= REACHED_TOLERANCE_DEG {
                    reached_ticks += 1;
                } else {
                    reached_ticks = 0;
                }
            }
            Err(err) => {
                interrupted = Some(("fault", Some(err.to_string())));
                break;
            }
        }
        if reached_ticks >= REACHED_TICKS {
            done_reason = Some("reached");
        } else {
            // 次のtickの前に露出が尽きるなら、tickせず、残りだけ待って止める
            // （`EXPOSURE_MS`は厳密な上限ではない。期限は周の始めで判定するので、通常の待ち・consoleの処理・
            // tick1回の分だけ超えうる）。
            // `delay_ms`はtick単位へ切り上げるので、待ちはtickの整数倍へ切り下げる。残りがtick1つに
            // 満たなければ待たずに止める（上限より早く止める側へ倒す）。
            let remaining = exposure.saturating_sub(motion_start.elapsed());
            if remaining <= period {
                // tick数で数える（`CONFIG_FREERTOS_HZ`が1000を割り切れなくても、残りを超えて待たない）。
                // `delay_ms`はmsをtick数へ切り上げるので、切り下げたtick数に対応するmsを切り上げて渡す。
                let hz = u64::from(esp_idf_svc::sys::CONFIG_FREERTOS_HZ);
                let wait_ticks =
                    u64::try_from(remaining.as_millis()).unwrap_or(u64::MAX) * hz / 1000;
                if wait_ticks > 0 {
                    let wait_ms = (wait_ticks * 1000).div_ceil(hz);
                    pre_delay_trace.record(motion_start.elapsed());
                    FreeRtos::delay_ms(u32::try_from(wait_ms).unwrap_or(u32::MAX));
                    wake_trace.record(motion_start.elapsed());
                }
                done_reason = Some("exposure_elapsed");
            } else {
                pre_delay_trace.record(motion_start.elapsed());
                FreeRtos::delay_ms(CONTROL_PERIOD_NOMINAL_MS);
                wake_trace.record(motion_start.elapsed());
            }
        }
    }

    // counterの値は`stop`の前に取る（`stop`で`Limiter`ごと捨てる）。logは`stop`の後に出す（dutyを先に0にする）。
    let counters = servo.counters();
    // `stop`の直前と直後の時刻（診断用。reject（`tick`の失敗）から`stop`の前までの時間と、`stop`にかかった時間を分ける）。
    let stop_pre = motion_start.elapsed();
    let (stopped, stop_result) = servo.stop();
    // 動いていた時間は、`stop`の直後に取る（後のlogの時間を含めない）。
    let motion_elapsed = motion_start.elapsed();
    state.position = stopped.resume_position();
    log_limiter_counters(n, counters);
    tick_trace.log("servo_calib_18_tick_trace", "at_us", n);
    wake_trace.log("servo_calib_18_wake_trace", "woke_us", n);
    after_tick_trace.log("servo_calib_18_phase_trace", "after_tick_us", n);
    pre_delay_trace.log("servo_calib_18_phase_trace", "pre_delay_us", n);
    output_trace.log("servo_calib_18_output_trace", "tick", n);
    // `motion_start`の、回の`started`（`accel_log_18_raw`の`t_us`と同じ基準）からの経過。加速度のlogと時刻を合わせる。
    #[cfg(feature = "accel-log-18")]
    log::info!(
        "servo_calib_18_motion_clock n={n} start_us={}",
        motion_start.duration_since(session_started).as_micros()
    );
    log::info!(
        "servo_calib_18_stop_trace n={n} stop_pre_us={} stop_post_us={}",
        stop_pre.as_micros(),
        motion_elapsed.as_micros(),
    );
    for (refusal, detail) in &deferred.kept {
        refuse(*refusal, detail);
    }
    if deferred.dropped > 0 {
        log::warn!("servo_calib_18_refusals_dropped count={}", deferred.dropped);
    }

    let fmt_ms = |interval: Option<Duration>| {
        interval.map_or("none".to_owned(), |d| {
            format!("{:.2}", d.as_secs_f32() * 1000.0)
        })
    };
    // 途中で終えたcommandも、間隔と位置を残す（`tick`の間隔のrejectでlatchした回の間隔を、logで読むため）。
    let measures = format!(
        "position_deg={position} position_min_deg={position_min} position_max_deg={position_max} \
         pulse_us={:.1} elapsed_ms={} tick_min_ms={} tick_max_ms={}",
        exact_pulse_width_us_for_angle(position),
        motion_elapsed.as_millis(),
        fmt_ms(tick_min),
        fmt_ms(tick_max),
    );
    if let Some((reason, error)) = interrupted {
        if let ("console_failed", Some(err)) = (reason, &error) {
            log::error!("servo_calib_18_console_failed error={err}");
        }
        log::info!("servo_calib_18_motion_interrupted n={n} reason={reason} {measures}");
        return Motion::Ended(end_session(stopped, stop_result, reason, error));
    }
    let Some(reason) = done_reason else {
        unreachable!("the motion loop ends only with a reason");
    };
    log::info!("servo_calib_18_motion_done n={n} reason={reason} {measures}");
    state.last_command_end = Some(Instant::now());

    if stop_result.is_err() {
        return Motion::Ended(end_session(stopped, stop_result, "stop_failed", None));
    }
    if n >= MAX_COMMANDS {
        return Motion::Ended(end_session(stopped, stop_result, "max_commands", None));
    }
    let (limits, control_period) = match build_limits() {
        Ok(built) => built,
        Err(err) => {
            log::error!("servo_calib_18_limits_rejected error={err}");
            return Motion::Ended(end_session(
                stopped,
                stop_result,
                "limits_rejected",
                Some(err.to_string()),
            ));
        }
    };
    match LimitedServo::resume(
        stopped,
        limits,
        control_period,
        MotionCatalog::new([MOTION_NAME]),
    ) {
        Ok(next) => Motion::Next(next),
        Err((stopped, err)) => {
            log::error!("servo_calib_18_limits_rejected error={err}");
            Motion::Ended(end_session(
                stopped,
                stop_result,
                "limits_rejected",
                Some(err.to_string()),
            ))
        }
    }
}

/// 動いていないときに回を終える。dutyを0にする。
fn finish(
    servo: LimitedServo<'static>,
    reason: &'static str,
    error: Option<String>,
    state: &State,
) -> Held {
    log_limiter_counters(state.accepted, servo.counters());
    let (stopped, stop_result) = servo.stop();
    end_session(stopped, stop_result, reason, error)
}

/// `servo_calib_18_session_end`を出す。`stop`が失敗していれば、`reason`を`stop_failed`にしてerrorで出す
/// （人が外部電源を切る）。
fn end_session(
    stopped: Stopped<'static>,
    stop_result: Result<(), EspError>,
    reason: &'static str,
    error: Option<String>,
) -> Held {
    let faults = stopped.fault_counters();
    let position = stopped.resume_position();
    let counters = format!(
        "interval_rejections={} output_failures={} acceleration_conceded={} faulted_ticks={}",
        faults.interval_rejections,
        faults.output_failures,
        faults.acceleration_conceded,
        faults.faulted_ticks,
    );
    let detail = error.map_or(String::new(), |error| format!(" error={error}"));
    match stop_result {
        Ok(()) => log::info!(
            "servo_calib_18_session_end reason={reason} position_deg={position} {counters}{detail}"
        ),
        Err(stop_error) => log::error!(
            "servo_calib_18_session_end reason=stop_failed first_reason={reason} position_deg={position} \
             {counters}{detail} stop_error={stop_error}. 人が外部電源を切る"
        ),
    }
    Held::Stopped(stopped)
}
