//! `TOUCH-01`（XPT2046）の読み出し。2 つの型がある。bus はどれもこの main-loop task が使う。
//!
//! - [`StrokeDetector`]：製品 build の撫での判定。状態機械（`deskcat_core::sensor::touch::TouchTracker`）で撫でを判定し、呼び出し側が
//!   `head_touched` を Pi へ送る。
//! - [`IdleTouch`]：LCD を描く試験 build・`no-touch-487`・`bench-servo-calib-18` が、touch を読まずに持つ device。
//!
//! 制御 byte と 3 byte 応答の復号は `deskcat_core::sensor::touch` が持つ（host test 済み。ここへ再掲しない）。
//!
//! # 配線と bus の共有
//!
//! pin は [`docs/hardware/gpio-assignment.md`](../../../docs/hardware/gpio-assignment.md) の信号 inventory が正本で、
//! `LCD-SCLK`＝GPIO18、`LCD-MOSI`＝GPIO23、`LCD-MISO`＝GPIO19（`TOUCH-01` と共有）、`TOUCH-CS`＝GPIO21 を使う。`TOUCH-IRQ` はどの build も取らない。
//! bus の持ち方は [`crate::spi_port::SpiPort`] が持つ。
//!
//! - **製品 build（[`StrokeDetector`]）は LCD と `SpiDriver` を共有し、touch を読む。**`X`・`Y`・`Z1` の 3 回の転送で 1 sample で、
//!   `T_IRQ` は読まない。LCD の帯と帯の間（main loop の周回）で読み、帯の途中では読まない。
//! - **LCD を描く試験 build（`bringup-display-13`、`face-21` を含む構成）と `no-touch-487` は [`IdleTouch`] を持つ。**LCD と `SpiDriver` を共有し、touch の
//!   device を足すが、**touch を読まない。**転送は、作るときに内部参考電圧を off にする 1 回だけである。
//!   `bench-servo-calib-18` も [`IdleTouch`] を持つが、LCD を初期化せず、bus は `crate::servo_calib` が作る。
//!
//! [`StrokeDetector`] か [`IdleTouch`] を持つ build は、`TOUCH-CS` を High に保ち、LCD の転送中に XPT2046 を選ばない。GPIO21 には外部 10 kΩ の
//! pull-up があり（`gpio-assignment.md`）、High に保つのはその電気的な状態と同じ側である。
//!
//! どの経路も CS は `crate::display` と同じく、hardware CS なしと自前の GPIO で扱う: idle は High、転送ごとに Low にし、
//! 転送が失敗しても High へ戻す。
//!
//! # SPI の設定
//!
//! Mode 0、[`SPI_CLOCK_HZ`]（1 MHz）。Mode 0 は資料からの導出で、資料が明記した値ではない（`sensor-datasheet-notes.md` の
//! `Touch controller` 節）。**clock は資料の上限（導出で 2.5 MHz、電気特性表の条件は 2 MHz）より下に取った一般値**だが、
//! [`MAX_TOUCH_DRIVE_DUTY_PPM`]（touch panel を駆動しうる時間の割合の上限）の検査の入力でもある。実機で `DOUT` が読めなければ、下げるか、`LCD-MISO` の線の状態（EXP-016〜018）を疑う。
//!
//! # 確かめていないこと
//!
//! 24 clock の転送での bit 位置（`deskcat_core::sensor::touch::decode_12bit`）は未確認である。
//! `T_IRQ` の level と X/Y/Z の値の関係は、`EXP-038` の観測（`irq_low=1` の 201 sample と idle の sample）に限り、一般化していない。

use std::rc::Rc;

use deskcat_core::safety::Touch;
use deskcat_core::select_lines::Chip;
use deskcat_core::sensor::touch::{
    decode_12bit, frame, Channel, Sample, TouchConfig, TouchEvent, TouchTracker, FRAME_LEN,
    REFERENCE_OFF_FRAME,
};
use esp_idf_svc::hal::gpio::{Output, OutputPin, PinDriver};
use esp_idf_svc::hal::spi::SpiDriver;
use esp_idf_svc::sys::EspError;

use crate::bus_lines::BusLines;
use crate::spi_port::SpiPort;

