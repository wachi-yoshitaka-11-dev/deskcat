//! 首のservo（`SERVO-01`）の角度規約：firmwareが扱う「度」と、servoへ出す制御pulse幅の対応。
//!
//! **角度規約の度は、[`MIN_DEG`]〜[`MAX_DEG`]が[`PULSE_WIDTH_MIN_US`]〜[`PULSE_WIDTH_MAX_US`]へ線形に対応する**
//! （1度＝10 µs、[`NEUTRAL_DEG`]が1500 µs）。範囲の外の度は両端へ飽和する。
//!
//! - **安全制限ではない。**可動域・速度・加速度を強制するのは`crate::safety`の`Limiter`と、firmwareの
//!   LEDCのdutyの範囲である。このmoduleの飽和は、変換が規約の外のpulseを作らないためだけのものである。
//! - **calibrationではない。**pulse幅の上下（1000〜2000 µs）は一般値のままで（`HW-TBD-026`）、この個体の
//!   機械的可動域（`HW-TBD-010`）でもない。
//! - **度の幅は、2026-12-14の#18の窓のW2の1回の測定による。**この規約のbuildで、指令60°・90°・120°に対し、
//!   軸に付けた羽の読みが120・90・60だった（読みは±1°、羽の腕1本、頭なし）。そのため「この規約の度の変化は、
//!   この個体の軸の角度の変化に大きさがほぼ等しい（指令が増えると羽の読みは減った）」と言えるのは、
//!   この1回の測定の範囲である。
//! - **指令の向き：**度が[`NEUTRAL_DEG`]より小さいと顔は猫から見て右（猫の右手の側）、大きいと猫から見て左を
//!   向いた。2026-12-14の窓の取り付け（頭なし）での観察であり、servoの付け方で逆になりうる。段3で頭を
//!   付けたら確かめ直す。
//!
//! それより前の規約は`0`〜`180`度が同じpulse幅へ対応していた（1度＝約5.556 µs）。前の規約の度`a`と同じpulseに
//! なるこの規約の度は`40 + a × 5/9`で、差は× 5/9 になる（[`degrees_from_previous_convention`]）。
//! 正本は`docs/hardware/servo-safety-limits.md`の`角度規約`節である。

/// 角度規約の下端（度）。[`PULSE_WIDTH_MIN_US`]に対応する。
pub const MIN_DEG: f32 = 40.0;
/// 角度規約の中央（度）。[`PULSE_WIDTH_MIN_US`]と[`PULSE_WIDTH_MAX_US`]の中点に対応する。
pub const NEUTRAL_DEG: f32 = 90.0;
/// 角度規約の上端（度）。[`PULSE_WIDTH_MAX_US`]に対応する。
pub const MAX_DEG: f32 = 140.0;

/// pulse幅の下限（マイクロ秒）。一般値（`HW-TBD-026`）。
pub const PULSE_WIDTH_MIN_US: u32 = 1_000;
/// pulse幅の中央（マイクロ秒）。一般値。
pub const PULSE_WIDTH_NEUTRAL_US: u32 = 1_500;
/// pulse幅の上限（マイクロ秒）。一般値（`HW-TBD-026`）。
pub const PULSE_WIDTH_MAX_US: u32 = 2_000;

/// `bench-servo-test-17`（#17の単発のbench試験）で、[`NEUTRAL_DEG`]から1回だけ動かす偏角（度）の上限。
///
/// 一次資料にも実測にも基づかない暫定値であり、根拠は無い（`HW-TBD-010`確定まで）。前の規約の15度と同じ
/// pulse（1583 µs）を出すための値で、前の規約の15度を× 5/9 した8.333…度を、pulseが広がらない側
/// （小さい側）へ切った（目標98.33度は1583.3 µs、前は1583.33… µs）。
pub const FIRST_MOTION_MAX_DEVIATION_DEG: f32 = 8.33;

