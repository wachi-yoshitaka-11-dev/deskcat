//! `ENV-01`（BME280）のI2C driver。
//!
//! [Issue #16](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/16) の受け入れ条件
//! （Device識別情報とcalibration処理の検証、raw値と変換値の観測）のうち、この段階では
//! Chip ID と補正係数の読み出し、forced mode での測定開始、raw burst read を扱う。
//! byte の復号・補償演算は host test 可能な `deskcat_core::sensor::env` が担う。
//!
//! 製品buildは、`crate::env_report::EnvReporter`が同じdriverを呼んで60 sごとに測る（#487。`crate::i2c_bus`でtapとbusを共有する）。
//! `main()`は`crate::run_i2c_bringup`からこのdriverを呼び、生byteをlogへ出す
//! （一致判定はしない。`main.rs`のmodule doc参照）。**2026-09-22に、`35bcc36`のbuildをESP32へ書き込み、ESP32`3V3` pin給電で
//! `ACCEL-01`／`ENV-01`へ初回通電して、この読み出しに応答を得た**（生byte `0x60`。
//! 一致判定はしていない。記録は[EXP-015](../../../docs/hardware/experiment-log.md)が正本であり、
//! **ここへ再掲しない**）。**それより後の変更を含むbuildは、実機で動かした記録が無い。**
//! この追加実装も VM の ESP32 build・Clippy と host test までであり、
//! raw／変換値、reference との比較、通電中の動作は未検証である。
//! 実機での動作確認は人間の監視下で行う別工程である
//! （[Hardware Safety Policy](../../../docs/governance/hardware-safety-policy.md)
//! 「人間の監視が必要な操作」）。
//!
//! # 配線の根拠
//!
//! pin割り当ては
//! [`docs/hardware/gpio-assignment.md`](../../../docs/hardware/gpio-assignment.md)
//! の`信号inventory`が正本である。`ENV-SDA`はGPIO25、`ENV-SCL`はGPIO26であり、いずれも
//! `ACCEL-01`（[Issue #15](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/15)）
//! と共有するbusである（同文書の`信号inventory`の`ENV-SCL`行「ACCEL-01と共有」が、`ACCEL-SCL`行と同じ
//! GPIO26であることと一致）。
//! **このmoduleはbus(`I2cDriver`)を所有しない。**呼び出し側（`main.rs`）が1つのbusを
//! 作り、`Adxl345`（`#15`側のdriver、`crate::accel`）と共有する設計であるため、
//! [`Bme280`]は自分のI2C addressだけを持ち、各methodは呼び出し側が渡す
//! `&mut I2cDriver`を借りる。
//!
//! bus speedはStandard-mode（100 kHz）を使う（同文書「初回bring-upのmode決定」節、
//! 2026-09-06決定）。ESP32内蔵のweak pull-upは有効にしない。同文書の`I2C busの実効
//! pull-up`節が導出したpull-up値（ADXL345側`01C`並列5.00 kΩ ∥ 外部4.7 kΩ ≈ 2.42 kΩ）は
//! 外部pull-upだけを前提にしており、ESP32内蔵pull-up（typ 45 kΩ）を含めていないため。
//!
//! # I2C addressについて
//!
//! **このmoduleはaddressを定数で持たない。**`0x76`（`SDO`→GND）／`0x77`（`SDO`→VDD）の
//! どちらになるかは配線で決まり、まだ配線していない（同文書「I2C addressの選択」節。
//! 安全要件5項目に効かない一般値扱いであり、未確定でも着手を止めない）。呼び出し側が
//! [`Bme280::new`]へ渡す。
//!
//! # register・timingの根拠
//!
//! 一次資料は**Bosch BME280 Data Sheet Revision 1.24**
//! （<https://www.bosch-sensortec.com/media/boschsensortec/downloads/datasheets/bst-bme280-ds002.pdf>、
//! `docs/hardware/sensor-datasheet-notes.md`が既に引用しているものと同一revision）。
//!
//! - Chip ID register（`0xD0`）。reset値は`0x60`（同文書`sensor-datasheet-notes.md`が
//!   既に記録済み。**ここへ再掲しない**）。identify判定（`0x60`との一致）は呼び出し側の
//!   責務とする（[`crate::accel::Adxl345`]と同じ「捏造しない」形。このmoduleは生byteを
//!   返すだけで、BME280であると断定しない）。

