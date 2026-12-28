//! Servoのhard limit強制とtrajectory limiting。
//!
//! # このmoduleは境界値を持たない
//!
//! 可動域、速度、加速度、`単一commandの最大変化量`、`Neutral位置`、受理するmotion名は
//! **すべて呼び出し側から受け取る。**`docs/hardware/servo-safety-limits.md`の
//! `動作制限`表はこれらの行が`TBD`であり、`docs/governance/hardware-safety-policy.md`の
//! `値の決め方`は、servoの可動域を5項目に効く値に挙げている。速度と加速度も`動作制限`表で`TBD`であり、一般値で埋めない。
//! 確定は`HW-TBD-010`／`011`／`020`と Issue #18 の calibration である。
//!
//! **[`Default`]を数値付きで実装しない。**[`MotionCatalog::empty`]と
//! [`LimiterCounters`]の`Default`は数値を選んでいない（前者は「何も受理しない」、
//! 後者は全counterが0）。
//!
//! # 呼び出し側の前提
//!
//! **[`Limiter::step`]を呼ぶ間隔は[`ControlPeriod`]で受け取り、範囲外はrejectする。**
//! doc で頼むのではなく検査で強制する。境界に速度を持って着いた状態では、必要な減速量が
//! 固定される一方で1 stepの減速量は`最大加速度 × 間隔`なので、**間隔が縮むと
//! `最大加速度`を守れなくなる**（危険なのは**小さくする**方向である）。
//!
//! 周期も許容変動幅も**呼び出し側から受け取る。**`動作制限`表に制御周期の行は無く、
//! ここで値を決めない。
//!
//! **許容幅の内側であれば、幅の広さによらず位置・速度・加速度の3つを保つ。**
//! 減速の上限を、幅が許す**最短**の間隔（1 stepで使える減速量）と**最長**の間隔
//! （1 stepで進みうる距離）の両方で保守側に見積もるためである。
//! 幅を広げると**違反ではなく遅さ**として現れる。
//! [`ClampReport::acceleration_bound_conceded`]が立つのは**この前提が破れたときだけ**である。
//!
//! # 範囲
//!
//! 含むもの:
//!
//! - `motion-name/target validation`と`hard range clamp or rejection`（[`Limiter::admit`]）
//! - `velocity and acceleration limiting`（[`Limiter::step`]）
//! - `state and clamp-counter report`のcounter（[`LimiterCounters`]、[`ClampReport`]）
//! - 同じcommandの再送や古いcommandでmotionを二重に始めない層（[`MotionDedup`]。現在sessionの`play_motion`で受けた最大の`id`を1つ持つ）
//! - 受信後のsession・duplicate・catalog判定（[`MotionDispatch`]）
//! - Piから受けたframeを受信の見張りと首へ伝える順序、`hello`のACKを首の停止まで待つこと（[`PiReceive`]）
//! - 1回の動きの時間の上限とその後の休み（[`RunGate`]）、点の列（[`MotionPlan`]）、それらと画面に触れているかで動かし・止める判断（[`ServoRunner`]）
//! - 異常で再起動した後はservoを動かさない判断（[`may_drive_after_reset`]）
//!
//! firmwareの`pi_link.rs`は[`MotionDispatch`]を通して`MotionDedup`を呼ぶ。
//! `play_motion`の型は`crate::protocol`にあるが、受信と振り分けはfirmwareの`pi_link.rs`が行う。
//!
//! 含まないもの:
//!
//! - `protocol validation`（`crates/deskcat-core`の`protocol`）
//! - `calibrated pulse conversion`と`hardware PWM`（calibration値が`TBD`、PWMは実機）
//! - wireの`play_motion`の受信と振り分け。firmwareの`pi_link.rs`が行い、このmoduleは含まない
//!   （受け入れる名前と上限は未決である。`PROTO-TBD-008`）
//! - servoの駆動、GPIO、通電に関わる一切
//!
//! # 例
//!
//! 値はすべて呼び出し側が渡す。**次の数値はdoc test用であり、正本の値ではない。**
//!
//! ```
//! use deskcat_core::safety::{
//!     Cap, CommandSource, ControlPeriod, Limiter, MotionCatalog, MotionRequest, PositionRange,
//!     ServoLimits,
//! };
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let position = PositionRange::new(-40.0, -30.0, 30.0, 40.0)?;
//! let limits = ServoLimits::new(
//!     position,
//!     0.0,
//!     Cap::new(20.0, 25.0, "max_velocity")?,
//!     Cap::new(40.0, 50.0, "max_acceleration")?,
//!     Cap::new(10.0, 12.0, "max_step")?,
//! )?;
//! // 制御周期と許容幅も呼び出し側が渡す。**この数値もdoc test用である。**
//! let period = ControlPeriod::new(0.02, 0.002)?;
//! let mut limiter = Limiter::new(limits, period, MotionCatalog::new(["doc-test-motion"]), 0.0)?;
//!
//! // hard boundの外はreject。
//! let refused = limiter.admit(&MotionRequest {
//!     name: "doc-test-motion",
//!     target: 100.0,
//!     source: CommandSource::Pi,
//! });
//! assert!(refused.is_err());
//!
//! // `承認値`とhard boundの間はclampして報告する。
//! let admitted = limiter.admit(&MotionRequest {
//!     name: "doc-test-motion",
//!     target: 35.0,
//!     source: CommandSource::Pi,
//! })?;
//! assert!(admitted.clamped());
//! assert_eq!(admitted.target(), 30.0);
//! assert_eq!(limiter.counters().clamped_position, 1);
//! # Ok(())
//! # }
//! ```

