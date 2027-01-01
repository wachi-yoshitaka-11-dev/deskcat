//! `admit_pi`・`admit_debug`・`drive_tick`の振る舞い。
//!
//! `TEST_`の値とmotion名はこのtestだけの入力であり、`servo-safety-limits.md`の`動作制限`表の
//! `承認値`でもhard boundでもない。このfileの値を正本へ写さない。

use deskcat_core::protocol::{ErrorCode, Frame, Message, PlayMotion, decode_line};
use deskcat_core::safety::{
    Cap, ControlPeriod, DebugRefusal, Drive, DriveOutcome, Limiter, LimiterSink, MotionCatalog,
    MotionDecision, MotionDispatch, MotionPlan, MotionSession, MotionSink, PiMotion, PlayLimits,
    PositionRange, Rejection, ServoLimits, Waypoint, admit_debug, admit_pi, drive_tick,
};

/// **test用の名前。**
const TEST_MOTION: &str = "test-motion";
/// **test用の値。**承認値とhard boundの間（clampして報告する側）。
const TEST_BETWEEN: f32 = 30.0;
/// **test用の値。**hard boundの外（rejectする側）。
const TEST_BEYOND: f32 = 100.0;
/// **test用の値。**承認値の内側。
const TEST_INSIDE: f32 = 5.0;

fn test_sink() -> LimiterSink {
    let limits = ServoLimits::new(
        PositionRange::new(-40.0, -30.0, 25.0, 35.0).expect("test range is ordered"),
        0.0,
        Cap::new(20.0, 25.0, "max_velocity").expect("test velocity cap"),
        Cap::new(40.0, 50.0, "max_acceleration").expect("test acceleration cap"),
        Cap::new(8.0, 12.0, "max_step").expect("test step cap"),
    )
    .expect("test limits are consistent");
    LimiterSink::new(
        Limiter::new(
            limits,
            ControlPeriod::new(0.02, 0.002).expect("test period"),
            MotionCatalog::new([TEST_MOTION]),
            0.0,
        )
        .expect("test limiter"),
    )
}

fn test_dispatch() -> MotionDispatch {
    MotionDispatch::new(MotionCatalog::new([TEST_MOTION]))
}

/// **test用の列。**1点だけで、時間はこのfileでは見ない。
static BETWEEN: [Waypoint; 1] = [Waypoint {
    target: TEST_BETWEEN,
    dwell_ms: 1,
}];
static BEYOND: [Waypoint; 1] = [Waypoint {
    target: TEST_BEYOND,
    dwell_ms: 1,
}];
static INSIDE: [Waypoint; 1] = [Waypoint {
    target: TEST_INSIDE,
    dwell_ms: 1,
}];

/// **test用の値。**
fn test_play_limits() -> PlayLimits {
    PlayLimits::new(1.0, 3).expect("test play limits")
}

fn play(id: u32, name: &str) -> PlayMotion {
    play_with(id, name, "0.5", 1)
}

fn play_with(id: u32, name: &str, speed: &str, repeat: u32) -> PlayMotion {
    let line = format!(
        r#"{{"v":1,"sid":10,"id":{id},"ts_ms":0,"type":"play_motion","payload":{{"name":"{name}","speed":{speed},"repeat":{repeat}}}}}"#
    );
    let Frame { message, .. } = decode_line(&line).expect("valid test wire line");
    let Message::PlayMotion(command) = message else {
        panic!("test line must be play_motion");
    };
    command
}

fn pi(
    dispatch: &mut MotionDispatch,
    sink: Option<&mut dyn MotionSink>,
    id: u32,
    name: &str,
    points: Option<&'static [Waypoint]>,
) -> MotionDecision {
    admit_pi(
        dispatch,
        MotionSession::new(Some(10)),
        PiMotion {
            sid: 10,
            id,
            command: &play(id, name),
        },
        Some(test_play_limits()),
        |_| MotionPlan::new(TEST_MOTION, points?),
        sink,
    )
}

#[test]
fn pi_and_debug_reach_the_same_sink_and_the_same_counters() {
    let mut dispatch = test_dispatch();
    let mut sink = test_sink();

    let decision = pi(
        &mut dispatch,
        Some(&mut sink),
        1,
        TEST_MOTION,
        Some(&BETWEEN),
    );
    assert_eq!(decision.code(), None);
    assert_eq!(sink.counters().clamped_position, 1);

    admit_debug(&dispatch, true, TEST_MOTION, TEST_BETWEEN, Some(&mut sink)).expect("admitted");
    assert_eq!(sink.counters().clamped_position, 2);

    admit_debug(&dispatch, true, TEST_MOTION, TEST_INSIDE, Some(&mut sink)).expect("admitted");
    assert_eq!(sink.counters().clamped_position, 2);
    let held = sink.target().expect("target").target();
    assert!((held - TEST_INSIDE).abs() < f32::EPSILON);
}

#[test]
fn rejections_count_the_same_way_from_pi_and_debug() {
    let mut dispatch = test_dispatch();
    let mut sink = test_sink();

    let decision = pi(
        &mut dispatch,
        Some(&mut sink),
        1,
        TEST_MOTION,
        Some(&BEYOND),
    );
    assert_eq!(decision.code(), Some(ErrorCode::OutOfRange));
    let after_pi = sink.counters();
    assert_eq!(
        admit_debug(&dispatch, true, TEST_MOTION, TEST_BEYOND, Some(&mut sink)),
        Err(DebugRefusal::Rejected(Rejection::TargetOutOfHardRange))
    );
    assert_ne!(sink.counters(), after_pi, "the debug reject is counted too");
}

