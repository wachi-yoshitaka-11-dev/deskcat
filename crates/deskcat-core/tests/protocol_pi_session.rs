//! ESP32 が持つ Pi session の判定（`deskcat_core::protocol::PiSession`）の test。
//!
//! 期待は仕様（`docs/protocol/esp32-pi-protocol.md`）の`hello`・`ping`・`get_status`の受理の規則である。
//! 1つのprocessの間は1つのsessionとし、直前の1件の`sid`だけを次の遷移まで覚える。

use deskcat_core::protocol::{
    Ack, AckStatus, DisplayStatus, ErrorCode, Hello, HelloOutcome, HelloReason, Message,
    PiRejection, PiSession, ProtocolCounters, SensorStatus, ServoStatus, Status,
};

fn hello(reason: HelloReason) -> Hello {
    Hello {
        host: "deskcatd".to_owned(),
        version: "0.1.0".to_owned(),
        reason,
    }
}

fn startup() -> Hello {
    hello(HelloReason::Startup)
}

fn ok(reply_sid: u32, reply_to: u32) -> Message {
    Message::Ack(Ack {
        reply_sid,
        reply_to,
        status: AckStatus::Ok,
        code: None,
        detail: None,
    })
}

fn rejected(reply_sid: u32, reply_to: u32, code: ErrorCode) -> Message {
    Message::Ack(Ack {
        reply_sid,
        reply_to,
        status: AckStatus::Rejected,
        code: Some(code),
        detail: None,
    })
}

