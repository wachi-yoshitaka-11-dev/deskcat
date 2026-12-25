//! linkの一生の1周ぶん（[`Daemon::step`]）。受信、再送、感情の時間進行、送信を順に行う。
//! **portを開くのは呼び出し側であり、linkの断は再接続せずに終了で扱う。**
//!
//! # 1 process = 1 `Session` + 1 `PeerSession`
//!
//! **`Session`と`PeerSession`を作り直さない。**`sid`は[process起動ごとに乱数から選ぶ](crate::sid)
//! ため、Pi側でsessionをやり直す必要が出たら、[`Step::Exit`]で終了し、supervisor（systemdの
//! `Restart=`）に新しい`sid`で起動し直してもらう（仕様の「ESP32が再起動した場合」）。
//! これで、停止した後の再開、sessionが替わったときの状態の初期化、`id`の使い回し、
//! sessionをまたいで残った`set_expression`の追跡、という問題が起きない。
//! **作り直しの代わりに終了する**ので、状態は1つのsessionの分しか持たない。
//!
//! # linkの断は扱わない
//!
//! **serial linkの断（EOF、切断のI/O error、致命的なI/O error）は、すべてprocessの終了（75）で扱う。**
//! 再接続を持たない。supervisorが新しい`sid`でprocessを起動し直し、
//! 仕様の「Piが再起動した場合」の手順に入る（仕様の「Envelope」は「protocolはその再起動の自動化を禁じない」とする）。
//! このprocessの設計はlink断をESP32の再起動とは扱わない（覚えたESP32の`sid`は、process終了とともにPiの側で捨てる。
//! ESP32は再起動していないので`sid`は変わらず、新しいPi processは`hello`のACKからその`sid`を知る。仕様の「Piが再起動した場合」）。
//! **Pi自身のprocessの再起動**は、仕様の「Piが再起動した場合」の手順であり、「Envelope」は「protocolはその再起動の
//! 自動化を禁じない」とする。ただし**再起動のたびに、ESP32は新しいPi sessionへ遷移し、ESP32の起動後に
//! 出力の口が一度でもmotionを始めていたならservoの出力を止める。止めた後は、ESP32を起動し直すまでmotionを受けない**
//! （仕様の「Piが再起動した場合」の手順2〜3）。首が一度でも動いた後は、linkが切れるたびにそうなる。この代償と引き換えに、再接続と`hello`の
//! 待ちの状態が重なる組み合わせを持たない（2b-iの自己レビューで、この組み合わせから欠陥が続けて出た）。
//!
//! # 終了する場合（[`ExitReason`]）
//!
//! | 条件 | 終了コード | 根拠 |
//! |---|---|---|
//! | linkが切れた、または致命的なI/O errorで`Session`が停止した | 75 | 上の「linkの断は扱わない」 |
//! | 覚えたESP32の`sid`と違う`sid`を見た（`boot`、ACK、`status`、event） | 75 | 仕様の「ESP32が再起動した場合」。ESP32が再起動した |
//! | Piの`hello`が`stale_session`で拒否された | 75 | 仕様の「Session IDが必要な理由」。`sid`の衝突。processの再起動で選び直す |
//! | `hello`の同じ`(sid, id)`の再送（`rate_limited`の拒否の後、またはACKが無いとき）の回数が、上限（[`HELLO_RETRY_LIMIT`]）を超えた | 75 | 仕様の「`hello`」。有限のbudgetを使い切った。**ESP32が起動していないと、約2秒でここに至る**（下の「ESP32が応答しないとき」） |
//! | 通常command（`get_status`、`set_expression`、`show_text`、`ping`）が`stale_session`で拒否された | 75 | 仕様の「Piが再起動した場合」。ESP32がPiの`sid`を知らない（下の「`stale_session`」） |
//! | `get_status`が無応答で取り下げられた連続の回数が上限（[`STATUS_RETRY_LIMIT`]）を超えた | 75 | 下の「応答が無いとき」 |
//! | `Session`が停止した（`id`空間の枯渇） | 75 | 仕様の「Envelope」。新しいsessionが要る。再起動が復帰の経路である |
//! | Piの`hello`が上の以外の理由で拒否された、`get_status`が決まった拒否（下の表）を受けた、または`hello`をencodeできない | 1 | 設定か実装の誤り。決まった拒否は再送でも変わらない |
//!
//! **再起動の回数の上限はsupervisor（systemdの`StartLimitBurst`）が持つ。**このcrateは持たない。
//! 選び直しの回数の上限は`PROTO-TBD-011`が未確定である。unit（`deploy/systemd/deskcatd.service`）の
//! `StartLimitBurst`（暫定。根拠は無い）に達するかどうかは、起動の周期による。
//!
//! # 要求の結果と振る舞いの表
//!
//! Piが送る要求（`hello`（`startup`だけ）、`get_status`、`set_expression`）と、返りうる結果の
//! **全数**である。`ping`は表の外で、下の「`ping`」に書く。`play_motion`も表の外で、[`crate::motion`]の「断られたとき」に書く。[`crate::disposition::disposition`]が
//! この表を関数にしたもので、`tests/disposition.rs`が`ErrorCode::ALL`の全codeを走査して表と一致することを、
//! `tests/daemon.rs`の`cell_*`が振る舞いを固定している（固定していない組み合わせは、`disposition`単体の
//! testだけが固定する）。**表を直すときは関数とtestを一緒に直す。**
//!
//! 「再要求」「再送」はcooldown（ACK timeoutと同じ長さ。**根拠は無い**。`PROTO-TBD-012`が未確定である）の後に行う。
//!
//! | 結果 | `hello` | `get_status` | `set_expression` |
//! |---|---|---|---|
//! | `ok` | 確立を確かめた。stateを取り直す（仕様の「ESP32が再起動した場合」の手順4、「Piが再起動した場合」の手順6） | `status`を待つ。**待ちにtimeoutを持たない**（仕様の「`get_status`」）。`status`がまだ要るあいだ、ACK timeoutと同じ間隔で、新しい`id`の`get_status`を送る（仕様の「`get_status`」が許す。上限は置かない） | 反映済みとする |
//! | `stale_session` | 終了75。`sid`の衝突（仕様の「Session IDが必要な理由」） | 終了75（下記。仕様の「Piが再起動した場合」） | 終了75（下記。仕様の「Piが再起動した場合」） |
//! | `rate_limited` | cooldownの後、**同じ`(sid, id)`**で再送。[`HELLO_RETRY_LIMIT`]の後は終了75（仕様の「`hello`」の拒否code表） | cooldownの後、新しい`id`で再要求（上限は置かない） | cooldownの後、新しい`id`で再送（仕様の「Retryとduplicate処理」）。[`crate::expression_sync::TRANSIENT_RETRY_LIMIT`]の後は停止 |
//! | `busy` | 終了1（仕様が`hello`の再送を定めない） | cooldownの後、新しい`id`で再要求（上限は置かない。仕様の「Error code」「待てば受け付けられる」） | cooldownの後、新しい`id`で再送（仕様の「Error code」「待てば受け付けられる」）。`rate_limited`と同じ`TRANSIENT_RETRY_LIMIT`（3つのcodeで共有）の後は停止 |
//! | `duplicate_expired` | 終了1 | cooldownの後、新しい`id`で再要求（結果が不明なだけで、状態を読むだけのcommand。仕様の「`get_status`」） | cooldownの後、新しい`id`で再送。結果が不明なだけで、idempotent（仕様の「Retryとduplicate処理」）。上と同じ上限の後は停止 |
//! | `invalid_payload` | 終了1（仕様の「`hello`」の拒否code表。終端で、同じ`sid`のままcommandを送らない）。再起動すれば新しい`sid`の`startup`になる（仕様の「Envelope」） | 終了1（決まった拒否。繰り返しても結果は変わらない） | 停止。内容の拒否 |
//! | `unsupported_version`、`unknown_type`、`invalid_envelope`、`out_of_range`、`line_too_long`、`hardware_unavailable` | 終了1（`unsupported_version`は仕様の「`hello`」が終端。他は再評価しても変わらない拒否） | 終了1（同上） | 停止。`hardware_unavailable`は待てば直るとは限らない（仕様の「Error code」）。`unknown_type`のACKは、Piが送る要求には現行のfirmwareから返らない（`firmware/esp32/src/pi_link.rs`は逆向きの`boot`にだけ返し、扱わないtypeには応答しない）。応答なしの行を参照 |
//! | `code`が無い拒否 | 終了1 | 終了1（仕様は`code`を必須とする。違反は安全側に倒す） | 停止（仕様は`code`を必須とする。違反は安全側に倒す） |
//! | 応答なし（ACK timeoutまでACKが無い） | **同じ`(sid, id)`**で再送。`rate_limited`と同じ予算（[`HELLO_RETRY_LIMIT`]）を使い切れば終了75（仕様の「`hello`」。ACKの喪失で`sid`を選び直さない） | 新しい`id`で再要求。連続が[`STATUS_RETRY_LIMIT`]を超えたら終了75 | 新しい`id`で送り直す。結果は不明だが、状態設定commandはidempotent（仕様の「Retryとduplicate処理」）。**連続が[`crate::expression_sync::SILENT_RETRY_LIMIT`]を超えたら、欲しい表情が変わるまで送らない**（終了しない。表情だけで、再起動しても直らない）。止めたときは`log::error!`と`set_expression_stopped_silent`で報告する（仕様の「Retryとduplicate処理」「診断を報告する」） |
//!
//! `get_status`の再要求が新しい`id`なのは、状態を読むだけで二重実行の問題が無いため（仕様の「`get_status`」）。
//! `set_expression`の再送が新しい`id`なのは、通常commandの`rate_limited`は最終的な拒否であり、改めて要求する
//! 場合は新しい`id`を使うため（仕様の「Retryとduplicate処理」）。`hello`の`rate_limited`の再送とACKが無いときの再送だけが、同じ`(sid, id)`を扱う。
//!
//! # `ping`（生きている印。`PROTO-TBD-010`の案）
//!
//! ESP32は、現在のPi sessionのdecodeできたframeを受けるたびに通信の生存を記録する（仕様の「`ping`」）。Piは、
//! 最後にframeを書き出してから[`PING_INTERVAL_MS`]（1000 ms。EXP-066）が空いたら`ping`を1つ送る。**間隔が`None`なら送らない**
//! （testが差し替える場合）。`startup`の`hello`が済むまでは送らない。
//! 結果は[`crate::disposition::disposition`]の`Request::Ping`に従う。`ok`は何もせず、`stale_session`は終了、
//! 他の拒否と無応答（再送の予算は`serial`が同じ`(sid, id)`で使う）は数えて次の間隔に任せる。
//! `stale_session`のほかは終了しない。`ping`の結果で、表情や`get_status`の流れは変わらない。
//!
//! # `stale_session`（通常commandが拒否された場合）
//!
//! 通常commandの`stale_session`は、ESP32がPiの`sid`を知らないという意味である（ESP32が再起動した、または
//! `hello`が届いていない）。**このprocessは`hello`を送り直さずに終了し（75）、supervisorが新しい`sid`で
//! 起動し直す**（仕様の「Piが再起動した場合」）。`hello`は起動時の1回と、そのACKが無いときの同じ`(sid, id)`の再送だけである。
//!
//! # `hello`
//!
//! **前の`hello`のACKが届かなかったとき**は、同じ`(sid, id)`で再送する（ESP32は処理済みの`hello`に保持したACKを返す。仕様の「`hello`」、「Retryとduplicate処理」）。
//! ACK timeoutを待って再送し、`rate_limited`の再送と同じ予算（[`HELLO_RETRY_LIMIT`]）を使い切れば終了する。
//! **新しい`id`の`startup`は送らない。**`hello`が既に処理済みで、ACKだけが失われていた場合に、
//! 「`startup`なのに`sid`が現在のPi sessionと同じ」（仕様の「`hello`」の整合規則）で`invalid_payload`になるためである。
//! `serial`の`PeerSession::note_hello_sent`は`hello`を自動再送の対象にしないが、それは
//! `serial`の側の取り決めであり、`deskcatd`が自分で`Session::resend`で同じ`(sid, id)`を再送することと
//! 矛盾しない。
//!
//! **起動直後の`hello`は、他のcommandより先に送る**（仕様は、Piがprocessを起動した直後に他のcommandより先に
//! 一度送ることを求める）。`Pi`が起動する前に`ESP32`が出した`boot`がportに残っていても、
//! `step`は最初に`hello`を積み、その後で`boot`を処理する。`get_status`は
//! `hello`が`ok`でACKされてから出る。
//!
//! 起動からの期限（[`crate::watchdog::StartupWatchdog`]）は、ESP32の`sid`を覚えて`hello`の結果がそろった時点で解除されるため、
//! 確立の後の待ちには当たらない。
//!
//! # ESP32が応答しないとき（起動の順は保証されない）
//!
//! **`ESP32`と`Pi`の起動の順は保証されない。**`ESP32`が未起動、起動中、未接続のあいだは、`hello`にACKが無い。
//! `hello`を同じ`(sid, id)`で[`HELLO_RETRY_LIMIT`]回再送し、さらにACK timeoutを待っても無ければ、終了する（75）。
//! **この待ちの長さは、`HELLO_RETRY_LIMIT`とACK timeoutの積（暫定値の組で、約2秒）であり、根拠は無い。**
//! その後はsupervisor（systemdの`Restart=`）が新しい`sid`で起動し直すが、再起動の回数が`StartLimitBurst`に
//! 達すると、ESP32が後から起動しても復帰しない。unit（`deploy/systemd/deskcatd.service`）の再起動の間隔と上限、
//! および起動を待つ間隔は、unitが受け持つ。**起動の期限（引数）は、この待ちを延ばさない。**
//! 起動の期限の値は、`deploy/systemd/deskcatd.service`の1か所に置く（このcrateとbinaryは、その値を持たない）。
//!
//! # 応答が無いとき
//!
//! `get_status`が`stale_session`でも`ok`でもなく、ACK timeoutと再送の予算を使い切って取り下げられた
//! 場合は、`hello`を送り直さない（ESP32が既に`hello`を処理していれば`invalid_payload`になる）。`get_status`を新しい`id`で送り直し、
//! 連続した回数が[`STATUS_RETRY_LIMIT`]を超えたら終了する。**この値は暫定であり、根拠は無い。**
//!
//! `ok`のACKの後に`status`が届かない場合は、**待ちにtimeoutを持たない**（仕様の「`get_status`」の「Piは、応答の`status`を
//! 待つtimeoutを持たない。待ちは、次に届いた`status`か、ESP32 sessionの遷移で解ける」に従う）。仕様の「`get_status`」が
//! 許すのは、応答の`status`を得られないまま実stateが要るときに、新しい`id`で`get_status`を送ることである。
//! このprocessは、欲しい表情と表示を比べる必要が残っているあいだ（`status`を受けるまで）、ACK timeoutと
//! 同じ間隔（根拠は無い）で、新しい`id`の`get_status`を送る。**失敗として数えず、終了もしない。**
//!
//! # 認証の境界
//!
//! **`serial link`に送り手の認証は無い。**`UART`は配線で結んだ1対1の物理linkであり、
//! protocolも認証を持たない。`sid`の一致は**sessionの新しさ**であって、認可ではない。
//! このprocessがeventから起こすのは表情の変更と、サーボを動かす`play_motion`である。**サーボの安全は、送り手を信じずに
//! ESP32の制限で守る。**繰り返し届くeventは、
//! [`crate::domain::Mind`]の同種eventの抑制と、`set_expression`を同時に1件しか応答待ちにしない
//! こと（[`crate::expression_sync`]）の2段で抑える。**eventには`(sid, id)`のduplicate判定を
//! 適用しない。**
//! **サーボのほかの特権的な動作（電源、設定の変更）をeventに繋ぐ前と、network越しに首振りを頼む口を足す前に、
//! 送り手の認証の境界と、繰り返し届くeventの扱いを決め直すこと。**
//!

