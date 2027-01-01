//! `set_expression`（仕様の「`set_expression`」）の受理状態と、LCDへの表情の描画。
//! 日本語の `show_text` の描画 adapter も持つ。Pi link からの受信・ACKは`crate::pi_link`が扱う。
//!
//! 表情の図形と、受理の判定の順序、帯への分け方は`deskcat_core::face`が持つ（hostでtestできる）。
//! このmoduleは、それをLCD driver（`crate::display`）とPi link（`crate::pi_link`）へつなぐだけである。
//!
//! # 構成
//!
//! - `FaceState`: 全buildが持つ。LCDの状態（`DisplayState`）と、受理した最新の表情を持つ。
//!   製品buildと`face-21`試験buildが`Busy`／`Ready`にする。**表情を持たない試験build
//!   （`bringup-display-13`単独など）は、`set_expression`を`hardware_unavailable`で拒否する**（仕様の「Error code」）。
//!   `bringup-display-13`と組み合わせたbuildは、bring-upの間`busy`で拒否する。
//!   **製品buildと`face-21`付き試験buildは、Pi commandを受けなくても、描ける状態になった時点（製品と`face-21`単独は起動直後、
//!   `bringup-display-13`との組み合わせはbring-upが済んだ時点）で`neutral`を1回描く。**
//! - `FaceDrawer`: LCD driverを持ち、受けた表情を帯1本ずつ塗る。コメントは下の帯
//!   （`deskcat_core::face::TEXT_BAND_TOP`から下）だけに描き、表情は帯より上だけを塗るため、コメントの間も顔は消えず、
//!   表情の変更は反映される。期限が来たら帯だけを消す。1回の`FaceDrawer::poll`で帯かglyphを1本だけ
//!   塗ってmain loopへ戻る（描画の間もheartbeatとPi linkの受信を止めないため。`crate::display_test`と同じ方式）。
//!
//! # 確かめていないこと
//!
//! **このmoduleの振る舞いは、host testでは確かめていない。**`firmware/esp32`はhostのworkspaceから除外され、
//! `esp_idf_svc`へ依存するため、host testでは動かせない。判定と帯の分け方は`deskcat_core::face`のhost
//! testが固定している。製品buildを実機で動かした記録は、[README](../README.md)の「現在の状態」が持つ。
//! 描画と同時に動かしたときの`max_read_gap_ms`（`read`から戻って次の`read`を始めるまでの最大）の実測と、その範囲は、`main.rs`のmodule docの「timeout と、製品 build の loop の1周の長さの関係」が持つ。
//! 1帯の所要時間は実機の確認が要る。切り替えの補間はしない。`transition_ms`は上限の検査だけに使い、受けた表情へ
//! 即座に描き替える。

// 表情を持たない試験buildは`FaceDrawer`を使わないためdead_codeになる。
// moduleごと`#[cfg]`で落とさず、各試験buildでもcross-compileを確認する。
#![allow(dead_code)]

use std::time::Instant;

use deskcat_core::face::{
    color,
    text::{TextError, TextLayout, TextPresentation},
    DisplayState, Painter,
};
use deskcat_core::protocol::ExpressionName;

use crate::display::Ili9341;

/// 帯1本の行数。**安全要件の5項目に効かない値である**（描画の分け方であり、表示の内容を変えない）。
/// `crate::display_test::BAND_ROWS`と同じ値であり、1帯は320×16×2 byte（約10 KB）である。
pub const FACE_BAND_ROWS: u16 = 16;

// `deskcat_core::face`の画面の寸法は、`display`の寸法の複製である。向きを変えたときに食い違えば止める。
const _: () = assert!(deskcat_core::face::SCREEN_WIDTH == crate::display::WIDTH);
const _: () = assert!(deskcat_core::face::SCREEN_HEIGHT == crate::display::HEIGHT);

/// `set_expression`の受理状態。
#[derive(Debug)]
pub struct FaceState {
    display: DisplayState,
    requested: Option<ExpressionName>,
    /// `happy`の受理が、赤LEDにまだ渡されていないか。描画の`requested`とは別に持つ
    /// （描画が最新だけを残すのに対し、LEDは受理を取りこぼさないため）。
    react_pending: bool,
}

