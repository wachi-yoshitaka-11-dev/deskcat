//! Health snapshot。
//!
//! 起動からの uptime、heartbeat の連番、および `deskcat_core::protocol` の
//! [`ProtocolCounters`] を保持する。
//!
//! **新しい counter 型を作らない。**Protocol counter は同 crate の
//! [`ProtocolCounters`] をそのまま使う。各 field の意味の正本は仕様の「`status`」の
//! counter 対応表であり、ここへ再掲しない。
//!
//! **この`Health`型はsession stateを持たない。**Pi linkの`boot`の送出と
//! 採番は`crate::boot_session`が、`hello`等の受理は`deskcat_core::protocol::PiSession`が持ち、
//! Pi linkの受信の振り分けは`crate::pi_link`が持つ。
//! どの構成でも[`ProtocolCounters`]を増やす経路は無いため、**すべて 0 のままである**。
//! ここで示すのは「counter schema を `status` へ載せられる」ことであって、
//! 「counter が動いている」ことではない。
//!
//! # Pi linkのUARTの観測
//!
//! [`UartObservations`]は、Pi linkのUART（UART1）の受信で起きた異常のeventの数と、
//! main loopが受信を読みに行く間隔の最大値を持つ。**Protocol counterではない**
//! （仕様の「`status`」の`protocol`へ載せない。eventごとの`pi_uart_event`のwarnの行と、health snapshotの行に出す）。受信のring buffer
//! （`config::PI_PROTOCOL_UART_RX_BUFFER_BYTES`）が溢れたかどうかを、これで観測する
//! （`crate::console`のmodule doc (2)）。数え方と限界は`main.rs`の
//! `drain_uart_events`のdocが持つ。

use std::time::Instant;

use deskcat_core::protocol::{DisplayStatus, ProtocolCounters, SensorStatus, ServoStatus, Status};
use deskcat_core::safety::LimiterCounters;

/// 未初期化の subsystem に使う状態名。
///
/// **未初期化のものへ状態名を宣言しない。**仕様の「`status`」の例が使う `ready`／
/// `neutral`／`disabled` は初期化を経た状態を指す。この firmware は
/// `Peripherals::take()` を呼ばず、display も servo も sensor も存在しないため、
/// それらの語を使うと実態より強い主張になる。
///
/// `deskcat_core::protocol::limits::MAX_STATE_NAME_BYTES`（16）に収まる。
const UNKNOWN_STATE: &str = "unknown";

/// 起動からの時刻を読む時計（[`Health::uptime_ms`]）。
#[derive(Debug, Clone, Copy)]
pub struct UptimeClock(Instant);