#[test]
fn an_unresolved_name_or_a_missing_sink_is_unknown_motion() {
    let mut dispatch = test_dispatch();
    let mut sink = test_sink();

    let decision = pi(&mut dispatch, Some(&mut sink), 1, TEST_MOTION, None);
    assert_eq!(decision.code(), Some(ErrorCode::InvalidPayload));
    assert!(sink.target().is_none());

    let decision = pi(&mut dispatch, None, 2, TEST_MOTION, Some(&INSIDE));
    assert_eq!(decision.code(), Some(ErrorCode::InvalidPayload));
    assert_eq!(
        admit_debug(&dispatch, true, TEST_MOTION, TEST_INSIDE, None),
        Err(DebugRefusal::Rejected(Rejection::UnknownMotion))
    );
}

#[test]
fn debug_without_a_pi_session_never_reaches_the_sink() {
    let dispatch = test_dispatch();
    let mut sink = test_sink();

    assert_eq!(
        admit_debug(&dispatch, false, TEST_MOTION, TEST_INSIDE, Some(&mut sink)),
        Err(DebugRefusal::NoPiSession)
    );
    assert!(sink.target().is_none());
}

#[test]
fn a_motion_name_outside_the_catalog_never_reaches_the_sink() {
    let mut dispatch = test_dispatch();
    let mut sink = test_sink();
    let decision = pi(&mut dispatch, Some(&mut sink), 1, "other", Some(&INSIDE));
    assert_eq!(decision.code(), Some(ErrorCode::InvalidPayload));
    assert!(sink.target().is_none());
}

#[test]
fn speed_and_repeat_outside_the_limits_never_reach_the_sink() {
    let limits = test_play_limits();
    for (speed, repeat, accepted) in [
        ("0.5", 1, true),
        ("1.0", 3, true),
        ("0.0", 1, false),
        ("-0.5", 1, false),
        ("1.01", 1, false),
        ("0.5", 0, false),
        ("0.5", 4, false),
    ] {
        let mut dispatch = test_dispatch();
        let mut sink = test_sink();
        let decision = admit_pi(
            &mut dispatch,
            MotionSession::new(Some(10)),
            PiMotion {
                sid: 10,
                id: 1,
                command: &play_with(1, TEST_MOTION, speed, repeat),
            },
            Some(limits),
            |_| MotionPlan::new(TEST_MOTION, &INSIDE),
            Some(&mut sink),
        );
        let code = (!accepted).then_some(ErrorCode::OutOfRange);
        assert_eq!(decision.code(), code, "speed={speed} repeat={repeat}");
        assert_eq!(sink.target().is_some(), accepted);
        let counters = sink.counters();
        assert_eq!(counters.rejected_out_of_range, u32::from(!accepted));
        assert_eq!(counters.rejected_invalid_payload, 0);
    }
}

#[test]
fn undecided_play_limits_refuse_every_motion() {
    let mut dispatch = test_dispatch();
    let mut sink = test_sink();
    let decision = admit_pi(
        &mut dispatch,
        MotionSession::new(Some(10)),
        PiMotion {
            sid: 10,
            id: 1,
            command: &play(1, TEST_MOTION),
        },
        None,
        |_| MotionPlan::new(TEST_MOTION, &INSIDE),
        Some(&mut sink),
    );
    assert_eq!(decision.code(), Some(ErrorCode::InvalidPayload));
    assert!(sink.target().is_none());
}

#[test]
fn play_limits_need_a_finite_positive_speed_and_a_repeat() {
    for (speed_max, repeat_max) in [
        (f32::NAN, 1),
        (f32::INFINITY, 1),
        (0.0, 1),
        (-1.0, 1),
        (1.0, 0),
    ] {
        assert!(PlayLimits::new(speed_max, repeat_max).is_none());
    }
}

/// `tick`は台本の結果を返し、`stop`は呼び出しを数える。
struct FakeDrive {
    ticks: Vec<Result<Option<()>, &'static str>>,
    stop_result: Result<(), &'static str>,
    stops: u32,
}

impl Drive for FakeDrive {
    type TickError = &'static str;
    type StopError = &'static str;

    fn tick(&mut self) -> Result<Option<deskcat_core::safety::Applied>, &'static str> {
        match self.ticks.remove(0) {
            Ok(_) => Ok(None),
            Err(err) => Err(err),
        }
    }

    fn discard_held(&mut self) {}
    fn stop(&mut self) -> Result<(), &'static str> {
        self.stops += 1;
        self.stop_result
    }
}

#[test]
fn a_tick_error_always_calls_stop_and_keeps_a_stop_failure() {
    let mut drive = FakeDrive {
        ticks: vec![Ok(None), Err("faulted")],
        stop_result: Err("stop failed"),
        stops: 0,
    };
    assert!(matches!(drive_tick(&mut drive), DriveOutcome::Idle));
    assert_eq!(drive.stops, 0);
    match drive_tick(&mut drive) {
        DriveOutcome::Stopped { tick_error, stop } => {
            assert_eq!(tick_error, "faulted");
            assert_eq!(stop, Err("stop failed"));
        }
        other => panic!("expected Stopped, got {other:?}"),
    }
    assert_eq!(drive.stops, 1);
}
