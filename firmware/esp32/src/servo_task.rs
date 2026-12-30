//! servoだけを扱うthread。main loop（LCD、I2C、UART、log）が遅れても固まっても、止める判断を続けるためである。
//!
//! **出力（LEDC）に触るのは、このthreadだけである。**判断は`deskcat_core::safety::ServoControl::cycle`が、受け渡しの中身は
//! `deskcat_core::safety::ServoMailbox`が持つ（どちらもhost testがある）。ここが持つのは、threadとmutexと待ちだけである。
//!
//! | 向き | 渡すもの | 手段 |
//! |---|---|---|
//! | main loop → 首 | 接触の読み、受信の時刻、sessionの入れ替わり、指令 | mutexの中の`ServoMailbox` |
//! | 首 → main loop | 指令への答え、入れ替わりを済ませた印、状態 | 同じ`ServoMailbox` |
//! | 首 → main loop | 起きたこと（[`ServoEvent`]） | 上限つきのqueue。あふれたら捨てて数える |
//!
//! - mutexを借りている間は、値を写すだけにする。首のthreadは待たずに借り、取れなければ前の値を使う。
//! - 首のthreadは、logもUARTも使わない。
//! - main loopは、指令と入れ替わりの答えを[`REPLY_LIMIT_MS`]まで待つ。指令に答えが無ければ断り、後から動かさない。
//!   入れ替わりを済ませた印が無ければ、`hello`へのACKを返さない（`crate::pi_link`）。
//! - main loopと首のthreadの両方をtask watchdogに登録する。**どちらかができなければ、servoを動かさない**（[`ServoTask::start`]）。
//! - `power_on`のほかで起動したら、servoを動かさない（`deskcat_core::safety::may_drive_after_reset`）。戻すには、電源を入れ直すか`EN`を押す。
//! - `tick`の間隔は`LimitedServo`が自分で測り、許容の外なら止めて戻さない。遅れた周を短い時間として進めない。
//!
//! **受信の時刻は、main loopが読んだ時刻である。**受信bufferに残っていた行にも読んだ時の時刻が付くので、通信断の判定は
//! main loopの遅れの分だけ延びる。
//!
//! `crate::servo_path`の値が1つでも無ければ、[`ServoTask::start`]が`None`を返し、threadを作らない。

// 値が無い間、`ServoTask`は作られない。
#![allow(dead_code)]

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};

use deskcat_core::safety::{
    wait_for, LimiterCounters, MotionRequest, MotionSink, PlanRequest, Rejection, ServoCommand,
    ServoMailbox, ServoReport, ServoSession, ServoStatus, ShareMailbox, Touch,
};
use esp_idf_svc::hal::delay::{FreeRtos, TICK_RATE_HZ};
use esp_idf_svc::sys::EspError;

use crate::health::UptimeClock;
use crate::servo::{LimitedServoError, TickError};
use crate::servo_path::resolve_plan;

/// main loopが答えを待つ時間の上限（ms）。
///
/// 首のthreadが正常なら、答えは最長で約82 msで来る（計算。実機で測っていない）。首の1周10 ms、借りられずに次の周へ回る10 ms、
/// 止める呼び出しの待ち42 ms（[`crate::config::SERVO_DUTY_SETTLE_MS`]）、渡せずに次の周へ回る10 ms、main loopの見に行く間隔10 msの和である。
/// その2倍より長く、PiがACKを待つ時間（500 ms。`apps/deskcatd`の`RetryPolicy::provisional`）とtask watchdogの5 sより十分短くした。
const REPLY_LIMIT_MS: u64 = 200;

/// FreeRTOSのtickの長さ（ms）。首のthreadの1周と、main loopが答えを見に行く間隔である。
const TICK_MS: u32 = 1000 / TICK_RATE_HZ;

/// main loopへ渡す出来事を溜める件数の上限。満杯なら、首のthreadは待たずに捨てて数える。
/// 動きは休みを挟んで1つずつ終わるので、main loopが何秒も止まらない限り溜まらない。
const EVENT_QUEUE_CAPACITY: usize = 8;