use crate::domain::Output as CompanionOutput;
use crate::domain::{
    Ambient, Companion, ContactEvent, Expression, Face, LocalMinutes, Millis, Mind, MotionIntent,
    NeckRequest, Reaction,
};
use crate::serial::{
    BootOutcome, ConnectionState, CorrelatedAck, OutstandingKind, PeerCounters, PeerRejection,
    PeerSession, Pump, Received, RetryOutcome, SendError, Session, SessionCounters, StopReason,
    Transport, handle_frame, retry_due_requests,
};
use deskcat_core::protocol::{
    AckStatus, ErrorCode, Frame, Hello, HelloReason, Message, Outcome, SetExpression, ShowText,
};
use std::collections::HashMap;
use std::num::NonZeroU64;

use crate::disposition::{Answer, Disposition, Request, disposition};
use crate::expression_sync::{ExpressionSync, SILENT_RETRY_LIMIT, from_status_name, to_wire};
use crate::motion::{MOTION_CONFIG, MotionConfig, play_motion};

/// `get_status`が無応答で取り下げられてから、送り直してよい連続の回数。**暫定値。**
///
/// 根拠は無い。「有限である」という性質だけを満たす。`PROTO-TBD-011`の数ではない。
pub const STATUS_RETRY_LIMIT: u32 = 3;

