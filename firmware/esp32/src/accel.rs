//! `ACCEL-01`（ADXL345）のI2C driver。
//!
//! [Issue #15](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/15) の受け入れ条件
//! （Device IDと正確な変換の検証、offsetとnoiseの測定など）のうち、この段階では
//! **Device ID (register `0x00`) の読み出しに加え、`accel-sample-15`のための連続測定の設定とFIFOの読み出し**
//! （`configure_sampling`・`read_fifo_status`・`read_sample_bytes`）**を扱う**（[AGENTS.md](../../../AGENTS.md)
//! 「最終形を一度に作らず、単体から統合へ進める」）。calibration（offsetの補正）は別途進める。
//!
//! # 配線の根拠
//!
//! pin割り当ては
//! [`docs/hardware/gpio-assignment.md`](../../../docs/hardware/gpio-assignment.md)
//! の`信号inventory`が正本である。`ACCEL-SDA`はGPIO25、`ACCEL-SCL`はGPIO26であり、
//! いずれも`ENV-01`（[Issue #16](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/16)、
//! [`crate::env`]）と共有するbusである（同文書の`信号inventory`の`ACCEL-SDA`／`ACCEL-SCL`／`ENV-SDA`／
//! `ENV-SCL`の各行。`ENV-SDA`／`ENV-SCL`の行に「ACCEL-01と共有」とある）。**このmoduleはbus
//! (`I2cDriver`)を所有しない。**[`crate::env::Bme280`]と同じ理由（呼び出し側が1つの
//! busを作り、2つのdriverで共有する）で、[`Adxl345`]は自分のI2C addressだけを持ち、
//! 各methodは呼び出し側が渡す`&mut I2cDriver`を借りる。**`#16`のdriverと重複する
//! コードがあっても、2つしか無いうちは共通化しない**（3つ目が来たら検討する）。
//!
//! bus speedはStandard-mode（100 kHz）を使う（同文書「初回bring-upのmode決定」節、
//! 2026-09-06決定。[`crate::env`]と同じ根拠。**ここへ再掲しない**）。
//!
//! # I2C addressについて
//!
//! **このmoduleはaddressを定数で持たない。**`SDO`（`ALT ADDRESS`）の配線で
//! `0x1D`（`SDO`→VDD）／`0x53`（`SDO`→GND）のどちらになるかが決まる（同文書「I2C addressの選択」節。
//! 安全要件5項目に効かない一般値扱いであり、未確定でも着手を止めない。台帳は`HW-TBD-004`）。
//! `EXP-015`は、`SDO`を`GND`へ配線した`0x53`でDevice ID `0xE5`（期待値と同じ値）の読み出しを得た記録である
//! （[`docs/hardware/experiment-log.md`](../../../docs/hardware/experiment-log.md)が正本で、ここへ再掲しない）。
//! 呼び出し側（`main.rs`の`ACCEL_I2C_ADDRESS`）が[`Adxl345::new`]へ渡す。
//!
//! # register・timingの根拠
//!
//! tap検出のレジスタ（`crate::accel`の`configure_tap`・`read_int_source`）の出所は、`deskcat_core::sensor::tap`のmodule docが持つ
//! （**Rev. 0**を読んだ。**Rev. Gと同じかは独立に確認していない**）。
//!
//! 連続測定のregister（`configure_sampling`・`read_fifo_status`・`read_sample_bytes`）の出所は、`deskcat_core::sensor::accel`のmodule docが持つ
//! （**Rev. E**を読んだ。**Rev. Gと同じかは独立に確認していない**）。連続測定も`read_int_source`でOverrunを読む。
//! addressは上のtapと同じ`deskcat_core::sensor::tap::REG_INT_SOURCE`で、Overrun（D0）の読み方の出所は`deskcat_core::sensor::accel`のmodule docである。
//!
//! 一次資料は**Analog Devices ADXL345 Data Sheet Rev. G**
//! （<https://www.analog.com/media/en/technical-documentation/data-sheets/adxl345.pdf>、
//! `docs/hardware/sensor-datasheet-notes.md`が既に引用しているものと同一revision）。
//!
//! - Device ID register（`0x00`、`DEVID`、Read Only）。reset値は`0xE5`
//!   （`docs/hardware/sensor-datasheet-notes.md`の`Accelerometer`節`ICの値`表の`Device ID register／value`行「`DEVID`（address `0x00`、
//!   Read Only）。reset値`11100101`＝`0xE5`（`The DEVID register holds a fixed device
//!   ID code of 0xE5 (345 octal)`）。Table 19 page 23、Register 0x00節 page 24」。
//!   **ここへ再掲しない**）。identify判定（`0xE5`との一致）は呼び出し側の責務とする
//!   （[`crate::env::Bme280::read_chip_id`]と同じ「捏造しない」形。このmoduleは
//!   生byteを返すだけで、ADXL345であると断定しない）。
//!
//! `main()`は`crate::run_i2c_bringup`からこのdriverを呼び、生byteをlogへ出す
//! （`run_i2c_bringup`は一致判定をしない。`tap-21`付きbuildでは呼び出し側の`start_tap`が判定する。`main.rs`のmodule doc参照）。**2026-09-22に、`35bcc36`のbuildをESP32へ書き込み、ESP32`3V3` pin給電で
//! `ACCEL-01`／`ENV-01`へ初回通電して、この読み出しに応答を得た**（生byte `0xe5`。
//! 一致判定はしていない。記録は[EXP-015](../../../docs/hardware/experiment-log.md)が正本であり、
//! **ここへ再掲しない**）。**それより後の変更を含むbuildの実機の記録は、tap用の`configure_tap`が`EXP-021`（`read_int_source`は`EXP-021`と`EXP-033`の両方で動いた）、連続測定用の`configure_sampling`・`read_fifo_status`・`read_sample_bytes`が`EXP-033`にある（`EXP-033`で書き込んだ版は、overrunの確認の位置などが今のcodeと違う。`crate::accel_sample`のmodule doc）。それ以外の変更を含むbuildは、実機で動かした記録が無い。**
//! 実機での動作確認は人間の監視下で行う別工程である
//! （[Hardware Safety Policy](../../../docs/governance/hardware-safety-policy.md)
//! 「人間の監視が必要な操作」）。

