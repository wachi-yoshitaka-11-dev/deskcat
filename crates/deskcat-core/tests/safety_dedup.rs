//! 同じcommandの再送でmotionを二重に始めない層のtest。
//!
//! # ここに出てくる数値はtest用である
//!
//! **`TEST_`で始まる定数は、このtestを走らせるためだけに選んだ値である。**
//! `docs/hardware/servo-safety-limits.md`の`動作制限`表の値ではない。**このfileの値を正本へ写さない。**
//!
//! # 何を確かめるか
//!
//! [`MotionDedup::admit_once`]が、現在のsessionで受けた最大の`id`以下の`id`に対して`admit`を呼ばないこと、
//! つまり同じ`id`・古い`id`のmotionを二度と始めないことである。
//! `admit`には[`Limiter::admit`]を包んだclosureを渡し、呼ばれた回数と[`Limiter::counters`]で
//! 確かめる。**wireの`play_motion`の受信と、firmwareのsessionへの組み込み（`pi_link.rs`）は試していない**
//! （`esp_idf_svc`へ依存するため、host testでは動かせない。sessionとcatalogの共用経路は
//! `tests/safety_dispatch.rs`で検査する）。

use deskcat_core::protocol::ErrorCode;
use deskcat_core::safety::{
    AdmittedTarget, Cap, CommandSource, ControlPeriod, DedupOutcome, Limiter, LimiterCounters,
    MotionCatalog, MotionDedup, MotionRequest, PositionRange, Rejection, ServoLimits,
};

/// **test用の値。**`最小位置`のhard bound側ではない。
const TEST_HARD_MIN: f32 = -40.0;
/// **test用の値。**`最小位置`の`承認値`ではない。
const TEST_APPROVED_MIN: f32 = -30.0;
/// **test用の値。**`最大位置`の`承認値`ではない。
const TEST_APPROVED_MAX: f32 = 25.0;
/// **test用の値。**`最大位置`のhard bound側ではない。
const TEST_HARD_MAX: f32 = 35.0;
/// **test用の値。**`Neutral位置`ではない。
const TEST_NEUTRAL: f32 = 0.0;
/// **test用の値。**制御周期ではない。
const TEST_DT_S: f32 = 0.02;
/// **test用の名前。**Protocol は受理するmotion名を`TBD`としている。
const TEST_MOTION: &str = "test-motion";

fn test_limits() -> ServoLimits {
    ServoLimits::new(
        PositionRange::new(
            TEST_HARD_MIN,
            TEST_APPROVED_MIN,
            TEST_APPROVED_MAX,
            TEST_HARD_MAX,
        )
        .expect("test range is ordered"),
        TEST_NEUTRAL,
        Cap::new(20.0, 25.0, "max_velocity").expect("test velocity cap"),
        Cap::new(40.0, 50.0, "max_acceleration").expect("test acceleration cap"),
        Cap::new(8.0, 12.0, "max_step").expect("test step cap"),
    )
    .expect("test limits are consistent")
}

/// 最大の`id`を持つ所有者の代わり。`admit`が呼ばれた回数と、受理したtargetを持つ。
struct Owner {
    dedup: MotionDedup,
    limiter: Limiter,
    admitted: Option<AdmittedTarget>,
    admit_calls: u32,
}

impl Owner {
    fn new() -> Self {
        Self {
            dedup: MotionDedup::new(),
            limiter: Limiter::new(
                test_limits(),
                ControlPeriod::new(TEST_DT_S, 0.0).expect("test period"),
                MotionCatalog::new([TEST_MOTION]),
                TEST_NEUTRAL,
            )
            .expect("test limiter"),
            admitted: None,
            admit_calls: 0,
        }
    }

    /// `id`のmotion commandを、重複の層を通して受理する。
    fn command(&mut self, id: u32, name: &str, target: f32) -> DedupOutcome {
        let Self {
            dedup,
            limiter,
            admitted,
            admit_calls,
        } = self;
        dedup.admit_once(id, || {
            *admit_calls += 1;
            let request = MotionRequest {
                name,
                target,
                source: CommandSource::Pi,
            };
            limiter.admit(&request).map(|target| {
                *admitted = Some(target);
            })
        })
    }

    fn counters(&self) -> LimiterCounters {
        self.limiter.counters()
    }
}

/// 1. 初めての`id`は、`admit`が1回呼ばれる。
#[test]
fn a_new_id_calls_admit_once() {
    let mut owner = Owner::new();

    let outcome = owner.command(1, TEST_MOTION, 10.0);

    assert_eq!(outcome, DedupOutcome::Admitted(Ok(())));
    assert_eq!(outcome.code(), None);
    assert_eq!(owner.admit_calls, 1);
    assert_eq!(owner.admitted.map(AdmittedTarget::target), Some(10.0));
}

/// 2. 同じ`id`の再送は、`admit`を呼ばずに`duplicate_expired`で拒む。counterもtargetも変わらない。
#[test]
fn a_repeated_id_is_refused_without_calling_admit_or_counting_again() {
    let mut owner = Owner::new();
    // `承認値`の外でhard boundの内側のtargetは、clampされて受理される（counterが1増える）。
    owner.command(1, TEST_MOTION, 30.0);
    let counters_after_first = owner.counters();
    assert_eq!(counters_after_first.clamped_position, 1);
    let target_after_first = owner.admitted;

    for _ in 0..3 {
        let outcome = owner.command(1, TEST_MOTION, 30.0);
        assert_eq!(outcome, DedupOutcome::NotNewer);
        assert_eq!(outcome.code(), Some(ErrorCode::DuplicateExpired));
    }

    assert_eq!(owner.admit_calls, 1, "再送ではadmitを呼ばない");
    assert_eq!(
        owner.counters(),
        counters_after_first,
        "再送でcounterが増えない"
    );
    assert_eq!(
        owner.admitted, target_after_first,
        "再送でtargetが置き換わらない"
    );
}

