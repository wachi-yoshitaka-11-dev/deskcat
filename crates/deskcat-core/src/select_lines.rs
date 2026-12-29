//! LCDとタッチの`CS`2本とLCDの`RESET`の、Highの強さを切り替える順番。
//!
//! ESP32の信号は、LCDの電源＋0.3 Vの上限を超えうる（計算。`docs/hardware/tbd-register.md`の`HW-TBD-043`）。
//! 送受信の間だけHighを強く出し、待つ間は外付けの抵抗と内部のpull-downで決まる低いHighにする。
//!
//! ピンを動かすのはfirmwareで、ここは順番だけを持つ。

/// Highの強さを切り替えられる1本の線。
pub trait HighLine {
    /// ピンの操作の失敗。
    type Error;

    /// 出す値を変える。
    ///
    /// # Errors
    ///
    /// ピンの操作に失敗したとき。
    fn set_high(&mut self, high: bool) -> Result<(), Self::Error>;

    /// Highを強く出す。
    ///
    /// # Errors
    ///
    /// ピンの操作に失敗したとき。
    fn strengthen(&mut self) -> Result<(), Self::Error>;

    /// Highを外付けの抵抗に任せる。
    ///
    /// # Errors
    ///
    /// ピンの操作に失敗したとき。
    fn weaken(&mut self) -> Result<(), Self::Error>;

    /// 線がHighと読めるか。
    fn is_high(&self) -> bool;
}

/// 送受信の相手。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chip {
    /// LCD（`LCD-CS`）。
    Lcd,
    /// タッチ（`TOUCH-CS`）。
    Touch,
}

/// 1回の送受信の結果。弱められなくても、送受信は成功でありうるので分ける。
#[derive(Debug, PartialEq, Eq)]
pub struct Transfer<T, E> {
    /// 送受信そのものの結果。
    pub result: Result<T, E>,
    /// 終わった後に弱めた結果。失敗した線は、強いHighに戻してある。
    pub weakened: Result<(), E>,
}

struct Slot<L> {
    line: L,
    /// 外付けの抵抗が無いと読めた線は、弱めるとLowに落ちるので、強いままにする。
    keep_strong: bool,
}

/// `LCD-CS`・`TOUCH-CS`・`LCD-RST`。どれもactive lowで、待つ間はHighである。
pub struct SelectLines<L> {
    /// 順に`LCD-CS`、`TOUCH-CS`、`LCD-RST`。
    slots: [Slot<L>; 3],
}

const LCD_CS: usize = 0;
const TOUCH_CS: usize = 1;
const LCD_RST: usize = 2;

impl<L: HighLine> SelectLines<L> {
    /// 3本を受け取る。**Highを出している線を渡す。**
    pub fn new(lcd_cs: L, touch_cs: L, lcd_rst: L) -> Self {
        Self {
            slots: [lcd_cs, touch_cs, lcd_rst].map(|line| Slot {
                line,
                keep_strong: false,
            }),
        }
    }

    /// 弱めた後、線が落ち着いてから呼ぶ。Lowと読めた線を強いHighに戻し、以後は弱めない。
    /// 戻り値は、順に`LCD-CS`・`TOUCH-CS`・`LCD-RST`を強いままにしたか。
    ///
    /// # Errors
    ///
    /// 強いHighに戻せなかったとき。
    pub fn keep_strong_if_low(&mut self) -> Result<[bool; 3], L::Error> {
        for slot in &mut self.slots {
            if !slot.line.is_high() {
                slot.keep_strong = true;
                slot.line.strengthen()?;
            }
        }
        Ok(self.slots.each_ref().map(|slot| slot.keep_strong))
    }

    /// 3本を強くし、`chip`の`CS`をLowにして`body`を実行し、`CS`を戻してから弱める。
    ///
    /// 送受信の間は、相手でない側の`CS`も強くする（隣の線のclockで選ばれないため）。強くできなければ、`CS`を下げず`body`も呼ばない。
    /// `CS`をHighに戻せなければ弱めない。
    pub fn transfer<T>(
        &mut self,
        chip: Chip,
        body: impl FnOnce() -> Result<T, L::Error>,
    ) -> Transfer<T, L::Error> {
        let cs = match chip {
            Chip::Lcd => LCD_CS,
            Chip::Touch => TOUCH_CS,
        };
        self.pulse_low(cs, body)
    }

