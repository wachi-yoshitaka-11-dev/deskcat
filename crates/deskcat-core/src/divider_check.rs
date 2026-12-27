//! 5 Vを読む分圧（`ADC-5V`、GPIO33。10 kΩを2本）が板に入っているかを、起動時の読みから判定する。
//!
//! 同じ点を、そのまま・GNDへ引く・3.3 Vへ引く、の3回読んだ値を受け取る。引くのはESP32の内部の抵抗（標準45 kΩ。
//! ESP32 datasheet v5.3の表5-3。最小と最大は資料に無い）で、ピンは出力にしない。
//! **合否は初めの2回で決める。**3.3 Vへ引いた読みは、不合格の種類を分けるためだけに使う。
//!
//! | 状態 | そのまま | GNDへ引く | 3.3 Vへ引く |
//! |---|---|---|---|
//! | 正しい | 2.50 V | 2.25 V | 2.58 V |
//! | 上の抵抗か5 Vの線が抜け | 0 V | 0 V | 0.60 V |
//! | 下の抵抗が抜け、5 Vが直に入る | 上限を超える | 上限を超える | 上限を超える |
//! | 2本とも抜け、GPIO33への線が抜け | 決まらない | 0 V | 3.3 V |
//!
//! （5 Vと3.3 Vがちょうどで、引く抵抗が45 kΩのときの計算。）
//!
//! **上限を超える状態は、USBを挿した時に始まっている。**この判定はそれを防がず、後で知らせるだけである。
//! 2本が同じ値の別の抵抗（約2.8〜22 kΩ）でも合格になる。電圧は半分のままなので、上限は超えない。

/// 合格とする、そのままの読みの幅（mV）。5 Vのピンの3.8〜5.5 Vに当たる。
pub const OPEN_MV: core::ops::RangeInclusive<u16> = 1_900..=2_750;

/// 合格とする、GNDへ引いた読みの、そのままの読みに対する比（千分率）。引く抵抗の約20〜160 kΩに当たる。
/// この抵抗の幅は資料に無い、仮の幅である。
pub const DOWN_PERMILLE: core::ops::RangeInclusive<u32> = 800..=970;

/// これ以上のrawは、換算したmVによらず、読める上限に当たっているとみなす（12 bitの最大は4095）。
///
/// ESP-IDF v5.5.3の換算は、2点校正の値を持つ個体で表を引くときに`vref`が0のままになり、4095を2314 mVと返す
/// （`adc_cali_line_fitting.c`。計算）。mVだけを見ると、上限を超えた入力が合格の幅に入る。
const SATURATED_RAW: u16 = 4_000;

/// 換算の表を使い始めるrawと、その表の最小のmV（`adc_cali_line_fitting.c`の`LUT_LOW_THRESH`と`lut_adc1_low`）。
/// 表を使ったのにこれより低いmVは、上と同じ理由で壊れた値である。
const TABLE_FROM_RAW: u16 = 2_880;
const TABLE_MIN_MV: u16 = 2_240;

/// GNDへ引いた読みがこれより低ければ、5 Vがつながっていないとみなす（mV）。raw 0の換算は約140 mVになる。
const NO_SOURCE_MV: u16 = 300;

/// 5 Vがつながっていないとき、3.3 Vへ引いた読みがこれより高ければ、下の抵抗もつながっていない（mV）。
const NO_LOAD_MV: u16 = 1_500;

/// 1回の読み。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// 換算する前の値。
    pub raw: u16,
    /// 換算した電圧。
    pub mv: u16,
}

impl Reading {
    fn is_saturated(self) -> bool {
        self.raw >= SATURATED_RAW
    }

    fn is_converted_wrong(self) -> bool {
        self.raw >= TABLE_FROM_RAW && self.mv < TABLE_MIN_MV
    }
}

/// 同じ点の3回の読み。読めなかった回は`None`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Readings {
    /// どこへも引かない。
    pub open: Option<Reading>,
    /// GNDへ引く。
    pub down: Option<Reading>,
    /// 3.3 Vへ引く。合否には使わず、不合格の種類を分けるためだけに使う。
    pub up: Option<Reading>,
}

/// 判定の結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// 分圧が入っていると読める。
    Pass,
    /// 分圧が正しく入っていない。
    Fail(Fault),
    /// 合格とも不合格とも言えない。
    Unclear(Unclear),
}

/// 不合格の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// 読める上限を超えている。下の抵抗の抜け、5 Vか3.3 Vの直結で、互いに見分けられない。
    OverRange,
    /// 5 Vが来ていない。上の抵抗か5 Vの線の抜け。
    NoSource,
    /// どこにもつながっていない。2本とも抜けたか、GPIO33への線の抜け。
    Disconnected,
    /// 電圧か、引いたときの下がり方が、合格の幅の外にある。
    OutOfBand,
}

/// 判定できない理由。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unclear {
    /// 合否に使う読みが取れていない。
    ReadFailed,
    /// 換算した電圧が信用できない。
    BadConversion,
}

/// 3回の読みから判定する。
#[must_use]
pub fn judge(readings: Readings) -> Verdict {
    let (Some(open), Some(down)) = (readings.open, readings.down) else {
        // 引いても引かなくても、上限に当たっていれば合格はない。
        let seen = [readings.open, readings.down];
        return if seen.into_iter().flatten().any(Reading::is_saturated) {
            Verdict::Fail(Fault::OverRange)
        } else {
            Verdict::Unclear(Unclear::ReadFailed)
        };
    };
    if down.is_saturated() {
        return Verdict::Fail(Fault::OverRange);
    }
    if down.is_converted_wrong() {
        return Verdict::Unclear(Unclear::BadConversion);
    }
    if down.mv < NO_SOURCE_MV {
        let no_load = readings
            .up
            .is_some_and(|up| up.is_saturated() || up.mv > NO_LOAD_MV);
        return Verdict::Fail(if no_load {
            Fault::Disconnected
        } else {
            Fault::NoSource
        });
    }
    if open.is_saturated() {
        return Verdict::Fail(Fault::OverRange);
    }
    if open.is_converted_wrong() {
        return Verdict::Unclear(Unclear::BadConversion);
    }
    let down_permille = u32::from(down.mv) * 1_000 / u32::from(open.mv.max(1));
    if OPEN_MV.contains(&open.mv) && DOWN_PERMILLE.contains(&down_permille) {
        Verdict::Pass
    } else {
        Verdict::Fail(Fault::OutOfBand)
    }
}
