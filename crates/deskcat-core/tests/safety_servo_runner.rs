//! `ServoRunner`（動かす・休ませる・止める判断）の振る舞い。出力の口は偽物で、中身は本物の`Limiter`である。
//!
//! 値はこのtestだけの入力であり、`servo-safety-limits.md`の値ではない。正本へ写さない。

use std::cell::Cell;
use std::rc::Rc;

use deskcat_core::safety::{
    AdmittedTarget, Applied, Cap, CommandSource, ControlPeriod, Drive, DriveOutcome, Ended,
    Limiter, LimiterCounters, LinkWatch, MotionCatalog, MotionDispatch, MotionPlan, MotionRequest,
    MotionSink, OutputDecimator, OutputTiming, PlanRequest, PositionRange, Rejection, RunEnd,
    RunLimits, ServoLimits, ServoPort, ServoRunner, Waypoint, drive_tick, fail_safe_on_loss,
    stop_on_new_session,
};

const TEST_MOTION: &str = "test-motion";
/// **test用の値。**
const TEST_ON_MS: u32 = 100;
/// **test用の値。**
const TEST_REST_MS: u32 = 300;

const fn at(target: f32, dwell_ms: u32) -> Waypoint {
    Waypoint { target, dwell_ms }
}

static THERE_AND_BACK: [Waypoint; 2] = [at(10.0, 20), at(0.0, 20)];

fn test_limits() -> ServoLimits {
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

fn limiter_at(position: f32) -> Limiter {
    Limiter::new(
        test_limits(),
        ControlPeriod::new(0.02, 0.002).expect("test period"),
        MotionCatalog::new([TEST_MOTION]),
        position,
    )
    .expect("test limiter")
}

/// firmwareの`LimitedServoPort`の代わり。`stop`と`resume`を失敗させられる。
struct FakePort {
    limiter: Limiter,
    stopped: bool,
    target: Option<AdmittedTarget>,
    /// 受けた目標の列。
    targets: Vec<f32>,
    last_position: f32,
    ticks: u32,
    /// `ticks`と同じ数。runnerが口を借りている間も読める。
    tick_count: Rc<Cell<u32>>,
    stops: u32,
    resumes: u32,
    fail_stops: u32,
    fail_resumes: u32,
    fail_ticks: bool,
    refuse_target: Option<f32>,
    timing: OutputTiming,
    /// `tick`を間引く。`None`なら毎回出力する。
    decimator: Option<OutputDecimator>,
    /// 出力した`tick`の番号（1始まり）と、そのときの目標。
    outputs: Vec<(u32, f32)>,
    /// 出力のたびに本物の`Limiter`を0.02秒ずつ進め、止まった位置をそこから取る。`false`なら、目標に着いたとする。
    simulate: bool,
    /// 目標へ着く前に止まった位置。`None`なら、目標に着いていたとする。
    stopped_at: Option<f32>,
}

impl FakePort {
    fn new() -> Self {
        Self {
            limiter: limiter_at(0.0),
            stopped: false,
            target: None,
            targets: Vec::new(),
            last_position: 0.0,
            ticks: 0,
            tick_count: Rc::default(),
            stops: 0,
            resumes: 0,
            fail_stops: 0,
            fail_resumes: 0,
            fail_ticks: false,
            refuse_target: None,
            timing: OutputTiming {
                interval_ms: 0,
                settle_ms: 0,
            },
            decimator: None,
            outputs: Vec::new(),
            simulate: false,
            stopped_at: None,
        }
    }
}

impl FakePort {
    /// 出力した目標の種類の数（続けて同じ目標を出しても1つ）。
    fn targets_output(&self) -> usize {
        let mut targets: Vec<f32> = self.outputs.iter().map(|&(_, target)| target).collect();
        targets.dedup();
        targets.len()
    }
}

impl ServoPort for &mut FakePort {
    type TickError = &'static str;
    type StopError = &'static str;
    type ResumeError = &'static str;

    fn limits(&self) -> ServoLimits {
        test_limits()
    }

    fn timing(&self) -> OutputTiming {
        self.timing
    }

    fn retarget(&mut self, request: &MotionRequest<'_>) -> Result<(), Rejection> {
        assert!(!self.stopped, "a stopped port must be resumed first");
        if self.refuse_target == Some(request.target) {
            return Err(Rejection::TargetOutOfHardRange);
        }
        self.target = Some(self.limiter.admit(request)?);
        self.targets.push(request.target);
        Ok(())
    }

    fn tick(&mut self) -> Result<Option<Applied>, &'static str> {
        assert!(!self.stopped, "a stopped port must not tick");
        self.ticks += 1;
        self.tick_count.set(self.ticks);
        if self.fail_ticks {
            return Err("tick failed");
        }
        let Some(target) = self.target else {
            return Ok(None);
        };
        if let Some(decimator) = self.decimator.as_mut()
            && !decimator.advance()
        {
            return Ok(None);
        }
        self.outputs.push((self.ticks, target.target()));
        let mut scratch = self.limiter.clone();
        let limiter = if self.simulate {
            &mut self.limiter
        } else {
            &mut scratch
        };
        let setpoint = limiter.step(target, 0.02).expect("test step");
        if self.simulate {
            self.stopped_at = Some(setpoint.position());
        }
        Ok(Some(setpoint.into_applied()))
    }

    fn stop(&mut self) -> Result<(), &'static str> {
        self.stops += 1;
        self.stopped = true;
        if let Some(target) = self.target.take() {
            self.last_position = self.stopped_at.unwrap_or(target.target());
        }
        if self.fail_stops > 0 {
            self.fail_stops -= 1;
            return Err("stop failed");
        }
        Ok(())
    }

    fn resume(&mut self) -> Result<(), &'static str> {
        assert!(self.stopped, "only a stopped port is resumed");
        self.resumes += 1;
        if self.fail_resumes > 0 {
            self.fail_resumes -= 1;
            return Err("resume failed");
        }
        self.stopped = false;
        self.limiter = limiter_at(self.last_position);
        Ok(())
    }

    fn last_position(&self) -> f32 {
        self.last_position
    }

    fn counters(&self) -> LimiterCounters {
        self.limiter.counters()
    }
}