/// `hello`が`rate_limited`で拒否されてから、同じ`(sid, id)`で再送してよい回数。**暫定値。**
///
/// 仕様の「`hello`」は有限のbudgetを求め、値を`PROTO-TBD-012`に委ねる。根拠は無い。ACKが無いときの再送も同じ予算を使う。
pub const HELLO_RETRY_LIMIT: u32 = 3;

/// `ping`（仕様の「`ping`」）を送る間隔（ms）。**`None`の間は`ping`を送らない。**
///
/// 1000 msは、EXP-066で到着の間隔を測った条件（Piが1000 msごとに送る）と同じ値である。別の間隔の分布は測っていない。
/// ESP32の`loss timeout`（7000 ms、`HW-TBD-017`）より十分短い（`PROTO-TBD-010`）。値はこの1か所だけが持つ。
/// 最後に送ったframe（`ping`に限らない）からこの間隔が空いたら、`ping`を1つ送る。
pub const PING_INTERVAL_MS: Option<NonZeroU64> = NonZeroU64::new(1_000);

/// 終了コード: sessionをやり直すための再起動を求める（`EX_TEMPFAIL`）。
pub const EXIT_SESSION_REDO: u8 = 75;

/// 終了コード: 再起動で直るとは限らない失敗。
pub const EXIT_FATAL: u8 = 1;

/// 終了する理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExitReason {
    /// linkが切れた（EOF、切断のI/O error）。再接続しない。
    LinkLost,
    /// `get_status`が、決まった拒否（`stale_session`と一時的な拒否以外）を受けた。
    GetStatusRejected(Option<ErrorCode>),
    /// 覚えたESP32の`sid`と違う`sid`を見た。ESP32が再起動した（仕様の「ESP32が再起動した場合」）。
    EspRebooted,
    /// Piの`hello`が`stale_session`で拒否された。`sid`の衝突（仕様の「Session IDが必要な理由」）。
    HelloCollided,
    /// 通常commandが`stale_session`で拒否された。ESP32がPiの`sid`を知らない（仕様の「Piが再起動した場合」）。
    StaleSession,
    /// `hello`の再送（`rate_limited`の拒否、またはACKの喪失）の回数が[`HELLO_RETRY_LIMIT`]を超えた。
    HelloRetryExhausted,
    /// `get_status`が無応答で取り下げられた連続の回数が[`STATUS_RETRY_LIMIT`]を超えた。
    StatusUnanswered,
    /// `hello`が`stale_session`以外の理由で拒否された。
    HelloRejected(Option<ErrorCode>),
    /// `hello`をmessageにできなかった。
    HelloUnsendable,
    /// `Session`が停止した（致命的なI/O error、`id`空間の枯渇）。
    SessionStopped(StopReason),
}

impl ExitReason {
    /// 終了コード。75はsessionをやり直すための再起動、1はそれ以外。
    #[must_use]
    pub const fn exit_code(self) -> u8 {
        match self {
            Self::LinkLost
            | Self::EspRebooted
            | Self::HelloCollided
            | Self::StaleSession
            | Self::StatusUnanswered
            | Self::HelloRetryExhausted
            | Self::SessionStopped(_) => EXIT_SESSION_REDO,
            Self::HelloRejected(_) | Self::GetStatusRejected(_) | Self::HelloUnsendable => {
                EXIT_FATAL
            }
        }
    }
}

/// [`Daemon::step`]の結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use = "Exitを捨てると、終了すべきprocessが動き続ける"]
#[non_exhaustive]
pub enum Step {
    /// 続ける。
    Continue,
    /// processを終了する。
    Exit(ExitReason),
}

/// 観測用のcounter。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct DaemonCounters {
    /// 現在のESP32 sessionから受理した`tapped` event。Mindで抑えたeventも含む。
    pub tapped_received: u64,
    /// 現在のESP32 sessionから受理した`shaken` event。`Companion`を使わないときも数える。
    pub shaken_received: u64,
    /// 現在のESP32 sessionから受理した`servo_fault` event。記録するだけで、表情も首振りの要求も変えない。
    pub servo_faults_received: u64,
    /// 送信queueへ入れた`show_text`（再送を除く）。
    pub show_text_sent: u64,
    /// `show_text`の受理ACK。
    pub show_text_accepted: u64,
    /// 一時的な拒否（`busy`、`rate_limited`、`duplicate_expired`）。
    pub show_text_transient_rejections: u64,
    /// `stale_session`で拒否された`show_text`。
    pub show_text_stale_sessions: u64,
    /// `hardware_unavailable`などの固定的な拒否。
    pub show_text_fixed_rejections: u64,
    /// `show_text`に応答が無く、再送予算を使い切った回数。
    pub show_text_no_response: u64,
    /// 送信前検査またはencodeに失敗した回数。
    pub show_text_input_faults: u64,
    /// 送った`set_expression`（再送を除く）。
    pub set_expression_sent: u64,
    /// 拒否された`set_expression`。
    pub set_expression_rejected: u64,
    /// 一時的な拒否（`busy`、`rate_limited`、`duplicate_expired`）を受けた`set_expression`。
    pub set_expression_retried_later: u64,
    /// ACK待ちを取り下げた`set_expression`。
    pub set_expression_gave_up: u64,
    /// ACKが無いまま[`SILENT_RETRY_LIMIT`]を超えて、送るのを止めた回数。欲しい表情が変わるまで送らない。
    pub set_expression_stopped_silent: u64,
    /// messageにできなかった`set_expression`。
    pub input_faults: u64,
    /// 反応が首の動きを求めたが、送らなかった回数。
    pub motions_not_sent: u64,
    /// 送信queueへ入れた`play_motion`。
    pub motions_sent: u64,
    /// `play_motion`の受理ACK。動いたことは示さない（仕様の「`play_motion`」）。
    pub motions_accepted: u64,
    /// 拒否された`play_motion`（`stale_session`を含む）。codeは`serial`がlogへ残す。
    pub motions_rejected: u64,
    /// ACKが無いまま取り下げた`play_motion`。動いたかは不明で、送り直さない。
    pub motions_no_response: u64,
    /// 送信queueへ入れた`ping`（再送を除く）。間隔が`None`の間は0のまま。
    pub ping_sent: u64,
    /// 拒否された`ping`。再送も終了もせず、次の間隔の`ping`に任せる。
    pub ping_rejected: u64,
    /// ACK timeoutと再送の予算を使い切っても、ACKが無かった`ping`。
    pub ping_no_response: u64,
    /// 送る前の検査（[`crate::motion::play_motion`]、`check_bounds`）またはencodeに失敗し、送らなかった回数。
    pub motion_input_faults: u64,
    /// 受け取った`environment`。
    pub environment_events: u64,
    /// 3つの量がそろわず、`Companion`へ渡さなかった`environment`。
    pub environment_incomplete: u64,
    /// `Companion`が吹き出しを決めたが、表示時間の設定が無く送らなかった回数。
    pub companion_bubbles_unsent: u64,
    /// 送る前に、次の`Companion`の吹き出しで置き換えられた吹き出しの数。
    pub speech_replaced: u64,
    /// `status`が届かない（または`get_status`が拒否された）ために、新しい`id`で送り直した回数。
    /// 失敗としては数えず、終了もしない（仕様の「`get_status`」）。
    pub status_reasked: u64,
}

/// `hello`が名乗るprocessの識別。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    /// Host process identity。
    pub host: String,
    /// Host version／build identity。
    pub version: String,
}

/// `Companion`とdaemonの境目の状態。
#[derive(Debug)]
struct CompanionLink {
    companion: Companion,
    /// 吹き出しの`duration_ms`。無ければ吹き出しを送らない。
    bubble_duration_ms: Option<u32>,
    /// Piの時計の分。時計が有効でないあいだは`None`で、`tick`しない。
    local: Option<LocalMinutes>,
}

