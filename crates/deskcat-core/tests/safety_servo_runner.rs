//! `ServoRunner`（動かす・休ませる・止める判断）と、それを進める`ServoControl`の振る舞い。出力の口は偽物で、中身は本物の`Limiter`である。
//!
//! 値はこのtestだけの入力であり、`servo-safety-limits.md`の値ではない。正本へ写さない。

use std::cell::{Cell, RefCell, RefMut};
use std::rc::Rc;

use deskcat_core::protocol::{PiSession, ServoFault};
use deskcat_core::safety::{
    AdmittedTarget, Applied, Cap, CommandSource, ControlPeriod, Drive, DriveOutcome, Ended,
    HeldEvent, HoldLimits, Limiter, LimiterCounters, LinkWatch, MotionCatalog, MotionDispatch,
    MotionPlan, MotionRequest, MotionSink, OutputDecimator, OutputTiming, PiReceive, PlanRequest,
    PositionRange, Rejection, RunEnd, RunLimits, ServoCommand, ServoControl, ServoLimits,
    ServoMailbox, ServoPort, ServoReport, ServoRunner, ServoSession, SessionChange, ShareMailbox,
    Ticket, Touch, Waypoint, drive_tick, fail_safe_on_loss, stop_on_new_session, wait_for,
};

const TEST_MOTION: &str = "test-motion";
/// **test用の値。**
const TEST_ON_MS: u32 = 100;
/// **test用の値。**
const TEST_REST_MS: u32 = 300;
/// **test用の値。**読みの間隔は、それを見るtestだけが短くする（[`GAP_HOLD`]）。
const TEST_HOLD: HoldLimits = HoldLimits {
    clear_ms: 50,
    max_read_gap_ms: u32::MAX,
    max_hold_ms: 500,
};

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
        let mut scratch = limiter_at(self.last_position);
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
    ServoRunner::new(port, run, TEST_HOLD)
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
    assert_eq!(runner.poll_now(from, Touch::Clear), None);
    assert_eq!(
        runner.poll_now(from + u64::from(TEST_REST_MS), Touch::Clear),
        None
    );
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
    end_with(runner, now_ms, Touch::Clear)
}

/// 接触を`now_ms`に読んだとして`poll`する。
trait PollNow {
    fn poll_now(&mut self, now_ms: u64, touch: Touch) -> Option<Ended<&'static str>>;
}

impl PollNow for Runner<'_> {
    fn poll_now(&mut self, now_ms: u64, touch: Touch) -> Option<Ended<&'static str>> {
        self.poll(now_ms, touch, now_ms)
    }
}

fn end_with(runner: &mut Runner<'_>, now_ms: u64, touch: Touch) -> Option<End> {
    runner
        .poll_now(now_ms, touch)
        .map(|Ended { reason, stop, .. }| (reason, stop))
}

fn ended(reason: RunEnd) -> End {
    (reason, Ok(()))
}

/// 別のsessionを置き換えた確立。firmwareのmain loopと首のthreadが分けて行うことを、続けて行う。
fn new_session(
    dispatch: &mut MotionDispatch,
    runner: &mut Runner<'_>,
    has_started: bool,
) -> Option<Result<(), &'static str>> {
    dispatch.on_new_session();
    stop_on_new_session(runner, true, has_started)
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
        assert_eq!(runner.poll_now(now, Touch::Clear), None, "now={now}");
        assert!(tick(&mut runner));
    }
    assert_eq!(end_at(&mut runner, 1080), Some(ended(RunEnd::Completed)));
    assert_eq!(runner.poll_now(1081, Touch::Clear), None);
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
        assert_eq!(runner.poll_now(now, Touch::Clear), None);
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
            assert_eq!(runner.poll_now(now, Touch::Clear), None);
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
        assert_eq!(runner.poll_now(1090, Touch::Clear), None);
        assert_eq!(
            runner.poll_now(1000 + ran_ms, Touch::Clear),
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
                assert_eq!(runner.poll_now(now, Touch::Clear), None);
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
    assert_eq!(runner.poll_now(1101, Touch::Clear), None);
    assert_eq!(runner.poll_now(1400, Touch::Clear), None);
    assert_eq!(runner.admit(&point(0.0)), Err(Rejection::Busy));
    assert!(matches!(drive_tick(&mut runner), DriveOutcome::Idle));
    assert_eq!(runner.poll_now(1401, Touch::Clear), None);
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
        runner.poll_now(1100, Touch::Clear),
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
    assert_eq!(
        runner.poll_now(1050, Touch::Clear),
        None,
        "the plan does not continue"
    );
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
    assert_eq!(runner.poll_now(700, Touch::Clear), None);
    let started = runner.has_started();
    assert!(new_session(&mut dispatch, &mut runner, started).is_none());
    assert_eq!(runner.poll_now(999, Touch::Clear), None);
    assert_eq!(runner.admit(&point(5.0)), Err(Rejection::Busy));
    assert_eq!(runner.poll_now(1000, Touch::Clear), None);
    assert_eq!(runner.admit(&point(5.0)), Ok(()));

    // 動いた後の置き換えは、戻さない停止である。
    let started = runner.has_started();
    assert_eq!(
        new_session(&mut dispatch, &mut runner, started),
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
    assert!(!runner.has_started());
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
        if runner.poll_now(now, Touch::Clear).is_some() {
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
            assert_eq!(runner.poll_now(now, Touch::Clear), None);
            tick(&mut runner);
        }
        assert_eq!(runner.stop(), Ok(()));
        assert!(runner.is_latched());
        assert_eq!(runner.poll_now(stop_at + 1, Touch::Clear), None);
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
            assert_eq!(runner.poll_now(now, Touch::Clear), None);
            tick(&mut runner);
        }
        assert_eq!(runner.poll_now(1030, Touch::Clear), None, "still settling");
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
            assert_eq!(runner.poll_now(at, Touch::Clear), None);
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
        assert_eq!(ServoRunner::new(&mut port, run, TEST_HOLD).is_ok(), is_ok);
    }
}

/// 時刻1000で休みは済んでいるが、画面に触れているrunner。
fn touched(port: &mut FakePort) -> Runner<'_> {
    let mut runner = ready(port);
    assert_eq!(runner.poll_now(1000, Touch::Touched), None);
    runner
}

#[test]
fn a_plan_received_while_touched_starts_after_the_touch_stays_clear() {
    let mut port = FakePort::new();
    let mut runner = touched(&mut port);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    // 離れてすぐ触れ直すと、数え直す。
    for (now, touch) in [
        (1010, Touch::Clear),
        (1059, Touch::Clear),
        (1060, Touch::Touched),
        (1070, Touch::Clear),
        (1119, Touch::Clear),
    ] {
        assert_eq!(runner.poll_now(now, touch), None);
        assert!(!runner.is_running(), "now={now}");
    }
    assert_eq!(runner.poll_now(1120, Touch::Clear), None);
    assert!(runner.is_running());
    assert!(tick(&mut runner));
    assert_eq!(runner.poll_now(1140, Touch::Clear), None);
    assert!(tick(&mut runner));
    // 時間は、受けた時でなく、動き始めから数える。
    assert_eq!(runner.poll_now(1159, Touch::Clear), None);
    assert_eq!(
        end_with(&mut runner, 1160, Touch::Clear),
        Some(ended(RunEnd::Completed))
    );
    assert_eq!(port.targets, [10.0, 0.0]);
}

#[test]
fn only_one_plan_waits_and_a_single_target_never_waits() {
    let mut port = FakePort::new();
    let mut runner = touched(&mut port);
    assert_eq!(runner.admit(&point(5.0)), Err(Rejection::Busy));
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    assert_eq!(
        runner.admit_plan(&plan(&THERE_AND_BACK, 1)),
        Err(Rejection::Busy)
    );
    assert_eq!(runner.admit(&point(5.0)), Err(Rejection::Busy));
    assert_eq!(runner.touch_refusals(), 3);
    assert_eq!(runner.poll_now(1499, Touch::Touched), None);
    assert!(runner.is_holding());
    assert!(!runner.is_running());
    assert_eq!(port.targets, Vec::<f32>::new());
}

#[test]
fn a_plan_outside_the_limits_is_refused_before_it_waits() {
    static TOO_FAR: [Waypoint; 1] = [at(25.0, 20)];
    let mut port = FakePort::new();
    let mut runner = touched(&mut port);
    assert_eq!(
        runner.admit_plan(&plan(&TOO_FAR, 1)),
        Err(Rejection::CommandDeltaTooLarge)
    );
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
}

