//! 温湿度・気圧・揺れ・時刻から、吹き出し・表情・首振りの要求を決める。
//!
//! 接触event（[`crate::domain::Mind`]）とは別の入力を扱う。表情の名前は[`Face`]で持つ。
//!
//! 時計を読まない。単調時刻（[`Millis`]）と、時刻の分（[`LocalMinutes`]）は呼び出し側が渡す。
//!
//! # 振る舞い
//!
//! - **環境**: 暑い・寒い・乾燥・気圧低下を、しきい値を越えたときに1回だけ出す。戻る側のしきい値を
//!   別に持つ（hysteresis）。しきい値の付近で値が揺れても、出し直さない
//! - **揺れ**: [`Companion::on_shake`]で目を回す表情と首振りを出す。**首振りを送ってから
//!   `motion_settle_ms`の間の揺れは、自分の振動として無視する。**首振りの完了eventは無いため、
//!   起点は、呼び出し側が[`Companion::note_neck_sent`]で知らせる送信の時刻である。撫でられて始まる
//!   首振り（[`crate::domain::Mind`]）も含む。送らなかった首振りと、断られて動かないと分かった首振りでは無視しない
//! - **休憩**: 起きている間、`rest_interval_ms`ごとに吹き出しと首振りを出す
//! - **寝起き**: 夜の時間帯は寝顔にして、吹き出しも首振りも出さない。朝の時間帯で起きる
//!
//! # 値
//!
//! [`Config::MVP`]の値はすべて一般値（慣行として使われる値）の初期値であり、安全要件の5項目
//! （docs/governance/hardware-safety-policy.md）に効かない。実機で観察して変える。首の角度・速度・
//! 回数は持たない。[`NeckRequest`]は意図だけで、安全制限の範囲に収めるのはESP32である。

use core::cmp::Ordering;

use crate::domain::Millis;

/// 1日の中の時刻（0時からの分）。`0..1440`。呼び出し側がPiの時計から作る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalMinutes(u16);

impl LocalMinutes {
    /// 1日の分数。
    pub const PER_DAY: u16 = 24 * 60;

    /// 時・分から作る。範囲外は`None`。
    #[must_use]
    pub const fn new(hour: u8, minute: u8) -> Option<Self> {
        if hour < 24 && minute < 60 {
            Some(Self(hour as u16 * 60 + minute as u16))
        } else {
            None
        }
    }

    const fn get(self) -> u16 {
        self.0
    }
}

/// 出す表情。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    /// 既定の表情。
    Neutral,
    /// 暑い。
    Hot,
    /// 寒い。
    Cold,
    /// 乾燥や気圧低下に困る。
    Worried,
    /// 揺らされて目を回す。
    Dizzy,
    /// 寝顔。
    Sleeping,
}

impl Face {
    /// `set_expression`で送る表情。
    #[must_use]
    pub const fn expression(self) -> crate::domain::Expression {
        match self {
            Self::Neutral => crate::domain::Expression::Neutral,
            Self::Hot => crate::domain::Expression::Hot,
            Self::Cold => crate::domain::Expression::Cold,
            Self::Worried => crate::domain::Expression::Worried,
            Self::Dizzy => crate::domain::Expression::Dizzy,
            Self::Sleeping => crate::domain::Expression::Sleeping,
        }
    }
}

/// 吹き出しの文言。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bubble {
    /// 暑い。
    Hot,
    /// 寒い。
    Cold,
    /// 乾燥。
    Dry,
    /// 気圧低下。
    LowPressure,
    /// 休憩のお知らせ。
    TakeBreak,
    /// 寝る。
    GoodNight,
    /// 起きる。
    GoodMorning,
}

impl Bubble {
    /// 表示する文。`show_text`の上限（仕様の「`show_text`」）に収まる短い文である。
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Hot => "暑いにゃ",
            Self::Cold => "寒いにゃ",
            Self::Dry => "乾燥してるね",
            Self::LowPressure => "雨が来そう",
            Self::TakeBreak => "ひと休みしよう",
            Self::GoodNight => "おやすみ",
            Self::GoodMorning => "おはよう",
        }
    }
}

/// 首の動きの要求。角度・速度・回数を持たない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NeckRequest {
    /// 首を振る。
    Sway,
}

/// 1回の入力に対する出力。`None`の項目は何も出さない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Output {
    /// 新しく出す表情。
    pub face: Option<Face>,
    /// 出す吹き出し。
    pub bubble: Option<Bubble>,
    /// 首振りの要求。**寝ている間は常に`None`である。**
    pub neck: Option<NeckRequest>,
}

