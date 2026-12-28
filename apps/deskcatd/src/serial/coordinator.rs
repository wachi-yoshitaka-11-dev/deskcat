//! [`Session`]（transportとPi自身の送信）と[`PeerSession`]（ESP32側の状態）を
//! またいで、送信を伴う判断を行う。
//!
//! ここでやるのは3つだけである。
//!
//! - 受信した[`Frame`]をtypeごとに振り分ける（[`handle_frame`]）。`boot`は次項へ、
//!   `ack`はPiの要求との相関へ、`status`は受理へ、
//!   event（`head_touched`、`tapped`、`shaken`、`environment`、`servo_fault`）は現在sessionの判定を
//!   通して呼び出し側へ回し、ESP32→Piで定義されていないtypeは応答せず計上する
//!   （仕様の「Envelope」、各eventの節、「Acknowledgement」、「受信動作」）
//! - `boot`を1件処理する（ACKは返さない。仕様の「`boot`」）。Piの`hello`が`ok`でACKされたら現在状態を要求し（仕様の「ESP32が再起動した場合」の手順4）、
//!   こちらの送信が失敗した場合は、送れる見込みがある間だけ次回以降のtickで再試行する
//!   （`SendError`ごとの扱いは`try_send_get_status`が持つ）
//! - 応答待ちの要求がACK timeoutを超えたら、同じ`id`で再送する（仕様の「Retryとduplicate処理」。`play_motion`は再送しない）
//!
//! **desired stateとの比較（仕様の「ESP32が再起動した場合」の手順6）や、状態設定commandの送出（step7）は
//! ここに含まない。**「望ましい状態」はdomain層の概念であり、`serial`の`mod.rs`の
//! module docが定める「domain動作は`serial`に入らない」という範囲の外にある。

use deskcat_core::protocol::{AckStatus, Boot, Frame, Message};
use deskcat_core::safety::may_drive_after_reset;

use crate::serial::peer::{
    AcceptedStatus, BootOutcome, CorrelatedAck, OutstandingAction, OutstandingKind, PeerRejection,
    PeerSession,
};
use crate::serial::session::{ConnectionState, SendError, Session};

/// [`handle_frame`]が受信frameへ下した判断。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Received {
    /// `boot`を受けた（ACKは返さない）。
    Boot(BootOutcome),
    /// Piの要求への`ack`を相関した。`ok`か`rejected`かは[`CorrelatedAck::ack`]の`status`で見る。
    Ack(CorrelatedAck),
    /// 現在sessionの`status`を受理した。
    Status(Box<AcceptedStatus>),
    /// `ack`、`status`、またはeventを拒否した。**応答は返さない**（ESP32→Piのeventと、Piの要求への
    /// 応答は、返す先の要求が無い。仕様の「受信動作」）。
    Rejected {
        /// 受信したmessageのtype。
        type_str: &'static str,
        /// 拒否した理由。
        rejection: PeerRejection,
    },
    /// 現在sessionのevent（`head_touched`、`tapped`、`shaken`、`environment`、`servo_fault`）を
    /// 受けた。**応答は返さない**（仕様の「受信動作」）。何をするかは呼び出し側が決める。
    Event(Frame),
    /// ESP32→Piで定義されていないtype（`hello`・`ping`・`get_status`・`set_expression`・
    /// `show_text`・`play_motion`。いずれもPi→ESP32のmessageである）を、応答せず無視した。
    UndefinedType(&'static str),
}

