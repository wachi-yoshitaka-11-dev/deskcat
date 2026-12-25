//! Piが送った要求への結果を、その後の振る舞いへ写す**1つの分類**。
//!
//! 表（要求の種類 × 返りうる結果 × 振る舞い × 根拠の節）は[`crate::daemon`]のmodule docが持つ。
//! **この関数は、その表のセルを写したものである。**表と関数を別々に直さない。
//! 全`ErrorCode`と全要求の組み合わせが決まった振る舞いを持つことは、testが
//! `ErrorCode::ALL`を走査して固定している（`tests/disposition.rs`）。

use deskcat_core::protocol::ErrorCode;

/// Piが送る要求の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Request {
    /// `startup`の`hello`。
    Hello,
    /// `get_status`（仕様の「`get_status`」）。
    GetStatus,
    /// `set_expression`（仕様の「`set_expression`」）。
    SetExpression,
    /// `ping`（仕様の「`ping`」）。生きている印（`PROTO-TBD-010`の案）。ACKの内容に依らず、次の間隔で新しい`ping`を送る。
    Ping,
    /// `play_motion`（仕様の「`play_motion`」）。扱いは[`crate::motion`]の「断られたとき」に書く。
    PlayMotion,
}

/// 要求への結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Answer {
    /// `status: ok`のACK。
    Ok,
    /// `status: rejected`のACK。`code`は仕様上必須だが、欠けていても扱いを決める。
    Rejected(Option<ErrorCode>),
    /// ACK timeoutと再送の予算を使い切っても、ACKが無い。
    NoResponse,
}

/// 結果を受けた後の振る舞い。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Disposition {
    /// 受理された。要求ごとの次の手へ進む。
    Proceed,
    /// `ESP32`がPiの`sid`を知らない（ESP32が再起動したか、`hello`が届いていない）。processを終了し、
    /// 新しい`sid`で起動し直してもらう（終了75。仕様の「Piが再起動した場合」）。
    ExitStale,
    /// `sid`の衝突。processを終了して選び直す（仕様の「Session IDが必要な理由」）。
    RestartCollision,
    /// `hello`を、同じ`(sid, id)`で再送する（有限のbudget内。仕様の「`hello`」）。`rate_limited`の拒否の後は
    /// cooldownを待ち、ACKが無い場合はACK timeoutを待つ。
    RetryHelloSameId,
    /// `get_status`を、cooldownの後に新しい`id`で送り直す（仕様の「`get_status`」）。待てば受け付けられる拒否の連続には
    /// 上限を置かない。無応答の連続だけは、`daemon`が数えて上限を置く。
    AskAgain,
    /// `set_expression`を、cooldownの後に新しい`id`で送り直す（仕様の「Retryとduplicate処理」）。一時的な拒否の連続は有限の回数で
    /// 止める（`ExpressionSync`）。無応答の連続も、`SILENT_RETRY_LIMIT`を超えたら、欲しい表情が変わるまで
    /// 送らない。
    RetryLater,
    /// 表情の内容が受け付けられない。欲しい表情が変わるまで同じ表情を送らない。
    StopSending,
    /// processを終了する（終了コード1）。`hello`と`get_status`の決まった拒否。
    ExitFatal,
    /// 何もしない。`ping`の結果が拒否や無応答でも、次の間隔で新しい`id`の`ping`を送る。
    NextInterval,
    /// 送り直さない。`play_motion`の次の意図は、新しい`id`の別の要求として送る。
    NoResend,
}

