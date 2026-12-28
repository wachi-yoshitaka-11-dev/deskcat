//! ESP32 peer sessionの状態（ESP32の`sid`の記録、`stale_session`判定、Piの要求への応答の相関）。
//!
//! [`crate::serial::session::Session`]はbyte<->frameの往復とPi自身の送信sessionを持つが、
//! **相手（ESP32）の`sid`と`stale_session`判定は持たない**（`session.rs`のmodule doc参照）。この型がそれを持つ。
//!
//! 仕様の正本は`docs/protocol/esp32-pi-protocol.md`の「`boot`」「`status`」「`hello`」「`get_status`」「Acknowledgement」「受信動作」「ESP32が再起動した場合」。
//! **ESP32の`sid`は、最初に届いた`boot`か、Piの`hello`へのACKの`envelope`のどちらか先の方で覚える。**
//! `boot`へACKは返さない（仕様の「`boot`」）。覚えた後に別の`sid`を見たら、ESP32が再起動したとみなし、
//! 呼び出し側へ知らせる（[`BootOutcome::Rebooted`]、[`PeerRejection::Esp32SidChanged`]）。呼び出し側は
//! processを終え、起こし直される（仕様の「ESP32が再起動した場合」）。この型は旧sessionの`sid`も、duplicate履歴も持たない。
//!
//! `PeerSession`はbyte列やtransportを持たない。呼び出し側が
//! [`crate::serial::session::Session::pump_read`]で復元した[`Frame`]をここへ渡し、
//! 返ってきた判断に従って[`crate::serial::session::Session::send`]で送る。

use core::time::Duration;
use std::collections::HashMap;

use deskcat_core::protocol::{Ack, AckStatus, Boot, ErrorCode, Frame, Message, Status};

use crate::serial::config::RetryPolicy;

/// Piが送った、応答待ちの要求。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum OutstandingKind {
    /// `ping`（仕様の「`ping`」）。
    Ping,
    /// `get_status`（仕様の「`get_status`」）。
    GetStatus,
    /// `set_expression`（仕様の「`set_expression`」）。ACKを要するcommandであり（仕様の「受信動作」の表「Pi→ESP32」）、timeout後の
    /// 再送は`ping`／`get_status`と同じ[`PeerSession::poll_outstanding`]の経路に乗る（仕様の「Retryとduplicate処理」）。
    /// 回数は[`RetryPolicy`]に従う。
    /// 仕様の「Retryとduplicate処理」は「状態設定commandはidempotentにする」と定めている。
    SetExpression,
    /// `show_text`（仕様の「`show_text`」）。ACKを相関し、応答が無ければ同じ要求を再送する。
    ShowText,
    /// `play_motion`（仕様の「`play_motion`」）。ACKを相関するためだけに持ち、**再送しない**（仕様の「Retryとduplicate処理」）。
    /// ほかの要求が再送を終えて取り下げるまでと同じ長さだけACKを待ち、無ければ取り下げる。
    PlayMotion,
    /// Pi自身の`hello`（仕様の「`hello`」）。**[`PeerSession::note_hello_sent`]だけが記録し、
    /// [`PeerSession::poll_outstanding`]の対象にしない**（`hello`の再送と回数は`crate::daemon`が持つ）。
    /// [`CorrelatedAck::request`]にだけ現れる。
    Hello,
}

impl OutstandingKind {
    /// `message`が追跡対象なら、その種別を返す。
    ///
    /// **呼び出し側が`kind`を別途指定する経路を作らない。**`kind`と`message`を
    /// 別々の引数で受け取ると、両者が食い違う値を渡せてしまう
    /// （例えば`kind: Ping`なのに`message: Message::Hello(..)`）。この場合
    /// [`CorrelatedAck::request`]や[`OutstandingAction::Retry`]の種別が、
    /// 実際にwireへ送った`message`と食い違ったまま報告される。`message`から
    /// `kind`を導くことで、この食い違いをそもそも作れないようにする。
    fn classify(message: &Message) -> Option<Self> {
        match message {
            Message::Ping => Some(Self::Ping),
            Message::GetStatus => Some(Self::GetStatus),
            Message::SetExpression(_) => Some(Self::SetExpression),
            Message::ShowText(_) => Some(Self::ShowText),
            Message::PlayMotion(_) => Some(Self::PlayMotion),
            _ => None,
        }
    }

    /// ACKが無いとき、同じ`(sid, id)`で再送してよいか。
    const fn is_resent(self) -> bool {
        !matches!(self, Self::PlayMotion)
    }
}

/// [`PeerSession::poll_outstanding`]が応答待ちの要求へ下す判断。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OutstandingAction {
    /// ACK timeoutを超えたが、再送予算がまだ残っている。同じ`id`で再送してよい。
    /// [`Message`]は送信時にそのまま保持しておいたものであり、**種別から
    /// 組み直したものではない。**
    Retry(OutstandingKind, Message),
    /// 再送予算を使い切った。要求を取り下げた。
    GaveUp(OutstandingKind),
}