/// 首のthreadの優先度。main task（1）とRustのthreadの既定（5）より高く、ESP-IDFのtimerとIPC（22以上）より低い。一般値。
#[cfg(deskcat_product_mode)]
const THREAD_PRIORITY: u8 = 10;
/// 首のthreadのstack（byte）。logを出さない。ELFの各関数の`entry`から数えた最大は約3.2 KBである（debug build、割り込みの退避を含む）。
/// この数え方だけが根拠で、実機では残りを測っていない。
#[cfg(deskcat_product_mode)]
const THREAD_STACK_BYTES: usize = 6144;

/// 首のthreadの1周で起きたこと。
pub type Report = ServoReport<TickError, EspError, LimitedServoError>;

/// main loopへ渡す出来事。
pub enum ServoEvent {
    /// 1周で起きたこと。
    Step(Report),
    /// 首のthreadのwatchdogの餌付けに失敗したので、起動し直すまで動かさない。最初の1回だけ渡す。
    WatchdogFeedFailed {
        /// 餌付けの失敗。
        error: EspError,
        /// `stop`の結果。
        stop: Result<(), EspError>,
    },
}

/// main loopと首のthreadが共有する[`ServoMailbox`]。
#[derive(Clone)]
struct SharedMailbox(Arc<Mutex<ServoMailbox>>);

impl SharedMailbox {
    /// main loopが借りる。首のthreadは写す間しか借りない。
    fn lock(&self) -> MutexGuard<'_, ServoMailbox> {
        // panicはabortするので（`.cargo/config.toml`の`panic_abort`）、poisonは起きない。
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl ShareMailbox for SharedMailbox {
    fn try_with<R>(&self, access: impl FnOnce(&mut ServoMailbox) -> R) -> Option<R> {
        match self.0.try_lock() {
            Ok(mut mailbox) => Some(access(&mut mailbox)),
            Err(TryLockError::Poisoned(poisoned)) => Some(access(&mut poisoned.into_inner())),
            Err(TryLockError::WouldBlock) => None,
        }
    }
}

/// 動いている首のthreadの口。
struct Link {
    mailbox: SharedMailbox,
    events: Receiver<ServoEvent>,
    lost_events: Arc<AtomicU32>,
    clock: UptimeClock,
}

impl Link {
    /// 答えを、上限まで待つ。
    fn wait<T>(&self, mut poll: impl FnMut(&mut ServoMailbox) -> Option<T>) -> Option<T> {
        wait_for(
            REPLY_LIMIT_MS,
            || self.clock.now_ms(),
            || FreeRtos::delay_ms(TICK_MS),
            || poll(&mut self.mailbox.lock()),
        )
    }
}

/// main loopが持つ、首の口。**値が揃っているのに起動できなかったときも作り、指令を[`Rejection::ServoUnavailable`]で断る。**
pub struct ServoTask {
    /// 起動できなければ`None`。
    link: Option<Link>,
    /// 首のthreadへ渡す前に拒んだ数。
    refused: LimiterCounters,
}

impl ServoTask {
    /// 接触の読みを伝える。
    pub fn note_touch(&self, touch: Touch, read_at_ms: u64) {
        if let Some(link) = &self.link {
            link.mailbox.lock().note_touch(touch, read_at_ms);
        }
    }

    /// 首の状態の写し。
    pub fn status(&self) -> Option<ServoStatus> {
        self.link.as_ref().map(|link| link.mailbox.lock().status())
    }

    /// 溜まった出来事を取り出す。1回に取り出すのは上限の件数までである。
    pub fn events(&self) -> impl Iterator<Item = ServoEvent> + '_ {
        let events = self.link.as_ref().map(|link| &link.events);
        (0..EVENT_QUEUE_CAPACITY).map_while(move |_| events?.try_recv().ok())
    }

    /// 前に呼んでから、あふれて捨てた出来事の数。
    pub fn take_lost_events(&self) -> u32 {
        self.link
            .as_ref()
            .map_or(0, |link| link.lost_events.swap(0, Ordering::Relaxed))
    }

    fn request(&self, command: ServoCommand) -> Result<(), Rejection> {
        let link = self.link.as_ref().ok_or(Rejection::ServoUnavailable)?;
        let ticket = link.mailbox.lock().post(command)?;
        link.wait(|mailbox| mailbox.take_reply(ticket))
            .or_else(|| link.mailbox.lock().give_up(ticket))
            .unwrap_or(Err(Rejection::ServoUnavailable))
    }
}