#[test]
fn a_touch_stops_the_motion_and_the_rest_follows() {
    let mut port = FakePort::new();
    let mut runner = ready(&mut port);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    assert_eq!(
        end_with(&mut runner, 1010, Touch::Touched),
        Some(ended(RunEnd::Touched))
    );
    assert!(!runner.is_latched());
    rest(&mut runner, 1011);
    assert!(!runner.is_running(), "the stopped plan does not continue");
    // 休みの後は次を受ける。debugの1点の指示も、触れたら止める。
    assert_eq!(runner.admit(&point(5.0)), Ok(()));
    assert_eq!(
        end_with(&mut runner, 1320, Touch::Touched),
        Some(ended(RunEnd::Touched))
    );
    assert_eq!(runner.time_stops(), 0);
    assert_eq!(port.stops, 2);
}

/// 通信断は、まだ動いていない預かりも捨て、戻さない。
#[test]
fn a_held_plan_is_dropped_when_the_link_is_lost() {
    let mut port = FakePort::new();
    let mut runner = touched(&mut port);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    let mut watch = LinkWatch::new(Some(50));
    watch.note_rx(1000);
    assert_eq!(
        fail_safe_on_loss(&mut watch, &mut runner, 1050),
        Some(Ok(()))
    );
    rest(&mut runner, 1100);
    assert!(!runner.is_running());
    assert!(runner.is_latched());
    assert_eq!(port.targets, Vec::<f32>::new());
}

/// 動く前にsessionが替わると、預かりだけを捨て、新しいsessionの動きは受ける。
#[test]
fn a_new_session_before_any_motion_drops_the_held_plan_and_accepts_the_next() {
    let mut port = FakePort::new();
    let mut runner = touched(&mut port);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    let mut dispatch = MotionDispatch::new(MotionCatalog::new([TEST_MOTION]));
    assert!(runner.is_holding());
    let started = runner.has_started();
    assert!(!started, "a held plan has not started");
    assert!(new_session(&mut dispatch, &mut runner, started).is_none());
    assert!(!runner.is_holding());
    rest(&mut runner, 1100);
    assert!(!runner.is_running(), "the old session's plan is gone");
    assert!(!runner.is_latched());
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    assert!(runner.is_running());
    assert_eq!(port.targets, [10.0]);
    assert_eq!(port.stops, 0);
}

/// 一度動いた後にsessionが替わると、預かりを捨て、止まったままにする。
#[test]
fn a_new_session_after_a_motion_drops_the_held_plan_and_latches() {
    let mut port = FakePort::new();
    let mut runner = ready(&mut port);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    assert_eq!(
        end_with(&mut runner, 1010, Touch::Touched),
        Some(ended(RunEnd::Touched))
    );
    assert_eq!(runner.poll_now(1011, Touch::Touched), None);
    assert_eq!(runner.poll_now(1311, Touch::Touched), None);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    let mut dispatch = MotionDispatch::new(MotionCatalog::new([TEST_MOTION]));
    let started = runner.has_started();
    assert_eq!(
        new_session(&mut dispatch, &mut runner, started),
        Some(Ok(()))
    );
    rest(&mut runner, 2000);
    assert!(!runner.is_running());
    assert_eq!(
        runner.admit_plan(&plan(&THERE_AND_BACK, 1)),
        Err(Rejection::Busy)
    );
    assert_eq!(port.targets, [10.0]);
}

#[test]
fn a_held_plan_that_cannot_resume_latches() {
    let mut port = FakePort::new();
    port.fail_resumes = 1;
    let mut runner = ready(&mut port);
    assert_eq!(runner.admit(&point(5.0)), Ok(()));
    assert_eq!(
        end_with(&mut runner, 1010, Touch::Touched),
        Some(ended(RunEnd::Touched))
    );
    assert_eq!(runner.poll_now(1011, Touch::Touched), None);
    assert_eq!(runner.poll_now(1311, Touch::Touched), None);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    assert_eq!(runner.poll_now(1312, Touch::Clear), None);
    assert_eq!(
        end_with(&mut runner, 1362, Touch::Clear),
        Some(ended(RunEnd::PointRejected(Rejection::Busy)))
    );
    assert!(runner.is_latched());
}

/// 触れたか分からなくなったら、触れたときと別の理由で、同じように止める。
#[test]
fn losing_the_touch_reading_stops_the_motion_for_its_own_reason() {
    let mut port = FakePort::new();
    let mut runner = ready(&mut port);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    assert_eq!(
        end_with(&mut runner, 1010, Touch::Unknown),
        Some(ended(RunEnd::TouchUnknown))
    );
    assert_eq!(runner.touch_lost_stops(), 1);
    assert!(!runner.is_latched());
    // 分からない間は、次の列を始めない。
    assert_eq!(runner.poll_now(1011, Touch::Unknown), None);
    assert_eq!(runner.poll_now(1311, Touch::Unknown), None);
    assert_eq!(
        runner.admit_plan(&plan(&THERE_AND_BACK, 1)),
        Err(Rejection::TouchUnavailable)
    );
    assert!(!runner.is_holding());
    assert_eq!(runner.touch_unknown_refusals(), 1);
    assert_eq!(runner.touch_refusals(), 0);
}

/// 期限は預かった時から、触れている間も進む。捨てた後の新しい列は、普通に受ける。
#[test]
fn a_held_plan_expires_even_while_touched() {
    // 期限（1500）に、触れていない状態が続いていても、触れたままでも捨てる。
    for touch in [Touch::Touched, Touch::Clear] {
        let mut port = FakePort::new();
        let mut runner = touched(&mut port);
        assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
        assert_eq!(runner.poll_now(1449, Touch::Touched), None);
        assert_eq!(runner.poll_now(1451, touch), None);
        assert_eq!(runner.poll_now(1499, touch), None);
        assert!(runner.is_holding());
        assert_eq!(runner.poll_now(1501, touch), None);
        assert!(!runner.is_holding() && !runner.is_running());
        assert_eq!(runner.held_discards(), 1);

        assert_eq!(runner.poll_now(1502, Touch::Clear), None);
        assert_eq!(runner.poll_now(1552, Touch::Clear), None);
        assert!(!runner.is_running(), "the old plan is gone");
        assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
        assert!(runner.is_running());
        assert_eq!(port.targets, [10.0]);
    }
}

/// 期限と「触れていない状態が続いた」が同じ周に重なったら、始めずに捨てる。1つ前の周なら始める。
#[test]
fn the_deadline_wins_when_it_meets_the_clear_time() {
    for (clear_from, now, starts) in [(1449, 1499, true), (1450, 1500, false)] {
        let mut port = FakePort::new();
        let mut runner = touched(&mut port);
        assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
        assert_eq!(runner.poll_now(clear_from, Touch::Clear), None);
        assert!(runner.is_holding());
        assert_eq!(runner.poll_now(now, Touch::Clear), None);
        assert!(!runner.is_holding());
        assert_eq!(runner.is_running(), starts, "now={now}");
        assert_eq!(runner.held_discards(), u32::from(!starts));
    }
}

/// 触れたか分からなくなったら、預かりを捨てる。読めるようになっても、前の列では動かない。
#[test]
fn a_held_plan_is_dropped_when_the_touch_cannot_be_read() {
    let mut port = FakePort::new();
    let mut runner = touched(&mut port);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    assert_eq!(runner.poll_now(1010, Touch::Unknown), None);
    assert!(!runner.is_holding());
    assert_eq!(runner.held_discards(), 1);
    assert_eq!(runner.admit(&point(5.0)), Err(Rejection::TouchUnavailable));
    assert_eq!(runner.poll_now(1020, Touch::Clear), None);
    assert_eq!(runner.poll_now(1070, Touch::Clear), None);
    assert!(!runner.is_running());
    assert_eq!(port.targets, Vec::<f32>::new());
}