/// Piが送った、応答待ちの要求。送信したmessage自体、送信時刻、これまでの
/// 再送回数を持つ。
///
/// **種別（[`OutstandingKind`]）だけでなく、送信した[`Message`]そのものを保持する。**
/// payloadを持つ種別（`set_expression`など）では、種別からの復元は
/// 「元と違うpayloadで静かに再送する」という、気づきにくい壊れ方をする。
/// 実際に送ったmessageを保持しておけば、再送は常に元のmessageのままである。
#[derive(Debug, Clone)]
struct OutstandingEntry {
    kind: OutstandingKind,
    message: Message,
    /// 最後に送信した（または再送した）時刻。
    sent_at_ms: u64,
    /// これまでの再送回数。最初の送信では0。再送しない種別（`play_motion`）では、待ち直した回数。
    retries: u32,
}

/// Piの要求と相関しないmessage、または現在のESP32 sessionでないmessageを受けた理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PeerRejection {
    /// ESP32の`sid`をまだ覚えていない間に届いた`status`かevent（仕様の「Error code」、「Session切り替えは`hello`だけが起こす」）。
    StaleSession,
    /// 覚えたESP32の`sid`と違う`sid`のmessage。ESP32が再起動したとみなす（仕様の「ESP32が再起動した場合」）。
    /// 呼び出し側はprocessを終える。
    Esp32SidChanged,
    /// Piが送っていない要求への相関ACK、または`reply_sid`がPi自身の現在sessionと一致しないACK（仕様の「Acknowledgement」）。
    UnmatchedAck,
}

impl PeerRejection {
    /// 計上する[`ErrorCode`]。
    #[must_use]
    pub const fn code(self) -> ErrorCode {
        match self {
            Self::StaleSession | Self::Esp32SidChanged => ErrorCode::StaleSession,
            Self::UnmatchedAck => ErrorCode::InvalidPayload,
        }
    }
}

/// `boot`を受けた結果。**ACKは返さない**（仕様の「`boot`」）。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BootOutcome {
    /// ESP32の`sid`を初めて覚えた。
    Established {
        /// ESP32の`sid`。
        sid: u32,
        /// `boot`のpayload。
        boot: Boot,
    },
    /// 覚えた`sid`と同じ`sid`の`boot`（Piの`hello`のACKで先に覚えていた場合など）。何も変えない。
    Known,
    /// 覚えた`sid`と違う`sid`の`boot`。ESP32が再起動した（仕様の「ESP32が再起動した場合」）。呼び出し側はprocessを終える。
    Rebooted {
        /// 覚えていたESP32の`sid`。
        previous: u32,
        /// 新しい`boot`の`sid`。
        sid: u32,
    },
}

/// Piが送った要求への相関を取れた`ack`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrelatedAck {
    /// 対応する要求の種類。
    pub request: OutstandingKind,
    /// 届いたACK。
    pub ack: Ack,
}

/// [`PeerSession::accept_status`]が受理した`status`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedStatus {
    /// 受理した`status`。
    pub status: Status,
    /// Piが送った`get_status`への応答として待っていたものか（仕様の「`get_status`」）。
    ///
    /// `false`は、`get_status`の`ok` ACKを受けていない時点で届いた`status`である。
    /// **`false`を異常として拒否しない。**区別を呼び出し側へ渡すだけである。
    pub solicited: bool,
}

/// Pi側で観測するcounter（仕様の「受信動作」が、受けずに捨てた件数をPiが保持すると定める）。
///
/// `parse_errors`に当たるものは、lineを復元する層の[`crate::serial::SessionCounters::rejected_in`]が
/// 持つ。ここはframeを復元できた後の拒否と確立だけを数える。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct PeerCounters {
    /// ESP32の`sid`を覚えた回数（仕様の「`status`」の`session_switches`に当たる。processの中では0か1）。
    pub session_switches: u64,
    /// `stale_session`で拒否・遮蔽した件数（覚えた`sid`と違う`sid`を含む）。
    pub stale_sessions: u64,
    /// Piの要求と相関しなかったACKの件数（仕様の「Acknowledgement」）。
    pub unmatched_acks: u64,
    /// ESP32→Piで定義されていないtypeを無視した件数（仕様の「Envelope」、「受信動作」）。
    pub unknown_types: u64,
}

/// ESP32 peer sessionの状態。
#[derive(Debug)]
pub struct PeerSession {
    /// 覚えたESP32の`sid`。最初の`boot`か、Piの`hello`へのACKを受けるまでは`None`。
    esp32_sid: Option<u32>,
    /// Piが送った、応答待ちの要求。`session.send`で割り当てた`id`をkeyにする。
    ///
    /// **容量の上限を持たない。**ACKが返る、[`Self::poll_outstanding`]が取り下げる、
    /// [`Self::forget_sent`]を呼ぶ、のいずれかで抜けるまで残る。上限が無い代わり、呼び出し側が
    /// [`Self::poll_outstanding`]を一定間隔で呼び続けることに頼っている。
    outstanding: HashMap<u32, OutstandingEntry>,
    /// Piの`hello`の`ok`のACKの後の`get_status`（仕様の「ESP32が再起動した場合」の手順4）を、まだenqueueできていないか。
    ///
    /// その直後の送信が失敗し、予約を残す`SendError`だった場合にtrueになる
    /// （どれが当たるかは`coordinator.rs`の`keeps_status_sync`だけが決める。理由は`try_send_get_status`の表）。
    /// この時点では`note_sent`が呼ばれていないため`outstanding`には何も残らず、
    /// [`Self::poll_outstanding`]の対象にもならない——このflagが唯一の記録である。
    /// `note_sent`が`get_status`をenqueueした時点で自動的に落ちる
    /// （[`Self::note_sent`]のdoc参照）。以後のACK到達までの再送は
    /// `outstanding`／[`Self::poll_outstanding`]が引き継ぐ。このflagは
    /// enqueueできたかどうかだけを表し、ACKが来たかどうかは表さない。
    status_sync_pending: bool,
    /// `get_status`の`ok` ACKを受け、まだ`status`を受けていないか（仕様の「`get_status`」）。
    /// 次に届いた現在sessionの`status`を応答として扱うために使う（[`AcceptedStatus`]）。
    status_awaited: bool,
    /// Piが最後に送った`hello`の`id`で、まだACKを受けていないもの（仕様の「`hello`」）。
    ///
    /// **最新の1件だけを持つ。**古い`hello`へ遅れて届いたACKは[`PeerRejection::UnmatchedAck`]になる。
    /// 消すのは、相関したACKを受けたときだけである。
    ///
    /// `outstanding`と分けるのは、[`Self::poll_outstanding`]の再送の対象にしないためである
    /// （[`OutstandingKind::Hello`]のdoc参照）。
    pending_hello: Option<u32>,
    /// 最後に知らせた、ESP32の`sid`と起動の理由（[`Self::is_new_reset_reason`]）。
    reported_reset_reason: Option<(u32, String)>,
    counters: PeerCounters,
}