/// 受信した[`Frame`]を1件処理する。
///
/// 呼び出し側は[`Session::pump_read`]で復元したframeをここへ渡す。typeごとの扱いは次のとおり。
///
/// | type | 扱い |
/// |---|---|
/// | `boot` | [`handle_boot`]へ渡す。ACKは返さない（仕様の「`boot`」） |
/// | `ack` | [`PeerSession::correlate_ack`]でPiの要求と相関する。`reply_sid`はこの`Session`の`sid`と照合する。Piの`hello`へのACKも相関する（下記） |
/// | `status` | [`PeerSession::accept_status`]で受理する。`get_status`への応答かどうかも返す |
/// | `head_touched`、`tapped`、`shaken`、`environment`、`servo_fault` | [`PeerSession::accept_event`]で現在sessionかを判定し、[`Received::Event`]にする。応答しない |
/// | それ以外 | ESP32→Piでは定義されていない。応答せず[`PeerSession::note_undefined_type`]で計上する |
///
/// 拒否と無視は`log::warn!`へ残す。握りつぶさない。
///
/// **通常commandが`stale_session`で拒否された場合のprocessの終了（仕様の「Piが再起動した場合」）は、
/// ここでは行わない。**この関数は判断を[`Received::Ack`]として呼び出し側へ返すだけである。
///
/// **Piの`hello`へのACK**は、呼び出し側が[`PeerSession::note_hello_sent`]で`hello`の`id`を
/// 記録していれば相関し、[`Received::Ack`]（[`OutstandingKind::Hello`]）になる。`rejected`ならそのcodeをlogへ出す。
/// ESP32の`sid`をまだ覚えていなければ、このACKで覚える。**`get_status`を送るのは、この`hello`が`ok`で
/// ACKされたときだけである。**ESP32の`sid`を`boot`で覚えただけでは送らない（ESP32がまだ`hello`を処理して
/// いなければ`stale_session`になり、processが終わる）。`rejected`のACKでも送らない。
/// `hello`の再送は行わない（[`OutstandingKind::Hello`]のdoc参照）。
pub fn handle_frame(
    session: &mut Session,
    peer: &mut PeerSession,
    frame: Frame,
    now_ms: u64,
) -> Received {
    let Frame { envelope, message } = frame;
    let type_str = message.type_str();
    match message {
        Message::Boot(boot) => Received::Boot(handle_boot(peer, envelope.sid, boot)),
        Message::Ack(ack) => match peer.correlate_ack(envelope.sid, session.sid(), ack) {
            Ok(correlated) => {
                // Piのsessionが確立した（`hello`が`ok`でACKされた）ので、現在状態を要求する。
                if correlated.request == OutstandingKind::Hello
                    && correlated.ack.status == AckStatus::Ok
                {
                    try_send_get_status(session, peer, now_ms);
                }
                if correlated.ack.status == AckStatus::Rejected {
                    log::warn!(
                        "id {}の{:?}が拒否された: code={:?}",
                        correlated.ack.reply_to,
                        correlated.request,
                        correlated.ack.code
                    );
                }
                Received::Ack(correlated)
            }
            Err(rejection) => reject(type_str, envelope.sid, envelope.id, rejection),
        },
        Message::Status(status) => match peer.accept_status(envelope.sid, *status) {
            Ok(accepted) => {
                // Piが後から起動すると`boot`は届かない。
                if peer.first_reset_reason_report() {
                    log_reset_reason(envelope.sid, &accepted.status.reset_reason);
                }
                Received::Status(Box::new(accepted))
            }
            Err(rejection) => reject(type_str, envelope.sid, envelope.id, rejection),
        },
        event @ (Message::HeadTouched(_)
        | Message::Tapped
        | Message::Shaken
        | Message::Environment(_)
        | Message::ServoFault(_)) => match peer.accept_event(envelope.sid) {
            Ok(()) => Received::Event(Frame {
                envelope,
                message: event,
            }),
            Err(rejection) => reject(type_str, envelope.sid, envelope.id, rejection),
        },
        _ => {
            peer.note_undefined_type();
            log::warn!(
                "ESP32→Piで定義されていないtype {type_str}を無視した: sid={} id={}",
                envelope.sid,
                envelope.id
            );
            Received::UndefinedType(type_str)
        }
    }
}

/// 拒否をlogへ残し、[`Received::Rejected`]にする。計上は[`PeerSession`]が済ませている。
fn reject(type_str: &'static str, sid: u32, id: u32, rejection: PeerRejection) -> Received {
    log::warn!("{type_str}を拒否した: sid={sid} id={id} rejection={rejection:?}");
    Received::Rejected {
        type_str,
        rejection,
    }
}

/// `boot`を1件処理する。**ACKは返さず、`get_status`も送らない**（仕様の「`boot`」）。現在状態の要求は、Piの`hello`が
/// `ok`でACKされてからである（[`handle_frame`]）。
pub fn handle_boot(peer: &mut PeerSession, sid: u32, boot: Boot) -> BootOutcome {
    let reset_reason = boot.reset_reason.clone();
    let is_first = peer.first_reset_reason_report();
    let outcome = peer.handle_boot(sid, boot);
    // `sid`が変わったときは、別の起動なので、もう一度書く。
    if is_first || matches!(outcome, BootOutcome::Rebooted { .. }) {
        log_reset_reason(sid, &reset_reason);
    }
    outcome
}