/// `slow_port`で`start`の動きを始め、`touch_at`の1回だけ触れる。止まった時刻と理由、出力した時刻を返す。
fn touch_once(
    port: &mut FakePort,
    start: impl FnOnce(&mut Runner<'_>),
    touch_at: u64,
    touch: Touch,
) -> (u64, End, Vec<u64>) {
    let mut runner = ready(port);
    start(&mut runner);
    let mut outputs = Vec::new();
    for now in 1001..2000 {
        let seen = if now == touch_at { touch } else { Touch::Clear };
        if let Some(end) = end_with(&mut runner, now, seen) {
            assert!(!runner.is_latched());
            return (now, end, outputs);
        }
        if tick(&mut runner) {
            outputs.push(now);
        }
    }
    panic!("the motion never ended");
}

/// 触れたら、どの段階でも新しい位置を出さず、最後の出力から40 msで止める。すぐ手が離れても戻らない。
#[test]
fn a_touch_stops_the_output_and_ends_after_it_settles() {
    // 出力の前、保持の間、終わり待ちの間（終わり方は変えない）。
    for (touch_at, ended_at, reason, outputs) in [
        (1001, 1001, RunEnd::Touched, 0),
        (1003, 1042, RunEnd::Touched, 1),
        (1015, 1052, RunEnd::Completed, 6),
    ] {
        let mut port = slow_port();
        let (at, end, seen) = touch_once(&mut port, start_brief, touch_at, Touch::Touched);
        assert_eq!((at, end), (ended_at, ended(reason)), "touch_at={touch_at}");
        assert_eq!(seen.len(), outputs, "touch_at={touch_at}");
        assert_eq!(port.stops, 1);
    }
    let mut port = slow_port();
    let (at, end, _) = touch_once(&mut port, start_brief, 1003, Touch::Unknown);
    assert_eq!((at, end), (1042, ended(RunEnd::TouchUnknown)));
}

/// 触れた後の待ちは、時間の上限を延ばさない。
#[test]
fn waiting_after_a_touch_never_passes_the_time_limit() {
    let single = |runner: &mut Runner<'_>| assert_eq!(runner.admit(&point(5.0)), Ok(()));
    // 上限（1100）の40 ms手前の最後の出力の直後に触れると、ちょうど上限で止まる。
    let mut port = slow_port();
    let (at, end, outputs) = touch_once(&mut port, single, 1061, Touch::Touched);
    assert_eq!(outputs.last(), Some(&1060));
    assert_eq!((at, end), (1100, ended(RunEnd::Touched)));

    // 待つ間にmain loopが遅れて上限を過ぎたら、次の`poll`で止める。
    let mut port = slow_port();
    let mut runner = ready(&mut port);
    single(&mut runner);
    for now in 1001..1055 {
        assert_eq!(runner.poll_now(now, Touch::Clear), None);
        tick(&mut runner);
    }
    assert_eq!(runner.poll_now(1055, Touch::Touched), None);
    let end = runner.poll_now(1150, Touch::Clear).expect("past the limit");
    assert_eq!((end.reason, end.over_ms), (RunEnd::Touched, 50));
    assert_eq!((runner.late_ends(), runner.time_stops()), (1, 0));
}

/// 触れた後の待ちの間に通信が切れたら、待たずに止め、戻さない。
#[test]
fn a_link_loss_while_waiting_after_a_touch_stops_at_once() {
    let mut port = slow_port();
    let mut runner = ready(&mut port);
    let mut watch = LinkWatch::new(Some(10));
    start_brief(&mut runner);
    for now in 1001..1003 {
        assert_eq!(runner.poll_now(now, Touch::Clear), None);
        tick(&mut runner);
    }
    assert_eq!(runner.poll_now(1003, Touch::Touched), None);
    assert!(runner.is_running(), "it waits for the output to settle");
    watch.note_rx(1003);
    assert_eq!(
        fail_safe_on_loss(&mut watch, &mut runner, 1013),
        Some(Ok(()))
    );
    assert!(!runner.is_running() && runner.is_latched());
    rest(&mut runner, 1014);
    assert!(!runner.is_running());
    assert_eq!(port.stops, 1);
}

#[test]
fn a_touch_is_known_only_while_the_detector_works() {
    for (enabled, last_read_answered, may_be_touching, expected) in [
        (true, true, false, Touch::Clear),
        (true, true, true, Touch::Touched),
        (true, false, false, Touch::Unknown),
        (true, false, true, Touch::Unknown),
        (false, true, false, Touch::Unknown),
        (false, true, true, Touch::Unknown),
        (false, false, false, Touch::Unknown),
        (false, false, true, Touch::Unknown),
    ] {
        assert_eq!(
            Touch::from_detection(enabled, last_read_answered, may_be_touching),
            expected
        );
    }
}

/// **test用の値。**
const GAP_HOLD: HoldLimits = HoldLimits {
    clear_ms: 50,
    max_read_gap_ms: 20,
    max_hold_ms: 5000,
};

/// 休みが済み、1000から1100まで10 msごとに触れていないと読んだrunner。
fn long_clear(port: &mut FakePort) -> Runner<'_> {
    let run = RunLimits::new(TEST_ON_MS, TEST_REST_MS).expect("test run limits");
    let mut runner = ServoRunner::new(port, run, GAP_HOLD)
        .ok()
        .expect("the limit is long enough to output");
    assert_eq!(runner.poll_now(700, Touch::Clear), None);
    for now in (1000..=1100).step_by(10) {
        assert_eq!(runner.poll_now(now, Touch::Clear), None);
    }
    runner
}

/// 10 msごとに触れていないと読み、始まった時刻を返す。
fn started_at(runner: &mut Runner<'_>, from: u64) -> u64 {
    for now in (from..from + 1000).step_by(10) {
        assert_eq!(runner.poll_now(now, Touch::Clear), None);
        if runner.is_running() {
            return now;
        }
    }
    panic!("the plan never started");
}

/// 長く触れていなかった後でも、読みが長く途切れたら、そこから数え直す。
#[test]
fn a_long_gap_between_reads_restarts_the_clear_time() {
    let mut port = FakePort::new();
    let mut runner = long_clear(&mut port);
    // 1.5秒止まった間に、触れて離れたかもしれない。
    assert_eq!(runner.poll_now(2600, Touch::Clear), None);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    assert!(runner.is_holding() && !runner.is_running());
    assert_eq!(started_at(&mut runner, 2610), 2650);
}

#[test]
fn a_gap_while_waiting_restarts_the_clear_time() {
    let mut port = FakePort::new();
    let mut runner = long_clear(&mut port);
    assert_eq!(runner.poll_now(1110, Touch::Touched), None);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    assert_eq!(runner.poll_now(1120, Touch::Clear), None);
    assert_eq!(runner.poll_now(1130, Touch::Clear), None);
    assert_eq!(runner.poll_now(1151, Touch::Clear), None);
    assert_eq!(started_at(&mut runner, 1161), 1201);
}

/// 上限ちょうどの間隔と、同じ読みを何度も渡した周は、途切れに数えない。
#[test]
fn a_gap_at_the_limit_or_a_repeated_read_keeps_the_clear_time() {
    let mut port = FakePort::new();
    let mut runner = long_clear(&mut port);
    assert_eq!(runner.poll_now(1110, Touch::Touched), None);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
    for (now, read_at) in [(1120, 1120), (1130, 1120), (1140, 1140), (1160, 1160)] {
        assert_eq!(runner.poll(now, Touch::Clear, read_at), None);
    }
    assert!(runner.is_holding());
    assert_eq!(runner.poll_now(1170, Touch::Clear), None);
    assert!(runner.is_running());
}

/// 続いた後でも、最後の読みが上限より古ければ始めない。
#[test]
fn an_old_read_does_not_start_a_plan() {
    for (now, starts) in [(1120, true), (1121, false)] {
        let mut port = FakePort::new();
        let mut runner = long_clear(&mut port);
        assert_eq!(runner.poll(now, Touch::Clear, 1100), None);
        assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
        assert_eq!(runner.is_running(), starts, "now={now}");
        assert_eq!(runner.is_holding(), !starts, "now={now}");
    }
}

/// 上限までに終われば知らせず、上限を超えていれば、終わった理由の種類によらず知らせる。debugの1点の指示も同じである。
/// `poll`が`Some`を返したときには、`stop`を呼び終えている（知らせを送るのは、その後である）。
#[test]
fn every_end_past_the_limit_is_reported_after_the_stop() {
    static ONE: [Waypoint; 1] = [at(5.0, 30)];
    for is_plan in [true, false] {
        for (touch, reason) in [
            (Touch::Clear, RunEnd::Completed),
            (Touch::Touched, RunEnd::Touched),
            (Touch::Unknown, RunEnd::TouchUnknown),
        ] {
            for (ran_ms, is_reported) in [(100, false), (101, true), (3000, true)] {
                let case = format!("is_plan={is_plan} {reason:?} ran_ms={ran_ms}");
                let mut port = slow_port();
                let mut runner = ready(&mut port);
                if is_plan {
                    assert_eq!(runner.admit_plan(&plan(&ONE, 1)), Ok(()));
                } else {
                    assert_eq!(runner.admit(&point(5.0)), Ok(()));
                }
                for now in 1001..1015 {
                    assert_eq!(runner.poll_now(now, Touch::Clear), None);
                    tick(&mut runner);
                }
                assert_eq!(runner.poll_now(1015, touch), None);
                // ここでmain loopが止まり、上限かその後に気づく。
                let end = runner
                    .poll_now(1000 + ran_ms, touch)
                    .expect("the limit has come");
                assert_eq!((end.reason, end.ran_ms), (reason, ran_ms), "{case}");
                let fault = is_reported.then(ServoFault::time_limit);
                assert_eq!(end.fault(), fault, "{case}");
                assert_eq!(port.stops, 1, "{case}");
            }
        }
    }
}

