//! ADC1のピンを、内部の抵抗でGNDか3.3 Vへ引いた状態で読む。ピンは出力にしない。
//!
//! **`unsafe`はこのcrateの1か所だけである。**`esp-idf-hal` 0.46.2の`AdcChannelDriver::new`は、ピンを受け取ったまま返さず、
//! 引く抵抗を外す（ESP-IDF v5.5.3の`gpio_config_as_analog`）。その後に抵抗を付ける安全な関数は無い。
//!
//! **ピンの番号を受け取る関数を足さない。**受け取るのはピンそのものだけで、ADC1のピンに限る。ほかのdriverが持つピンと、
//! ADC1でないピン（servoのGPIO27など）は渡せない。

use core::borrow::Borrow;

use esp_idf_svc::hal::adc::oneshot::config::AdcChannelConfig;
use esp_idf_svc::hal::adc::oneshot::{AdcChannelDriver, AdcDriver};
use esp_idf_svc::hal::adc::{AdcChannel, ADCU1};
use esp_idf_svc::hal::gpio::{ADCPin, OutputPin, Pull};
use esp_idf_svc::sys::{esp, gpio_num_t, gpio_set_pull_mode, EspError};

/// 引く抵抗を切り替えられるADC1のピン。
pub struct PulledAdc<'d, C, M>
where
    C: AdcChannel<AdcUnit = ADCU1>,
    M: Borrow<AdcDriver<'d, ADCU1>>,
{
    channel: AdcChannelDriver<'d, C, M>,
    pin: gpio_num_t,
}

impl<'d, C, M> PulledAdc<'d, C, M>
where
    C: AdcChannel<AdcUnit = ADCU1>,
    M: Borrow<AdcDriver<'d, ADCU1>>,
{
    /// どこへも引かない状態で始める。`OutputPin`を求めるのは、内部の抵抗を持つピンに限るためである（GPIO34〜39は持たない）。
    pub fn new(
        adc: M,
        pin: impl ADCPin<AdcChannel = C> + OutputPin + 'd,
        config: &AdcChannelConfig,
    ) -> Result<Self, EspError> {
        let number = pin.pin() as gpio_num_t;
        Ok(Self {
            channel: AdcChannelDriver::new(adc, pin, config)?,
            pin: number,
        })
    }

    /// `pull`へ引いている間だけ`read`を呼び、結果によらず引く抵抗を外す。
    ///
    /// 1つ目は読みの結果（抵抗を付けられなければ`read`を呼ばない）、2つ目は抵抗を外した結果である。
    pub fn with_pull<T>(
        &mut self,
        pull: Pull,
        read: impl FnOnce(&mut AdcChannelDriver<'d, C, M>) -> Result<T, EspError>,
    ) -> (Result<T, EspError>, Result<(), EspError>) {
        let value = match self.set_pull(pull) {
            Ok(()) => read(&mut self.channel),
            Err(err) => Err(err),
        };
        (value, self.set_pull(Pull::Floating))
    }

    #[allow(unsafe_code)]
    fn set_pull(&mut self, pull: Pull) -> Result<(), EspError> {
        // SAFETY: 番号は、`new`が受け取って`channel`へ渡したピンのものである。`channel`が在る間、ほかのcodeは同じピンを持てず、
        // `&mut self`なので切り替えは同時に走らない。ESP-IDFのこの関数はpointerを取らず、ピンの向きも出す値も変えない。
        esp!(unsafe { gpio_set_pull_mode(self.pin, pull.into()) })
    }
}