/// ESP32の起動の理由を残す。ESP32が首を動かさない理由（[`may_drive_after_reset`]）なら、警告にする。
fn log_reset_reason(sid: u32, reset_reason: &str) {
    if may_drive_after_reset(reset_reason) {
        log::info!("esp32_reset_reason sid={sid} reset_reason={reset_reason:?}");
    } else {
        log::warn!("esp32_reset_reason sid={sid} reset_reason={reset_reason:?}");
    }
}

/// `get_status`の送信が`err`で失敗したあと、予約を残すか。
///
/// **予約を残すか消すかは、この関数だけが決める。**理由は[`try_send_get_status`]の表が持つ。
const fn keeps_status_sync(err: &SendError) -> bool {
    matches!(
        err,
        SendError::Dropped | SendError::Stopped(_) | SendError::IdSpaceExhausted
    )
}

/// `get_status`の送信を1回試みる。成功すれば追跡を始める。失敗した場合は
/// [`keeps_status_sync`]で分け、予約を残すなら
/// [`PeerSession::mark_status_sync_pending`]で「まだ送れていない」と記録する。
///
/// [`handle_frame`]（初回の試行。自分の`hello`が`ok`でACKされたとき）と[`retry_due_requests`]
/// （次tickでの再試行）の両方から呼ぶ、共通の一手である。
///
/// | `SendError` | 予約 | 理由 |
/// |---|---|---|
/// | `Dropped` | 残す | 送信queueが満杯だっただけであり、書き出せば空く |
/// | `Stopped` | 残す | この`Session`は停止から戻らない。**停止した`Session`へは[`retry_due_requests`]が再試行しない** |
/// | `IdSpaceExhausted` | 残す | `id`を払い出せず、この`Session`も停止する。扱いは`Stopped`と同じ |
/// | `Encode` | 消す | 同じ`get_status`をencodeし直しても、`Session`を替えても結果は変わらない |
/// | `EmptyPayload` | 消す | 内部経路では起こらない（`session.rs`の`encode_and_enqueue`）。起きた場合も入力が同じなら同じ結果になる |
///
/// `Dropped`以外は`log::error!`を出す（この呼び出し1回につき1行）。予約を消す場合は
/// [`PeerSession::clear_status_sync_pending`]を呼ぶ。
/// `Dropped`で再試行する回数に上限は無い（queueが空くまで待つ）。
///
/// **`Stopped`／`IdSpaceExhausted`で残した予約は、停止した同じ`Session`へは送り直さない。**
/// 別の`Session`（session reset（仕様の「Session IDが必要な理由」）の後など）を渡した[`retry_due_requests`]は送りうる。
/// `Encode`／`EmptyPayload`では予約を消すため、reset後の`Session`でも送らない。
/// reset後に`get_status`を送る順序（仕様の「Piが再起動した場合」）と、`PeerSession`に残る旧sessionの要求の扱いは、
/// `serial`の呼び出し側が決める。
fn try_send_get_status(session: &mut Session, peer: &mut PeerSession, now_ms: u64) {
    match session.send(Message::GetStatus, now_ms) {
        Ok(status_id) => {
            // `Message::GetStatus`は必ず追跡対象に分類される
            // （`OutstandingKind::classify`参照）ため、`None`は来ない。
            // `note_sent`自身がstatus_sync_pendingを落とす（peer.rsのdoc参照）。
            let _ = peer.note_sent(status_id, Message::GetStatus, now_ms);
        }
        Err(err) if keeps_status_sync(&err) => {
            if matches!(err, SendError::Dropped) {
                log::warn!("get_statusの送信に失敗した。次のtickで再試行する: {err}");
            } else {
                log::error!(
                    "get_statusの送信に失敗した。このsessionは停止しているため、このsessionでは再試行しない: {err}"
                );
            }
            peer.mark_status_sync_pending();
        }
        Err(err) => {
            log::error!(
                "get_statusの送信に失敗した。送り直しても同じ結果になるため再試行しない: {err}"
            );
            peer.clear_status_sync_pending();
        }
    }
}

