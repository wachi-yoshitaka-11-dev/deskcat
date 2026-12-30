//! `LCD-*`と`TOUCH-*`が使うSPI hostへの書き込み口。
//!
//! `SpiDeviceDriver`（hardware CSなし）で、busを転送ごとに取り、`Rc<SpiDriver>`を共有する。LCDとタッチが同じhostにdeviceを持てる。
//! CSは持たない（呼び出し側が自前のGPIOで扱う）。

// `crate::display`と同じく、moduleごと`#[cfg]`で落とさず全buildでcompileする。
#![allow(dead_code)]

use std::rc::Rc;

use esp_idf_svc::hal::spi::config::{Config as SpiConfig, MODE_0};
use esp_idf_svc::hal::spi::{SpiDeviceDriver, SpiDriver};
use esp_idf_svc::hal::units::Hertz;
use esp_idf_svc::sys::EspError;

pub struct SpiPort<'d>(SpiDeviceDriver<'d, Rc<SpiDriver<'d>>>);

fn config(clock_hz: u32) -> SpiConfig {
    SpiConfig::new().baudrate(Hertz(clock_hz)).data_mode(MODE_0)
}

impl<'d> SpiPort<'d> {
    /// 共有する`driver`に、`clock_hz`のdeviceを1つ足す。
    pub fn shared(driver: Rc<SpiDriver<'d>>, clock_hz: u32) -> Result<Self, EspError> {
        Ok(Self(SpiDeviceDriver::new(
            driver,
            Option::<esp_idf_svc::hal::gpio::AnyOutputPin>::None,
            &config(clock_hz),
        )?))
    }

    pub fn write(&mut self, words: &[u8]) -> Result<(), EspError> {
        self.0.write(words)
    }

    pub fn transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), EspError> {
        self.0.transfer(read, write)
    }
}