/// 角度規約の度を、丸める前の制御pulse幅（マイクロ秒）へ線形に変換する。規約の範囲の外は両端へ飽和する。
///
/// **`NaN`は飽和せず、`NaN`を返す**（0になるのは[`pulse_width_us`]だけで、firmwareのdutyの経路は別に扱う）。呼び出し側は有限の度だけを渡す
/// （firmwareでは`Limiter`が有限でない位置を拒み、`bench-servo-test-17`は定数を渡す）。
// pulse幅の上下（1000と2000）はf32で厳密に表せる。
#[allow(clippy::cast_precision_loss)]
#[must_use]
pub fn exact_pulse_width_us(angle_deg: f32) -> f32 {
    let min_us = PULSE_WIDTH_MIN_US as f32;
    let max_us = PULSE_WIDTH_MAX_US as f32;
    let angle_deg = angle_deg.clamp(MIN_DEG, MAX_DEG);
    let ratio = (angle_deg - MIN_DEG) / (MAX_DEG - MIN_DEG);
    min_us + ratio * (max_us - min_us)
}

/// [`exact_pulse_width_us`]を`f64`で計算したもの。firmwareのLEDCのduty（`exact_duty`）が使う。式は同じである。
#[must_use]
pub fn exact_pulse_width_us_f64(angle_deg: f64) -> f64 {
    let min_us = f64::from(PULSE_WIDTH_MIN_US);
    let max_us = f64::from(PULSE_WIDTH_MAX_US);
    let min_deg = f64::from(MIN_DEG);
    let max_deg = f64::from(MAX_DEG);
    let angle_deg = angle_deg.clamp(min_deg, max_deg);
    let ratio = (angle_deg - min_deg) / (max_deg - min_deg);
    min_us + ratio * (max_us - min_us)
}

/// [`exact_pulse_width_us`]を最も近い整数（マイクロ秒）へ丸める（半分は0から遠い側）。
// 丸める前の値は飽和により1000〜2000の内にあり、u32へ切れず符号も失わない。
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
#[must_use]
pub fn pulse_width_us(angle_deg: f32) -> u32 {
    libm::roundf(exact_pulse_width_us(angle_deg)) as u32
}

/// 前の規約（`0`〜`180`度が同じpulse幅へ対応）の度を、同じpulseになるこの規約の度へ直す（`40 + a × 5/9`）。
///
/// 前の規約の範囲（`0`〜`180`度）の外の度は、この規約の範囲の外の度になる（[`exact_pulse_width_us`]が飽和する）。
#[must_use]
pub fn degrees_from_previous_convention(previous_deg: f32) -> f32 {
    MIN_DEG + previous_deg * ((MAX_DEG - MIN_DEG) / 180.0)
}

#[cfg(test)]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
mod tests {
    use super::*;

    /// 前の規約（`0`〜`180`度 ↔ 1000〜2000 µs）の変換。比べるためだけに置く。
    fn previous_exact_pulse_width_us(previous_deg: f32) -> f32 {
        let previous_deg = previous_deg.clamp(0.0, 180.0);
        PULSE_WIDTH_MIN_US as f32
            + previous_deg / 180.0 * (PULSE_WIDTH_MAX_US - PULSE_WIDTH_MIN_US) as f32
    }

    #[test]
    fn ends_and_neutral_map_to_pulse_limits() {
        assert_eq!(pulse_width_us(MIN_DEG), PULSE_WIDTH_MIN_US);
        assert_eq!(pulse_width_us(NEUTRAL_DEG), PULSE_WIDTH_NEUTRAL_US);
        assert_eq!(pulse_width_us(MAX_DEG), PULSE_WIDTH_MAX_US);
        assert_eq!(pulse_width_us(40.0), 1_000);
        assert_eq!(pulse_width_us(90.0), 1_500);
        assert_eq!(pulse_width_us(140.0), 2_000);
    }