impl Output {
    /// 何も出さない。
    pub const NONE: Self = Self {
        face: None,
        bubble: None,
        neck: None,
    };
}

/// センサ値1回分。BME280の補正済みの値を、呼び出し側が渡す。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ambient {
    /// 気温（℃）。
    pub temperature_c: f32,
    /// 相対湿度（%）。
    pub humidity_pct: f32,
    /// 気圧（hPa）。
    pub pressure_hpa: f32,
}

/// 値。ハードウェアの値ではない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    /// 暑いと判断する気温（℃）以上。
    pub hot_on_c: f32,
    /// 暑い状態を終える気温（℃）未満。`hot_on_c`より低くする。
    pub hot_off_c: f32,
    /// 寒いと判断する気温（℃）以下。
    pub cold_on_c: f32,
    /// 寒い状態を終える気温（℃）超。`cold_on_c`より高くする。
    pub cold_off_c: f32,
    /// 乾燥と判断する湿度（%）以下。
    pub dry_on_pct: f32,
    /// 乾燥を終える湿度（%）超。
    pub dry_off_pct: f32,
    /// 気圧低下と判断する下がり幅（hPa）以上。
    pub pressure_drop_on_hpa: f32,
    /// 気圧低下を終える下がり幅（hPa）未満。
    pub pressure_drop_off_hpa: f32,
    /// 気圧の履歴を1点足す最短の間隔（ミリ秒）。
    pub pressure_sample_ms: u64,
    /// 環境の吹き出しを出す最短の間隔（ミリ秒）。複数が同時に当たったとき、順に出す。
    pub bubble_gap_ms: u64,
    /// 環境の表情を保つ時間（ミリ秒）。
    pub ambient_hold_ms: u64,
    /// 目を回す表情を保つ時間（ミリ秒）。
    pub dizzy_hold_ms: u64,
    /// 首振りを送ってから、揺れを無視する時間（ミリ秒）。完了eventが無いため、送った時刻から数える。
    ///
    /// 短いと、自分の振動を揺れと読んでまた首を振る。長いと、その間に本当に揺らされても反応しない。
    pub motion_settle_ms: u64,
    /// 首振りを出す前提の、揺れを受け付ける最短の間隔（ミリ秒）。
    pub shake_cooldown_ms: u64,
    /// 休憩のお知らせの間隔（ミリ秒）。
    pub rest_interval_ms: u64,
    /// 寝る時刻。
    pub sleep_at: LocalMinutes,
    /// 起きる時刻。`sleep_at`より早い時刻なら、日をまたぐ夜と読む。
    pub wake_at: LocalMinutes,
}

impl Config {
    /// MVPの初期値。**一般値で始める調整前の値であり、実測の根拠は無い。**
    pub const MVP: Self = Self {
        hot_on_c: 30.0,
        hot_off_c: 28.0,
        cold_on_c: 15.0,
        cold_off_c: 17.0,
        dry_on_pct: 30.0,
        dry_off_pct: 35.0,
        pressure_drop_on_hpa: 4.0,
        pressure_drop_off_hpa: 2.0,
        pressure_sample_ms: 10 * 60 * 1000,
        bubble_gap_ms: 30 * 1000,
        ambient_hold_ms: 5 * 1000,
        dizzy_hold_ms: 3 * 1000,
        // 暫定。ESP32が首振りを預かる最大の10秒（`firmware/esp32/src/servo_path.rs`の`MAX_HOLD_MS`。暫定）に、
        // 1回の動きの上限4300 ms（ESP32の仮の値）と、揺れの収まりの一般値700 msを足した。
        // 確定させる手段：実機で、首振りの後に`shaken`が最後に届くまでの時間を測って、それより長くする。
        motion_settle_ms: 10_000 + 4_300 + 700,
        shake_cooldown_ms: 5 * 1000,
        rest_interval_ms: 25 * 60 * 1000,
        sleep_at: LocalMinutes(22 * 60),
        wake_at: LocalMinutes(7 * 60),
    };
}

/// 気圧の履歴の点数。`pressure_sample_ms`の10分で3時間になる。
const PRESSURE_HISTORY: usize = 18;

/// 計数。捨てた入力を黙って捨てずに数える。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counters {
    /// 有限でない、または範囲外のセンサ値の数。
    pub invalid_samples: u64,
    /// 首振りを送ってから`motion_settle_ms`の間、または寝ている間のために無視した揺れの数。
    pub ignored_shakes: u64,
    /// 前回より前の時刻のために処理しなかった入力の数。
    pub clock_regressions: u64,
}

