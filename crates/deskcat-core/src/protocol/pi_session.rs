//! ESP32が持つ、Pi peerのsessionの判定（`hello`・`ping`・`get_status`の受理）。
//!
//! byte列もUARTも持たない。decodeした`(sid, id)`とmessageを受け取り、返す[`Message`]を返すだけである。
//! firmware（`firmware/esp32`の`pi_link`）がこれを呼び、返った[`Message`]をPi linkへ書く。
//!
//! # 規則
//!
//! 1つのPi processの間は1つのsessionである。Piはprocessを起動するたびに新しい`sid`を選び、
//! `startup`の`hello`を送る。
//!
//! - `startup`の`hello`で、`sid`が現在とも直前の1件とも違えば、新しいsessionを確立する。
//!   それまでの`sid`を直前の1件として、次の遷移まで覚える。
//! - 直前の1件の`sid`の`hello`は`stale_session`で拒む。遅れて届いた旧processの`hello`で、
//!   旧sessionへ戻らないためである。覚えるのは1件だけで、2回の遷移をまたいで届く旧`sid`は防げない。
//! - 現在の`sid`の`startup`は、処理済みの`id`の再送なら保持したACKを返し、それ以外は`invalid_payload`で拒む。
//! - `port_reopen`と`resync`は受理しない（`invalid_payload`）。Piは起動のたびに`startup`だけを送り、
//!   linkが切れたら終了して起動し直す。
//! - 拒んだ`hello`はsessionの状態を変えない。
//! - `ping`と`get_status`は現在の`sid`からだけ受理し、それ以外とsessionが無い間は`stale_session`で拒む。

use alloc::boxed::Box;

use crate::protocol::{Ack, AckStatus, ErrorCode, Hello, HelloReason, Message, Status};

/// `hello`を拒否した、または`ping`／`get_status`を受理しなかった理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PiRejection {
    /// 現在のsessionでない`sid`（直前の1件、または未知の`sid`の`startup`以外）からのmessage。
    StaleSession,
    /// `hello`の`reason`と`sid`の組を受理しない（現在の`sid`の新しい`startup`、`port_reopen`、`resync`）。
    InvalidPayload,
}

impl PiRejection {
    /// 相手へ返す[`ErrorCode`]。
    #[must_use]
    pub const fn code(self) -> ErrorCode {
        match self {
            Self::StaleSession => ErrorCode::StaleSession,
            Self::InvalidPayload => ErrorCode::InvalidPayload,
        }
    }
}

/// `hello`を処理した結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum HelloOutcome {
    /// 新しいPi sessionを確立した。
    Established {
        /// 新しいPi `sid`。
        sid: u32,
        /// 置き換えた直前のPi `sid`。起動後の最初の確立では`None`である。
        ///
        /// **`sid`と同じ値にはならない。**現在の`sid`の`hello`は、処理済みの再送なら
        /// [`HelloOutcome::Replayed`]、それ以外は拒否になり、確立にはならない。
        replaced: Option<u32>,
    },
    /// 現在のsessionで処理済みの`hello`の再送。sessionの状態は変えていない。
    Replayed,
    /// 拒否した。sessionの状態は変えていない。
    Rejected(PiRejection),
}

/// `hello`を処理した結果と、相手へ返すACK。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelloHandled {
    /// 何が起きたか。
    pub outcome: HelloOutcome,
    /// 相手へ返すACK。
    pub reply: Message,
}

/// ESP32 が持つ、Pi peer の session の状態。
#[derive(Debug, Clone, Default)]
pub struct PiSession {
    /// 現在受理しているPi `sid`。最初の`startup`を受けるまでは`None`。
    pi_sid: Option<u32>,
    /// 現在のsessionの直前に受理していた`sid`。次の遷移まで覚える。
    previous_sid: Option<u32>,
    /// 現在のsessionを確立した`startup`の`(id, 返したACK)`。同じ`id`の再送に同じACKを返す。
    processed_hello: Option<(u32, Ack)>,
}

impl PiSession {
    /// sessionの無い状態を作る。
    #[must_use]
    pub const fn new() -> Self {
        Self {
            pi_sid: None,
            previous_sid: None,
            processed_hello: None,
        }
    }

    /// 現在受理しているPi `sid`。sessionが無ければ`None`。
    #[must_use]
    pub const fn pi_sid(&self) -> Option<u32> {
        self.pi_sid
    }

    /// `hello`を処理する。
    pub fn handle_hello(&mut self, sid: u32, id: u32, hello: &Hello) -> HelloHandled {
        if self.previous_sid == Some(sid) {
            return Self::rejected(sid, id, PiRejection::StaleSession);
        }

        if self.pi_sid == Some(sid) {
            let replay = self
                .processed_hello
                .as_ref()
                .filter(|(processed_id, _)| *processed_id == id);
            if let Some((_, ack)) = replay {
                return HelloHandled {
                    outcome: HelloOutcome::Replayed,
                    reply: Message::Ack(ack.clone()),
                };
            }
            return Self::rejected(sid, id, PiRejection::InvalidPayload);
        }

        if hello.reason != HelloReason::Startup {
            return Self::rejected(sid, id, PiRejection::InvalidPayload);
        }

        let replaced = self.pi_sid;
        if replaced.is_some() {
            self.previous_sid = replaced;
        }
        self.pi_sid = Some(sid);
        let ack = ok_ack(sid, id);
        self.processed_hello = Some((id, ack.clone()));
        HelloHandled {
            outcome: HelloOutcome::Established { sid, replaced },
            reply: Message::Ack(ack),
        }
    }

    /// `ping`を処理する。現在のPi sessionからでなければ`stale_session`で拒む。
    #[must_use]
    pub fn handle_ping(&self, sid: u32, id: u32) -> Message {
        if self.pi_sid == Some(sid) {
            Message::Ack(ok_ack(sid, id))
        } else {
            rejection_ack(sid, id, PiRejection::StaleSession)
        }
    }

    /// `get_status`を処理する。ACKと、受理した場合の`status`を返す。
    ///
    /// `status`の中身はこの型が持たない（表示・servo・sensorの状態を知らない）。呼び出し側が組み立てた
    /// [`Status`]を包むだけである。現在のPi sessionからでなければ、拒否のACKと`None`を返す。
    #[must_use]
    pub fn handle_get_status(
        &self,
        sid: u32,
        id: u32,
        status: Status,
    ) -> (Message, Option<Message>) {
        if self.pi_sid == Some(sid) {
            (
                Message::Ack(ok_ack(sid, id)),
                Some(Message::Status(Box::new(status))),
            )
        } else {
            (rejection_ack(sid, id, PiRejection::StaleSession), None)
        }
    }

    fn rejected(sid: u32, id: u32, rejection: PiRejection) -> HelloHandled {
        HelloHandled {
            outcome: HelloOutcome::Rejected(rejection),
            reply: rejection_ack(sid, id, rejection),
        }
    }
}

const fn ok_ack(reply_sid: u32, reply_to: u32) -> Ack {
    Ack {
        reply_sid,
        reply_to,
        status: AckStatus::Ok,
        code: None,
        detail: None,
    }
}

fn rejection_ack(reply_sid: u32, reply_to: u32, rejection: PiRejection) -> Message {
    Message::Ack(Ack {
        reply_sid,
        reply_to,
        status: AckStatus::Rejected,
        code: Some(rejection.code()),
        detail: None,
    })
}
