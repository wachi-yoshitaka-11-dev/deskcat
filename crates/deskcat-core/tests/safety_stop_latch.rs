//! `StopLatch`の振る舞い。

use deskcat_core::safety::StopLatch;

#[test]
fn stop_latch_stays_pending_until_a_stop_succeeds() {
    let mut latch = StopLatch::new();
    assert!(!latch.is_pending());
    latch.record::<()>(&Err(()));
    latch.record::<()>(&Err(()));
    assert!(latch.is_pending());
    assert_eq!(latch.failures(), 2);
    latch.record::<()>(&Ok(()));
    assert!(!latch.is_pending());
    // 成功しても、失敗の累計は消えない。
    assert_eq!(latch.failures(), 2);
}

#[test]
fn stop_latch_ok_from_the_start_records_no_failure() {
    let mut latch = StopLatch::default();
    latch.record::<()>(&Ok(()));
    assert!(!latch.is_pending());
    assert_eq!(latch.failures(), 0);
}