/// 読む間隔（ms）。触れ方を見るための一般値だが、[`MAX_TOUCH_DRIVE_DUTY_PPM`] の検査の入力でもある。
pub const POLL_INTERVAL_MS: u64 = 20;
/// SPI の clock。module doc の「SPI の設定」。
pub const SPI_CLOCK_HZ: u32 = 1_000_000;
/// 続けて失敗したら止める回数。
pub const MAX_CONSECUTIVE_ERRORS: u32 = 5;

/// 製品 build の撫での判定（[`StrokeDetector`]）に渡す値。**MVP の値として採った。**
/// 触覚の感度は安全要件の 5 項目に効かない（ただし、触れている間は首を動かさない判定にも使う。`deskcat_core::sensor::touch` の module doc）。値の置き場はここで、`deskcat_core::sensor::touch` は値を持たない。
///
/// `pressure` には `Z1` の raw 値をそのまま使う。根拠は `EXP-038` と `EXP-041`（<https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md>）の観測である：`EXP-038` の idle の `z1` は
/// 0〜69（A・C の窓）、`irq_low=1` の塊 9 個のうち 8 個の `z1` は 213 以上で、残る 1 個は 1 sample で `z1`=2（`x`=0、`y`=4095）だった。`EXP-041` の五点の `z1` の中央値は 342〜2251。
/// 移動量は隣り合う sample の `|Δx| + |Δy|` を足していくので、押したまま動かさなくても揺れが積もり、長押しが撫でと判定されうる
/// （`EXP-038` の塊 1 は、167 sample の間に `x` が 3367〜3653 の範囲で揺れた）。誤検出の側の誤りである。
pub const STROKE_PRESS_THRESHOLD: u16 = 150;
/// 離れたと判定する `Z1` の下限（これ未満）。[`STROKE_PRESS_THRESHOLD`] の doc を参照する。
pub const STROKE_RELEASE_THRESHOLD: u16 = 100;
/// 触れたと判定するのに要る、続けて [`STROKE_PRESS_THRESHOLD`] 以上の sample の数。
pub const STROKE_PRESS_SAMPLES: u16 = 2;
/// 離れたと判定するのに要る、続けて [`STROKE_RELEASE_THRESHOLD`] 未満の sample の数。
pub const STROKE_RELEASE_SAMPLES: u16 = 3;
/// 撫でと判定する、1 回の接触の移動量（raw 値の単位）。`EXP-041` の五点の raw 値は、四隅の中央値の間で `x` も `y` も約 2900〜3000 動く。
pub const STROKE_TRAVEL: u32 = 600;

/// タッチが離れてから、tap（ADXL345の単tap）を送らない時間（ms）。画面を撫でる力が加速度センサーに伝わってtapと判定される（と推定している。`EXP-044`は原因を確かめていない）のを、
/// `tapped`として送らないための値で、接触の間（[`StrokeDetector::tap_blocked`]）に足す。**暫定の一般値である**（安全要件の5項目に効かない。
/// 外れても、撫でに`Surprised`が混ざるか、離れた直後の本物の叩きを落とすだけで、何も壊れない）。
/// **根拠は机上の再集計である。**`EXP-044`の旧buildのlogを実機側が再集計したところ、離れてから600・820 msにtapが出ていた（2件。`Happy`を上書きしうる位置）。
/// さらに、離れてから1000 ms以上〜3秒に出るtap（7件）のうち、離れて1020 ms・2180 msの2件は、直前3秒以内に`Happy`が受理されていた。
/// 集計のscriptと原本は、ほかの担当が確かめていない。**実測の窓ではない。**250 msでは止まらず、1000 msでも1020・2180 msの2件が残るため3000 msにする。
/// **値は、Pi側の`Happy`の保持時間（`apps/deskcatd/src/domain/mind.rs`の`Timing::MVP`の`happy_hold_ms`）に合わせた**（撫でて`Happy`が出ている間に、撫でた後の揺れで`Surprised`に上書きされるのを止めるため）。
/// **Pi側の値を変えたら、この値を見直す**（ここでは同期させる仕組みを作っていない）。代わりに、撫でて離れてからこの間の本物の叩きも捨てる（`dropped_touch`に数える）。デモの見え方としては許容と判断した。
/// 接触の始まりの側は、この値ではなく`deskcat_core::sensor::tap::TAP_CONFIRM_MS`の保留が受ける（接触が「触れた」と判定される前の10〜260 msのtap）。
/// **値は、製品buildを書き込む実機の窓で、離れた後のtapの遅れを数えてから詰める。**
pub const TAP_HOLDOFF_AFTER_RELEASE_MS: u64 = 3000;

