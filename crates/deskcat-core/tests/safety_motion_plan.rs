//! `MotionPlan`（点の列）の検査。
//!
//! 値はこのtestだけの入力であり、`servo-safety-limits.md`の値ではない。正本へ写さない。

use deskcat_core::safety::{
    Cap, MotionPlan, PositionRange, Rejection, RunLimits, ServoLimits, Waypoint,
    check_command_delta,
};

const fn at(target: f32, dwell_ms: u32) -> Waypoint {
    Waypoint { target, dwell_ms }
}

fn limits() -> ServoLimits {
    let cap = |value| Cap::new(value, value, "test").expect("test cap");
    ServoLimits::new(
        PositionRange::new(-40.0, -30.0, 30.0, 40.0).expect("test range"),
        0.0,
        cap(20.0),
        cap(40.0),
        cap(20.0),
    )
    .expect("test limits")
}

fn check(points: &'static [Waypoint], from: f32, repeat: u32) -> Result<(), Rejection> {
    MotionPlan::new("test", points)
        .expect("valid points")
        .check(
            from,
            repeat,
            &limits(),
            RunLimits::new(100, 1).expect("test run limits"),
        )
}

#[test]
fn malformed_points_make_no_plan() {
    static NAN: [Waypoint; 1] = [at(f32::NAN, 10)];
    static INFINITE: [Waypoint; 2] = [at(0.0, 10), at(f32::INFINITY, 10)];
    static NO_TIME: [Waypoint; 1] = [at(0.0, 0)];
    for points in [&[][..], &NAN, &INFINITE, &NO_TIME] {
        assert!(MotionPlan::new("test", points).is_none());
    }
}

#[test]
fn every_point_is_checked_before_the_motion_starts() {
    static OK: [Waypoint; 3] = [at(10.0, 10), at(-10.0, 10), at(0.0, 10)];
    static LATE_RANGE: [Waypoint; 3] = [at(20.0, 10), at(35.0, 10), at(41.0, 10)];
    static LATE_DELTA: [Waypoint; 3] = [at(10.0, 10), at(-10.0, 10), at(11.0, 10)];
    assert_eq!(check(&OK, 0.0, 1), Ok(()));
    assert_eq!(
        check(&LATE_RANGE, 0.0, 1),
        Err(Rejection::TargetOutOfHardRange)
    );
    assert_eq!(
        check(&LATE_DELTA, 0.0, 1),
        Err(Rejection::CommandDeltaTooLarge)
    );
}

#[test]
fn the_first_point_is_measured_from_the_last_position() {
    static POINTS: [Waypoint; 1] = [at(0.0, 10)];
    assert_eq!(check(&POINTS, 20.0, 1), Ok(()));
    assert_eq!(check(&POINTS, -20.0, 1), Ok(()));
    assert_eq!(
        check(&POINTS, 20.5, 1),
        Err(Rejection::CommandDeltaTooLarge)
    );
    assert_eq!(
        check(&POINTS, -20.5, 1),
        Err(Rejection::CommandDeltaTooLarge)
    );
}

#[test]
fn every_point_stays_within_one_command_of_the_first() {
    static SIDE_FIRST: [Waypoint; 3] = [at(-15.0, 10), at(0.0, 10), at(15.0, 10)];
    static CENTRE_FIRST: [Waypoint; 4] = [at(0.0, 10), at(-15.0, 10), at(0.0, 10), at(15.0, 10)];
    for repeat in [1, 2] {
        assert_eq!(
            check(&SIDE_FIRST, 0.0, repeat),
            Err(Rejection::CommandDeltaTooLarge)
        );
        assert_eq!(check(&CENTRE_FIRST, 0.0, repeat), Ok(()));
    }
}

#[test]
fn the_whole_motion_must_end_before_the_run_limit() {
    static SHORT: [Waypoint; 2] = [at(1.0, 50), at(0.0, 49)];
    static EQUAL: [Waypoint; 2] = [at(1.0, 50), at(0.0, 50)];
    static THIRD: [Waypoint; 1] = [at(0.0, 33)];
    static LONG: [Waypoint; 2] = [at(1.0, u32::MAX), at(0.0, u32::MAX)];
    assert_eq!(check(&SHORT, 0.0, 1), Ok(()));
    assert_eq!(check(&EQUAL, 0.0, 1), Err(Rejection::RunTooLong));
    assert_eq!(check(&THIRD, 0.0, 3), Ok(()));
    assert_eq!(check(&THIRD, 0.0, 4), Err(Rejection::RunTooLong));
    assert_eq!(check(&LONG, 0.0, u32::MAX), Err(Rejection::RunTooLong));
    assert_eq!(check(&SHORT, 0.0, 0), Err(Rejection::PlayOutOfRange));
}

#[test]
fn points_repeat_in_order_and_then_end() {
    static POINTS: [Waypoint; 2] = [at(1.0, 10), at(2.0, 10)];
    let plan = MotionPlan::new("test", &POINTS).expect("valid points");
    let targets: Vec<f32> = (0..)
        .map_while(|index| plan.point(index, 2))
        .map(|point| point.target)
        .collect();
    assert_eq!(targets, [1.0, 2.0, 1.0, 2.0]);
}

/// 有限でない目標は通し、`Limiter::admit`に`NonFiniteTarget`で拒ませる。
#[test]
fn a_non_finite_target_is_left_to_the_limiter() {
    for target in [f32::NAN, f32::INFINITY] {
        assert_eq!(check_command_delta(0.0, target, &limits()), Ok(()));
    }
}