/// 上限で打ち切ったときは、超えた分が無くても、止める処理が失敗していても知らせる。
#[test]
fn a_run_cut_at_the_limit_is_reported_even_if_the_stop_failed() {
    for fail_stops in [0, 1] {
        let mut port = slow_port();
        port.fail_stops = fail_stops;
        let mut runner = ready(&mut port);
        // 一度も出力されないまま、上限が来る。
        assert_eq!(runner.admit_plan(&plan(&BRIEF, 1)), Ok(()));
        let end = runner.poll_now(1061, Touch::Clear).expect("cut");
        assert_eq!((end.reason, end.over_ms), (RunEnd::TimeLimit, 0));
        assert_eq!(end.stop.is_err(), fail_stops > 0);
        assert_eq!(end.fault(), Some(ServoFault::time_limit()));
        assert_eq!(port.stops, 1);
    }
}

/// 動いている間に読みが古くなったら、触れたか分からないとして止める。上限ちょうどの古さでは止めない。
#[test]
fn an_old_read_stops_a_running_motion() {
    let mut port = FakePort::new();
    let mut runner = long_clear(&mut port);
    assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 2)), Ok(()));
    assert!(tick(&mut runner));
    assert_eq!(runner.poll(1120, Touch::Clear, 1100), None);
    let end = runner.poll(1121, Touch::Clear, 1100).expect("it must stop");
    assert_eq!((end.reason, end.stop), (RunEnd::TouchUnknown, Ok(())));
    assert_eq!(runner.touch_lost_stops(), 1);
    assert!(!runner.is_latched());
}

/// `ServoControl`のtestの、受信の途切れの時間。**test用の値。**
const TEST_LINK_MS: u32 = 400;

/// 首のthreadとmain loopの間の置き場。`is_borrowed`の間は、main loopが借りたままとする。
struct TestMailbox {
    mailbox: RefCell<ServoMailbox>,
    is_borrowed: Cell<bool>,
}

impl ShareMailbox for TestMailbox {
    fn try_with<R>(&self, access: impl FnOnce(&mut ServoMailbox) -> R) -> Option<R> {
        (!self.is_borrowed.get()).then(|| access(&mut self.mailbox.borrow_mut()))
    }
}

struct Task<'a> {
    control: ServoControl<&'a mut FakePort>,
    shared: TestMailbox,
}

type TaskReport = ServoReport<&'static str, &'static str, &'static str>;

impl<'a> Task<'a> {
    fn new(runner: Runner<'a>) -> Self {
        Self {
            control: ServoControl::new(runner, LinkWatch::new(Some(TEST_LINK_MS))),
            shared: TestMailbox {
                mailbox: RefCell::default(),
                is_borrowed: Cell::new(false),
            },
        }
    }

    /// 休みが済み、1100まで触れていないと読んだ。読みの間隔の上限は20 ms。
    fn ready(port: &'a mut FakePort) -> Self {
        let mut task = Self::new(long_clear(port));
        task.main().begin_session(false);
        task.main().note_touch(Touch::Clear, 1100);
        assert!(!task.cycle(1100).has_news());
        assert!(task.main().is_session_done());
        task
    }

    /// main loopが借りる。
    fn main(&self) -> RefMut<'_, ServoMailbox> {
        self.shared.mailbox.borrow_mut()
    }

    fn cycle(&mut self, now_ms: u64) -> TaskReport {
        self.control.cycle(&self.shared, || now_ms, true)
    }

    fn post(&self) -> Ticket {
        self.main()
            .post(ServoCommand::Plan(plan(&THERE_AND_BACK, 2)))
            .expect("the servo is not running")
    }

    /// 指令を渡し、次の周の答えを返す。
    fn request(&mut self, now_ms: u64) -> Option<Result<(), Rejection>> {
        let ticket = self.post();
        assert!(!self.cycle(now_ms).has_news());
        self.main().take_reply(ticket)
    }
}

/// main loopが止まっても、置き場を借りたまま止まっても、首の側だけで止まり、その後は出力しない。
#[test]
fn a_frozen_main_loop_stops_the_motion() {
    for is_borrowed in [false, true] {
        let mut port = FakePort::new();
        let mut task = Task::ready(&mut port);
        assert_eq!(task.request(1100), Some(Ok(())));
        task.shared.is_borrowed.set(is_borrowed);
        assert!(!task.cycle(1110).has_news());
        assert!(!task.cycle(1120).has_news());
        let ended = task.cycle(1130).ended.expect("it must stop");
        assert_eq!((ended.reason, ended.stop), (RunEnd::TouchUnknown, Ok(())));
        for now in (1140..3000).step_by(10) {
            assert!(!task.cycle(now).has_news(), "now={now}");
        }
        assert_eq!((port.stops, port.ticks), (1, 2));
    }
}

/// main loopが、最後に「触れていない」と読んだまま止まったら、預かった列も、その後に届いた列も始めず、期限で捨てる。
#[test]
fn a_frozen_main_loop_never_starts_a_motion() {
    // 離れてから、始めるのに要る時間が続く前に止まった。
    for is_borrowed in [false, true] {
        let mut port = FakePort::new();
        let mut task = Task::ready(&mut port);
        task.main().note_touch(Touch::Touched, 1100);
        assert_eq!(task.request(1100), Some(Ok(())));
        for now in (1110..1160).step_by(10) {
            task.main().note_touch(Touch::Clear, now);
            assert!(!task.cycle(now).has_news(), "now={now}");
        }
        task.shared.is_borrowed.set(is_borrowed);
        assert_never_starts(task, 1160);
        assert_eq!(port.ticks, 0);
    }

    // 触れていない状態は続いたが、列が届いたときには、最後の読みが古い。
    let mut port = FakePort::new();
    let mut task = Task::ready(&mut port);
    assert_eq!(task.request(1121), Some(Ok(())));
    assert_never_starts(task, 1130);
    assert_eq!(port.ticks, 0);
}

/// 新しい読みが無いまま、預かった列が期限で捨てられるまで進める。
fn assert_never_starts(mut task: Task<'_>, from_ms: u64) {
    let seen: Vec<HeldEvent> = (from_ms..7000)
        .step_by(10)
        .filter_map(|now| task.cycle(now).held)
        .collect();
    assert_eq!(seen, [HeldEvent::Expired]);
}

/// debugの1点の指示も、届いたときに最後の読みが古ければ断る。上限ちょうどの古さなら受ける。
#[test]
fn a_single_target_is_refused_when_the_last_read_is_old() {
    for (now, expected) in [(1120, Ok(())), (1121, Err(Rejection::Busy))] {
        let mut port = FakePort::new();
        let mut task = Task::ready(&mut port);
        let ticket = task
            .main()
            .post(ServoCommand::Single {
                name: TEST_MOTION,
                target: 5.0,
            })
            .expect("the servo is not running");
        assert!(!task.cycle(now).has_news());
        assert_eq!(task.main().take_reply(ticket), Some(expected), "now={now}");
        assert_eq!(
            task.main().status().touch_refusals,
            u32::from(expected.is_err())
        );
    }
}

/// 列の拒否とclampの累計が、main loopの読む`status`まで届き、動きが終わっても残る。
#[test]
fn plan_refusals_and_clamps_reach_the_main_loop() {
    static OUT_OF_HARD: [Waypoint; 1] = [at(41.0, 20)];
    // 2点目は、承認値（±30）とhard bound（±40）の間なので、clampされる。
    static PAST_APPROVED: [Waypoint; 2] = [at(20.0, 20), at(31.0, 20)];
    let mut port = FakePort::new();
    let mut task = Task::ready(&mut port);
    let mut expected = LimiterCounters::default();
    assert_eq!(task.main().status().limiter, expected);

    let mut request = |points: &'static [Waypoint]| {
        let ticket = task
            .main()
            .post(ServoCommand::Plan(plan(points, 1)))
            .expect("the servo is not running");
        assert!(!task.cycle(1100).has_news());
        let reply = task.main().take_reply(ticket);
        (reply, task.main().status().limiter)
    };
    expected.rejected_out_of_range = 1;
    let refused = Some(Err(Rejection::TargetOutOfHardRange));
    assert_eq!(request(&OUT_OF_HARD), (refused, expected));
    assert_eq!(request(&PAST_APPROVED), (Some(Ok(())), expected));

    let ended = (1110..1300).step_by(10).find_map(|now| {
        task.main().note_touch(Touch::Clear, now);
        task.cycle(now).ended
    });
    assert_eq!(ended.map(|ended| ended.reason), Some(RunEnd::Completed));
    expected.clamped_position = 1;
    assert_eq!(task.main().status().limiter, expected);
}

