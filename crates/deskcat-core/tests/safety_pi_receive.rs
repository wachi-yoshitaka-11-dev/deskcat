//! Piから受けたframeを、受信の見張り・最大の`id`・首へ伝える順序（`PiReceive`）。
//!
//! 首の口は、伝えられたことを順に覚えるだけの偽物である。本物の`ServoControl`とつないだ確かめは`safety_servo_runner.rs`が持つ。
//! 時間とmotion名は、このtestだけの値である。

use std::cell::{Cell, RefCell};

use deskcat_core::protocol::{
    AckStatus, HelloOutcome, Message, PiRejection, PiSession, PlayMotion, decode_line,
};
use deskcat_core::safety::{
    DedupOutcome, HelloReceived, LinkWatch, MotionCatalog, MotionDecision, MotionDispatch,
    MotionSession, PiReceive, ServoSession,
};

const TEST_MOTION: &str = "test-relative";
/// **test用の値。**
const TEST_LINK_MS: u32 = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Call {
    Rx(u64),
    /// `on_judged`が呼ばれた。
    Judged,
    Begin {
        is_replaced: bool,
        now_ms: u64,
    },
    Wait,
}

/// 伝えられたことを覚える。`is_done`は、入れ替わりを済ませたか。
struct FakeServo {
    calls: RefCell<Vec<Call>>,
    is_done: Cell<bool>,
}

impl ServoSession for FakeServo {
    fn note_rx(&self, now_ms: u64) {
        self.calls.borrow_mut().push(Call::Rx(now_ms));
    }

    fn begin_session(&self, is_replaced: bool, now_ms: u64) {
        self.calls.borrow_mut().push(Call::Begin {
            is_replaced,
            now_ms,
        });
    }

    fn wait_session_done(&self) -> bool {
        self.calls.borrow_mut().push(Call::Wait);
        self.is_done.get()
    }
}

struct Fixture {
    pi: PiSession,
    motion_dispatch: MotionDispatch,
    link_watch: LinkWatch,
    servo: FakeServo,
}

impl Fixture {
    fn new() -> Self {
        Self {
            pi: PiSession::new(),
            motion_dispatch: MotionDispatch::new(MotionCatalog::new([TEST_MOTION])),
            link_watch: LinkWatch::new(Some(TEST_LINK_MS)),
            servo: FakeServo {
                calls: RefCell::default(),
                is_done: Cell::new(true),
            },
        }
    }

    fn receive(&mut self) -> PiReceive<'_, FakeServo> {
        PiReceive {
            pi: &mut self.pi,
            motion_dispatch: &mut self.motion_dispatch,
            link_watch: &mut self.link_watch,
            servo: Some(&self.servo),
        }
    }

    /// firmwareの`on_frame`と同じく、受けたframeとして伝えてから`hello`を扱う。
    fn hello(&mut self, sid: u32, id: u32, now_ms: u64) -> HelloReceived {
        let mut receive = self.receive();
        receive.note_frame(sid, now_ms);
        let servo = receive.servo.expect("the fake servo");
        receive.on_hello(sid, id, now_ms, |_| {
            servo.calls.borrow_mut().push(Call::Judged);
        })
    }

    fn take_calls(&self) -> Vec<Call> {
        self.servo.calls.take()
    }

    fn play(&mut self, sid: u32, id: u32) -> MotionDecision {
        let line = format!(
            r#"{{"v":1,"sid":{sid},"id":{id},"ts_ms":0,"type":"play_motion","payload":{{"name":"{TEST_MOTION}","speed":0.5,"repeat":1}}}}"#
        );
        let Message::PlayMotion(command) = decode_line(&line).expect("valid line").message else {
            panic!("test line must be play_motion");
        };
        let session = MotionSession::new(self.pi.pi_sid());
        let admit = |_: &PlayMotion| Ok(());
        self.motion_dispatch
            .handle(session, sid, id, &command, admit)
    }
}

const ADMITTED: MotionDecision = MotionDecision::Dedup(DedupOutcome::Admitted(Ok(())));

fn begins(calls: &[Call]) -> Vec<bool> {
    calls
        .iter()
        .filter_map(|call| match call {
            Call::Begin { is_replaced, .. } => Some(*is_replaced),
            _ => None,
        })
        .collect()
}

fn is_ok_ack(received: &HelloReceived) -> bool {
    matches!(&received.reply, Some(Message::Ack(ack)) if ack.status == AckStatus::Ok)
}