/// 実機確認用の表情の送信（`--probe-expression`／`--probe-interval-ms`）。
///
/// `set_expression`だけを送る。**`play_motion`は送らない。**欲しい表情を`expression`と`Neutral`で交互に
/// 切り替える（同じ表情は`ExpressionSync`が送り直さないため、`Neutral`を挟まないと2回目が出ない）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExpressionProbe {
    /// 送る表情。`Neutral`は交互の相手と同じで意味が無いので、CLIが拒否する。
    pub expression: Expression,
    /// 切り替えの間隔（ms）。値の根拠は無い。実機確認の観察のための値である。
    pub interval_ms: NonZeroU64,
}

#[derive(Debug)]
struct ProbeState {
    config: ExpressionProbe,
    /// 次に切り替える時刻。`status`が届いて送れる状態になるまでは`None`（時計を始めない）。
    next_ms: Option<u64>,
    /// 今の欲しい表情が`config.expression`か。
    showing: bool,
}

/// 最後にframeを書き出した周（`ping`の間隔の起点）。
#[derive(Debug, Clone, Copy)]
struct LastTx {
    /// その周の時刻。
    at: Millis,
    /// その周の後の`SessionCounters::bytes_out`。増えたら書き出しがあった。
    bytes_out: u64,
}

/// 拒否した行の種類をlogへ残す。行の中身は載せない。
///
/// 種類ごとに、件数が2の冪になったときだけ出す。同じ拒否が続いてもlogはあふれない。
fn log_rejection(counts: &mut HashMap<ErrorCode, u64>, code: ErrorCode) {
    let count = counts.entry(code).or_insert(0);
    *count = count.saturating_add(1);
    if count.is_power_of_two() {
        log::warn!("受けた行を拒否した: code={} 累計={count}", code.as_str());
    }
}

/// linkの一生。
#[derive(Debug)]
pub struct Daemon {
    session: Session,
    peer: PeerSession,
    mind: Mind,
    /// 無ければ`Companion`を使わない（`with_companion`）。
    companion: Option<CompanionLink>,
    sync: ExpressionSync,
    /// 無ければ表情の試験送信をしない（`with_expression_probe`）。
    probe: Option<ProbeState>,
    identity: Identity,
    counters: DaemonCounters,
    /// 拒否した行の、種類ごとの件数（[`log_rejection`]）。
    rejected_lines: HashMap<ErrorCode, u64>,
    speech_pending: Option<(String, u32, NonZeroU64)>,
    speech_in_flight: Option<u32>,
    last_speech_sent_at: Option<u64>,
    speech_disabled: bool,
    /// 首の動きの値。`None`の間は`play_motion`を送らない。
    motion_config: Option<MotionConfig>,
    /// まだ送っていない首の動きの意図。新しい意図が来たら置き換える。
    motion_pending: Option<MotionIntent>,
    /// `ping`を送る間隔。`None`なら送らない（[`PING_INTERVAL_MS`]）。
    ping_interval_ms: Option<NonZeroU64>,
    /// 最後にframeを書き出した周の時刻と、その時の`bytes_out`。`ping`の間隔の起点（再送とACKも含む）。
    last_tx: Option<LastTx>,
    /// まだ送れていない`hello`の`reason`（`startup`だけ）。
    hello_to_send: Option<HelloReason>,
    /// 送ったがまだACKを受けていない`hello`の、送信時刻。
    hello_sent: Option<u64>,
    /// 最後に送った`hello`の`id`とmessage。結果が決まるまで持ち、同じ`(sid, id)`の再送に使う。
    hello_msg: Option<(u32, Message)>,
    /// `rate_limited`で拒否された`hello`を、この時刻に再送する。
    hello_retry_due: Option<u64>,
    hello_retries: u32,
    /// ACK timeout（ms）。送ってあるのにACKを受けていない`hello`を待つ長さ。
    ack_timeout_ms: u64,
    status_unanswered: u32,
    /// `get_status`の結果を待つ期限。`status`が届かない、または拒否された場合に、送り直す。
    status_watch_until: Option<u64>,
    exit: Option<ExitReason>,
}

impl Daemon {
    /// processの起動ごとに1つ作る。`session`の`sid`は[`crate::sid`]で選んだ値である。
    #[must_use]
    pub fn new(session: Session, peer: PeerSession, mind: Mind, identity: Identity) -> Self {
        let ack_timeout_ms =
            u64::try_from(session.config().retry().ack_timeout().as_millis()).unwrap_or(u64::MAX);
        Self {
            session,
            peer,
            mind,
            companion: None,
            sync: ExpressionSync::new(),
            probe: None,
            identity,
            counters: DaemonCounters::default(),
            rejected_lines: HashMap::new(),
            speech_pending: None,
            speech_in_flight: None,
            last_speech_sent_at: None,
            speech_disabled: false,
            motion_config: MOTION_CONFIG,
            motion_pending: None,
            ping_interval_ms: PING_INTERVAL_MS,
            last_tx: None,
            hello_to_send: None,
            hello_sent: None,
            hello_msg: None,
            hello_retry_due: None,
            hello_retries: 0,
            ack_timeout_ms,
            status_unanswered: 0,
            status_watch_until: None,
            exit: None,
        }
    }

    /// 首の動きの値を差し替える。**testのためである。**製品は[`MOTION_CONFIG`]だけを使う。
    #[must_use]
    pub fn with_motion_config(mut self, config: Option<MotionConfig>) -> Self {
        self.motion_config = config;
        self
    }

    /// `ping`の間隔を差し替える。**testのためである。**製品は[`PING_INTERVAL_MS`]だけを使う。
    #[must_use]
    pub fn with_ping_interval(mut self, interval_ms: Option<NonZeroU64>) -> Self {
        self.ping_interval_ms = interval_ms;
        self
    }

    /// 実機確認のため、`set_expression`を一定の間隔で送る（[`ExpressionProbe`]）。
    ///
    /// **`Companion`と併用しない**（`Companion`も欲しい表情を書き換える。CLIが`--no-companion`を要求する）。
    #[must_use]
    pub fn with_expression_probe(mut self, probe: ExpressionProbe) -> Self {
        self.probe = Some(ProbeState {
            config: probe,
            next_ms: None,
            showing: false,
        });
        self
    }

    /// `Companion`を使う。吹き出しは`bubble_duration_ms`で送り、`None`なら送らずに数える。
    ///
    /// 首振り（揺れと休憩のお知らせ）は`Mind`の首の意図と同じ経路で扱う。寝ている間は出さない。`shaken`（仕様の「`shaken`」）を受けたら`Companion::on_shake`へ渡す。
    #[must_use]
    pub fn with_companion(mut self, companion: Companion, bubble_duration_ms: Option<u32>) -> Self {
        self.companion = Some(CompanionLink {
            companion,
            bubble_duration_ms,
            local: None,
        });
        self
    }

    /// Piの時計の分を渡す。時計が有効でなければ`None`で、`Companion`は寝起きと休憩を進めない（一時の表情の期限は進める）。
    pub fn set_local_minutes(&mut self, local: Option<LocalMinutes>) {
        if let Some(link) = &mut self.companion {
            link.local = local;
        }
    }

    /// `Companion`が寝ているか。寝ている間は、`Mind`の表情と独り言を出さない。
    #[must_use]
    pub fn companion_asleep(&self) -> bool {
        self.companion
            .as_ref()
            .is_some_and(|link| link.companion.is_asleep())
    }

    /// 今出したい表情が、`Companion`の`Neutral`以外の顔か。`Mind`が後から上書きした後は`false`。
    fn companion_holds_face(&self) -> bool {
        self.companion.as_ref().is_some_and(|link| {
            let face = link.companion.face();
            face != Face::Neutral && self.sync.desired() == face.expression()
        })
    }

    /// portを開けた。`startup`の`hello`を予約する（仕様の「`hello`」。Piのprocessを起動した直後に送る）。
    ///
    /// **1回だけ呼ぶ。**linkが切れたら再接続せずに終了する（module docの「linkの断は扱わない」）。
    pub fn on_connected(&mut self) {
        self.session.note_connected();
        self.hello_to_send = Some(HelloReason::Startup);
    }

    /// `Session`の状態。
    #[must_use]
    pub const fn connection_state(&self) -> ConnectionState {
        self.session.state()
    }

    /// `Session`のcounter。
    #[must_use]
    pub const fn session_counters(&self) -> SessionCounters {
        self.session.counters()
    }