type Runner<'a> = ServoRunner<&'a mut FakePort>;

fn runner_with(port: &mut FakePort, max_on_ms: u32, min_rest_ms: u32) -> Runner<'_> {
    let run = RunLimits::new(max_on_ms, min_rest_ms).expect("test run limits");
    ServoRunner::new(port, run)
        .ok()
        .expect("the limit is long enough to output")
}

/// 時刻1000で休みが済んでいるrunner。
fn ready(port: &mut FakePort) -> Runner<'_> {
    let mut runner = runner_with(port, TEST_ON_MS, TEST_REST_MS);
    rest(&mut runner, 700);
    runner
}

/// `from`から休みの長さだけ進める。何も起きないことも確かめる。
fn rest(runner: &mut Runner<'_>, from: u64) {
    assert_eq!(runner.poll(from), None);
    assert_eq!(runner.poll(from + u64::from(TEST_REST_MS)), None);
}

fn point(target: f32) -> MotionRequest<'static> {
    MotionRequest {
        name: TEST_MOTION,
        target,
        source: CommandSource::Debug,
    }
}

fn plan(points: &'static [Waypoint], repeat: u32) -> PlanRequest {
    PlanRequest {
        plan: MotionPlan::new(TEST_MOTION, points).expect("valid points"),
        repeat,
        source: CommandSource::Pi,
    }
}

type End = (RunEnd, Result<(), &'static str>);

/// `poll`の報告から、終わった理由と`stop`の結果だけを取る。
fn end_at(runner: &mut Runner<'_>, now_ms: u64) -> Option<End> {
    runner
        .poll(now_ms)
        .map(|Ended { reason, stop, .. }| (reason, stop))
}

fn ended(reason: RunEnd) -> End {
    (reason, Ok(()))
}

/// `tick`を1回呼ぶ。失敗しないことを確かめ、出力したかを返す。
fn tick(runner: &mut Runner<'_>) -> bool {
    match drive_tick(runner) {
        DriveOutcome::Idle => false,
        DriveOutcome::Output(_) => true,
        DriveOutcome::Stopped { .. } => panic!("the test port never fails here"),
    }
}

/// 1点の指示を受けさせ、すぐに1回出力する。
fn admit_and_output(runner: &mut Runner<'_>, target: f32) {
    assert_eq!(runner.admit(&point(target)), Ok(()));
    assert!(tick(runner));
}

#[test]
fn a_plan_plays_every_point_and_repeat_then_stops_once() {
    let mut port = FakePort::new();
    let mut runner = ready(&mut port);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 2)), Ok(()));
    assert!(tick(&mut runner));
    for now in 1001..1080 {
        assert_eq!(runner.poll(now), None, "now={now}");
        assert!(tick(&mut runner));
    }
    assert_eq!(end_at(&mut runner, 1080), Some(ended(RunEnd::Completed)));
    assert_eq!(runner.poll(1081), None);
    assert_eq!(runner.time_stops(), 0);
    assert_eq!(port.targets, [10.0, 0.0, 10.0, 0.0]);
    assert_eq!(port.stops, 1);
}