impl Default for PeerSession {
    fn default() -> Self {
        Self::new()
    }
}

impl PeerSession {
    /// 未確立のsessionを作る。
    #[must_use]
    pub fn new() -> Self {
        Self {
            esp32_sid: None,
            outstanding: HashMap::new(),
            status_sync_pending: false,
            status_awaited: false,
            pending_hello: None,
            reported_reset_reason: None,
            counters: PeerCounters::default(),
        }
    }

    /// これまでのcounter。
    #[must_use]
    pub const fn counters(&self) -> PeerCounters {
        self.counters
    }

    /// `get_status`の`ok` ACKを受け、`status`をまだ受けていないか（仕様の「`get_status`」）。
    #[must_use]
    pub const fn status_awaited(&self) -> bool {
        self.status_awaited
    }

    /// 拒否を[`PeerCounters`]へ計上する。
    fn count_rejection(&mut self, rejection: PeerRejection) {
        let counter = match rejection {
            PeerRejection::StaleSession | PeerRejection::Esp32SidChanged => {
                &mut self.counters.stale_sessions
            }
            PeerRejection::UnmatchedAck => &mut self.counters.unmatched_acks,
        };
        *counter = counter.saturating_add(1);
    }

    /// ESP32→Piで定義されていないtypeを受けたと計上する（仕様の「Envelope」、「受信動作」）。
    ///
    /// `hello`・`ping`・`get_status`・`set_expression`・`show_text`・`play_motion`はPi→ESP32のmessageであり、Piが受ける方向では
    /// 定義されていない。仕様の「受信動作」は、Piが受けた`hello`を`unknown_type`として扱い、応答せず、
    /// session遷移も行わないと定める。**`sid`の判定より先に扱う**（仕様の「Envelope」）ため、
    /// `stale_sessions`には数えない。
    pub fn note_undefined_type(&mut self) {
        self.counters.unknown_types = self.counters.unknown_types.saturating_add(1);
    }

    /// 覚えたESP32の`sid`。まだ覚えていなければ`None`。
    #[must_use]
    pub const fn esp32_sid(&self) -> Option<u32> {
        self.esp32_sid
    }

    /// Piが送った要求を記録する。`session.send`が返した`id`と、実際に送った
    /// `message`をそのまま渡す。記録していない`id`へのACKは
    /// [`PeerRejection::UnmatchedAck`]になる。
    ///
    /// **`kind`は`message`から導く**（呼び出し側が別々に指定する経路は無い。
    /// `OutstandingKind::classify`参照）。`message`が`ping`／`get_status`／
    /// `set_expression`／`show_text`／`play_motion`のいずれでもない場合は追跡せず`None`を返す。
    ///
    /// **`message`が`get_status`なら、[`Self::status_sync_pending`]も
    /// 合わせて`false`にする。**呼び出し側へ2手を強いると対が崩れうるため、
    /// 1手にまとめている。
    #[must_use = "Noneは追跡されなかったことを意味する。無視すると、応答が来ても相関しない"]
    pub fn note_sent(
        &mut self,
        id: u32,
        message: Message,
        sent_at_ms: u64,
    ) -> Option<OutstandingKind> {
        let kind = OutstandingKind::classify(&message)?;
        self.outstanding.insert(
            id,
            OutstandingEntry {
                kind,
                message,
                sent_at_ms,
                retries: 0,
            },
        );
        if matches!(kind, OutstandingKind::GetStatus) {
            self.status_sync_pending = false;
        }
        Some(kind)
    }

    /// Pi自身が送った`hello`の`id`を記録する。前に記録した`id`は置き換える
    /// （`pending_hello`のdoc参照）。
    ///
    /// **再送の対象にしない。**`hello`の再送と回数は`crate::daemon`が持つ。ここで扱うのは、
    /// 届いたACKをこの`hello`と相関させることだけである（[`Self::correlate_ack`]）。
    pub fn note_hello_sent(&mut self, id: u32) {
        self.pending_hello = Some(id);
    }