/// IC が答えなくなった・戻ったの log を出す間隔の下限（ms）。log の量を抑えるだけの一般値である。
const SILENCE_LOG_INTERVAL_MS: u64 = 1000;

/// 製品 build（[`StrokeDetector`]）が 1 poll で変換するチャネルの並び（`X`、`Y`、`Z1`）。[`StrokeDetector::read_sample`] はこの並びを loop で
/// 変換し、製品 build で `convert` を呼ぶのはそこだけである。下の assert は、この並びの長さを 1 poll の変換の数として数える。
const STROKE_CHANNELS: [Channel; 3] = [Channel::X, Channel::Y, Channel::Z1];
/// 製品 build の 1 poll の変換の数。
pub const STROKE_CONVERSIONS_PER_POLL: usize = STROKE_CHANNELS.len();
/// 1 回の変換の clock の数（[`FRAME_LEN`] byte × 8）。
const CLOCKS_PER_CONVERSION: u128 = FRAME_LEN as u128 * 8;

/// 製品 build で、`XPT2046` が touch panel を駆動しうる時間の割合の上限（ppm。10 000 ppm＝1 %）。
///
/// 下の assert は、[`STROKE_CONVERSIONS_PER_POLL`] × 24 clock ÷ [`SPI_CLOCK_HZ`] ÷（[`POLL_INTERVAL_MS`] − 1 ms）がこの上限以下であることを
/// compile 時に確かめる（poll の間隔、clock、[`STROKE_CHANNELS`] の数を変えて割合が上限を超えると build が止まる）。− 1 ms は、poll の時刻が ms の
/// 切り捨て（`crate::health::Health::uptime_ms`）で、次の時刻を `now_ms` ＋ [`POLL_INTERVAL_MS`] から決め遅れを取り戻さないので、poll が平均で
/// （[`POLL_INTERVAL_MS`] − 1 ms）に最大 1 回になるためである。**見るのはこの 3 つの定数だけで、
/// [`StrokeDetector::poll`] が [`StrokeDetector::read_sample`] を 1 回だけ呼ぶことは compile 時には縛らない。**
pub const MAX_TOUCH_DRIVE_DUTY_PPM: u128 = 10_000;

const _: () = assert!(
    // 変換の数 × clock の数 ÷ clock（Hz）÷（（間隔 − 1 ms）÷ 1000）× 10^6 ≤ 上限（ppm）を、割り算の切り捨てを避けて掛け算で比べる。
    POLL_INTERVAL_MS > 1
        && STROKE_CONVERSIONS_PER_POLL as u128 * CLOCKS_PER_CONVERSION * 1_000 * 1_000_000
            <= MAX_TOUCH_DRIVE_DUTY_PPM * SPI_CLOCK_HZ as u128 * (POLL_INTERVAL_MS as u128 - 1),
    "touch の変換の割合が MAX_TOUCH_DRIVE_DUTY_PPM を超える"
);

const STROKE_CONFIG: TouchConfig = match TouchConfig::new(
    STROKE_PRESS_THRESHOLD,
    STROKE_RELEASE_THRESHOLD,
    STROKE_PRESS_SAMPLES,
    STROKE_RELEASE_SAMPLES,
    STROKE_TRAVEL,
) {
    Ok(config) => config,
    Err(_) => panic!("STROKE_* の組み合わせを TouchConfig::new が拒んだ"),
};

/// `TOUCH-CS` の持ち方。待つ間は High で、転送の間だけ Low にする。
pub enum ChipSelect {
    /// この driver だけが持つ。LCD を使わない build（`bench-servo-calib-18`）。
    Own(PinDriver<'static, Output>),
    /// LCD の 2 本とまとめて持つ。LCD を使う build。
    Shared(BusLines),
}

impl ChipSelect {
    /// ピンを作り、すぐ High にする。
    pub fn own(cs: impl OutputPin + 'static) -> Result<Self, EspError> {
        let mut cs = PinDriver::output(cs)?;
        cs.set_high()?;
        Ok(Self::Own(cs))
    }

