//! `safety::limiter`の`braking_velocity`が使う`libm::sqrtf`と`libm::floorf`が、hostのstdの
//! `f32::sqrt`と`f32::floor`とビット単位で同じ値を返すことを確かめる（#903の作業リスト4a）。
//!
//! 4aは挙動を変えない移動なので、`no_std`にするために置き換えた計算が同じ値を返すことの証拠として置く。
//!
//! **確かめた範囲。**`deskcat-core`は`libm`の既定のfeature（`arch`）を切っているので、hostでもESP32と同じ
//! ソフトの実装を通る。hostの`f32::sqrt`は正しく丸めた値（x86の`sqrtss`）なので、ここでの一致は
//! 「ESP32で動く`libm`の`sqrtf`が正しく丸める」ことを示す。**移す前のESP32が使っていた`libc`の`sqrtf`と
//! 一致するかは、それが正しく丸めることに頼っており、確かめていない。**
//!
//! - `sqrt`：`[1, 4)`の全てのf32（指数が偶数の`[1, 2)`と奇数の`[2, 4)`。正しく丸めたsqrtなら、丸めは仮数と
//!   指数の偶奇だけで決まる）を総当たりする。ほかの指数の値を総当たりしてはいない（`libm`の実装が
//!   指数を仮数と別に扱うことには頼っているが、確かめていない）。
//!   あわせて、平方数とその前後の1 ulp、0、`braking_velocity`が渡しうる大きい値を見る。
//! - `floor`：整数（0〜65535）とその前後の1 ulpと符号を反転した値、`[1, 4)`の全てのf32、
//!   `[0, 1)`の値の間引き、`2^23`以上（小数部の無い値）を見る。`[0, 64)`の総当たりはdebug buildで
//!   1分近くかかるため、間引いた。
//! - 式の全体：`braking_velocity`と同じ式を、距離と`quantum`の格子で両方の計算で求めて比べる。

fn same(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits()
}

fn f32s_between(lo: f32, hi: f32) -> impl Iterator<Item = f32> {
    (lo.to_bits()..hi.to_bits()).map(f32::from_bits)
}

#[test]
fn sqrtf_matches_std_over_every_mantissa_and_exponent_parity() {
    let mut mismatches = 0_u64;
    for x in f32s_between(1.0, 4.0) {
        if !same(libm::sqrtf(x), x.sqrt()) {
            mismatches += 1;
        }
    }
    assert_eq!(mismatches, 0);
}

#[test]
fn sqrtf_matches_std_at_squares_and_edges() {
    let mut inputs = vec![0.0_f32, f32::MIN_POSITIVE, 1.0, f32::MAX];
    for n in 0_u16..=4096 {
        let sq = f32::from(n) * f32::from(n);
        inputs.push(sq);
        inputs.push(f32::from_bits(sq.to_bits().saturating_add(1)));
        if sq > 0.0 {
            inputs.push(f32::from_bits(sq.to_bits() - 1));
        }
    }
    for x in inputs {
        assert!(same(libm::sqrtf(x), x.sqrt()), "sqrt({x:e})");
    }
}

#[test]
fn floorf_matches_std() {
    for x in f32s_between(1.0, 4.0) {
        assert!(same(libm::floorf(x), x.floor()), "floor({x:e})");
    }
    for x in f32s_between(0.0, 1.0).step_by(97) {
        assert!(same(libm::floorf(x), x.floor()), "floor({x:e})");
        assert!(same(libm::floorf(-x), (-x).floor()), "floor({:e})", -x);
    }
    for k in 0_u16..=u16::MAX {
        let v = f32::from(k);
        for x in [
            v,
            f32::from_bits(v.to_bits() + 1),
            f32::from_bits(v.to_bits().saturating_sub(1)),
        ] {
            assert!(same(libm::floorf(x), x.floor()), "floor({x:e})");
            assert!(same(libm::floorf(-x), (-x).floor()), "floor({:e})", -x);
        }
    }
    for x in [8_388_608.0_f32, 1.0e9, f32::MAX] {
        assert!(same(libm::floorf(x), x.floor()), "floor({x:e})");
    }
}

#[test]
fn braking_steps_formula_matches_std() {
    // `braking_velocity`の`steps`と同じ式。distance >= 0、quantum > 0。
    let with_libm = |distance: f32, quantum: f32| {
        libm::floorf((libm::sqrtf(1.0 + 8.0 * distance / quantum) - 1.0) / 2.0)
    };
    let with_std = |distance: f32, quantum: f32| {
        (((1.0 + 8.0 * distance / quantum).sqrt() - 1.0) / 2.0).floor()
    };
    let distances = (0_u16..=2000)
        .map(|i| f32::from(i) * 0.137)
        .chain([0.0, 1.0e-6, 180.0, 1.0e6]);
    let quanta: Vec<f32> = (1_u16..=400)
        .map(|i| f32::from(i) * 1.0e-4)
        .chain([1.0e-7, 0.5, 3.0, 1.0e3])
        .collect();
    for d in distances {
        for &q in &quanta {
            assert!(same(with_libm(d, q), with_std(d, q)), "d={d:e} q={q:e}");
        }
    }
}