use esp_idf_svc::hal::delay::{TickType, TickType_t};
use esp_idf_svc::hal::i2c::I2cDriver;
use esp_idf_svc::sys::EspError;

use crate::config;

/// Device ID register。Analog Devices ADXL345 Data Sheet Rev. G（module doc参照）。
const REG_DEVID: u8 = 0x00;

/// `DEVID`のreset値（固定のdevice ID）。`docs/hardware/sensor-datasheet-notes.md`の`Device ID register／value`行が出所である。
/// tap検出の設定を書く前に、このaddressの先がADXL345であることを、この値で確かめる（`main.rs`の`start_tap`）。
#[cfg_attr(
    not(any(feature = "tap-21", feature = "accel-sample-15")),
    allow(dead_code)
)]
pub const EXPECTED_DEVICE_ID: u8 = 0xE5;

/// [`Adxl345::read_device_id`]・[`Adxl345::configure_tap`]・[`Adxl345::read_int_source`]・[`Adxl345::configure_sampling`]・[`Adxl345::read_fifo_status`]・[`Adxl345::read_sample_bytes`]の1 transactionのtimeout（tick）。
///
/// **`esp_idf_svc::hal::delay::BLOCK`（無期限）を使わない。**`SDA`がLowのまま固着した
/// 場合（配線ミス、jumper未設定など）に呼び出しが返らず、`main()`がheartbeatのloopへ
/// 到達しないため、人には「何も出ない」以外の情報が届かない。それでは「ハングした」
/// 「起動していない」「センサが無い」を区別できない
/// （[Issue #451](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/451)）。
///
/// 値と導出は[`crate::config::I2C_TRANSACTION_TIMEOUT_MS`]が正本である。
/// **ここへ再掲しない。**[`crate::env`]も同じ定数から同じ換算で作る。
const READ_TIMEOUT_TICKS: TickType_t =
    TickType::new_millis(config::I2C_TRANSACTION_TIMEOUT_MS).ticks();

/// `ACCEL-01`のI2C driver。
///
/// **busを所有しない。**`i2c`引数として呼び出し側の`&mut I2cDriver`を都度借りる
/// （module doc参照）。保持するのは自分のI2C addressだけである。
pub struct Adxl345 {
    address: u8,
}

impl Adxl345 {
    /// I2C addressを指定してdriverを作る。**まだ通信しない。**
    ///
    /// `address`は`0x1D`（`SDO`→VDD）／`0x53`（`SDO`→GND）のいずれかであり、`SDO`の
    /// 配線で決まる（module doc「I2C addressについて」参照）。呼び出し側が確定させる。
    #[must_use]
    pub const fn new(address: u8) -> Self {
        Self { address }
    }