    /// `PeerSession`のcounter。
    #[must_use]
    pub const fn peer_counters(&self) -> PeerCounters {
        self.peer.counters()
    }

    /// 起動が済んだか。ESP32の`sid`を覚え、`hello`の結果が出ている。
    ///
    /// 起動からの期限（watchdog）が使う。**時計は持たない**（期限の判断は呼び出し側のものである）。
    #[must_use]
    pub const fn startup_complete(&self) -> bool {
        self.peer.esp32_sid().is_some() && self.hello_msg.is_none() && self.hello_to_send.is_none()
    }

    /// このdaemonのcounter。
    #[must_use]
    pub const fn counters(&self) -> DaemonCounters {
        self.counters
    }

    /// 起動と表示同期が済み、前の独り言の結果待ちが無いときだけ候補を求める。
    #[must_use]
    pub fn speech_ready(&self) -> bool {
        self.startup_complete()
            && self.sync.is_ready()
            && self.speech_pending.is_none()
            && self.speech_in_flight.is_none()
            && !self.speech_disabled
            && !self.companion_asleep()
    }

    /// クラウドへ渡せる感情enumだけを返す。入力eventや識別子は渡さない。
    #[must_use]
    pub const fn speech_expression(&self) -> Expression {
        self.mind.expression()
    }

    /// runnerが選んだ候補を次の`step`へ渡す。
    pub fn queue_speech(
        &mut self,
        text: impl Into<String>,
        duration_ms: u32,
        min_interval_ms: NonZeroU64,
    ) {
        if self.speech_ready() {
            self.speech_pending = Some((text.into(), duration_ms, min_interval_ms));
        }
    }

    /// 1周進める。`now_ms`はprocess起動からの経過時間（単調。wall-clock timeではない）。
    pub fn step<T: Transport>(&mut self, transport: &mut T, now_ms: u64) -> Step {
        // **`hello`を、他のcommandより先に送る**（仕様の「`hello`」）。`boot`が先に届いていても、ESP32の`sid`を
        // 覚えたことに続く`get_status`は、この後に積まれる。
        self.send_hello(now_ms);
        let mut frames: Vec<Frame> = Vec::new();
        let read = self.session.pump_read(transport, |outcome| match outcome {
            Outcome::Frame(frame) => frames.push(frame),
            Outcome::Rejected(rejection) => {
                log_rejection(&mut self.rejected_lines, rejection.code());
            }
        });
        for frame in frames {
            let received = handle_frame(&mut self.session, &mut self.peer, frame, now_ms);
            self.on_received(received, now_ms);
            if let Some(reason) = self.exit {
                return Step::Exit(reason);
            }
        }
        if let ConnectionState::Stopped(reason) = self.session.state() {
            return Step::Exit(ExitReason::SessionStopped(reason));
        }
        if matches!(read, Pump::Disconnected) {
            log::error!("linkが切れた。再接続せずに再起動を求める");
            return Step::Exit(ExitReason::LinkLost);
        }

        let outcomes = retry_due_requests(&mut self.session, &mut self.peer, now_ms);
        self.on_retry_outcomes(&outcomes);
        self.retry_hello(now_ms);
        if self.status_watch_until.is_some_and(|until| now_ms >= until) {
            // `status`を待つのにtimeoutは持たない（仕様の「`get_status`」）。欲しい表情と比べる`status`がまだ要るので、
            // 新しい`id`で`get_status`を送る。失敗としては数えない。
            self.status_watch_until = None;
            if !self.sync.is_ready() {
                self.counters.status_reasked += 1;
                log::warn!(
                    "statusが届かない。新しいidでget_statusを送り直す（{}回目。失敗としては数えない）",
                    self.counters.status_reasked
                );
                self.peer.mark_status_sync_pending();
            }
        }
        let mut reaction = self.mind.tick(Millis(now_ms));
        // 時間切れの`Neutral`は、`Companion`が顔を持つ間は出さない。`Companion`の顔が終わるときに、
        // `Companion`が`Neutral`を求める。
        if self.companion_holds_face() && reaction.expression == Some(Expression::Neutral) {
            reaction.expression = None;
        }
        self.apply_reaction(reaction);
        self.tick_companion(now_ms);
        self.tick_probe(now_ms);
        self.send_hello(now_ms);
        self.send_expression(now_ms);
        self.send_speech(now_ms);
        self.send_motion(now_ms);
        self.send_ping(now_ms);
        if let Some(reason) = self.exit {
            return Step::Exit(reason);
        }

        let write = self.session.pump_write(transport);
        self.note_tx(now_ms);
        if let ConnectionState::Stopped(reason) = self.session.state() {
            return Step::Exit(ExitReason::SessionStopped(reason));
        }
        if matches!(write, Pump::Disconnected) {
            log::error!("linkが切れた。再接続せずに再起動を求める");
            return Step::Exit(ExitReason::LinkLost);
        }
        Step::Continue
    }

    fn on_received(&mut self, received: Received, now_ms: u64) {
        match received {
            Received::Boot(BootOutcome::Rebooted { previous, sid }) => {
                log::warn!(
                    "ESP32のsidが変わった（{previous}→{sid}）。ESP32が再起動したので、再起動を求める（§10.1）"
                );
                self.exit = Some(ExitReason::EspRebooted);
            }
            Received::Rejected {
                type_str,
                rejection: PeerRejection::Esp32SidChanged,
            } => {
                log::warn!(
                    "覚えたESP32のsidと違うsidの{type_str}を受けた。ESP32が再起動したので、再起動を求める（§10.1）"
                );
                self.exit = Some(ExitReason::EspRebooted);
            }
            Received::Ack(correlated) => self.on_ack(&correlated, now_ms),
            Received::Status(accepted) => {
                let reported = from_status_name(&accepted.status.display.expression);
                if accepted.solicited {
                    self.status_unanswered = 0;
                    self.status_watch_until = None;
                }
                self.sync.status_reported(reported, accepted.solicited);
            }
            Received::Event(frame) => {
                if matches!(frame.message, Message::Tapped) {
                    self.counters.tapped_received = self.counters.tapped_received.saturating_add(1);
                    log::info!(
                        "tapped_received sid={} id={} esp_ts_ms={} pi_uptime_ms={} total={}",
                        frame.envelope.sid,
                        frame.envelope.id,
                        frame.envelope.ts_ms,
                        now_ms,
                        self.counters.tapped_received
                    );
                }
                if let Message::ServoFault(fault) = &frame.message {
                    self.counters.servo_faults_received =
                        self.counters.servo_faults_received.saturating_add(1);
                    log::warn!(
                        "servo_fault_received reason={:?} sid={} id={} esp_ts_ms={} pi_uptime_ms={} total={}",
                        fault.reason,
                        frame.envelope.sid,
                        frame.envelope.id,
                        frame.envelope.ts_ms,
                        now_ms,
                        self.counters.servo_faults_received
                    );
                }
                if let Message::Environment(environment) = &frame.message {
                    self.counters.environment_events =
                        self.counters.environment_events.saturating_add(1);
                    let complete = environment.temperature_c.is_some()
                        && environment.humidity_pct.is_some()
                        && environment.pressure_hpa.is_some();
                    log::info!(
                        "environment_received sid={} id={} esp_ts_ms={} pi_uptime_ms={} complete={} total={}",
                        frame.envelope.sid,
                        frame.envelope.id,
                        frame.envelope.ts_ms,
                        now_ms,
                        complete,
                        self.counters.environment_events
                    );
                }
                self.on_event(&frame.message, now_ms);
            }
            // 拒否と未定義のtypeは、`serial`がlogとcounterへ残している。
            _ => {}
        }
    }