    /// `hello`の`ok`のACKの後の`get_status`（仕様の「ESP32が再起動した場合」の手順4）を、まだ送れていないと記録する。
    ///
    /// 呼び出し側が送信を試みて失敗した直後に呼ぶ。[`Self::status_sync_pending`]が
    /// `true`を返すようになり、次に送信を試みる契機になる。
    pub fn mark_status_sync_pending(&mut self) {
        self.status_sync_pending = true;
    }

    /// `hello`の`ok`のACKの後の`get_status`を、送り直しても送れないと確定したと記録する。
    ///
    /// 送り直しても、`Session`を替えても結果が変わらない失敗の直後に呼ぶ
    /// （どの`SendError`が当たるかは`coordinator.rs`の`keeps_status_sync`だけが決める）。
    /// [`Self::status_sync_pending`]が`false`へ戻り、再試行の契機が消える。
    /// **送れた場合に落とすのは[`Self::note_sent`]であり、この関数ではない。**
    pub fn clear_status_sync_pending(&mut self) {
        self.status_sync_pending = false;
    }

    /// `hello`の`ok`のACKの後の`get_status`を、まだ送れていないか。
    ///
    /// `true`なら、呼び出し側は`get_status`を送り直し、成功したら
    /// [`Self::note_sent`]を呼ぶ。`note_sent`が`message`を`get_status`として
    /// 分類した時点でこのflagを自動的に落とすため、呼び出し側が別途
    /// 落とす必要はない。
    #[must_use]
    pub const fn status_sync_pending(&self) -> bool {
        self.status_sync_pending
    }

    /// 応答待ちの要求を1件取り下げる。記録していない`id`なら`None`を返す。
    ///
    /// **ACK timeoutに基づく自動的な取り下げは[`Self::poll_outstanding`]が行う。**
    /// こちらは呼び出し側が別の理由で明示的に取り下げるためにある。
    pub fn forget_sent(&mut self, id: u32) -> Option<OutstandingKind> {
        self.outstanding.remove(&id).map(|entry| entry.kind)
    }

    /// ACK timeoutを超えた応答待ちの要求を判定する。
    ///
    /// timeoutに達していない要求は対象にしない。timeoutに達した要求のうち、
    /// 再送予算（[`RetryPolicy::max_retries`]）がまだ残っているものは`retries`を
    /// 1増やし送信時刻を`now_ms`へ更新したうえで保持し、
    /// [`OutstandingAction::Retry`]として返す。予算を使い切ったものは取り下げ、
    /// [`OutstandingAction::GaveUp`]として返す。**再送そのものは行わない**
    /// （送信はtransportを持つ[`crate::serial::Session`]の役割。module doc参照）。
    ///
    /// `play_motion`には[`OutstandingAction::Retry`]を返さない。同じ長さだけ待って取り下げる。
    ///
    /// `now_ms`は[`Self::note_sent`]へ渡した`sent_at_ms`と同じ時計（送信側の
    /// uptime。仕様の「Envelope」）で、単調に増加する値を渡す（巻き戻るとそのentryがtimeoutを
    /// 検出できなくなる）。
    ///
    /// `policy`を`Self`が保持せず引数で受け取るのは、この型が`SerialConfig`を
    /// 持たないためである（`PeerSession`はbyte列やtransportを持たない。
    /// module doc参照）。呼び出しをまたいだ一貫性は呼び出し側の責務であり、
    /// [`crate::serial::retry_due_requests`]が毎回`session.config().retry()`から
    /// 読むことでそれを保っている。
    pub fn poll_outstanding(
        &mut self,
        now_ms: u64,
        policy: &RetryPolicy,
    ) -> Vec<(u32, OutstandingAction)> {
        let mut due = Vec::new();
        self.outstanding.retain(|&id, entry| {
            let elapsed = Duration::from_millis(now_ms.saturating_sub(entry.sent_at_ms));
            if elapsed < policy.ack_timeout() {
                return true;
            }
            if entry.retries >= policy.max_retries() {
                due.push((id, OutstandingAction::GaveUp(entry.kind)));
                false
            } else {
                entry.retries += 1;
                entry.sent_at_ms = now_ms;
                if entry.kind.is_resent() {
                    due.push((
                        id,
                        OutstandingAction::Retry(entry.kind, entry.message.clone()),
                    ));
                }
                true
            }
        });
        due
    }

    /// 応答待ちの要求の件数。**個々の`id`は特定しない。**呼び出し側が、放置された
    /// 要求が際限なく積み上がっていないかを観測するために使う。特定の`id`を
    /// timeout扱いにするかどうかの判断は、呼び出し側が別途持つ情報（送信時刻など）に基づく。
    #[must_use]
    pub fn outstanding_len(&self) -> usize {
        self.outstanding.len()
    }

    /// ESP32の`sid`を初めて覚える。
    fn establish(&mut self, sid: u32) {
        self.esp32_sid = Some(sid);
        self.counters.session_switches = self.counters.session_switches.saturating_add(1);
    }

    /// `sid`が覚えたESP32の`sid`と違うなら[`PeerRejection::Esp32SidChanged`]、まだ覚えていなければ
    /// [`PeerRejection::StaleSession`]を返す。
    fn check_current(&self, envelope_sid: u32) -> Result<(), PeerRejection> {
        match self.esp32_sid {
            Some(current) if current == envelope_sid => Ok(()),
            Some(_) => Err(PeerRejection::Esp32SidChanged),
            None => Err(PeerRejection::StaleSession),
        }
    }