/// 読みが途切れた後の周に届いた列は、触れていないと読めていても預かり、途切れの後の読みから数え直して始める。
#[test]
fn a_gap_between_reads_holds_the_command() {
    for (read_at, is_held) in [(1120, false), (1121, true)] {
        let mut port = FakePort::new();
        let mut task = Task::ready(&mut port);
        task.main().note_touch(Touch::Clear, read_at);
        assert_eq!(task.request(read_at), Some(Ok(())));
        assert_eq!(task.main().status().is_holding, is_held);
        let started = (read_at + 10..1300).step_by(10).find(|&now| {
            task.main().note_touch(Touch::Clear, now);
            task.cycle(now).held == Some(HeldEvent::Started)
        });
        assert_eq!(started, is_held.then_some(1171), "read_at={read_at}");
    }
}

/// 最後の受信の後に始まる動きは高々1回で、遅くとも通信断の判定で終わり、その後は始まらない。
#[test]
fn after_the_last_frame_at_most_one_motion_runs_and_ends_by_the_link_loss() {
    const LAST_RX_MS: u64 = 1100;
    let lost_at = LAST_RX_MS + u64::from(TEST_LINK_MS);
    // 手が離れる時刻、始まる時刻（離れた状態が50 ms続いた後）、終わる時刻（列の長さは80 ms）。
    for (released_at, started_at, expected_end) in [
        (1200, Some(1250), 1330),
        (1430, Some(1480), lost_at),
        (1450, None, lost_at),
    ] {
        let mut port = FakePort::new();
        let mut task = Task::ready(&mut port);
        task.main().note_rx(LAST_RX_MS);
        task.main().note_touch(Touch::Touched, 1100);
        assert_eq!(task.request(1100), Some(Ok(())));

        let mut started = Vec::new();
        let mut last_running = None;
        for now in (1110..3000).step_by(10) {
            let touch = if now < released_at {
                Touch::Touched
            } else {
                Touch::Clear
            };
            task.main().note_touch(touch, now);
            if task.cycle(now).held == Some(HeldEvent::Started) {
                started.push(now);
            }
            if task.main().status().is_busy {
                last_running = Some(now);
            }
        }
        assert_eq!(started, Vec::from_iter(started_at));
        assert_eq!(
            last_running,
            started_at.map(|_| expected_end - 10),
            "released_at={released_at}"
        );
    }
}

/// 触れたことは、同じ周に届いた列より先に効く。始めずに預かり、手が離れた状態が続いてから始める。
#[test]
fn a_touch_in_the_same_cycle_holds_the_command() {
    let mut port = FakePort::new();
    let mut task = Task::ready(&mut port);
    task.main().note_touch(Touch::Touched, 1105);
    task.main().note_touch(Touch::Clear, 1109);
    assert_eq!(task.request(1110), Some(Ok(())));
    assert!(task.main().status().is_holding);
    let started: Vec<u64> = (1120..1200)
        .step_by(10)
        .filter(|&now| {
            task.main().note_touch(Touch::Clear, now);
            task.cycle(now).held == Some(HeldEvent::Started)
        })
        .collect();
    assert_eq!(started, [1170]);
}

/// 首の側が受け取る前に触れて離れた手も、止める。
#[test]
fn a_touch_between_two_cycles_is_not_lost() {
    let mut port = FakePort::new();
    let mut task = Task::ready(&mut port);
    assert_eq!(task.request(1100), Some(Ok(())));
    assert!(!task.cycle(1110).has_news());
    task.main().note_touch(Touch::Touched, 1112);
    task.main().note_touch(Touch::Clear, 1118);
    let ended = task.cycle(1120).ended.expect("it must stop");
    assert_eq!(ended.reason, RunEnd::Touched);
}

/// 最初の接触の読みが来るまでは、指令を断る。
#[test]
fn nothing_starts_before_the_first_touch_read() {
    let mut port = FakePort::new();
    let mut task = Task::new(runner_with(&mut port, TEST_ON_MS, TEST_REST_MS));
    for now in (700..1200).step_by(10) {
        assert!(!task.cycle(now).has_news());
    }
    assert_eq!(task.request(1200), Some(Err(Rejection::TouchUnavailable)));
    assert_eq!(task.main().status().touch_unknown_refusals, 1);
}

/// 待つのをやめた指令は、どの時点でやめても、一度も出力しない。次の指令は受けられる。
#[test]
fn a_command_given_up_never_moves() {
    // 首の側が受け取る前にやめる、受け取って答えを渡す前にやめる、やめた後にすぐ次を渡す。
    for (is_taken, posts_again) in [(false, false), (true, false), (true, true)] {
        let mut port = FakePort::new();
        port.timing.settle_ms = 0;
        let mut task = Task::ready(&mut port);
        let ticket = task.post();
        if is_taken {
            // 受け取った後、答えを渡す時だけ、main loopが借りている。
            let _ = task.control.cycle(
                &TakeOnly {
                    shared: &task.shared,
                    uses: Cell::new(0),
                },
                || 1100,
                true,
            );
        }
        assert_eq!(task.main().give_up(ticket), None);
        let next = posts_again.then(|| task.post());
        for now in (1110..1200).step_by(10) {
            task.main().note_touch(Touch::Clear, now);
            let _ = task.cycle(now);
        }
        assert_eq!(task.main().take_reply(ticket), None);
        if let Some(next) = next {
            // 取り消した後の休みの間なので、断る。
            assert_eq!(task.main().take_reply(next), Some(Err(Rejection::Busy)));
        }
        for now in (1200..1600).step_by(10) {
            task.main().note_touch(Touch::Clear, now);
            assert!(!task.cycle(now).has_news(), "now={now}");
        }
        assert_eq!(task.request(1600), Some(Ok(())));
        assert_eq!(port.ticks, 0);
    }
}

/// 1回目の借用だけを許す。
struct TakeOnly<'a> {
    shared: &'a TestMailbox,
    uses: Cell<u32>,
}

impl ShareMailbox for TakeOnly<'_> {
    fn try_with<R>(&self, access: impl FnOnce(&mut ServoMailbox) -> R) -> Option<R> {
        self.uses.set(self.uses.get() + 1);
        (self.uses.get() == 1)
            .then(|| self.shared.try_with(access))
            .flatten()
    }
}

/// 答えを渡せるまでは出力せず、渡した後に動く。
#[test]
fn an_accepted_command_waits_for_its_reply_to_be_delivered() {
    let mut port = FakePort::new();
    let mut task = Task::ready(&mut port);
    let ticket = task.post();
    let take_only = TakeOnly {
        shared: &task.shared,
        uses: Cell::new(0),
    };
    let _ = task.control.cycle(&take_only, || 1100, true);
    assert_eq!(task.main().take_reply(ticket), None);
    task.main().note_touch(Touch::Clear, 1110);
    assert!(!task.cycle(1110).has_news());
    assert_eq!(task.main().take_reply(ticket), Some(Ok(())));
    assert!(!task.cycle(1120).has_news());
    assert_eq!(port.ticks, 1);
}

/// sessionの置き換えの印は、首の側が止め終えるまで残る。
#[test]
fn a_replaced_session_is_done_only_after_the_stop() {
    let mut port = FakePort::new();
    let mut task = Task::ready(&mut port);
    assert_eq!(task.request(1100), Some(Ok(())));
    assert!(!task.cycle(1110).has_news());
    task.main().begin_session(true);
    task.shared.is_borrowed.set(true);
    assert_eq!(task.cycle(1115).session, None);
    assert!(!task.main().is_session_done());
    task.shared.is_borrowed.set(false);
    assert_eq!(
        task.cycle(1120).session,
        Some(SessionChange {
            discarded: false,
            stop: Some(Ok(())),
        })
    );
    assert!(task.main().is_session_done());
    assert!(!task.cycle(1130).has_news());
    assert_eq!((port.stops, port.ticks), (1, 2));
}

/// firmwareの`ServoTask`の代わり。待つ間に、首の側を1周だけ進める。
struct WaitingTask<'a> {
    task: RefCell<Task<'a>>,
    now_ms: u64,
}

impl ServoSession for WaitingTask<'_> {
    fn note_rx(&self, now_ms: u64) {
        self.task.borrow().main().note_rx(now_ms);
    }

    fn begin_session(&self, is_replaced: bool, now_ms: u64) {
        let task = self.task.borrow();
        let mut mailbox = task.main();
        mailbox.begin_session(is_replaced);
        mailbox.note_rx(now_ms);
    }

    fn wait_session_done(&self) -> bool {
        let mut task = self.task.borrow_mut();
        let _ = task.cycle(self.now_ms);
        task.main().is_session_done()
    }
}