    /// CS を Low にして `body` を実行し、**成否に関わらず** High へ戻す。
    fn select<T>(&mut self, body: impl FnOnce() -> Result<T, EspError>) -> Result<T, EspError> {
        match self {
            Self::Own(cs) => {
                cs.set_low()?;
                let result = body();
                let released = cs.set_high();
                result.and_then(|value| released.map(|()| value))
            }
            Self::Shared(lines) => lines.transfer(Chip::Touch, body),
        }
    }

    fn hold_high(&mut self) -> Result<(), EspError> {
        match self {
            Self::Own(cs) => cs.set_high(),
            Self::Shared(lines) => lines.hold_high(),
        }
    }
}

/// 1 回の変換。
fn convert(
    bus: &mut SpiPort<'static>,
    cs: &mut ChipSelect,
    channel: Channel,
) -> Result<u16, EspError> {
    exchange(bus, cs, frame(channel)).map(decode_12bit)
}

/// CS を Low にして 3 byte を転送する（[`ChipSelect::select`]）。
fn exchange(
    bus: &mut SpiPort<'static>,
    cs: &mut ChipSelect,
    tx: [u8; FRAME_LEN],
) -> Result<[u8; FRAME_LEN], EspError> {
    cs.select(|| {
        let mut rx = [0u8; FRAME_LEN];
        bus.transfer(&mut rx, &tx).map(|()| rx)
    })
}

/// **共有する `driver`** に [`SPI_CLOCK_HZ`] の device を足し、[`REFERENCE_OFF_FRAME`] を 1 回送る。
/// LCD のバックライトより先に送るのは、XPT2046 が最初の byte を受けるまで電流を多く流しうるため（`docs/hardware/power-budget.md` の `XPT2046` の電流）。
/// 送信だけに失敗したら、log を出して `TOUCH-CS` の High を保つ（`Err` を返すと、drop で High の出力を手放すため）。`Err` は、
/// device を作れないときと、`TOUCH-CS` を High にできないとき。**`Ok` は、XPT2046 が受け取った証拠ではない**（応答で確かめる手段が無い）。
fn open_shared(
    driver: Rc<SpiDriver<'static>>,
    mut cs: ChipSelect,
) -> Result<(SpiPort<'static>, ChipSelect), EspError> {
    let mut bus = SpiPort::shared(driver, SPI_CLOCK_HZ)?;
    if let Err(err) = exchange(&mut bus, &mut cs, REFERENCE_OFF_FRAME) {
        // `exchange` の `Err` は、CS を High へ戻せたかを区別しない。ここで High にし直し、できなければ `Err` を返す。
        cs.hold_high()?;
        log::error!("touch_device_new_failed stage=reference_off error={err}");
    }
    Ok((bus, cs))
}

/// touch の device を持つが読まない（module doc「配線と bus の共有」）。値は読まないが、drop で pin と device が
/// 戻らないよう保持する。
pub struct IdleTouch {
    _device: SpiPort<'static>,
    _cs: ChipSelect,
}

impl IdleTouch {
    /// [`open_shared`] で device を足す。その後は何も送らない。
    pub fn with_shared_bus(
        driver: Rc<SpiDriver<'static>>,
        cs: ChipSelect,
    ) -> Result<Self, EspError> {
        let (device, cs) = open_shared(driver, cs)?;
        Ok(Self {
            _device: device,
            _cs: cs,
        })
    }
}

/// 製品 build の撫での判定。LCD と bus を共有し、[`POLL_INTERVAL_MS`] ごとに `X`・`Y`・`Z1` を読んで `deskcat_core::sensor::touch::TouchTracker` へ渡す
/// （module doc「配線と bus の共有」）。`T_IRQ` は読まない（状態機械の入力ではない）。
///
/// [`StrokeDetector::poll`] は、状態機械が `Stroke` を出した poll で、Pi link の session が確立していれば、接触の始まりからの時間（ms）を返す。
/// 呼び出し側はそれを `head_touched` の `duration_ms` として送る（`docs/protocol/esp32-pi-protocol.md`の「`head_touched`」）。`Stroke` は 1 回の接触につき
/// 1 回しか出ないので、送るのも接触 1 回につき 1 回である（転送の失敗で接触の状態を捨てると、その後は別の接触として数えるので、
/// 指を置いたままの 1 回の操作で 2 回送りうる）。session が無いときの `Stroke` は送らずに捨て、件数を数える。
/// UART0 の log に全部の raw は出さない。触れ始めの `x`・`y`・`Z1` だけを出す（`touch_event kind=pressed`）。
pub struct StrokeDetector {
    bus: SpiPort<'static>,
    cs: ChipSelect,
    tracker: TouchTracker,
    next_poll_ms: u64,
    consecutive_errors: u32,
    enabled: bool,
    /// 直前の読み出しに IC が答えたか（`Sample::is_silent` でない）。まだ読んでいないか、SPI が失敗したら `false`。
    last_read_answered: bool,
    /// 直前に読んだ（失敗を含む）時刻。
    last_read_at_ms: u64,
    /// IC が答えない状態が続いているか（SPI の失敗では変えない）。
    silent: bool,
    /// 最後に log へ出した `silent` と、次に出してよい時刻。
    logged_silent: bool,
    next_silence_log_ms: u64,
    /// IC が答えなくなった回数。
    silences: u32,
    /// 触れたと判定した poll の時刻。接触していなければ `None`。
    pressed_at_ms: Option<u64>,
    /// 接触が終わった（離れた、またはSPIの失敗で状態を捨てた）poll の時刻。まだ一度も離れていなければ `None`。
    released_at_ms: Option<u64>,
    spi_errors: u32,
    strokes_sent: u32,
    strokes_dropped_no_session: u32,
}

impl StrokeDetector {
    /// [`open_shared`] で device を足す。**この段では touch を読まない**（最初の読みは `poll`）。
    pub fn with_shared_bus(
        driver: Rc<SpiDriver<'static>>,
        cs: ChipSelect,
        now_ms: u64,
    ) -> Result<Self, EspError> {
        let (bus, cs) = open_shared(driver, cs)?;
        Ok(Self {
            bus,
            cs,
            tracker: TouchTracker::new(STROKE_CONFIG),
            next_poll_ms: now_ms,
            consecutive_errors: 0,
            enabled: true,
            last_read_answered: false,
            last_read_at_ms: now_ms,
            silent: false,
            logged_silent: false,
            next_silence_log_ms: now_ms,
            silences: 0,
            pressed_at_ms: None,
            released_at_ms: None,
            spi_errors: 0,
            strokes_sent: 0,
            strokes_dropped_no_session: 0,
        })
    }