    /// `LCD-RST`をLowにして`hold`を実行し、Highに戻す。順番は[`Self::transfer`]と同じ。
    pub fn reset_lcd(&mut self, hold: impl FnOnce()) -> Transfer<(), L::Error> {
        self.pulse_low(LCD_RST, || {
            hold();
            Ok(())
        })
    }

    /// 3本を強いHighにする。
    ///
    /// # Errors
    ///
    /// ピンの操作に失敗したとき。残りの線も試し、最初の失敗を返す。
    pub fn hold_high(&mut self) -> Result<(), L::Error> {
        let mut first = Ok(());
        for slot in &mut self.slots {
            let high = slot.line.set_high(true);
            let strong = slot.line.strengthen();
            first = first.and(high).and(strong);
        }
        first
    }

    /// 3本を弱める。弱められない線は、強いHighに戻す。
    ///
    /// # Errors
    ///
    /// 弱められない線があったとき。残りの線も試し、最初の失敗を返す。
    pub fn weaken(&mut self) -> Result<(), L::Error> {
        let mut first = Ok(());
        for slot in self.slots.iter_mut().filter(|slot| !slot.keep_strong) {
            if let Err(err) = slot.line.weaken() {
                let restored = slot.line.strengthen();
                first = first.and(restored.and(Err(err)));
            }
        }
        first
    }

