//! `Daemon`のtest。実portは開かず、台本どおりに振る舞うfake transportを注入する。
//!
//! ここで閉じるのは、受け入れ条件1のうち**表情と、時間でneutralへ戻ること**である。
//! 首の動き（`PROTO-TBD-008`）と、Pi実機での確認は閉じない。

use core::time::Duration;
use std::collections::VecDeque;
use std::io;
use std::num::NonZeroU64;

use deskcat_core::protocol::{
    Ack, AckStatus, Boot, DisplayStatus, Envelope, ErrorCode, ExpressionName, Frame, HeadTouched,
    HelloReason, Message, ProtocolCounters, SensorStatus, ServoStatus, Status, decode_line,
    encode_line, limits,
};
use deskcatd::daemon::{
    Daemon, EXIT_FATAL, EXIT_SESSION_REDO, ExitReason, ExpressionProbe, HELLO_RETRY_LIMIT,
    Identity, PING_INTERVAL_MS, RESUME_LIMIT, STATUS_RETRY_LIMIT, Step,
};
use deskcatd::domain::{
    Companion, Config as CompanionConfig, Expression, LOCAL_SPEECH_LINES, LocalMinutes, Millis,
    Mind, Timing,
};
use deskcatd::expression_sync::{SILENT_RETRY_LIMIT, TRANSIENT_RETRY_LIMIT};
use deskcatd::motion::{MOTION_CONFIG, MotionConfig, MotionSpec};
use deskcatd::serial::{
    ConnectionState, DuplicatePolicy, PeerSession, SerialConfig, Session, StopReason, Transport,
};

const PI_SID: u32 = 1000;
const ESP_SID: u32 = 2000;

#[derive(Default)]
struct Fake {
    reads: VecDeque<io::Result<Vec<u8>>>,
    written: Vec<u8>,
}

impl Transport for Fake {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self.reads.pop_front() {
            Some(Ok(bytes)) => {
                let n = bytes.len().min(buf.len());
                buf[..n].copy_from_slice(&bytes[..n]);
                if n < bytes.len() {
                    self.reads.push_front(Ok(bytes[n..].to_vec()));
                }
                Ok(n)
            }
            Some(Err(err)) => Err(err),
            None => Err(io::Error::from(io::ErrorKind::WouldBlock)),
        }
    }

    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.written.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Fake {
    fn feed(&mut self, message: Message, sid: u32, id: u32) {
        let frame = Frame::new(
            Envelope {
                v: limits::PROTOCOL_VERSION,
                sid,
                id,
                ts_ms: 1,
            },
            message,
        );
        let line = encode_line(&frame).expect("encodeできる");
        self.reads.push_back(Ok(line.into_bytes()));
    }

    fn sent(&mut self) -> Vec<Frame> {
        let text = String::from_utf8(core::mem::take(&mut self.written)).expect("UTF-8である");
        text.lines()
            .map(|line| decode_line(line).expect("復元できる"))
            .collect()
    }
}

fn ack(reply_to: u32, status: AckStatus, code: Option<ErrorCode>) -> Message {
    Message::Ack(Ack {
        reply_sid: PI_SID,
        reply_to,
        status,
        code,
        detail: None,
    })
}

fn boot() -> Message {
    Message::Boot(Boot {
        firmware: "0.1.0".to_owned(),
        board: "esp32".to_owned(),
        reset_reason: "power_on".to_owned(),
    })
}

fn status(expression: &str) -> Message {
    Message::Status(Box::new(Status {
        firmware: "0.1.0".to_owned(),
        reset_reason: "power_on".to_owned(),
        display: DisplayStatus {
            state: "ready".to_owned(),
            expression: expression.to_owned(),
        },
        servo: ServoStatus {
            state: "disabled".to_owned(),
            limiter: None,
        },
        sensors: SensorStatus {
            touch: "unknown".to_owned(),
            acceleration: "unknown".to_owned(),
            environment: "unknown".to_owned(),
        },
        protocol: ProtocolCounters::default(),
    }))
}

fn daemon() -> Daemon {
    daemon_with(Timing::MVP)
}

fn daemon_with(timing: Timing) -> Daemon {
    let config = SerialConfig::new("/dev/simulated", 115_200).expect("設定は妥当である");
    let policy = DuplicatePolicy::new(8, Duration::from_secs(1)).expect("0ではない");
    Daemon::new(
        Session::new(config, PI_SID),
        PeerSession::new(policy),
        Mind::new(timing, Millis(0)),
        Identity {
            host: "deskcatd".to_owned(),
            version: "0.1.0".to_owned(),
        },
    )
}

/// 読む台本が尽きるまで回し、送信queueが空くまで数周足す。`Continue`以外が出たらそこで返す。
///
/// `Session::pump_write`は1周に1件のmessageしか書かない。
fn run(d: &mut Daemon, t: &mut Fake, now: u64) -> Step {
    let mut idle = 0;
    while idle < 4 {
        if t.reads.is_empty() {
            idle += 1;
        }
        let step = d.step(t, now);
        if step != Step::Continue {
            return step;
        }
    }
    Step::Continue
}

fn step_code(step: Step) -> u8 {
    match step {
        Step::Exit(reason) => reason.exit_code(),
        other => panic!("終了ではない: {other:?}"),
    }
}

fn find_id(frames: &[Frame], pick: impl Fn(&Message) -> bool) -> Option<u32> {
    frames
        .iter()
        .find(|f| pick(&f.message))
        .map(|f| f.envelope.id)
}

fn expressions(frames: &[Frame]) -> Vec<ExpressionName> {
    frames
        .iter()
        .filter_map(|f| match &f.message {
            Message::SetExpression(e) => Some(e.name),
            _ => None,
        })
        .collect()
}

/// `boot`→`get_status`→`status`まで進める。`status`の表情を`shown`にする。
fn established(shown: &str) -> (Daemon, Fake) {
    established_with(daemon(), shown)
}

fn established_with(mut d: Daemon, shown: &str) -> (Daemon, Fake) {
    let mut t = Fake::default();
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 0), Step::Continue);
    let sent = t.sent();
    let hello = sent
        .iter()
        .find_map(|f| match &f.message {
            Message::Hello(h) => Some(h.clone()),
            _ => None,
        })
        .expect("helloを送る");
    assert_eq!(hello.reason, HelloReason::Startup);

    // 通常の起動順では、helloのACKはbootより先に届く。ESP32のsidが未承認なので受理されない（§6）。
    let hello_id = find_id(&sent, |m| matches!(m, Message::Hello(_))).expect("hello");
    t.feed(ack(hello_id, AckStatus::Ok, None), ESP_SID, 90);
    t.feed(boot(), ESP_SID, 1);
    assert_eq!(run(&mut d, &mut t, 10), Step::Continue);
    let sent = t.sent();
    let get_status =
        find_id(&sent, |m| matches!(m, Message::GetStatus)).expect("確立の後にget_statusを送る");
    t.feed(ack(get_status, AckStatus::Ok, None), ESP_SID, 2);
    t.feed(status(shown), ESP_SID, 3);
    assert_eq!(run(&mut d, &mut t, 20), Step::Continue);
    (d, t)
}

#[test]
fn speech_candidates_satisfy_protocol_bounds_and_control_rules() {
    for line in LOCAL_SPEECH_LINES {
        let message = Message::ShowText(deskcat_core::protocol::ShowText {
            text: (*line).to_owned(),
            duration_ms: u32::MAX,
        });
        assert!(line.len() <= limits::MAX_TEXT_BYTES);
        assert!(!line.chars().any(char::is_control));
        assert!(message.check_bounds().is_ok());
        let frame = Frame::new(
            Envelope {
                v: limits::PROTOCOL_VERSION,
                sid: u32::MAX,
                id: u32::MAX,
                ts_ms: u64::MAX,
            },
            message,
        );
        assert!(
            encode_line(&frame).is_ok(),
            "最大幅のenvelopeでもlineへ収まる"
        );
    }
}

#[test]
fn speech_follows_expression_and_busy_is_counted_without_blocking_expression() {
    let (mut d, mut t) = established("neutral");
    let _ = t.sent();
    assert!(d.speech_ready());
    d.queue_speech(LOCAL_SPEECH_LINES[0], 200, NonZeroU64::new(200).unwrap());
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        4,
    );
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let sent = t.sent();
    assert_eq!(command_order(&sent), ["set_expression", "show_text"]);
    let expression_id = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).unwrap();
    let text_id = find_id(&sent, |m| matches!(m, Message::ShowText(_))).unwrap();
    assert!(
        matches!(&sent[1].message, Message::ShowText(text) if text.text == LOCAL_SPEECH_LINES[0] && text.duration_ms == 200)
    );
    assert!(!d.speech_ready(), "ACK待ちの間は次の候補を消費しない");

    t.feed(
        ack(text_id, AckStatus::Rejected, Some(ErrorCode::Busy)),
        ESP_SID,
        5,
    );
    t.feed(ack(expression_id, AckStatus::Ok, None), ESP_SID, 6);
    assert_eq!(run(&mut d, &mut t, 110), Step::Continue);
    assert_eq!(d.counters().show_text_transient_rejections, 1);
    assert!(d.speech_ready(), "busyの後は次の間隔で候補を出せる");
    let interval = NonZeroU64::new(200).unwrap();
    assert!(t.sent().is_empty());
    d.queue_speech(LOCAL_SPEECH_LINES[1], 200, interval);
    assert_eq!(run(&mut d, &mut t, 299), Step::Continue);
    assert!(t.sent().is_empty(), "前の送信から最短間隔までは保留する");
    assert_eq!(run(&mut d, &mut t, 300), Step::Continue);
    let sent = t.sent();
    let next_text_id = find_id(&sent, |m| matches!(m, Message::ShowText(_))).unwrap();
    t.feed(ack(next_text_id, AckStatus::Ok, None), ESP_SID, 7);
    assert_eq!(run(&mut d, &mut t, 310), Step::Continue);
    assert_eq!(d.counters().show_text_accepted, 1);
}

#[test]
fn stale_speech_ack_is_counted_and_resumes_session() {
    let (mut d, mut t) = established("neutral");
    let _ = t.sent();
    d.queue_speech(LOCAL_SPEECH_LINES[0], 200, NonZeroU64::new(200).unwrap());
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let sent = t.sent();
    let text_id = find_id(&sent, |m| matches!(m, Message::ShowText(_))).unwrap();
    t.feed(
        ack(text_id, AckStatus::Rejected, Some(ErrorCode::StaleSession)),
        ESP_SID,
        4,
    );
    assert_eq!(run(&mut d, &mut t, 110), Step::Continue);
    assert_eq!(d.counters().show_text_stale_sessions, 1);
    assert_eq!(d.counters().resumes, 1);
    assert_eq!(command_order(&t.sent()), ["hello"]);
    assert!(!d.speech_ready());
}