    /// 要求への結果を、[`disposition`]（module docの表）に従って処理する。
    fn on_ack(&mut self, correlated: &CorrelatedAck, now_ms: u64) {
        let ack = &correlated.ack;
        let answer = if ack.status == AckStatus::Ok {
            Answer::Ok
        } else {
            Answer::Rejected(ack.code)
        };
        match correlated.request {
            OutstandingKind::Hello => self.on_hello_answer(answer, ack.code, now_ms),
            OutstandingKind::GetStatus => {
                // 応答があった（無応答の連続ではない）。
                self.status_unanswered = 0;
                let cooldown_ends = now_ms.saturating_add(self.ack_timeout_ms);
                match disposition(Request::GetStatus, answer) {
                    // ACKの直後に`status`が届く（仕様の「`get_status`」）。届かなければ送り直す。
                    Disposition::Proceed => self.status_watch_until = Some(cooldown_ends),
                    Disposition::ExitStale => self.exit_stale("get_status"),
                    // 待てば受け付けられる拒否。理由が解ける時間を待ってから、新しい`id`で送り直す。
                    Disposition::AskAgain => {
                        log::warn!("get_statusが拒否された。送り直す: code={:?}", ack.code);
                        self.status_watch_until = Some(cooldown_ends);
                    }
                    // 決まった拒否。繰り返さずに終了する。
                    _ => {
                        log::error!("get_statusが決まった拒否を受けた: code={:?}", ack.code);
                        self.exit = Some(ExitReason::GetStatusRejected(ack.code));
                    }
                }
            }
            OutstandingKind::SetExpression => match disposition(Request::SetExpression, answer) {
                Disposition::Proceed => self.sync.acked_ok(ack.reply_to),
                Disposition::ExitStale => self.exit_stale("set_expression"),
                Disposition::RetryLater => {
                    self.counters.set_expression_retried_later += 1;
                    let retry_at = now_ms.saturating_add(self.ack_timeout_ms);
                    self.sync.acked_retry_later(ack.reply_to, retry_at);
                }
                _ => {
                    self.counters.set_expression_rejected += 1;
                    self.sync.acked_rejected(ack.reply_to);
                }
            },
            OutstandingKind::ShowText => {
                self.speech_in_flight = None;
                match answer {
                    Answer::Ok => {
                        self.counters.show_text_accepted += 1;
                        log::debug!("show_textが受理された: id={}", ack.reply_to);
                    }
                    Answer::Rejected(Some(ErrorCode::StaleSession)) => {
                        self.counters.show_text_stale_sessions += 1;
                        self.exit_stale("show_text");
                    }
                    Answer::Rejected(Some(
                        code @ (ErrorCode::Busy
                        | ErrorCode::RateLimited
                        | ErrorCode::DuplicateExpired),
                    )) => {
                        self.counters.show_text_transient_rejections += 1;
                        log::warn!("show_textが一時的に拒否された: code={code:?}");
                    }
                    Answer::Rejected(code) => {
                        self.counters.show_text_fixed_rejections += 1;
                        self.speech_disabled = true;
                        log::error!("show_textが固定的に拒否された。独り言を止める: code={code:?}");
                    }
                    Answer::NoResponse => unreachable!("ACKから無応答は作らない"),
                }
            }
            OutstandingKind::Ping => match disposition(Request::Ping, answer) {
                Disposition::ExitStale => self.exit_stale("ping"),
                Disposition::NextInterval => {
                    self.counters.ping_rejected += 1;
                    log::warn!("pingが拒否された。次の間隔で送る: code={:?}", ack.code);
                }
                // 受理された。印はESP32が受け取った時点で成立している。
                _ => {}
            },
            // 拒否のcodeは、`serial`がlogへ残している。
            OutstandingKind::PlayMotion => match disposition(Request::PlayMotion, answer) {
                Disposition::Proceed => self.counters.motions_accepted += 1,
                Disposition::ExitStale => {
                    self.counters.motions_rejected += 1;
                    self.exit_stale("play_motion");
                }
                _ => {
                    self.counters.motions_rejected += 1;
                    // 受理されず、後からも動かない拒否（仕様の「`play_motion`」）。ほかは、動きかけた場合が
                    // ありうるか、分からないので、動いたものとして数える（無視が長くなる側）。
                    if matches!(
                        ack.code,
                        Some(
                            ErrorCode::Busy
                                | ErrorCode::InvalidPayload
                                | ErrorCode::OutOfRange
                                | ErrorCode::RateLimited
                        )
                    ) && let Some(link) = &mut self.companion
                    {
                        link.companion.note_neck_refused(ack.reply_to);
                    }
                }
            },
        }
    }

    fn on_hello_answer(&mut self, answer: Answer, code: Option<ErrorCode>, now_ms: u64) {
        self.hello_sent = None;
        match disposition(Request::Hello, answer) {
            Disposition::Proceed => {
                // 確立を確かめた。現在の表示の取り直し（仕様の「ESP32が再起動した場合」の手順4、「Piが再起動した場合」の手順6）は、このACKを相関したときに
                // `serial`が`get_status`を送って済ませている。
                self.hello_msg = None;
                self.hello_retries = 0;
                self.hello_retry_due = None;
            }
            Disposition::RestartCollision => {
                log::error!(
                    "helloがstale_sessionで拒否された。sidの衝突として再起動を求める（§3.1）"
                );
                self.exit = Some(ExitReason::HelloCollided);
            }
            Disposition::RetryHelloSameId => {
                if self.hello_retries >= HELLO_RETRY_LIMIT {
                    log::error!(
                        "helloのrate_limitedによる再送が上限（{HELLO_RETRY_LIMIT}）に達した。再起動を求める"
                    );
                    self.exit = Some(ExitReason::HelloRetryExhausted);
                } else {
                    self.hello_retries += 1;
                    self.hello_retry_due = Some(now_ms.saturating_add(self.ack_timeout_ms));
                }
            }
            // `hello`について、表の他の振る舞いは返らない（testが固定している）。
            _ => {
                log::error!("helloが拒否された: code={code:?}");
                self.exit = Some(ExitReason::HelloRejected(code));
            }
        }
    }

    /// `rate_limited`で拒否された`hello`を、cooldownの後に同じ`(sid, id)`で再送する（仕様の「`hello`」）。
    fn retry_hello(&mut self, now_ms: u64) {
        let Some((id, message)) = self.hello_msg.clone() else {
            return;
        };
        // `rate_limited`の拒否の後はcooldown、ACKが無い場合はACK timeoutを待つ。
        let after_rejection = self.hello_retry_due.is_some_and(|due| now_ms >= due);
        let after_silence = self.hello_retry_due.is_none()
            && self.hello_sent.is_some_and(|sent_at| {
                now_ms.saturating_sub(sent_at) >= self.ack_timeout_ms
                    && disposition(Request::Hello, Answer::NoResponse)
                        == Disposition::RetryHelloSameId
            });
        if !(after_rejection || after_silence) {
            return;
        }
        if after_silence && self.hello_retries >= HELLO_RETRY_LIMIT {
            log::error!(
                "helloのACKが無いまま、再送が上限（{HELLO_RETRY_LIMIT}）に達した。再起動を求める"
            );
            self.exit = Some(ExitReason::HelloRetryExhausted);
            return;
        }
        match self.session.resend(id, message, now_ms) {
            Ok(()) => {
                if after_silence {
                    self.hello_retries += 1;
                }
                self.peer.note_hello_sent(id);
                self.hello_sent = Some(now_ms);
                self.hello_retry_due = None;
                log::info!("helloを同じ(sid, id)で再送した: id={id}");
            }
            Err(SendError::Dropped) => log::debug!("helloを再送できなかった。次の周で再試行する"),
            Err(err) if err.is_input_fault() => {
                log::error!("helloをmessageにできない: {err}");
                self.exit = Some(ExitReason::HelloUnsendable);
            }
            // 停止は`step`が`Session`の状態から見る。
            Err(SendError::Stopped(_) | SendError::IdSpaceExhausted) => {}
            // 分類していない失敗は、毎周再試行せず、致命として扱う（`SendError`は拡張されうる）。
            Err(err) => {
                log::error!("helloを送れない（未分類の失敗）: {err}");
                self.exit = Some(ExitReason::HelloUnsendable);
            }
        }
    }

    fn on_event(&mut self, message: &Message, now_ms: u64) {
        let event = match message {
            Message::HeadTouched(_) => Some(ContactEvent::HeadTouched),
            Message::Tapped => Some(ContactEvent::Tapped),
            Message::Shaken => {
                self.counters.shaken_received = self.counters.shaken_received.saturating_add(1);
                self.on_shake(now_ms);
                None
            }
            Message::Environment(environment) => {
                self.on_environment(environment, now_ms);
                None
            }
            _ => None,
        };
        if let Some(event) = event {
            let mut reaction = self.mind.on_event(event, Millis(now_ms));
            // 自分の首振りの振動をtapと読んで、首を振り続けないため。`Companion`が無ければ区別できないので、送らない。
            if event == ContactEvent::Tapped
                && reaction.motion.is_some()
                && self
                    .companion
                    .as_ref()
                    .is_none_or(|link| link.companion.in_own_motion(Millis(now_ms)))
            {
                reaction.motion = None;
                self.counters.motions_not_sent += 1;
            }
            self.apply_reaction(reaction);
        }
    }