#[derive(Debug, Clone, Copy, Default)]
struct Condition {
    active: bool,
    pending: bool,
}

impl Condition {
    /// 入る側のしきい値を越えたら有効にして、出す予約を立てる。戻る側を越えたら外す。
    fn update(&mut self, enter: bool, leave: bool) {
        if !self.active && enter {
            self.active = true;
            self.pending = true;
        } else if self.active && leave {
            self.active = false;
            self.pending = false;
        }
    }
}

/// 状態機械。
#[derive(Debug, Clone)]
pub struct Companion {
    config: Config,
    hot: Condition,
    cold: Condition,
    dry: Condition,
    low_pressure: Condition,
    /// 点と、測った時刻。
    pressure: [(f32, Millis); PRESSURE_HISTORY],
    pressure_len: usize,
    last_pressure_at: Option<Millis>,
    last_bubble_at: Option<Millis>,
    face: Face,
    face_since: Millis,
    asleep: bool,
    /// 動いたかもしれない首振りのうち、最後に送った時刻。
    last_neck_sent_at: Option<Millis>,
    /// 最後に送った首振りの`id`と時刻。断られれば消し、次を送るときに`last_neck_sent_at`へ移す。
    latest_neck: Option<(u32, Millis)>,
    last_shake_at: Option<Millis>,
    rest_since: Millis,
    last_now: Millis,
    counters: Counters,
}

impl Companion {
    /// 起動する。夜の時間帯なら、最初の[`Companion::tick`]で寝顔を出す。
    #[must_use]
    pub const fn new(config: Config, now: Millis) -> Self {
        Self {
            config,
            hot: Condition {
                active: false,
                pending: false,
            },
            cold: Condition {
                active: false,
                pending: false,
            },
            dry: Condition {
                active: false,
                pending: false,
            },
            low_pressure: Condition {
                active: false,
                pending: false,
            },
            pressure: [(0.0, Millis(0)); PRESSURE_HISTORY],
            pressure_len: 0,
            last_pressure_at: None,
            last_bubble_at: None,
            face: Face::Neutral,
            face_since: now,
            asleep: false,
            last_neck_sent_at: None,
            latest_neck: None,
            last_shake_at: None,
            rest_since: now,
            last_now: now,
            counters: Counters {
                invalid_samples: 0,
                ignored_shakes: 0,
                clock_regressions: 0,
            },
        }
    }

    /// 今の表情。
    #[must_use]
    pub const fn face(&self) -> Face {
        self.face
    }

    /// 寝ているか。
    #[must_use]
    pub const fn is_asleep(&self) -> bool {
        self.asleep
    }

    /// 計数。
    #[must_use]
    pub const fn counters(&self) -> &Counters {
        &self.counters
    }

    /// センサ値を受け取る。しきい値を越えた状態を、1回だけ吹き出しと表情にする。
    pub fn on_ambient(&mut self, sample: Ambient, now: Millis) -> Output {
        if !self.advance_clock(now) {
            return Output::NONE;
        }
        if !plausible(sample) {
            self.counters.invalid_samples = self.counters.invalid_samples.saturating_add(1);
            return Output::NONE;
        }
        let c = self.config;
        self.hot.update(
            sample.temperature_c >= c.hot_on_c,
            sample.temperature_c < c.hot_off_c,
        );
        self.cold.update(
            sample.temperature_c <= c.cold_on_c,
            sample.temperature_c > c.cold_off_c,
        );
        self.dry.update(
            sample.humidity_pct <= c.dry_on_pct,
            sample.humidity_pct > c.dry_off_pct,
        );
        let drop = self.pressure_drop(sample.pressure_hpa, now);
        self.low_pressure.update(
            drop >= c.pressure_drop_on_hpa,
            drop < c.pressure_drop_off_hpa,
        );
        self.record_pressure(sample.pressure_hpa, now);
        self.emit_ambient(now)
    }

    /// 首振りを送ったことを受け取る。ここから`motion_settle_ms`の間の揺れを無視する。
    ///
    /// いつ動き始めたかは分からない。動かないと分かる（[`Companion::note_neck_refused`]）まで、動きうるものとして扱う。
    pub const fn note_neck_sent(&mut self, id: u32, now: Millis) {
        if let Some((_, sent_at)) = self.latest_neck {
            self.last_neck_sent_at = Some(sent_at);
        }
        self.latest_neck = Some((id, now));
    }

