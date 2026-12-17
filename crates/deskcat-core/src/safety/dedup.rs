//! 同じcommandの再送や古いcommandでmotionを二重に始めない層。
//!
//! # 範囲
//!
//! [`MotionDedup::admit_once`]は、現在のsessionの`play_motion`で受けた最大の`id`（high-water mark）を1つ持ち、
//! それより大きい`id`のときだけ`admit`を呼ぶ。`id`が最大以下なら`admit`を呼ばず、`duplicate_expired`で拒む。
//! `admit`の結果は**`Ok`でも`Err`でも**最大の`id`を進める（拒否を再送で二重に数えないため）。
//! Piは`play_motion`を再送しないので、同じ`id`が届くのは遅れた行か重複した行である。前の結果は返さない。
//!
//! **wireの`play_motion`の受信と振り分けは含まない。**それはfirmwareの`pi_link.rs`が行い、
//! [`crate::safety::MotionDispatch`]がcatalogを引いてから`admit`のclosureを呼ぶ。
//!
//! # 所有者との分担
//!
//! keyは`id`だけである。**`sid`が現在のsessionであることの照合と、session遷移を確定した
//! ときの[`MotionDedup::clear`]は、所有者が行う**。

use crate::protocol::ErrorCode;

use crate::safety::limiter::Rejection;

/// [`MotionDedup::admit_once`]の結果。
///
/// **`#[non_exhaustive]`にしない。**別のcrate（firmware）の`match`が網羅的であることを保ち、
/// 種類を足したときにcompileで止めるためである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DedupOutcome {
    /// 最大より大きい`id`だった。`admit`を1回呼び、その結果を返した。
    Admitted(Result<(), Rejection>),
    /// 最大以下の`id`だった。`admit`を呼ばずに拒んだ（`duplicate_expired`）。
    NotNewer,
}

impl DedupOutcome {
    /// 相手へ返すerror code。成功なら`None`。
    #[must_use]
    pub const fn code(self) -> Option<ErrorCode> {
        match self {
            Self::Admitted(Ok(())) => None,
            Self::Admitted(Err(rejection)) => Some(rejection.code()),
            Self::NotNewer => Some(ErrorCode::DuplicateExpired),
        }
    }
}

/// 現在のsessionの`play_motion`で受けた最大の`id`を持ち、`admit`を新しい`id`でだけ呼ぶ（module doc参照）。
#[derive(Debug, Default)]
pub struct MotionDedup {
    highest: Option<u32>,
}

impl MotionDedup {
    /// まだ`id`を受けていない状態で作る。
    #[must_use]
    pub const fn new() -> Self {
        Self { highest: None }
    }

    /// `id`が最大より大きければ`admit`を1回だけ呼び、最大を`id`へ進める（module doc参照）。
    ///
    /// `admit`が値（`Limiter::admit`の[`crate::safety::AdmittedTarget`]など）を返す場合は、
    /// 呼び出し側がclosureの中で受け取る。
    pub fn admit_once(
        &mut self,
        id: u32,
        admit: impl FnOnce() -> Result<(), Rejection>,
    ) -> DedupOutcome {
        if self.highest.is_some_and(|highest| id <= highest) {
            return DedupOutcome::NotNewer;
        }
        self.highest = Some(id);
        DedupOutcome::Admitted(admit())
    }

    /// 最大の`id`を戻す。**所有者が、新しいsessionを確立したときだけ呼ぶ。**
    pub const fn clear(&mut self) {
        self.highest = None;
    }
}