/// 3. 拒否した`id`も最大の`id`を進める。再送は`admit`を呼ばず、rejection counterは1回分だけである。
#[test]
fn a_rejected_id_still_advances_and_is_not_counted_twice() {
    let mut owner = Owner::new();

    let first = owner.command(1, "not-in-catalog", 10.0);
    assert_eq!(first, DedupOutcome::Admitted(Err(Rejection::UnknownMotion)));
    assert_eq!(first.code(), Some(ErrorCode::InvalidPayload));
    let second = owner.command(1, "not-in-catalog", 10.0);
    assert_eq!(second, DedupOutcome::NotNewer);

    assert_eq!(owner.admit_calls, 1);
    assert_eq!(
        owner.counters().rejected_invalid_payload,
        1,
        "二重に数えない"
    );
}

/// 3b. `busy`で拒んだ`id`の再送も、占有を再評価しない。改めて要求するときは新しい`id`である。
#[test]
fn a_busy_id_is_not_reevaluated_and_a_new_id_is_admitted() {
    let mut dedup = MotionDedup::new();
    let mut evaluations = 0_u32;

    let first = dedup.admit_once(1, || {
        evaluations += 1;
        Err(Rejection::Busy)
    });
    // 占有が解けた後の再送でも、closureは呼ばれない。
    let second = dedup.admit_once(1, || {
        evaluations += 1;
        Ok(())
    });

    assert_eq!(first, DedupOutcome::Admitted(Err(Rejection::Busy)));
    assert_eq!(first.code(), Some(ErrorCode::Busy));
    assert_eq!(second, DedupOutcome::NotNewer);
    assert_eq!(evaluations, 1, "再送で占有を再評価しない");

    let third = dedup.admit_once(2, || {
        evaluations += 1;
        Ok(())
    });
    assert_eq!(third, DedupOutcome::Admitted(Ok(())));
    assert_eq!(evaluations, 2);
}

/// 3c. `busy`の対応するwire codeは`busy`である。
#[test]
fn busy_maps_to_the_busy_code() {
    assert_eq!(Rejection::Busy.code(), ErrorCode::Busy);
    assert_eq!(
        Rejection::Busy.to_string(),
        "the servo is running, waiting, resting, or stopped (busy)"
    );
}

/// 4. 最大の`id`より小さい`id`は、初めて届いたものでも実行しない（初回の送出が遅れて届いた場合）。実行しない側へ倒れる。
#[test]
fn an_id_below_the_highest_is_refused_even_if_never_seen() {
    let mut owner = Owner::new();
    owner.command(6, TEST_MOTION, 6.0);

    let outcome = owner.command(5, TEST_MOTION, 5.0);

    assert_eq!(outcome, DedupOutcome::NotNewer);
    assert_eq!(owner.admit_calls, 1);
}

/// 5. 所有者がsession遷移で戻した後は、同じ`id`も新しいcommandとして受理される。
#[test]
fn after_the_owner_clears_on_a_session_transition_the_same_id_is_admitted_again() {
    let mut owner = Owner::new();
    owner.command(1, TEST_MOTION, 1.0);

    owner.dedup.clear();
    let outcome = owner.command(1, TEST_MOTION, 2.0);

    assert_eq!(outcome, DedupOutcome::Admitted(Ok(())));
    assert_eq!(owner.admit_calls, 2);
    assert_eq!(owner.admitted.map(AdmittedTarget::target), Some(2.0));
}

/// 6. 増えていく`id`は、それぞれ1回ずつ受理される。間が空いてもよい。
#[test]
fn increasing_ids_are_each_admitted_once() {
    let mut owner = Owner::new();

    for id in [0_u32, 1, 3, 7] {
        let target = f32::from(u8::try_from(id).expect("small id"));
        assert_eq!(
            owner.command(id, TEST_MOTION, target),
            DedupOutcome::Admitted(Ok(()))
        );
    }
    for id in [0_u32, 1, 3, 7] {
        assert_eq!(owner.command(id, TEST_MOTION, 0.0), DedupOutcome::NotNewer);
    }

    assert_eq!(owner.admit_calls, 4);
}

/// 空のcatalogでは、どの名前も`invalid_payload`で拒否され、同じ`id`の再送で`admit`を呼ばない。
#[test]
fn with_an_empty_catalog_every_name_is_rejected_and_not_reevaluated() {
    let catalog = MotionCatalog::empty();
    let mut dedup = MotionDedup::new();
    for (id, name) in [(1, TEST_MOTION), (2, ""), (3, "sway")] {
        let first = dedup.admit_once(id, || {
            if catalog.contains(name) {
                Ok(())
            } else {
                Err(Rejection::UnknownMotion)
            }
        });
        assert_eq!(first, DedupOutcome::Admitted(Err(Rejection::UnknownMotion)));
        assert_eq!(first.code(), Some(ErrorCode::InvalidPayload));
        let again = dedup.admit_once(id, || panic!("再送でadmitを呼んではならない"));
        assert_eq!(again, DedupOutcome::NotNewer);
    }
}
