//! Pi linkのUART（`PI-UART-TX`＝GPIO13、`PI-UART-RX`＝GPIO14）の口。**Piの送信線がHighで落ち着くまで、何も送らない。**
//!
//! 電源の無いPiへESP32の送信線のHighを入れると、直列の抵抗を通って電流が流れ込む。それを減らすためである
//! （`docs/hardware/gpio-assignment.md`の`信号線をつないでよい条件`）。
//!
//! # 待つ間
//!
//! - GPIO13は入力（内部pullなし）にする。電位はPi側に任せる（内部pull-downだと、動いているPiの受信のpull-upと引き合いうる）。
//!   **softwareの再起動とpanicの後は、GPIOの出力の設定が前のまま残る**
//!   （ESP-IDF v5.5.3 `esp_system/port/soc/esp32/system_internal.c`の`esp_restart_noos`はCPUだけをresetする）ので、
//!   [`PiPort::hold`]で起動の初めに切る。
//! - GPIO14は入力（内部pull-down）にして読む。resetの直後の内部pull-upのままでは、電源の無いPiをHighと読みうる。
//! - UART driverはまだ無い。[`PiPort::write`]は失敗し、[`PiPort::read`]は待つだけである。main loopは止まらない。
//!
//! # 守れない所
//!
//! - 送り始めた後に、Piの電源だけが切れたとき。送信線はHighのままになる。
//! - ESP32だけ電源が無いとき。Piの送信線のHighが流れ込む。
//! - 電源が入ってから[`PiPort::hold`]まで。softwareの再起動の後は、この間、前のHighが残りうる。

use deskcat_core::line_wait::LineWait;
use esp_idf_svc::hal::delay::{FreeRtos, TickType, TickType_t};
use esp_idf_svc::hal::gpio::{
    AnyIOPin, Gpio13, Gpio14, Input, InputPin, Pin, PinDriver, PinId, Pull,
};
use esp_idf_svc::hal::task::queue::Queue;
use esp_idf_svc::hal::uart::{config::Config, UartDriver, UartEvent, UART1};
use esp_idf_svc::hal::units::Hertz;
use esp_idf_svc::sys::{EspError, ESP_ERR_INVALID_STATE};

use crate::config;

/// 待つ間に線を読む間隔の上限（ms）。1 tick（`CONFIG_FREERTOS_HZ=100`で10 ms）に合わせた一般値である。
const WAIT_POLL_MS: u32 = 10;

/// pinの番号だけを持つ、待つ間のdriver用の口。
///
/// `PinDriver`は渡したpinを返さず、後で`UartDriver`へ渡せなくなる。本物のpinは[`Waiting`]が持ち続け、
/// 同じpinのdriverを捨ててから`UartDriver`へ渡すので、2つのdriverが同時に使うことは無い。
struct HeldPin(PinId);

impl Pin for HeldPin {
    fn pin(&self) -> PinId {
        self.0
    }
}

impl InputPin for HeldPin {}

struct Waiting {
    uart: UART1<'static>,
    tx: Gpio13<'static>,
    rx: Gpio14<'static>,
    tx_off: PinDriver<'static, Input>,
    rx_level: PinDriver<'static, Input>,
    line: LineWait,
}

/// Pi linkのUARTの口。`uart`ができるまでは`waiting`だけを持つ。
pub struct PiPort {
    waiting: Option<Waiting>,
    uart: Option<UartDriver<'static>>,
}

impl PiPort {
    /// 2本を入力にして、待ち始める。**ほかの初期化より前に呼ぶ。**
    pub fn hold(
        uart: UART1<'static>,
        tx: Gpio13<'static>,
        rx: Gpio14<'static>,
    ) -> Result<Self, EspError> {
        let tx_off = PinDriver::input(HeldPin(tx.pin()), Pull::Floating)?;
        let rx_level = PinDriver::input(HeldPin(rx.pin()), Pull::Down)?;
        Ok(Self {
            waiting: Some(Waiting {
                uart,
                tx,
                rx,
                tx_off,
                rx_level,
                line: LineWait::default(),
            }),
            uart: None,
        })
    }

