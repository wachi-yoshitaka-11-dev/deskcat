//! 送信側の`id`採番（仕様の「Envelope」、`PROTO-TBD-003`）。
//!
//! 仕様が確定した規則をそのまま実装する。
//!
//! - **`id`をwrapさせない。**wrapは`(sid, id)`の一意性を壊し、「Retryとduplicate処理」が
//!   duplicate判定の前提にしている性質を失わせる。
//! - **次に割り当てる新規`id`が`u32`の上限値になったら、新しい採番を拒む。**上限値は払い出さない。
//! - **採番は単一の点で直列化する。**`&mut self`がその直列化そのものである。
//!
//! 既に送出したmessageの再送は同じ`(sid, id)`で行うため、新しい`id`を消費しない。
//! したがって上限に達した後もretryは実行でき、止まるのは新しい`(sid, id)`を
//! 要する送出だけである。

/// `id`空間を使い切ったために新しい`(sid, id)`を作れないこと。
///
/// 仕様の「Envelope」の停止状態に対応する。復帰はprocessの再起動、または運用者の明示的な
/// session resetによる（仕様の「Session IDが必要な理由」）。**`serial`は自動で`sid`を選び直さない。**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdSpaceExhausted;

impl core::fmt::Display for IdSpaceExhausted {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("idの上限に達したため新しい(sid, id)を作れない")
    }
}

impl core::error::Error for IdSpaceExhausted {}

/// 同一session内の`id`を単調増加で採番する。
///
/// 単一の点で直列化するため、状態を変える操作は`&mut self`を取る。
#[derive(Debug)]
pub struct IdAllocator {
    /// 次に払い出す`id`。`u32::MAX`なら採番は止まっている。
    next: u32,
}

impl IdAllocator {
    /// 初期値`1`から採番を始める。
    ///
    /// `crates/deskcat-core/tests/fixtures/valid.json`の`hello`の例も`id: 1`から始まる。
    #[must_use]
    pub const fn new() -> Self {
        Self::starting_at(1)
    }

    /// 初期値を指定して採番を始める。
    ///
    /// `sid`を選び直したときは`id`を初期値へ戻す（仕様の「Session IDが必要な理由」）。その用途で使う。
    #[must_use]
    pub const fn starting_at(first: u32) -> Self {
        Self { next: first }
    }

    /// 次に払い出す`id`を、消費せずに覗く。
    ///
    /// 送出の準備（encodeやqueueへの投入）が失敗しうる場合、先に消費すると
    /// **失敗のたびに`id`が減り、上限へ早く到達する。**仕様は`id`の単調増加を
    /// 求めるが連続は求めないため、飛びは問題にならない。**枯渇が問題である。**
    /// 準備が成功してから[`Self::commit`]で消費する。
    ///
    /// # Errors
    ///
    /// 次の`id`が上限値の場合に[`IdSpaceExhausted`]を返す。
    pub const fn peek_next(&self) -> Result<u32, IdSpaceExhausted> {
        // `u32::MAX`は払い出さない。
        if self.next < u32::MAX {
            Ok(self.next)
        } else {
            Err(IdSpaceExhausted)
        }
    }

    /// [`Self::peek_next`]で覗いた`id`を消費する。
    ///
    /// # Panics
    ///
    /// 覗いた値と違う`id`を渡したときにpanicする。採番点が1つであることを
    /// 崩した呼び出しであり、そのまま進めると`id`の単調性が壊れる。
    pub fn commit(&mut self, id: u32) {
        assert_eq!(
            self.peek_next().ok(),
            Some(id),
            "覗いた`id`と違う値をcommitした"
        );
        self.next = id + 1;
    }

    /// `id`を1つ払い出す。
    ///
    /// 失敗しない送出でだけ使う。encodeやqueueへの投入が失敗しうる場合は
    /// [`Self::peek_next`]と[`Self::commit`]へ分ける。
    ///
    /// # Errors
    ///
    /// 上限値に達している場合に[`IdSpaceExhausted`]を返す。
    pub fn allocate(&mut self) -> Result<u32, IdSpaceExhausted> {
        let id = self.peek_next()?;
        self.commit(id);
        Ok(id)
    }

    /// 採番が停止しているか。
    ///
    /// `true`のとき、新しい`(sid, id)`を要する送出は行えない。既存の
    /// `(sid, id)`による再送は影響を受けない。
    #[must_use]
    pub const fn is_exhausted(&self) -> bool {
        self.peek_next().is_err()
    }
}

impl Default for IdAllocator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 準備が失敗した場合に`id`を消費しない。飛びではなく枯渇を避けるためである。
    #[test]
    fn peeking_does_not_consume_the_id_until_committed() {
        let mut ids = IdAllocator::new();
        assert_eq!(ids.peek_next(), Ok(1));
        assert_eq!(ids.peek_next(), Ok(1), "覗くだけでは進まない");
        ids.commit(1);
        assert_eq!(ids.peek_next(), Ok(2));
    }

    #[test]
    fn allocates_monotonically_from_one() {
        let mut ids = IdAllocator::new();
        assert_eq!(ids.allocate(), Ok(1));
        assert_eq!(ids.allocate(), Ok(2));
        assert_eq!(ids.allocate(), Ok(3));
    }

    /// 上限値は払い出さない。
    #[test]
    fn the_maximum_id_is_never_allocated() {
        let mut ids = IdAllocator::starting_at(u32::MAX - 1);
        assert_eq!(ids.allocate(), Ok(u32::MAX - 1));
        assert!(ids.is_exhausted(), "次の採番は上限値である");
        assert_eq!(ids.allocate(), Err(IdSpaceExhausted));
    }

    /// 停止後も採番は再開しない。wrapさせないことの帰結である。
    #[test]
    fn allocation_never_wraps_back_to_the_start() {
        let mut ids = IdAllocator::starting_at(u32::MAX);
        assert_eq!(ids.allocate(), Err(IdSpaceExhausted));
        for _ in 0..3 {
            assert_eq!(
                ids.allocate(),
                Err(IdSpaceExhausted),
                "0や1へ戻ってはならない"
            );
        }
    }

    /// `sid`を選び直したときは`id`を初期値へ戻す（仕様の「Session IDが必要な理由」）。
    #[test]
    fn a_new_session_restarts_the_id_sequence() {
        let mut ids = IdAllocator::starting_at(u32::MAX);
        assert!(ids.allocate().is_err());

        let mut ids = IdAllocator::new();
        assert_eq!(ids.allocate(), Ok(1), "新しいsessionでは初期値から始まる");
    }
}