    /// 次に動く時刻（uptime の ms）。止まっていれば `None`。
    pub fn next_deadline_ms(&self) -> Option<u64> {
        self.enabled.then_some(self.next_poll_ms)
    }

    /// 接触中か、離れてから [`TAP_HOLDOFF_AFTER_RELEASE_MS`] 未満か。**検出が止まっている間（SPI の失敗が続いた後）も `true`**（接触を読めないため）。
    /// `true` の間の tap は `tapped` として送らない（`deskcat_core::sensor::tap::touch_detection_blocks_tap`）。
    pub fn tap_blocked(&self, now_ms: u64) -> bool {
        deskcat_core::sensor::tap::touch_detection_blocks_tap(
            self.enabled,
            self.tracker.is_touching(),
            self.released_at_ms,
            now_ms,
            TAP_HOLDOFF_AFTER_RELEASE_MS,
        )
    }

    /// 首を動かしてよいかの判定に渡す、今の接触の状態。**軽く触れた手は、今のしきい値（[`STROKE_CONFIG`]）でも「触れていない」になりうる。**
    pub fn touch(&self) -> Touch {
        Touch::from_detection(
            self.enabled,
            self.last_read_answered,
            self.tracker.may_be_touching(),
        )
    }

    /// [`StrokeDetector::touch`]の元になった読みの時刻（ms）。
    pub const fn last_read_at_ms(&self) -> u64 {
        self.last_read_at_ms
    }

