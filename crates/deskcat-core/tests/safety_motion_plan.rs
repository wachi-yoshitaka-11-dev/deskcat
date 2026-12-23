//! `MotionPlan`（点の列）の検査。
//!
//! 値はこのtestだけの入力であり、`servo-safety-limits.md`の値ではない。正本へ写さない。

use deskcat_core::safety::{
    Cap, CommandSource, ControlPeriod, Limiter, LimiterCounters, MotionCatalog, MotionPlan,
    MotionRequest, OutputTiming, PositionRange, Rejection, RunLimits, ServoLimits, Waypoint,
    check_command_delta, overshoot,
};

const fn at(target: f32, dwell_ms: u32) -> Waypoint {
    Waypoint { target, dwell_ms }
}

/// 点の時間の下限が無い出力の口。
const NO_WAIT: OutputTiming = OutputTiming {
    interval_ms: 0,
    settle_ms: 0,
};

fn limits() -> ServoLimits {
    limits_with(20.0, 40.0)
}

fn limits_with(velocity: f32, acceleration: f32) -> ServoLimits {
    let cap = |value| Cap::new(value, value, "test").expect("test cap");
    ServoLimits::new(
        PositionRange::new(-40.0, -30.0, 30.0, 40.0).expect("test range"),
        0.0,
        cap(velocity),
        cap(acceleration),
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
            NO_WAIT,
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
    static OK: [Waypoint; 3] = [at(0.0, 10), at(10.0, 10), at(-10.0, 10)];
    static LATE_RANGE: [Waypoint; 3] = [at(20.0, 10), at(35.0, 10), at(41.0, 10)];
    static LATE_DELTA: [Waypoint; 3] = [at(0.0, 10), at(-10.0, 10), at(11.0, 10)];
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
fn every_point_leaves_room_for_the_overshoot_from_the_first() {
    static TOO_FAR: [Waypoint; 2] = [at(0.0, 10), at(15.5, 10)];
    static SIDE_FIRST: [Waypoint; 3] = [at(-15.0, 10), at(0.0, 10), at(15.0, 10)];
    static CENTRE_FIRST: [Waypoint; 4] = [at(0.0, 10), at(-15.0, 10), at(0.0, 10), at(15.0, 10)];
    assert_eq!(
        check(&TOO_FAR, 0.0, 1),
        Err(Rejection::CommandDeltaTooLarge)
    );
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

/// 静止から`target`へ動かしたときの、いちばん遠い位置。本物の`Limiter`で測る。
fn furthest(limits: ServoLimits, target: f32, dt_s: f32) -> f32 {
    let mut limiter = Limiter::new(
        limits,
        ControlPeriod::new(dt_s, dt_s / 10.0).expect("test period"),
        MotionCatalog::new(["test"]),
        0.0,
    )
    .expect("test limiter");
    let admitted = limiter
        .admit(&MotionRequest {
            name: "test",
            target,
            source: CommandSource::Pi,
        })
        .expect("test target");
    let mut furthest = 0.0_f32;
    for _ in 0..2000 {
        let setpoint = limiter.step(admitted, dt_s).expect("test step");
        furthest = furthest.max(setpoint.position());
    }
    assert_eq!(
        limiter.counters().clamped_position,
        LimiterCounters::default().clamped_position,
        "the range must not hide the overshoot"
    );
    furthest
}

#[test]
fn the_overshoot_bounds_what_the_limiter_really_does() {
    let measured = furthest(limits(), 20.0, 0.02);
    assert!((measured - 24.8).abs() < 0.05, "measured={measured}");
    for (velocity, acceleration) in [(20.0, 40.0), (20.0, 100.0), (10.0, 20.0), (5.0, 40.0)] {
        let limits = limits_with(velocity, acceleration);
        for dt_s in [0.005, 0.02, 0.06] {
            for tenths in 1..=200_u16 {
                let target = f32::from(tenths) / 10.0;
                let measured = furthest(limits, target, dt_s);
                // f32の丸めの分だけ見込む。
                assert!(
                    measured <= target + overshoot(&limits) + 1e-3,
                    "v={velocity} a={acceleration} dt={dt_s} target={target} measured={measured}"
                );
            }
        }
    }
}

/// 行き過ぎが`単一commandの最大変化量`より大きい制限の組では、動かさない側に倒す。
#[test]
fn limits_whose_overshoot_exceeds_one_command_refuse_every_plan() {
    static STAY: [Waypoint; 1] = [at(0.0, 10)];
    let run = RunLimits::new(100, 1).expect("test run limits");
    let plan = MotionPlan::new("test", &STAY).expect("valid points");
    // 行き過ぎは 20*20/(2*8) = 25 で、上限の20を超える。
    assert_eq!(
        plan.check(0.0, 1, &limits_with(20.0, 8.0), run, NO_WAIT),
        Err(Rejection::CommandDeltaTooLarge)
    );
    // 速度と加速度がどちらも0だと、行き過ぎが数にならない。
    assert_eq!(
        plan.check(0.0, 1, &limits_with(0.0, 0.0), run, NO_WAIT),
        Err(Rejection::CommandDeltaTooLarge)
    );
    assert_eq!(
        plan.check(0.0, 1, &limits_with(20.0, 40.0), run, NO_WAIT),
        Ok(())
    );
}

/// 間隔10、落ち着くまで40なら、点は20以上、最後の点は60以上の時間が要る。
#[test]
fn a_point_too_short_to_be_output_is_refused() {
    static OK: [Waypoint; 2] = [at(1.0, 20), at(0.0, 60)];
    static SHORT_FIRST: [Waypoint; 2] = [at(1.0, 19), at(0.0, 60)];
    static SHORT_LAST: [Waypoint; 2] = [at(1.0, 20), at(0.0, 59)];
    static LAST_WITHIN_SETTLE: [Waypoint; 2] = [at(1.0, 50), at(0.0, 40)];
    static WHOLE_WITHIN_SETTLE: [Waypoint; 1] = [at(0.0, 39)];
    let timing = OutputTiming {
        interval_ms: 10,
        settle_ms: 40,
    };
    let run = RunLimits::new(100, 1).expect("test run limits");
    let check = |points| {
        MotionPlan::new("test", points)
            .expect("valid points")
            .check(0.0, 1, &limits(), run, timing)
    };
    assert_eq!(check(&OK), Ok(()));
    for points in [
        &SHORT_FIRST[..],
        &SHORT_LAST,
        &LAST_WITHIN_SETTLE,
        &WHOLE_WITHIN_SETTLE,
    ] {
        assert_eq!(check(points), Err(Rejection::PointTooShort));
    }
}