    /// Device ID register（`0x00`）を読む。
    ///
    /// **生byteをそのまま返す。**ADXL345のreset値`0xE5`との一致判定は呼び出し側の
    /// 責務とする（module doc参照）。
    ///
    /// **有限時間で返る。**timeoutは[`READ_TIMEOUT_TICKS`]であり、超えると
    /// `Err(EspError)`（`ESP_ERR_TIMEOUT`）になる。応答しないsensorとbus固着を
    /// この関数は区別しない。**区別するのはlogを読む人間である。**
    pub fn read_device_id(&self, i2c: &mut I2cDriver<'_>) -> Result<u8, EspError> {
        let mut buf = [0u8; 1];
        i2c.write_read(self.address, &[REG_DEVID], &mut buf, READ_TIMEOUT_TICKS)?;
        Ok(buf[0])
    }

    /// tap検出の設定を書く（`deskcat_core::sensor::tap::shake::registers`の順。`shake`が`None`なら`deskcat_core::sensor::tap::SETUP`と同じ）。
    /// 最初に失敗した書き込みで止めて`Err`を返す。1 transactionごとに[`READ_TIMEOUT_TICKS`]で有限時間に返る。
    /// `shake`が`Some`のときは、揺れの設定も書く（書くregisterは`registers`が持つ。ここへ再掲しない）。
    pub fn configure_tap(
        &self,
        i2c: &mut I2cDriver<'_>,
        shake: Option<&deskcat_core::sensor::tap::shake::ShakeConfig>,
    ) -> Result<(), EspError> {
        for &(register, value) in deskcat_core::sensor::tap::shake::registers(shake).as_slice() {
            i2c.write(self.address, &[register, value], READ_TIMEOUT_TICKS)?;
        }
        Ok(())
    }

    /// `INT_SOURCE`（`0x30`）を読む。**読むとtapのbitが消える**（`deskcat_core::sensor::tap`のmodule doc）。
    pub fn read_int_source(&self, i2c: &mut I2cDriver<'_>) -> Result<u8, EspError> {
        let mut buf = [0u8; 1];
        i2c.write_read(
            self.address,
            &[deskcat_core::sensor::tap::REG_INT_SOURCE],
            &mut buf,
            READ_TIMEOUT_TICKS,
        )?;
        Ok(buf[0])
    }

    /// 連続測定の設定を書く（`deskcat_core::sensor::accel::SETUP`の順）。最初に失敗した書き込みで止めて`Err`を返す。
    /// 1 transactionごとに[`READ_TIMEOUT_TICKS`]で有限時間に返る。
    #[cfg_attr(not(feature = "accel-sample-15"), allow(dead_code))]
    pub fn configure_sampling(&self, i2c: &mut I2cDriver<'_>) -> Result<(), EspError> {
        for (register, value) in deskcat_core::sensor::accel::SETUP {
            i2c.write(self.address, &[register, value], READ_TIMEOUT_TICKS)?;
        }
        Ok(())
    }

    /// `FIFO_STATUS`（`0x39`）を読む。生byteを返す（entriesは`deskcat_core::sensor::accel::fifo_entries`）。
    #[cfg_attr(not(feature = "accel-sample-15"), allow(dead_code))]
    pub fn read_fifo_status(&self, i2c: &mut I2cDriver<'_>) -> Result<u8, EspError> {
        let mut buf = [0u8; 1];
        i2c.write_read(
            self.address,
            &[deskcat_core::sensor::accel::REG_FIFO_STATUS],
            &mut buf,
            READ_TIMEOUT_TICKS,
        )?;
        Ok(buf[0])
    }

    /// `DATAX0`から6 byteを1 transactionで読む（datasheetは複数byteの一括読み出しを勧める）。
    /// Stream modeでは、読むたびにFIFOの先頭が1件進む。**復号は呼び出し側**（`deskcat_core::sensor::accel::decode_sample`）。
    #[cfg_attr(not(feature = "accel-sample-15"), allow(dead_code))]
    pub fn read_sample_bytes(&self, i2c: &mut I2cDriver<'_>) -> Result<[u8; 6], EspError> {
        let mut buf = [0u8; 6];
        i2c.write_read(
            self.address,
            &[deskcat_core::sensor::accel::REG_DATAX0],
            &mut buf,
            READ_TIMEOUT_TICKS,
        )?;
        Ok(buf)
    }
}