#[test]
fn speech_rejections_and_silence_are_classified_and_stop_repeated_sends() {
    let (mut d, mut t) = established("neutral");
    let _ = t.sent();
    d.queue_speech(LOCAL_SPEECH_LINES[0], 200, NonZeroU64::new(200).unwrap());
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let sent = t.sent();
    let text_id = find_id(&sent, |m| matches!(m, Message::ShowText(_))).unwrap();
    t.feed(
        ack(
            text_id,
            AckStatus::Rejected,
            Some(ErrorCode::HardwareUnavailable),
        ),
        ESP_SID,
        4,
    );
    assert_eq!(run(&mut d, &mut t, 110), Step::Continue);
    assert_eq!(d.counters().show_text_fixed_rejections, 1);
    assert!(!d.speech_ready());
    assert!(t.sent().is_empty());

    let (mut d, mut t) = established("neutral");
    let _ = t.sent();
    d.queue_speech(LOCAL_SPEECH_LINES[0], 200, NonZeroU64::new(200).unwrap());
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let first = t.sent();
    let text_id = find_id(&first, |m| matches!(m, Message::ShowText(_))).unwrap();
    for now in [1_000, 2_000, 3_000, 4_000] {
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
        for frame in t.sent() {
            if let Message::ShowText(_) = frame.message {
                assert_eq!(frame.envelope.id, text_id, "再送は同じidを使う");
            }
        }
    }
    assert_eq!(d.counters().show_text_no_response, 1);
    assert!(!d.speech_ready());
}

#[test]
fn invalid_speech_is_rejected_before_send() {
    let (mut d, mut t) = established("neutral");
    let _ = t.sent();
    d.queue_speech("line\nsecond", 200, NonZeroU64::new(200).unwrap());
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    assert_eq!(d.counters().show_text_input_faults, 1);
    assert!(t.sent().is_empty());

    let (mut d, mut t) = established("neutral");
    let _ = t.sent();
    let too_long = Box::leak("a".repeat(limits::MAX_TEXT_BYTES + 1).into_boxed_str());
    d.queue_speech(too_long, 200, NonZeroU64::new(200).unwrap());
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    assert_eq!(d.counters().show_text_input_faults, 1);
    assert!(t.sent().is_empty());
}

#[test]
fn a_touch_sends_happy_and_time_returns_it_to_neutral() {
    let (mut d, mut t) = established("neutral");
    let _ = t.sent();

    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        4,
    );
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let sent = t.sent();
    assert_eq!(expressions(&sent), [ExpressionName::Happy]);
    let id = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).expect("送った");
    assert!(
        sent.iter()
            .all(|f| !matches!(f.message, Message::SetExpression(ref e) if e.transition_ms != 0)),
        "transition_msは0"
    );

    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 5);
    assert_eq!(run(&mut d, &mut t, 150), Step::Continue);
    assert!(expressions(&t.sent()).is_empty(), "ACK済みなので送らない");

    // 保つ時間（3000 ms）が過ぎる。
    assert_eq!(run(&mut d, &mut t, 3_200), Step::Continue);
    assert_eq!(expressions(&t.sent()), [ExpressionName::Neutral]);
    assert_eq!(d.counters().motions_not_sent, 1, "首の動きは送らない");
}

/// 最後に送った`set_expression`のid。
fn last_expression_id(frames: &[Frame]) -> u32 {
    frames
        .iter()
        .rev()
        .find(|f| matches!(f.message, Message::SetExpression(_)))
        .expect("set_expressionを送った")
        .envelope
        .id
}

#[test]
fn the_probe_sends_only_set_expression_alternating_with_neutral_and_never_play_motion() {
    let d = daemon().with_expression_probe(ExpressionProbe {
        expression: Expression::Happy,
        interval_ms: NonZeroU64::new(1_000).expect("0ではない"),
    });
    let (mut d, mut t) = established_with(d, "neutral");
    let mut all = t.sent();
    // 確立の直後に、最初のhappyが出ている。ACKを返してから周期を回す。
    let first = last_expression_id(&all);
    t.feed(ack(first, AckStatus::Ok, None), ESP_SID, 400);
    let mut now = 100;
    // 切り替えは1000 msごと。間のACKで、1件ずつ送る。
    for _ in 0..4 {
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
        let sent = t.sent();
        if sent
            .iter()
            .any(|f| matches!(f.message, Message::SetExpression(_)))
        {
            let id = last_expression_id(&sent);
            t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 500 + id);
        }
        all.extend(sent);
        now += 1_000;
    }
    assert_eq!(run(&mut d, &mut t, now), Step::Continue);
    all.extend(t.sent());
    let names = expressions(&all);
    for (i, name) in names.iter().enumerate() {
        let want = if i % 2 == 0 {
            ExpressionName::Happy
        } else {
            ExpressionName::Neutral
        };
        assert_eq!(*name, want, "{i}番目: happyとneutralの交互");
    }
    assert!(expressions(&all).len() >= 3, "繰り返し送る");
    assert!(
        all.iter()
            .all(|f| !matches!(f.message, Message::PlayMotion(_))),
        "play_motionは送らない"
    );
}

#[test]
fn the_probe_waits_for_the_session_and_sends_nothing_by_default() {
    let mut d = daemon().with_expression_probe(ExpressionProbe {
        expression: Expression::Happy,
        interval_ms: NonZeroU64::new(1_000).expect("0ではない"),
    });
    let mut t = Fake::default();
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 5_000), Step::Continue);
    assert!(expressions(&t.sent()).is_empty(), "statusの前は送らない");

    // 引数なしは何も足さない。
    let (mut plain, mut pt) = established("neutral");
    let _ = pt.sent();
    assert_eq!(run(&mut plain, &mut pt, 10_000), Step::Continue);
    assert!(expressions(&pt.sent()).is_empty());
}

#[test]
fn only_one_set_expression_is_in_flight_and_the_latest_is_sent_after_the_ack() {
    let (mut d, mut t) = established("neutral");
    let _ = t.sent();

    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        4,
    );
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let first = t.sent();
    assert_eq!(expressions(&first), [ExpressionName::Happy]);
    let id = find_id(&first, |m| matches!(m, Message::SetExpression(_))).expect("送った");

    t.feed(Message::Tapped, ESP_SID, 5);
    assert_eq!(run(&mut d, &mut t, 200), Step::Continue);
    assert_eq!(d.counters().tapped_received, 1);
    assert!(expressions(&t.sent()).is_empty(), "応答待ちの間は送らない");

    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 6);
    assert_eq!(run(&mut d, &mut t, 250), Step::Continue);
    assert_eq!(expressions(&t.sent()), [ExpressionName::Surprised]);
    assert_eq!(
        d.peer_counters().unmatched_acks,
        0,
        "古い追跡を外さないので、ACKは不一致にならない"
    );
}

#[test]
fn one_tap_sends_surprised_without_motion() {
    let (mut d, mut t) = established("neutral");
    let _ = t.sent();

    t.feed(Message::Tapped, ESP_SID, 4);
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    assert_eq!(expressions(&t.sent()), [ExpressionName::Surprised]);
    assert_eq!(d.counters().tapped_received, 1);
    assert_eq!(d.counters().motions_not_sent, 0);
}

#[test]
fn nothing_is_sent_before_the_status_arrives() {
    let mut d = daemon();
    let mut t = Fake::default();
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 0), Step::Continue);
    t.feed(boot(), ESP_SID, 1);
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        2,
    );
    assert_eq!(run(&mut d, &mut t, 10), Step::Continue);
    assert!(
        expressions(&t.sent()).is_empty(),
        "表示が分かるまで送らない"
    );
}

#[test]
fn a_status_that_differs_from_the_desired_expression_is_corrected() {
    // process起動直後の欲しい表情はNeutralである。ESP32がHappyを出していれば戻す（§10.1手順6〜7）。
    let (d, mut t) = established("happy");
    assert_eq!(expressions(&t.sent()), [ExpressionName::Neutral]);
    assert_eq!(d.connection_state(), ConnectionState::Connected);
}

#[test]
fn a_second_boot_with_another_sid_asks_for_a_restart() {
    let (mut d, mut t) = established("neutral");
    t.feed(boot(), ESP_SID + 1, 1);
    let step = run(&mut d, &mut t, 500);
    assert_eq!(step, Step::Exit(ExitReason::EspRebooted));
    assert_eq!(ExitReason::EspRebooted.exit_code(), EXIT_SESSION_REDO);
}

#[test]
fn a_replayed_boot_does_not_restart() {
    let (mut d, mut t) = established("neutral");
    t.feed(boot(), ESP_SID, 1);
    assert_eq!(run(&mut d, &mut t, 500), Step::Continue);
}

#[test]
fn stale_session_on_a_command_resumes_with_a_startup_hello_and_a_new_id() {
    // ESP32がPiのhelloを受けていない（または再起動してPiのsidを失った）。
    let mut d = daemon();
    let mut t = Fake::default();
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 0), Step::Continue);
    let first_hello = find_id(&t.sent(), |m| matches!(m, Message::Hello(_))).expect("hello");

    t.feed(ack(first_hello, AckStatus::Ok, None), ESP_SID, 90);
    t.feed(boot(), ESP_SID, 1);
    assert_eq!(run(&mut d, &mut t, 10), Step::Continue);
    let get_status = find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).expect("get_status");

    t.feed(
        ack(
            get_status,
            AckStatus::Rejected,
            Some(ErrorCode::StaleSession),
        ),
        ESP_SID,
        2,
    );
    assert_eq!(run(&mut d, &mut t, 20), Step::Continue, "終了しない");
    let sent = t.sent();
    let resumed = sent
        .iter()
        .find_map(|f| match &f.message {
            Message::Hello(h) => Some((f.envelope.sid, f.envelope.id, h.reason)),
            _ => None,
        })
        .expect("helloを送り直す");
    assert_eq!(resumed.0, PI_SID, "sidは選び直さない");
    assert_ne!(resumed.1, first_hello, "新しいid");
    assert_eq!(resumed.2, HelloReason::Startup);
    assert_eq!(d.counters().resumes, 1);

    // helloが受理され、get_statusとstatusを経て表情を送れるようになる。
    t.feed(ack(resumed.1, AckStatus::Ok, None), ESP_SID, 3);
    assert_eq!(run(&mut d, &mut t, 30), Step::Continue);
    let get_status = find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).expect("再び要求する");
    t.feed(ack(get_status, AckStatus::Ok, None), ESP_SID, 4);
    t.feed(status("neutral"), ESP_SID, 5);
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        6,
    );
    assert_eq!(run(&mut d, &mut t, 40), Step::Continue);
    assert_eq!(expressions(&t.sent()), [ExpressionName::Happy]);
}

