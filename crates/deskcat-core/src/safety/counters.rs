//! Clampとrejectionのcounter（受け入れ条件5）。
//!
//! # Protocol counterではない
//!
//! [`crate::protocol::ProtocolCounters`]を流用しない。同型に**clampを数えるfieldは無く**、
//! Protocolのcounter対応表もclamp用のfieldを定義していない。
//! 追加すればwire schemaの変更になり、正本は`docs/protocol/esp32-pi-protocol.md`である。
//! **このmoduleでwire schemaを変えない。**
//! wireの`status.servo.limiter`（`crate::protocol::LimiterStatus`）は`ProtocolCounters`とは別の型で、
//! このmoduleは`From<LimiterCounters>`で変換だけを持つ。
//!
//! `firmware/esp32/src/health.rs`が`overrun_ticks`などを「Protocol counterではない」と
//! 明記して別に持っているのと同じ形である。
//!
//! # rejectionはwire error codeへ対応づく
//!
//! clampと違い、rejectionはProtocolが既にcodeを定めている。
//! [`Rejection::code`]がその対応を持つ。ここではcodeごとに分けて数える。
//!
//! # 飽和
//!
//! すべて`u32`で、`saturating_add`で加算する。wrapさせない。wrapすると
//! 「clampが起きていない」と読める値へ戻り、安全側の判断ができなくなる。
//! 幅と飽和時の扱いの正本は`PROTO-TBD-006`であり、**このmoduleでは決めない。**
//! ここで`u32`を採るのは[`crate::protocol::ProtocolCounters`]の各fieldに揃えるためである。

use crate::protocol::ErrorCode;

use crate::safety::Rejection;

/// 1回のstepで作用した制限。
///
/// `servo-safety-limits.md`の`Command処理`が
/// 「有効なtargetを保守的にclampした場合は、machine-readableなstatusまたはeventで
/// 報告する」と定めている。**その報告の中身がこの型である。**
/// [`LimiterCounters`]が累計、この型が単発のeventに対応する。
// clampの種類ごとに独立したflagを持つ。まとめると「どの制限が効いたか」が
// 報告から落ち、`Command処理`が要求する machine-readable な報告にならない。
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClampReport {
    /// 位置を`承認値`の位置範囲へ収めた。
    ///
    /// 立つ箇所が2つある。**どちらも「位置を承認値の範囲へ収めた」ことを表すので、
    /// 同じflagと同じcounterで数える。**
    ///
    /// - `Limiter::admit`が、hard boundの内側にある要求targetを`承認値`の範囲へ収めたとき
    /// - `Limiter::step`の最後の安全網が、算出した位置を`承認値`の範囲へ収めたとき。
    ///   位置境界へ向けた減速が効いていれば、こちらは作用しない
    pub position: bool,
    /// 1 stepの変化量を`単一commandの最大変化量`へ収めた。
    pub step: bool,
    /// 速度を`最大速度`へ収めた。
    pub velocity: bool,
    /// 位置境界へ向けた減速のために速度を制限した。
    ///
    /// `最大加速度`のまま減速して`承認値`の位置範囲の内側で止まれる速度が上限である。
    /// [`Self::velocity`]と分けているのは、上限の出どころが違うためである
    /// （`最大速度`ではなく、残り距離と`最大加速度`から決まる）。
    pub braking: bool,
    /// 加速度を`最大加速度`へ収めた。
    pub acceleration: bool,
    /// **立ったら実装の前提が破れている。**
    ///
    /// `Limiter::step`は減速の上限を、契約が許す**最短**の間隔（1 stepで確実に使える
    /// 減速量）と**最長**の間隔（1 stepで進みうる距離）で見積もる。実際の間隔が
    /// [`ControlPeriod`]の許容幅のどこに来ても見積もりより楽になるため、
    /// **境界へ速度を持ち越さず、位置clampが発火せず、`最大加速度`も破れない。**
    /// `tests/safety_trajectory.rs`の許容幅11通り×49,440 stepのtestで、
    /// **この flag は1度も立たなかった。**
    ///
    /// **したがって、これは「起きないはずのこと」の検出器である。**立った場合は
    /// 見積もりの前提が成り立っていない。counterを消さずに残してあるのはそのためで、
    /// 通常の運用で数えるためではない。
    ///
    /// **なお、立った場合でも位置の bound は破っていない。**位置と加速度が両立しない
    /// ときに譲るのは加速度の側だけである（機構への押し付けは安全要件5項目の
    /// 「servoの持続的拘束」に直接効く）。
    ///
    /// [`ControlPeriod`]: crate::safety::ControlPeriod
    pub acceleration_bound_conceded: bool,
}