pub mod counters;
pub mod debug;
pub mod decimation;
pub mod dedup;
pub mod dispatch;
pub mod drain;
pub mod limiter;
pub mod limits;
pub mod link;
pub mod motion_plan;
pub mod pi_receive;
pub mod reset_gate;
pub mod run_gate;
pub mod servo_control;
pub mod servo_mailbox;
pub mod servo_runner;
pub mod sink;

pub use counters::{ClampReport, LimiterCounters};
pub use debug::{
    DEBUG_MOTION_TOKEN, DebugMotion, DebugParseError, MAX_DEBUG_LINE_BYTES, parse_debug_line,
};
pub use decimation::OutputDecimator;
pub use dedup::{DedupOutcome, MotionDedup};
pub use dispatch::{
    DebugRefusal, MotionDecision, MotionDispatch, MotionSession, stop_on_new_session,
};
pub use limiter::{
    AdmittedTarget, Applied, CommandSource, Limiter, MotionCatalog, MotionRequest, Rejection,
    Setpoint,
};
pub use limits::{Cap, ControlPeriod, LimitsError, PositionRange, ServoLimits};
pub use link::{
    LinkVerdict, LinkWatch, RX_GAP_BIN_UPPER_MS, RX_GAP_BINS, RxGapStats, fail_safe_on_loss,
};
pub use motion_plan::{MotionPlan, OutputTiming, Waypoint, check_command_delta, overshoot};
pub use pi_receive::{HelloReceived, PiReceive, ServoSession};
pub use reset_gate::may_drive_after_reset;
pub use run_gate::{RunGate, RunLimits, is_run_shorter_than_link_loss};
pub use servo_control::{
    HeldEvent, LinkLost, ServoControl, ServoCounts, ServoReport, SessionChange, ShareMailbox,
    TickFailed,
};
pub use servo_mailbox::{ServoCommand, ServoMailbox, ServoStatus, Ticket, wait_for};
pub use servo_runner::{Ended, HoldLimits, RunEnd, ServoPort, ServoRunner, Touch};
pub use sink::{
    Drive, DriveOutcome, LimiterSink, MotionSink, PiMotion, PlanRequest, PlayLimits, StopLatch,
    admit_debug, admit_pi, drive_tick,
};
