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
    /// この点を最初に出力してから、次の点へ移るまでの時間（ms）。**時間の上限ではない**
    /// （上限は列の全体に[`RunLimits`]が掛ける）。**着くのに足りるかは確かめない**ので、値を決めるときに見込む。
    pub dwell_ms: u32,
}

/// 出力の口が新しい位置を出す間隔と、出した後に落ち着くまでの時間。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputTiming {
    /// 新しい位置を出す間隔の最大（ms）。`tick`を間引くなら、間引いた後の間隔。
    pub interval_ms: u32,
    /// 新しい位置を出してから、待たされずに止められるまでの時間（ms）。
    pub settle_ms: u32,
}

impl OutputTiming {
    /// `points`個の点を動かすときに、点の時間のほかに要る時間（ms）。点ごとの最初の出力までの待ち、動き始めの
    /// 時刻の基準を取る`tick`の分（間隔1つ分で見る）、終わりの[`OutputTiming::settle_ms`]の和。
    /// **main loopの遅れは含まない**（遅れて収まらなければ、時間の上限が切る）。
    #[must_use]
    pub fn overhead_ms(self, points: u64) -> u64 {
        points
            .saturating_add(1)
            .saturating_mul(self.interval_ms.into())
            .saturating_add(self.settle_ms.into())
    }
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
    /// - 全体の時間と[`OutputTiming::overhead_ms`]の和が上限**以上**（[`Rejection::RunTooLong`]）。遅れが無ければ、
    ///   列の終わりが必ず上限より前に来るようにする
    pub fn check(
        self,
        from: f32,
        repeat: u32,
        limits: &ServoLimits,
        run: RunLimits,
        timing: OutputTiming,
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
            // `reach`が数でない（速度と加速度の上限がどちらも0の）ときも拒む。
            let within_reach = (point.target - first).abs() <= reach;
            if !within_reach {
                return Err(Rejection::CommandDeltaTooLarge);
            }
            previous = point.target;
        }
        let outputs = (self.points.len() as u64).saturating_mul(repeat.into());
        let overhead = timing.overhead_ms(outputs);
        match self.total_ms(repeat) {
            Some(total) if total.saturating_add(overhead) < u64::from(run.max_on_ms()) => Ok(()),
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
/// 上限が1 stepあたりか1 commandあたりかは正本が決めておらず、両方に使うのは実装の選択である。
/// 測るのは目標までの1区間で、行き過ぎ（[`overshoot`]）も、列の区間を足した長さも含まない。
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