impl ClampReport {
    /// このstepで制限が何か作用したか。
    ///
    /// **[`Self::acceleration_bound_conceded`]も含める。**clampではないが、
    /// 「制限が関与した step」として報告する対象は同じだからである。
    /// clampの累計だけが要る場合は[`LimiterCounters::total_clamps`]を使う
    /// （そちらは譲りを含めない）。
    #[must_use]
    pub const fn any(self) -> bool {
        self.position
            || self.step
            || self.velocity
            || self.braking
            || self.acceleration
            || self.acceleration_bound_conceded
    }
}

/// Clampとrejectionの累計。
///
/// **module docのとおりProtocol counterではない。**
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LimiterCounters {
    /// `承認値`の位置範囲へclampした回数。[`ClampReport::position`]の累計である。
    pub clamped_position: u32,
    /// `単一commandの最大変化量`へclampした回数。
    pub clamped_step: u32,
    /// `最大速度`へclampした回数。
    pub clamped_velocity: u32,
    /// 位置境界へ向けた減速のために速度を制限した回数。
    pub clamped_braking: u32,
    /// `最大加速度`へclampした回数。
    pub clamped_acceleration: u32,
    /// `最大加速度`を守れず位置の bound を優先した回数。
    ///
    /// **0 以外になったら実装の前提が破れている**（[`ClampReport::acceleration_bound_conceded`]）。
    /// **clamp counterではない。**[`Self::total_clamps`]に含めない。
    pub acceleration_bound_conceded: u32,
    /// `invalid_payload`でrejectした回数。
    pub rejected_invalid_payload: u32,
    /// `out_of_range`でrejectした回数。
    pub rejected_out_of_range: u32,
}

impl LimiterCounters {
    /// 1回のstepのclampを累計へ加える。
    pub fn record_clamps(&mut self, report: ClampReport) {
        if report.position {
            self.clamped_position = self.clamped_position.saturating_add(1);
        }
        if report.step {
            self.clamped_step = self.clamped_step.saturating_add(1);
        }
        if report.velocity {
            self.clamped_velocity = self.clamped_velocity.saturating_add(1);
        }
        if report.braking {
            self.clamped_braking = self.clamped_braking.saturating_add(1);
        }
        if report.acceleration {
            self.clamped_acceleration = self.clamped_acceleration.saturating_add(1);
        }
        if report.acceleration_bound_conceded {
            self.acceleration_bound_conceded = self.acceleration_bound_conceded.saturating_add(1);
        }
    }

    /// rejectを、対応するwire error codeごとに数える。[`Rejection::Busy`]と[`Rejection::TouchUnavailable`]は数えない。
    pub fn record_rejection(&mut self, rejection: Rejection) {
        match rejection.code() {
            ErrorCode::Busy | ErrorCode::HardwareUnavailable => {}
            ErrorCode::OutOfRange => {
                self.rejected_out_of_range = self.rejected_out_of_range.saturating_add(1);
            }
            _ => {
                self.rejected_invalid_payload = self.rejected_invalid_payload.saturating_add(1);
            }
        }
    }

