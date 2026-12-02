//! debug consoleから、motion指示を1行ずつ受ける（[Issue #19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)の
//! 受け入れ条件3。`debug-motion-19` feature付きのbuildが持つ。**`bench-servo-calib-18`のbuildも、
//! 読み取りthreadだけをこのmoduleから使う**（`crate::servo_calib`。行の判定は`crate::servo_calib`が行い、
//! 下の`MotionDispatch`は使わない））。
//!
//! UART0のconsole（stdin）を別threadで読み、`MOTION <name> <target>`の形の行を main loop へ渡す。
//! 行の読み方は`deskcat_core::safety::parse_debug_line`、判定は`crate::pi_link::PiLink::on_debug_line`を通る
//! `deskcat_core::safety::MotionDispatch::handle_debug`である。**この module は読んで渡すだけで、
//! `boot`の確立もcatalogも判定しない。**debug経路だけが飛ばせる検査は、Piのsession（`sid`）とduplicate（`id`）だけである
//! （`handle_debug`のdoc）。
//!
//! **このbuildもservoを駆動しない。**`LimitedServo`も`Limiter`も作らず、`Sg90`・LEDC・`SERVO-PWM`（GPIO27）にも
//! 触れない（`crate::pi_link`のmodule doc「`play_motion`」）。catalogは空のままなので、**debugの指示も全て
//! `UnknownMotion`で拒否され、logに残る。**debugの指示がPi由来と同じ`Limiter`（同じcounter）へ届くことは、
//! `deskcat_core::safety`のhost testが示す範囲であり、firmwareでは`LimitedServo`を作る後続の変更まで届かない。
//!
//! **別threadで読む。**`stdin.read`が入力を待つのか`WouldBlock`を返すのかは、`crate::touch`と同じく
//! どちらでもmain loopが止まらないようにするためである（`touch_console`が実機で動いた前例は
//! `crate::touch`のmodule docにある。この読み取りthreadそのものは実機で動かしていない）。

use std::io::{ErrorKind, Read};
use std::sync::mpsc;
use std::time::Duration;

use deskcat_core::safety::MAX_DEBUG_LINE_BYTES;

/// 読み取りthreadが1回に読む上限（byte）。
const READ_BYTES: usize = 32;
/// consoleにデータが無いとき、読み取りthreadが待つ時間（ms）。
const IDLE_SLEEP_MS: u64 = 20;
/// main loopへ渡す事象を溜める件数の上限。一般値で、安全要件の5項目に効かない。満杯の間は、読み取りthreadが
/// 送る側で待つ（`std::sync::mpsc::sync_channel`）。入力は人が打つ行であり、上限のない確保を避けるための値である
/// （`CONTRIBUTING.md`の「Rust」の「real-timeまたは長時間動作するpathでは、上限のないallocationを避ける」）。
const EVENT_QUEUE_CAPACITY: usize = 16;
/// 読み取りthreadのstack（byte）。`crate::touch`のconsole threadと同じ大きさで、足りるかは実機で確かめていない。
const THREAD_STACK_BYTES: usize = 6144;

/// consoleから受けた事象。
pub enum ConsoleEvent {
    /// 改行までの1行（改行を含まない）。
    Line(String),
    /// [`MAX_DEBUG_LINE_BYTES`]を超えた行。改行まで捨てた。値は、その行の改行を除くbyte数。
    TooLong(usize),
    /// 読み取りに失敗した（threadは止まる）。
    ReadFailed(String),
    /// 空の行（改行だけ）。**`bench-servo-calib-18`のbuildだけが受ける**（仕様が改行だけの行をlogに出すと定めるため。
    /// `debug-motion-19`のbuildは空行を事象にしない）。CRとLFが続く場合は1つとして数える。
    #[cfg(feature = "bench-servo-calib-18")]
    Empty,
    /// UTF-8として読めない行。値は、その行の改行を除くbyte数。**`bench-servo-calib-18`のbuildだけが受ける**
    /// （他のbuildは、不正なbyteを置き換えて`Line`にする）。
    #[cfg(feature = "bench-servo-calib-18")]
    NotUtf8(usize),
}

/// debug consoleの読み取り。threadを起こせなかった場合は何も受けない。
pub struct DebugConsole {
    rx: Option<mpsc::Receiver<ConsoleEvent>>,
}