    /// 待つ間にmain loopが1周に1回呼ぶ。Piの送信線が落ち着いた回だけ、UART driverを作って`true`を返す。
    ///
    /// # Panics
    ///
    /// UART driverを作れないとき。Piと通信できないまま動き続けず、再起動してやり直す。
    pub fn poll_open(&mut self, now_ms: u64) -> bool {
        let settled = |w: &mut Waiting| w.line.observe(now_ms, w.rx_level.is_high());
        let Some(waiting) = self.waiting.take_if(settled) else {
            return false;
        };
        let uart = waiting
            .open()
            .expect("UartDriver::new for the Pi link UART must succeed exactly once");
        // event queueが無ければ、受信の異常を数えられない（`main.rs`の`drain_uart_events`）。
        if uart.event_queue().is_none() {
            log::error!("pi_uart_event_queue_missing (受信の異常を数えない)");
        }
        self.uart = Some(uart);
        log::info!("pi_uart_open uptime_ms={now_ms}");
        true
    }

    /// 受信の異常を数えるevent queue。待つ間は無い。
    pub fn event_queue(&self) -> Option<&Queue<UartEvent>> {
        self.uart.as_ref()?.event_queue()
    }

    /// `UartDriver::read`と同じ。待つ間は、[`WAIT_POLL_MS`]か`timeout`の短い方だけ眠り、`Ok(0)`を返す。
    pub fn read(&mut self, buf: &mut [u8], timeout: TickType_t) -> Result<usize, EspError> {
        if let Some(uart) = &self.uart {
            return uart.read(buf, timeout);
        }
        let ms = TickType(timeout).as_millis_u32();
        FreeRtos::delay_ms(ms.clamp(1, WAIT_POLL_MS));
        Ok(0)
    }

    /// `UartDriver::write`と同じ。**UART driverが無い間は書かずに失敗する。**
    pub fn write(&mut self, bytes: &[u8]) -> Result<usize, EspError> {
        match &mut self.uart {
            Some(uart) => uart.write(bytes),
            None => Err(EspError::from_infallible::<ESP_ERR_INVALID_STATE>()),
        }
    }
}

impl Waiting {
    /// UART1をGPIO13／GPIO14へ割り当てて、UART driverを作る。GPIO13はここで初めて出力になる。
    ///
    /// **UART0は使わない**（debug log専用。`crate::console`）。UART1の既定のpinはflash用の使用禁止pinだが、
    /// `UartDriver::new`は渡した2本だけを設定する（esp-idf-hal 0.46.2 `uart.rs`の`new_common`）。
    /// 8N1でflow controlなし（`docs/protocol/esp32-pi-protocol.md`の「Transport」）は`Config`の既定である。
    /// 速さとbufferの長さは`crate::config`のdocが持つ。
    fn open(self) -> Result<UartDriver<'static>, EspError> {
        let config = Config::default()
            .baudrate(Hertz(config::PI_PROTOCOL_UART_BAUDRATE_HZ))
            .rx_fifo_size(config::PI_PROTOCOL_UART_RX_BUFFER_BYTES)
            .tx_fifo_size(config::PI_PROTOCOL_UART_TX_BUFFER_BYTES)
            .queue_size(config::PI_PROTOCOL_UART_EVENT_QUEUE_LEN);
        drop(self.rx_level);
        // 線が外れたときに待機中のHighと読めるよう、resetの直後と同じ内部pull-upへ戻す。
        // driverを捨てるとpullも外れるので、捨てずに残す（`UartDriver`はpullを変えない）。
        std::mem::forget(PinDriver::input(HeldPin(self.rx.pin()), Pull::Up)?);
        drop(self.tx_off);
        UartDriver::new(
            self.uart,
            self.tx,
            self.rx,
            Option::<AnyIOPin>::None,
            Option::<AnyIOPin>::None,
            &config,
        )
    }
}