/// 受信になるのは、現在のsessionのframeと、確立した`hello`だけである。確立では、受信の時刻だけを先に伝えない。
#[test]
fn only_the_current_session_and_an_established_hello_count_as_received() {
    let mut link = Fixture::new();
    assert!(!link.receive().note_frame(10, 100));
    assert_eq!(link.take_calls(), []);
    assert_eq!(link.link_watch.alive_until_ms(), None);

    assert!(is_ok_ack(&link.hello(10, 1, 200)));
    assert_eq!(
        link.take_calls(),
        [
            Call::Begin {
                is_replaced: false,
                now_ms: 200,
            },
            Call::Rx(200),
            Call::Judged,
            Call::Wait,
        ]
    );
    assert!(link.receive().note_frame(10, 300));
    assert_eq!(link.take_calls(), [Call::Rx(300)]);

    assert!(is_ok_ack(&link.hello(11, 1, 400)));
    link.take_calls();
    // 置き換えられた`sid`のframeと、断った`hello`は、見張りを延ばさない。
    let until = link.link_watch.alive_until_ms();
    assert_eq!(until, Some(400 + u64::from(TEST_LINK_MS)));
    assert!(!link.receive().note_frame(10, 500));
    let refused = link.hello(10, 2, 500);
    assert_eq!(
        refused.outcome,
        HelloOutcome::Rejected(PiRejection::StaleSession)
    );
    assert!(refused.reply.is_some());
    assert_eq!(link.take_calls(), [Call::Judged]);
    assert_eq!(link.link_watch.alive_until_ms(), until);
}

/// 起動後の最初の確立は「置き換えなし」、次の`sid`は「置き換えあり」を、1回だけ伝える。
#[test]
fn each_established_session_is_told_once_with_whether_it_replaced_another() {
    let mut link = Fixture::new();
    link.hello(10, 1, 100);
    assert_eq!(begins(&link.take_calls()), [false]);
    assert_eq!(link.play(10, 5), ADMITTED);

    link.hello(11, 1, 200);
    assert_eq!(begins(&link.take_calls()), [true]);
    // 最大の`id`を戻したので、旧sessionより小さい`id`も新しい指令になる。
    assert_eq!(link.play(11, 1), ADMITTED);
}

/// 再送と断った`hello`では、入れ替わりを伝えず、最大の`id`も戻さない。
#[test]
fn a_replayed_or_refused_hello_changes_no_session() {
    let mut link = Fixture::new();
    link.hello(10, 1, 100);
    link.hello(11, 1, 200);
    assert_eq!(link.play(11, 5), ADMITTED);
    link.take_calls();

    let outcomes = [(11, 1), (11, 2), (10, 1)].map(|(sid, id)| link.hello(sid, id, 300).outcome);
    assert_eq!(
        outcomes,
        [
            HelloOutcome::Replayed,
            HelloOutcome::Rejected(PiRejection::InvalidPayload),
            HelloOutcome::Rejected(PiRejection::StaleSession),
        ]
    );
    assert_eq!(begins(&link.take_calls()), [false; 0]);
    assert_ne!(link.play(11, 5), ADMITTED);
}

/// 首が済むまでACKを返さず、済んだ後の再送で、確立したときのACKを返す。
#[test]
fn the_hello_is_acknowledged_only_after_the_servo_is_done() {
    let mut link = Fixture::new();
    link.hello(10, 1, 100);
    link.servo.is_done.set(false);
    let established = link.hello(11, 7, 200);
    assert!(matches!(
        established.outcome,
        HelloOutcome::Established { sid: 11, .. }
    ));
    assert_eq!(established.reply, None);
    assert_eq!(link.hello(11, 7, 300).reply, None);

    link.servo.is_done.set(true);
    let replayed = link.hello(11, 7, 400);
    assert_eq!(replayed.outcome, HelloOutcome::Replayed);
    let Some(Message::Ack(ack)) = replayed.reply else {
        panic!("the replay must be acknowledged");
    };
    assert_eq!(
        (ack.reply_sid, ack.reply_to, ack.status),
        (11, 7, AckStatus::Ok)
    );
}

/// 首の口が無くても、`hello`にACKを返し、見張りを始め、最大の`id`を戻す。
#[test]
fn without_a_servo_the_session_still_changes_and_is_acknowledged() {
    let mut link = Fixture::new();
    let hello = |link: &mut Fixture, sid, now_ms| {
        let mut receive = link.receive();
        receive.servo = None;
        receive.on_hello(sid, 1, now_ms, |_| {})
    };
    assert!(is_ok_ack(&hello(&mut link, 10, 100)));
    let until = 100 + u64::from(TEST_LINK_MS);
    assert_eq!(link.link_watch.alive_until_ms(), Some(until));
    assert_eq!(link.play(10, 5), ADMITTED);

    assert!(is_ok_ack(&hello(&mut link, 11, 200)));
    assert_eq!(link.play(11, 1), ADMITTED);

    let replayed = hello(&mut link, 11, 300);
    assert_eq!(replayed.outcome, HelloOutcome::Replayed);
    assert!(is_ok_ack(&replayed));
    assert_eq!(link.take_calls(), []);
}