/// main loopが遅れても、出力していない点は飛ばさない。残りは時間の上限が切る。
#[test]
fn a_late_loop_skips_no_point_and_the_limit_cuts_the_rest() {
    let mut port = FakePort::new();
    let mut runner = ready(&mut port);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 2)), Ok(()));
    assert!(tick(&mut runner));
    for now in [1090, 1091, 1099] {
        assert_eq!(runner.poll(now), None);
        assert!(tick(&mut runner));
    }
    assert_eq!(end_at(&mut runner, 1100), Some(ended(RunEnd::TimeLimit)));
    assert_eq!(runner.time_stops(), 1);
    assert!(!runner.is_latched());
    assert_eq!(port.targets, [10.0, 0.0]);
}

/// 端の点でも、その手前（2つの点の間）でも、切れた所から同じ列を始め直せる。
#[test]
fn a_plan_cut_near_its_far_end_can_start_again() {
    // 端の点は、最初の点から、`単一commandの最大変化量`（20）から行き過ぎ（5）を引いた分だけ離れている。
    static SWAY: [Waypoint; 5] = [
        at(0.0, 18),
        at(15.0, 18),
        at(0.0, 18),
        at(-15.0, 18),
        at(0.0, 18),
    ];
    for stopped_at in [-20.0, -15.0, -14.5] {
        let mut port = FakePort::new();
        port.stopped_at = Some(stopped_at);
        let mut runner = ready(&mut port);
        assert_eq!(runner.admit_plan(&plan(&SWAY, 1)), Ok(()));
        assert!(tick(&mut runner));
        for now in [1018, 1036, 1054] {
            assert_eq!(runner.poll(now), None);
            assert!(tick(&mut runner));
        }
        assert_eq!(end_at(&mut runner, 1100), Some(ended(RunEnd::TimeLimit)));
        rest(&mut runner, 1101);
        assert_eq!(runner.admit_plan(&plan(&SWAY, 1)), Ok(()));
        assert_eq!(port.last_position, stopped_at);
    }
}

/// 本物の`Limiter`で動かし、行き過ぎた所を含むどこで終わっても、同じ列を始め直せる。
#[test]
fn a_plan_can_start_again_wherever_it_normally_ends() {
    let mut furthest = 0.0_f32;
    for dwell_ms in (20..3000).step_by(20) {
        let points: &'static [Waypoint] = Box::leak(Box::new([at(0.0, 20), at(15.0, dwell_ms)]));
        let mut port = FakePort::new();
        port.simulate = true;
        let mut runner = runner_with(&mut port, 5000, TEST_REST_MS);
        rest(&mut runner, 700);
        assert_eq!(runner.admit_plan(&plan(points, 1)), Ok(()));
        let mut now = 1000;
        let end = loop {
            now += 20;
            if let Some(end) = end_at(&mut runner, now) {
                break end;
            }
            assert!(tick(&mut runner));
        };
        assert_eq!(end, ended(RunEnd::Completed));
        rest(&mut runner, now + 1);
        assert_eq!(
            runner.admit_plan(&plan(points, 1)),
            Ok(()),
            "dwell={dwell_ms}"
        );
        furthest = furthest.max(port.last_position);
    }
    assert!(furthest > 19.0, "no run ended past its target: {furthest}");
}