#[test]
fn resuming_more_than_the_limit_asks_for_a_restart() {
    let mut d = daemon();
    let mut t = Fake::default();
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 0), Step::Continue);
    let hello_id = find_id(&t.sent(), |m| matches!(m, Message::Hello(_))).expect("hello");
    t.feed(ack(hello_id, AckStatus::Ok, None), ESP_SID, 90);
    t.feed(boot(), ESP_SID, 1);
    assert_eq!(run(&mut d, &mut t, 10), Step::Continue);

    let mut step = Step::Continue;
    for round in 0..=RESUME_LIMIT {
        let sent = t.sent();
        let get_status = find_id(&sent, |m| matches!(m, Message::GetStatus)).expect("要求する");
        t.feed(
            ack(
                get_status,
                AckStatus::Rejected,
                Some(ErrorCode::StaleSession),
            ),
            ESP_SID,
            10 + round,
        );
        step = run(&mut d, &mut t, 20 + u64::from(round));
        if step != Step::Continue {
            break;
        }
        let hello = find_id(&t.sent(), |m| matches!(m, Message::Hello(_))).expect("再開のhello");
        t.feed(ack(hello, AckStatus::Ok, None), ESP_SID, 100 + round);
        assert_eq!(run(&mut d, &mut t, 30 + u64::from(round)), Step::Continue);
    }
    assert_eq!(step, Step::Exit(ExitReason::ResumeExhausted));
}

#[test]
fn exit_codes_follow_the_documented_table() {
    assert_eq!(
        ExitReason::SessionStopped(StopReason::IdSpaceExhausted).exit_code(),
        EXIT_SESSION_REDO
    );
    // I/Oの致命的なerrorも、再接続せずに再起動で扱う。
    assert_eq!(
        ExitReason::SessionStopped(StopReason::Fatal).exit_code(),
        EXIT_SESSION_REDO
    );
    assert_eq!(ExitReason::LinkLost.exit_code(), EXIT_SESSION_REDO);
    assert_eq!(ExitReason::GetStatusRejected(None).exit_code(), EXIT_FATAL);
    assert_eq!(
        ExitReason::HelloRetryExhausted.exit_code(),
        EXIT_SESSION_REDO
    );
    assert_eq!(ExitReason::StatusUnanswered.exit_code(), EXIT_SESSION_REDO);
    assert_eq!(ExitReason::HelloRejected(None).exit_code(), EXIT_FATAL);
    assert_eq!(ExitReason::HelloUnsendable.exit_code(), EXIT_FATAL);
    assert_eq!(ExitReason::ResumeExhausted.exit_code(), EXIT_SESSION_REDO);
}

#[test]
fn a_fatal_io_error_stops_the_daemon() {
    let (mut d, mut t) = established("neutral");
    t.reads
        .push_back(Err(io::Error::from(io::ErrorKind::PermissionDenied)));
    assert_eq!(
        d.step(&mut t, 50),
        Step::Exit(ExitReason::SessionStopped(StopReason::Fatal))
    );
}

#[test]
fn an_unanswered_set_expression_is_resent_with_the_same_id_then_replaced_with_a_new_one() {
    // 既定のACK timeoutは500 ms、再送は1回（`RetryPolicy::provisional`）。
    let (mut d, mut t) = established("neutral");
    let _ = t.sent();
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        4,
    );
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let first = find_id(&t.sent(), |m| matches!(m, Message::SetExpression(_))).expect("送った");

    // timeout後、同じidで再送する。
    assert_eq!(run(&mut d, &mut t, 700), Step::Continue);
    let resent = find_id(&t.sent(), |m| matches!(m, Message::SetExpression(_))).expect("再送した");
    assert_eq!(resent, first);

    // 再送予算を使い切って取り下げる。表示は分からなくなり、新しいidで送り直す。
    assert_eq!(run(&mut d, &mut t, 1_300), Step::Continue);
    let again = find_id(&t.sent(), |m| matches!(m, Message::SetExpression(_))).expect("送り直した");
    assert_ne!(again, first);
    assert_eq!(d.counters().set_expression_gave_up, 1);
}

/// 書き出されたframeのうち、ACK以外（command）の種類の並び。
fn command_order(frames: &[Frame]) -> Vec<&'static str> {
    frames
        .iter()
        .filter(|f| !matches!(f.message, Message::Ack(_)))
        .map(|f| f.message.type_str())
        .collect()
}

#[test]
fn the_hello_is_the_first_command_on_the_wire_even_when_the_boot_arrives_first() {
    // §5.1: helloは、Piがprocessを起動した直後に、他のcommandより先に一度送る。
    // Piが起動する前にESP32が出した`boot`が、portに残っている。
    let mut d = daemon();
    let mut t = Fake::default();
    t.feed(boot(), ESP_SID, 1);
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 0), Step::Continue);
    let sent = t.sent();
    // `boot`へのACKはcommandではないので、helloの前後どちらでもよい。commandはhelloが最初である。
    assert_eq!(command_order(&sent), ["hello", "get_status"]);
}

#[test]
fn a_boot_that_arrives_before_the_hello_is_sent_does_not_double_the_hello() {
    let mut d = daemon();
    let mut t = Fake::default();
    t.feed(boot(), ESP_SID, 1);
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 0), Step::Continue);
    let sent = t.sent();
    let get_status = find_id(&sent, |m| matches!(m, Message::GetStatus)).expect("get_status");
    let hello = find_id(&sent, |m| matches!(m, Message::Hello(_))).expect("hello");

    // ESP32は、wireの順に応答する。helloを受理し、get_statusへ`ok`とstatusを返す。
    // helloのACKは`boot`の後に届くが、最初の確立では`PeerSession`がhelloの待ちを残している。
    t.feed(ack(hello, AckStatus::Ok, None), ESP_SID, 2);
    t.feed(ack(get_status, AckStatus::Ok, None), ESP_SID, 3);
    t.feed(status("neutral"), ESP_SID, 4);
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        5,
    );
    assert_eq!(run(&mut d, &mut t, 20), Step::Continue);
    let sent = t.sent();
    assert!(
        hello_ids(&sent).is_empty(),
        "helloは1つだけ。ACKは残した待ちと相関する"
    );
    assert_eq!(d.peer_counters().unmatched_acks, 0);
    assert_eq!(d.counters().resumes, 0);
    assert_eq!(expressions(&sent), [ExpressionName::Happy]);
}

#[test]
fn a_stale_set_expression_is_sent_again_after_the_session_is_resumed() {
    let (mut d, mut t) = established("neutral");
    let _ = t.sent();
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        4,
    );
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let id = find_id(&t.sent(), |m| matches!(m, Message::SetExpression(_))).expect("送った");

    t.feed(
        ack(id, AckStatus::Rejected, Some(ErrorCode::StaleSession)),
        ESP_SID,
        5,
    );
    assert_eq!(run(&mut d, &mut t, 110), Step::Continue);
    let hello = find_id(&t.sent(), |m| matches!(m, Message::Hello(_))).expect("再開のhello");
    assert_eq!(
        d.counters().set_expression_rejected,
        0,
        "内容の拒否ではない"
    );

    t.feed(ack(hello, AckStatus::Ok, None), ESP_SID, 6);
    assert_eq!(run(&mut d, &mut t, 120), Step::Continue);
    let get_status = find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).expect("要求");
    t.feed(ack(get_status, AckStatus::Ok, None), ESP_SID, 7);
    t.feed(status("neutral"), ESP_SID, 8);
    assert_eq!(run(&mut d, &mut t, 130), Step::Continue);
    assert_eq!(expressions(&t.sent()), [ExpressionName::Happy]);
}

#[test]
fn a_startup_hello_rejected_as_invalid_payload_is_terminal() {
    // §5.1の拒否code表: `invalid_payload`は終端。同じsidのままcommandを送らず、processを再起動する。
    let mut d = daemon();
    let mut t = Fake::default();
    t.feed(boot(), ESP_SID, 1);
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 0), Step::Continue);
    let hello = find_id(&t.sent(), |m| matches!(m, Message::Hello(_))).expect("hello");
    let _ = t.sent();

    t.feed(
        ack(hello, AckStatus::Rejected, Some(ErrorCode::InvalidPayload)),
        ESP_SID,
        2,
    );
    let step = run(&mut d, &mut t, 10);
    assert_eq!(
        step,
        Step::Exit(ExitReason::HelloRejected(Some(ErrorCode::InvalidPayload)))
    );
    assert_eq!(step_code(step), EXIT_FATAL);
    assert!(
        find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).is_none(),
        "同じsidのまま、stateを取り直さない"
    );
}

/// `boot`→`get_status`まで進め、`get_status`のidを返す。
fn asked_for_status() -> (Daemon, Fake, u32) {
    let mut d = daemon();
    let mut t = Fake::default();
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 0), Step::Continue);
    let hello = find_id(&t.sent(), |m| matches!(m, Message::Hello(_))).expect("hello");
    t.feed(ack(hello, AckStatus::Ok, None), ESP_SID, 90);
    t.feed(boot(), ESP_SID, 1);
    assert_eq!(run(&mut d, &mut t, 10), Step::Continue);
    let id = find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).expect("get_status");
    (d, t, id)
}

#[test]
fn a_get_status_rejected_for_another_reason_is_asked_again_later() {
    let (mut d, mut t, id) = asked_for_status();
    t.feed(
        ack(id, AckStatus::Rejected, Some(ErrorCode::RateLimited)),
        ESP_SID,
        2,
    );
    assert_eq!(run(&mut d, &mut t, 20), Step::Continue);
    assert!(
        find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).is_none(),
        "理由が解ける時間を待つ"
    );
    assert_eq!(run(&mut d, &mut t, 700), Step::Continue);
    let again = find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).expect("送り直す");
    assert_ne!(again, id);
    assert_eq!(d.counters().resumes, 0, "helloは送り直さない");
}

#[test]
fn a_status_that_never_follows_the_ack_is_asked_for_again() {
    let (mut d, mut t, id) = asked_for_status();
    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 2);
    assert_eq!(run(&mut d, &mut t, 20), Step::Continue);
    assert!(find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).is_none());
    assert_eq!(run(&mut d, &mut t, 700), Step::Continue);
    let again = find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).expect("送り直す");
    assert_ne!(again, id);

    // 届けば、以後は待たない。
    t.feed(ack(again, AckStatus::Ok, None), ESP_SID, 3);
    t.feed(status("neutral"), ESP_SID, 4);
    assert_eq!(run(&mut d, &mut t, 710), Step::Continue);
    assert_eq!(run(&mut d, &mut t, 5_000), Step::Continue);
    assert!(find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).is_none());
}

