//! 分圧の判定を、回路の計算から作った読みで確かめる。

use deskcat_core::divider_check::{Fault, Reading, Readings, Unclear, Verdict, judge};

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
        mv: mv as u16,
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

/// 2点校正の個体では、上限に当たった読みが2314 mVと換算され、合格の幅に入る。
#[test]
fn a_saturated_reading_fails_even_if_converted_into_the_band() {
    let wrong = Some(Reading {
        raw: 4_095,
        mv: 2_314,
    });
    let readings = Readings {
        open: wrong,
        down: wrong,
        up: wrong,
    };
    assert_eq!(judge(readings), Verdict::Fail(Fault::OverRange));

    // そのままだけが上限に当たり、引くと合格の比に入る場合も、合格にしない。
    let readings = Readings {
        down: Some(reading(2.0)),
        ..readings
    };
    assert_eq!(judge(readings), Verdict::Fail(Fault::OverRange));
}

/// 上限に当たらなくても、表を使う範囲の換算が壊れていれば、合否を言わない。
#[test]
fn a_broken_conversion_is_unclear() {
    let broken = Some(Reading {
        raw: 3_700,
        mv: 1_950,
    });
    let good = read(&divider(5.0), PULL_OHM, 0.0);
    for readings in [
        Readings {
            open: broken,
            ..good
        },
        Readings {
            down: broken,
            ..good
        },
    ] {
        assert_eq!(judge(readings), Verdict::Unclear(Unclear::BadConversion));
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