/// debugの1点で列の外へ動かすと、列は断られ続ける。debugの1点で内へ戻せば始められる。
#[test]
fn a_plan_refused_after_single_targets_starts_once_a_single_target_returns() {
    // 最初の点は0なので、30からは30離れる。
    static FROM_CENTRE: [Waypoint; 3] = [at(0.0, 18), at(10.0, 18), at(0.0, 18)];
    let mut port = FakePort::new();
    let mut runner = ready(&mut port);
    let mut now = 1000;
    for target in [20.0, 30.0] {
        admit_and_output(&mut runner, target);
        now += 100;
        assert_eq!(end_at(&mut runner, now), Some(ended(RunEnd::Completed)));
        rest(&mut runner, now + 1);
        now += 301;
    }
    for _ in 0..2 {
        assert_eq!(
            runner.admit_plan(&plan(&FROM_CENTRE, 1)),
            Err(Rejection::CommandDeltaTooLarge)
        );
        rest(&mut runner, now + 1);
        now += 301;
    }
    admit_and_output(&mut runner, 15.0);
    now += 100;
    assert_eq!(end_at(&mut runner, now), Some(ended(RunEnd::Completed)));
    rest(&mut runner, now + 1);
    assert_eq!(runner.admit_plan(&plan(&FROM_CENTRE, 1)), Ok(()));
}

/// 列は上限の前に終わるが、`poll`が上限の後に来た。
#[test]
fn a_finished_plan_seen_after_the_limit_is_counted_as_a_late_end() {
    static ALMOST: [Waypoint; 1] = [at(5.0, TEST_ON_MS - 1)];
    // 上限ちょうどまでは遅れでない。main loopが3秒止まれば、出力も3秒続く。
    for (ran_ms, late_ends) in [(99, 0), (100, 0), (101, 1), (3000, 1)] {
        let mut port = FakePort::new();
        let mut runner = ready(&mut port);
        assert_eq!(runner.admit_plan(&plan(&ALMOST, 1)), Ok(()));
        assert!(tick(&mut runner));
        assert_eq!(runner.poll(1090), None);
        assert_eq!(
            runner.poll(1000 + ran_ms),
            Some(Ended {
                reason: RunEnd::Completed,
                ran_ms,
                over_ms: ran_ms.saturating_sub(100),
                stop: Ok(()),
            })
        );
        assert_eq!(runner.time_stops(), 0);
        assert_eq!(runner.late_ends(), late_ends);
        assert_eq!(port.stops, 1);
    }
}

/// 一度も出力されなくても、時間の上限は動き始めから効く。終わったことにはしない。
#[test]
fn the_limit_ends_a_motion_that_never_reached_the_output() {
    for is_plan in [false, true] {
        for ticks in [false, true] {
            let mut port = slow_port();
            port.decimator = OutputDecimator::new(1000);
            let mut runner = ready(&mut port);
            if is_plan {
                assert_eq!(runner.admit_plan(&plan(&BRIEF, 1)), Ok(()));
            } else {
                assert_eq!(runner.admit(&point(5.0)), Ok(()));
            }
            // 上限の手前40 msを過ぎたら、出力の後の待ちが無いので、すぐ止める。
            for now in 1001..=1060 {
                assert_eq!(runner.poll(now), None);
                if ticks {
                    assert!(!tick(&mut runner));
                }
            }
            assert_eq!(end_at(&mut runner, 1061), Some(ended(RunEnd::TimeLimit)));
            assert_eq!(runner.time_stops(), 1);
            assert_eq!(port.outputs.len(), 0);
            assert_eq!(port.stops, 1);
        }
    }
}

#[test]
fn after_the_rest_the_next_motion_starts_without_a_reboot() {
    let mut port = FakePort::new();
    let mut runner = ready(&mut port);
    admit_and_output(&mut runner, 5.0);
    assert_eq!(end_at(&mut runner, 1100), Some(ended(RunEnd::Completed)));
    assert_eq!(runner.poll(1101), None);
    assert_eq!(runner.poll(1400), None);
    assert_eq!(runner.admit(&point(0.0)), Err(Rejection::Busy));
    assert!(matches!(drive_tick(&mut runner), DriveOutcome::Idle));
    assert_eq!(runner.poll(1401), None);
    assert_eq!(runner.admit(&point(0.0)), Ok(()));
    assert!(runner.is_running());
    assert_eq!(port.resumes, 1);
    assert_eq!(port.ticks, 1, "no tick while resting");
}

#[test]
fn a_command_while_running_is_busy_and_keeps_the_target() {
    let mut port = FakePort::new();
    let mut runner = ready(&mut port);
    assert_eq!(runner.admit(&point(5.0)), Ok(()));
    assert_eq!(runner.admit(&point(-5.0)), Err(Rejection::Busy));
    assert_eq!(
        runner.admit_plan(&plan(&THERE_AND_BACK, 1)),
        Err(Rejection::Busy)
    );
    assert_eq!(port.targets, [5.0]);
}

