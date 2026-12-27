//! 首のthreadの制御の1周（[`ServoControl::cycle`]）。**出力の口に触るのはここだけである。**
//!
//! firmwareは、servoだけを扱うthreadから短い間隔で`cycle`を呼ぶ。main loopとは[`ServoMailbox`]で値だけを受け渡す。
//!
//! - **main loopを待たない。**mailboxは待たずに借り（[`ShareMailbox::try_with`]）、取れなければ前の値を使う。main loopが固まっても
//!   （mailboxを借りたままでも）、接触の読みが古くなって止まる（[`crate::safety::ServoRunner`]のmodule doc）。
//! - 時刻は、値を受け取った後に読む。
//! - 失敗した`stop`は、`tick`の期限を待たず、毎周試し直す。sessionの入れ替わりで要った`stop`なら、成功するまで、入れ替わりを済ませたと伝えない。
//! - 受けた指令は、答えを渡せるまで出力しない。渡せなければ取り消す。
//!
//! ここではlogへ出さない。起きたことは[`ServoReport`]で返す。

use crate::safety::servo_mailbox::{Inbox, Outbox, Reply};
use crate::safety::{
    Drive, DriveOutcome, Ended, LinkWatch, MotionSink, Rejection, RunEnd, ServoCommand,
    ServoMailbox, ServoPort, ServoRunner, ServoStatus, Touch, drive_tick, fail_safe_on_loss,
    stop_on_new_session,
};

/// [`ServoRunner`]を持ち、[`ServoMailbox`]の値で進める。
pub struct ServoControl<P: ServoPort> {
    runner: ServoRunner<P>,
    link: LinkWatch,
    /// 最後に受け取った値。
    inbox: Inbox,
    /// 最後に見張りへ伝えた受信の時刻。
    noted_rx_ms: Option<u64>,
    /// 切り替えたsession。旧sessionの列を捨て、要れば`stop`を呼んだ（成否は問わない）。
    session_switched: u32,
    /// 要った`stop`も成功したsession。main loopへ、済ませた印として渡す。
    session_done: u32,
    /// 入れ替わりで要った`stop`が失敗し、まだ成功していないか。
    is_session_stop_due: bool,
    /// まだ渡せていない答え。
    reply: Option<Reply>,
    /// 答えを渡せなかった指令の取り消しが要るか。
    must_withdraw: bool,
}

/// Pi sessionの入れ替わりで、捨てたか止めたこと。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionChange<S> {
    /// 預かっていた列を捨てたか。
    pub discarded: bool,
    /// 止めたなら、その結果。
    pub stop: Option<Result<(), S>>,
}

/// 受信の途切れを最初に判定したこと。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkLost<S> {
    /// 途切れの累計。
    pub losses: u32,
    /// `stop`の結果。
    pub stop: Result<(), S>,
}

/// 預かっていた列に起きたこと。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeldEvent {
    /// 始めた。
    Started,
    /// 受信が途切れたので捨てた。
    LinkLost,
    /// 触れたか分からなくなったので捨てた。
    TouchUnknown,
    /// 期限が過ぎたので捨てた。
    Expired,
}

/// `tick`の失敗と、続けて呼んだ`stop`の結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TickFailed<T, S> {
    /// `tick`の失敗。
    pub error: T,
    /// `stop`の結果。
    pub stop: Result<(), S>,
}

/// [`ServoRunner`]の累計の写し。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServoCounts {
    /// [`ServoRunner::stop_failures`]。
    pub stop_failures: u32,
    /// [`ServoRunner::time_stops`]。
    pub time_stops: u32,
    /// [`ServoRunner::late_ends`]。
    pub late_ends: u32,
    /// [`ServoRunner::touch_lost_stops`]。
    pub touch_lost_stops: u32,
    /// [`ServoRunner::held_discards`]。
    pub held_discards: u32,
    /// [`ServoRunner::resume_failures`]。
    pub resume_failures: u32,
}