/// 応答待ちの要求のうちACK timeoutを超えたものを処理した結果。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RetryOutcome {
    /// 同じ`id`で再送した。
    Resent(u32, OutstandingKind),
    /// 再送しようとしたが、送信自体が失敗した。**どの条件で`SendError`のどの
    /// variantになるかは、ここへ再掲しない。**[`Session::resend`]の`# Errors`節が
    /// 正本であり、ここに複製すると片方だけ直る欠陥を作る。
    ResendFailed(u32, OutstandingKind, SendError),
    /// 再送予算を使い切り、要求を取り下げた。
    ///
    /// **これは「wireへ実際に出た回数」の話ではない。**[`PeerSession::poll_outstanding`]は
    /// 再送を試みると決めた時点で`retries`を増やし、その後の送信が失敗しても
    /// 戻さない（[`Session::begin_reconnect`]が接続の成否を問わず試行を数えるのと
    /// 同じ形）。`GaveUp`単体では「一度もwireへ出ていない」と断定できない。
    /// それを見分けたい呼び出し側は、同じ`id`への過去の`RetryOutcome`を追う。
    ///
    /// `log::warn!`へも残す。返り値の`Vec`を呼び出し側が読まなくても、logには残る。
    GaveUp(u32, OutstandingKind),
}

/// 応答待ちの要求のうちACK timeoutを超えたものを、同じ`id`で再送する。
/// あわせて、`hello`の`ok`のACKの直後の`get_status`送信が失敗していれば再試行する
/// （[`PeerSession::status_sync_pending`]）。
///
/// 呼び出し側が一定間隔で呼ぶ。timeoutの判定と取り下げは
/// [`PeerSession::poll_outstanding`]が行い、この関数はその結果を受けて
/// 実際に送信するだけである。再送・ACK timeoutの方針は
/// `session.config().retry()`から読む（[`Session::begin_reconnect`]が
/// `self.config.reconnect()`を内部で読むのと同じ形）。呼び出し側が別の方針を
/// ここへ渡して食い違わせる経路は作らない。
///
/// 送信失敗（[`RetryOutcome::ResendFailed`]）と取り下げ（[`RetryOutcome::GaveUp`]）は
/// どちらも`log::warn!`へ残す。握りつぶさない。
#[must_use = "再送・取り下げの結果を捨てると、失敗をlog以外では追えなくなる"]
pub fn retry_due_requests(
    session: &mut Session,
    peer: &mut PeerSession,
    now_ms: u64,
) -> Vec<RetryOutcome> {
    // **停止した`Session`へは送り直さない。**停止から戻らないため、毎tick失敗して
    // logを出し続けるだけになる。予約の扱いは`try_send_get_status`の表が持つ。
    if peer.status_sync_pending() && !matches!(session.state(), ConnectionState::Stopped(_)) {
        try_send_get_status(session, peer, now_ms);
    }

    // `resend`が`&mut session`を要するため、`config()`の借用をここで終える
    // （`RetryPolicy`は小さい値であり、cloneのcostは無視できる）。
    let policy = session.config().retry().clone();

    peer.poll_outstanding(now_ms, &policy)
        .into_iter()
        .map(|(id, action)| match action {
            OutstandingAction::Retry(kind, message) => match session.resend(id, message, now_ms) {
                Ok(()) => RetryOutcome::Resent(id, kind),
                Err(err) => {
                    log::warn!("id {id}の再送に失敗した: {err}");
                    RetryOutcome::ResendFailed(id, kind, err)
                }
            },
            OutstandingAction::GaveUp(kind) => {
                log::warn!("id {id}の{kind:?}の応答待ちを取り下げた（ACKを待つ予算を使い切った）");
                RetryOutcome::GaveUp(id, kind)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use deskcat_core::protocol::error::{DecodeError, ErrorCode};

    use super::keeps_status_sync;
    use crate::serial::session::{SendError, StopReason};

    /// `SendError`の5種すべてについて、予約を残すかを固定する。
    ///
    /// **予約を残すか消すかは`keeps_status_sync`だけが決める**（`try_send_get_status`は
    /// その戻り値でmarkかclearを選ぶ）。`Encode`／`EmptyPayload`は`get_status`の送信を通しては
    /// 起こせないため、分類そのものを見る。
    #[test]
    fn every_send_error_has_a_decided_status_sync_disposition() {
        assert!(keeps_status_sync(&SendError::Dropped));
        assert!(keeps_status_sync(&SendError::Stopped(StopReason::Fatal)));
        assert!(keeps_status_sync(&SendError::IdSpaceExhausted));
        assert!(!keeps_status_sync(&SendError::Encode(DecodeError::new(
            ErrorCode::InvalidEnvelope,
            "test",
        ))));
        assert!(!keeps_status_sync(&SendError::EmptyPayload));
    }
}