#[test]
fn a_failed_stop_is_retried_and_never_released() {
    let mut port = FakePort::new();
    port.fail_stops = 2;
    let mut runner = ready(&mut port);
    admit_and_output(&mut runner, 5.0);
    assert_eq!(
        runner.poll(1100),
        Some(Ended {
            reason: RunEnd::Completed,
            ran_ms: TEST_ON_MS.into(),
            over_ms: 0,
            stop: Err("stop failed")
        })
    );
    assert!(runner.stop_pending());
    assert_eq!(runner.stop(), Err("stop failed"));
    assert_eq!(runner.stop(), Ok(()));
    assert!(!runner.stop_pending());
    assert_eq!(runner.stop_failures(), 2);
    assert_eq!(runner.stop(), Ok(()));
    rest(&mut runner, 2000);
    assert_eq!(runner.admit(&point(5.0)), Err(Rejection::Busy));
    assert_eq!(port.stops, 3, "a confirmed stop is not repeated");
}

#[test]
fn a_tick_failure_is_never_released() {
    let mut port = FakePort::new();
    port.fail_ticks = true;
    let mut runner = ready(&mut port);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    assert!(matches!(
        drive_tick(&mut runner),
        DriveOutcome::Stopped { stop: Ok(()), .. }
    ));
    assert!(runner.is_latched());
    assert_eq!(runner.poll(1050), None, "the plan does not continue");
    rest(&mut runner, 2000);
    assert_eq!(runner.admit(&point(0.0)), Err(Rejection::Busy));
}

/// `drive_tick`を通さず、失敗の後に`stop`を呼ばなくても、時間の上限が止め、休みが過ぎても戻らない。
#[test]
fn a_tick_failure_without_drive_tick_is_never_released() {
    let mut port = FakePort::new();
    port.fail_ticks = true;
    let mut runner = ready(&mut port);
    assert_eq!(runner.admit(&point(5.0)), Ok(()));
    assert!(runner.tick().is_err());
    assert_eq!(end_at(&mut runner, 1100), Some(ended(RunEnd::TimeLimit)));
    assert!(runner.is_latched());
    rest(&mut runner, 2000);
    assert_eq!(runner.admit(&point(0.0)), Err(Rejection::Busy));
    assert_eq!((port.stops, port.resumes), (1, 0));
}

#[test]
fn a_link_loss_is_never_released_whether_running_or_resting() {
    for running in [true, false] {
        let mut port = FakePort::new();
        let mut runner = ready(&mut port);
        let mut watch = LinkWatch::new(Some(50));
        watch.note_rx(1000);
        if running {
            assert_eq!(runner.admit(&point(5.0)), Ok(()));
        }
        assert_eq!(
            fail_safe_on_loss(&mut watch, &mut runner, 1050),
            Some(Ok(()))
        );
        watch.note_rx(1060);
        rest(&mut runner, 2000);
        assert_eq!(runner.admit(&point(0.0)), Err(Rejection::Busy));
        assert_eq!(port.stops, 1);
    }
}

#[test]
fn a_new_session_stops_only_after_a_motion_and_never_shortens_the_rest() {
    let mut dispatch = MotionDispatch::new(MotionCatalog::new([TEST_MOTION]));

    // 一度も動いていなければ止めない。起動の休みも消えない。
    let mut port = FakePort::new();
    let mut runner = runner_with(&mut port, TEST_ON_MS, TEST_REST_MS);
    assert_eq!(runner.poll(700), None);
    let admitted = runner.has_admitted();
    assert!(stop_on_new_session(&mut dispatch, &mut runner, Some(1), admitted).is_none());
    assert_eq!(runner.poll(999), None);
    assert_eq!(runner.admit(&point(5.0)), Err(Rejection::Busy));
    assert_eq!(runner.poll(1000), None);
    assert_eq!(runner.admit(&point(5.0)), Ok(()));

    // 動いた後の置き換えは、戻さない停止である。
    let admitted = runner.has_admitted();
    assert_eq!(
        stop_on_new_session(&mut dispatch, &mut runner, Some(1), admitted),
        Some(Ok(()))
    );
    rest(&mut runner, 2000);
    assert_eq!(runner.admit(&point(5.0)), Err(Rejection::Busy));
}