// ---- 表のセルごとのtest（`daemon.rs`のmodule docの表） ----

fn rejected(reply_to: u32, code: ErrorCode) -> Message {
    ack(reply_to, AckStatus::Rejected, Some(code))
}

/// `boot`が先に届いた状態で、`hello`を送った直後。`hello`のidを返す。
fn hello_pending_after_boot() -> (Daemon, Fake, u32) {
    let mut d = daemon();
    let mut t = Fake::default();
    t.feed(boot(), ESP_SID, 1);
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 0), Step::Continue);
    let hello = find_id(&t.sent(), |m| matches!(m, Message::Hello(_))).expect("hello");
    (d, t, hello)
}

/// `hello`が終端として終了する拒否code（`stale_session`と`rate_limited`を除く9つ）。
const HELLO_FATAL_CODES: [ErrorCode; 9] = [
    ErrorCode::InvalidPayload,
    ErrorCode::Busy,
    ErrorCode::DuplicateExpired,
    ErrorCode::UnsupportedVersion,
    ErrorCode::UnknownType,
    ErrorCode::InvalidEnvelope,
    ErrorCode::OutOfRange,
    ErrorCode::LineTooLong,
    ErrorCode::HardwareUnavailable,
];

#[test]
fn cell_hello_rate_limited_is_resent_with_the_same_id_after_the_cooldown() {
    let (mut d, mut t, hello) = hello_pending_after_boot();
    t.feed(rejected(hello, ErrorCode::RateLimited), ESP_SID, 2);
    assert_eq!(run(&mut d, &mut t, 20), Step::Continue);
    assert!(
        t.sent()
            .iter()
            .all(|f| !matches!(f.message, Message::Hello(_))),
        "cooldownの間は再送しない"
    );
    assert_eq!(run(&mut d, &mut t, 700), Step::Continue);
    let resent: Vec<_> = t
        .sent()
        .into_iter()
        .filter(|f| matches!(f.message, Message::Hello(_)))
        .collect();
    assert_eq!(resent.len(), 1);
    assert_eq!(resent[0].envelope.id, hello, "同じ(sid, id)");
    assert_eq!(resent[0].envelope.sid, PI_SID);

    // 受理されれば、stateの取得へ進む。
    t.feed(ack(hello, AckStatus::Ok, None), ESP_SID, 3);
    assert_eq!(run(&mut d, &mut t, 710), Step::Continue);
    assert!(find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).is_some());
}

#[test]
fn cell_hello_rate_limited_budget_is_finite() {
    let (mut d, mut t, hello) = hello_pending_after_boot();
    let mut now = 0;
    for round in 0..HELLO_RETRY_LIMIT {
        t.feed(rejected(hello, ErrorCode::RateLimited), ESP_SID, 10 + round);
        now += 700;
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
        now += 700;
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
        assert!(
            t.sent()
                .iter()
                .any(|f| matches!(f.message, Message::Hello(_))),
            "{round}回目の再送"
        );
    }
    t.feed(rejected(hello, ErrorCode::RateLimited), ESP_SID, 99);
    let step = run(&mut d, &mut t, now + 1);
    assert_eq!(step, Step::Exit(ExitReason::HelloRetryExhausted));
    assert_eq!(step_code(step), EXIT_SESSION_REDO);
}

#[test]
fn cell_hello_with_every_other_code_is_fatal() {
    for code in HELLO_FATAL_CODES {
        let (mut d, mut t, hello) = hello_pending_after_boot();
        t.feed(rejected(hello, code), ESP_SID, 2);
        let step = run(&mut d, &mut t, 20);
        assert_eq!(
            step,
            Step::Exit(ExitReason::HelloRejected(Some(code))),
            "{code:?}"
        );
        assert_eq!(step_code(step), EXIT_FATAL);
    }
}

#[test]
fn cell_hello_rejection_before_the_boot_is_lost_and_does_not_stop() {
    // 起動直後は、ESP32のsidが未承認である。拒否のcodeは届かない（module docの「起動直後のhelloの拒否は届かない」）。
    let mut d = daemon();
    let mut t = Fake::default();
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 0), Step::Continue);
    let hello = find_id(&t.sent(), |m| matches!(m, Message::Hello(_))).expect("hello");
    t.feed(rejected(hello, ErrorCode::StaleSession), ESP_SID, 1);
    assert_eq!(run(&mut d, &mut t, 10), Step::Continue, "届かない");
    assert_eq!(d.peer_counters().unapproved_hello_acks, 1);
    assert!(
        t.sent()
            .iter()
            .all(|f| !matches!(f.message, Message::Hello(_)))
    );
}

#[test]
fn cell_set_expression_with_a_transient_code_is_resent_after_the_cooldown() {
    for code in [
        ErrorCode::Busy,
        ErrorCode::RateLimited,
        ErrorCode::DuplicateExpired,
    ] {
        let (mut d, mut t) = established("neutral");
        let _ = t.sent();
        t.feed(
            Message::HeadTouched(HeadTouched { duration_ms: 700 }),
            ESP_SID,
            4,
        );
        assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
        let id = find_id(&t.sent(), |m| matches!(m, Message::SetExpression(_))).expect("送った");

        t.feed(rejected(id, code), ESP_SID, 5);
        assert_eq!(run(&mut d, &mut t, 110), Step::Continue);
        assert!(
            expressions(&t.sent()).is_empty(),
            "{code:?}: cooldownの間は送らない"
        );
        assert_eq!(run(&mut d, &mut t, 700), Step::Continue);
        let sent = t.sent();
        assert_eq!(expressions(&sent), [ExpressionName::Happy], "{code:?}");
        let again = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).expect("送り直す");
        assert_ne!(again, id, "{code:?}: 新しいid（§9）");
        assert_eq!(d.counters().set_expression_rejected, 0, "{code:?}");
        assert_eq!(d.counters().set_expression_retried_later, 1, "{code:?}");
    }
}

#[test]
fn cell_set_expression_transient_retries_are_finite() {
    let (mut d, mut t) = established("neutral");
    let _ = t.sent();
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        4,
    );
    let mut now = 100;
    assert_eq!(run(&mut d, &mut t, now), Step::Continue);
    let mut sent_count = 0;
    for round in 0..=TRANSIENT_RETRY_LIMIT {
        let id = find_id(&t.sent(), |m| matches!(m, Message::SetExpression(_))).expect("送った");
        sent_count += 1;
        t.feed(rejected(id, ErrorCode::Busy), ESP_SID, 10 + round);
        now += 100;
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
        now += 600;
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
    }
    // 上限を超えた。以後は、欲しい表情が変わるまで送らない。
    assert_eq!(sent_count, TRANSIENT_RETRY_LIMIT + 1);
    assert!(expressions(&t.sent()).is_empty());
    // 保つ時間（3000 ms）の内で、時間が過ぎても送らない（過ぎるとneutralへ戻る別の送信が起こる）。
    now += 100;
    assert!(now < 100 + 3_000);
    assert_eq!(run(&mut d, &mut t, now), Step::Continue);
    assert!(expressions(&t.sent()).is_empty());
}

#[test]
fn cell_set_expression_with_a_content_code_stops_until_the_desire_changes() {
    for code in [
        ErrorCode::UnsupportedVersion,
        ErrorCode::UnknownType,
        ErrorCode::InvalidEnvelope,
        ErrorCode::InvalidPayload,
        ErrorCode::OutOfRange,
        ErrorCode::LineTooLong,
        ErrorCode::HardwareUnavailable,
    ] {
        let (mut d, mut t) = established("neutral");
        let _ = t.sent();
        t.feed(
            Message::HeadTouched(HeadTouched { duration_ms: 700 }),
            ESP_SID,
            4,
        );
        assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
        let id = find_id(&t.sent(), |m| matches!(m, Message::SetExpression(_))).expect("送った");

        t.feed(rejected(id, code), ESP_SID, 5);
        assert_eq!(run(&mut d, &mut t, 110), Step::Continue);
        assert_eq!(run(&mut d, &mut t, 900), Step::Continue);
        assert!(expressions(&t.sent()).is_empty(), "{code:?}: 送り直さない");
        assert_eq!(d.counters().set_expression_rejected, 1, "{code:?}");
        assert_eq!(d.counters().set_expression_retried_later, 0, "{code:?}");
    }
}

// ---- link断と再開（再開に期限は持たない） ----

#[test]
fn a_disconnect_asks_for_a_restart_and_never_reconnects() {
    let (mut d, mut t) = established("neutral");
    t.reads.push_back(Ok(Vec::new())); // EOF
    let step = d.step(&mut t, 50);
    assert_eq!(step, Step::Exit(ExitReason::LinkLost));
    assert_eq!(step_code(step), EXIT_SESSION_REDO);
}

#[test]
fn a_fatal_io_error_asks_for_a_restart() {
    let (mut d, mut t) = established("neutral");
    t.reads
        .push_back(Err(io::Error::from(io::ErrorKind::PermissionDenied)));
    let step = d.step(&mut t, 50);
    assert_eq!(step_code(step), EXIT_SESSION_REDO);
}

#[test]
fn waiting_for_the_status_after_an_ok_ack_has_no_timeout_and_asks_again_with_new_ids() {
    // §5.6: Piは、応答のstatusを待つtimeoutを持たない。失敗として数えず、終了もしない。
    let (mut d, mut t, mut id) = asked_for_status();
    let mut ids = vec![id];
    let mut now = 10;
    for round in 0..(STATUS_RETRY_LIMIT * 3) {
        t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 100 + round);
        now += 100;
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
        now += 600;
        assert_eq!(run(&mut d, &mut t, now), Step::Continue, "{round}回目");
        assert_eq!(
            d.counters().status_reasked,
            u64::from(round) + 1,
            "送り直しを数える"
        );
        id = find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).expect("新しいidで要求する");
        assert!(!ids.contains(&id));
        ids.push(id);
    }
    assert_eq!(d.counters().resumes, 0);
}

#[test]
fn cell_hello_stale_session_is_a_sid_collision() {
    let (mut d, mut t, hello) = hello_pending_after_boot();
    t.feed(rejected(hello, ErrorCode::StaleSession), ESP_SID, 2);
    let step = run(&mut d, &mut t, 20);
    assert_eq!(step, Step::Exit(ExitReason::HelloCollided));
    assert_eq!(step_code(step), EXIT_SESSION_REDO);
}

// ---- 不変条件「`hello`は同時に1つだけ」: 再開の要求と`hello`の結果の交差 ----