impl Default for FaceState {
    fn default() -> Self {
        Self::new()
    }
}

impl FaceState {
    /// 表情を描かない状態（`face-21`を持たないbuild）で作る。
    #[must_use]
    pub const fn new() -> Self {
        Self {
            display: DisplayState::Unavailable,
            requested: None,
            react_pending: false,
        }
    }

    /// LCDは初期化済みだが、bring-upの試験が使っていることを記録する（終われば描ける）。
    pub fn set_busy(&mut self) {
        self.display = DisplayState::Busy;
    }

    /// bring-upが失敗して終わり、LCDを使えなくなったことを記録する（待っても描けない）。
    pub fn set_unavailable(&mut self) {
        self.display = DisplayState::Unavailable;
    }

    /// 表情を描けるようになったことを記録する。
    pub fn set_ready(&mut self) {
        self.display = DisplayState::Ready;
    }

    /// LCDの状態。`set_expression`の判定へ渡す。
    #[must_use]
    pub const fn display_state(&self) -> DisplayState {
        self.display
    }

    /// 受理した表情を記録する。描画前に次が来たら、最新だけが残る。
    pub fn request(&mut self, name: ExpressionName) {
        self.requested = Some(name);
        if name == ExpressionName::Happy {
            self.react_pending = true;
        }
    }

    /// 受理した`happy`を1回分取り出す（赤LEDを点けるため。[`crate::led`]）。
    pub fn take_react_pulse(&mut self) -> bool {
        std::mem::take(&mut self.react_pending)
    }

    /// 未描画の表情を取り出す。
    pub fn take_request(&mut self) -> Option<ExpressionName> {
        self.requested.take()
    }
}

/// LCDへ表情を塗る。
pub struct FaceDrawer<'d> {
    lcd: Ili9341<'d>,
    painter: Option<Painter>,
    painter_name: Option<ExpressionName>,
    text: Option<TextLayout>,
    /// 帯の消去の進み。`HEIGHT`なら消去は無い。
    band_clear_y: u16,
    text_next_index: usize,
    text_started_at: Option<Instant>,
    presentation: TextPresentation,
    text_counters: TextCounters,
}

/// 文字表示の失敗を分類する。protocol status への追加は後続の統合段階で判断する。
#[derive(Debug, Default, Clone, Copy)]
pub struct TextCounters {
    pub empty: u64,
    pub too_long: u64,
    pub missing_glyph: u64,
    pub duration: u64,
    pub draw_failed: u64,
}

impl<'d> FaceDrawer<'d> {
    /// 初期化とbacklightの点灯を済ませたdriverを受け取る。
    pub fn new(lcd: Ili9341<'d>) -> Self {
        Self {
            lcd,
            painter: None,
            painter_name: None,
            text: None,
            band_clear_y: deskcat_core::face::TEXT_BAND_TOP,
            text_next_index: 0,
            text_started_at: None,
            presentation: TextPresentation::new(),
            text_counters: TextCounters::default(),
        }
    }

    /// `name`の表情を、最初から塗り直す。塗っている途中なら、そちらは捨てる。
    pub fn show(&mut self, name: ExpressionName) {
        self.painter = Painter::new(name, FACE_BAND_ROWS);
        self.painter_name = Some(name);
        log::info!("face_show name={name:?}");
    }

    /// コメントを下の帯に一時表示する。帯を消してから描く。表情の描画は中断しない（表情は帯にかからない）。
    /// 期限後は帯だけを消し、顔は描き直さない。
    ///
    /// # Errors
    ///
    /// glyph 不足、仮1行 layout 超過、空文字、仮 duration 上限超過。
    pub fn show_text(
        &mut self,
        text: &str,
        duration_ms: u32,
        now_ms: u64,
    ) -> Result<(), TextError> {
        let layout = TextLayout::new(text).inspect_err(|&error| {
            self.record_text_rejection(error);
        })?;
        self.presentation
            .show_text(duration_ms, now_ms)
            .inspect_err(|&error| {
                self.record_text_rejection(error);
            })?;
        self.text = Some(layout);
        self.band_clear_y = deskcat_core::face::TEXT_BAND_TOP;
        self.text_next_index = 0;
        self.text_started_at = Some(Instant::now());
        log::info!(
            "text_show chars={} duration_ms={duration_ms}",
            text.chars().count()
        );
        Ok(())
    }

