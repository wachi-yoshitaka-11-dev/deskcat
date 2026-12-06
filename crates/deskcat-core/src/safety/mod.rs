//! Servoのhard limit強制とtrajectory limiting（Issue #19）。
//!
//! # このmoduleは境界値を持たない
//!
//! 可動域、速度、加速度、`単一commandの最大変化量`、`Neutral位置`、受理するmotion名は
//! **すべて呼び出し側から受け取る。**`docs/hardware/servo-safety-limits.md`の
//! `動作制限`表はこれらの行が`TBD`であり、`docs/governance/hardware-safety-policy.md`の
//! 節が無くなる前の版（`af993458`）の対応表が`サーボPWM、可動域、速度、加速度`を「一次資料または実測」の側へ置いていた
//! （今の同policyの`値の決め方`も、servoの可動域を5項目に効く値に挙げている）。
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
//! - 同じcommandの再送でmotionを二重に始めない層（[`MotionDedup`]。Issue #19の受け入れ条件4の
//!   うち、この層まで）。**このmoduleは履歴を実装しない。**`crate::protocol`の`DuplicateHistory`を
//!   使う側である
//! - 受信後のsession・duplicate・catalog判定（[`MotionDispatch`]）
//!
//! duplicate suppressionは、PR #251のときには当時の`deskcat-servo`の範囲外とし、共通の履歴型を
//! `deskcat-protocol`（今の`crate::protocol`）へ抽出する後続について「`PROTO-TBD-005` が未確定なうちは着手しない。」
//! としていた。理由は値を先取りしないことだった。Issue #12で`crates/deskcat-serial`（#903で`apps/deskcatd`の`serial`へ移した）の
//! `DuplicateHistory`が保持件数と保持期間を`DuplicatePolicy`として呼び出し側から受け取る形になり、
//! その理由は抽出しても守れるようになった。そこでIssue #19で、`DuplicateHistory`を
//! `deskcat-protocol`（今の`crate::protocol`。#903で移した）へ、hostとfirmwareで共用できるように移した。firmwareの`pi_link.rs`は
//! [`MotionDispatch`]を通して`MotionDedup`を呼ぶ。
//! `play_motion`の型は`crate::protocol`にあるが、受信と振り分けはfirmwareの`pi_link.rs`が行う。**このmoduleは履歴の実装を持たない**（`crate::protocol`の
//! `DuplicateHistory`を使う）
//!
//! 含まないもの:
//!
//! - `protocol validation`（`crates/deskcat-core`の`protocol`）
//! - `calibrated pulse conversion`と`hardware PWM`（calibration値が`TBD`、PWMは実機）
//! - `単位時間あたりの受理数`（`rate_limited`）と`実行中trajectoryの占有`の判定（`busy`の型[`Rejection::Busy`]はあるが、`Limiter::admit`は返さない）
//! - wireの`play_motion`の受信と振り分け。firmwareの`pi_link.rs`が行い、このmoduleは含まない
//!   （受け入れる名前と上限は未決である。Protocol §5.3と`PROTO-TBD-008`）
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
pub mod schedule;
pub mod sink;

pub use counters::{ClampReport, LimiterCounters};
pub use debug::{
    DEBUG_MOTION_TOKEN, DebugMotion, DebugParseError, MAX_DEBUG_LINE_BYTES, parse_debug_line,
};
pub use decimation::OutputDecimator;
pub use dedup::{DedupOutcome, MotionDedup};
pub use dispatch::{DebugRefusal, MotionDecision, MotionDispatch, MotionSession};
pub use limiter::{
    AdmittedTarget, Applied, CommandSource, Limiter, MotionCatalog, MotionRequest, Rejection,
    Setpoint,
};
pub use limits::{Cap, ControlPeriod, LimitsError, PositionRange, ServoLimits};
pub use link::{
    LinkVerdict, LinkWatch, RX_GAP_BIN_UPPER_MS, RX_GAP_BINS, RxGapStats, fail_safe_on_loss,
};
pub use schedule::TickSchedule;
pub use sink::{
    Drive, DriveOutcome, LimiterSink, MotionSink, PiMotion, StopLatch, admit_debug, admit_pi,
    drive_tick,
};
