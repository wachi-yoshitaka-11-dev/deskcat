//! 1つのmotionの点の列（`sway`の行って戻る全部など）。
//!
//! **角度も時間も持たない。**点は呼び出し側が渡す（`PROTO-TBD-008`と`HW-TBD-010`の後）。
//! 次の点へ移る時は、servoが着いたかでなく時間で決める。着いたかは分からず、`Limiter`の位置で
//! 決めると「着いた」の幅という値が増えるためである。

use crate::safety::{Rejection, RunLimits, ServoLimits};

/// 点の1つ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Waypoint {
    /// 目標（command単位）。
    pub target: f32,
    /// この点を目標にしておく時間（ms）。過ぎたら次の点へ移る。**時間の上限ではない**
    /// （上限は列の全体に[`RunLimits`]が掛ける）。
    ///
    /// **短すぎると、この点は一度も出力されない。**出力の口は`tick`を間引くので、値を決めるときに出力の間隔より長くする。
    /// ここでは確かめない（このmoduleは間隔を知らない）。
    pub dwell_ms: u32,
}

/// 名前つきの点の列。空でなく、どの点も有限で、時間が0でないことを[`MotionPlan::new`]が確かめる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionPlan {
    name: &'static str,
    points: &'static [Waypoint],
}

impl MotionPlan {
    /// 列を作る。空、有限でない目標、0の時間があれば`None`。
    #[must_use]
    pub fn new(name: &'static str, points: &'static [Waypoint]) -> Option<Self> {
        let valid = !points.is_empty()
            && points
                .iter()
                .all(|point| point.target.is_finite() && point.dwell_ms > 0);
        valid.then_some(Self { name, points })
    }

    /// motion名。
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.name
    }

    /// 最初の点。
    #[must_use]
    pub fn first(self) -> Waypoint {
        self.points[0]
    }

    /// `repeat`回繰り返すとした、`index`番目（0始まり）の点。終わりの後は`None`。
    #[must_use]
    pub fn point(self, index: u64, repeat: u32) -> Option<Waypoint> {
        let len = self.points.len() as u64;
        if index / len >= u64::from(repeat) {
            return None;
        }
        usize::try_from(index % len)
            .ok()
            .and_then(|index| self.points.get(index))
            .copied()
    }

    /// 全体の時間（ms）。`u64`を超えるなら`None`。
    #[must_use]
    pub fn total_ms(self, repeat: u32) -> Option<u64> {
        self.points
            .iter()
            .try_fold(0_u64, |sum, point| {
                sum.checked_add(u64::from(point.dwell_ms))
            })?
            .checked_mul(u64::from(repeat))
    }

    /// 動き出す前に、列の全部を確かめる。`from`は最後に指令した位置。
    ///
    /// 変化は点と点の間で測る。前の点へ着く前に次の点へ移れば、実際の位置からの変化はこれより大きくなりうる
    /// （そのときも、`Limiter::step`の1 stepごとの制限は効く）。
    ///
    /// # Errors
    ///
    /// - `repeat`が0（[`Rejection::PlayOutOfRange`]）
    /// - hard boundの外の点（[`Rejection::TargetOutOfHardRange`]）
    /// - 前の点（最初の点は`from`）からの変化が`単一commandの最大変化量`を超える点
    ///   （[`Rejection::CommandDeltaTooLarge`]）
    /// - 最初の点からの変化が、同じ上限から[`overshoot`]を引いた値を超える点（同じcode）。どこで止まっても、
    ///   同じ列を始め直せるようにする（繰り返しで最後から最初へ戻る変化も、これに含まれる）。
    ///   [`overshoot`]が上限より大きい制限の組では、どの列も拒む。
    ///   別の列や1点の指示が止めた所からは確かめない。列を決めるときに見込む
    /// - 全体の時間が上限**以上**（[`Rejection::RunTooLong`]）。列の終わりが、必ず上限より前に来るようにする
    pub fn check(
        self,
        from: f32,
        repeat: u32,
        limits: &ServoLimits,
        run: RunLimits,
    ) -> Result<(), Rejection> {
        if repeat == 0 {
            return Err(Rejection::PlayOutOfRange);
        }
        let first = self.first().target;
        let reach = limits.max_step().approved() - overshoot(limits);
        let mut previous = from;
        for point in self.points {
            if !limits.position().within_hard(point.target) {
                return Err(Rejection::TargetOutOfHardRange);
            }
            check_command_delta(previous, point.target, limits)?;
            if (point.target - first).abs() > reach {
                return Err(Rejection::CommandDeltaTooLarge);
            }
            previous = point.target;
        }
        match self.total_ms(repeat) {
            Some(total) if total < u64::from(run.max_on_ms()) => Ok(()),
            _ => Err(Rejection::RunTooLong),
        }
    }
}

/// `Limiter`が目標を行き過ぎる距離の上限（command単位）。`最大速度`から`最大加速度`で止まるまでの距離である。
///
/// `Limiter::step`は、位置範囲の端の手前では減速を始めるが、目標の手前では始めない。目標を過ぎた後は毎step減速する。
/// stepの刻みで進む距離は、連続時間の`v^2 / (2a)`を超えない。
#[must_use]
pub fn overshoot(limits: &ServoLimits) -> f32 {
    let velocity = limits.max_velocity().approved();
    velocity * velocity / (2.0 * limits.max_acceleration().approved())
}

/// 指令1回の変化の**合計**が、`単一commandの最大変化量`の`承認値`以下か。
///
/// `Limiter::step`の同じ名前の制限は1 stepごとなので、指令全体の大きさは止めない。
/// `target`が有限でなければ通す（`Limiter::admit`が[`Rejection::NonFiniteTarget`]で拒む）。
///
/// # Errors
///
/// 超えていれば[`Rejection::CommandDeltaTooLarge`]。
pub fn check_command_delta(from: f32, target: f32, limits: &ServoLimits) -> Result<(), Rejection> {
    if target.is_finite() && (target - from).abs() > limits.max_step().approved() {
        return Err(Rejection::CommandDeltaTooLarge);
    }
    Ok(())
}