/// `request`への`answer`の振る舞い。
#[must_use]
pub const fn disposition(request: Request, answer: Answer) -> Disposition {
    match (request, answer) {
        // ACK timeoutまでACKが無い。同じ`(sid, id)`で再送する（仕様の「`hello`」。有限のbudget内）。
        // `ACK`の喪失で`sid`を選び直さず、新しい`id`の`startup`も送らない（既に処理済みなら
        // 「`startup`なのに`sid`が現在のPi sessionと同じ」になる）。
        (Request::Hello, Answer::NoResponse) => Disposition::RetryHelloSameId,
        (_, Answer::Ok) => Disposition::Proceed,

        (Request::Hello, Answer::Rejected(code)) => hello_rejected(code),
        (
            Request::GetStatus | Request::SetExpression | Request::Ping | Request::PlayMotion,
            Answer::Rejected(Some(ErrorCode::StaleSession)),
        ) => Disposition::ExitStale,
        // `get_status`は状態を読むだけで、新しい`id`で送り直しても二重実行の問題は起きない（仕様の「`get_status`」）。
        // 無応答は、新しい`id`で送り直す（連続は`daemon`が数えて上限を置く）。
        (Request::GetStatus, Answer::NoResponse) => Disposition::AskAgain,
        // 拒否は`set_expression`と同じ規則である。待てば受け付けられる拒否だけを送り直し、
        // 決まった拒否（再送でも結果が変わらない）は、繰り返さずに終了する。仕様の「`get_status`」が許すのは、
        // 実stateが要るときに新しい`id`で送ることであり、決まった拒否を無期限に繰り返すことではない。
        (Request::GetStatus, Answer::Rejected(code)) => get_status_rejected(code),

        (Request::SetExpression, Answer::Rejected(code)) => set_expression_rejected(code),
        // 状態設定commandはidempotentである（仕様の「Retryとduplicate処理」）ので、結果が不明でも新しい`id`で送り直してよい。
        (Request::SetExpression, Answer::NoResponse) => Disposition::RetryLater,

        // `ping`は結果を読むために送るのではなく、送ること自体が印である（`PROTO-TBD-010`の案）。
        // `stale_session`は、通常commandと同じく終了する（上の腕）。他の拒否と無応答は、ESP32が行を読んだか
        // 読めなかったかの違いでしかなく、再送も終了もせず、次の間隔の`ping`に任せる。
        (Request::Ping, Answer::Rejected(_) | Answer::NoResponse) => Disposition::NextInterval,

        // 相対的な動きなので、結果が不明でも送り直さない（仕様の「Retryとduplicate処理」）。断りは1回だけのことも
        // あるので、以後の首振りも止めない。
        (Request::PlayMotion, Answer::Rejected(_) | Answer::NoResponse) => Disposition::NoResend,
    }
}

const fn hello_rejected(code: Option<ErrorCode>) -> Disposition {
    match code {
        // 仕様の「Session IDが必要な理由」。`hello`自身の`stale_session`は`sid`の衝突である。
        Some(ErrorCode::StaleSession) => Disposition::RestartCollision,
        // 仕様の「`hello`」の拒否code表。終端ではなく、同じ`(sid, id)`で再送する。
        Some(ErrorCode::RateLimited) => Disposition::RetryHelloSameId,
        // 表の`invalid_payload`と`unsupported_version`は終端である（仕様の「`hello`」の拒否code表）。
        // 終了すれば、processの再起動で新しい`sid`の`startup`になり（仕様の「Envelope」）、同じ`sid`のまま
        // commandを送らない。表に無い他のcodeは、
        // 再評価しても変わらない拒否（仕様の「`hello`」）として終端に倒す。`busy`と`duplicate_expired`も、
        // `hello`について仕様が再送を定めていないので止める。
        _ => Disposition::ExitFatal,
    }
}

const fn get_status_rejected(code: Option<ErrorCode>) -> Disposition {
    match code {
        // 待てば受け付けられる（仕様の「Error code」の`busy`）、通常commandの`rate_limited`、結果が不明なだけの
        // `duplicate_expired`。cooldownの後に、新しい`id`で再要求する（上限は置かない）。
        Some(ErrorCode::Busy | ErrorCode::RateLimited | ErrorCode::DuplicateExpired) => {
            Disposition::AskAgain
        }
        // 決まった拒否（`code`が無い違反を含む）。processを終了する。
        _ => Disposition::ExitFatal,
    }
}

const fn set_expression_rejected(code: Option<ErrorCode>) -> Disposition {
    match code {
        // 待てば受け付けられる（仕様の「Error code」の`busy`）。`rate_limited`は通常commandでは最終的な拒否であり、
        // cooldownの後に改めて要求する場合は新しい`id`を使う（仕様の「Retryとduplicate処理」）。`duplicate_expired`は
        // 結果が不明なだけで、idempotentなので新しい`id`で送り直してよい。
        Some(ErrorCode::Busy | ErrorCode::RateLimited | ErrorCode::DuplicateExpired) => {
            Disposition::RetryLater
        }
        // 内容の拒否。`hardware_unavailable`は待てば直るとは限らない（仕様の「Error code」）。
        // `unknown_type`のACKは、Piが送る要求には現行のfirmwareから返らない（`firmware/esp32/src/pi_link.rs`は
        // 逆向きの`boot`にだけ返し、扱わないtypeには応答しない）。返るなら、内容の拒否として止める。
        _ => Disposition::StopSending,
    }
}