/// `hello`のACKは、首が動きを止めた後にだけ出る。旧sessionの指令は、その後も動かない。
#[test]
fn a_replacing_hello_is_acknowledged_only_after_the_real_stop() {
    let mut port = FakePort::new();
    let ticks = Rc::clone(&port.tick_count);
    let mut pi = PiSession::new();
    let mut motion_dispatch = MotionDispatch::new(MotionCatalog::new([TEST_MOTION]));
    let mut link_watch = LinkWatch::new(Some(TEST_LINK_MS));
    let mut servo = WaitingTask {
        task: RefCell::new(Task::ready(&mut port)),
        now_ms: 1100,
    };
    let mut hello = |servo: &WaitingTask<'_>, sid| {
        PiReceive {
            pi: &mut pi,
            motion_dispatch: &mut motion_dispatch,
            link_watch: &mut link_watch,
            servo: Some(servo),
        }
        .on_hello(sid, 1, servo.now_ms, |_| {})
        .reply
    };
    assert!(hello(&servo, 10).is_some());
    let task = servo.task.get_mut();
    assert_eq!(task.request(1100), Some(Ok(())));
    assert!(!task.cycle(1110).has_news());
    assert_eq!(ticks.get(), 1);

    // 首の側が印を受け取れない間は、まだ動いていて、ACKも出ない。
    task.shared.is_borrowed.set(true);
    servo.now_ms = 1115;
    assert_eq!(hello(&servo, 11), None);
    assert_eq!(ticks.get(), 2);

    servo.task.get_mut().shared.is_borrowed.set(false);
    servo.now_ms = 1120;
    assert!(hello(&servo, 11).is_some());
    let task = servo.task.get_mut();
    // 受信が途切れたと判定する時刻の手前まで。
    for now in (1130..1500).step_by(10) {
        task.main().note_touch(Touch::Clear, now);
        assert!(!task.cycle(now).has_news());
    }
    assert_eq!((port.stops, port.ticks), (1, 2));
}

/// 入れ替わりで要った`stop`が失敗している間は、再送にも、さらに別の`hello`にもACKを出さない。成功した後の再送で出し、首は動かないままである。
#[test]
fn a_replacing_hello_is_not_acknowledged_until_a_failed_stop_succeeds() {
    let mut port = FakePort::new();
    port.fail_stops = 5;
    let mut pi = PiSession::new();
    let mut motion_dispatch = MotionDispatch::new(MotionCatalog::new([TEST_MOTION]));
    let mut link_watch = LinkWatch::new(Some(TEST_LINK_MS));
    let mut servo = WaitingTask {
        task: RefCell::new(Task::ready(&mut port)),
        now_ms: 1100,
    };
    let mut hello = |servo: &WaitingTask<'_>, sid| {
        PiReceive {
            pi: &mut pi,
            motion_dispatch: &mut motion_dispatch,
            link_watch: &mut link_watch,
            servo: Some(servo),
        }
        .on_hello(sid, 1, servo.now_ms, |_| {})
        .reply
    };
    assert!(hello(&servo, 10).is_some());
    let task = servo.task.get_mut();
    assert_eq!(task.request(1100), Some(Ok(())));
    assert!(!task.cycle(1110).has_news());

    // 確立（1回失敗）、再送（1回失敗）、別の`sid`での確立（2回失敗）、その再送（1回失敗）。
    for (now_ms, sid) in [(1120, 11), (1130, 11), (1140, 12), (1150, 12)] {
        servo.now_ms = now_ms;
        assert_eq!(hello(&servo, sid), None, "now={now_ms}");
    }
    servo.now_ms = 1160;
    assert!(hello(&servo, 12).is_some());

    let task = servo.task.get_mut();
    for now in (1170..1550).step_by(10) {
        task.main().note_touch(Touch::Clear, now);
        assert!(!task.cycle(now).has_news(), "now={now}");
    }
    assert_eq!(task.request(1550), Some(Err(Rejection::Busy)));
    assert_eq!((port.stops, port.ticks), (6, 1));
}

/// 要った`stop`が失敗していても、sessionの切り替えはすぐ行う。新しいsessionの指令には、動かさずに`Busy`で答える。
#[test]
fn a_failed_stop_does_not_delay_the_session_switch() {
    let mut port = FakePort::new();
    port.fail_stops = u32::MAX;
    let (mut task, now) = ready_after_a_motion_with_a_failed_stop(&mut port);
    assert!(!task.main().is_session_done());
    let ticket = task.post();
    let _ = task.cycle(now);
    assert_eq!(task.main().take_reply(ticket), Some(Err(Rejection::Busy)));
    assert!(!task.main().is_session_done());
    assert_eq!(port.ticks, 1);
}

/// 止めることを求めない確立は、前からの`stop`の失敗が残っていても、次の周で済む。
#[test]
fn a_session_change_that_needs_no_stop_is_done_at_once() {
    let mut port = FakePort::new();
    port.fail_stops = u32::MAX;
    let mut task = Task::ready(&mut port);
    assert!(task.control.halt().is_err());
    for is_replaced in [false, true] {
        task.main().begin_session(is_replaced);
        assert_eq!(task.cycle(1110).session, None);
        assert!(task.main().is_session_done());
    }
}

/// 済ませた印は、同じsessionの後の`stop`の失敗では戻らない。
#[test]
fn a_later_failed_stop_does_not_undo_a_finished_session_change() {
    let mut port = FakePort::new();
    port.fail_ticks = true;
    port.fail_stops = u32::MAX;
    let mut task = Task::ready(&mut port);
    assert_eq!(task.request(1100), Some(Ok(())));
    let failed = task.cycle(1110).tick_failed.expect("the tick fails");
    assert_eq!(failed.stop, Err("stop failed"));
    assert!(task.main().is_session_done());
    let _ = task.cycle(1120);
    assert!(task.main().is_session_done());
}

/// 動いている間に別のsessionが置き換え、`stop`が失敗した状態にする。
fn ready_after_a_motion_with_a_failed_stop(port: &mut FakePort) -> (Task<'_>, u64) {
    let mut task = Task::ready(port);
    assert_eq!(task.request(1100), Some(Ok(())));
    assert!(!task.cycle(1110).has_news());
    task.main().begin_session(true);
    assert_eq!(
        task.cycle(1120).session,
        Some(SessionChange {
            discarded: false,
            stop: Some(Err("stop failed")),
        })
    );
    (task, 1130)
}

/// `port`を、一度動いて休みが済み、`now`まで触れていないと読んだ状態にする。
fn ready_after_a_motion(port: &mut FakePort) -> (Task<'_>, u64) {
    let mut task = Task::ready(port);
    assert_eq!(task.request(1100), Some(Ok(())));
    assert!(!task.cycle(1110).has_news());
    task.main().note_touch(Touch::Touched, 1120);
    assert!(task.cycle(1120).ended.is_some());
    for now in (1130..1600).step_by(10) {
        task.main().note_touch(Touch::Clear, now);
        assert!(!task.cycle(now).has_news());
    }
    (task, 1600)
}

/// main loopが待つのをやめた後に止め終えても、済んだと分かる。その前に来た指令は、先に止めてから断る。
#[test]
fn a_late_session_change_still_finishes_and_refuses_the_next_command() {
    let mut port = FakePort::new();
    let (mut task, now) = ready_after_a_motion(&mut port);
    // `hello`の後、首の側が答えないまま上限が過ぎ、その間に指令が来た。
    task.main().begin_session(true);
    let ticket = task.post();
    assert!(!task.main().is_session_done());
    let change = task.cycle(now).session.expect("it must stop first");
    assert_eq!(change.stop, Some(Ok(())));
    assert_eq!(task.main().take_reply(ticket), Some(Err(Rejection::Busy)));
    // 送り直された`hello`は、ここを見てACKを返す。
    assert!(task.main().is_session_done());
    assert_eq!(port.ticks, 1);
}

/// 入れ替わりの前に渡した指令は、捨てて動かさない。
#[test]
fn a_command_from_the_old_session_is_dropped() {
    let mut port = FakePort::new();
    let mut task = Task::ready(&mut port);
    let ticket = task.post();
    task.main().begin_session(true);
    for now in (1110..1300).step_by(10) {
        task.main().note_touch(Touch::Clear, now);
        assert!(!task.cycle(now).has_news());
    }
    assert_eq!(task.main().take_reply(ticket), None);
    assert_eq!(task.request(1300), Some(Ok(())));
    assert_eq!((port.stops, port.ticks), (0, 0));
}