use esp_idf_svc::hal::delay::{TickType, TickType_t};
use esp_idf_svc::hal::i2c::I2cDriver;
use esp_idf_svc::sys::EspError;

use crate::config;
#[cfg(any(feature = "env-sample-16", deskcat_product_mode))]
use deskcat_core::sensor::env::{CALIB_H_LEN, CALIB_TP_LEN, RAW_LEN};

/// Chip ID register。Bosch BME280 Data Sheet Revision 1.24（module doc参照）。
const REG_CHIP_ID: u8 = 0xD0;
#[cfg(any(feature = "env-sample-16", deskcat_product_mode))]
const REG_CALIB_TP: u8 = 0x88;
#[cfg(any(feature = "env-sample-16", deskcat_product_mode))]
const REG_CALIB_H: u8 = 0xE1;
#[cfg(any(feature = "env-sample-16", deskcat_product_mode))]
const REG_STATUS: u8 = 0xF3;
#[cfg(any(feature = "env-sample-16", deskcat_product_mode))]
const REG_CTRL_HUM: u8 = 0xF2;
#[cfg(any(feature = "env-sample-16", deskcat_product_mode))]
const REG_CTRL_MEAS: u8 = 0xF4;
#[cfg(any(feature = "env-sample-16", deskcat_product_mode))]
const REG_RAW: u8 = 0xF7;
/// Bosch §5.4.3 Table 20（`osrs_h`）、§5.4.5 Tables 23–25（`osrs_t`・`osrs_p`・`mode`）。
/// 既定は全 channel ×1、forced（`ctrl_meas` = `0b001_001_01`）。
/// `env-sample-16-slow` は全 channel ×16（`osrs_*` = `0b101`、`ctrl_meas` = `0b101_101_01`）。
#[cfg(any(
    all(feature = "env-sample-16", not(feature = "env-sample-16-slow")),
    deskcat_product_mode
))]
const CTRL_HUM: u8 = 0x01;
#[cfg(any(
    all(feature = "env-sample-16", not(feature = "env-sample-16-slow")),
    deskcat_product_mode
))]
const CTRL_MEAS_FORCED: u8 = 0x25;
#[cfg(feature = "env-sample-16-slow")]
const CTRL_HUM: u8 = 0x05;
#[cfg(feature = "env-sample-16-slow")]
const CTRL_MEAS_FORCED: u8 = 0xB5;

/// [`Bme280::read_chip_id`]の1 transactionのtimeout（tick）。
///
/// **`esp_idf_svc::hal::delay::BLOCK`（無期限）を使わない。**理由と値の正本は
/// [`crate::accel`]側の同名定数と同じであり（`SDA`固着時に呼び出しが返らないと、
/// 人には「何も出ない」以外の情報が届かない。
/// [Issue #451](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/451)）、
/// 値と導出は[`crate::config::I2C_TRANSACTION_TIMEOUT_MS`]が持つ。**ここへ再掲しない。**
const READ_TIMEOUT_TICKS: TickType_t =
    TickType::new_millis(config::I2C_TRANSACTION_TIMEOUT_MS).ticks();

/// `ENV-01`（BME280）のI2C driver。
///
/// **busを所有しない。**`i2c`引数として呼び出し側の`&mut I2cDriver`を都度借りる
/// （module doc参照）。保持するのは自分のI2C addressだけである。
pub struct Bme280 {
    address: u8,
}

impl Bme280 {
    /// I2C addressを指定してdriverを作る。**まだ通信しない。**
    ///
    /// `address`は`0x76`／`0x77`のいずれかであり、`SDO`の配線で決まる
    /// （module doc「I2C addressについて」参照）。呼び出し側が確定させる。
    #[must_use]
    pub const fn new(address: u8) -> Self {
        Self { address }
    }