/// `boot`が先に届いた状態で、`hello`と`get_status`を送った直後。両方のidを返す。
///
/// 以下の`invariant_*`の台本は、ESP32が`get_status`を`stale_session`で拒否するなど、wireの順どおりに
/// 応答すれば起こらない事象も含む。起こったときの状態機械（再開の見送りと`hello`の結果の交差）を固定する。
fn boot_first_with_ids() -> (Daemon, Fake, u32, u32) {
    let mut d = daemon();
    let mut t = Fake::default();
    t.feed(boot(), ESP_SID, 1);
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 0), Step::Continue);
    let sent = t.sent();
    let get_status = find_id(&sent, |m| matches!(m, Message::GetStatus)).expect("get_status");
    let hello = find_id(&sent, |m| matches!(m, Message::Hello(_))).expect("hello");
    (d, t, get_status, hello)
}

/// 書き出された`hello`のid（順）。
fn hello_ids(frames: &[Frame]) -> Vec<u32> {
    frames
        .iter()
        .filter(|f| matches!(f.message, Message::Hello(_)))
        .map(|f| f.envelope.id)
        .collect()
}

#[test]
fn invariant_a_resume_wanted_while_the_hello_is_pending_waits_for_its_rate_limited_resend() {
    let (mut d, mut t, get_status, hello) = boot_first_with_ids();
    // 先に送ったget_statusのstale拒否が届く。helloのACKはまだ無いので、再開は見送る。
    t.feed(rejected(get_status, ErrorCode::StaleSession), ESP_SID, 2);
    assert_eq!(run(&mut d, &mut t, 10), Step::Continue);
    assert!(hello_ids(&t.sent()).is_empty());
    // 続いて、helloが`rate_limited`で拒否される。新しいidのhelloを送らない。
    t.feed(rejected(hello, ErrorCode::RateLimited), ESP_SID, 3);
    assert_eq!(run(&mut d, &mut t, 20), Step::Continue);
    assert!(hello_ids(&t.sent()).is_empty(), "cooldownの間は送らない");
    // cooldownの後は、同じ(sid, id)の再送だけである。
    assert_eq!(run(&mut d, &mut t, 700), Step::Continue);
    assert_eq!(hello_ids(&t.sent()), [hello]);
    assert_eq!(d.counters().resumes, 0, "再開の回数を消費しない");
    // 受理されれば、見送りは解ける。余分なhelloは出ず、stateを取り直す。
    t.feed(ack(hello, AckStatus::Ok, None), ESP_SID, 4);
    assert_eq!(run(&mut d, &mut t, 710), Step::Continue);
    let sent = t.sent();
    assert!(hello_ids(&sent).is_empty());
    assert!(find_id(&sent, |m| matches!(m, Message::GetStatus)).is_some());
    assert_eq!(run(&mut d, &mut t, 5_000), Step::Continue);
    assert!(hello_ids(&t.sent()).is_empty(), "見送りは解けている");
    assert_eq!(d.counters().resumes, 0);
}

#[test]
fn invariant_a_resume_wanted_while_the_hello_is_pending_ends_with_the_retry_budget() {
    let (mut d, mut t, get_status, hello) = boot_first_with_ids();
    t.feed(rejected(get_status, ErrorCode::StaleSession), ESP_SID, 2);
    assert_eq!(run(&mut d, &mut t, 10), Step::Continue);
    let mut now = 10;
    let mut seen = Vec::new();
    for round in 0..HELLO_RETRY_LIMIT {
        t.feed(rejected(hello, ErrorCode::RateLimited), ESP_SID, 10 + round);
        now += 700;
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
        now += 700;
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
        seen.extend(hello_ids(&t.sent()));
    }
    t.feed(rejected(hello, ErrorCode::RateLimited), ESP_SID, 99);
    let step = run(&mut d, &mut t, now + 1);
    assert_eq!(step, Step::Exit(ExitReason::HelloRetryExhausted));
    seen.extend(hello_ids(&t.sent()));
    assert!(
        seen.iter().all(|id| *id == hello),
        "新しいidのhelloは出ない: {seen:?}"
    );
    assert_eq!(d.counters().resumes, 0);
}

#[test]
fn invariant_a_stale_command_while_the_rate_limited_resend_is_pending_does_not_send_a_new_hello() {
    let (mut d, mut t, get_status, hello) = boot_first_with_ids();
    t.feed(rejected(hello, ErrorCode::RateLimited), ESP_SID, 2);
    assert_eq!(run(&mut d, &mut t, 20), Step::Continue);
    let _ = t.sent();
    // 再送待ちのあいだに、通常commandのstale拒否が届く。
    t.feed(rejected(get_status, ErrorCode::StaleSession), ESP_SID, 3);
    assert_eq!(run(&mut d, &mut t, 30), Step::Continue);
    assert!(hello_ids(&t.sent()).is_empty(), "再送待ちのhelloがある");
    assert_eq!(run(&mut d, &mut t, 700), Step::Continue);
    assert_eq!(hello_ids(&t.sent()), [hello], "同じ(sid, id)の再送だけ");
    t.feed(ack(hello, AckStatus::Ok, None), ESP_SID, 4);
    assert_eq!(run(&mut d, &mut t, 710), Step::Continue);
    assert!(hello_ids(&t.sent()).is_empty());
    assert_eq!(d.counters().resumes, 0);
}

#[test]
fn invariant_a_resume_wanted_while_the_hello_is_pending_ends_with_its_stale_session() {
    let (mut d, mut t, get_status, hello) = boot_first_with_ids();
    t.feed(rejected(get_status, ErrorCode::StaleSession), ESP_SID, 2);
    assert_eq!(run(&mut d, &mut t, 10), Step::Continue);
    t.feed(rejected(hello, ErrorCode::StaleSession), ESP_SID, 3);
    let step = run(&mut d, &mut t, 20);
    assert_eq!(step, Step::Exit(ExitReason::HelloCollided));
    assert!(hello_ids(&t.sent()).is_empty());
    assert_eq!(d.counters().resumes, 0);
}

#[test]
fn an_unanswered_get_status_is_asked_again_without_a_hello_and_then_asks_for_a_restart() {
    let (mut d, mut t, id) = asked_for_status();
    let mut asked = vec![id];

    // ACKが一度も来ない。取り下げるたびに新しいidで要求し直し、helloは送らない。
    let mut now = 10;
    let mut step = Step::Continue;
    for _ in 0..200 {
        now += 600;
        step = run(&mut d, &mut t, now);
        let sent = t.sent();
        assert!(hello_ids(&sent).is_empty(), "無応答でhelloを送り直さない");
        asked.extend(
            sent.iter()
                .filter(|f| matches!(f.message, Message::GetStatus))
                .map(|f| f.envelope.id),
        );
        if step != Step::Continue {
            break;
        }
    }
    assert_eq!(step, Step::Exit(ExitReason::StatusUnanswered));
    assert_eq!(d.counters().resumes, 0);
    asked.sort_unstable();
    asked.dedup();
    assert_eq!(
        asked.len(),
        usize::try_from(STATUS_RETRY_LIMIT).expect("小さい") + 1,
        "上限までは、新しいidで要求し直す"
    );
}

#[test]
fn invariant_a_silent_hello_is_resent_with_the_same_id_even_when_a_resume_is_wanted() {
    // helloのACKが失われた。ESP32は処理済みかもしれないので、新しいidのstartupは送らない
    // （「startupなのにsidが現在のPi sessionと同じ」でinvalid_payloadになる）。
    let (mut d, mut t, get_status, hello) = boot_first_with_ids();
    t.feed(rejected(get_status, ErrorCode::StaleSession), ESP_SID, 2);
    assert_eq!(run(&mut d, &mut t, 10), Step::Continue);
    assert!(hello_ids(&t.sent()).is_empty());
    assert_eq!(run(&mut d, &mut t, 700), Step::Continue);
    assert_eq!(hello_ids(&t.sent()), [hello], "同じ(sid, id)の再送");
    assert_eq!(d.counters().resumes, 0);

    // 再送のACKが届けば（保持ACK）、見送りは解け、stateを取り直す。
    t.feed(ack(hello, AckStatus::Ok, None), ESP_SID, 3);
    assert_eq!(run(&mut d, &mut t, 710), Step::Continue);
    let sent = t.sent();
    assert!(hello_ids(&sent).is_empty());
    assert!(find_id(&sent, |m| matches!(m, Message::GetStatus)).is_some());
    assert_eq!(run(&mut d, &mut t, 5_000), Step::Continue);
    assert!(hello_ids(&t.sent()).is_empty());
    assert_eq!(d.counters().resumes, 0);
}

#[test]
fn invariant_a_silent_hello_ends_with_the_retry_budget_and_never_sends_a_new_id() {
    let (mut d, mut t, get_status, hello) = boot_first_with_ids();
    t.feed(rejected(get_status, ErrorCode::StaleSession), ESP_SID, 2);
    assert_eq!(run(&mut d, &mut t, 10), Step::Continue);
    let mut now = 10;
    let mut seen = Vec::new();
    let mut step = Step::Continue;
    for _ in 0..50 {
        now += 600;
        step = run(&mut d, &mut t, now);
        seen.extend(hello_ids(&t.sent()));
        if step != Step::Continue {
            break;
        }
    }
    assert_eq!(step, Step::Exit(ExitReason::HelloRetryExhausted));
    assert_eq!(step_code(step), EXIT_SESSION_REDO);
    assert_eq!(
        seen.len(),
        usize::try_from(HELLO_RETRY_LIMIT).expect("小さい"),
        "予算の分だけ再送する"
    );
    assert!(
        seen.iter().all(|id| *id == hello),
        "新しいidは出ない: {seen:?}"
    );
    assert_eq!(d.counters().resumes, 0);
}

#[test]
fn an_unanswered_startup_hello_is_resent_with_the_same_id_then_asks_for_a_restart() {
    // ESP32が何も返さない。起動直後のhelloも、同じ(sid, id)で有限回だけ再送し、使い切れば終了する。
    let mut d = daemon();
    let mut t = Fake::default();
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 0), Step::Continue);
    let hello = find_id(&t.sent(), |m| matches!(m, Message::Hello(_))).expect("hello");
    let mut now = 0;
    let mut seen = Vec::new();
    let mut step = Step::Continue;
    for _ in 0..50 {
        now += 600;
        step = run(&mut d, &mut t, now);
        seen.extend(hello_ids(&t.sent()));
        if step != Step::Continue {
            break;
        }
    }
    assert_eq!(step, Step::Exit(ExitReason::HelloRetryExhausted));
    assert_eq!(
        seen.len(),
        usize::try_from(HELLO_RETRY_LIMIT).expect("小さい")
    );
    assert!(seen.iter().all(|id| *id == hello));
}

