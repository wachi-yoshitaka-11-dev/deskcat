//! 受け付ける動きの数が、数える処理なしで、動きの後の休みだけで抑えられること。
//!
//! 値はこのtestだけの入力であり、`servo-safety-limits.md`の値ではない。正本へ写さない。

use deskcat_core::safety::{
    Applied, Cap, CommandSource, Drive, HoldLimits, LimiterCounters, MotionPlan, MotionRequest,
    MotionSink, OutputTiming, PlanRequest, PositionRange, Rejection, RunLimits, ServoLimits,
    ServoPort, ServoRunner, Touch, Waypoint,
};

const MAX_ON_MS: u32 = 100;
const REST_MS: u32 = 300;
const HOLD: HoldLimits = HoldLimits {
    clear_ms: 50,
    max_read_gap_ms: 60,
    max_hold_ms: 500,
};
static POINTS: [Waypoint; 1] = [Waypoint {
    target: 5.0,
    dwell_ms: 20,
}];

/// 動かさない口。受け付けるかの判定だけを見る。
struct StillPort;

impl ServoPort for StillPort {
    type TickError = ();
    type StopError = ();
    type ResumeError = ();

    fn limits(&self) -> ServoLimits {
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

    fn timing(&self) -> OutputTiming {
        OutputTiming {
            interval_ms: 0,
            settle_ms: 0,
        }
    }

    fn retarget(&mut self, _request: &MotionRequest<'_>) -> Result<(), Rejection> {
        Ok(())
    }

    fn tick(&mut self) -> Result<Option<Applied>, ()> {
        Ok(None)
    }

    fn stop(&mut self) -> Result<(), ()> {
        Ok(())
    }

    fn resume(&mut self) -> Result<(), ()> {
        Ok(())
    }

    fn last_position(&self) -> f32 {
        0.0
    }

    fn counters(&self) -> LimiterCounters {
        LimiterCounters::default()
    }
}

/// 1 msごとに指令を送り続け、受けた時刻と、動き始めた時刻と、動きが終わった時刻を集める。
fn flood(until_ms: u64, touch_at: impl Fn(u64) -> Touch) -> (Vec<u64>, Vec<u64>, Vec<u64>) {
    let run = RunLimits::new(MAX_ON_MS, REST_MS).expect("test run limits");
    let mut runner = ServoRunner::new(StillPort, run, HOLD)
        .ok()
        .expect("the limit is long enough to output");
    let request = PlanRequest {
        plan: MotionPlan::new("test-motion", &POINTS).expect("valid points"),
        repeat: 1,
        source: CommandSource::Pi,
    };
    let (mut accepted, mut started, mut ended) = (Vec::new(), Vec::new(), Vec::new());
    for now in 0..until_ms {
        let was_running = runner.is_running();
        let _ = runner.poll(now, touch_at(now), now);
        if was_running && !runner.is_running() {
            ended.push(now);
        }
        match runner.admit_plan(&request) {
            Ok(()) => accepted.push(now),
            Err(rejection) => assert!(
                matches!(rejection, Rejection::Busy | Rejection::TouchUnavailable),
                "now={now} {rejection:?}"
            ),
        }
        if !was_running && runner.is_running() {
            started.push(now);
        }
        assert_eq!(runner.tick(), Ok(None));
    }
    (accepted, started, ended)
}

fn shortest_gap(times: &[u64]) -> u64 {
    times
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .min()
        .expect("at least two")
}

/// 動きが終わってから次の動きが始まるまでの最短。
fn shortest_rest(started: &[u64], ended: &[u64]) -> u64 {
    ended
        .iter()
        .zip(&started[1..])
        .map(|(end, next)| next - end)
        .min()
        .expect("at least two")
}

/// 途切れなく送っても、次を受けるのは、動きが終わって休みが過ぎた後である。
#[test]
fn a_flood_is_accepted_no_faster_than_the_rest_allows() {
    let (accepted, started, ended) = flood(5_000, |_| Touch::Clear);
    assert!(accepted.len() > 5);
    assert_eq!(accepted, started);
    assert!(shortest_rest(&started, &ended) >= u64::from(REST_MS));
}

/// 動き始めてすぐ触れて止めても、休みは縮まない。
#[test]
fn cutting_every_motion_short_does_not_shorten_the_rest() {
    let (_, started, ended) = flood(10_000, |now| {
        if now % 100 == 99 {
            Touch::Touched
        } else {
            Touch::Clear
        }
    });
    assert!(started.len() > 5);
    assert!(shortest_rest(&started, &ended) >= u64::from(REST_MS));
}

/// 触れ続けている間は預かるだけで、動かない。預かりを捨てた後に受ける次の預かりは、休みでなく預かりの期限が間を空ける。
#[test]
fn while_touched_only_the_hold_deadline_spaces_acceptance_and_nothing_moves() {
    let (accepted, started, _) = flood(5_000, |_| Touch::Touched);
    assert!(accepted.len() > 5);
    assert_eq!(started, Vec::<u64>::new());
    assert!(shortest_gap(&accepted) >= u64::from(HOLD.max_hold_ms));
}