    /// `boot`を受ける（仕様の「`boot`」、「ESP32が再起動した場合」）。**ACKは返さない。**
    ///
    /// まだ`sid`を覚えていなければ覚える。覚えた`sid`と違えば[`BootOutcome::Rebooted`]を返し、
    /// 何も変えない（呼び出し側がprocessを終える）。
    pub fn handle_boot(&mut self, sid: u32, boot: Boot) -> BootOutcome {
        match self.esp32_sid {
            None => {
                self.establish(sid);
                BootOutcome::Established { sid, boot }
            }
            Some(current) if current == sid => BootOutcome::Known,
            Some(previous) => {
                self.count_rejection(PeerRejection::Esp32SidChanged);
                BootOutcome::Rebooted { previous, sid }
            }
        }
    }

    /// `ack`を、Piが送った要求と相関させる（仕様の「Acknowledgement」）。
    ///
    /// 検査する条件は仕様の「Acknowledgement」のとおり: envelopeの`sid`が現在のESP32 session、
    /// `reply_sid`がPi自身の現在session、`reply_to`が未完了の要求である。
    ///
    /// 相関が取れたACKは、`status`が`ok`でも`rejected`でも要求を完了させる
    /// （`rejected`は終端の応答であり、再送の対象ではない）。`get_status`への`ok`なら、
    /// 続けて届く`status`を応答として待つ（[`Self::status_awaited`]、「`get_status`」）。
    ///
    /// 同じ`reply_to`への2件目のACK（Piが再送し、ESP32が保持ACKを返した場合など）は、
    /// 1件目で要求が完了しているため[`PeerRejection::UnmatchedAck`]になる。
    ///
    /// **Piの`hello`へのACK**（[`Self::note_hello_sent`]）も相関し、[`OutstandingKind::Hello`]として返す。
    /// **ESP32の`sid`をまだ覚えていなければ、このACKのenvelopeの`sid`を覚える**（仕様の「`hello`」、「Piが再起動した場合」）。
    ///
    /// # Errors
    ///
    /// envelopeの`sid`が覚えた`sid`と異なる場合は[`PeerRejection::Esp32SidChanged`]、
    /// `reply_sid`がPi自身の現在sessionと異なる場合、または`reply_to`が記録した未完了の要求でない場合は
    /// [`PeerRejection::UnmatchedAck`]を返す。
    pub fn correlate_ack(
        &mut self,
        envelope_sid: u32,
        our_sid: u32,
        ack: Ack,
    ) -> Result<CorrelatedAck, PeerRejection> {
        let result = self.correlate(envelope_sid, our_sid, ack);
        if let Err(rejection) = result {
            self.count_rejection(rejection);
        }
        result
    }

    fn correlate(
        &mut self,
        envelope_sid: u32,
        our_sid: u32,
        ack: Ack,
    ) -> Result<CorrelatedAck, PeerRejection> {
        let answers_hello = ack.reply_sid == our_sid && self.pending_hello == Some(ack.reply_to);
        match self.esp32_sid {
            Some(current) if current != envelope_sid => {
                return Err(PeerRejection::Esp32SidChanged);
            }
            Some(_) => {}
            None if answers_hello => self.establish(envelope_sid),
            None => return Err(PeerRejection::UnmatchedAck),
        }
        if ack.reply_sid != our_sid {
            return Err(PeerRejection::UnmatchedAck);
        }
        if answers_hello {
            self.pending_hello = None;
            return Ok(CorrelatedAck {
                request: OutstandingKind::Hello,
                ack,
            });
        }
        let Some(entry) = self.outstanding.remove(&ack.reply_to) else {
            return Err(PeerRejection::UnmatchedAck);
        };
        if matches!(entry.kind, OutstandingKind::GetStatus) && ack.status == AckStatus::Ok {
            self.status_awaited = true;
        }
        Ok(CorrelatedAck {
            request: entry.kind,
            ack,
        })
    }

    /// `status`を検査する（仕様の「Session切り替えは`hello`だけが起こす」・「受信動作」）。ESP32からのeventであり、
    /// Piは応答を返さない。
    ///
    /// 受理した`status`が`get_status`への応答として待っていたものかを
    /// [`AcceptedStatus::solicited`]で返し、待ちを解く（仕様の「`get_status`」）。
    ///
    /// # Errors
    ///
    /// envelopeの`sid`が覚えた`sid`でなければ[`PeerRejection`]を返す（`check_current`）。
    /// この場合、`get_status`への応答の待ちは解かない。
    pub fn accept_status(
        &mut self,
        envelope_sid: u32,
        status: Status,
    ) -> Result<AcceptedStatus, PeerRejection> {
        if let Err(rejection) = self.check_current(envelope_sid) {
            self.count_rejection(rejection);
            return Err(rejection);
        }
        let solicited = core::mem::take(&mut self.status_awaited);
        Ok(AcceptedStatus { status, solicited })
    }

    /// ESP32の起動の理由が、前に知らせたものと違えば`true`を返し、覚える。
    ///
    /// `status`は繰り返し届くので、logは変わったときだけにする。同じ`sid`・同じ理由の再起動は見分けられない。
    /// processを起こし直すと、同じ起動の理由をもう一度書く。行の数を、ESP32が再起動した回数と読まない。
    pub fn is_new_reset_reason(&mut self, sid: u32, reset_reason: &str) -> bool {
        let is_known = self
            .reported_reset_reason
            .as_ref()
            .is_some_and(|(s, r)| *s == sid && r == reset_reason);
        if !is_known {
            self.reported_reset_reason = Some((sid, reset_reason.to_owned()));
        }
        !is_known
    }

