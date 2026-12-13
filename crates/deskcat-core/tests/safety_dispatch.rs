//! Firmwareが呼ぶ`MotionDispatch`を、wire decodeと仮のrelative動作でhostから試す。
//!
//! motion名はこのtestだけの入力であり、`PROTO-TBD-008`の確定値ではない。仮の動作は整数を足すだけで、servoの出力、速度、安全値を試さない。

use deskcat_core::protocol::{ErrorCode, Frame, Message, decode_line};
use deskcat_core::safety::{
    DedupOutcome, MotionCatalog, MotionDecision, MotionDispatch, MotionSession, Rejection,
};

const TEST_MOTION: &str = "test-relative";

fn dispatch(catalog: MotionCatalog) -> MotionDispatch {
    MotionDispatch::new(catalog)
}

fn wire(sid: u32, id: u32, name: &str) -> String {
    format!(
        r#"{{"v":1,"sid":{sid},"id":{id},"ts_ms":0,"type":"play_motion","payload":{{"name":"{name}","speed":0.5,"repeat":1}}}}"#
    )
}

/// `position`への加算はhostだけの相対動作。closureが呼ばれた回数を結果で観測する。
fn run(
    dispatch: &mut MotionDispatch,
    current_sid: Option<u32>,
    boot_established: bool,
    line: &str,
    position: &mut i32,
) -> MotionDecision {
    let Frame { envelope, message } = decode_line(line).expect("valid test wire line");
    let Message::PlayMotion(command) = message else {
        panic!("test line must be play_motion");
    };
    dispatch.handle(
        MotionSession::new(current_sid, boot_established),
        envelope.sid,
        envelope.id,
        &command,
        |_| {
            *position += 1;
            Ok(())
        },
    )
}

#[test]
fn retry_of_same_sid_and_id_runs_relative_motion_once() {
    let mut dispatch = dispatch(MotionCatalog::new([TEST_MOTION]));
    let mut position = 0;
    let first = wire(10, 1, TEST_MOTION);
    let changed_retry = wire(10, 1, "different-name");

    assert_eq!(
        run(&mut dispatch, Some(10), true, &first, &mut position),
        MotionDecision::Dedup(DedupOutcome::Admitted(Ok(())))
    );
    assert_eq!(
        run(&mut dispatch, Some(10), true, &first, &mut position),
        MotionDecision::Dedup(DedupOutcome::NotNewer)
    );
    assert_eq!(
        run(&mut dispatch, Some(10), true, &changed_retry, &mut position,),
        MotionDecision::Dedup(DedupOutcome::NotNewer)
    );
    assert_eq!(position, 1, "same (sid, id) must have one effect");
}

#[test]
fn old_sid_is_stale_after_a_session_transition() {
    let mut dispatch = dispatch(MotionCatalog::new([TEST_MOTION]));
    let mut position = 0;
    let old = wire(10, 1, TEST_MOTION);
    let current = wire(11, 1, TEST_MOTION);

    assert_eq!(
        run(&mut dispatch, Some(10), true, &old, &mut position),
        MotionDecision::Dedup(DedupOutcome::Admitted(Ok(())))
    );
    dispatch.on_new_session();
    assert_eq!(
        run(&mut dispatch, Some(11), true, &current, &mut position),
        MotionDecision::Dedup(DedupOutcome::Admitted(Ok(())))
    );
    let stale = run(&mut dispatch, Some(11), true, &old, &mut position);
    assert_eq!(stale, MotionDecision::StaleSession);
    assert_eq!(stale.code(), Some(ErrorCode::StaleSession));
    assert_eq!(position, 2, "old relative command must have no new effect");
}

#[test]
fn an_older_id_returns_duplicate_expired_without_running() {
    let mut dispatch = dispatch(MotionCatalog::new([TEST_MOTION]));
    let mut position = 0;

    for id in [1, 3] {
        assert_eq!(
            run(
                &mut dispatch,
                Some(10),
                true,
                &wire(10, id, TEST_MOTION),
                &mut position,
            ),
            MotionDecision::Dedup(DedupOutcome::Admitted(Ok(())))
        );
    }
    for id in [1, 2, 3] {
        let refused = run(
            &mut dispatch,
            Some(10),
            true,
            &wire(10, id, TEST_MOTION),
            &mut position,
        );
        assert_eq!(refused, MotionDecision::Dedup(DedupOutcome::NotNewer));
        assert_eq!(refused.code(), Some(ErrorCode::DuplicateExpired));
    }
    assert_eq!(position, 2, "an ID at or below the highest must not run");
}

#[test]
fn boot_pending_returns_stale_without_advancing_the_id() {
    let mut dispatch = dispatch(MotionCatalog::new([TEST_MOTION]));
    let mut position = 0;
    let command = wire(10, 1, TEST_MOTION);

    let pending = run(&mut dispatch, Some(10), false, &command, &mut position);
    assert_eq!(pending, MotionDecision::StaleSession);
    assert_eq!(position, 0);
    assert_eq!(
        run(&mut dispatch, Some(10), true, &command, &mut position),
        MotionDecision::Dedup(DedupOutcome::Admitted(Ok(())))
    );
    assert_eq!(position, 1);
}

#[test]
fn empty_catalog_never_reaches_admit() {
    let mut dispatch = dispatch(MotionCatalog::empty());
    let command = wire(10, 1, TEST_MOTION);
    let frame = decode_line(&command).expect("valid test wire line");
    let Message::PlayMotion(command) = frame.message else {
        panic!("test line must be play_motion");
    };

    let first = dispatch.handle(MotionSession::new(Some(10), true), 10, 1, &command, |_| {
        panic!("empty catalog must not reach an actuator")
    });
    let retry = dispatch.handle(MotionSession::new(Some(10), true), 10, 1, &command, |_| {
        panic!("a resend must not reach an actuator")
    });
    assert_eq!(
        first,
        MotionDecision::Dedup(DedupOutcome::Admitted(Err(Rejection::UnknownMotion)))
    );
    assert_eq!(first.code(), Some(ErrorCode::InvalidPayload));
    assert_eq!(retry, MotionDecision::Dedup(DedupOutcome::NotNewer));
}