#[test]
fn a_refused_command_starts_neither_a_run_nor_a_rest() {
    static TOO_LONG: [Waypoint; 1] = [at(5.0, TEST_ON_MS)];
    let mut port = FakePort::new();
    let mut runner = ready(&mut port);
    assert_eq!(
        runner.admit(&point(20.5)),
        Err(Rejection::CommandDeltaTooLarge)
    );
    assert_eq!(
        runner.admit(&point(f32::NAN)),
        Err(Rejection::NonFiniteTarget)
    );
    assert_eq!(
        runner.admit(&MotionRequest {
            name: "other",
            ..point(5.0)
        }),
        Err(Rejection::UnknownMotion)
    );
    assert_eq!(
        runner.admit_plan(&plan(&TOO_LONG, 1)),
        Err(Rejection::RunTooLong)
    );
    assert!(!runner.is_running());
    assert!(!runner.has_admitted());
    let counters = runner.counters();
    assert_eq!(counters.rejected_out_of_range, 2);
    assert_eq!(counters.rejected_invalid_payload, 2);
    assert_eq!(
        runner.admit(&point(5.0)),
        Ok(()),
        "the next one starts at once"
    );
}

#[test]
fn the_delta_is_measured_from_the_last_commanded_position() {
    let mut port = FakePort::new();
    let mut runner = ready(&mut port);
    admit_and_output(&mut runner, 20.0);
    assert_eq!(end_at(&mut runner, 1100), Some(ended(RunEnd::Completed)));
    rest(&mut runner, 1101);
    assert_eq!(
        runner.admit(&point(-1.0)),
        Err(Rejection::CommandDeltaTooLarge)
    );
    assert_eq!(runner.admit(&point(0.0)), Ok(()));
}

#[test]
fn a_point_refused_midway_stops_for_good() {
    let mut port = FakePort::new();
    port.refuse_target = Some(0.0);
    let mut runner = ready(&mut port);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    assert!(tick(&mut runner));
    assert_eq!(
        end_at(&mut runner, 1020),
        Some(ended(RunEnd::PointRejected(
            Rejection::TargetOutOfHardRange
        )))
    );
    assert!(runner.is_latched());
}

#[test]
fn a_failed_resume_is_never_released() {
    let mut port = FakePort::new();
    port.fail_resumes = 1;
    let mut runner = ready(&mut port);
    admit_and_output(&mut runner, 5.0);
    assert_eq!(end_at(&mut runner, 1100), Some(ended(RunEnd::Completed)));
    rest(&mut runner, 1101);
    assert_eq!(runner.admit(&point(0.0)), Err(Rejection::Busy));
    assert_eq!(runner.resume_failures(), 1);
    rest(&mut runner, 2000);
    assert_eq!(runner.admit(&point(0.0)), Err(Rejection::Busy));
    assert_eq!(port.resumes, 1);
}

#[test]
fn counters_never_go_back_across_motions() {
    let mut port = FakePort::new();
    let mut runner = ready(&mut port);
    let mut now = 1000;
    // 承認値（±30）とhard bound（±40）の間の目標は、clampされて1つ数える。
    for (count, target) in [(0, 15.0), (1, 35.0), (2, 35.0), (3, 35.0)] {
        admit_and_output(&mut runner, target);
        assert_eq!(runner.counters().clamped_position, count);
        now += 100;
        assert_eq!(end_at(&mut runner, now), Some(ended(RunEnd::Completed)));
        assert_eq!(runner.counters().clamped_position, count);
        rest(&mut runner, now + 1);
        now += 301;
    }
}

/// 間隔10（5 msごとの`tick`の2回に1回）、落ち着くまで40の口。
fn slow_port() -> FakePort {
    let mut port = FakePort::new();
    port.timing = OutputTiming {
        interval_ms: 10,
        settle_ms: 40,
    };
    port.decimator = OutputDecimator::new(2);
    port
}

/// `slow_port`の上限100に収まる列（5 + 5 + 3×10 + 40 = 80）。
static BRIEF: [Waypoint; 2] = [at(1.0, 5), at(0.0, 5)];

