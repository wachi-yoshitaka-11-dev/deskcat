//! main loopと首のthreadの受け渡し（[`ServoMailbox`]）。**値の写しだけを行い、判断も出力もしない。**
//!
//! 出力の口（[`crate::safety::ServoPort`]）に触るのは首のthread（[`crate::safety::ServoControl::cycle`]）だけである。
//! main loopは、接触の読み、受信の時刻、sessionの入れ替わり、指令を書き、答えを読む。
//!
//! # 答えが来ないとき
//!
//! - **指令。**main loopは[`ServoMailbox::give_up`]で待つのをやめる。首のthreadが受け取る前なら取り下げ、受け取った後なら、
//!   首のthreadは答えを渡せなかったことを知り、最初の出力の前に取り消す。**やめた指令が後から動くことはない。**
//! - **sessionの入れ替わり。**印は、首のthreadが済ませたと書くまで残る。main loopは、済むまで`hello`へのACKを返さない。

use crate::safety::{CommandSource, LimiterCounters, MotionRequest, PlanRequest, Rejection, Touch};

/// 首のthreadへ渡す指令。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ServoCommand {
    /// debugの1点の指示。
    Single {
        /// motion名。
        name: &'static str,
        /// 目標（度）。
        target: f32,
    },
    /// 点の列。
    Plan(PlanRequest),
}

impl ServoCommand {
    /// 1点の指示を、[`crate::safety::MotionSink::admit`]へ渡す形にする。
    pub(crate) const fn single(name: &'static str, target: f32) -> MotionRequest<'static> {
        MotionRequest {
            name,
            target,
            source: CommandSource::Debug,
        }
    }
}

/// 指令の番号。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket(u32);

/// 番号と、渡した時のsessionを付けた指令。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Request {
    pub(crate) ticket: Ticket,
    pub(crate) session: u32,
    pub(crate) command: ServoCommand,
}

/// 指令への答え。
pub(crate) type Reply = (Ticket, Result<(), Rejection>);

/// main loopから首のthreadへ渡す値。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Inbox {
    pub(crate) touch: Touch,
    pub(crate) touch_read_at_ms: u64,
    /// 前に受け取った後に伝えられた、「触れていない」以外の読み。
    pub(crate) unseen_touch: Option<Touch>,
    pub(crate) last_rx_ms: Option<u64>,
    /// 新しいPi sessionが確立した回数（`wrapping_add`）。
    pub(crate) session: u32,
    /// まだ済んでいない入れ替わりに、別のsessionを置き換えたものがあるか。
    pub(crate) has_replaced: bool,
    pub(crate) request: Option<Request>,
}

impl Inbox {
    pub(crate) const fn new() -> Self {
        Self {
            touch: Touch::Unknown,
            touch_read_at_ms: 0,
            unseen_touch: None,
            last_rx_ms: None,
            session: 0,
            has_replaced: false,
            request: None,
        }
    }
}

/// main loopが読む、首の状態の写し。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ServoStatus {
    /// `status`の`servo.limiter`へ渡す累計。
    pub limiter: LimiterCounters,
    /// 動いているので、どの指令も[`Rejection::Busy`]で断るか。
    pub is_busy: bool,
    /// 受けた列を、始めずに預かっているか。
    pub is_holding: bool,
    /// [`crate::safety::ServoRunner::touch_refusals`]。
    pub touch_refusals: u32,
    /// [`crate::safety::ServoRunner::touch_unknown_refusals`]。
    pub touch_unknown_refusals: u32,
}

/// 首のthreadからmain loopへ渡す値。
#[derive(Debug, Clone, Copy)]
pub(crate) struct Outbox {
    pub(crate) session_done: u32,
    pub(crate) reply: Option<Reply>,
    pub(crate) status: ServoStatus,
}

/// 受け渡しの置き場。mutexの中に置き、借りている間は値を写すだけにする。
#[derive(Debug)]
pub struct ServoMailbox {
    inbox: Inbox,
    session_done: u32,
    next_ticket: u32,
    /// main loopが答えを待っている指令。
    waiting: Option<Ticket>,
    reply: Option<Reply>,
    status: ServoStatus,
}

impl Default for ServoMailbox {
    fn default() -> Self {
        Self::new()
    }
}

/// main loopの側。
impl ServoMailbox {
    /// 接触は「分からない」、受信も指令も無いとして作る。
    #[must_use]
    pub fn new() -> Self {
        Self {
            inbox: Inbox::new(),
            session_done: 0,
            next_ticket: 0,
            waiting: None,
            reply: None,
            status: ServoStatus::default(),
        }
    }

