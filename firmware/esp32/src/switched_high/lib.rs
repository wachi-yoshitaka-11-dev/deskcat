//! 使っている途中のピンで、Highを強く出すか、外付けのpull-upに任せるかを切り替える。
//!
//! **`unsafe`はこのcrateの1か所だけである。**`esp-idf-hal` 0.46.2の向きを変える関数（`PinDriver::try_into_*`）は、
//! 戻るときに元のdriverの`Drop`が走り、同じピンを無効にするので使えない。
//!
//! **ピンの番号を受け取る関数を足さない。**受け取るのは作り終えた`PinDriver`だけである。
//! 1つのピンの`PinDriver`は1つしか作れないので、ほかのdriverが持つピン（servoのGPIO27など）には触れない。

use deskcat_core::select_lines::HighLine;
use esp_idf_svc::hal::gpio::{InputOutput, PinDriver};
use esp_idf_svc::sys::{
    esp, gpio_mode_t, gpio_mode_t_GPIO_MODE_INPUT_OUTPUT, gpio_mode_t_GPIO_MODE_INPUT_OUTPUT_OD,
    gpio_set_direction, EspError,
};

/// Highの強さを切り替えられるピン。
pub struct SwitchedHigh(PinDriver<'static, InputOutput>);

impl SwitchedHigh {
    /// `PinDriver::input_output_od`に`Pull::Down`を付けて作ったdriverを渡す。引く抵抗は、切り替えても付いたままである。
    pub fn new(pin: PinDriver<'static, InputOutput>) -> Self {
        Self(pin)
    }

    #[allow(unsafe_code)]
    fn set_mode(&mut self, mode: gpio_mode_t) -> Result<(), EspError> {
        // SAFETY: 番号は、このstructが所有する`PinDriver`のものである。driverが在る間、ほかのcodeは同じピンのdriverを作れず、
        // `&mut self`なので切り替えは同時に走らない。`mode`は下の2つだけで、どちらも`PinDriver`の型（`InputOutput`）と合う。
        // ESP-IDFのこの関数はpointerを取らず、出す値も引く抵抗も変えない。
        esp!(unsafe { gpio_set_direction(self.0.pin() as _, mode) })
    }
}

impl HighLine for SwitchedHigh {
    type Error = EspError;

    fn set_high(&mut self, high: bool) -> Result<(), EspError> {
        self.0.set_level(high.into())
    }

    fn strengthen(&mut self) -> Result<(), EspError> {
        self.set_mode(gpio_mode_t_GPIO_MODE_INPUT_OUTPUT)
    }

    fn weaken(&mut self) -> Result<(), EspError> {
        self.set_mode(gpio_mode_t_GPIO_MODE_INPUT_OUTPUT_OD)
    }

    fn is_high(&self) -> bool {
        self.0.is_high()
    }
}
