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
//! - envelope（§3）とIssue #4が承認した最小message type（`boot`、`hello`、`ping`、
//!   `get_status`、`status`、`ack`）、およびIssue #527で足したtype（`set_expression`、
//!   `show_text`、`head_touched`、`tapped`、`lifted`、`environment`）、およびIssue #19で足した
//!   `play_motion`、およびIssue #685で足した`shaken`。含めないtypeと
//!   その理由は[`message`]のmodule docにある
//! - error code（§7）と、それを計上するcounterへの対応付け
//! - 1 lineのdecodeとencode、および検証順序
//! - byte列からlineを組み立てる上限付きreceiver（§8手順1〜6、Issue #10）。
//!   分割受信、1回のreadに含まれる複数line、CRLF、invalid UTF-8の分類、
//!   oversize行の破棄と上限付きprefixからのidentity復元を含む
//! - 共有conformance fixture（`crates/deskcat-core/tests/fixtures/`）
//! - 現在sessionのduplicate履歴（§8手順8、§9、[`duplicate`]）。保持件数と保持期間
//!   （`PROTO-TBD-005`）は[`DuplicatePolicy`]として呼び出し側から受け取り、値を持たない
//!
//! 含まないもの:
//!
//! - serial deviceのopen、read／write、切断と再接続（Issue #11）
//! - session state、受理budget、遷移cooldown（Issue #12）
//! - hardwareに依存する値と処理
//!
//! duplicate履歴は、当初Issue #12が`crates/deskcat-serial`（host専用。#903で`apps/deskcatd`の`serial`へ移した）に作り、当時の`deskcat-protocol`（今のこのmodule）の
//! 範囲外としていた。Issue #19で、host（当時の`deskcat-serial`）とfirmware（`deskcat-servo`経由。#903で`crate::safety`へ移した）が
//! 同じ実装を使うために、`deskcat-protocol`へ移した。#12が`DuplicateHistory`を、保持件数と保持期間を
//! 呼び出し側から受け取る形にしていたため、`PROTO-TBD-005`の値を先取りせずに移せる。
//! **履歴をいつ照会し、いつ破棄するか（session state）は、引き続き所有者（`apps/deskcatd`の`serial`の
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
pub use prefix::{PrefixEnvelope, recover_identity};
pub use receiver::{Cause, LineReceiver, Outcome, Received, Rejection};