    /// ESP32→Piのevent（`head_touched`、`tapped`、`shaken`、`environment`、`servo_fault`）を
    /// 受けてよいかを判定する。
    ///
    /// eventには応答を返さない（返す先の要求が無い。仕様の「受信動作」）。
    ///
    /// # Errors
    ///
    /// envelopeの`sid`が覚えた`sid`でなければ[`PeerRejection`]を返し、`stale_sessions`へ計上する
    /// （`check_current`）。
    pub fn accept_event(&mut self, envelope_sid: u32) -> Result<(), PeerRejection> {
        self.check_current(envelope_sid)
            .inspect_err(|rejection| self.count_rejection(*rejection))
    }

    /// 復元した[`Frame`]の送信元`sid`が、覚えたESP32の`sid`と一致するか。
    ///
    /// 判定だけを行い、計数しない。ESP32→Piのeventの判定と計数は[`Self::accept_event`]が行う。
    #[must_use]
    pub fn is_current_session(&self, frame: &Frame) -> bool {
        self.esp32_sid == Some(frame.envelope.sid)
    }
}

#[cfg(test)]
mod tests {
    use deskcat_core::protocol::{DisplayStatus, ProtocolCounters, SensorStatus, ServoStatus};

    use core::time::Duration;

    use super::{
        Ack, AckStatus, Boot, BootOutcome, OutstandingAction, OutstandingKind, PeerRejection,
        PeerSession, RetryPolicy, Status,
    };

    fn boot() -> Boot {
        Boot {
            firmware: "0.1.0".to_owned(),
            board: "esp32".to_owned(),
            reset_reason: "power_on".to_owned(),
        }
    }

    fn hello_ack(reply_sid: u32, reply_to: u32) -> Ack {
        Ack {
            reply_sid,
            reply_to,
            status: AckStatus::Ok,
            code: None,
            detail: None,
        }
    }

    /// 最初の`boot`でESP32の`sid`を覚える。**ACKは返さない**（`BootOutcome`は返信を持たない）。
    #[test]
    fn a_first_boot_establishes_the_esp32_sid() {
        let mut peer = PeerSession::new();
        assert_eq!(peer.esp32_sid(), None);

        let outcome = peer.handle_boot(41_207, boot());

        assert!(matches!(
            outcome,
            BootOutcome::Established { sid: 41_207, .. }
        ));
        assert_eq!(peer.esp32_sid(), Some(41_207));
        assert_eq!(peer.counters().session_switches, 1);
    }

    /// 覚えた`sid`と同じ`sid`の`boot`は何も変えない（`hello`のACKで先に覚えていた場合）。
    #[test]
    fn a_boot_with_the_known_sid_changes_nothing() {
        let mut peer = PeerSession::new();
        let _ = peer.handle_boot(41_207, boot());

        assert_eq!(peer.handle_boot(41_207, boot()), BootOutcome::Known);
        assert_eq!(peer.esp32_sid(), Some(41_207));
        assert_eq!(peer.counters().session_switches, 1);
    }

    /// 覚えた`sid`と違う`sid`の`boot`は再起動として知らせ、覚えた`sid`は変えない。
    #[test]
    fn a_boot_with_another_sid_reports_a_reboot() {
        let mut peer = PeerSession::new();
        let _ = peer.handle_boot(41_207, boot());

        assert_eq!(
            peer.handle_boot(90_000, boot()),
            BootOutcome::Rebooted {
                previous: 41_207,
                sid: 90_000
            }
        );
        assert_eq!(peer.esp32_sid(), Some(41_207));
        assert_eq!(peer.counters().stale_sessions, 1);
    }

    /// `boot`が届かなくても、Piの`hello`へのACKの`envelope`でESP32の`sid`を覚える。
    #[test]
    fn a_hello_ack_establishes_the_esp32_sid_without_a_boot() {
        let mut peer = PeerSession::new();
        peer.note_hello_sent(1);

        let correlated = peer
            .correlate_ack(41_207, 90_312, hello_ack(90_312, 1))
            .expect("helloのACKは相関する");

        assert_eq!(correlated.request, OutstandingKind::Hello);
        assert_eq!(peer.esp32_sid(), Some(41_207));
        assert_eq!(peer.counters().session_switches, 1);
        // その後に届いた同じ`sid`の`boot`は何も変えない。
        assert_eq!(peer.handle_boot(41_207, boot()), BootOutcome::Known);
    }

    /// `sid`を覚える前の、`hello`への応答でないACKは相関しない（`sid`も覚えない）。
    #[test]
    fn an_ack_that_does_not_answer_the_hello_does_not_establish() {
        let mut peer = PeerSession::new();
        peer.note_hello_sent(1);

        assert_eq!(
            peer.correlate_ack(41_207, 90_312, hello_ack(90_312, 2)),
            Err(PeerRejection::UnmatchedAck)
        );
        assert_eq!(peer.esp32_sid(), None);
    }

