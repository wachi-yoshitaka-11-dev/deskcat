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
//! | 下の抵抗が抜け、5 Vが直に入る | 目盛りの端 | 目盛りの端 | 目盛りの端 |
//! | 2本とも抜け、GPIO33への線が抜け | 決まらない | 0 V | 3.3 V |
//!
//! （5 Vと3.3 Vがちょうどで、引く抵抗が45 kΩのときの計算。）
//!
//! **目盛りの端になる状態は、USBを挿した時に始まっている。**この判定はそれを防がず、後で知らせるだけである。
//! 2本が同じ値の別の抵抗（約2.8〜22 kΩ）でも合格になる。電圧は半分のままなので、上限は超えない。

/// 合格とする、そのままの読みの幅（mV）。5 Vのピンの3.8〜5.5 Vに当たる。
pub const OPEN_MV: core::ops::RangeInclusive<u16> = 1_900..=2_750;

/// 合格とする、GNDへ引いた読みの、そのままの読みに対する比（千分率）。引く抵抗の約20〜160 kΩに当たる。
/// この抵抗の幅は資料に無い、仮の幅である。
pub const DOWN_PERMILLE: core::ops::RangeInclusive<u32> = 800..=970;

/// ESP-IDFの換算を使わない、一番低いraw（`adc_cali_line_fitting.c`の`LUT_LOW_THRESH`）。
///
/// ESP-IDF v5.5.3は、ここから上で表を引く。2点校正の値を持つ個体では、その`vref`が0のままで、誤った電圧になる
/// （raw 2944の約2.50 Vが252 mV、上限の4095が2314 mV。計算）。
const TABLE_FROM_RAW: u16 = 2_880;

/// 直線を引く2点のraw。どちらも、ESP-IDFが表を使わずに換算する範囲にある。
const LINE_RAW: (u16, u16) = (1_000, 2_879);

/// GNDへ引いた読みがこれより低ければ、5 Vがつながっていないとみなす（mV）。raw 0の換算は約140 mVになる。
const NO_SOURCE_MV: u16 = 300;

/// 5 Vがつながっていないとき、3.3 Vへ引いた読みがこれより高ければ、下の抵抗もつながっていない（mV）。
const NO_LOAD_MV: u16 = 1_500;

/// 1回の読み。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// 換算する前の値。
    pub raw: u16,
    /// 換算した電圧（[`millivolts`]）。換算できなければ`None`。
    pub mv: Option<u16>,
}

/// rawを電圧（mV）にする。`convert`はESP-IDFの換算で、失敗したら`None`を返す。
///
/// rawが2880（[`TABLE_FROM_RAW`]）以上では`convert`の値を使わず、低い側の2点を通る直線を延ばす。正しい表との差は、raw 2944〜3136で
/// −18〜＋84 mV、4095で＋82 mV以上（基準1000〜1200 mVの計算）。目盛りの端は3.1 V以上になり、合格の幅に入らない。
pub fn millivolts(raw: u16, convert: impl Fn(u16) -> Option<u16>) -> Option<u16> {
    if raw < TABLE_FROM_RAW {
        return convert(raw);
    }
    let (low_raw, high_raw) = LINE_RAW;
    let low = u32::from(convert(low_raw)?);
    let high = u32::from(convert(high_raw)?);
    let rise = high.checked_sub(low).filter(|rise| *rise > 0)?;
    let mv = low + rise * u32::from(raw - low_raw) / u32::from(high_raw - low_raw);
    u16::try_from(mv).ok()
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
    /// 合格の幅の上を超えている。下の抵抗の抜け、5 Vか3.3 Vの直結で、互いに見分けられない。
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
    /// 合否に使う読みを、電圧に換算できない。
    BadConversion,
}

/// 3回の読みから判定する。
#[must_use]
pub fn judge(readings: Readings) -> Verdict {
    let mv = |reading: Option<Reading>| reading.and_then(|reading| reading.mv);
    let (open, down) = match (mv(readings.open), mv(readings.down)) {
        (Some(open), Some(down)) => (open, down),
        // 引いても引かなくても、幅の上を超えていれば合格はない。
        (Some(only), None) | (None, Some(only)) if only > *OPEN_MV.end() => {
            return Verdict::Fail(Fault::OverRange);
        }
        _ if readings.open.is_some() && readings.down.is_some() => {
            return Verdict::Unclear(Unclear::BadConversion);
        }
        _ => return Verdict::Unclear(Unclear::ReadFailed),
    };
    if down < NO_SOURCE_MV {
        return Verdict::Fail(if mv(readings.up).is_some_and(|up| up > NO_LOAD_MV) {
            Fault::Disconnected
        } else {
            Fault::NoSource
        });
    }
    if open.max(down) > *OPEN_MV.end() {
        return Verdict::Fail(Fault::OverRange);
    }
    // 割ると端数が落ち、上限をわずかに超えた比が合格になる。かけ算で比べる。
    let open_mv = u32::from(open);
    let down_band = DOWN_PERMILLE.start() * open_mv..=DOWN_PERMILLE.end() * open_mv;
    if OPEN_MV.contains(&open) && down_band.contains(&(u32::from(down) * 1_000)) {
        Verdict::Pass
    } else {
        Verdict::Fail(Fault::OutOfBand)
    }
}
