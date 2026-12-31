//! 新しいPi sessionの確立で、servoを止める（`stop_on_new_session`）。
//!
//! motion名はこのtestだけの入力であり、`PROTO-TBD-008`の確定値ではない。fakeの`Drive`は`stop`の回数と成否だけを持ち、servoの出力を試さない。

use deskcat_core::protocol::{Frame, Message, decode_line};
use deskcat_core::safety::{
    Applied, DedupOutcome, Drive, MotionCatalog, MotionDecision, MotionDispatch, MotionSession,
    Rejection, stop_on_new_session,
};

const TEST_MOTION: &str = "test-relative";

fn dispatch() -> MotionDispatch {
    MotionDispatch::new(MotionCatalog::new([TEST_MOTION]))
}

/// `stop`の回数と、失敗させる回数だけを持つ。`stop`の後は`admit`を`Busy`で拒む（`ServoRunner`と同じ）。
struct FakeDrive {
    stops: u32,
    fail_stops: u32,
    stopped: bool,
}

impl FakeDrive {
    fn new(fail_stops: u32) -> Self {
        Self {
            stops: 0,
            fail_stops,
            stopped: false,
        }
    }

    fn admit(&self) -> Result<(), Rejection> {
        if self.stopped {
            Err(Rejection::Busy)
        } else {
            Ok(())
        }
    }
}

impl Drive for FakeDrive {
    type TickError = ();
    type StopError = ();
    fn tick(&mut self) -> Result<Option<Applied>, ()> {
        Ok(None)
    }
    fn discard_held(&mut self) {}
    fn stop(&mut self) -> Result<(), ()> {
        self.stops += 1;
        self.stopped = true;
        if self.fail_stops > 0 {
            self.fail_stops -= 1;
            Err(())
        } else {
            Ok(())
        }
    }
}

/// firmwareのmain loop（最大の`id`を戻す）と首のthread（止める）が分けて行うことを、続けて行う。
fn new_session(
    dispatch: &mut MotionDispatch,
    drive: &mut FakeDrive,
    replaced: Option<u32>,
    has_started: bool,
) -> Option<Result<(), ()>> {
    dispatch.on_new_session();
    stop_on_new_session(drive, replaced.is_some(), has_started)
}

fn play(
    dispatch: &mut MotionDispatch,
    sid: u32,
    id: u32,
    admit: impl FnOnce() -> Result<(), Rejection>,
) -> MotionDecision {
    let line = format!(
        r#"{{"v":1,"sid":{sid},"id":{id},"ts_ms":0,"type":"play_motion","payload":{{"name":"{TEST_MOTION}","speed":0.5,"repeat":1}}}}"#
    );
    let Frame { envelope, message } = decode_line(&line).expect("valid test wire line");
    let Message::PlayMotion(command) = message else {
        panic!("test line must be play_motion");
    };
    dispatch.handle(
        MotionSession::new(Some(sid)),
        envelope.sid,
        envelope.id,
        &command,
        |_| admit(),
    )
}

/// 別のsessionを置き換えた確立では、`stop`を1回呼び、旧sessionの最大の`id`を戻す。
#[test]
fn a_session_that_replaces_another_stops_the_drive_and_clears_history() {
    let mut dispatch = dispatch();
    let mut drive = FakeDrive::new(0);
    assert_eq!(
        play(&mut dispatch, 10, 1, || Ok(())),
        MotionDecision::Dedup(DedupOutcome::Admitted(Ok(())))
    );

    assert_eq!(
        new_session(&mut dispatch, &mut drive, Some(10), true),
        Some(Ok(()))
    );
    assert_eq!(drive.stops, 1);

    // 同じ`id`でも、新しいsessionでは新しいcommandとして判定する（最大の`id`を戻した）。
    assert_eq!(
        play(&mut dispatch, 11, 1, || Ok(())),
        MotionDecision::Dedup(DedupOutcome::Admitted(Ok(())))
    );
}

/// `stop`の失敗は握りつぶさず返す（試し直しは呼び出し側の`StopLatch`）。
#[test]
fn a_failed_stop_is_returned() {
    let mut dispatch = dispatch();
    let mut drive = FakeDrive::new(1);

    assert_eq!(
        new_session(&mut dispatch, &mut drive, Some(10), true),
        Some(Err(()))
    );
    assert_eq!(drive.stops, 1);
}

/// 出力の口がmotionを始めたことがあれば、遷移が続いても、そのたびに`stop`を呼ぶ。
#[test]
fn every_transition_after_a_motion_started_calls_stop() {
    let mut dispatch = dispatch();
    let mut drive = FakeDrive::new(0);

    let _ = new_session(&mut dispatch, &mut drive, Some(10), true);
    let _ = new_session(&mut dispatch, &mut drive, Some(11), true);

    assert_eq!(drive.stops, 2);
}

/// 止めた後の`play_motion`は、出力の口の`admit`が`Busy`で拒む。
///
/// **fakeの約束を確かめるだけである。**`ServoRunner`が`stop`の後に`Busy`を返すことは`safety_servo_runner.rs`が確かめる。
#[test]
fn after_the_stop_a_new_motion_is_refused_by_the_drive() {
    let mut dispatch = dispatch();
    let mut drive = FakeDrive::new(0);
    let _ = new_session(&mut dispatch, &mut drive, Some(10), true);

    assert_eq!(
        play(&mut dispatch, 11, 1, || drive.admit()),
        MotionDecision::Dedup(DedupOutcome::Admitted(Err(Rejection::Busy)))
    );
}

/// 起動後の最初の確立（置き換えたsessionが無い）では止めない。止めると、servoが一度も動けなくなる。
#[test]
fn the_first_session_after_start_does_not_stop() {
    let mut dispatch = dispatch();
    let mut drive = FakeDrive::new(0);

    assert_eq!(new_session(&mut dispatch, &mut drive, None, true), None);
    assert_eq!(drive.stops, 0);
    assert_eq!(
        play(&mut dispatch, 10, 1, || drive.admit()),
        MotionDecision::Dedup(DedupOutcome::Admitted(Ok(())))
    );
}

/// 置き換えでも、出力の口が一度もmotionを始めていなければ止めない（出力は動いていない）。
#[test]
fn replacing_a_session_before_any_motion_started_does_not_stop() {
    let mut dispatch = dispatch();
    let mut drive = FakeDrive::new(0);

    assert_eq!(
        new_session(&mut dispatch, &mut drive, Some(10), false),
        None
    );
    assert_eq!(drive.stops, 0);
    assert_eq!(
        play(&mut dispatch, 11, 1, || drive.admit()),
        MotionDecision::Dedup(DedupOutcome::Admitted(Ok(())))
    );
}