/// 受けた時刻1000から、`step(now)` msごとに`poll`と`tick`を呼ぶ。終わった時刻と理由、出力した時刻と目標を返す。
fn play_out(
    port: &mut FakePort,
    start: impl FnOnce(&mut Runner<'_>),
    step: impl Fn(u64) -> u64,
) -> (u64, End, Vec<(u64, f32)>) {
    let mut runner = ready(port);
    start(&mut runner);
    let mut now = 1000;
    let mut outputs = Vec::new();
    let end = loop {
        now += step(now);
        if let Some(end) = end_at(&mut runner, now) {
            break end;
        }
        if tick(&mut runner) {
            outputs.push(now);
        }
    };
    let outputs = outputs
        .into_iter()
        .zip(port.outputs.iter().map(|&(_, target)| target))
        .collect();
    (now, end, outputs)
}

fn start_brief(runner: &mut Runner<'_>) {
    assert_eq!(runner.admit_plan(&plan(&BRIEF, 1)), Ok(()));
}

/// 点の時間は最初の出力から数え、最後の出力から40 msたってから止める。
#[test]
fn a_motion_ends_only_after_its_last_output_has_settled() {
    let mut port = slow_port();
    let (ended_at, end, outputs) = play_out(&mut port, start_brief, |_| 5);
    assert_eq!(outputs, [(1010, 1.0), (1020, 0.0)]);
    assert_eq!((ended_at, end), (1060, ended(RunEnd::Completed)));

    // 1点の指示は、上限の手前40 msまで出力し続ける。
    let mut port = slow_port();
    let (ended_at, end, outputs) = play_out(
        &mut port,
        |runner| assert_eq!(runner.admit(&point(5.0)), Ok(())),
        |_| 5,
    );
    assert_eq!(outputs.last(), Some(&(1060, 5.0)));
    assert_eq!((ended_at, end), (1100, ended(RunEnd::Completed)));
}

/// main loopがいつ、どれだけ遅れても：全部の点を出力していなければ「終わり」と言わない。上限を過ぎた最初の`poll`までに止まる。
/// 出力の後40 msより早く止めるのは、上限に達したときだけである。
#[test]
fn a_stall_never_hides_a_missing_output_or_stretches_the_limit() {
    for stall_at in 1000..1100 {
        for stall_ms in [1, 7, 30, 60, 145, 3000] {
            let mut port = slow_port();
            let advance = |now| if now == stall_at { stall_ms } else { 1 };
            let (ended_at, (reason, stop), outputs) = play_out(&mut port, start_brief, advance);
            let case = format!("stall_at={stall_at} stall_ms={stall_ms}");
            assert_eq!(stop, Ok(()), "{case}");
            // 最初の点（1.0）より前に、最後の点（0.0）は出ない。
            let all_output = outputs.last().is_some_and(|&(_, target)| target < 0.5);
            assert_eq!(reason == RunEnd::Completed, all_output, "{case}");
            assert!(
                ended_at <= 1100 || ended_at == stall_at + stall_ms,
                "{case}"
            );
            if let Some((last, _)) = outputs.last() {
                assert!(ended_at >= last + 40, "{case}");
            }
        }
    }
}

/// 終わり待ちに入ったら、その動きでは止まるまで`tick`しない（間の空いた`tick`が、間隔の故障にならない）。
/// 次の動きは`resume`から始まる。
#[test]
fn no_tick_follows_once_a_motion_is_settling() {
    let mut port = slow_port();
    let ticks = Rc::clone(&port.tick_count);
    let mut runner = ready(&mut port);
    start_brief(&mut runner);
    let mut ticked_at = Vec::new();
    for now in 1001.. {
        if runner.poll(now).is_some() {
            break;
        }
        let before = ticks.get();
        tick(&mut runner);
        if ticks.get() > before {
            ticked_at.push(now);
        }
    }
    let first = ticked_at[0];
    let expected: Vec<u64> = (first..).take(ticked_at.len()).collect();
    assert_eq!(ticked_at, expected, "no gap between two ticks");
    rest(&mut runner, 1200);
    start_brief(&mut runner);
    assert_eq!(port.resumes, 1);
}

/// 通信断などの`stop`は、どの段階でも、すぐ止める。
#[test]
fn a_fail_safe_stop_is_immediate_in_every_stage() {
    // 出力の前、保持の間、終わり待ちの間。
    for (stop_at, outputs) in [(1001, 0), (1004, 1), (1030, 2)] {
        let mut port = slow_port();
        let mut runner = ready(&mut port);
        start_brief(&mut runner);
        for now in 1001..=stop_at {
            assert_eq!(runner.poll(now), None);
            tick(&mut runner);
        }
        assert_eq!(runner.stop(), Ok(()));
        assert!(runner.is_latched());
        assert_eq!(runner.poll(stop_at + 1), None);
        assert_eq!(
            (port.targets_output(), port.stops),
            (outputs, 1),
            "{stop_at}"
        );
    }
}

/// 終わり待ちの間に通信断か停止の失敗が来ても、待たずに止め、休みが過ぎても戻らない。
#[test]
fn a_fault_while_settling_stops_at_once_and_is_never_released() {
    for link_lost in [true, false] {
        let mut port = slow_port();
        port.fail_stops = u32::from(!link_lost);
        let mut runner = ready(&mut port);
        let mut watch = LinkWatch::new(Some(30));
        watch.note_rx(1000);
        start_brief(&mut runner);
        for now in 1001..=1029 {
            assert_eq!(runner.poll(now), None);
            tick(&mut runner);
        }
        assert_eq!(runner.poll(1030), None, "still settling");
        if link_lost {
            assert_eq!(
                fail_safe_on_loss(&mut watch, &mut runner, 1030),
                Some(Ok(()))
            );
        } else {
            assert_eq!(runner.stop(), Err("stop failed"));
            assert!(runner.stop_pending());
            assert_eq!(runner.stop(), Ok(()));
        }
        assert!(runner.is_latched());
        rest(&mut runner, 2000);
        assert_eq!(runner.admit(&point(0.0)), Err(Rejection::Busy));
    }
}

/// main loopが遅れて、上限の手前の区切り（1060）を飛び越えたら、次の点は出力せず、上限までに止まる。
#[test]
fn a_loop_that_jumps_past_the_cut_off_outputs_nothing_more() {
    // 最後の出力の時刻と、止まる時刻（出力の後40か、上限の早い方。もう過ぎていれば、すぐ）。
    for (last_output, resumes_at, ends_at) in [
        (None, 1070, 1070),
        (Some(1002), 1061, 1061),
        (Some(1050), 1070, 1090),
    ] {
        let mut port = slow_port();
        port.decimator = None;
        let mut runner = ready(&mut port);
        start_brief(&mut runner);
        if let Some(at) = last_output {
            assert_eq!(runner.poll(at), None);
            assert!(tick(&mut runner));
        }
        let mut now = resumes_at;
        let end = loop {
            if let Some(end) = end_at(&mut runner, now) {
                break end;
            }
            assert!(!tick(&mut runner), "now={now}");
            now += 1;
        };
        assert_eq!((now, end), (ends_at, ended(RunEnd::TimeLimit)));
        assert_eq!(port.outputs.len(), usize::from(last_output.is_some()));
    }
}

/// 点が替わった後、間引きで出力しない周が続いても、その点の時間は始まらない。
#[test]
fn a_point_does_not_start_until_it_is_output() {
    let mut port = slow_port();
    port.decimator = OutputDecimator::new(20);
    let mut runner = runner_with(&mut port, 1000, TEST_REST_MS);
    rest(&mut runner, 700);
    start_brief(&mut runner);
    let mut outputs = Vec::new();
    let mut now = 1000;
    let end = loop {
        now += 1;
        if let Some(end) = end_at(&mut runner, now) {
            break end;
        }
        if tick(&mut runner) {
            outputs.push(now);
        }
    };
    // 最初の点の時間（5）は1025に過ぎるが、次の点が出るのは1040である。そこから5で終わり、40待つ。
    assert_eq!(outputs, [1020, 1040]);
    assert_eq!((now, end), (1080, ended(RunEnd::Completed)));
    assert_eq!(port.targets, [1.0, 0.0]);
}

/// 上限が、出力を待つ分と終わりの待ち（2×10 + 40）以下なら、作れない。
#[test]
fn a_limit_too_short_to_output_cannot_be_built() {
    for (max_on_ms, is_ok) in [(40, false), (60, false), (61, true)] {
        let mut port = slow_port();
        let run = RunLimits::new(max_on_ms, TEST_REST_MS).expect("test run limits");
        assert_eq!(ServoRunner::new(&mut port, run).is_ok(), is_ok);
    }
}
