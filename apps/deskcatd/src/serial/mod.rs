//! Host側のserial session（#903で`crates/deskcat-serial`から移した）。
//!
//! wire仕様の正本は`docs/protocol/esp32-pi-protocol.md`である。message型、検証、
//! 上限付きline受信は[`deskcat_core::protocol`]が持ち、**このmoduleは再実装しない。**
//!
//! # 範囲
//!
//! 含むもの:
//!
//! - port名とbaudをsecretではなく設定として扱う型（[`SerialConfig`]）
//! - byte列を運ぶ層の境界（[`Transport`]）とI/O errorの分類（[`IoDisposition`]）
//! - 上限のある送信queue（[`Outbox`]）。溢れは明示的にdropしてcounterへ計上する
//! - 送信側の`id`採番（[`IdAllocator`]）。仕様§3の`PROTO-TBD-003`をそのまま実装する
//! - 接続stateとcounter（[`Session`]）。partial I/O、切断の観測、
//!   再接続の上限とrate limitを含む
//! - 実serial portの上で[`Transport`]を満たす型（[`SerialDevice`]）。
//!   `serial2`を使ってportを開き、切断のerrnoと読みのtimeoutを契約どおりに正規化する
//! - ESP32 peer sessionの状態（[`PeerSession`]）。`boot`のsession遷移、duplicate履歴、
//!   `hello`／`boot`以外の`stale_session`判定、Piが送った要求への応答の相関
//!   （[Issue #12]、`apps/deskcatd/src/serial/peer.rs`）
//! - 現在sessionのduplicate履歴（[`DuplicateHistory`]）。保持件数と保持期間
//!   （`PROTO-TBD-005`）は[`DuplicatePolicy`]として呼び出し側から受け取る。
//!   **定義は`crates/deskcat-core/src/protocol/duplicate.rs`にある**（Issue #19で、hostとfirmwareが
//!   共用するために移した）。[`duplicate`]はそのmoduleのre-exportであり、以前のpathを保つ
//! - [`Session`]と[`PeerSession`]をまたいだ受信と送信の判断（[`handle_frame`]、
//!   [`handle_boot`]、[`retry_due_requests`]）。受信frameの振り分け（`ack`の相関、
//!   `status`の受理、現在sessionのeventの受け渡し）、`boot`確立後の`get_status`送出（§10.1 step1〜4）と、
//!   ACK timeoutした要求の同一`id`再送（§9）に限る
//!   （`apps/deskcatd/src/serial/coordinator.rs`）
//!
//! 含まないもの:
//!
//! - **実portを開いての確認。**このmoduleの検証はhost（VM）上であり、擬似端末
//!   （`SerialPort::pair`）までである。実機でのdevice名の確定（Pi側は`/dev/serial0`を使う。
//!   Piでは`ttyAMA0`を指すことを確かめた（`docs/hardware/experiment-log.md`の`EXP-020`）。
//!   開けることとUARTでの通信は確かめていない。`docs/hardware/gpio-assignment.md`の`Pi側の設定`）と、実機での
//!   read／write、切断、再接続、partial I/Oの確認は[Issue #11]の後半に残る
//! - **domain動作。**感情、性格、行動判断、独り言はこのmoduleに入らない。
//!   §10.1 step6（実際のstateとdesired stateの比較）とstep7（安全な状態設定command
//!   の送出）も、「望ましい状態」がdomainの概念であるため同じ理由で含まない
//! - **単位時間あたりの受理上限、session遷移budget、cooldown。**`PROTO-TBD-012`が
//!   未確定であり、値を推測しない。[`PeerSession`]はこれらのbudgetに依存しない
//!   部分だけを扱う（`peer`モジュールのdoc参照）
//! - **serial portを開き直しただけの状態同期**（§10.2、`hello(reason: port_reopen)`
//!   経由）。§10.1（ESP32再起動）とは別の経路であり、2026-09-21時点でこれを要求する
//!   受け入れ条件はどのopen Issueにも無い（[Issue #12]の本文に観測として記録した）
//!
//! # 暫定値について
//!
//! 再接続の回数上限とbackoff、送信queueの容量は**設定parameterとして受け取る。**
//! [`ReconnectPolicy::provisional`]と[`SerialConfig::DEFAULT_OUTBOX_CAPACITY`]が
//! 返す値は**暫定であり、確定値ではない。**正本は`PROTO-TBD-012`と`PROTO-TBD-017`で、
//! いずれも負荷試験・reconnect試験待ちである。[`RetryPolicy::provisional`]の
//! `ack_timeout`も同様に暫定であり、正本は`PROTO-TBD-004`である。**`max_retries`は
//! 確定値であり暫定ではない**（`RetryPolicy`のdoc参照）。
//!
//! # 例
//!
//! ```
//! use deskcat_core::protocol::{Hello, HelloReason, Message};
//! use deskcatd::serial::{ConnectionState, SerialConfig, Session};
//!
//! // port名とbaudは呼び出し側が渡す。既定値を持たせない。
//! let config = SerialConfig::new("/dev/example", 115_200).expect("設定は妥当である");
//! let mut session = Session::new(config, 90_312);
//!
//! assert_eq!(session.state(), ConnectionState::Disconnected);
//! session.note_connected();
//!
//! let hello = Message::Hello(Hello {
//!     host: "deskcatd".to_owned(),
//!     version: "0.1.0".to_owned(),
//!     reason: HelloReason::Startup,
//! });
//! let id = session.send(hello, 40).expect("queueへ入る");
//! assert_eq!(id, 1);
//! ```
//!
//! [Issue #11]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/11
//! [Issue #12]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/12

pub mod config;
pub mod coordinator;
pub mod device;
/// `deskcat_core::protocol::duplicate`のre-export（Issue #19で移した。以前のpathを保つ）。
pub use deskcat_core::protocol::duplicate;
pub mod ids;
pub mod outbox;
pub mod peer;
pub mod session;
pub mod transport;

pub use config::{ConfigError, DuplicatePolicy, ReconnectPolicy, RetryPolicy, SerialConfig};
pub use coordinator::{Received, RetryOutcome, handle_boot, handle_frame, retry_due_requests};
pub use device::SerialDevice;
pub use duplicate::{DuplicateHistory, Lookup};
pub use ids::{IdAllocator, IdSpaceExhausted};
pub use outbox::{Enqueued, Outbox};
pub use peer::{
    AcceptedStatus, BootHandled, BootOutcome, CorrelatedAck, OutstandingAction, OutstandingKind,
    PeerCounters, PeerRejection, PeerSession,
};
pub use session::{ConnectionState, Pump, SendError, Session, SessionCounters, StopReason};
pub use transport::{IoDisposition, Transport};