#[test]
fn cell_get_status_with_a_transient_code_is_asked_again_with_a_new_id() {
    for code in [
        ErrorCode::Busy,
        ErrorCode::RateLimited,
        ErrorCode::DuplicateExpired,
    ] {
        let (mut d, mut t, id) = asked_for_status();
        t.feed(rejected(id, code), ESP_SID, 2);
        assert_eq!(run(&mut d, &mut t, 20), Step::Continue, "{code:?}");
        assert!(find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).is_none());
        assert_eq!(run(&mut d, &mut t, 700), Step::Continue, "{code:?}");
        let again = find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).expect("送り直す");
        assert_ne!(again, id, "{code:?}");
        assert_eq!(d.counters().resumes, 0, "{code:?}: helloは送り直さない");
    }
}

#[test]
fn cell_get_status_with_a_fixed_rejection_asks_for_a_restart() {
    // 決まった拒否（再送でも結果が変わらない）は、繰り返さずに終了する。
    for code in [
        ErrorCode::UnsupportedVersion,
        ErrorCode::UnknownType,
        ErrorCode::InvalidEnvelope,
        ErrorCode::InvalidPayload,
        ErrorCode::OutOfRange,
        ErrorCode::LineTooLong,
        ErrorCode::HardwareUnavailable,
    ] {
        let (mut d, mut t, id) = asked_for_status();
        t.feed(rejected(id, code), ESP_SID, 2);
        let step = run(&mut d, &mut t, 20);
        assert_eq!(
            step,
            Step::Exit(ExitReason::GetStatusRejected(Some(code))),
            "{code:?}"
        );
        assert_eq!(step_code(step), EXIT_FATAL);
    }
}

#[test]
fn a_resume_has_no_deadline_and_keeps_asking_for_a_status_that_never_arrives() {
    // 再開のhelloがokで、get_statusのACKもokだが、statusの行だけが失われ続ける。
    // §5.6: Piはstatusを待つtimeoutを持たない。終了せず、新しいidで再要求し続ける。
    let (mut d, mut t, id) = asked_for_status();
    t.feed(rejected(id, ErrorCode::StaleSession), ESP_SID, 2);
    assert_eq!(run(&mut d, &mut t, 20), Step::Continue);
    let hello = find_id(&t.sent(), |m| matches!(m, Message::Hello(_))).expect("再開のhello");
    t.feed(ack(hello, AckStatus::Ok, None), ESP_SID, 3);
    assert_eq!(run(&mut d, &mut t, 30), Step::Continue);
    let mut asked = find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).expect("要求");
    let mut now = 30;
    for round in 0..(STATUS_RETRY_LIMIT * 4) {
        t.feed(ack(asked, AckStatus::Ok, None), ESP_SID, 100 + round);
        now += 100;
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
        now += 600;
        assert_eq!(run(&mut d, &mut t, now), Step::Continue, "{round}回目");
        asked =
            find_id(&t.sent(), |m| matches!(m, Message::GetStatus)).expect("新しいidで要求する");
    }
    assert!(now > 5_000, "再開から十分に長い時間が過ぎても終了しない");
    assert_eq!(d.counters().resumes, 1);
    assert_eq!(
        d.counters().status_reasked,
        u64::from(STATUS_RETRY_LIMIT * 4)
    );
}

#[test]
fn cell_set_expression_without_any_ack_stops_after_the_limit_and_resumes_when_the_desire_changes() {
    // ACKが届かない場合も、無期限には再送しない。
    // 保つ時間を長くして、時間でneutralへ戻る送信と区別する。
    let timing = Timing {
        happy_hold_ms: 600_000,
        surprised_hold_ms: 600_000,
        same_kind_cooldown_ms: 1_000,
    };
    let (mut d, mut t) = established_with(daemon_with(timing), "neutral");
    let _ = t.sent();
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        4,
    );
    let mut ids = Vec::new();
    let mut now = 100;
    for _ in 0..60 {
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
        ids.extend(
            t.sent()
                .iter()
                .filter(|f| matches!(f.message, Message::SetExpression(_)))
                .map(|f| f.envelope.id),
        );
        now += 600;
    }
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(
        ids.len(),
        usize::try_from(SILENT_RETRY_LIMIT).expect("小さい") + 1,
        "上限までは新しいidで送り、その後は止める: {ids:?}"
    );
    assert_eq!(d.counters().set_expression_stopped_silent, 1);

    // 欲しい表情が変わる（tapped = surprised）と、また送る（上限まで）。
    t.feed(Message::Tapped, ESP_SID, 5);
    let mut again = Vec::new();
    for _ in 0..60 {
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
        again.extend(
            t.sent()
                .iter()
                .filter(|f| matches!(f.message, Message::SetExpression(_)))
                .map(|f| f.envelope.id),
        );
        now += 600;
    }
    again.sort_unstable();
    again.dedup();
    assert_eq!(
        again.len(),
        usize::try_from(SILENT_RETRY_LIMIT).expect("小さい") + 1
    );
    assert_eq!(d.counters().set_expression_stopped_silent, 2);
}

// ---- Companion（#685）----

fn environment(t: Option<f32>, h: Option<f32>, p: Option<f32>) -> Message {
    Message::Environment(deskcat_core::protocol::Environment {
        temperature_c: t.and_then(deskcat_core::protocol::FiniteF32::new),
        humidity_pct: h.and_then(deskcat_core::protocol::FiniteF32::new),
        pressure_hpa: p.and_then(deskcat_core::protocol::FiniteF32::new),
    })
}

fn texts(frames: &[Frame]) -> Vec<String> {
    frames
        .iter()
        .filter_map(|f| match &f.message {
            Message::ShowText(s) => Some(s.text.clone()),
            _ => None,
        })
        .collect()
}

fn with_companion(duration_ms: Option<u32>, hour: u8) -> (Daemon, Fake) {
    let mut d =
        daemon().with_companion(Companion::new(CompanionConfig::MVP, Millis(0)), duration_ms);
    d.set_local_minutes(LocalMinutes::new(hour, 0));
    established_with(d, "neutral")
}

#[test]
fn a_hot_environment_shows_one_bubble_and_the_hot_expression_and_sends_no_motion() {
    let (mut d, mut t) = with_companion(Some(4_000), 12);
    let _ = t.sent();

    t.feed(
        environment(Some(31.0), Some(50.0), Some(1010.0)),
        ESP_SID,
        4,
    );
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let sent = t.sent();
    assert_eq!(texts(&sent), ["暑いにゃ"]);
    assert_eq!(expressions(&sent), [ExpressionName::Hot]);
    let id = find_id(&sent, |m| matches!(m, Message::ShowText(_))).expect("送った");
    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 5);

    // 同じ状態が続いても出し直さない。
    t.feed(
        environment(Some(31.5), Some(50.0), Some(1010.0)),
        ESP_SID,
        6,
    );
    assert_eq!(run(&mut d, &mut t, 60_000), Step::Continue);
    assert!(texts(&t.sent()).is_empty());
    assert_eq!(d.counters().show_text_sent, 1);
    assert_eq!(d.counters().motions_not_sent, 0);
}

#[test]
fn a_shaken_event_makes_the_companion_show_dizzy_and_counts_the_unsent_neck_request() {
    let (mut d, mut t) = with_companion(Some(4_000), 12);
    let _ = t.sent();

    t.feed(Message::Shaken, ESP_SID, 4);
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    assert_eq!(expressions(&t.sent()), [ExpressionName::Dizzy]);
    assert_eq!(d.counters().shaken_received, 1);
    // 値が未決の間は、首振りの要求を送らず数える（`PROTO-TBD-008`）。
    assert_eq!(d.counters().motions_not_sent, 1);
    assert_eq!(d.counters().motions_sent, 0);
}

#[test]
fn a_shaken_event_without_a_companion_is_counted_and_changes_nothing() {
    let (mut d, mut t) = established_with(daemon(), "neutral");
    let _ = t.sent();

    t.feed(Message::Shaken, ESP_SID, 4);
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    assert!(t.sent().is_empty());
    assert_eq!(d.counters().shaken_received, 1);
    assert_eq!(d.counters().motions_not_sent, 0);
}

#[test]
fn a_shaken_event_while_the_companion_sleeps_is_counted_and_does_not_wake_the_face() {
    let (mut d, mut t) = with_companion(Some(4_000), 23);
    let sent = t.sent();
    let id = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).expect("送った");
    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 4);
    let _ = t.sent();

    t.feed(Message::Shaken, ESP_SID, 5);
    assert_eq!(run(&mut d, &mut t, 200), Step::Continue);
    assert!(expressions(&t.sent()).is_empty());
    assert_eq!(d.counters().shaken_received, 1);
    assert_eq!(d.counters().motions_not_sent, 0);
}

#[test]
fn an_incomplete_environment_is_counted_and_does_not_reach_the_companion() {
    let (mut d, mut t) = with_companion(Some(4_000), 12);
    let _ = t.sent();

    t.feed(environment(Some(35.0), None, Some(1010.0)), ESP_SID, 4);
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    assert!(t.sent().is_empty());
    assert_eq!(d.counters().environment_incomplete, 1);
}

#[test]
fn without_a_bubble_duration_the_bubble_is_counted_not_sent() {
    let (mut d, mut t) = with_companion(None, 12);
    let _ = t.sent();

    t.feed(environment(Some(5.0), Some(50.0), Some(1010.0)), ESP_SID, 4);
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    assert!(texts(&t.sent()).is_empty());
    assert_eq!(d.counters().companion_bubbles_unsent, 1);
}

#[test]
fn at_night_the_companion_sleeps_and_a_tap_does_not_wake_the_face() {
    // 夜の時刻で起動すると、最初の周で寝顔と「おやすみ」が決まり、`status`の後に送られる。
    let (mut d, mut t) = with_companion(Some(4_000), 23);
    let sent = t.sent();
    assert_eq!(expressions(&sent), [ExpressionName::Sleeping]);
    assert_eq!(texts(&sent), ["おやすみ"]);
    assert_eq!(d.counters().motions_not_sent, 0, "夜は首振りを要求しない");
    let id = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).expect("送った");
    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 4);

    t.feed(Message::Tapped, ESP_SID, 5);
    assert_eq!(run(&mut d, &mut t, 200), Step::Continue);
    assert!(
        expressions(&t.sent()).is_empty(),
        "寝ている間はMindの表情を出さない"
    );
    assert_eq!(d.counters().tapped_received, 1);
}