fn sample_status() -> Status {
    Status {
        firmware: "0.1.0".to_owned(),
        reset_reason: "power_on".to_owned(),
        display: DisplayStatus {
            state: "ready".to_owned(),
            expression: "neutral".to_owned(),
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
    }
}

/// `startup`で`sid`の session を確立した状態を作る。
fn established(sid: u32, id: u32) -> PiSession {
    let mut session = PiSession::new();
    let handled = session.handle_hello(sid, id, &startup());
    assert_eq!(
        handled.outcome,
        HelloOutcome::Established {
            sid,
            replaced: None
        }
    );
    session
}

#[test]
fn before_any_hello_there_is_no_session_and_ping_and_get_status_are_stale() {
    let session = PiSession::new();

    assert_eq!(session.pi_sid(), None);
    assert_eq!(
        session.handle_ping(7, 1),
        rejected(7, 1, ErrorCode::StaleSession)
    );
    let (ack, status) = session.handle_get_status(7, 2, sample_status());
    assert_eq!(ack, rejected(7, 2, ErrorCode::StaleSession));
    assert_eq!(status, None);
}

#[test]
fn a_startup_hello_with_a_new_sid_establishes_the_session_and_returns_ok() {
    let mut session = PiSession::new();

    let handled = session.handle_hello(90_312, 1, &startup());

    // 起動後の最初の確立には、置き換えた session が無い。
    assert_eq!(
        handled.outcome,
        HelloOutcome::Established {
            sid: 90_312,
            replaced: None
        }
    );
    assert_eq!(handled.reply, ok(90_312, 1));
    assert_eq!(session.pi_sid(), Some(90_312));
}

#[test]
fn ping_and_get_status_from_the_current_session_are_accepted() {
    let session = established(5, 1);

    assert_eq!(session.handle_ping(5, 2), ok(5, 2));
    let (ack, status) = session.handle_get_status(5, 3, sample_status());
    assert_eq!(ack, ok(5, 3));
    assert_eq!(status, Some(Message::Status(Box::new(sample_status()))));
}

#[test]
fn a_resent_startup_hello_with_the_same_sid_and_id_replays_the_stored_ack() {
    let mut session = established(5, 1);

    let handled = session.handle_hello(5, 1, &startup());

    assert_eq!(handled.outcome, HelloOutcome::Replayed);
    assert_eq!(handled.reply, ok(5, 1));
    assert_eq!(session.pi_sid(), Some(5));
}

#[test]
fn a_startup_hello_with_the_current_sid_and_a_new_id_is_invalid_and_changes_nothing() {
    let mut session = established(5, 1);

    let handled = session.handle_hello(5, 2, &startup());

    assert_eq!(
        handled.outcome,
        HelloOutcome::Rejected(PiRejection::InvalidPayload)
    );
    assert_eq!(handled.reply, rejected(5, 2, ErrorCode::InvalidPayload));
    assert_eq!(session.pi_sid(), Some(5));
    // 保持した ACK は残る（最初の`id`の再送には、まだ同じ ACK を返す）。
    assert_eq!(
        session.handle_hello(5, 1, &startup()).outcome,
        HelloOutcome::Replayed
    );
}

#[test]
fn port_reopen_and_resync_are_rejected_with_the_current_sid() {
    for reason in [HelloReason::PortReopen, HelloReason::Resync] {
        let mut session = established(5, 1);

        let handled = session.handle_hello(5, 2, &hello(reason));

        assert_eq!(
            handled.outcome,
            HelloOutcome::Rejected(PiRejection::InvalidPayload),
            "{reason:?}"
        );
        assert_eq!(handled.reply, rejected(5, 2, ErrorCode::InvalidPayload));
        assert_eq!(session.pi_sid(), Some(5), "{reason:?}");
    }
}

#[test]
fn port_reopen_and_resync_with_an_unknown_sid_do_not_establish_a_session() {
    for reason in [HelloReason::PortReopen, HelloReason::Resync] {
        let mut session = PiSession::new();

        let handled = session.handle_hello(9, 1, &hello(reason));

        assert_eq!(
            handled.outcome,
            HelloOutcome::Rejected(PiRejection::InvalidPayload),
            "{reason:?}"
        );
        assert_eq!(session.pi_sid(), None, "{reason:?}");
    }
}

#[test]
fn a_startup_hello_with_another_sid_switches_the_session() {
    let mut session = established(5, 1);

    let handled = session.handle_hello(6, 1, &startup());

    // 遷移では、置き換えた直前の`sid`を返す。
    assert_eq!(
        handled.outcome,
        HelloOutcome::Established {
            sid: 6,
            replaced: Some(5)
        }
    );
    assert_eq!(handled.reply, ok(6, 1));
    assert_eq!(session.pi_sid(), Some(6));
    // 旧 session の message は受けない。
    assert_eq!(
        session.handle_ping(5, 2),
        rejected(5, 2, ErrorCode::StaleSession)
    );
}

#[test]
fn a_startup_hello_from_the_previous_sid_is_stale_and_does_not_switch_back() {
    let mut session = established(5, 1);
    session.handle_hello(6, 1, &startup());

    // 遅れて届いた旧 process の`hello`（同じ`id`でも、新しい`id`でも）。
    for id in [1, 2] {
        let handled = session.handle_hello(5, id, &startup());

        assert_eq!(
            handled.outcome,
            HelloOutcome::Rejected(PiRejection::StaleSession),
            "id={id}"
        );
        assert_eq!(handled.reply, rejected(5, id, ErrorCode::StaleSession));
        assert_eq!(session.pi_sid(), Some(6), "id={id}");
    }
}

#[test]
fn only_the_sid_just_before_the_current_one_is_remembered() {
    let mut session = established(5, 1);
    session.handle_hello(6, 1, &startup());
    session.handle_hello(7, 1, &startup());

    // 直前の 6 は拒む。
    let handled = session.handle_hello(6, 2, &startup());
    assert_eq!(
        handled.outcome,
        HelloOutcome::Rejected(PiRejection::StaleSession)
    );
    assert_eq!(session.pi_sid(), Some(7));
}

#[test]
fn a_rejected_hello_does_not_change_which_sid_is_remembered() {
    let mut session = established(5, 1);
    session.handle_hello(6, 1, &startup());

    // 拒んだ hello（invalid と stale）の後も、直前は 5、現在は 6 のまま。
    session.handle_hello(6, 2, &startup());
    session.handle_hello(9, 1, &hello(HelloReason::Resync));
    session.handle_hello(5, 3, &startup());

    assert_eq!(session.pi_sid(), Some(6));
    assert_eq!(
        session.handle_hello(5, 4, &startup()).outcome,
        HelloOutcome::Rejected(PiRejection::StaleSession)
    );
}

#[test]
fn rejection_codes_are_stale_session_and_invalid_payload() {
    assert_eq!(PiRejection::StaleSession.code(), ErrorCode::StaleSession);
    assert_eq!(
        PiRejection::InvalidPayload.code(),
        ErrorCode::InvalidPayload
    );
}