    fn pulse_low<T>(
        &mut self,
        index: usize,
        body: impl FnOnce() -> Result<T, L::Error>,
    ) -> Transfer<T, L::Error> {
        for slot in &mut self.slots {
            if let Err(err) = slot.line.strengthen() {
                return Transfer {
                    result: Err(err),
                    weakened: Ok(()),
                };
            }
        }
        let lowered = self.slots[index].line.set_high(false);
        let result = lowered.and_then(|()| body());
        match self.slots[index].line.set_high(true) {
            Ok(()) => Transfer {
                result,
                weakened: self.weaken(),
            },
            Err(err) => Transfer {
                result: result.and(Err(err)),
                weakened: Ok(()),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc, vec, vec::Vec};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Op {
        High,
        Low,
        Strong,
        Weak,
        Body,
    }

    type Log = Rc<RefCell<Vec<(&'static str, Op)>>>;

    struct Fake {
        name: &'static str,
        log: Log,
        fail: Option<Op>,
        reads_high: bool,
    }

    impl Fake {
        fn run(&self, op: Op) -> Result<(), (&'static str, Op)> {
            self.log.borrow_mut().push((self.name, op));
            if self.fail == Some(op) {
                Err((self.name, op))
            } else {
                Ok(())
            }
        }
    }

    impl HighLine for Fake {
        type Error = (&'static str, Op);

        fn set_high(&mut self, high: bool) -> Result<(), Self::Error> {
            self.run(if high { Op::High } else { Op::Low })
        }
        fn strengthen(&mut self) -> Result<(), Self::Error> {
            self.run(Op::Strong)
        }
        fn weaken(&mut self) -> Result<(), Self::Error> {
            self.run(Op::Weak)
        }
        fn is_high(&self) -> bool {
            self.reads_high
        }
    }

    fn lines(
        fail: Option<(&'static str, Op)>,
        low: Option<&'static str>,
    ) -> (SelectLines<Fake>, Log) {
        let log = Log::default();
        let make = |name| Fake {
            name,
            log: Rc::clone(&log),
            fail: fail.filter(|(line, _)| *line == name).map(|(_, op)| op),
            reads_high: low != Some(name),
        };
        (
            SelectLines::new(make("lcd"), make("touch"), make("rst")),
            log,
        )
    }

    const STRONG: [(&str, Op); 3] = [
        ("lcd", Op::Strong),
        ("touch", Op::Strong),
        ("rst", Op::Strong),
    ];
    const WEAK: [(&str, Op); 3] = [("lcd", Op::Weak), ("touch", Op::Weak), ("rst", Op::Weak)];

    fn send(
        lines: &mut SelectLines<Fake>,
        log: &Log,
        chip: Chip,
        ok: bool,
    ) -> Transfer<(), (&'static str, Op)> {
        lines.transfer(chip, || {
            log.borrow_mut().push(("bus", Op::Body));
            if ok { Ok(()) } else { Err(("bus", Op::Body)) }
        })
    }

    #[test]
    fn all_lines_are_strong_while_a_chip_is_selected() {
        for (chip, cs) in [(Chip::Lcd, "lcd"), (Chip::Touch, "touch")] {
            for ok in [true, false] {
                let (mut lines, log) = lines(None, None);
                let done = send(&mut lines, &log, chip, ok);
                assert_eq!(done.result.is_ok(), ok);
                assert_eq!(done.weakened, Ok(()));
                let mut expected = STRONG.to_vec();
                expected.extend([(cs, Op::Low), ("bus", Op::Body), (cs, Op::High)]);
                expected.extend(WEAK);
                assert_eq!(*log.borrow(), expected);
            }
        }
    }

    #[test]
    fn nothing_is_selected_when_a_line_cannot_be_strengthened() {
        for name in ["lcd", "touch", "rst"] {
            let (mut lines, log) = lines(Some((name, Op::Strong)), None);
            let done = send(&mut lines, &log, Chip::Lcd, true);
            assert_eq!(done.result, Err((name, Op::Strong)));
            assert!(
                log.borrow()
                    .iter()
                    .all(|(_, op)| !matches!(op, Op::Low | Op::Body))
            );
        }
    }

    #[test]
    fn lines_stay_strong_when_cs_cannot_return_high() {
        let (mut lines, log) = lines(Some(("touch", Op::High)), None);
        let done = send(&mut lines, &log, Chip::Touch, true);
        assert_eq!(done.result, Err(("touch", Op::High)));
        assert!(log.borrow().iter().all(|(_, op)| *op != Op::Weak));
    }

    #[test]
    fn a_line_that_cannot_be_weakened_returns_to_strong_and_the_transfer_still_succeeds() {
        let (mut lines, log) = lines(Some(("touch", Op::Weak)), None);
        let done = send(&mut lines, &log, Chip::Lcd, true);
        assert_eq!(done.result, Ok(()));
        assert_eq!(done.weakened, Err(("touch", Op::Weak)));
        assert_eq!(
            log.borrow()[6..],
            [
                ("lcd", Op::Weak),
                ("touch", Op::Weak),
                ("touch", Op::Strong),
                ("rst", Op::Weak)
            ]
        );
    }

    #[test]
    fn a_line_without_an_external_pull_up_is_never_weakened_again() {
        let (mut lines, log) = lines(None, Some("rst"));
        assert_eq!(lines.weaken(), Ok(()));
        assert_eq!(lines.keep_strong_if_low(), Ok([false, false, true]));
        assert_eq!(log.borrow().last(), Some(&("rst", Op::Strong)));
        log.borrow_mut().clear();
        assert_eq!(send(&mut lines, &log, Chip::Lcd, true).weakened, Ok(()));
        assert!(!log.borrow().contains(&("rst", Op::Weak)));
    }

    #[test]
    fn reset_pulls_only_the_reset_line_low() {
        let (mut lines, log) = lines(None, None);
        let done = lines.reset_lcd(|| log.borrow_mut().push(("wait", Op::Body)));
        assert_eq!(done.result, Ok(()));
        assert_eq!(
            log.borrow()[3..6],
            [("rst", Op::Low), ("wait", Op::Body), ("rst", Op::High)]
        );
    }

    #[test]
    fn hold_high_tries_every_line_and_reports_the_first_failure() {
        let (mut lines, log) = lines(Some(("lcd", Op::High)), None);
        assert_eq!(lines.hold_high(), Err(("lcd", Op::High)));
        assert_eq!(
            *log.borrow(),
            vec![
                ("lcd", Op::High),
                ("lcd", Op::Strong),
                ("touch", Op::High),
                ("touch", Op::Strong),
                ("rst", Op::High),
                ("rst", Op::Strong)
            ]
        );
    }
}