/// [`ServoControl::cycle`]で起きたこと。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServoReport<T, S, R> {
    /// 時刻。
    pub now_ms: u64,
    /// 答えを渡せなかった指令の取り消しと、その`stop`の結果。
    pub withdrawn: Option<Result<(), S>>,
    /// Pi sessionの入れ替わり。
    pub session: Option<SessionChange<S>>,
    /// 受信の途切れ。
    pub link_lost: Option<LinkLost<S>>,
    /// 預かっていた列。
    pub held: Option<HeldEvent>,
    /// 動きの終わり。
    pub ended: Option<Ended<S>>,
    /// `tick`の失敗。
    pub tick_failed: Option<TickFailed<T, S>>,
    /// 失敗していた`stop`の試し直し。成功と、失敗の累計が2の累乗になったときだけ`Some`（毎周は報告しない）。
    pub stop_retry: Option<Result<(), S>>,
    /// `resume`の失敗。
    pub resume_error: Option<R>,
    /// この周の後の累計。
    pub counts: ServoCounts,
}

impl<T, S, R> ServoReport<T, S, R> {
    /// 知らせることがあるか。
    #[must_use]
    pub const fn has_news(&self) -> bool {
        self.withdrawn.is_some()
            || self.session.is_some()
            || self.link_lost.is_some()
            || self.held.is_some()
            || self.ended.is_some()
            || self.tick_failed.is_some()
            || self.stop_retry.is_some()
            || self.resume_error.is_some()
    }
}

type Report<P> = ServoReport<
    <P as ServoPort>::TickError,
    <P as ServoPort>::StopError,
    <P as ServoPort>::ResumeError,
>;

/// [`ServoMailbox`]の借り方。firmwareはmutexで実装する。
pub trait ShareMailbox {
    /// 借りられれば`access`を呼び、その結果を返す。**ほかの側が借りていれば、待たずに`None`。**
    fn try_with<R>(&self, access: impl FnOnce(&mut ServoMailbox) -> R) -> Option<R>;
}

impl<P: ServoPort> ServoControl<P> {
    /// 接触は「分からない」、受信はまだ無いとして作る。
    #[must_use]
    pub const fn new(runner: ServoRunner<P>, link: LinkWatch) -> Self {
        Self {
            runner,
            link,
            inbox: Inbox::new(),
            noted_rx_ms: None,
            session_switched: 0,
            session_done: 0,
            is_session_stop_due: false,
            reply: None,
            must_withdraw: false,
        }
    }

    /// 1周進める。`is_tick_due`は、制御周期の`tick`の周か。
    #[must_use = "止めた理由と、止めの失敗をlogへ残す"]
    pub fn cycle(
        &mut self,
        mailbox: &impl ShareMailbox,
        clock: impl FnOnce() -> u64,
        is_tick_due: bool,
    ) -> Report<P> {
        if let Some(inbox) = mailbox.try_with(ServoMailbox::collect) {
            self.inbox = inbox;
        }
        let report = self.step(clock(), is_tick_due);
        let outbox = self.outbox();
        // 借りられなければ、次の周に渡す。
        if let Some(is_delivered) = mailbox.try_with(|mailbox| mailbox.deliver(outbox)) {
            self.must_withdraw = !is_delivered && self.has_accepted();
            self.reply = None;
        }
        report
    }

    /// 出力を止め、預かった列を捨て、起動し直すまで動かさない。首のthreadが、task watchdogへの合図に失敗したときに呼ぶ。
    /// 失敗した`stop`は、次の[`ServoControl::cycle`]から試し直す。
    ///
    /// # Errors
    ///
    /// 止められなかった失敗。
    pub fn halt(&mut self) -> Result<(), P::StopError> {
        self.runner.stop()
    }

    /// 受けた指令の答えを、まだ渡せていないか。
    const fn has_accepted(&self) -> bool {
        matches!(self.reply, Some((_, Ok(()))))
    }

    fn outbox(&self) -> Outbox {
        Outbox {
            session_done: self.session_done,
            reply: self.reply,
            status: ServoStatus {
                limiter: self.runner.counters(),
                // 接触が分からなければ、答えは`busy`でなく`hardware_unavailable`なので、首の側で答える。
                is_busy: self.runner.is_running() && self.inbox.touch != Touch::Unknown,
                is_holding: self.runner.is_holding(),
                touch_refusals: self.runner.touch_refusals(),
                touch_unknown_refusals: self.runner.touch_unknown_refusals(),
            },
        }
    }