    #[test]
    fn one_degree_is_ten_microseconds() {
        assert_eq!(pulse_width_us(60.0), 1_200);
        assert_eq!(pulse_width_us(120.0), 1_800);
        assert!((exact_pulse_width_us(90.5) - 1_505.0).abs() < 1e-3);
    }

    #[test]
    fn outside_the_convention_saturates() {
        for angle in [0.0, 39.9, -1.0e6, f32::NEG_INFINITY] {
            assert_eq!(pulse_width_us(angle), PULSE_WIDTH_MIN_US, "{angle}");
        }
        for angle in [140.1, 180.0, 1.0e6, f32::INFINITY] {
            assert_eq!(pulse_width_us(angle), PULSE_WIDTH_MAX_US, "{angle}");
        }
    }

    #[test]
    fn nan_is_not_saturated() {
        assert!(exact_pulse_width_us(f32::NAN).is_nan());
        assert!(exact_pulse_width_us_f64(f64::NAN).is_nan());
        assert_eq!(pulse_width_us(f32::NAN), 0);
    }

    #[test]
    fn f32_and_f64_agree() {
        for angle in [0.0_f32, 40.0, 81.67, 90.0, 98.33, 104.0, 140.0, 180.0] {
            let single = f64::from(exact_pulse_width_us(angle));
            let double = exact_pulse_width_us_f64(f64::from(angle));
            assert!(
                (single - double).abs() < 1e-3,
                "{angle}: {single} vs {double}"
            );
        }
    }

    /// 前の規約の度で出していたpulseの列が、`degrees_from_previous_convention`で直した度で同じになる。
    /// 列は、2026-12-14の窓の回（R1〜B2）の指令と最後の`position_deg`、#17の90°・105°、段2の範囲の端、
    /// 前の規約の両端と、値の表の運用上の値の差（2°・1.5°）を含む。
    #[test]
    fn converted_degrees_reproduce_previous_pulses() {
        let previous = [
            0.0, 75.0, 76.0, 76.24039, 88.5, 90.0, 90.57151, 90.57191, 91.5, 92.0, 104.42786,
            104.42829, 105.0, 180.0,
        ];
        for previous_deg in previous {
            let before = previous_exact_pulse_width_us(previous_deg);
            let after = exact_pulse_width_us(degrees_from_previous_convention(previous_deg));
            assert!(
                (before - after).abs() < 1e-3,
                "{previous_deg}: {before} vs {after}"
            );
            assert_eq!(
                libm::roundf(before) as u32,
                libm::roundf(after) as u32,
                "{previous_deg}"
            );
        }
    }

    /// 差（歩幅・速さ・加速度のような度の差）は× 5/9 で同じpulseの差になる。
    #[test]
    fn converted_differences_reproduce_previous_pulse_differences() {
        for previous_step in [1.5_f32, 2.0, 10.0, 15.0] {
            let before = previous_exact_pulse_width_us(90.0 + previous_step)
                - previous_exact_pulse_width_us(90.0);
            let after = exact_pulse_width_us(NEUTRAL_DEG + previous_step * 5.0 / 9.0)
                - exact_pulse_width_us(NEUTRAL_DEG);
            assert!((before - after).abs() < 1e-3, "{previous_step}");
        }
    }

    /// #17の単発の目標は、前の規約の105度と同じ1583 µsで、丸める前の値も前より広がらない。
    #[test]
    fn first_motion_target_keeps_the_previous_pulse() {
        let target = NEUTRAL_DEG + FIRST_MOTION_MAX_DEVIATION_DEG;
        assert_eq!(pulse_width_us(target), 1_583);
        assert_eq!(
            pulse_width_us(target),
            libm::roundf(previous_exact_pulse_width_us(105.0)) as u32
        );
        assert!(exact_pulse_width_us(target) <= previous_exact_pulse_width_us(105.0));
        assert!(
            exact_pulse_width_us(NEUTRAL_DEG - FIRST_MOTION_MAX_DEVIATION_DEG)
                >= previous_exact_pulse_width_us(75.0)
        );
    }
}