    fn record_text_rejection(&mut self, error: TextError) {
        let counter = match error {
            TextError::Empty => &mut self.text_counters.empty,
            TextError::TooLong => &mut self.text_counters.too_long,
            TextError::MissingGlyph(_) => &mut self.text_counters.missing_glyph,
            TextError::Duration => &mut self.text_counters.duration,
        };
        *counter = counter.saturating_add(1);
        log::warn!("text_rejected category={error:?} code={:?}", error.code());
    }

    #[must_use]
    pub const fn text_counters(&self) -> TextCounters {
        self.text_counters
    }

    /// main loop の待機締切に文字消去時刻を含める。
    #[must_use]
    pub const fn text_deadline_ms(&self) -> Option<u64> {
        self.presentation.deadline_ms()
    }

    /// 塗る帯が残っているか。
    #[must_use]
    pub const fn is_drawing(&self) -> bool {
        self.painter.is_some()
            || self.band_clear_y < crate::display::HEIGHT
            || match &self.text {
                Some(layout) => self.text_next_index < layout.len(),
                None => false,
            }
    }

    /// 帯を1本だけ塗る。**失敗してもpanicしない。**失敗したら、その表情の残りを塗らずに諦める。
    pub fn poll(&mut self, now_ms: u64) {
        if self.presentation.expire(now_ms) {
            self.text = None;
            self.text_started_at = None;
            self.band_clear_y = deskcat_core::face::TEXT_BAND_TOP;
            log::info!("text_expired_clear_band");
        }
        if self.band_clear_y < crate::display::HEIGHT {
            let y0 = self.band_clear_y;
            let y1 = y0
                .saturating_add(FACE_BAND_ROWS - 1)
                .min(crate::display::HEIGHT - 1);
            if let Err(err) = self
                .lcd
                .fill_rect(0, y0, crate::display::WIDTH - 1, y1, color::BLACK)
            {
                // 消去が失敗したら、同じ帯を繰り返さず諦める（無限に再試行しない）。
                if self.text.is_some() {
                    self.text_draw_failed("clear", err, false);
                } else {
                    log::error!("band_clear_failed error={err}");
                    self.band_clear_y = crate::display::HEIGHT;
                }
            } else {
                self.band_clear_y = y1 + 1;
            }
            return;
        }
        if let Some(layout) = self.text.as_ref() {
            if let Some(cell) = layout.cell(self.text_next_index) {
                if let Err(err) = self.lcd.draw_glyph_cell(cell) {
                    self.text_draw_failed("glyph", err, true);
                } else {
                    self.text_next_index += 1;
                    if self.text_next_index == layout.len() {
                        if let Some(started_at) = self.text_started_at.take() {
                            log::info!(
                                "text_drawn chars={} accept_to_draw_ms={}",
                                layout.len(),
                                started_at.elapsed().as_millis()
                            );
                        }
                    }
                }
                return;
            }
        }
        let Some(painter) = self.painter.as_mut() else {
            return;
        };
        match painter.next_stripe() {
            Some(s) => {
                if let Err(err) = self.lcd.fill_rect(s.x0, s.y0, s.x1, s.y1, s.color) {
                    log::error!("face_draw_failed y={} error={err}", s.y0);
                    self.painter = None;
                    self.painter_name = None;
                }
            }
            None => {
                self.painter = None;
                let name = self.painter_name.take();
                log::info!("face_drawn name={name:?} uptime_ms={now_ms}");
            }
        }
    }

    /// コメントの描画の失敗を数え、表示を終える。`clear_band`なら、描きかけの帯を消す。
    fn text_draw_failed(&mut self, step: &str, err: esp_idf_svc::sys::EspError, clear_band: bool) {
        self.text_counters.draw_failed = self.text_counters.draw_failed.saturating_add(1);
        log::error!("text_draw_failed step={step} error={err}");
        self.text = None;
        self.text_started_at = None;
        self.presentation.cancel();
        self.band_clear_y = if clear_band {
            deskcat_core::face::TEXT_BAND_TOP
        } else {
            crate::display::HEIGHT
        };
    }
}