    fn step(&mut self, now_ms: u64, is_tick_due: bool) -> Report<P> {
        let stop_was_pending = self.runner.stop_pending();
        let request = self.inbox.request.take();
        // 新しい指令かsessionが来たなら、main loopは前の指令の答えを待っていない。
        let is_abandoned = request.is_some() || self.inbox.session != self.session_switched;
        let withdrawn = (self.must_withdraw || (is_abandoned && self.has_accepted()))
            .then(|| self.runner.withdraw());
        if withdrawn.is_some() {
            self.must_withdraw = false;
            self.reply = None;
        }
        let session = self.change_session();

        if self.inbox.last_rx_ms != self.noted_rx_ms {
            self.noted_rx_ms = self.inbox.last_rx_ms;
            if let Some(rx_ms) = self.noted_rx_ms {
                self.link.note_rx(rx_ms);
            }
        }
        let was_holding = self.runner.is_holding();
        let link_lost =
            fail_safe_on_loss(&mut self.link, &mut self.runner, now_ms).map(|stop| LinkLost {
                losses: self.link.losses(),
                stop,
            });
        let touch = self.inbox.unseen_touch.take().unwrap_or(self.inbox.touch);
        let ended = self.runner.poll(now_ms, touch, self.inbox.touch_read_at_ms);
        let held = if !was_holding || self.runner.is_holding() {
            None
        } else if link_lost.is_some() {
            Some(HeldEvent::LinkLost)
        } else if self.runner.is_running() {
            Some(HeldEvent::Started)
        } else if ended
            .as_ref()
            .is_some_and(|end| matches!(end.reason, RunEnd::PointRejected(_)))
        {
            // 始められなかった理由は`ended`が持つ。
            None
        } else if touch == Touch::Unknown {
            Some(HeldEvent::TouchUnknown)
        } else {
            Some(HeldEvent::Expired)
        };

        let mut stop_retry = None;
        let mut tick_failed = None;
        if stop_was_pending && self.runner.stop_pending() {
            let result = self.runner.stop();
            if result.is_ok() || self.runner.stop_failures().is_power_of_two() {
                stop_retry = Some(result);
            }
        } else if is_tick_due
            && !self.has_accepted()
            && let DriveOutcome::Stopped { tick_error, stop } = drive_tick(&mut self.runner)
        {
            tick_failed = Some(TickFailed {
                error: tick_error,
                stop,
            });
        }
        self.is_session_stop_due &= self.runner.stop_pending();
        if !self.is_session_stop_due {
            self.session_done = self.session_switched;
        }

        if let Some(request) = request {
            let result = if request.session == self.session_switched {
                self.admit(request.command)
            } else {
                Err(Rejection::ServoUnavailable)
            };
            self.reply = Some((request.ticket, result));
        }

        ServoReport {
            now_ms,
            withdrawn,
            session,
            link_lost,
            held,
            ended,
            tick_failed,
            stop_retry,
            resume_error: self.runner.take_resume_error(),
            counts: ServoCounts {
                stop_failures: self.runner.stop_failures(),
                time_stops: self.runner.time_stops(),
                late_ends: self.runner.late_ends(),
                touch_lost_stops: self.runner.touch_lost_stops(),
                held_discards: self.runner.held_discards(),
                resume_failures: self.runner.resume_failures(),
            },
        }
    }

    fn change_session(&mut self) -> Option<SessionChange<P::StopError>> {
        if self.inbox.session == self.session_switched {
            return None;
        }
        self.session_switched = self.inbox.session;
        let discarded = self.runner.is_holding();
        let has_started = self.runner.has_started();
        let stop = stop_on_new_session(&mut self.runner, self.inbox.has_replaced, has_started);
        self.is_session_stop_due |= matches!(stop, Some(Err(_)));
        (discarded || stop.is_some()).then_some(SessionChange { discarded, stop })
    }

    fn admit(&mut self, command: ServoCommand) -> Result<(), Rejection> {
        match command {
            ServoCommand::Single { name, target } => {
                self.runner.admit(&ServoCommand::single(name, target))
            }
            ServoCommand::Plan(request) => self.runner.admit_plan(&request),
        }
    }
}