/// 出力の前に取り消した指令は、始めたうちに数えない。その後の置き換えで、首を止めたままにしない。
#[test]
fn a_withdrawn_command_does_not_count_as_started() {
    let mut port = FakePort::new();
    let mut task = Task::ready(&mut port);
    let ticket = task.post();
    let take_only = TakeOnly {
        shared: &task.shared,
        uses: Cell::new(0),
    };
    let _ = task.control.cycle(&take_only, || 1100, true);
    assert_eq!(task.main().give_up(ticket), None);
    assert!(!task.cycle(1110).has_news());
    assert_eq!(task.cycle(1115).withdrawn, Some(Ok(())));
    task.main().begin_session(true);
    for now in (1120..1600).step_by(10) {
        task.main().note_touch(Touch::Clear, now);
        assert_eq!(task.cycle(now).session, None);
    }
    assert_eq!(task.request(1600), Some(Ok(())));
}

/// 答えを渡せなかったと首の側が知る前に置き換わっても、先に取り消し、首を止めたままにしない。
#[test]
fn a_session_change_withdraws_an_undelivered_command_first() {
    let mut port = FakePort::new();
    let mut task = Task::ready(&mut port);
    let ticket = task.post();
    let take_only = TakeOnly {
        shared: &task.shared,
        uses: Cell::new(0),
    };
    let _ = task.control.cycle(&take_only, || 1100, true);
    assert_eq!(task.main().give_up(ticket), None);
    task.main().begin_session(true);
    let report = task.cycle(1110);
    assert_eq!((report.withdrawn, report.session), (Some(Ok(())), None));
    assert!(task.main().is_session_done());
    for now in (1120..1600).step_by(10) {
        task.main().note_touch(Touch::Clear, now);
        assert!(!task.cycle(now).has_news(), "now={now}");
    }
    assert_eq!(task.request(1600), Some(Ok(())));
    assert_eq!(port.ticks, 0);
}

/// 動いている間の指令は、首の側へ渡さず、待たずに断る。
#[test]
fn a_command_during_a_motion_is_refused_without_waiting() {
    let mut port = FakePort::new();
    let mut task = Task::ready(&mut port);
    assert_eq!(task.request(1100), Some(Ok(())));
    let command = ServoCommand::Plan(plan(&THERE_AND_BACK, 2));
    assert_eq!(task.main().post(command), Err(Rejection::Busy));
    task.main().note_touch(Touch::Touched, 1110);
    assert!(task.cycle(1110).ended.is_some());
    assert!(!task.main().status().is_busy);
}

/// 最初の確立では、動いている動きを止めない。まだ動きを始めていない置き換えでも止めず、預かった列だけを捨てる。
#[test]
fn a_session_change_stops_nothing_that_the_old_session_did_not_start() {
    let mut port = FakePort::new();
    let mut task = Task::ready(&mut port);
    assert_eq!(task.request(1100), Some(Ok(())));
    task.main().begin_session(false);
    assert!(!task.cycle(1110).has_news());
    assert!(task.main().is_session_done());
    assert_eq!((port.stops, port.ticks), (0, 1));

    let mut port = FakePort::new();
    let mut task = Task::ready(&mut port);
    task.main().note_touch(Touch::Touched, 1100);
    assert_eq!(task.request(1100), Some(Ok(())));
    assert!(task.main().status().is_holding);
    task.main().begin_session(true);
    assert_eq!(
        task.cycle(1110).session,
        Some(SessionChange {
            discarded: true,
            stop: None,
        })
    );
    assert_eq!(port.stops, 0);
}

/// 受信が途切れたら止め、預かった列も捨て、戻さない。報告は1回だけである。
#[test]
fn a_lost_link_stops_once_and_latches() {
    for (touch, held) in [
        (Touch::Clear, None),
        (Touch::Touched, Some(HeldEvent::LinkLost)),
    ] {
        let mut port = FakePort::new();
        let mut task = Task::ready(&mut port);
        task.main().note_rx(1100);
        task.main().note_touch(touch, 1100);
        assert_eq!(task.request(1100), Some(Ok(())));
        task.main().note_touch(touch, 1500);
        let report = task.cycle(1500);
        let lost = report.link_lost.expect("the link is lost");
        assert_eq!((lost.losses, lost.stop), (1, Ok(())));
        assert_eq!((report.held, report.ended), (held, None));
        assert!(!task.cycle(1510).has_news());
        task.main().note_touch(Touch::Clear, 1900);
        assert_eq!(task.request(1900), Some(Err(Rejection::Busy)));
        assert_eq!(port.stops, 1);
    }
}

/// 動いている間に受信が途切れた周まで進める。その`stop`の結果と、次の周の時刻を返す。
fn lose_the_link_while_running(task: &mut Task<'_>) -> (Result<(), &'static str>, u64) {
    task.main().note_rx(1120 - u64::from(TEST_LINK_MS));
    assert_eq!(task.request(1100), Some(Ok(())));
    assert!(!task.cycle(1110).has_news());
    let lost = task.cycle(1120).link_lost.expect("the link is lost");
    (lost.stop, 1130)
}

/// 受信が戻り、触れていない状態が続いても、何も起きず、指令を断る。
fn assert_stays_stopped(task: &mut Task<'_>, from_ms: u64) {
    task.main().note_rx(from_ms);
    for now in (from_ms..1500).step_by(10) {
        task.main().note_touch(Touch::Clear, now);
        assert!(!task.cycle(now).has_news(), "now={now}");
    }
    assert_eq!(task.request(1500), Some(Err(Rejection::Busy)));
}

/// 受信の途切れでの`stop`が失敗したら、次の周から試し直す。成功し、受信が戻っても、首は動かないままである。
#[test]
fn a_failed_stop_on_a_lost_link_is_retried_and_latches() {
    let mut port = FakePort::new();
    port.fail_stops = 2;
    let mut task = Task::ready(&mut port);
    let (stop, now) = lose_the_link_while_running(&mut task);
    assert_eq!(stop, Err("stop failed"));
    assert_eq!(task.cycle(now).stop_retry, Some(Err("stop failed")));
    assert_eq!(task.cycle(now + 10).stop_retry, Some(Ok(())));
    assert_stays_stopped(&mut task, now + 20);
    assert_eq!((port.stops, port.ticks), (3, 1));
}

/// 受信の途切れで止めた後の置き換えは、止め終えていれば次の周で済み、`stop`が失敗していれば成功するまで済まない。首は動かないままである。
#[test]
fn a_session_change_after_a_lost_link_is_done_only_once_stopped() {
    // 失敗の3回は、途切れた周、置き換えた周の`stop`、同じ周の試し直し。
    for fail_stops in [0, 3] {
        let mut port = FakePort::new();
        port.fail_stops = fail_stops;
        let mut task = Task::ready(&mut port);
        let (stop, now) = lose_the_link_while_running(&mut task);
        assert_eq!(stop.is_err(), fail_stops > 0);
        task.main().begin_session(true);
        task.main().note_rx(now);
        assert!(task.cycle(now).session.is_some());
        assert_eq!(task.main().is_session_done(), fail_stops == 0);
        let _ = task.cycle(now + 10);
        assert!(task.main().is_session_done());
        assert_stays_stopped(&mut task, now + 20);
        assert_eq!((port.stops, port.ticks), (1 + fail_stops, 1));
    }
}

/// 預かった列が、始まったか、なぜ捨てられたかを報告する。
#[test]
fn a_held_plan_reports_what_became_of_it() {
    for (touch, until, expected) in [
        (Touch::Clear, 1300, HeldEvent::Started),
        (Touch::Touched, 7000, HeldEvent::Expired),
        (Touch::Unknown, 1300, HeldEvent::TouchUnknown),
    ] {
        let mut port = FakePort::new();
        let mut task = Task::ready(&mut port);
        task.main().note_touch(Touch::Touched, 1100);
        assert_eq!(task.request(1100), Some(Ok(())));
        let seen: Vec<HeldEvent> = (1110..until)
            .step_by(10)
            .filter_map(|now| {
                task.main().note_touch(touch, now);
                task.cycle(now).held
            })
            .collect();
        assert_eq!(seen, [expected]);
    }
}