impl ServoSession for ServoTask {
    fn note_rx(&self, now_ms: u64) {
        if let Some(link) = &self.link {
            link.mailbox.lock().note_rx(now_ms);
        }
    }

    fn begin_session(&self, is_replaced: bool, now_ms: u64) {
        if let Some(link) = &self.link {
            let mut mailbox = link.mailbox.lock();
            mailbox.begin_session(is_replaced);
            mailbox.note_rx(now_ms);
        }
    }

    /// 起動できなかった首は動かないので、待たない。
    fn wait_session_done(&self) -> bool {
        self.link.as_ref().is_none_or(|link| {
            link.wait(|mailbox| mailbox.is_session_done().then_some(()))
                .is_some()
        })
    }
}

/// 首のthreadへ渡し、答えを待つ。
impl MotionSink for ServoTask {
    fn admit(&mut self, request: &MotionRequest<'_>) -> Result<(), Rejection> {
        // 名前は、首のthreadへ渡せる表の側のものを使う。
        let plan = resolve_plan(request.name).ok_or(Rejection::UnknownMotion)?;
        self.request(ServoCommand::Single {
            name: plan.name(),
            target: request.target,
        })
    }

    fn admit_plan(&mut self, request: &PlanRequest) -> Result<(), Rejection> {
        self.request(ServoCommand::Plan(*request))
    }

    fn record_refusal(&mut self, rejection: Rejection) {
        self.refused.record_rejection(rejection);
    }

    fn counters(&self) -> LimiterCounters {
        let limiter = self.status().unwrap_or_default().limiter;
        self.refused.saturating_add(limiter)
    }
}

#[cfg(deskcat_product_mode)]
mod start {
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::mpsc::{sync_channel, SyncSender};
    use std::sync::{Arc, Mutex};

    use deskcat_core::safety::{
        may_drive_after_reset, LimiterCounters, LinkWatch, ServoControl, ServoMailbox,
    };
    use esp_idf_svc::hal::cpu::Core;
    use esp_idf_svc::hal::delay::FreeRtos;
    use esp_idf_svc::hal::task::thread::ThreadSpawnConfiguration;
    use esp_idf_svc::sys::EspError;

    use super::{
        Link, ServoEvent, ServoTask, SharedMailbox, EVENT_QUEUE_CAPACITY, THREAD_PRIORITY,
        THREAD_STACK_BYTES, TICK_MS,
    };
    use crate::health::UptimeClock;
    use crate::servo::Sg90;
    use crate::servo_path::{
        has_values, product, tick_period_ms, LimitedServoPort, LINK_LOSS_TIMEOUT_MS,
    };
    use crate::task_wdt::ServoPermit;

    impl ServoTask {
        /// servoの経路を作り、首のthreadを起こす。**値が無い間は`None`で、threadも作らない。**
        ///
        /// `permit`（main taskの登録）が無いか、首のthreadがwatchdogに登録できないなど、起動できないか、
        /// `reset_reason`が`power_on`でなければ、指令を断る口を返す。
        /// 使わなかった`Sg90`は、dropでLEDCを止める。
        #[must_use]
        pub fn start(
            servo: Option<Sg90<'static>>,
            permit: Option<ServoPermit>,
            clock: UptimeClock,
            reset_reason: &str,
        ) -> Option<Self> {
            has_values().then(|| Self {
                link: start(servo, permit, clock, reset_reason),
                refused: LimiterCounters::default(),
            })
        }
    }