    /// fieldごとの和。飽和加算する。`Limiter`を作り直しても累計を減らさないために使う。
    ///
    /// **全fieldを分解して書く**（fieldを足したら、ここがcompileできなくなる）。
    #[must_use]
    pub const fn saturating_add(self, other: Self) -> Self {
        let Self {
            clamped_position,
            clamped_step,
            clamped_velocity,
            clamped_braking,
            clamped_acceleration,
            acceleration_bound_conceded,
            rejected_invalid_payload,
            rejected_out_of_range,
        } = other;
        Self {
            clamped_position: self.clamped_position.saturating_add(clamped_position),
            clamped_step: self.clamped_step.saturating_add(clamped_step),
            clamped_velocity: self.clamped_velocity.saturating_add(clamped_velocity),
            clamped_braking: self.clamped_braking.saturating_add(clamped_braking),
            clamped_acceleration: self
                .clamped_acceleration
                .saturating_add(clamped_acceleration),
            acceleration_bound_conceded: self
                .acceleration_bound_conceded
                .saturating_add(acceleration_bound_conceded),
            rejected_invalid_payload: self
                .rejected_invalid_payload
                .saturating_add(rejected_invalid_payload),
            rejected_out_of_range: self
                .rejected_out_of_range
                .saturating_add(rejected_out_of_range),
        }
    }

    /// clamp counterの合計。飽和加算する。
    #[must_use]
    pub const fn total_clamps(&self) -> u32 {
        self.clamped_position
            .saturating_add(self.clamped_step)
            .saturating_add(self.clamped_velocity)
            .saturating_add(self.clamped_braking)
            .saturating_add(self.clamped_acceleration)
    }

    /// rejection counterの合計。飽和加算する。
    #[must_use]
    pub const fn total_rejections(&self) -> u32 {
        self.rejected_invalid_payload
            .saturating_add(self.rejected_out_of_range)
    }
}

/// `status.servo.limiter`へ載せる形へ変える。
///
/// **全fieldを分解して書く**（`..`を使わない）。`LimiterCounters`にfieldを足すと、ここがcompileできなくなり、
/// wireへ出し忘れない。field名の対応はProtocolの表が持つ。
impl From<LimiterCounters> for crate::protocol::LimiterStatus {
    fn from(counters: LimiterCounters) -> Self {
        let LimiterCounters {
            clamped_position,
            clamped_step,
            clamped_velocity,
            clamped_braking,
            clamped_acceleration,
            acceleration_bound_conceded,
            rejected_invalid_payload,
            rejected_out_of_range,
        } = counters;
        Self {
            pos: clamped_position,
            step: clamped_step,
            vel: clamped_velocity,
            brake: clamped_braking,
            acc: clamped_acceleration,
            conceded: acceleration_bound_conceded,
            rej_payload: rejected_invalid_payload,
            rej_range: rejected_out_of_range,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::LimiterStatus;

    /// 8個のcounterが、互いに違う値のまま、対応するwireのfieldへ入る。
    #[test]
    fn each_counter_maps_to_its_own_wire_field() {
        let counters = LimiterCounters {
            clamped_position: 1,
            clamped_step: 2,
            clamped_velocity: 3,
            clamped_braking: 4,
            clamped_acceleration: 5,
            acceleration_bound_conceded: 6,
            rejected_invalid_payload: 7,
            rejected_out_of_range: 8,
        };
        assert_eq!(
            LimiterStatus::from(counters),
            LimiterStatus {
                pos: 1,
                step: 2,
                vel: 3,
                brake: 4,
                acc: 5,
                conceded: 6,
                rej_payload: 7,
                rej_range: 8,
            }
        );
    }

    /// 全て0のcounterは、全て0のwireになる（省略ではない。省略はfirmwareがlimiterを持たないときだけ）。
    #[test]
    fn zero_counters_stay_zero_not_omitted() {
        assert_eq!(
            LimiterStatus::from(LimiterCounters::default()),
            LimiterStatus::default()
        );
    }
}