/// `stop`が失敗したら、main loopが置き場を借りたまま待っていても、`tick`の周でなくても、毎周試し直す。
/// 報告は、失敗の累計が2の累乗のときと成功だけである。
#[test]
fn a_failed_stop_is_retried_every_cycle_without_the_main_loop() {
    let mut port = FakePort::new();
    port.fail_ticks = true;
    port.fail_stops = 6;
    let mut task = Task::ready(&mut port);
    assert_eq!(task.request(1100), Some(Ok(())));
    let failed = task.cycle(1110).tick_failed.expect("the tick fails");
    assert_eq!(
        (failed.error, failed.stop),
        ("tick failed", Err("stop failed"))
    );
    task.shared.is_borrowed.set(true);
    let retries: Vec<_> = (0..8)
        .map(|i| {
            task.control
                .cycle(&task.shared, || 1120 + i * 10, false)
                .stop_retry
        })
        .collect();
    let failed = Some(Err("stop failed"));
    assert_eq!(
        retries,
        [failed, None, failed, None, None, Some(Ok(())), None, None]
    );
    assert_eq!((port.stops, port.ticks), (7, 1));
}

/// 見張りへの合図に失敗したときの`halt`は、動作中でも、預かり中でも、動いていないときでも、止めて戻さない。失敗した`stop`は次の周から試し直す。
#[test]
fn a_halt_is_never_released() {
    for (touch, fail_stops) in [
        (Touch::Clear, 0),
        (Touch::Clear, 1),
        (Touch::Touched, 0),
        (Touch::Unknown, 0),
    ] {
        let mut port = FakePort::new();
        port.fail_stops = fail_stops;
        let mut task = Task::ready(&mut port);
        task.main().note_touch(touch, 1100);
        // 動く、預かる、断られるの3通り。
        assert_eq!(
            task.request(1100).map(|r| r.is_ok()),
            Some(touch != Touch::Unknown)
        );
        assert_eq!(task.control.halt().is_err(), fail_stops > 0);
        let retried = task.cycle(1110).stop_retry;
        assert_eq!(retried, (fail_stops > 0).then_some(Ok(())));
        for now in (1120..2000).step_by(10) {
            task.main().note_touch(Touch::Clear, now);
            assert!(!task.cycle(now).has_news(), "now={now}");
        }
        assert_eq!(task.request(2000), Some(Err(Rejection::Busy)));
        assert_eq!((port.ticks, port.stops), (0, 1 + fail_stops));
    }
}

/// `resume`の失敗は、1回だけ返す。
#[test]
fn a_failed_resume_is_reported_once() {
    let mut port = FakePort::new();
    port.fail_resumes = 1;
    let mut task = Task::ready(&mut port);
    assert_eq!(task.request(1100), Some(Ok(())));
    task.main().note_touch(Touch::Touched, 1110);
    assert!(task.cycle(1110).ended.is_some());
    for now in (1120..1600).step_by(10) {
        task.main().note_touch(Touch::Clear, now);
        assert!(!task.cycle(now).has_news());
    }
    let ticket = task.post();
    assert_eq!(task.cycle(1600).resume_error, Some("resume failed"));
    assert_eq!(task.main().take_reply(ticket), Some(Err(Rejection::Busy)));
    assert!(!task.cycle(1610).has_news());
}

/// 答えが来れば待つのをやめ、来なければ上限で戻る。上限の時刻に来た答えは受け取る。
#[test]
fn waiting_ends_with_the_answer_or_at_the_limit() {
    for (answers_at, expected, waited) in [
        (0, true, 0),
        (30, true, 30),
        (50, true, 50),
        (60, false, 50),
    ] {
        let now = Cell::new(1000_u64);
        let answer = wait_for(
            50,
            || now.get(),
            || now.set(now.get() + 10),
            || (now.get() >= 1000 + answers_at).then_some(()),
        );
        assert_eq!((answer.is_some(), now.get() - 1000), (expected, waited));
    }
}

/// 答えを渡せないうちに動きが終わっても、出力の前に取り消した指令は、始めたうちに数えない。
#[test]
fn a_command_that_ended_before_its_reply_does_not_count_as_started() {
    for (now, touch, reason) in [
        (1110, Touch::Touched, RunEnd::Touched),
        (1200, Touch::Clear, RunEnd::TimeLimit),
    ] {
        // 取り消しの後に入れ替わる場合と、取り消しと同じ周に入れ替わる場合。
        for withdraws_first in [true, false] {
            let mut port = FakePort::new();
            let mut task = Task::ready(&mut port);
            let ticket = task.post();
            let take_only = TakeOnly {
                shared: &task.shared,
                uses: Cell::new(0),
            };
            let _ = task.control.cycle(&take_only, || 1100, true);
            task.main().note_touch(touch, now);
            let take_only = TakeOnly {
                shared: &task.shared,
                uses: Cell::new(0),
            };
            let report = task.control.cycle(&take_only, || now, true);
            assert_eq!(report.ended.map(|end| end.reason), Some(reason));
            assert_eq!(task.main().give_up(ticket), None);
            if withdraws_first {
                assert!(!task.cycle(now + 5).has_news());
                assert_eq!(task.cycle(now + 6).withdrawn, Some(Ok(())));
            }
            task.main().begin_session(true);
            for now in (now + 10..1700).step_by(10) {
                task.main().note_touch(Touch::Clear, now);
                assert_eq!(task.cycle(now).session, None);
            }
            assert_eq!(task.request(1700), Some(Ok(())));
            assert_eq!(port.ticks, 0);
        }
    }
}

/// 後の指令を取り消しても、先に受けた動きは、出力の前に終わっていても、始めたうちに数えたままにする。
#[test]
fn withdrawing_a_later_command_keeps_an_earlier_motion_counted() {
    for is_held in [false, true] {
        let mut port = FakePort::new();
        let mut runner = ready(&mut port);
        assert_eq!(runner.admit(&point(5.0)), Ok(()));
        assert!(end_with(&mut runner, 1010, Touch::Touched).is_some());
        rest(&mut runner, 1020);
        if is_held {
            assert_eq!(runner.poll_now(1330, Touch::Touched), None);
        }
        assert_eq!(runner.admit_plan(&plan(&THERE_AND_BACK, 1)), Ok(()));
        assert_eq!(runner.is_holding(), is_held);
        assert_eq!(runner.withdraw(), Ok(()));
        assert!(runner.has_started());
    }
}

/// 首の側が受け取る前に「分からない」の後で触れても、「分からない」として扱い、預かった列を捨てる。
#[test]
fn an_unknown_read_before_a_touch_still_drops_the_held_plan() {
    let mut port = FakePort::new();
    let mut task = Task::ready(&mut port);
    task.main().note_touch(Touch::Touched, 1100);
    assert_eq!(task.request(1100), Some(Ok(())));
    task.main().note_touch(Touch::Unknown, 1102);
    task.main().note_touch(Touch::Touched, 1104);
    let report = task.cycle(1110);
    assert_eq!(report.held, Some(HeldEvent::TouchUnknown));
    assert_eq!(report.counts.held_discards, 1);
    for now in (1120..1300).step_by(10) {
        task.main().note_touch(Touch::Clear, now);
        assert!(!task.cycle(now).has_news(), "now={now}");
    }
    // 1回だけ効く。次の列は受け、触れたら触れたとして止める。
    assert_eq!(task.request(1300), Some(Ok(())));
    task.main().note_touch(Touch::Touched, 1304);
    let ended = task.cycle(1310).ended.expect("it must stop");
    assert_eq!(ended.reason, RunEnd::Touched);
    assert_eq!(port.ticks, 0);
}

/// 新しいsessionの受信の時刻だけが先に見えると、前のsessionの列が始まる。入れ替わりと一緒に渡せば、始めずに捨てる。
#[test]
fn a_new_session_is_handed_over_together_with_its_receive_time() {
    for is_together in [false, true] {
        let mut port = FakePort::new();
        let mut task = Task::ready(&mut port);
        task.main().note_rx(1100);
        task.main().note_touch(Touch::Touched, 1100);
        assert_eq!(task.request(1100), Some(Ok(())));
        for now in (1110..1450).step_by(10) {
            task.main().note_touch(Touch::Touched, now);
            assert!(!task.cycle(now).has_news(), "now={now}");
        }
        for now in (1450..1500).step_by(10) {
            task.main().note_touch(Touch::Clear, now);
            assert!(!task.cycle(now).has_news(), "now={now}");
        }
        // 前のsessionの受信からは、途切れの時間が過ぎている。
        task.main().note_touch(Touch::Clear, 1500);
        if is_together {
            task.main().begin_session(true);
        }
        task.main().note_rx(1500);
        let report = task.cycle(1500);
        assert_eq!(report.link_lost, None);
        if is_together {
            let change = report.session.expect("the held plan is dropped");
            assert_eq!((change.discarded, change.stop), (true, None));
            assert_eq!(report.held, None);
        } else {
            assert_eq!(report.held, Some(HeldEvent::Started));
        }
    }
}
