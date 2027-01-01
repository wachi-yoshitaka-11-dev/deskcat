//! 分圧の判定を、回路の計算から作った読みで確かめる。

use deskcat_core::divider_check::{Fault, Reading, Readings, Unclear, Verdict, judge, millivolts};

const TOP_OHM: f64 = 10_000.0;
const BOTTOM_OHM: f64 = 10_000.0;
const PULL_OHM: f64 = 45_000.0;
const VDD: f64 = 3.3;

/// つながっている電源（電圧、抵抗）から、点の電圧を出す。どこにもつながっていなければ`floating`を返す。
fn node(sources: &[(f64, f64)], floating: f64) -> f64 {
    let conductance: f64 = sources.iter().map(|(_, ohm)| 1.0 / ohm).sum();
    if conductance == 0.0 {
        return floating;
    }
    sources.iter().map(|(volt, ohm)| volt / ohm).sum::<f64>() / conductance
}

/// 基準1100 mVの個体の読み。約3.13 Vより上は、上限の4095に張り付く。
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn reading(volt: f64) -> Reading {
    let mv = (volt * 1_000.0).clamp(142.0, 3_134.0);
    let raw = if mv >= 3_134.0 {
        4_095.0
    } else if mv > 2_450.0 {
        2_880.0 + (mv - 2_450.0) * 1_215.0 / 684.0
    } else {
        (mv - 142.0) / 0.805_7
    };
    Reading {
        raw: raw as u16,
        mv: Some(mv as u16),
    }
}

/// 分圧の点を3回読む。`floating`は、どこにもつながっていないときのそのままの電圧。
fn read(sources: &[(f64, f64)], pull_ohm: f64, floating: f64) -> Readings {
    let with = |extra: (f64, f64)| {
        let mut all = sources.to_vec();
        all.push(extra);
        Some(reading(node(&all, floating)))
    };
    Readings {
        open: Some(reading(node(sources, floating))),
        down: with((0.0, pull_ohm)),
        up: with((VDD, pull_ohm)),
    }
}

fn divider(five_volt: f64) -> [(f64, f64); 2] {
    [(five_volt, TOP_OHM), (0.0, BOTTOM_OHM)]
}

#[test]
fn a_correct_divider_passes_over_the_supply_and_pull_range() {
    for five_volt in [4.4, 4.82, 5.0, 5.25] {
        for pull_ohm in [21_000.0, PULL_OHM, 150_000.0] {
            let readings = read(&divider(five_volt), pull_ohm, 0.0);
            assert_eq!(
                judge(readings),
                Verdict::Pass,
                "{five_volt} V, {pull_ohm} ohm: {readings:?}"
            );
        }
    }
}

#[test]
fn a_missing_top_resistor_is_no_source() {
    let readings = read(&[(0.0, BOTTOM_OHM)], PULL_OHM, 0.0);
    assert_eq!(judge(readings), Verdict::Fail(Fault::NoSource));
}

#[test]
fn a_missing_bottom_resistor_is_over_range() {
    let readings = read(&[(5.0, TOP_OHM)], PULL_OHM, 0.0);
    assert_eq!(judge(readings), Verdict::Fail(Fault::OverRange));
}

#[test]
fn a_direct_supply_is_over_range() {
    for volt in [5.0, VDD] {
        let readings = read(&[(volt, 0.1)], PULL_OHM, 0.0);
        assert_eq!(judge(readings), Verdict::Fail(Fault::OverRange), "{volt} V");
    }
}

/// 浮いた点は、そのままの読みがどの値でも（合格の幅の中でも）不合格になる。
#[test]
fn a_disconnected_pin_fails_whatever_it_floats_to() {
    for floating in [0.0, 0.5, 1.9, 2.3, 2.5, 2.7, 3.3] {
        let readings = read(&[], PULL_OHM, floating);
        assert_eq!(
            judge(readings),
            Verdict::Fail(Fault::Disconnected),
            "{floating} V"
        );
    }
}

#[test]
fn a_wrong_ratio_or_source_resistance_is_out_of_band() {
    for (top, bottom) in [(10_000.0, 4_700.0), (330.0, 330.0), (100_000.0, 100_000.0)] {
        let readings = read(&[(5.0, top), (0.0, bottom)], PULL_OHM, 0.0);
        assert_eq!(
            judge(readings),
            Verdict::Fail(Fault::OutOfBand),
            "{top} / {bottom} ohm"
        );
    }
}

/// 比の幅は両端を含み、端をわずかでも外れたら（2427/2500は0.9708）合格にしない。
#[test]
fn the_ratio_band_ends_are_exact() {
    let at = |mv: u16| {
        Some(Reading {
            raw: 0,
            mv: Some(mv),
        })
    };
    for (down, verdict) in [
        (1_999, Verdict::Fail(Fault::OutOfBand)),
        (2_000, Verdict::Pass),
        (2_425, Verdict::Pass),
        (2_427, Verdict::Fail(Fault::OutOfBand)),
    ] {
        let readings = Readings {
            open: at(2_500),
            down: at(down),
            up: None,
        };
        assert_eq!(judge(readings), verdict, "{down} mV");
    }
}

