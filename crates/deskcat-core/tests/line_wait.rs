//! `deskcat_core::line_wait`のtest。

use deskcat_core::line_wait::{LineWait, SETTLE_MS, SETTLE_READS};

const STEP_MS: usize = 10;

/// `from`から`STEP_MS`ごとにHighを読ませ、落ち着いた時刻を返す。
fn settle_from(wait: &mut LineWait, from: u64) -> u64 {
    (from..from + 10 * SETTLE_MS)
        .step_by(STEP_MS)
        .find(|now| wait.observe(*now, true))
        .expect("Highが続けば落ち着く")
}

#[test]
fn a_low_line_never_settles() {
    let mut wait = LineWait::default();
    assert!(
        (0..100_000)
            .step_by(STEP_MS)
            .all(|now| !wait.observe(now, false))
    );
}

#[test]
fn a_high_line_settles_after_the_hold_time() {
    assert_eq!(
        settle_from(&mut LineWait::default(), 1_000),
        1_000 + SETTLE_MS
    );
}

#[test]
fn one_low_restarts_the_hold_time() {
    let mut wait = LineWait::default();
    assert!(!wait.observe(0, true));
    assert!(!wait.observe(SETTLE_MS - 1, false));
    assert_eq!(settle_from(&mut wait, SETTLE_MS), 2 * SETTLE_MS);
}

/// 読む側が長く止まり、間のLowを見逃しうるときは、時間だけで決めない。
#[test]
fn sparse_reads_do_not_settle_by_time_alone() {
    let mut wait = LineWait::default();
    for read in 1..SETTLE_READS {
        assert!(!wait.observe(u64::from(read) * 10 * SETTLE_MS, true));
    }
    assert!(wait.observe(u64::from(SETTLE_READS) * 10 * SETTLE_MS, true));
}