    /// 最後に送った首振りが断られ、後からも動かないことを受け取る。その首振りでは揺れを無視しない。
    ///
    /// 前に送った首振りはまだ動いていることがあるので、そちらの`motion_settle_ms`は残す。`id`が最後の首振りでなければ
    /// 何もしない（無視が長くなる側）。
    pub fn note_neck_refused(&mut self, id: u32) {
        self.latest_neck.take_if(|(latest, _)| *latest == id);
    }

    /// 自分の首振りがまだ動いているか、揺れが収まっていないことがある間か。
    #[must_use]
    pub fn in_own_motion(&self, now: Millis) -> bool {
        self.latest_neck
            .map(|(_, sent_at)| sent_at)
            .or(self.last_neck_sent_at)
            .is_some_and(|t| now.0.saturating_sub(t.0) < self.config.motion_settle_ms)
    }

    /// 揺れを受け取る。目を回す表情と首振りを出す。
    pub fn on_shake(&mut self, now: Millis) -> Output {
        if !self.advance_clock(now) {
            return Output::NONE;
        }
        if self.asleep || self.in_own_motion(now) {
            self.counters.ignored_shakes = self.counters.ignored_shakes.saturating_add(1);
            return Output::NONE;
        }
        if self
            .last_shake_at
            .is_some_and(|t| now.0 - t.0 < self.config.shake_cooldown_ms)
        {
            return Output::NONE;
        }
        self.last_shake_at = Some(now);
        Output {
            face: self.set_face(Face::Dizzy, now),
            bubble: None,
            neck: Some(NeckRequest::Sway),
        }
    }

    /// 表情の戻りだけを進める。Piの時計が有効でなく`tick`できない間も、一時の表情を終わらせる。
    ///
    /// 寝ている間は何もしない。時刻が戻っていれば数えて`None`を返す。
    pub fn expire(&mut self, now: Millis) -> Option<Face> {
        if !self.advance_clock(now) {
            return None;
        }
        if self.asleep {
            return None;
        }
        self.expire_face(now)
    }

    /// 時間を進める。寝起き、休憩、表情の戻り、環境の吹き出しの順送りを扱う。
    pub fn tick(&mut self, now: Millis, local: LocalMinutes) -> Output {
        if !self.advance_clock(now) {
            return Output::NONE;
        }
        let night = in_sleep_window(local, self.config.sleep_at, self.config.wake_at);
        if night && !self.asleep {
            self.asleep = true;
            return Output {
                face: self.set_face(Face::Sleeping, now),
                bubble: self.say(Bubble::GoodNight, now),
                neck: None,
            };
        }
        if !night && self.asleep {
            self.asleep = false;
            self.rest_since = now;
            return Output {
                face: self.set_face(Face::Neutral, now),
                bubble: self.say(Bubble::GoodMorning, now),
                neck: None,
            };
        }
        if self.asleep {
            return Output::NONE;
        }

        let mut out = Output {
            face: self.expire_face(now),
            ..Output::NONE
        };
        if now.0 - self.rest_since.0 >= self.config.rest_interval_ms {
            self.rest_since = now;
            out.bubble = self.say(Bubble::TakeBreak, now);
            out.neck = Some(NeckRequest::Sway);
            return out;
        }
        let ambient = self.emit_ambient(now);
        out.face = ambient.face.or(out.face);
        out.bubble = ambient.bubble;
        out
    }

    fn emit_ambient(&mut self, now: Millis) -> Output {
        if self.asleep {
            return Output::NONE;
        }
        if self
            .last_bubble_at
            .is_some_and(|t| now.0 - t.0 < self.config.bubble_gap_ms)
        {
            return Output::NONE;
        }
        let (bubble, face) = if self.hot.pending {
            self.hot.pending = false;
            (Bubble::Hot, Face::Hot)
        } else if self.cold.pending {
            self.cold.pending = false;
            (Bubble::Cold, Face::Cold)
        } else if self.dry.pending {
            self.dry.pending = false;
            (Bubble::Dry, Face::Worried)
        } else if self.low_pressure.pending {
            self.low_pressure.pending = false;
            (Bubble::LowPressure, Face::Worried)
        } else {
            return Output::NONE;
        };
        Output {
            face: self.set_face(face, now),
            bubble: self.say(bubble, now),
            neck: None,
        }
    }

    #[allow(clippy::unnecessary_wraps)] // 出力欄の型（`Option<Bubble>`）に合わせる。
    fn say(&mut self, bubble: Bubble, now: Millis) -> Option<Bubble> {
        self.last_bubble_at = Some(now);
        Some(bubble)
    }