    #[test]
    fn correlate_ack_matches_a_pending_request() {
        let mut peer = PeerSession::new();
        let _ = peer.handle_boot(41_207, boot());
        let _ = peer.note_sent(7, super::Message::Ping, 100);

        let ack = Ack {
            reply_sid: 90_312,
            reply_to: 7,
            status: AckStatus::Ok,
            code: None,
            detail: None,
        };
        let correlated = peer
            .correlate_ack(41_207, 90_312, ack)
            .expect("相関が取れる");
        assert_eq!(correlated.request, OutstandingKind::Ping);

        // 消費済み。同じreply_toを二度使えない。
        let ack_again = Ack {
            reply_sid: 90_312,
            reply_to: 7,
            status: AckStatus::Ok,
            code: None,
            detail: None,
        };
        assert_eq!(
            peer.correlate_ack(41_207, 90_312, ack_again),
            Err(PeerRejection::UnmatchedAck)
        );
    }

    #[test]
    fn correlate_ack_reports_a_sid_change_after_establishment() {
        let mut peer = PeerSession::new();
        let _ = peer.handle_boot(41_207, boot());
        let _ = peer.note_sent(7, super::Message::GetStatus, 100);

        let ack = Ack {
            reply_sid: 90_312,
            reply_to: 7,
            status: AckStatus::Ok,
            code: None,
            detail: None,
        };
        assert_eq!(
            peer.correlate_ack(99_999, 90_312, ack),
            Err(PeerRejection::Esp32SidChanged),
            "覚えたsidと違うsidは、ESP32の再起動として知らせる"
        );
    }

    #[test]
    fn correlate_ack_rejects_a_mismatched_reply_sid() {
        let mut peer = PeerSession::new();
        let _ = peer.handle_boot(41_207, boot());
        let _ = peer.note_sent(7, super::Message::Ping, 100);

        let ack = Ack {
            reply_sid: 12_345, // Piの現在のsidと一致しない
            reply_to: 7,
            status: AckStatus::Ok,
            code: None,
            detail: None,
        };
        assert_eq!(
            peer.correlate_ack(41_207, 90_312, ack),
            Err(PeerRejection::UnmatchedAck)
        );
    }

    #[test]
    fn accept_status_requires_the_current_esp32_session() {
        let mut peer = PeerSession::new();
        let _ = peer.handle_boot(41_207, boot());

        let status = sample_status();
        assert!(peer.accept_status(41_207, status.clone()).is_ok());
        assert_eq!(
            peer.accept_status(99_999, status),
            Err(PeerRejection::Esp32SidChanged)
        );
    }