#[test]
fn the_rest_notice_is_a_bubble_and_the_neck_request_is_only_counted() {
    let (mut d, mut t) = with_companion(Some(4_000), 12);
    let _ = t.sent();

    assert_eq!(run(&mut d, &mut t, 25 * 60 * 1000), Step::Continue);
    assert_eq!(texts(&t.sent()), ["ひと休みしよう"]);
    assert_eq!(d.counters().motions_not_sent, 1);
}

#[test]
fn without_a_valid_clock_the_companion_does_not_tick() {
    // `ping`（製品の間隔は1000 ms）はCompanionと関係が無いので止め、何も送らないことだけを見る。
    let mut d = daemon()
        .with_ping_interval(None)
        .with_companion(Companion::new(CompanionConfig::MVP, Millis(0)), Some(4_000));
    d.set_local_minutes(None);
    let (mut d, mut t) = established_with(d, "neutral");
    let _ = t.sent();
    assert_eq!(run(&mut d, &mut t, 25 * 60 * 1000), Step::Continue);
    assert!(t.sent().is_empty());
}

#[test]
fn a_mind_expiry_does_not_end_a_face_the_companion_still_holds() {
    let (mut d, mut t) = with_companion(Some(4_000), 12);
    let _ = t.sent();

    // 100 msにMindが`Happy`を求める。
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        4,
    );
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let sent = t.sent();
    assert_eq!(expressions(&sent), [ExpressionName::Happy]);
    let id = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).expect("送った");
    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 5);

    // 200 msにCompanionが`Hot`を求める。後から来た方が上書きする。
    t.feed(
        environment(Some(31.0), Some(50.0), Some(1010.0)),
        ESP_SID,
        6,
    );
    assert_eq!(run(&mut d, &mut t, 200), Step::Continue);
    let sent = t.sent();
    assert_eq!(expressions(&sent), [ExpressionName::Hot]);
    let id = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).expect("送った");
    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 7);

    // 3,100 msにMindの`Happy`が時間切れになっても、`Hot`は残る。
    assert_eq!(run(&mut d, &mut t, 3_200), Step::Continue);
    assert!(
        expressions(&t.sent()).is_empty(),
        "Hotを保つ間はNeutralを送らない"
    );

    // 5,200 msにCompanionの`Hot`が時間切れになり、Companionが`Neutral`を求める。
    assert_eq!(run(&mut d, &mut t, 5_300), Step::Continue);
    assert_eq!(expressions(&t.sent()), [ExpressionName::Neutral]);
}

#[test]
fn a_mind_expiry_still_ends_a_face_the_mind_put_over_the_companions() {
    let (mut d, mut t) = with_companion(Some(4_000), 12);
    let _ = t.sent();

    // 100 msにCompanionが`Hot`を求める。
    t.feed(
        environment(Some(31.0), Some(50.0), Some(1010.0)),
        ESP_SID,
        4,
    );
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let sent = t.sent();
    assert_eq!(expressions(&sent), [ExpressionName::Hot]);
    let id = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).expect("送った");
    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 5);

    // 200 msにMindが`Happy`で上書きする。
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        6,
    );
    assert_eq!(run(&mut d, &mut t, 200), Step::Continue);
    let sent = t.sent();
    assert_eq!(expressions(&sent), [ExpressionName::Happy]);
    let id = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).expect("送った");
    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 7);

    // `Happy`はMindの保つ時間で終わる。Companionの`Hot`の残りには引きずられない。
    assert_eq!(run(&mut d, &mut t, 3_300), Step::Continue);
    assert_eq!(expressions(&t.sent()), [ExpressionName::Neutral]);
}

#[test]
fn without_a_valid_clock_a_dizzy_face_still_ends_after_its_hold() {
    let mut d =
        daemon().with_companion(Companion::new(CompanionConfig::MVP, Millis(0)), Some(4_000));
    d.set_local_minutes(None);
    let (mut d, mut t) = established_with(d, "neutral");
    let _ = t.sent();

    t.feed(Message::Shaken, ESP_SID, 4);
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let sent = t.sent();
    assert_eq!(expressions(&sent), [ExpressionName::Dizzy]);
    let id = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).expect("送った");
    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 5);

    // `dizzy_hold_ms`（3,000 ms）を過ぎたら、時計が無くても戻る。
    assert_eq!(run(&mut d, &mut t, 3_200), Step::Continue);
    assert_eq!(expressions(&t.sent()), [ExpressionName::Neutral]);
}

#[test]
fn an_expired_companion_face_does_not_clear_a_later_mind_face() {
    let (mut d, mut t) = with_companion(Some(4_000), 12);
    let _ = t.sent();

    // 100 msにCompanionが`Hot`を求める（5,100 msに時間切れ）。
    t.feed(
        environment(Some(31.0), Some(50.0), Some(1010.0)),
        ESP_SID,
        4,
    );
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let sent = t.sent();
    assert_eq!(expressions(&sent), [ExpressionName::Hot]);
    let id = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).expect("送った");
    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 5);

    // 4,900 msにMindが`Happy`で上書きする（7,900 msまで保つ）。
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        6,
    );
    assert_eq!(run(&mut d, &mut t, 4_900), Step::Continue);
    let sent = t.sent();
    assert_eq!(expressions(&sent), [ExpressionName::Happy]);
    let id = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).expect("送った");
    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 7);

    // 5,200 msにCompanionの`Hot`が切れても、`Happy`は残る。
    assert_eq!(run(&mut d, &mut t, 5_200), Step::Continue);
    assert!(
        expressions(&t.sent()).is_empty(),
        "Companionの期限切れのNeutralがMindのHappyを消さない"
    );

    // `Happy`はMindの保つ時間で終わる。
    assert_eq!(run(&mut d, &mut t, 8_000), Step::Continue);
    assert_eq!(expressions(&t.sent()), [ExpressionName::Neutral]);
}

/// **test用の仮の値である。校正の値ではなく、`MOTION_CONFIG`へ写さない。**
const TEST_MOTION: MotionConfig = MotionConfig {
    sway: MotionSpec {
        speed: 0.5,
        repeat: 2,
    },
    speed_max: 0.5,
    repeat_max: 2,
};

fn play_motions(frames: &[Frame]) -> Vec<deskcat_core::protocol::PlayMotion> {
    frames
        .iter()
        .filter_map(|f| match &f.message {
            Message::PlayMotion(p) => Some(p.clone()),
            _ => None,
        })
        .collect()
}

fn touch(d: &mut Daemon, t: &mut Fake) -> Vec<Frame> {
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        4,
    );
    assert_eq!(run(d, t, 100), Step::Continue);
    t.sent()
}

#[test]
fn while_the_motion_values_are_undecided_a_touch_sends_no_play_motion() {
    // 製品の値（`PROTO-TBD-008`）は未決である。
    assert_eq!(MOTION_CONFIG, None);
    let (mut d, mut t) = established("neutral");
    let _ = t.sent();

    let sent = touch(&mut d, &mut t);
    assert!(play_motions(&sent).is_empty());
    assert_eq!(
        expressions(&sent),
        [ExpressionName::Happy],
        "表情は変わらず送る"
    );
    assert_eq!(d.counters().motions_not_sent, 1);
    assert_eq!(d.counters().motions_sent, 0);
}

#[test]
fn with_values_a_touch_sends_one_play_motion_built_from_them() {
    let (mut d, mut t) =
        established_with(daemon().with_motion_config(Some(TEST_MOTION)), "neutral");
    let _ = t.sent();

    let sent = touch(&mut d, &mut t);
    let motions = play_motions(&sent);
    assert_eq!(motions.len(), 1);
    assert_eq!(motions[0].name, "sway");
    assert_eq!(motions[0].speed.get().to_bits(), 0.5_f32.to_bits());
    assert_eq!(motions[0].repeat, 2);
    assert_eq!(
        expressions(&sent),
        [ExpressionName::Happy],
        "表情の送信は変わらない"
    );
    assert_eq!(d.counters().motions_sent, 1);
    assert_eq!(d.counters().motions_not_sent, 0);

    // 同じ送信が繰り返されない。
    assert_eq!(run(&mut d, &mut t, 200), Step::Continue);
    assert!(play_motions(&t.sent()).is_empty());
}

#[test]
fn the_play_motion_is_encoded_as_the_section_5_3_shape() {
    let (mut d, mut t) =
        established_with(daemon().with_motion_config(Some(TEST_MOTION)), "neutral");
    let _ = t.sent();
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        4,
    );
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    // `sent()`で復号する前の、wire上の行を見る。
    let written = String::from_utf8(t.written.clone()).expect("UTF-8");
    let line = written
        .lines()
        .find(|l| l.contains(r#""type":"play_motion""#))
        .expect("play_motionの行がある");
    assert!(
        line.contains(r#""payload":{"name":"sway","speed":0.5,"repeat":2}"#),
        "{line}"
    );
}

#[test]
fn values_over_the_limit_are_not_sent_and_are_counted() {
    let mut over = TEST_MOTION;
    over.sway.repeat = over.repeat_max + 1;
    let (mut d, mut t) = established_with(daemon().with_motion_config(Some(over)), "neutral");
    let _ = t.sent();

    let sent = touch(&mut d, &mut t);
    assert!(play_motions(&sent).is_empty());
    assert_eq!(d.counters().motion_input_faults, 1);
    assert_eq!(d.counters().motions_sent, 0);
    assert_eq!(expressions(&sent), [ExpressionName::Happy]);
}

#[test]
fn the_probe_sends_no_play_motion_even_when_motion_values_are_given() {
    let d = daemon()
        .with_motion_config(Some(TEST_MOTION))
        .with_expression_probe(ExpressionProbe {
            expression: Expression::Happy,
            interval_ms: NonZeroU64::new(1_000).expect("0ではない"),
        });
    let (mut d, mut t) = established_with(d, "neutral");
    let _ = t.sent();

    let sent = touch(&mut d, &mut t);
    assert!(play_motions(&sent).is_empty());
    assert_eq!(d.counters().motions_sent, 0);
    assert_eq!(d.counters().motions_not_sent, 1);
}

#[test]
fn a_motion_intent_replaced_before_it_is_sent_is_counted_as_not_sent() {
    let timing = Timing {
        same_kind_cooldown_ms: 0,
        ..Timing::MVP
    };
    let (mut d, mut t) = established_with(
        daemon_with(timing).with_motion_config(Some(TEST_MOTION)),
        "neutral",
    );
    let _ = t.sent();

    // 1回の読みで2つ届くと、送る前に次の意図が前の意図を置き換える。
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        4,
    );
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        5,
    );
    let second = t.reads.pop_back().expect("2つ目").expect("bytes");
    let mut first = t.reads.pop_back().expect("1つ目").expect("bytes");
    first.extend(second);
    t.reads.push_back(Ok(first));
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    assert_eq!(play_motions(&t.sent()).len(), 1, "送るのは1回");
    assert_eq!(d.counters().motions_sent, 1);
    assert_eq!(d.counters().motions_not_sent, 1, "置き換えで捨てた分");
}