    fn on_shake(&mut self, now_ms: u64) {
        let held = self.companion_holds_face();
        let Some(link) = &mut self.companion else {
            return;
        };
        let output = link.companion.on_shake(Millis(now_ms));
        self.apply_companion(output, held);
    }

    fn on_environment(&mut self, environment: &deskcat_core::protocol::Environment, now_ms: u64) {
        let (Some(temperature), Some(humidity), Some(pressure)) = (
            environment.temperature_c,
            environment.humidity_pct,
            environment.pressure_hpa,
        ) else {
            self.counters.environment_incomplete += 1;
            return;
        };
        let sample = Ambient {
            temperature_c: temperature.get(),
            humidity_pct: humidity.get(),
            pressure_hpa: pressure.get(),
        };
        let held = self.companion_holds_face();
        let Some(link) = &mut self.companion else {
            return;
        };
        let output = link.companion.on_ambient(sample, Millis(now_ms));
        self.apply_companion(output, held);
    }

    fn tick_companion(&mut self, now_ms: u64) {
        let held = self.companion_holds_face();
        let Some(link) = &mut self.companion else {
            return;
        };
        let output = match link.local {
            Some(local) => link.companion.tick(Millis(now_ms), local),
            // 時計が有効でない間は、寝起きと休憩を進めない。一時の表情の期限は経過時間だけで決まるので終わらせる。
            None => CompanionOutput {
                face: link.companion.expire(Millis(now_ms)),
                ..CompanionOutput::NONE
            },
        };
        self.apply_companion(output, held);
    }

    /// `Companion`の出力を、表情の希望と吹き出しの予約にする。首振りは`Mind`の首の意図と同じ経路（`queue_motion`）へ渡す。
    ///
    /// `held`は、この出力を求める前に`Companion`が`Neutral`以外の顔を持ち、それが今の希望だったか。
    /// 持っていなかった（後から`Mind`が上書きした）なら、`Companion`の`Neutral`はその顔を消さない。
    fn apply_companion(&mut self, output: CompanionOutput, held: bool) {
        let Some(link) = &mut self.companion else {
            return;
        };
        if let Some(face) = output.face
            && (held || face != Face::Neutral)
        {
            self.sync.set_desired(face.expression());
        }
        if let Some(bubble) = output.bubble {
            match link.bubble_duration_ms {
                Some(duration_ms) => {
                    if self.speech_pending.is_some() {
                        self.counters.speech_replaced += 1;
                    }
                    // 間隔は`Companion`が持つ。ここでは送信の間隔を足さない。
                    self.speech_pending =
                        Some((bubble.text().to_owned(), duration_ms, NonZeroU64::MIN));
                }
                None => self.counters.companion_bubbles_unsent += 1,
            }
        }
        if let Some(NeckRequest::Sway) = output.neck {
            self.queue_motion(MotionIntent::Sway);
        }
    }

    fn tick_probe(&mut self, now_ms: u64) {
        let ready = self.sync.is_ready();
        let Some(probe) = &mut self.probe else {
            return;
        };
        if !ready || probe.next_ms.is_some_and(|at| now_ms < at) {
            return;
        }
        probe.showing = !probe.showing;
        probe.next_ms = Some(now_ms.saturating_add(probe.config.interval_ms.get()));
        let expression = if probe.showing {
            probe.config.expression
        } else {
            Expression::Neutral
        };
        self.sync.set_desired(expression);
    }

    fn apply_reaction(&mut self, reaction: Reaction) {
        // 寝ている間は`Companion`が表情を専有する。
        if let Some(expression) = reaction.expression
            && !self.companion_asleep()
        {
            self.sync.set_desired(expression);
        }
        if let Some(intent) = reaction.motion {
            self.queue_motion(intent);
        }
    }

    /// 首の動きの意図を、送る予約にする。`Mind`と`Companion`の両方がここを通る。
    ///
    /// 値が`None`の間、寝ている間（夜の時間帯）、probe中は、送らず数える。サーボの安全制限はESP32が強制する。
    fn queue_motion(&mut self, intent: MotionIntent) {
        if self.motion_config.is_some() && self.probe.is_none() && !self.companion_asleep() {
            // 送る前に次の意図が来たら、前の意図は捨てる。送らなかったものとして数える。
            if self.motion_pending.replace(intent).is_some() {
                self.counters.motions_not_sent += 1;
            }
        } else {
            self.counters.motions_not_sent += 1;
            log::debug!("首の動きの意図は送らない（値が無い、寝ている間、またはprobe中）");
        }
    }