    /// 時刻に達していれば 1 sample 読む。**`head_touched` を送るべきなら、接触の始まりからの時間（ms）を返す。**
    pub fn poll(&mut self, now_ms: u64, session_established: bool) -> Option<u32> {
        if !self.enabled || now_ms < self.next_poll_ms {
            return None;
        }
        self.next_poll_ms = now_ms + POLL_INTERVAL_MS;
        self.last_read_at_ms = now_ms;
        let sample = match self.read_sample() {
            Ok(sample) => sample,
            Err(err) => {
                self.on_spi_error(&err, now_ms);
                return None;
            }
        };
        self.consecutive_errors = 0;
        self.note_answer(!sample.is_silent(), now_ms);
        match self.tracker.update(sample)? {
            TouchEvent::Pressed { x, y } => {
                self.pressed_at_ms = Some(now_ms);
                log::info!(
                    "touch_event kind=pressed x={x} y={y} z1={}",
                    sample.pressure
                );
                None
            }
            TouchEvent::Stroke { travel } => {
                let started = self.pressed_at_ms.unwrap_or(now_ms);
                let duration_ms = u32::try_from(now_ms.saturating_sub(started)).unwrap_or(u32::MAX);
                if session_established {
                    self.strokes_sent = self.strokes_sent.saturating_add(1);
                } else {
                    self.strokes_dropped_no_session =
                        self.strokes_dropped_no_session.saturating_add(1);
                }
                log::info!(
                    "touch_event kind=stroke travel={travel} duration_ms={duration_ms} send={session_established} sent={} dropped_no_session={}",
                    self.strokes_sent,
                    self.strokes_dropped_no_session
                );
                session_established.then_some(duration_ms)
            }
            TouchEvent::Released {
                samples,
                travel,
                stroked,
            } => {
                self.pressed_at_ms = None;
                self.released_at_ms = Some(now_ms);
                log::info!(
                    "touch_event kind=released samples={samples} travel={travel} stroked={stroked}"
                );
                None
            }
        }
    }

    /// IC が答えたかを覚え、答えなくなったときと戻ったときに log へ出す。接触不良で行き来しても、log は
    /// [`SILENCE_LOG_INTERVAL_MS`] に 1 行までとし、回数は全部数える。
    fn note_answer(&mut self, answered: bool, now_ms: u64) {
        self.last_read_answered = answered;
        if self.silent == answered {
            self.silent = !answered;
            if self.silent {
                self.silences = self.silences.saturating_add(1);
            }
        }
        if self.silent == self.logged_silent || now_ms < self.next_silence_log_ms {
            return;
        }
        self.logged_silent = self.silent;
        self.next_silence_log_ms = now_ms.saturating_add(SILENCE_LOG_INTERVAL_MS);
        if self.silent {
            log::error!("touch_fault kind=silent count={}", self.silences);
        } else {
            log::info!("touch_answered_again silences={}", self.silences);
        }
    }

    /// [`STROKE_CHANNELS`] の順に 1 回ずつ変換する。**製品 build で `convert` を呼ぶのはこの loop だけである**（変換の数は
    /// [`STROKE_CONVERSIONS_PER_POLL`]。compile 時の assert が見る数と同じ）。失敗した変換で止め、残りは変換しない。
    fn read_sample(&mut self) -> Result<Sample, EspError> {
        let mut values = [0_u16; STROKE_CONVERSIONS_PER_POLL];
        for (value, channel) in values.iter_mut().zip(STROKE_CHANNELS) {
            *value = convert(&mut self.bus, &mut self.cs, channel)?;
        }
        let [x, y, z1] = values;
        Ok(Sample { pressure: z1, x, y })
    }

    /// 転送の失敗。接触の途中の状態を捨て（失敗した sample の前後を 1 回の接触として扱わない）、続けて
    /// [`MAX_CONSECUTIVE_ERRORS`] 回失敗したら止める。
    fn on_spi_error(&mut self, err: &EspError, now_ms: u64) {
        self.spi_errors = self.spi_errors.saturating_add(1);
        self.consecutive_errors += 1;
        self.last_read_answered = false;
        if self.tracker.is_touching() {
            self.released_at_ms = Some(now_ms);
        }
        self.tracker.reset();
        self.pressed_at_ms = None;
        log::error!(
            "touch_fault kind=spi error={err} count={} consecutive={}",
            self.spi_errors,
            self.consecutive_errors
        );
        if self.consecutive_errors >= MAX_CONSECUTIVE_ERRORS {
            self.enabled = false;
            log::error!("touch_stroke_stopped spi_errors={}", self.spi_errors);
        }
    }
}