/// 2点校正の値（標準）を持つ個体の、ESP-IDF v5.5.3の換算。raw 2880から上は、誤った値を返す。
#[allow(clippy::unnecessary_wraps)]
fn two_point(raw: u16) -> Option<u16> {
    Some(match raw {
        0..=2_879 => u16::try_from((u32::from(raw) * 52_567 + 32_768) / 65_536).unwrap() + 139,
        2_880..=2_943 => 2_240,
        2_944..=3_999 => 252,
        _ => 2_314,
    })
}

fn converted(raw: u16, convert: impl Fn(u16) -> Option<u16>) -> Reading {
    Reading {
        raw,
        mv: millivolts(raw, convert),
    }
}

#[test]
fn a_correct_divider_passes_on_a_two_point_chip() {
    // そのままの2.50 Vと、GNDへ引いた2.25 V。
    let readings = Readings {
        open: Some(converted(2_944, two_point)),
        down: Some(converted(2_632, two_point)),
        up: Some(converted(3_044, two_point)),
    };
    assert_eq!(readings.open.unwrap().mv, Some(2_500));
    assert_eq!(judge(readings), Verdict::Pass);
}

#[test]
fn the_end_of_scale_fails_on_a_two_point_chip() {
    let end = Some(converted(4_095, two_point));
    let readings = Readings {
        open: end,
        down: end,
        up: end,
    };
    assert_eq!(judge(readings), Verdict::Fail(Fault::OverRange));

    // そのままだけが端に当たり、引くと2.0 Vになる場合も、合格にしない。
    let readings = Readings {
        down: Some(converted(2_320, two_point)),
        ..readings
    };
    assert_eq!(judge(readings), Verdict::Fail(Fault::OverRange));
}

/// 基準の電圧で校正した個体は、基準が端の1000 mVでも、目盛りの端が合格の幅に入らない。
#[test]
fn the_end_of_scale_is_over_the_band_on_vref_chips() {
    for vref in [1_000_u32, 1_100, 1_200] {
        let convert = |raw: u16| {
            assert!(raw < 2_880, "表を使う範囲の換算を呼んだ");
            let slope = vref * 196_602 / 4_096;
            u16::try_from((slope * u32::from(raw) + 32_768) / 65_536 + 142).ok()
        };
        let end = millivolts(4_095, convert).unwrap();
        assert!(end >= 3_100, "{vref} mV: {end}");
    }
}

/// 2879までは換算の値をそのまま使い、2880からは直線を使う。境で値が跳ばない。
#[test]
fn the_line_takes_over_at_raw_2880() {
    assert_eq!(millivolts(2_879, two_point), two_point(2_879));
    assert_eq!(millivolts(2_879, two_point), Some(2_448));
    assert_eq!(millivolts(2_880, two_point), Some(2_448));
    assert_eq!(millivolts(2_885, two_point), Some(2_452));
}

/// 直線が作れなければ、合否を言わない。
#[test]
fn a_line_that_cannot_be_drawn_is_never_a_pass() {
    let point =
        |low: Option<u16>, high: Option<u16>| move |raw: u16| if raw == 1_000 { low } else { high };
    for (low, high) in [
        (None, Some(2_448)),
        (Some(941), None),
        (Some(2_448), Some(941)),
        (Some(2_448), Some(2_448)),
    ] {
        let broken = converted(2_944, point(low, high));
        assert_eq!(broken.mv, None, "{low:?}, {high:?}");
        let good = read(&divider(5.0), PULL_OHM, 0.0);
        for readings in [
            Readings {
                open: Some(broken),
                ..good
            },
            Readings {
                down: Some(broken),
                ..good
            },
        ] {
            assert_eq!(judge(readings), Verdict::Unclear(Unclear::BadConversion));
        }
    }
}

#[test]
fn a_failed_read_is_never_a_pass() {
    let good = read(&divider(5.0), PULL_OHM, 0.0);
    for readings in [
        Readings { open: None, ..good },
        Readings { down: None, ..good },
    ] {
        assert_eq!(judge(readings), Verdict::Unclear(Unclear::ReadFailed));
    }
    let over = read(&[(5.0, TOP_OHM)], PULL_OHM, 0.0);
    for readings in [
        Readings { open: None, ..over },
        Readings { down: None, ..over },
    ] {
        assert_eq!(judge(readings), Verdict::Fail(Fault::OverRange));
    }
}

/// 3.3 Vへ引いた読みは、合否を変えず、不合格の種類だけを変える。
#[test]
fn the_pull_up_read_only_names_the_fault() {
    let good = read(&divider(5.0), PULL_OHM, 0.0);
    assert_eq!(judge(Readings { up: None, ..good }), Verdict::Pass);
    let floating = read(&[], PULL_OHM, 2.3);
    assert_eq!(
        judge(Readings {
            up: None,
            ..floating
        }),
        Verdict::Fail(Fault::NoSource)
    );
}