    fn start(
        servo: Option<Sg90<'static>>,
        permit: Option<ServoPermit>,
        clock: UptimeClock,
        reset_reason: &str,
    ) -> Option<Link> {
        if !may_drive_after_reset(reset_reason) {
            log::error!("servo_disabled reason=abnormal_reset reset_reason={reset_reason}");
            return None;
        }
        let Some(permit) = permit else {
            log::error!("servo_disabled reason=watchdog_unavailable");
            return None;
        };
        let runner = product(servo, &permit)?;
        let link_watch = LinkWatch::new(LINK_LOSS_TIMEOUT_MS);
        if !link_watch.is_armed() {
            log::error!("servo_disabled reason=link_loss_timeout_missing");
            return None;
        }
        // 待ちはtickの単位でしか取れない。倍数でなければ、間隔が公称からずれる。
        let period_ms =
            tick_period_ms().filter(|period| *period > 0 && period.is_multiple_of(TICK_MS));
        let Some(period_ms) = period_ms else {
            log::error!("servo_disabled reason=control_period_not_on_tick");
            return None;
        };
        let mailbox = SharedMailbox(Arc::new(Mutex::new(ServoMailbox::new())));
        let lost_events = Arc::new(AtomicU32::new(0));
        let (event_tx, events) = sync_channel(EVENT_QUEUE_CAPACITY);
        let (ready_tx, ready) = sync_channel(1);

        let spawn_conf = ThreadSpawnConfiguration {
            name: Some(c"servo"),
            stack_size: THREAD_STACK_BYTES,
            priority: THREAD_PRIORITY,
            // main taskはcore 0で動く。
            pin_to_core: Some(Core::Core1),
            ..ThreadSpawnConfiguration::default()
        };
        if let Err(err) = spawn_conf.set() {
            log::error!("servo_disabled reason=thread_config_failed error={err}");
            return None;
        }
        // `Box`を外すと、起動の処理がこの値をthreadのstackへ何度も写し、`THREAD_STACK_BYTES`を越える。
        let mut thread = Box::new(Thread {
            control: ServoControl::new(runner, link_watch),
            mailbox: mailbox.clone(),
            clock,
            cycles_per_tick: period_ms / TICK_MS,
            events: event_tx,
            lost_events: Arc::clone(&lost_events),
        });
        let spawned = std::thread::Builder::new()
            .name("servo".into())
            .stack_size(THREAD_STACK_BYTES)
            .spawn(move || thread.run(permit, &ready_tx));
        // 後に作るthreadへ、この設定を引き継がない。
        if let Err(err) = ThreadSpawnConfiguration::default().set() {
            log::warn!("servo_spawn_config_restore_failed error={err}");
        }
        if let Err(err) = spawned {
            log::error!("servo_disabled reason=thread_spawn_failed error={err}");
            return None;
        }
        // threadは、登録の結果を必ず1回送る。送らずに終われば`Err`になる。
        match ready.recv() {
            Ok(Ok(())) => {
                log::info!("servo_thread_started period_ms={period_ms}");
                Some(Link {
                    mailbox,
                    events,
                    lost_events,
                    clock,
                })
            }
            Ok(Err(err)) => {
                log::error!("servo_disabled reason=watchdog_unavailable error={err}");
                None
            }
            Err(_) => {
                log::error!("servo_disabled reason=thread_ended");
                None
            }
        }
    }

    struct Thread {
        control: ServoControl<LimitedServoPort<'static>>,
        mailbox: SharedMailbox,
        clock: UptimeClock,
        /// `tick`する周の間隔。
        cycles_per_tick: u32,
        events: SyncSender<ServoEvent>,
        lost_events: Arc<AtomicU32>,
    }

    impl Thread {
        /// watchdogに登録できれば戻らない。
        fn run(&mut self, permit: ServoPermit, ready: &SyncSender<Result<(), EspError>>) {
            let mut driver = permit.into_driver();
            let mut watchdog = match driver.watch_current_task() {
                Ok(watchdog) => watchdog,
                Err(err) => {
                    let _ = ready.send(Err(err));
                    return;
                }
            };
            if ready.send(Ok(())).is_err() {
                return;
            }
            let mut feed_failed = false;
            let mut cycle = 0;
            loop {
                // 1周がtickの中で終われば、次の周はちょうど次のtickで始まり、`tick`の間隔が揃う。
                FreeRtos::delay_ms(TICK_MS);
                if let Err(error) = watchdog.feed() {
                    if !feed_failed {
                        feed_failed = true;
                        // 首のthreadが固まっても、再起動で止まる保証が無くなったので、動かさない。
                        let stop = self.control.halt();
                        self.send(ServoEvent::WatchdogFeedFailed { error, stop });
                    }
                }
                cycle = (cycle + 1) % self.cycles_per_tick;
                let clock = self.clock;
                let report = self
                    .control
                    .cycle(&self.mailbox, || clock.now_ms(), cycle == 0);
                if report.has_news() {
                    self.send(ServoEvent::Step(report));
                }
            }
        }

        /// 溜められなければ捨てて数える。**待たない。**
        fn send(&self, event: ServoEvent) {
            if self.events.try_send(event).is_err() {
                self.lost_events.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}
