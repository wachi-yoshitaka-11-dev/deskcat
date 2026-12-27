//! LCDとタッチが共有する3本（`LCD-CS`・`TOUCH-CS`・`LCD-RST`）。待つ間は低いHighに、送受信の間だけ強いHighにする。
//!
//! 順番は[`deskcat_core::select_lines`]、ピンの切り替えは`deskcat_switched_high`が持つ。
//! 描く間とタッチを読む間は強いHighなので、LCDの電源＋0.3 Vの上限を超えうるまま残る（計算。`HW-TBD-043`）。

// LCDを使わない試験buildでもcompileする（`crate::display`と同じ）。
#![allow(dead_code)]

use std::cell::RefCell;
use std::rc::Rc;

use deskcat_core::select_lines::{Chip, SelectLines, Transfer};
use deskcat_switched_high::SwitchedHigh;
use esp_idf_svc::hal::delay::Ets;
use esp_idf_svc::hal::gpio::{Gpio16, Gpio21, Gpio22, InputPin, OutputPin, PinDriver, Pull};
use esp_idf_svc::sys::EspError;

/// 弱めてから線を読むまでの時間。外付けのpull-upが無い線がLowへ落ちるのを待つ
/// （中の抵抗90 kΩと線の容量100 pFと置いて、時定数は約9 µs）。
const SETTLE_US: u32 = 100;

struct Inner {
    lines: SelectLines<SwitchedHigh>,
    weaken_failures: u32,
}

/// 3本の持ち主。LCDとタッチのdriverが1つずつ持つ。main taskだけが使う。
#[derive(Clone)]
pub struct BusLines(Rc<RefCell<Inner>>);

impl BusLines {
    /// 3本をHighにしてから作る。**LCDとタッチへ何かを送る前に呼ぶ。**
    ///
    /// 外付けのpull-upが無いと読めた線は、弱めずに強いHighのままにする。
    pub fn new(
        lcd_cs: Gpio22<'static>,
        touch_cs: Gpio21<'static>,
        lcd_rst: Gpio16<'static>,
    ) -> Result<Self, EspError> {
        let mut lines = SelectLines::new(high(lcd_cs)?, high(touch_cs)?, high(lcd_rst)?);
        Ets::delay_us(SETTLE_US);
        let [lcd_cs, touch_cs, lcd_rst] = lines.keep_strong_if_low()?;
        if lcd_cs || touch_cs || lcd_rst {
            log::warn!(
                "bus_lines_kept_strong lcd_cs={lcd_cs} touch_cs={touch_cs} lcd_rst={lcd_rst}"
            );
        }
        Ok(Self(Rc::new(RefCell::new(Inner {
            lines,
            weaken_failures: 0,
        }))))
    }

    /// `chip`を選んで`body`を実行する。**`body`の中から、この型の関数を呼ばない。**
    pub fn transfer<T>(
        &self,
        chip: Chip,
        body: impl FnOnce() -> Result<T, EspError>,
    ) -> Result<T, EspError> {
        let mut inner = self.0.borrow_mut();
        let done = inner.lines.transfer(chip, body);
        inner.finish(done)
    }

    /// `LCD-RST`をLowにして`hold`を実行し、Highへ戻す。
    pub fn reset_lcd(&self, hold: impl FnOnce()) -> Result<(), EspError> {
        let mut inner = self.0.borrow_mut();
        let done = inner.lines.reset_lcd(hold);
        inner.finish(done)
    }

    /// 3本を強いHighにする。
    pub fn hold_high(&self) -> Result<(), EspError> {
        self.0.borrow_mut().lines.hold_high()
    }
}

impl Inner {
    /// 弱められなくても送受信は成功なので、logだけを出す。同じ失敗が転送ごとに続きうるので、件数が2の累乗のときだけ出す。
    fn finish<T>(&mut self, done: Transfer<T, EspError>) -> Result<T, EspError> {
        if let Err(err) = done.weakened {
            self.weaken_failures = self.weaken_failures.saturating_add(1);
            if self.weaken_failures.is_power_of_two() {
                log::error!(
                    "bus_lines_weaken_failed error={err} count={}",
                    self.weaken_failures
                );
            }
        }
        done.result
    }
}

/// open-drainとpull-downで作り、Highにする。
fn high(pin: impl InputPin + OutputPin + 'static) -> Result<SwitchedHigh, EspError> {
    let mut pin = PinDriver::input_output_od(pin, Pull::Down)?;
    pin.set_high()?;
    Ok(SwitchedHigh::new(pin))
}
