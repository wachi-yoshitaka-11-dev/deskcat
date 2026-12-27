//! 1回の動きの時間の上限と、その後に必ず取る休み（`HW-TBD-020`）。
//!
//! このmoduleは時間だけを見る。拘束も電流も検出しないので、拘束されても上限までは出力が続く。
//! **時間の上限だけで足りるかは未決であり、ここでは決めない。**
//!
//! 休みを毎回必ず取るので、「上限＋休み」の長さのどの窓でも、出力の時間は上限以下になる
//! （下の遅れを除く）。そのためdutyの上限を別の値として持たない。
//!
//! **値を持たない。**[`RunLimits`]の2つは呼び出し側が渡す。
//!
//! # 上限が効かない場合と、遅れ
//!
//! - **[`RunGate::poll`]を呼ぶ側（firmwareの首のthread）が固まると、この上限は効かない。**task watchdogのresetは
//!   実測で約5秒後だが、**resetの後に出力が止まるかは確かめていない**（firmwareの`servo.rs`のmodule doc）。次の起動でservoの
//!   初期化がdutyを0にするまで続くと見込む。起動の途中で止まったときや、watchdogの登録が途中で外れたときは、
//!   人が電源を切るまで続きうる（登録できなければ、firmwareはservoの経路を作らない）。
//! - 切れるのは、上限に達した後の最初の[`RunGate::poll`]である。呼ぶ間隔と、出力を止める呼び出しの
//!   待ち（firmwareの`servo.rs`のmodule doc）の分だけ、上限より長くなる。値を決めるときに見込む。
//! - **止めるのはpulseだけである。**pulseを止めても、servoが駆動を止める保証は無い（firmwareの`Sg90::stop`のdoc）。
//!
//! # 時刻
//!
//! 時刻を受け取るのは[`RunGate::poll`]だけである。始まりは最後の`poll`の時刻（実際より早い側）、休みの
//! 始まりは[`RunGate::finish`]の後の最初の`poll`の時刻（実際より遅い側）とする。どちらのずれも、
//! 出力を短く、休みを長くする。

/// 1回の動きの時間の上限と、その後の休み。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunLimits {
    max_on_ms: u32,
    min_rest_ms: u32,
}

impl RunLimits {
    /// 2つの長さ（ms）から作る。**どちらかが0なら`None`**（上限か休みが無い形を作らせない）。
    #[must_use]
    pub const fn new(max_on_ms: u32, min_rest_ms: u32) -> Option<Self> {
        if max_on_ms == 0 || min_rest_ms == 0 {
            return None;
        }
        Some(Self {
            max_on_ms,
            min_rest_ms,
        })
    }

    /// 1回の動きの時間の上限（ms）。
    #[must_use]
    pub const fn max_on_ms(self) -> u32 {
        self.max_on_ms
    }

    /// 動きの後に必ず取る休み（ms）。
    #[must_use]
    pub const fn min_rest_ms(self) -> u32 {
        self.min_rest_ms
    }
}

/// 1回の動きの時間の上限が、通信断と判定するまでの時間より短いか。上限が決まっていない間は`true`、
/// 上限だけが決まっていれば`false`。
///
/// 動きの長さは、通信の状態によらず時間の上限が切る。通信断の判定が止めるのは、受信が途切れた後に始まる動きである。
#[must_use]
pub const fn is_run_shorter_than_link_loss(
    max_on_ms: Option<u32>,
    link_loss_ms: Option<u32>,
) -> bool {
    match (max_on_ms, link_loss_ms) {
        (Some(max_on_ms), Some(link_loss_ms)) => max_on_ms < link_loss_ms,
        (Some(_), None) => false,
        (None, _) => true,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// 休み。`since_ms`が`None`の間は、まだ数え始めていない。
    Resting { since_ms: Option<u64> },
    /// 動いている。
    Running { since_ms: u64 },
    /// 戻さない停止。
    Latched,
}

/// 動いてよいかと、止める時刻かの判定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunGate {
    limits: RunLimits,
    phase: Phase,
    last_poll_ms: Option<u64>,
}

impl RunGate {
    /// **休みから始める。**resetの前に動いていたかもしれないので、起動で休みを飛ばさせない。
    #[must_use]
    pub const fn new(limits: RunLimits) -> Self {
        Self {
            limits,
            phase: Phase::Resting { since_ms: None },
            last_poll_ms: None,
        }
    }

    /// 制御周期ごとに呼ぶ。動いていて上限に達したら`true`を返す（呼び出し側が出力を止める）。
    ///
    /// 時刻が戻ったら、動いている間は達したとみなし、休みの間は数え直す。
    pub fn poll(&mut self, now_ms: u64) -> bool {
        let went_back = self.last_poll_ms.is_some_and(|last| now_ms < last);
        self.last_poll_ms = Some(now_ms);
        match &mut self.phase {
            Phase::Resting { since_ms } => {
                if since_ms.is_none() || went_back {
                    *since_ms = Some(now_ms);
                }
                false
            }
            Phase::Running { since_ms } => {
                went_back || now_ms.saturating_sub(*since_ms) >= u64::from(self.limits.max_on_ms)
            }
            Phase::Latched => false,
        }
    }

    /// 新しい動きを始められるか（休みが済んでいるか）。
    #[must_use]
    pub fn is_ready(&self) -> bool {
        match (self.phase, self.last_poll_ms) {
            (
                Phase::Resting {
                    since_ms: Some(since),
                },
                Some(last),
            ) => last.saturating_sub(since) >= u64::from(self.limits.min_rest_ms),
            _ => false,
        }
    }

    /// 動いているか。
    #[must_use]
    pub const fn is_running(&self) -> bool {
        matches!(self.phase, Phase::Running { .. })
    }

    /// 動きを始める。始めたら`true`。**[`RunGate::is_ready`]でなければ何も変えず`false`。**
    #[must_use = "始められなければ動かさない"]
    pub fn begin(&mut self) -> bool {
        match self.last_poll_ms {
            Some(last) if self.is_ready() => {
                self.phase = Phase::Running { since_ms: last };
                true
            }
            _ => false,
        }
    }

    /// 動き始めてから最後の`poll`までの時間（ms）。動いていなければ`None`。
    #[must_use]
    pub fn elapsed_ms(&self) -> Option<u64> {
        match (self.phase, self.last_poll_ms) {
            (Phase::Running { since_ms }, Some(last)) => Some(last.saturating_sub(since_ms)),
            _ => None,
        }
    }

    /// 出力を**止め終えた後に**呼ぶ。休みへ入る。[`RunGate::latch`]の後は何も変えない。
    pub fn finish(&mut self) {
        if self.is_running() {
            self.phase = Phase::Resting { since_ms: None };
        }
    }

    /// 戻さない停止にする。ESP32を起動し直すまで、[`RunGate::begin`]は始めない。
    pub fn latch(&mut self) {
        self.phase = Phase::Latched;
    }

    /// 戻さない停止か。
    #[must_use]
    pub const fn is_latched(&self) -> bool {
        matches!(self.phase, Phase::Latched)
    }
}
