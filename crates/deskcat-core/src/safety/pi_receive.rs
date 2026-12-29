//! Piから受けたframeを、受信の見張り・`play_motion`の最大の`id`・首へ伝える順序（[`PiReceive`]）。
//!
//! firmwareの`pi_link.rs`が受信ごとに呼ぶ。UARTへの書き込みとlogは持たない。

use crate::protocol::{HelloHandled, HelloOutcome, Message, PiSession};
use crate::safety::{LinkWatch, MotionDispatch};

/// main loopから見た、首のthreadの口のうち、Pi sessionに関わるもの。
pub trait ServoSession {
    /// Piから受信した時刻を伝える。
    fn note_rx(&self, now_ms: u64);

    /// 新しいPi sessionの確立と、その`hello`を受信した時刻を伝える。待たない。`is_replaced`は、別のsessionを置き換えたか。
    ///
    /// 首のthreadから、両方が同時に見えるように渡す。時刻だけが先に見えると、前のsessionの列を始めうる。
    fn begin_session(&self, is_replaced: bool, now_ms: u64);

    /// 首のthreadが、伝えた入れ替わりを済ませる（要れば止める）まで待つ。上限までに済まなければ`false`。
    #[must_use = "済んでいなければ、helloへのACKを返さない"]
    fn wait_session_done(&self) -> bool;
}

/// [`PiReceive::on_hello`]の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelloReceived {
    /// 何が起きたか。
    pub outcome: HelloOutcome,
    /// 相手へ返すACK。首が入れ替わりを済ませていなければ`None`で、何も返さない。
    pub reply: Option<Message>,
}

/// 1つのframeを扱う間だけ、firmwareの状態を借りる。
pub struct PiReceive<'a, S> {
    /// Pi sessionの判定。
    pub pi: &'a mut PiSession,
    /// `play_motion`の最大の`id`を持つ。
    pub motion_dispatch: &'a mut MotionDispatch,
    /// main loopの側の受信の見張り。
    pub link_watch: &'a mut LinkWatch,
    /// 首の口。無ければ、首へは何も伝えず、待たない。
    pub servo: Option<&'a S>,
}

impl<S: ServoSession> PiReceive<'_, S> {
    /// 現在のPi sessionのframeだけを受信とみなし、見張りと首へ伝える。伝えたかを返す。
    ///
    /// ほかの`sid`を数えると、Piとの通信が切れていても首が動き続ける。
    pub fn note_frame(&mut self, sid: u32, now_ms: u64) -> bool {
        let is_current = self.pi.pi_sid() == Some(sid);
        if is_current {
            self.link_watch.note_rx(now_ms);
            if let Some(servo) = self.servo {
                servo.note_rx(now_ms);
            }
        }
        is_current
    }

    /// `hello`を扱う。`on_judged`は、首を待つ前に、判定の結果で1回呼ぶ（logのため）。
    ///
    /// 首が入れ替わりを済ませるまで、ACKを返さない。Piは同じ`hello`を送り直すので、そのときに確かめ直す
    /// （再送に返す保持したACKも、同じく待つ）。
    pub fn on_hello(
        &mut self,
        sid: u32,
        id: u32,
        now_ms: u64,
        on_judged: impl FnOnce(HelloOutcome),
    ) -> HelloReceived {
        let HelloHandled { outcome, reply } = self.pi.handle_hello(sid, id);
        // 受信の時刻だけを先に伝えない（[`ServoSession::begin_session`]）。
        if let HelloOutcome::Established { replaced, .. } = outcome {
            self.motion_dispatch.on_new_session();
            if let Some(servo) = self.servo {
                servo.begin_session(replaced.is_some(), now_ms);
            }
        }
        let is_current = self.note_frame(sid, now_ms);
        on_judged(outcome);
        let is_ready = !is_current || self.servo.is_none_or(ServoSession::wait_session_done);
        HelloReceived {
            outcome,
            reply: is_ready.then_some(reply),
        }
    }
}