    fn on_retry_outcomes(&mut self, outcomes: &[RetryOutcome]) {
        for outcome in outcomes {
            // 再送と再送の失敗は、`serial`がlogへ残している。
            if let RetryOutcome::GaveUp(id, kind) = outcome {
                match kind {
                    // 結果は不明だが、状態設定commandはidempotentである（仕様の「Retryとduplicate処理」）。新しい`id`で送り直す。
                    OutstandingKind::SetExpression
                        if disposition(Request::SetExpression, Answer::NoResponse)
                            == Disposition::RetryLater =>
                    {
                        self.counters.set_expression_gave_up += 1;
                        if self.sync.gave_up(*id) {
                            // 仕様の「Retryとduplicate処理」: ACKが無ければ結果は不明として扱い、診断を報告する。
                            self.counters.set_expression_stopped_silent += 1;
                            log::error!(
                                "set_expressionにACKが無いまま、上限（{SILENT_RETRY_LIMIT}）を超えた。欲しい表情が変わるまで送らない"
                            );
                        }
                    }
                    // 応答が無いまま取り下げた。**helloは送り直さない**（module docの「応答が無いとき」）。
                    OutstandingKind::GetStatus
                        if disposition(Request::GetStatus, Answer::NoResponse)
                            == Disposition::AskAgain =>
                    {
                        self.status_not_delivered();
                    }
                    // 再送は同じ`(sid, id)`で`serial`が済ませた。送り直さず、次の間隔の`ping`に任せる。
                    OutstandingKind::Ping => {
                        debug_assert_eq!(
                            disposition(Request::Ping, Answer::NoResponse),
                            Disposition::NextInterval
                        );
                        self.counters.ping_no_response += 1;
                        log::warn!("pingに応答が無い。次の間隔で送る: id={id}");
                    }
                    OutstandingKind::PlayMotion => {
                        debug_assert_eq!(
                            disposition(Request::PlayMotion, Answer::NoResponse),
                            Disposition::NoResend
                        );
                        self.counters.motions_no_response += 1;
                        log::warn!(
                            "play_motionに応答が無い。動いたかは不明で、送り直さない: id={id}"
                        );
                    }
                    OutstandingKind::ShowText if self.speech_in_flight == Some(*id) => {
                        self.speech_in_flight = None;
                        self.speech_disabled = true;
                        self.counters.show_text_no_response += 1;
                        log::error!(
                            "show_textに応答が無い。再送予算を使い切ったため独り言を止める: id={id}"
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    /// `status`を得られなかった。`get_status`を新しい`id`で送り直す。連続が上限を超えたら終了する。
    fn status_not_delivered(&mut self) {
        self.status_unanswered += 1;
        if self.status_unanswered > STATUS_RETRY_LIMIT {
            log::error!(
                "statusを得られない回数が上限（{STATUS_RETRY_LIMIT}）を超えた。再起動を求める"
            );
            self.exit = Some(ExitReason::StatusUnanswered);
        } else {
            self.peer.mark_status_sync_pending();
        }
    }

    /// 通常commandが`stale_session`で拒否された。ESP32がPiの`sid`を知らないので、processを終える（仕様の「Piが再起動した場合」）。
    fn exit_stale(&mut self, request: &str) {
        log::warn!("{request}がstale_sessionで拒否された。再起動を求める（§10.2）");
        self.exit = Some(ExitReason::StaleSession);
    }

    fn send_hello(&mut self, now_ms: u64) {
        let Some(reason) = self.hello_to_send else {
            return;
        };
        let hello = Message::Hello(Hello {
            host: self.identity.host.clone(),
            version: self.identity.version.clone(),
            reason,
        });
        match self.session.send(hello.clone(), now_ms) {
            Ok(id) => {
                self.peer.note_hello_sent(id);
                self.hello_sent = Some(now_ms);
                self.hello_msg = Some((id, hello));
                self.hello_retries = 0;
                self.hello_retry_due = None;
                self.hello_to_send = None;
                log::info!("hello({reason:?})を送った: id={id}");
            }
            Err(SendError::Dropped) => log::debug!("helloを送れなかった。次の周で再試行する"),
            Err(err) if err.is_input_fault() => {
                log::error!("helloをmessageにできない: {err}");
                self.exit = Some(ExitReason::HelloUnsendable);
            }
            // 停止は`step`が`Session`の状態から見る。
            Err(SendError::Stopped(_) | SendError::IdSpaceExhausted) => {}
            // 分類していない失敗は、毎周再試行せず、致命として扱う（`SendError`は拡張されうる）。
            Err(err) => {
                log::error!("helloを送れない（未分類の失敗）: {err}");
                self.exit = Some(ExitReason::HelloUnsendable);
            }
        }
    }

    fn send_expression(&mut self, now_ms: u64) {
        let Some(expression) = self.sync.next_to_send(now_ms) else {
            return;
        };
        let message = Message::SetExpression(SetExpression {
            name: to_wire(expression),
            transition_ms: 0,
        });
        match self.session.send(message.clone(), now_ms) {
            Ok(id) => {
                // `set_expression`は必ず追跡対象に分類される。
                let _ = self.peer.note_sent(id, message, now_ms);
                self.sync.sent(id, expression);
                self.counters.set_expression_sent += 1;
                log::info!(
                    "set_expression_queued id={id} name={expression:?} pi_uptime_ms={now_ms}"
                );
            }
            Err(SendError::Dropped) => {
                log::debug!("set_expressionを送れなかった。次の周で再試行する");
            }
            Err(err) if err.is_input_fault() => {
                log::error!("set_expressionをmessageにできない。送り直さない: {err}");
                self.counters.input_faults += 1;
                self.sync.input_fault();
            }
            // 停止は`step`が`Session`の状態から見る。
            Err(SendError::Stopped(_) | SendError::IdSpaceExhausted) => {}
            // 分類していない失敗は、毎周再試行せず、この表情を送り直さない（`SendError`は拡張されうる）。
            Err(err) => {
                log::error!("set_expressionを送れない（未分類の失敗）。送り直さない: {err}");
                self.counters.input_faults += 1;
                self.sync.input_fault();
            }
        }
    }

    /// 値が決まっているときだけ、意図を`play_motion`にして1回送る。ACKは相関するが、**再送しない**（[`crate::motion`]の「断られたとき」）。
    fn send_motion(&mut self, now_ms: u64) {
        // 積んだ後に寝入った（同じ周の`tick_companion`、または送信queueが満杯で持ち越した間）なら送らない。
        if self.motion_pending.is_some() && self.companion_asleep() {
            self.motion_pending = None;
            self.counters.motions_not_sent += 1;
            return;
        }
        let (Some(intent), Some(config)) = (self.motion_pending, self.motion_config) else {
            return;
        };
        if !self.startup_complete() {
            return;
        }
        let message = match play_motion(intent, &config) {
            Ok(payload) => Message::PlayMotion(payload),
            Err(err) => {
                self.motion_pending = None;
                self.counters.motion_input_faults += 1;
                log::error!("play_motionにできない。送らない: {err}");
                return;
            }
        };
        if let Err(err) = message.check_bounds() {
            self.motion_pending = None;
            self.counters.motion_input_faults += 1;
            log::error!("play_motionの送信前検査に失敗した。送らない: {err}");
            return;
        }
        match self.session.send(message.clone(), now_ms) {
            Ok(id) => {
                let tracked = self.peer.note_sent(id, message, now_ms);
                debug_assert_eq!(tracked, Some(OutstandingKind::PlayMotion));
                self.motion_pending = None;
                self.counters.motions_sent += 1;
                if let Some(link) = &mut self.companion {
                    link.companion.note_neck_sent(id, Millis(now_ms));
                }
                log::info!("play_motion_queued id={id} intent={intent:?} pi_uptime_ms={now_ms}");
            }
            Err(SendError::Dropped) => {
                log::debug!("play_motionの送信queueが満杯。次の周で再試行する");
            }
            Err(SendError::Stopped(_) | SendError::IdSpaceExhausted) => {}
            Err(err) => {
                self.motion_pending = None;
                self.counters.motion_input_faults += 1;
                log::error!("play_motionを送れない。送り直さない: {err}");
            }
        }
    }

    /// 書き出しがあった周を、`ping`の間隔の起点として覚える。
    fn note_tx(&mut self, now_ms: u64) {
        let out = self.session.counters().bytes_out;
        if self.last_tx.is_none_or(|last| out != last.bytes_out) {
            self.last_tx = Some(LastTx {
                at: Millis(now_ms),
                bytes_out: out,
            });
        }
    }

    /// 間隔が決まっているときだけ、最後に書き出してから間隔が空いたら`ping`を1つ送る（仕様の「`ping`」）。
    ///
    /// `startup`の`hello`が済むまでは送らない（`stale_session`で拒否される）。値が`None`の間は何もしない。
    /// 送信queueが満杯なら、次の周で再試行する。ACKは追跡し、結果に依らず再送も終了もしない（[`Disposition::NextInterval`]）。
    fn send_ping(&mut self, now_ms: u64) {
        let Some(interval) = self.ping_interval_ms else {
            return;
        };
        if !self.startup_complete() {
            return;
        }
        // 送信queueに積んだframeがあれば、それが書き出されるまで待つ（書き出しが印になる）。
        if self.session.pending_out() > 0 {
            return;
        }
        if let Some(last) = self.last_tx
            && now_ms.saturating_sub(last.at.0) < interval.get()
        {
            return;
        }
        match self.session.send(Message::Ping, now_ms) {
            Ok(id) => {
                // `ping`は必ず追跡対象に分類される。
                let tracked = self.peer.note_sent(id, Message::Ping, now_ms);
                debug_assert_eq!(tracked, Some(OutstandingKind::Ping));
                self.counters.ping_sent += 1;
                log::debug!("ping_queued id={id} pi_uptime_ms={now_ms}");
            }
            Err(SendError::Dropped) => log::debug!("pingの送信queueが満杯。次の周で再試行する"),
            // 停止は`step`が`Session`の状態から見る。
            Err(SendError::Stopped(_) | SendError::IdSpaceExhausted) => {}
            Err(err) => log::error!("pingを送れない: {err}"),
        }
    }

    fn send_speech(&mut self, now_ms: u64) {
        let Some((ref text, duration_ms, min_interval_ms)) = self.speech_pending else {
            return;
        };
        if !self.startup_complete()
            || !self.sync.is_ready()
            || self.speech_disabled
            || self.speech_in_flight.is_some()
        {
            return;
        }
        // `LocalSpeech`は候補を選んだ時刻を制限する。queue満杯などで送信が
        // 後ろへずれたときは、実際に送信queueへ入れた時刻からも間隔を保つ。
        if self
            .last_speech_sent_at
            .is_some_and(|sent_at| now_ms.saturating_sub(sent_at) < min_interval_ms.get())
        {
            return;
        }
        let message = Message::ShowText(ShowText {
            text: text.to_owned(),
            duration_ms,
        });
        // `deskcat_core::protocol`が仕様の「`show_text`」のbyte長と「Error code」の制御文字を一箇所で検査する。
        if let Err(err) = message.check_bounds() {
            self.speech_pending = None;
            self.speech_disabled = true;
            self.counters.show_text_input_faults += 1;
            log::error!("show_textの送信前検査に失敗した。独り言を止める: {err}");
            return;
        }
        match self.session.send(message.clone(), now_ms) {
            Ok(id) => {
                self.speech_pending = None;
                self.speech_in_flight = Some(id);
                self.last_speech_sent_at = Some(now_ms);
                let tracked = self.peer.note_sent(id, message, now_ms);
                debug_assert_eq!(tracked, Some(OutstandingKind::ShowText));
                self.counters.show_text_sent += 1;
            }
            Err(SendError::Dropped) => {
                log::debug!("show_textの送信queueが満杯。次の周で再試行する");
            }
            Err(SendError::Stopped(_) | SendError::IdSpaceExhausted) => {}
            Err(err) => {
                self.speech_pending = None;
                self.speech_disabled = true;
                self.counters.show_text_input_faults += 1;
                log::error!("show_textを送れない。独り言を止める: {err}");
            }
        }
    }
}
