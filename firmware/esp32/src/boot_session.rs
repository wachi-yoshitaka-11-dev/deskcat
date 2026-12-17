//! ESP32の`boot`の1回の送出（仕様の「`boot`」）と、ESP32の`(sid, id)`の採番。
//!
//! Pi linkを持つbuild（どのbuildが持つかは`main.rs`のmodule doc「buildの構成」節）で使う。`main.rs`の`generate_sid`が
//! 選んだ`sid`で、起動後に`boot`を1回だけ送る。**ACKを待たず、再送しない。**Piとのsessionは、Piの`hello`
//! だけで確立する（`crate::pi_link`）。`boot`が失われても、Piは`hello`のACKのEnvelopeからESP32の`sid`を知る。
//!
//! # ESP32の`(sid, id)`の採番
//!
//! ESP32がPi linkへ送る`boot`以外のmessageの`(sid, id)`は、[`BootSession::next_envelope`]の1か所で払い出す
//! （仕様の「Envelope」の「採番は単一の点で直列化し」）。`boot`は`id`＝1、それ以外は2から単調に増やす。`sid`は起動のときにだけ
//! 決まり、processの中で変えない（仕様の「Envelope」）。`u32`の上限値は`protocol_fault`のために予約し（仕様の「Envelope」）、払い出さない。
//! 上限値に達した後は新しい`id`を要する送出をすべて止める。
//!
//! # debug logへ出すもの
//!
//! `boot`の送出（`boot_tx`。1行の全byteをtx ring bufferへ積み終えた時点であり、wireへ出た
//! 時点ではない。`crate::pi_link::write_line`のcomment参照）を`log`へ出す。出力先はUART0（USB）であり、
//! Pi linkのUARTには出ない（`crate::console`参照）。

use std::time::Duration;

use deskcat_core::protocol::{encode_line, limits, Boot, Envelope, Frame, Message};
use esp_idf_svc::hal::delay::TickType;
use esp_idf_svc::hal::uart::UartDriver;

use crate::health::Health;

/// `boot`の`id`（仕様の「`boot`」。`sid`ごとに固定）。
const BOOT_ID: u32 = 1;

/// ESP32の`sid`と、`boot`以外のmessageの`id`の払い出し。
pub struct BootSession {
    sid: u32,
    reset_reason: &'static str,
    /// 次に払い出す`id`（module doc「ESP32の`(sid, id)`の採番」）。
    next_id: u32,
}

impl BootSession {
    /// `sid`で`boot`を1回送る。
    pub fn start(
        sid: u32,
        reset_reason: &'static str,
        health: &Health,
        uart: &mut UartDriver<'_>,
    ) -> Self {
        let session = Self {
            sid,
            reset_reason,
            next_id: BOOT_ID + 1,
        };
        session.send_boot(health, uart);
        session
    }

    /// `boot`以外のmessageに使う、新しい`(sid, id)`のEnvelopeを払い出す
    /// （module doc「ESP32の`(sid, id)`の採番」）。上限値に達していれば`None`を返す。
    pub fn next_envelope(&mut self, ts_ms: u64) -> Option<Envelope> {
        if self.next_id == u32::MAX {
            log::error!("pi_tx_id_exhausted sid={}", self.sid);
            return None;
        }
        let id = self.next_id;
        self.next_id += 1;
        Some(Envelope {
            v: limits::PROTOCOL_VERSION,
            sid: self.sid,
            id,
            ts_ms,
        })
    }

    fn send_boot(&self, health: &Health, uart: &mut UartDriver<'_>) {
        let boot = Boot {
            firmware: env!("CARGO_PKG_VERSION").to_owned(),
            board: crate::config::BOARD.to_owned(),
            reset_reason: self.reset_reason.to_owned(),
        };
        let ts_ms = health.uptime_ms();
        let frame = Frame::new(
            Envelope {
                v: limits::PROTOCOL_VERSION,
                sid: self.sid,
                id: BOOT_ID,
                ts_ms,
            },
            Message::Boot(boot),
        );
        match encode_line(&frame) {
            Ok(line) => {
                if crate::pi_link::write_line(uart, line.as_bytes()) {
                    log::info!(
                        "boot_tx sid={} id={} ts_ms={ts_ms} bytes={}",
                        self.sid,
                        BOOT_ID,
                        line.len()
                    );
                }
            }
            Err(err) => {
                // counterは持たない（`health.rs`のmodule doc）。logだけで分類する。
                log::error!("boot_encode_failed error={err}");
            }
        }
    }
}

/// 残り時間から、`UartDriver::read`へ渡す`TickType_t`を作る。
///
/// **切り上げる。**1ms以上は`TickType::new_millis`（esp-idf-hal 0.46.2
/// `delay.rs`89〜95行）が切り上げる。0msは0 tick（`delay::NON_BLOCK`）になり
/// `UartRxDriver::read`が即時returnする（`uart.rs`1211〜1217行）。**main loopは0 msを渡さず、
/// 1 ms以上へ丸めてから渡す**（0 tickの`read`はyieldせずに戻るため。`main.rs`のmain
/// loopのcomment）。
pub fn ticks_until(remaining: Duration) -> esp_idf_svc::hal::delay::TickType_t {
    TickType::from(remaining).into()
}