    #[test]
    fn the_reset_reason_is_new_only_when_it_or_the_sid_changes() {
        let mut peer = PeerSession::new();
        assert!(peer.is_new_reset_reason(41_207, "power_on"));
        assert!(!peer.is_new_reset_reason(41_207, "power_on"));
        assert!(peer.is_new_reset_reason(41_207, "brownout"));
        assert!(peer.is_new_reset_reason(41_208, "brownout"));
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

    fn retry_policy(ack_timeout_ms: u64, max_retries: u32) -> RetryPolicy {
        RetryPolicy::new(Duration::from_millis(ack_timeout_ms), max_retries)
            .expect("ack_timeoutは0ではない")
    }

    /// timeoutに達していない要求は対象にしない。
    #[test]
    fn poll_outstanding_ignores_requests_that_have_not_timed_out_yet() {
        let mut peer = PeerSession::new();
        let _ = peer.note_sent(1, super::Message::Ping, 1_000);

        let due = peer.poll_outstanding(1_100, &retry_policy(500, 3));
        assert!(due.is_empty(), "500ms timeoutに対し100msしか経っていない");
        assert_eq!(peer.outstanding_len(), 1, "取り下げていない");
    }

    /// `play_motion`はACKを待つが、来なくても送り直さず、ほかの要求と同じ長さで取り下げる
    /// （届かなかったmotionは行われない側へ倒す）。
    #[test]
    fn play_motion_is_tracked_but_never_resent() {
        let mut peer = PeerSession::new();
        let frame = deskcat_core::protocol::decode_line(
            r#"{"v":1,"sid":7,"id":1,"ts_ms":0,"type":"play_motion","payload":{"name":"test","speed":0.5,"repeat":1}}"#,
        )
        .expect("test line decodes");
        assert!(matches!(frame.message, super::Message::PlayMotion(_)));

        assert_eq!(
            peer.note_sent(1, frame.message, 1_000),
            Some(OutstandingKind::PlayMotion)
        );
        let policy = retry_policy(500, 1);
        assert_eq!(
            peer.poll_outstanding(1_500, &policy),
            [],
            "ほかの要求なら再送する時刻でも、送り直さない"
        );
        assert_eq!(peer.outstanding_len(), 1, "遅れたACKをまだ相関できる");
        assert_eq!(
            peer.poll_outstanding(2_000, &policy),
            [(1, OutstandingAction::GaveUp(OutstandingKind::PlayMotion))]
        );
        assert_eq!(peer.outstanding_len(), 0);
    }

    /// timeoutを超え、再送予算が残っていれば`Retry`を返し、送信時刻を更新する。
    #[test]
    fn poll_outstanding_retries_a_timed_out_request_while_budget_remains() {
        let mut peer = PeerSession::new();
        let _ = peer.note_sent(1, super::Message::Ping, 1_000);

        let due = peer.poll_outstanding(1_600, &retry_policy(500, 3));
        assert_eq!(
            due,
            vec![(
                1,
                OutstandingAction::Retry(OutstandingKind::Ping, super::Message::Ping)
            )]
        );
        assert_eq!(peer.outstanding_len(), 1, "予算が残る限り保持する");

        // 送信時刻が更新されているため、直後にもう一度呼んでもすぐには再度timeoutしない。
        let immediate = peer.poll_outstanding(1_650, &retry_policy(500, 3));
        assert!(immediate.is_empty(), "送信時刻を更新したはずである");
    }

    /// 再送予算を使い切ったら`GaveUp`を返し、要求を取り下げる。
    #[test]
    fn poll_outstanding_gives_up_after_exhausting_the_retry_budget() {
        let mut peer = PeerSession::new();
        let _ = peer.note_sent(1, super::Message::GetStatus, 0);
        let policy = retry_policy(100, 2);

        // 1回目・2回目はretry予算が残っている。
        for round in 1_u64..=2 {
            let now = round * 100;
            let due = peer.poll_outstanding(now, &policy);
            assert_eq!(
                due,
                vec![(
                    1,
                    OutstandingAction::Retry(OutstandingKind::GetStatus, super::Message::GetStatus)
                )],
                "round {round}"
            );
        }

        // 3回目でmax_retries(2)を使い切り、取り下げる。
        let due = peer.poll_outstanding(300, &policy);
        assert_eq!(
            due,
            vec![(1, OutstandingAction::GaveUp(OutstandingKind::GetStatus))]
        );
        assert_eq!(peer.outstanding_len(), 0, "取り下げ後は残らない");
    }

    /// `note_sent`は`kind`を`message`から導く。呼び出し側が`kind`を別途渡す
    /// 経路が無いため、`message`とは食い違う`kind`を記録させられない。
    #[test]
    fn note_sent_classifies_the_kind_from_the_message() {
        let mut peer = PeerSession::new();
        assert_eq!(
            peer.note_sent(1, super::Message::Ping, 0),
            Some(OutstandingKind::Ping)
        );
        assert_eq!(
            peer.note_sent(2, super::Message::GetStatus, 0),
            Some(OutstandingKind::GetStatus)
        );
        assert_eq!(
            peer.note_sent(
                3,
                super::Message::ShowText(deskcat_core::protocol::ShowText {
                    text: "こんにちは".to_owned(),
                    duration_ms: 1,
                }),
                0,
            ),
            Some(OutstandingKind::ShowText)
        );
        assert_eq!(peer.outstanding_len(), 3);
    }

    /// `note_sent`が`get_status`を追跡したら、`status_sync_pending`が
    /// 呼び出し側の追加操作なしに自動的に落ちる。
    ///
    /// `status_sync_pending`（flagが立っているか）と`outstanding`（実際に
    /// 追跡中の`get_status`があるか）は、同じ「まだ送れていない」という事実を
    /// 別々の場所に持つ。呼び出し側に「`note_sent`を呼んだら
    /// `clear_status_sync_pending`も呼ぶ」という2手を強いると、その対が崩れる
    /// 呼び出し経路（`note_sent`だけ呼んでflagを消し忘れる）を作れてしまう。
    /// `note_sent`自身が両方を1手で更新することで、この食い違いを構造的に
    /// 無くす。
    #[test]
    fn note_sent_clears_status_sync_pending_when_it_tracks_a_get_status() {
        let mut peer = PeerSession::new();
        peer.mark_status_sync_pending();
        assert!(peer.status_sync_pending(), "前提: flagが立っている");

        // try_send_get_statusを経由せず、note_sentを直接呼ぶ
        // （将来別の呼び出し経路が増えても、この不変条件が保たれることを確認する）。
        assert_eq!(
            peer.note_sent(1, super::Message::GetStatus, 0),
            Some(OutstandingKind::GetStatus)
        );

        assert!(
            !peer.status_sync_pending(),
            "note_sentがget_statusを追跡した時点でflagは落ちる"
        );
    }

    /// 追跡対象外の`message`（`ping`／`get_status`／`set_expression`／`show_text`／`play_motion`以外）は記録しない。
    ///
    /// `kind`を`message`から導くようにしたのは、呼び出し側が`kind`と`message`を
    /// 食い違う組み合わせで渡せてしまう経路を無くすためである
    /// （[`OutstandingKind::classify`]のdoc参照）。分類できない`message`を
    /// 黙って追跡してしまうと、同じ食い違いが別の形で戻ってくる。
    #[test]
    fn note_sent_does_not_track_a_message_it_cannot_classify() {
        let mut peer = PeerSession::new();
        let hello = super::Message::Hello(deskcat_core::protocol::Hello {
            host: "deskcatd".to_owned(),
            version: "0.1.0".to_owned(),
            reason: deskcat_core::protocol::HelloReason::Startup,
        });

        assert_eq!(peer.note_sent(1, hello, 0), None);
        assert_eq!(peer.outstanding_len(), 0, "追跡していない");
    }

    /// `poll_outstanding`が再送用に返すのは`note_sent`へ渡した[`super::Message`]
    /// そのものであって、種別から組み直したものではない。
    #[test]
    fn poll_outstanding_retries_the_exact_message_that_was_sent() {
        let mut peer = PeerSession::new();
        let _ = peer.note_sent(1, super::Message::GetStatus, 0);

        let due = peer.poll_outstanding(1_000, &retry_policy(500, 1));
        assert_eq!(
            due,
            vec![(
                1,
                OutstandingAction::Retry(OutstandingKind::GetStatus, super::Message::GetStatus)
            )]
        );
    }
}