impl DebugConsole {
    /// 読み取りthreadを起こす。
    pub fn start() -> Self {
        let (tx, rx) = mpsc::sync_channel(EVENT_QUEUE_CAPACITY);
        let rx = match std::thread::Builder::new()
            .name("debug_motion_console".into())
            .stack_size(THREAD_STACK_BYTES)
            .spawn(move || read_console(&tx))
        {
            Ok(_) => Some(rx),
            Err(err) => {
                log::error!("debug_motion_console_spawn_failed error={err}");
                None
            }
        };
        Self { rx }
    }

    /// 読み取りthreadを起こせたか。起こせなかった場合、[`DebugConsole::try_recv`]は何も返さない
    /// （`bench-servo-calib-18`は、これで`servo_calib_18_confirmation_failed`を出して終える）。
    #[cfg(feature = "bench-servo-calib-18")]
    pub fn is_running(&self) -> bool {
        self.rx.is_some()
    }

    /// 受けた事象を1件取り出す。無ければ`None`。
    pub fn try_recv(&self) -> Option<ConsoleEvent> {
        self.rx.as_ref()?.try_recv().ok()
    }
}

fn read_console(tx: &mpsc::SyncSender<ConsoleEvent>) {
    #[cfg(feature = "bench-servo-calib-18")]
    log::info!(
        "servo_calib_18_thread_info thread=console_reader name={:?} core={:?}",
        std::thread::current().name(),
        esp_idf_svc::hal::cpu::core(),
    );
    let mut stdin = std::io::stdin();
    let mut line: Vec<u8> = Vec::with_capacity(MAX_DEBUG_LINE_BYTES);
    let mut overflowed = false;
    // 現在の行の、改行を除くbyte数（上限を超えた分も数える）。
    let mut line_bytes: usize = 0;
    #[cfg(feature = "bench-servo-calib-18")]
    let mut previous_was_cr = false;
    let mut buf = [0_u8; READ_BYTES];
    loop {
        let n = match stdin.read(&mut buf) {
            Ok(n) => n,
            Err(err) if matches!(err.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => 0,
            Err(err) => {
                let _ = tx.send(ConsoleEvent::ReadFailed(err.to_string()));
                return;
            }
        };
        if n == 0 {
            std::thread::sleep(Duration::from_millis(IDLE_SLEEP_MS));
            continue;
        }
        for &byte in &buf[..n] {
            let event = match byte {
                b'\r' | b'\n' => {
                    let event = if overflowed {
                        Some(ConsoleEvent::TooLong(line_bytes))
                    } else if line.is_empty() {
                        // CRLFのLFは、CRで終えた行の続きであり、空行ではない。
                        #[cfg(feature = "bench-servo-calib-18")]
                        let empty = if byte == b'\n' && previous_was_cr {
                            None
                        } else {
                            Some(ConsoleEvent::Empty)
                        };
                        #[cfg(not(feature = "bench-servo-calib-18"))]
                        let empty = None;
                        empty
                    } else {
                        // `bench-servo-calib-18`は、不正なUTF-8の行を置き換えずに、byte数だけを持つ事象にする
                        // （`ignored_after_end`の`len`をbyte数にするため）。
                        #[cfg(feature = "bench-servo-calib-18")]
                        let text = match std::str::from_utf8(&line) {
                            Ok(text) => Some(ConsoleEvent::Line(text.to_owned())),
                            Err(_) => Some(ConsoleEvent::NotUtf8(line_bytes)),
                        };
                        #[cfg(not(feature = "bench-servo-calib-18"))]
                        let text = Some(ConsoleEvent::Line(
                            String::from_utf8_lossy(&line).into_owned(),
                        ));
                        text
                    };
                    line.clear();
                    overflowed = false;
                    line_bytes = 0;
                    event
                }
                other => {
                    line_bytes = line_bytes.saturating_add(1);
                    if line.len() < MAX_DEBUG_LINE_BYTES {
                        line.push(other);
                    } else {
                        overflowed = true;
                    }
                    None
                }
            };
            #[cfg(feature = "bench-servo-calib-18")]
            {
                previous_was_cr = byte == b'\r';
            }
            if let Some(event) = event {
                if tx.send(event).is_err() {
                    return;
                }
            }
        }
    }
}