fn with_companion_and_motion(hour: u8) -> (Daemon, Fake) {
    let mut d = daemon()
        .with_motion_config(Some(TEST_MOTION))
        .with_companion(Companion::new(CompanionConfig::MVP, Millis(0)), Some(4_000));
    d.set_local_minutes(LocalMinutes::new(hour, 0));
    established_with(d, "neutral")
}

#[test]
fn with_values_a_shaken_event_sends_one_play_motion_and_the_same_expression() {
    let (mut d, mut t) = with_companion_and_motion(12);
    let _ = t.sent();

    t.feed(Message::Shaken, ESP_SID, 4);
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    let sent = t.sent();
    let motions = play_motions(&sent);
    assert_eq!(motions.len(), 1);
    assert_eq!(motions[0].name, "sway");
    assert_eq!(expressions(&sent), [ExpressionName::Dizzy]);
    assert_eq!(d.counters().motions_sent, 1);
    assert_eq!(d.counters().motions_not_sent, 0);
}

#[test]
fn with_values_the_rest_notice_sends_the_bubble_and_one_play_motion() {
    let (mut d, mut t) = with_companion_and_motion(12);
    let _ = t.sent();

    assert_eq!(run(&mut d, &mut t, 25 * 60 * 1000), Step::Continue);
    let sent = t.sent();
    assert_eq!(texts(&sent), ["ひと休みしよう"]);
    assert_eq!(play_motions(&sent).len(), 1);
    assert_eq!(d.counters().motions_sent, 1);
    assert_eq!(d.counters().motions_not_sent, 0);
}

#[test]
fn with_values_nothing_moves_the_neck_while_the_companion_sleeps() {
    let (mut d, mut t) = with_companion_and_motion(23);
    let sent = t.sent();
    assert_eq!(expressions(&sent), [ExpressionName::Sleeping]);
    assert_eq!(texts(&sent), ["おやすみ"]);
    let id = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).expect("送った");
    t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 4);

    // 揺れ、撫でる、休憩の時間のどれでも、寝ている間は首を動かさない。
    t.feed(Message::Shaken, ESP_SID, 5);
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        6,
    );
    assert_eq!(run(&mut d, &mut t, 200), Step::Continue);
    assert_eq!(run(&mut d, &mut t, 26 * 60 * 1000), Step::Continue);
    assert!(play_motions(&t.sent()).is_empty());
    assert_eq!(d.counters().motions_sent, 0);
}

#[test]
fn the_probe_sends_no_play_motion_for_a_companion_neck_request_either() {
    // `Companion`との併用はCLIが拒否するが、daemon単体でもprobe中は積まない。
    let mut d = daemon()
        .with_motion_config(Some(TEST_MOTION))
        .with_companion(Companion::new(CompanionConfig::MVP, Millis(0)), Some(4_000))
        .with_expression_probe(ExpressionProbe {
            expression: Expression::Happy,
            interval_ms: NonZeroU64::new(1_000).expect("0ではない"),
        });
    d.set_local_minutes(LocalMinutes::new(12, 0));
    let (mut d, mut t) = established_with(d, "neutral");
    let _ = t.sent();

    t.feed(Message::Shaken, ESP_SID, 4);
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    assert!(play_motions(&t.sent()).is_empty());
    assert_eq!(d.counters().motions_sent, 0);
    assert_eq!(d.counters().motions_not_sent, 1);
}

#[test]
fn a_motion_queued_before_the_companion_falls_asleep_in_the_same_step_is_not_sent() {
    let (mut d, mut t) = with_companion_and_motion(12);
    let _ = t.sent();

    // 撫でる入力で積んだ後、同じ周の`tick_companion`で夜に入って寝入る。
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        4,
    );
    d.set_local_minutes(LocalMinutes::new(23, 0));
    assert_eq!(run(&mut d, &mut t, 100), Step::Continue);
    assert!(d.companion_asleep());
    assert!(play_motions(&t.sent()).is_empty());
    assert_eq!(d.counters().motions_sent, 0);
    assert_eq!(d.counters().motions_not_sent, 1);
}

fn pings(frames: &[Frame]) -> usize {
    frames
        .iter()
        .filter(|f| matches!(f.message, Message::Ping))
        .count()
}

#[test]
fn the_product_ping_interval_is_1000_ms() {
    // EXP-066で到着の間隔を測った条件と同じ値（`HW-TBD-017`）。
    assert_eq!(PING_INTERVAL_MS, NonZeroU64::new(1_000));
}

#[test]
fn no_ping_is_sent_while_the_interval_is_none() {
    let (mut d, mut t) = established_with(daemon().with_ping_interval(None), "neutral");
    let _ = t.sent();
    for now in [1_000, 10_000, 100_000, 1_000_000] {
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
    }
    assert_eq!(pings(&t.sent()), 0);
    assert_eq!(d.counters().ping_sent, 0);
}

#[test]
fn a_ping_is_sent_each_interval_when_nothing_else_is_sent() {
    let interval = NonZeroU64::new(1_000).unwrap();
    let (mut d, mut t) = established_with(daemon().with_ping_interval(Some(interval)), "neutral");
    let _ = t.sent();
    // 間隔が空く前は送らない。
    assert_eq!(run(&mut d, &mut t, 500), Step::Continue);
    assert_eq!(pings(&t.sent()), 0);
    // 間隔ごとに1つ。
    let mut ids = Vec::new();
    for now in [1_500, 2_600, 3_700] {
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
        let sent = t.sent();
        assert_eq!(pings(&sent), 1, "now={now}");
        let id = find_id(&sent, |m| matches!(m, Message::Ping)).expect("ping");
        // ACKを返す（返さないと、ACK timeoutの再送が書き出されて起点が動く）。
        t.feed(ack(id, AckStatus::Ok, None), ESP_SID, 20);
        ids.push(id);
        // 同じ周の続きでは、もう送らない。
        assert_eq!(run(&mut d, &mut t, now + 10), Step::Continue);
        assert_eq!(pings(&t.sent()), 0, "now={now}");
    }
    assert!(
        ids.windows(2).all(|w| w[0] < w[1]),
        "新しいidで送る: {ids:?}"
    );
    assert_eq!(d.counters().ping_sent, 3);
}

#[test]
fn a_ping_is_not_sent_right_after_another_frame() {
    let interval = NonZeroU64::new(1_000).unwrap();
    let (mut d, mut t) = established_with(daemon().with_ping_interval(Some(interval)), "neutral");
    let _ = t.sent();
    // 間隔が空く直前に`set_expression`を送る。
    t.feed(
        Message::HeadTouched(HeadTouched { duration_ms: 700 }),
        ESP_SID,
        4,
    );
    assert_eq!(run(&mut d, &mut t, 900), Step::Continue);
    let sent = t.sent();
    assert_eq!(expressions(&sent), [ExpressionName::Happy]);
    assert_eq!(pings(&sent), 0);
    // ACKを返し、再送を起こさない（再送も書き出しなので起点になる）。
    let expression_id = find_id(&sent, |m| matches!(m, Message::SetExpression(_))).expect("送った");
    t.feed(ack(expression_id, AckStatus::Ok, None), ESP_SID, 5);
    assert_eq!(run(&mut d, &mut t, 910), Step::Continue);
    let _ = t.sent();
    // 最初の起点からは間隔が空いたが、最後に送ってからは空いていない。
    assert_eq!(run(&mut d, &mut t, 1_500), Step::Continue);
    assert_eq!(pings(&t.sent()), 0);
    // 最後に送ってから間隔が空いた。
    assert_eq!(run(&mut d, &mut t, 1_950), Step::Continue);
    assert_eq!(pings(&t.sent()), 1);
}

#[test]
fn a_ping_is_not_sent_before_the_startup_is_complete() {
    let interval = NonZeroU64::new(1).unwrap();
    let mut d = daemon().with_ping_interval(Some(interval));
    let mut t = Fake::default();
    d.on_connected();
    assert_eq!(run(&mut d, &mut t, 0), Step::Continue);
    assert_eq!(run(&mut d, &mut t, 5), Step::Continue);
    assert_eq!(pings(&t.sent()), 0, "helloのACKが済むまで送らない");
}

#[test]
fn the_ping_result_never_stops_the_daemon_and_stale_session_resumes() {
    let interval = NonZeroU64::new(1_000).unwrap();
    let (mut d, mut t) = established_with(daemon().with_ping_interval(Some(interval)), "neutral");
    let _ = t.sent();
    assert_eq!(run(&mut d, &mut t, 1_500), Step::Continue);
    let id = find_id(&t.sent(), |m| matches!(m, Message::Ping)).expect("ping");
    // 固定的な拒否でも終了しない。
    t.feed(rejected(id, ErrorCode::HardwareUnavailable), ESP_SID, 10);
    assert_eq!(run(&mut d, &mut t, 1_600), Step::Continue);
    assert_eq!(d.counters().ping_rejected, 1);
    assert_eq!(d.counters().resumes, 0);
    // 次の間隔で、新しいidの`ping`を送る。
    assert_eq!(run(&mut d, &mut t, 2_700), Step::Continue);
    let next = find_id(&t.sent(), |m| matches!(m, Message::Ping)).expect("ping");
    assert!(next > id);
    // `stale_session`は通常commandと同じく再開する。
    t.feed(rejected(next, ErrorCode::StaleSession), ESP_SID, 11);
    assert_eq!(run(&mut d, &mut t, 2_800), Step::Continue);
    assert_eq!(d.counters().resumes, 1);
}

#[test]
fn an_unanswered_ping_is_counted_and_the_next_interval_sends_a_new_one() {
    let interval = NonZeroU64::new(1_000).unwrap();
    let (mut d, mut t) = established_with(daemon().with_ping_interval(Some(interval)), "neutral");
    let _ = t.sent();
    let mut now = 1_500;
    assert_eq!(run(&mut d, &mut t, now), Step::Continue);
    let first = find_id(&t.sent(), |m| matches!(m, Message::Ping)).expect("ping");
    // ACKが無いまま、再送の予算を使い切る。
    for _ in 0..40 {
        now += 700;
        assert_eq!(run(&mut d, &mut t, now), Step::Continue);
    }
    assert!(d.counters().ping_no_response >= 1);
    assert_eq!(d.counters().resumes, 0);
    let later = t.sent();
    assert!(
        later
            .iter()
            .any(|f| matches!(f.message, Message::Ping) && f.envelope.id > first),
        "取り下げた後も、新しいidの`ping`を送る"
    );
}
