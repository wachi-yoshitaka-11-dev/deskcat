//! Piの送信線がHighで落ち着いたかを、間を置いて読んだlevelから決める。
//!
//! 待機中のUARTの送信線はHighなので、Highが続けば、Piに電源が入り、UARTの設定も済んだとみなせる。
//! 読んだ時の値だけで決め、読みの間の短いLowには気づかない。通信中のLowを1回読むと数え直す。Piが送り続けない限り、いずれ落ち着く。

/// この時間Highが続いたら、落ち着いたとみなす（ms）。**一般値である。**
/// 短すぎれば雑音で早く、長すぎれば通信の始まりが遅れるだけで、流れる電流の大きさは変わらない。
pub const SETTLE_MS: u64 = 100;

/// この回数より少ない読みでは、落ち着いたとみなさない（読む側が長く止まったときのため）。**一般値である。**
pub const SETTLE_READS: u32 = 5;

/// 続けて読んだHighの始まりと回数。
#[derive(Debug, Default)]
pub struct LineWait {
    high: Option<(u64, u32)>,
}

impl LineWait {
    /// 1回読むたびに呼ぶ。落ち着いていれば`true`を返す。
    pub fn observe(&mut self, now_ms: u64, is_high: bool) -> bool {
        if !is_high {
            self.high = None;
            return false;
        }
        let (since, reads) = self.high.unwrap_or((now_ms, 0));
        let reads = reads.saturating_add(1);
        self.high = Some((since, reads));
        reads >= SETTLE_READS && now_ms.saturating_sub(since) >= SETTLE_MS
    }
}