    /// Chip ID register（`0xD0`）を読む。
    ///
    /// **生byteをそのまま返す。**BME280のreset値`0x60`との一致判定は呼び出し側の
    /// 責務とする（module doc参照）。
    ///
    /// **有限時間で返る。**timeoutは[`READ_TIMEOUT_TICKS`]であり、超えると
    /// `Err(EspError)`（`ESP_ERR_TIMEOUT`）になる。応答しないsensorとbus固着を
    /// この関数は区別しない。**区別するのはlogを読む人間である。**
    pub fn read_chip_id(&self, i2c: &mut I2cDriver<'_>) -> Result<u8, EspError> {
        self.read_byte(i2c, REG_CHIP_ID)
    }

    fn read_byte(&self, i2c: &mut I2cDriver<'_>, register: u8) -> Result<u8, EspError> {
        let mut buf = [0u8; 1];
        i2c.write_read(self.address, &[register], &mut buf, READ_TIMEOUT_TICKS)?;
        Ok(buf[0])
    }

    /// §5.4.4 Table 21 の `measuring` と `im_update` を読む。
    #[cfg(any(feature = "env-sample-16", deskcat_product_mode))]
    pub fn read_status(&self, i2c: &mut I2cDriver<'_>) -> Result<u8, EspError> {
        self.read_byte(i2c, REG_STATUS)
    }

    /// §4.2.2 Table 16 の連続した補正レジスタ 2 領域を読む。
    /// byte の解釈は `deskcat_core::sensor::env::decode_calibration` が行う。
    #[cfg(any(feature = "env-sample-16", deskcat_product_mode))]
    pub fn read_calibration(
        &self,
        i2c: &mut I2cDriver<'_>,
    ) -> Result<([u8; CALIB_TP_LEN], [u8; CALIB_H_LEN]), EspError> {
        let mut tp = [0; CALIB_TP_LEN];
        let mut h = [0; CALIB_H_LEN];
        i2c.write_read(self.address, &[REG_CALIB_TP], &mut tp, READ_TIMEOUT_TICKS)?;
        i2c.write_read(self.address, &[REG_CALIB_H], &mut h, READ_TIMEOUT_TICKS)?;
        Ok((tp, h))
    }

    /// §5.4.3 の湿度 oversampling（既定 ×1、`env-sample-16-slow` は ×16）を設定する。ID 一致後だけ呼ぶ。
    #[cfg(any(feature = "env-sample-16", deskcat_product_mode))]
    pub fn configure_humidity(&self, i2c: &mut I2cDriver<'_>) -> Result<(), EspError> {
        i2c.write(self.address, &[REG_CTRL_HUM, CTRL_HUM], READ_TIMEOUT_TICKS)
    }

    /// §5.4.5 の温度・気圧 oversampling（既定 ×1、`env-sample-16-slow` は ×16）で forced mode を開始する。
    /// `ctrl_hum` の後に書く。ID 一致後だけ呼ぶ。
    #[cfg(any(feature = "env-sample-16", deskcat_product_mode))]
    pub fn start_forced(&self, i2c: &mut I2cDriver<'_>) -> Result<(), EspError> {
        i2c.write(
            self.address,
            &[REG_CTRL_MEAS, CTRL_MEAS_FORCED],
            READ_TIMEOUT_TICKS,
        )
    }

    /// §4.1 の 0xF7..0xFE を 1 回の burst で読む。
    #[cfg(any(feature = "env-sample-16", deskcat_product_mode))]
    pub fn read_raw(&self, i2c: &mut I2cDriver<'_>) -> Result<[u8; RAW_LEN], EspError> {
        let mut bytes = [0; RAW_LEN];
        i2c.write_read(self.address, &[REG_RAW], &mut bytes, READ_TIMEOUT_TICKS)?;
        Ok(bytes)
    }
}
