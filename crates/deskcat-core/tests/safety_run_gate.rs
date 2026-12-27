//! `RunGate`（1回の動きの時間の上限と休み）の振る舞い。
//!
//! `TEST_`の値はこのtestだけの入力であり、`servo-safety-limits.md`の値ではない。正本へ写さない。

use deskcat_core::safety::{RunGate, RunLimits, is_run_shorter_than_link_loss};

/// **test用の値。**
const TEST_ON_MS: u32 = 100;
/// **test用の値。**
const TEST_REST_MS: u32 = 300;

fn limits() -> RunLimits {
    RunLimits::new(TEST_ON_MS, TEST_REST_MS).expect("test limits")
}

/// 時刻`now`で休みが済み、始められるgate。
fn ready_at(now: u64) -> RunGate {
    let mut gate = RunGate::new(limits());
    let _ = gate.poll(now - u64::from(TEST_REST_MS));
    let _ = gate.poll(now);
    assert!(gate.is_ready());
    gate
}

#[test]
fn a_zero_limit_or_a_zero_rest_is_not_accepted() {
    assert!(RunLimits::new(0, 1).is_none());
    assert!(RunLimits::new(1, 0).is_none());
}

#[test]
fn a_run_must_be_shorter_than_the_link_loss_time() {
    for (max_on_ms, link_loss_ms, expected) in [
        (Some(99), Some(100), true),
        (Some(100), Some(100), false),
        (Some(101), Some(100), false),
        (Some(1), None, false),
        (None, Some(100), true),
        (None, None, true),
    ] {
        assert_eq!(
            is_run_shorter_than_link_loss(max_on_ms, link_loss_ms),
            expected,
            "max_on_ms={max_on_ms:?} link_loss_ms={link_loss_ms:?}"
        );
    }
}

#[test]
fn boot_starts_with_a_rest() {
    let mut gate = RunGate::new(limits());
    assert!(!gate.begin(), "no poll yet");
    assert!(!gate.poll(5000));
    assert!(
        !gate.begin(),
        "the uptime before the first poll is not a rest"
    );
    assert!(!gate.poll(5299));
    assert!(!gate.begin());
    assert!(!gate.poll(5300));
    assert!(gate.begin());
}

#[test]
fn a_run_expires_exactly_at_the_limit() {
    let mut gate = ready_at(1000);
    assert!(gate.begin());
    assert!(!gate.poll(1099));
    assert_eq!(gate.elapsed_ms(), Some(99));
    assert!(gate.poll(1100));
    assert!(gate.poll(1101), "it stays expired until the caller stops");
}

#[test]
fn a_running_or_resting_gate_does_not_begin() {
    let mut gate = ready_at(1000);
    assert!(gate.begin());
    assert!(!gate.begin());
    gate.finish();
    assert!(!gate.begin());
    let _ = gate.poll(1050);
    assert!(!gate.begin());
}

#[test]
fn the_rest_counts_from_the_first_poll_after_the_stop() {
    let mut gate = ready_at(1000);
    assert!(gate.begin());
    assert!(gate.poll(1100));
    gate.finish();
    // 止める呼び出しが40 msかかったとする。
    let _ = gate.poll(1140);
    let _ = gate.poll(1439);
    assert!(!gate.is_ready());
    let _ = gate.poll(1440);
    assert!(gate.is_ready());
}

#[test]
fn a_latched_gate_never_begins_again() {
    let mut gate = ready_at(1000);
    gate.latch();
    let _ = gate.poll(1_000_000);
    assert!(!gate.begin());
    gate.finish();
    let _ = gate.poll(2_000_000);
    let _ = gate.poll(3_000_000);
    assert!(!gate.begin(), "finish does not release the latch");
}

#[test]
fn time_going_backwards_stops_a_run_and_restarts_a_rest() {
    let mut gate = ready_at(1000);
    assert!(gate.begin());
    let _ = gate.poll(1050);
    assert!(gate.poll(1040));
    gate.finish();
    let _ = gate.poll(1040);
    let _ = gate.poll(1000);
    let _ = gate.poll(1299);
    assert!(!gate.is_ready());
    let _ = gate.poll(1300);
    assert!(gate.is_ready());
}

#[test]
fn the_end_of_the_clock_does_not_overflow() {
    let mut gate = ready_at(u64::MAX - 10);
    assert!(gate.begin());
    assert!(!gate.poll(u64::MAX));
}

/// どの「上限＋休み」の窓でも、出力の時間は「上限＋pollの遅れ」以下である。
#[test]
fn no_window_holds_more_output_than_one_run() {
    let window = u64::from(TEST_ON_MS + TEST_REST_MS);
    for step in [1_u64, 3, 7, 20, 33] {
        let mut gate = RunGate::new(limits());
        // 出力していた区間（始まり、終わり）。始まりは指令を受けた時刻、終わりは止めた時刻。
        let mut runs: Vec<(u64, u64)> = Vec::new();
        let mut started = None;
        let mut now = 0;
        while now < 5000 {
            if gate.poll(now) {
                gate.finish();
                runs.push((started.take().expect("running"), now));
            }
            // いつも次を頼み続ける。
            if gate.begin() {
                started = Some(now);
            }
            now += step;
        }
        assert!(runs.len() > 5, "step={step}");
        for start in 0..5000 {
            let end = start + window;
            let on: u64 = runs
                .iter()
                .map(|&(from, to)| to.min(end).saturating_sub(from.max(start)))
                .sum();
            assert!(
                on < u64::from(TEST_ON_MS) + step,
                "step={step} start={start} on={on}"
            );
        }
    }
}