    /// 表情が変わるときだけ`Some`を返す。
    fn set_face(&mut self, face: Face, now: Millis) -> Option<Face> {
        self.face_since = now;
        if self.face == face {
            return None;
        }
        self.face = face;
        Some(face)
    }

    fn expire_face(&mut self, now: Millis) -> Option<Face> {
        let hold = match self.face {
            Face::Hot | Face::Cold | Face::Worried => self.config.ambient_hold_ms,
            Face::Dizzy => self.config.dizzy_hold_ms,
            Face::Neutral | Face::Sleeping => return None,
        };
        if now.0 - self.face_since.0 >= hold {
            return self.set_face(Face::Neutral, now);
        }
        None
    }

    /// 履歴の窓。`pressure_sample_ms`の`PRESSURE_HISTORY`点分（MVPで3時間）。
    fn pressure_window_ms(&self) -> u64 {
        self.config
            .pressure_sample_ms
            .saturating_mul(PRESSURE_HISTORY as u64)
    }

    /// 窓の中の履歴の最大から今の値を引いた下がり幅。窓の中に点が無ければ0。
    fn pressure_drop(&self, now_hpa: f32, now: Millis) -> f32 {
        let window = self.pressure_window_ms();
        self.pressure[..self.pressure_len]
            .iter()
            .filter(|(_, at)| now.0 - at.0 <= window)
            .map(|(hpa, _)| *hpa)
            .fold(now_hpa, f32::max)
            - now_hpa
    }

    fn record_pressure(&mut self, hpa: f32, now: Millis) {
        if self
            .last_pressure_at
            .is_some_and(|t| now.0 - t.0 < self.config.pressure_sample_ms)
        {
            return;
        }
        self.last_pressure_at = Some(now);
        // 窓より古い点を先に捨てる。その後、点数の上限を守る。
        let window = self.pressure_window_ms();
        let keep_from =
            self.pressure[..self.pressure_len].partition_point(|(_, at)| now.0 - at.0 > window);
        if keep_from > 0 {
            self.pressure.copy_within(keep_from..self.pressure_len, 0);
            self.pressure_len -= keep_from;
        }
        if self.pressure_len == PRESSURE_HISTORY {
            self.pressure.copy_within(1.., 0);
            self.pressure_len -= 1;
        }
        self.pressure[self.pressure_len] = (hpa, now);
        self.pressure_len += 1;
    }

    /// 時刻が戻っていれば数えて`false`を返す。同じ時刻は受け付ける。
    fn advance_clock(&mut self, now: Millis) -> bool {
        if now < self.last_now {
            self.counters.clock_regressions = self.counters.clock_regressions.saturating_add(1);
            return false;
        }
        self.last_now = now;
        true
    }
}

/// 有限で、BME280の測定rangeに収まる値か。センサの異常値を判断へ入れない粗い検査である。
/// 範囲は`docs/hardware/sensor-datasheet-notes.md`の`測定range`行（Bosch datasheet Rev 1.24から記録）による。
fn plausible(s: Ambient) -> bool {
    s.temperature_c.is_finite()
        && (-40.0..=85.0).contains(&s.temperature_c)
        && s.humidity_pct.is_finite()
        && (0.0..=100.0).contains(&s.humidity_pct)
        && s.pressure_hpa.is_finite()
        && (300.0..=1100.0).contains(&s.pressure_hpa)
}

fn in_sleep_window(now: LocalMinutes, sleep_at: LocalMinutes, wake_at: LocalMinutes) -> bool {
    let (n, s, w) = (now.get(), sleep_at.get(), wake_at.get());
    match s.cmp(&w) {
        Ordering::Equal => false,
        Ordering::Less => (s..w).contains(&n),
        Ordering::Greater => n >= s || n < w,
    }
}

#[cfg(test)]
mod face_tests {
    use super::Face;
    use crate::domain::Expression;

    #[test]
    fn every_face_maps_to_its_own_expression() {
        assert_eq!(Face::Neutral.expression(), Expression::Neutral);
        assert_eq!(Face::Hot.expression(), Expression::Hot);
        assert_eq!(Face::Cold.expression(), Expression::Cold);
        assert_eq!(Face::Worried.expression(), Expression::Worried);
        assert_eq!(Face::Dizzy.expression(), Expression::Dizzy);
        assert_eq!(Face::Sleeping.expression(), Expression::Sleeping);
    }
}
