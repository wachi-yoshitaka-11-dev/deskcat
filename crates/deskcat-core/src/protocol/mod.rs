//! DeskCatのESP32–Raspberry Pi wire protocolの型、検証、共有conformance fixture。
//!
//! wire仕様の正本は`docs/protocol/esp32-pi-protocol.md`である。このmoduleは仕様を
//! 置き換えない。仕様がDraftである間、`v: 1`が一致してもwire互換は保証されず、
//! 互換の根拠は共有fixtureの一致である（§11、§12.1）。
//!
//! # 範囲
//!
//! 含むもの:
//!
//! - envelope（§3）と最小message type（`boot`、`hello`、`ping`、
//!   `get_status`、`status`、`ack`）、および`set_expression`、
//!   `show_text`、`head_touched`、`tapped`、`lifted`、`environment`、
//!   `play_motion`、`shaken`。含めないtypeと
//!   その理由は[`message`]のmodule docにある
//! - error code（§7）と、それを計上するcounterへの対応付け
//! - 1 lineのdecodeとencode、および検証順序
//! - byte列からlineを組み立てる上限付きreceiver（§8手順1〜6）。
//!   分割受信、1回のreadに含まれる複数line、CRLF、invalid UTF-8の分類、
//!   oversize行の破棄と上限付きprefixからのidentity復元を含む
//! - 共有conformance fixture（`crates/deskcat-core/tests/fixtures/`）
//! - 現在sessionのduplicate履歴（§8手順8、§9、[`duplicate`]）。保持件数と保持期間
//!   （`PROTO-TBD-005`）は[`DuplicatePolicy`]として呼び出し側から受け取り、値を持たない
//! - ESP32 が持つ Pi peer の session の判定（`hello`・`ping`・`get_status`の受理、[`pi_session`]）
//!
//! 含まないもの:
//!
//! - serial deviceのopen、read／write、切断と再接続
//! - Pi 側が持つ ESP32 peer の session state（`apps/deskcatd`の`serial`）、受理budget
//! - hardwareに依存する値と処理
//!
//! duplicate履歴は、host（`apps/deskcatd`の`serial`）とfirmware（`crate::safety`経由）が同じ実装を使うために、
//! このmoduleに置く。保持件数と保持期間は呼び出し側から受け取るので、`PROTO-TBD-005`の値を先取りしない。
//! **履歴をいつ照会し、いつ破棄するか（session state）は、所有者（`apps/deskcatd`の`serial`の
//! `PeerSession`、firmwareのsession）が持つ。**
//!
//! # 例
//!
//! ```
//! use deskcat_core::protocol::{Message, decode_line};
//!
//! let line = r#"{"v":1,"sid":90312,"id":907,"ts_ms":54000,"type":"ping","payload":{}}"#;
//! let frame = decode_line(line).expect("valid line");
//!
//! assert_eq!(frame.envelope.identity(), (90312, 907));
//! assert!(matches!(frame.message, Message::Ping));
//! ```
//!
//! 分類済みerrorで失敗する例:
//!
//! ```
//! use deskcat_core::protocol::{ErrorCode, decode_line};
//!
//! let line = r#"{"v":2,"sid":1,"id":1,"ts_ms":0,"type":"nope","payload":{}}"#;
//! let err = decode_line(line).expect_err("unsupported version");
//!
//! // `v`の判定はtypeの解決より先である（§5.1の手順2と3）。
//! assert_eq!(err.code(), ErrorCode::UnsupportedVersion);
//! assert_eq!(err.counter_field(), Some("unsupported_versions"));
//! ```

pub mod decode;
pub mod duplicate;
pub mod envelope;
pub mod error;
pub mod framing;
pub mod limits;
pub mod message;
pub mod pi_session;
pub mod prefix;
pub mod receiver;

pub use decode::{decode_line, encode_line};
pub use duplicate::{DuplicateHistory, DuplicatePolicy, DuplicatePolicyError, Lookup};
pub use envelope::{Envelope, Frame};
pub use error::{DecodeError, ErrorCode};
pub use framing::{Framed, LineFramer, Progress};
pub use message::{
    Ack, AckStatus, Boot, DisplayStatus, Environment, ExpressionName, FiniteF32, HeadTouched,
    Hello, HelloReason, Lifted, LimiterStatus, Message, PlayMotion, ProtocolCounters, SensorStatus,
    ServoStatus, SetExpression, ShowText, Status,
};
pub use pi_session::{HelloHandled, HelloOutcome, PiRejection, PiSession};
pub use prefix::{PrefixEnvelope, recover_identity};
pub use receiver::{Cause, LineReceiver, Outcome, Received, Rejection};