impl UptimeClock {
    /// 起動からの経過時間（milliseconds）。
    pub fn now_ms(self) -> u64 {
        u64::try_from(self.0.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

/// Firmware task の health。
pub struct Health {
    /// 起動時点。uptime の起点。
    boot: UptimeClock,
    /// Heartbeat の連番。起動ごとに 0 から始まる。
    heartbeat_seq: u64,
    /// 期限を 1 周期以上過ぎた回数。
    ///
    /// **Protocol counter ではない。**[`ProtocolCounters::rate_limited`] を流用しない。
    /// 仕様の「`status`」は `rate_limited` を、servoの受理command数の超過と
    /// 定めており、heartbeat の遅延はそれではない。
    overrun_ticks: u32,
    /// Snapshot の serialize に失敗した回数。**Protocol counter ではない。**
    snapshot_errors: u32,
    /// Protocol counter。**すべて 0 のままである**（module doc 参照）。
    counters: ProtocolCounters,
    /// Machine-readable な reset reason。
    reset_reason: &'static str,
    /// Pi linkのUARTの観測（module doc「Pi linkのUARTの観測」）。
    uart: UartObservations,
}

/// Pi linkのUARTの受信で観測したeventの数と、受信を読みに行く間隔の最大値。
///
/// **frame errorとparity errorは数えない。**frame errorの割り込みは有効にしておらず、parityは使って
/// いない（8N1）ため、どちらもeventが積まれる経路が無い（`main.rs`の`drain_uart_events`のdoc）。
///
/// **Protocol counterではない**（`Health`のmodule doc参照）。
#[derive(Debug, Clone, Copy, Default)]
pub struct UartObservations {
    /// ESP-IDFのUART driverが報告した、受信のring bufferの満杯（`UART_BUFFER_FULL`）の回数。
    pub rx_buffer_full: u32,
    /// hardware FIFOの溢れ（`UART_FIFO_OVF`）の回数。
    pub rx_fifo_overflow: u32,
    /// `UartDriver::read`から戻ってから次の`read`を始めるまでの時間の、health snapshotの窓の中の
    /// 最大値（ms）。
    pub max_read_gap_ms: u64,
}

impl Health {
    /// 起動時点を起点として作る。
    pub fn new(reset_reason: &'static str) -> Self {
        Self {
            boot: UptimeClock(Instant::now()),
            heartbeat_seq: 0,
            overrun_ticks: 0,
            snapshot_errors: 0,
            counters: ProtocolCounters::default(),
            reset_reason,
            uart: UartObservations::default(),
        }
    }

    /// Pi linkのUARTの観測を書き換えるために借りる。
    pub fn uart_mut(&mut self) -> &mut UartObservations {
        &mut self.uart
    }

    /// Pi linkのUARTの観測を返す。
    pub fn uart(&self) -> UartObservations {
        self.uart
    }

    /// 起動からの経過時間（milliseconds）。
    ///
    /// 型は `u64` である。仕様の「Envelope」が `ts_ms` に `u64` を採ったのは
    /// 「`u32`は約49.7日でwrapし、長時間動作で`ts_ms`の単調性が崩れる」ためであり、
    /// **`u32` で持たない。**`Envelope::ts_ms` へそのまま載せられる型に揃えてある。
    /// Pi linkの`crate::boot_session`は、この値を`Envelope::ts_ms`へ載せている。
    ///
    /// [`Instant`] は単調性が型の契約であるため、この値も単調非減少である。
    /// `Duration::as_millis()` は `u128` を返すので飽和させるが、飽和しても
    /// 単調性は崩れない。到達には `u64::MAX` ミリ秒（約 5.8 億年）を要する。
    pub fn uptime_ms(&self) -> u64 {
        self.boot.now_ms()
    }

    /// [`Health::uptime_ms`]と同じ時計。別のthreadへ渡すためである。
    // 製品buildの`crate::servo_task`だけが使う。
    #[cfg_attr(not(deskcat_product_mode), allow(dead_code))]
    pub const fn clock(&self) -> UptimeClock {
        self.boot
    }

    /// Heartbeat の連番を 1 つ進めて返す。
    pub fn next_heartbeat_seq(&mut self) -> u64 {
        self.heartbeat_seq = self.heartbeat_seq.saturating_add(1);
        self.heartbeat_seq
    }

    /// 期限超過を計上する。
    pub fn record_overrun(&mut self) {
        self.overrun_ticks = self.overrun_ticks.saturating_add(1);
    }

    /// Snapshot の serialize 失敗を計上する。
    pub fn record_snapshot_error(&mut self) {
        self.snapshot_errors = self.snapshot_errors.saturating_add(1);
    }

    /// 期限超過の回数。
    pub fn overrun_ticks(&self) -> u32 {
        self.overrun_ticks
    }

    /// Snapshot の serialize 失敗の回数。
    pub fn snapshot_errors(&self) -> u32 {
        self.snapshot_errors
    }

    /// Protocol の [`Status`] を組み立てる。
    ///
    /// **Counter schema を `status` へ使えることを、型で示すのがこの関数である。**
    /// [`ProtocolCounters`] をそのまま `Status::protocol` へ載せる。
    ///
    /// `firmware` は仕様の「`status`」の例に合わせて package version だけを入れる
    /// （`deskcat_core::protocol::limits::MAX_FIRMWARE_BYTES` = 64 に収まる）。
    /// 未初期化の subsystem は [`UNKNOWN_STATE`] で埋める。
    ///
    /// **`limiter`は`LimitedServo`を持つbuildだけが`Some`で渡す**（`servo.limiter`、仕様の「`status`」）。持たないbuildは
    /// `None`を渡し、`servo.limiter`は省略される。**0を渡して省略の代わりにしない。**省略は「limiterが
    /// 無い」、全て0は「limiterがあり、作用が1度も無い」であり、取り違えると「clampが起きていない」と
    /// 読める。現在のbuildは`LimitedServo`を作らないため、全ての呼び出しが`None`である。
    pub fn to_status(&self, limiter: Option<LimiterCounters>) -> Status {
        Status {
            firmware: env!("CARGO_PKG_VERSION").to_owned(),
            reset_reason: self.reset_reason.to_owned(),
            display: DisplayStatus {
                state: UNKNOWN_STATE.to_owned(),
                expression: UNKNOWN_STATE.to_owned(),
            },
            servo: ServoStatus {
                state: UNKNOWN_STATE.to_owned(),
                limiter: limiter.map(Into::into),
            },
            sensors: SensorStatus {
                touch: UNKNOWN_STATE.to_owned(),
                acceleration: UNKNOWN_STATE.to_owned(),
                environment: UNKNOWN_STATE.to_owned(),
            },
            protocol: self.counters,
        }
    }
}