    /// 接触の読みを伝える。首のthreadが受け取る前に「触れていない」で上書きされても、触れたことは残る。
    /// 「分からない」は、後の「触れた」でも上書きしない。預かった列を捨てるためである。
    pub fn note_touch(&mut self, touch: Touch, read_at_ms: u64) {
        self.inbox.touch = touch;
        self.inbox.touch_read_at_ms = read_at_ms;
        if touch != Touch::Clear && self.inbox.unseen_touch != Some(Touch::Unknown) {
            self.inbox.unseen_touch = Some(touch);
        }
    }

    /// Piから受信した時刻を伝える。
    pub fn note_rx(&mut self, now_ms: u64) {
        self.inbox.last_rx_ms = Some(now_ms);
    }

    /// 新しいPi sessionの確立を伝える。`is_replaced`は、別のsessionを置き換えたか。
    pub fn begin_session(&mut self, is_replaced: bool) {
        self.inbox.session = self.inbox.session.wrapping_add(1);
        self.inbox.has_replaced |= is_replaced;
        self.inbox.request = None;
        self.waiting = None;
    }

    /// 首のthreadが、伝えた入れ替わりを全部済ませたか。要った`stop`が失敗している間は`false`。
    #[must_use]
    pub const fn is_session_done(&self) -> bool {
        self.session_done == self.inbox.session
    }

    /// 指令を渡す。前の指令の答えを待っていれば、やめたことになる。
    ///
    /// # Errors
    ///
    /// 首が動いていれば、渡さずに断る。main loopが答えを待つ間は接触を読めず、読みが古くなって、その動きを止めてしまうためである。
    pub fn post(&mut self, command: ServoCommand) -> Result<Ticket, Rejection> {
        if self.status.is_busy {
            return Err(Rejection::Busy);
        }
        let ticket = Ticket(self.next_ticket);
        self.next_ticket = self.next_ticket.wrapping_add(1);
        self.inbox.request = Some(Request {
            ticket,
            session: self.inbox.session,
            command,
        });
        self.waiting = Some(ticket);
        self.reply = None;
        Ok(ticket)
    }

    /// `ticket`の答えが来ていれば取り出す。
    pub fn take_reply(&mut self, ticket: Ticket) -> Option<Result<(), Rejection>> {
        self.reply
            .take_if(|(replied, _)| *replied == ticket)
            .map(|(_, result)| result)
    }

    /// 待つのをやめる（module doc）。直前に答えが来ていれば、それを返す。
    pub fn give_up(&mut self, ticket: Ticket) -> Option<Result<(), Rejection>> {
        let reply = self.take_reply(ticket);
        if reply.is_none() && self.waiting == Some(ticket) {
            self.waiting = None;
            self.inbox.request = None;
        }
        reply
    }

    /// 首のthreadが最後に書いた状態。
    #[must_use]
    pub const fn status(&self) -> ServoStatus {
        self.status
    }
}

/// 首のthreadの側。
impl ServoMailbox {
    /// 値を写し取る。指令と、触れたことの印は、1回だけ渡る。
    pub(crate) fn collect(&mut self) -> Inbox {
        let inbox = self.inbox;
        self.inbox.request = None;
        self.inbox.unseen_touch = None;
        inbox
    }

    /// 状態と答えを書く。**main loopが待つのをやめていて、答えを渡せなければ`false`。**
    #[must_use = "渡せなければ、受けた指令を取り消す"]
    pub(crate) fn deliver(&mut self, outbox: Outbox) -> bool {
        self.session_done = outbox.session_done;
        if self.is_session_done() {
            self.inbox.has_replaced = false;
        }
        self.status = outbox.status;
        let Some((ticket, _)) = outbox.reply else {
            return true;
        };
        if self.waiting != Some(ticket) {
            return false;
        }
        self.waiting = None;
        self.reply = outbox.reply;
        true
    }
}

/// `poll`が`Some`を返すまで、`pause`を挟んで呼ぶ。`limit_ms`が過ぎたら`None`。
pub fn wait_for<T>(
    limit_ms: u64,
    clock: impl Fn() -> u64,
    mut pause: impl FnMut(),
    mut poll: impl FnMut() -> Option<T>,
) -> Option<T> {
    let started_ms = clock();
    loop {
        if let Some(value) = poll() {
            return Some(value);
        }
        if clock().saturating_sub(started_ms) >= limit_ms {
            return None;
        }
        pause();
    }
}
