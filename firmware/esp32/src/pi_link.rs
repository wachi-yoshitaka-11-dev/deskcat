//! Pi linkの受信の振り分けと、Pi linkのUARTへの書き込み（仕様の「受信動作」）。
//!
//! Pi linkを持つbuild（どのbuildが持つかは`main.rs`のmodule doc「buildの構成」節）で使う。main loopがPi linkの
//! UARTから読んだbyteを[`PiLink::on_bytes`]へ渡す。`PiLink`は行を組み立ててdecodeし、受信の順に
//! 次のとおり扱う。
//!
//! | 受けたもの | 扱い |
//! |---|---|
//! | `ack` | 応答しない。logで分類する（ESP32はACKを要する要求をPiへ送らない） |
//! | `hello` | `deskcat_core::protocol::PiSession::handle_hello`のACKを書く（首のthreadが入れ替わりを済ませた後。`crate::servo_task`）。新しいsessionを確立した場合は、受信の途切れの見張りを始める |
//! | `ping` | `PiSession::handle_ping`のACKを書く |
//! | `get_status` | `PiSession::handle_get_status`のACKと`status`を書く（下記） |
//! | `set_expression` | `deskcat_core::face::judge`で判定する（session→値の範囲→LCDの準備の順。仕様の「受信動作」）。受理なら`crate::face::FaceState`へ記録して`ok`のACKを書く。拒否なら該当のcodeの拒否ACKを書く。**製品buildと`face-21`試験buildが受理できる。表情を持たない試験buildは`hardware_unavailable`、bring-upの間は`busy`で拒否する**（仕様の「Error code」） |
//! | `show_text` | 現在のPi sessionを確認し、LCDが使える場合は`crate::face::FaceDrawer::show_text`へ渡す。受理なら`ok`、文字・時間が描画範囲外なら`out_of_range`、LCDが使えなければ`busy`または`hardware_unavailable`、session未確立なら`stale_session`のACKを書く |
//! | （受信ではない）`tapped`、`shaken`（揺れの設定に値が入ったときだけ） | 製品buildと`tap-21`試験buildが、`hello`でPi sessionが確立した後に[`send_event`]で書く。受信の振り分けとは別の経路である（`crate::tap`） |
//! | `boot` | `unknown_type`の拒否ACKを書く（仕様の「受信動作」の表「方向が逆のsession確立message」） |
//! | `play_motion` | session権限（現在のPi `sid`でなければ`stale_session`。仕様の「受信動作」の手順8）→`deskcat_core::safety::MotionDispatch::handle`の順に扱い、受理なら`ok`、断れば拒否のACKを書く（下記「`play_motion`」）。**`LimitedServo`を作らない間（`crate::servo_path::product`が`None`）は、必ず拒否し、どのservoのcodeにも渡さない** |
//! | `status` | 応答しない（ESP32→Piのmessageである）。logで分類する |
//! | decodeで拒否した行 | logで分類し、応答しない（長すぎる行を含む。仕様の「Transport」の既知の逸脱、「Error code」） |
//!
//! 応答のEnvelopeの`(sid, id)`は`BootSession::next_envelope`が払い出す（`crate::boot_session`の
//! module doc「ESP32の`(sid, id)`の採番」）。
//!
//! # `get_status`への`status`の順序（仕様の「`get_status`」）
//!
//! `get_status`への`status: ok`のACKと`status`は、1つのbufferへ連結し、1回の[`write_line`]で
//! 送信のring bufferへ積む。Pi linkのUARTへ書くのは、このmoduleの応答と`BootSession`の`boot`の
//! 1回の送出と、製品build／`tap-21`試験buildが[`send_event`]で送る`tapped`と`shaken`（揺れの設定に値が入ったときだけ）と、製品buildが同じく送る`head_touched`と`environment`と、首の動きが時間の上限に達したときの`servo_fault`だけであり、どれもmain loopの同じtaskから呼ぶ。そのため、連結した2行の間に他の行は
//! 入らない。health snapshot（`main.rs`の`emit_health_snapshot`）はUART0のlogであり、Pi linkへ
//! `status`を送らない。
//!
//! # `play_motion`
//!
//! `MotionDispatch`のcatalogは空（`crate::servo_path::motion_catalog`）で、**これを変更する経路は無い**（motion名は
//! 未確定。仕様の「`play_motion`」）。そのため、現在の`sid`の`play_motion`は、それまでに受けた最大より大きい`id`なら
//! `invalid_payload`（`MotionCatalog`に無い名前）で拒否して最大の`id`を進め、最大以下の`id`（同じ`id`の再送を含む）は
//! `duplicate_expired`で拒む。現在のsessionでない`sid`は
//! `stale_session`で、最大の`id`は進めない。**`LimitedServo`を作らない間（`crate::servo_path::product`が`None`）は、`admit`は`UnknownMotion`で拒否し、
//! `LimitedServo`も`Limiter`も呼ばない。****そのため`busy`は返らない。**
//! この間は、catalogに名前があっても`invalid_payload`で拒否し、logに残す。
//!
//! 最大の`id`を戻すのは、`hello`が新しいPi sessionを確立したとき（`HelloOutcome::Established`）だけである。
//! Session・duplicate・catalogの判定はhostでも試せる`MotionDispatch`と共用する。
//! 実行側のhost testは仮のrelative motionを使い、実機のmotion受理を証明しない。
//!
//! # 実装していないもの
//!
//! - `ProtocolCounters`を増やすこと（`health.rs`のmodule doc）。分類はlogだけであり、`get_status`へ返す
//!   `status`のcounterは0のままである。
//!
//! # 確かめていないこと
//!
//! `firmware/esp32`はhostのworkspaceから除外されており、`esp_idf_svc`へ依存するため、
//! このmoduleと`crate::boot_session`はhost testでは動かせない。Pi sessionの判定（`PiSession`）は
//! `deskcat_core`にあり、host testを持つ。
//! 共用する`MotionDispatch`はhost testを持つが、firmwareからの呼び出しは含まない。

use deskcat_core::face::DisplayState;
use deskcat_core::protocol::{
    encode_line, Ack, AckStatus, Cause, ErrorCode, Frame, HelloOutcome, LineReceiver, Message,
    Outcome, PiSession, PlayMotion, Rejection,
};
#[cfg(deskcat_reads_touch)]
use deskcat_core::safety::Touch;
use deskcat_core::safety::{
    admit_pi, HeldEvent, LimiterCounters, LinkWatch, MotionDispatch, MotionSession, MotionSink,
    PiMotion, RunEnd,
};
#[cfg(feature = "link-gap-20")]
use deskcat_core::safety::{RxGapStats, RX_GAP_BIN_UPPER_MS};
use esp_idf_svc::hal::uart::UartDriver;

use crate::boot_session::BootSession;
use crate::face::{FaceDrawer, FaceState};
use crate::health::Health;
use crate::servo_path::{motion_catalog, play_limits, resolve_plan, LINK_LOSS_TIMEOUT_MS};
use crate::servo_task::{Report, ServoEvent, ServoTask};

/// Pi linkが参照するLCDの状態と描画器。表情を持たない試験構成では描画器を持たない。
pub struct FaceTargets<'a, 'd> {
    pub state: &'a mut FaceState,
    pub drawer: Option<&'a mut FaceDrawer<'d>>,
}

/// Pi linkの受信の状態。
pub struct PiLink {
    receiver: LineReceiver,
    pi: PiSession,
    /// 現在のPi sessionの`play_motion`の最大の`id`と空catalog。session遷移で最大の`id`を戻す。
    motion_dispatch: MotionDispatch,
    /// 首のthreadの口。製品buildは値が無い間`None`（`crate::servo_path::product`）。
    servo: Option<ServoTask>,
    /// Piからの受信の見張り（`LINK_LOSS_TIMEOUT_MS`）。`hello`でPi sessionが確立してから始める。
    /// **表示のためだけに使う**（[`PiLink::link_alive`]）。途切れでservoを止める判定は、首のthreadが別に持つ。
    link_watch: LinkWatch,
    /// `hello`が新しいPi sessionを確立するたびに1増やす（`wrapping_add`）。保留中のtapが、sessionの入れ替わりを
    /// 越えて送られないよう、`deskcat_core::sensor::tap::TapFilter::on_session`へ渡す。比べるのは「等しいか」だけである。
    session_epoch: u32,
    /// 現在のPi sessionのframeの到着の間隔（`link-gap-20`のbuildだけ。観測だけで、判定に使わない）。
    #[cfg(feature = "link-gap-20")]
    rx_gap: RxGapStats,
    /// `link_gap_bins`の行を出したか。
    #[cfg(feature = "link-gap-20")]
    link_gap_header_logged: bool,
}

impl PiLink {
    /// 未確立のPi sessionで作る。
    pub fn new(servo: Option<ServoTask>) -> Self {
        Self {
            servo,
            link_watch: LinkWatch::new(LINK_LOSS_TIMEOUT_MS),
            session_epoch: 0,
            #[cfg(feature = "link-gap-20")]
            rx_gap: RxGapStats::new(),
            #[cfg(feature = "link-gap-20")]
            link_gap_header_logged: false,
            receiver: LineReceiver::with_protocol_limit(),
            pi: PiSession::new(),
            motion_dispatch: MotionDispatch::new(motion_catalog()),
        }
    }

    /// debug consoleの1行を、Pi由来の`play_motion`と同じ`MotionDispatch`のcatalogへ渡す
    /// （`debug-motion-19` feature付きのbuildだけ）。
    ///
    /// `hello`でPi sessionが確立していない間は、Pi由来と同じく`admit`へ届かず拒否する。
    /// **session（`sid`）・duplicateの検査は通らない**
    /// （`MotionDispatch::handle_debug`のdoc）。**`LimitedServo`を作らない間は何も渡さず、`UnknownMotion`で拒否する**（`on_play_motion`と同じ）。
    /// 作れば、Pi由来と同じ`Limiter`（同じcounter）へ、首のthreadを通して届く。
    #[cfg(feature = "debug-motion-19")]
    pub fn on_debug_line(&mut self, line: &str) {
        let motion = match deskcat_core::safety::parse_debug_line(line) {
            Ok(motion) => motion,
            Err(err) => {
                log::warn!("debug_motion_unparsed reason={err:?}");
                return;
            }
        };
        let name = motion.name;
        let session_established = self.session_established();
        let sink = self
            .servo
            .as_mut()
            .map(|servo| servo as &mut dyn MotionSink);
        let result = deskcat_core::safety::admit_debug(
            &self.motion_dispatch,
            session_established,
            name,
            motion.target,
            sink,
        );
        match result {
            Ok(()) => log::info!("debug_motion name={name:?} outcome=admitted"),
            Err(refusal) => log::error!("debug_motion_rejected name={name:?} reason={refusal:?}"),
        }
    }

    /// `status`の`servo.limiter`へ渡す累計。`LimitedServo`が無ければ（首のthreadを起動できなかったときも）`None`（省略）。
    pub fn servo_counters(&self) -> Option<LimiterCounters> {
        self.servo
            .as_ref()
            .filter(|servo| servo.status().is_some())
            .map(MotionSink::counters)
    }

    /// `hello`でPi sessionが確立しているか。eventの送出と、保留中のtapの扱いに使う。
    #[must_use]
    // 呼ぶ側（tap・touch・`environment`・debugの指示）をどれも持たない試験buildでは、読まれない。
    #[cfg_attr(
        not(any(
            feature = "tap-21",
            feature = "debug-motion-19",
            deskcat_product_mode,
            deskcat_reads_touch
        )),
        allow(dead_code)
    )]
    pub fn session_established(&self) -> bool {
        self.pi.pi_sid().is_some()
    }

    /// `hello`が新しいPi sessionを確立した回数（`wrapping_add`）。
    #[must_use]
    // `tap-21`も製品buildも持たない試験構成では、呼ぶ側（`main.rs`のtapのpoll）が無く、読まれない。
    #[cfg_attr(not(any(feature = "tap-21", deskcat_product_mode)), allow(dead_code))]
    pub fn session_epoch(&self) -> u32 {
        self.session_epoch
    }

    /// Piからの受信の見張りが生きているか（`LinkWatch::is_alive`）。**servoの有無によらない**（表示のためで、
    /// 途切れの判定とstopは首のthreadだけが行う）。見張りは`hello`の確立から始まる（`on_frame`）。
    #[cfg(any(feature = "bringup-led-514", deskcat_product_led))]
    pub fn link_alive(&self, now_ms: u64) -> bool {
        self.link_watch.is_alive(now_ms)
    }

    /// `link_alive`が`false`へ変わる時刻。生きている間だけ`Some`。main loopの待ち（`until`）へ足す。
    #[cfg(any(feature = "bringup-led-514", deskcat_product_led))]
    pub fn link_alive_until_ms(&self, now_ms: u64) -> Option<u64> {
        self.link_watch
            .alive_until_ms()
            .filter(|until| *until > now_ms)
    }

    /// 現在のPi sessionのframeの到着を`link-gap-20`の統計へ足す（featureなしのbuildでは何もしない）。
    #[cfg(feature = "link-gap-20")]
    fn observe_rx_gap(&mut self, now_ms: u64) {
        self.rx_gap.note_rx(now_ms);
    }

    #[cfg(not(feature = "link-gap-20"))]
    fn observe_rx_gap(&mut self, _now_ms: u64) {}

    /// 新しいPi sessionの確立で、到着の間隔の基準を戻す（featureなしのbuildでは何もしない）。
    #[cfg(feature = "link-gap-20")]
    fn restart_rx_gap(&mut self) {
        self.rx_gap.restart_session();
    }

    #[cfg(not(feature = "link-gap-20"))]
    fn restart_rx_gap(&mut self) {}

    /// 到着の間隔の統計を1行logへ出す（`link-gap-20`のbuildだけ。health snapshotと同じ周期でmain loopが呼ぶ）。
    ///
    /// ```text
    /// link_gap uptime_ms=<..> gaps=<n> max_ms=<..> max_at_ms=<..> window_max_ms=<..> sum_ms=<..> bins=<n0,n1,..,n9>
    /// ```
    ///
    /// - `gaps`：数えた間隔の件数。`max_ms`・`max_at_ms`・`sum_ms`・`bins`は起動からの累計。
    /// - `window_max_ms`：前の行から今までの最大（行ごとに戻る）。
    /// - `bins`：上端が`RX_GAP_BIN_UPPER_MS`（ms、その値以下）の区間の件数。最後の区間は最大の上端を超えたもの。
    ///   上端の一覧は、最初の1回だけ`link_gap_bins`の行で出す。
    ///
    /// 1行の項目は固定で、frameの数に比例して長くならない（桁数だけが変わる）。**frameの内容は出さない。**
    #[cfg(feature = "link-gap-20")]
    pub fn log_link_gap(&mut self, now_ms: u64) {
        if !self.link_gap_header_logged {
            self.link_gap_header_logged = true;
            log::info!(
                "link_gap_bins upper_ms={:?} last=overflow",
                RX_GAP_BIN_UPPER_MS
            );
        }
        let window_max_ms = self.rx_gap.take_window_max_ms();
        let bins = self.rx_gap.bins();
        log::info!(
            "link_gap uptime_ms={now_ms} gaps={} max_ms={} max_at_ms={} window_max_ms={window_max_ms} sum_ms={} bins={}",
            self.rx_gap.gaps(),
            self.rx_gap.max_ms(),
            self.rx_gap.max_at_ms(),
            self.rx_gap.sum_ms(),
            bins.iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(",")
        );
    }

    /// 現在のPi sessionの受信の時刻を、表示と首のthreadの見張りへ伝える。
    fn note_rx(&mut self, now_ms: u64) {
        self.link_watch.note_rx(now_ms);
        if let Some(servo) = self.servo.as_ref() {
            servo.note_rx(now_ms);
        }
    }

    /// touchを読んだ直後に呼ぶ。**呼ばれない間は読みが古くなり、首のthreadが止める**（`ServoMailbox::note_touch`）。
    #[cfg(deskcat_reads_touch)]
    pub fn note_touch(&self, touch: Touch, read_at_ms: u64) {
        if let Some(servo) = self.servo.as_ref() {
            servo.note_touch(touch, read_at_ms);
        }
    }

    /// 首のthreadで起きたことを、main loopの1周ごとにlogへ出す。動きが時間の上限に達していたら、Piへ送る知らせを返す
    /// （`Ended::fault`）。**止める処理は、首のthreadが済ませている。**
    ///
    /// 受信の途切れ・sessionの置き換え・`tick`の失敗で止めたときは、上限を超えていても返さない。
    /// 首はPi sessionの確立の後にだけ動き始めるので、返すときsessionは必ずある。
    #[must_use = "Piへ送る"]
    pub fn take_servo_faults(&self) -> Vec<Message> {
        let mut faults = Vec::new();
        let Some(servo) = self.servo.as_ref() else {
            return faults;
        };
        for event in servo.events() {
            match event {
                ServoEvent::Step(report) => {
                    log_servo_report(&report);
                    let fault = report.ended.and_then(|ended| ended.fault());
                    faults.extend(fault.map(Message::ServoFault));
                }
                ServoEvent::WatchdogFeedFailed { error, stop } => {
                    log::error!(
                        "servo_wdt_feed_failed error={error} stop={stop:?}. 起動し直すまで動かさない。以後の失敗はlogへ出さない"
                    );
                }
            }
        }
        let lost = servo.take_lost_events();
        if lost > 0 {
            log::error!("servo_events_lost count={lost}");
        }
        faults
    }

    /// Pi linkのUARTから読めた生byteを渡す。`now_ms`は単調に増える時刻（`Health::uptime_ms`）である。
    pub fn on_bytes(
        &mut self,
        buf: &[u8],
        now_ms: u64,
        boot: &mut BootSession,
        health: &Health,
        face: &mut FaceTargets<'_, '_>,
        uart: &mut UartDriver<'_>,
    ) {
        // `drain`のclosureは`&mut self`を借りられないため、結果を受信の順に集めてから扱う。
        let mut outcomes: Vec<Outcome> = Vec::new();
        self.receiver.drain(buf, |outcome| outcomes.push(outcome));
        for outcome in outcomes {
            match outcome {
                Outcome::Frame(frame) => self.on_frame(frame, now_ms, boot, health, face, uart),
                Outcome::Rejected(rejection) => on_rejected(&rejection),
            }
        }
    }

    fn on_frame(
        &mut self,
        frame: Frame,
        now_ms: u64,
        boot: &mut BootSession,
        health: &Health,
        face: &mut FaceTargets<'_, '_>,
        uart: &mut UartDriver<'_>,
    ) {
        let Frame { envelope, message } = frame;
        let (sid, id) = (envelope.sid, envelope.id);
        // 仮置き：現在のPi sessionのframeを受信とみなす（heartbeatの方式はPROTO-TBD-010）。
        // 見張りは`hello`でPi sessionが確立してから始まる（現在のPi `sid`があるのは確立の後だけである）。
        let noted_before_hello = self.pi.pi_sid() == Some(sid);
        if noted_before_hello {
            self.note_rx(now_ms);
            self.observe_rx_gap(now_ms);
        }
        match message {
            Message::Ack(ack) => {
                log::error!(
                    "pi_rx_unexpected_ack sid={sid} reply_sid={} reply_to={}",
                    ack.reply_sid,
                    ack.reply_to
                );
            }
            Message::Hello(hello) => {
                let handled = self.pi.handle_hello(sid, id);
                // 新しいPi sessionの確立では、sessionをまたぐ間隔を数えない（次のframeを基準にする）。
                if matches!(handled.outcome, HelloOutcome::Established { .. }) {
                    self.restart_rx_gap();
                    self.session_epoch = self.session_epoch.wrapping_add(1);
                }
                // 新しいPi sessionの確立は、旧sessionの最大の`id`を戻す唯一の経路である。
                // 別のsessionを置き換え、出力の口が一度でもmotionを始めていたときは、ACKを返す前にservoも止める。
                let established = match handled.outcome {
                    HelloOutcome::Established { replaced, .. } => Some(replaced),
                    _ => None,
                };
                if let Some(replaced) = established {
                    // 旧sessionの最大の`id`を戻し、首のthreadに入れ替わりを伝える（要れば止める）。下の`note_rx`より先に行う。
                    self.motion_dispatch.on_new_session();
                    if let Some(servo) = self.servo.as_ref() {
                        servo.begin_session(replaced.is_some(), now_ms);
                    }
                }
                if self.pi.pi_sid() == Some(sid) {
                    self.note_rx(now_ms);
                    // 上で数えたframeを二重に数えない。確立で基準を戻した場合は、このframeを新しい基準にする。
                    if !noted_before_hello
                        || matches!(handled.outcome, HelloOutcome::Established { .. })
                    {
                        self.observe_rx_gap(now_ms);
                    }
                }
                log::info!(
                    "pi_rx_hello sid={sid} id={id} reason={:?} outcome={:?}",
                    hello.reason,
                    handled.outcome
                );
                // **首のthreadが入れ替わりを済ませるまで、ACKを返さない。**Piは同じ`hello`を送り直すので、そのときに確かめ直す
                // （再送への保持したACKも、ここを通る）。
                if self.pi.pi_sid() == Some(sid)
                    && !self.servo.as_ref().is_none_or(ServoTask::wait_session_done)
                {
                    log::error!(
                        "servo_session_change_timeout sid={sid} id={id}. helloへのACKを返さない"
                    );
                    return;
                }
                send(vec![handled.reply], boot, health, uart);
            }
            Message::Ping => {
                send(vec![self.pi.handle_ping(sid, id)], boot, health, uart);
            }
            Message::GetStatus => {
                let limiter = self.servo_counters();
                let (ack, status) = self
                    .pi
                    .handle_get_status(sid, id, health.to_status(limiter));
                let mut replies = vec![ack];
                replies.extend(status);
                send(replies, boot, health, uart);
            }
            Message::SetExpression(command) => {
                let current = self.pi.pi_sid() == Some(sid);
                let reply = match deskcat_core::face::judge(
                    &command,
                    current,
                    face.state.display_state(),
                ) {
                    Ok(name) => {
                        face.state.request(name);
                        log::info!("pi_rx_set_expression sid={sid} id={id} name={name:?} accepted");
                        Message::Ack(Ack {
                            reply_sid: sid,
                            reply_to: id,
                            status: AckStatus::Ok,
                            code: None,
                            detail: None,
                        })
                    }
                    Err(code) => {
                        log::error!(
                            "pi_rx_set_expression_rejected sid={sid} id={id} code={}",
                            code.as_str()
                        );
                        rejection_ack(sid, id, code)
                    }
                };
                send(vec![reply], boot, health, uart);
            }
            Message::ShowText(command) => {
                let result = if self.pi.pi_sid() != Some(sid) {
                    Err(ErrorCode::StaleSession)
                } else {
                    match face.state.display_state() {
                        DisplayState::Unavailable => Err(ErrorCode::HardwareUnavailable),
                        DisplayState::Busy => Err(ErrorCode::Busy),
                        DisplayState::Ready => match face.drawer.as_deref_mut() {
                            Some(drawer) => drawer
                                .show_text(&command.text, command.duration_ms, now_ms)
                                .map_err(deskcat_core::face::text::TextError::code),
                            None => {
                                log::error!(
                                    "pi_rx_show_text_ready_without_drawer sid={sid} id={id}"
                                );
                                Err(ErrorCode::HardwareUnavailable)
                            }
                        },
                    }
                };
                let reply = match result {
                    Ok(()) => {
                        log::info!("pi_rx_show_text sid={sid} id={id} accepted");
                        Message::Ack(Ack {
                            reply_sid: sid,
                            reply_to: id,
                            status: AckStatus::Ok,
                            code: None,
                            detail: None,
                        })
                    }
                    Err(code) => {
                        log::error!(
                            "pi_rx_show_text_rejected sid={sid} id={id} code={}",
                            code.as_str()
                        );
                        rejection_ack(sid, id, code)
                    }
                };
                send(vec![reply], boot, health, uart);
            }
            Message::Boot(_) => {
                log::error!("pi_rx_reverse_boot sid={sid} id={id}");
                send(
                    vec![rejection_ack(sid, id, ErrorCode::UnknownType)],
                    boot,
                    health,
                    uart,
                );
            }
            Message::PlayMotion(command) => {
                let reply = self.on_play_motion(sid, id, &command);
                send(vec![reply], boot, health, uart);
            }
            other => {
                log::error!(
                    "pi_rx_unhandled_frame type={} sid={sid} id={id}",
                    other.type_str()
                );
            }
        }
    }
}

impl PiLink {
    /// `play_motion`を、session権限→duplicateの順に扱い、返すACKを作る（仕様の「受信動作」の手順8・10）。
    ///
    /// **`LimitedServo`を作らない間は何も渡さない。**空catalogのため`admit`は呼ばれない。
    fn on_play_motion(&mut self, sid: u32, id: u32, command: &PlayMotion) -> Message {
        let sink = self
            .servo
            .as_mut()
            .map(|servo| servo as &mut dyn MotionSink);
        let outcome = admit_pi(
            &mut self.motion_dispatch,
            MotionSession::new(self.pi.pi_sid()),
            PiMotion { sid, id, command },
            play_limits(),
            resolve_plan,
            sink,
        );
        let state = self.servo.as_ref().and_then(ServoTask::status);
        match outcome.code() {
            None => {
                log::info!(
                    "pi_rx_play_motion sid={sid} id={id} outcome={outcome:?} held={:?}",
                    state.map(|state| state.is_holding)
                );
                Message::Ack(Ack {
                    reply_sid: sid,
                    reply_to: id,
                    status: AckStatus::Ok,
                    code: None,
                    detail: None,
                })
            }
            Some(code) => {
                log::error!(
                    "pi_rx_play_motion_rejected sid={sid} id={id} code={} outcome={outcome:?} touch_refusals={:?} touch_unknown_refusals={:?}",
                    code.as_str(),
                    state.map(|state| state.touch_refusals),
                    state.map(|state| state.touch_unknown_refusals)
                );
                rejection_ack(sid, id, code)
            }
        }
    }
}

/// 首のthreadの1周で起きたことをlogへ出す。
fn log_servo_report(report: &Report) {
    let Report { now_ms, counts, .. } = report;
    let log_stop = |stop: &Result<(), _>| {
        if let Err(err) = stop {
            log::error!(
                "servo_stop_failed error={err} stop_failures={}",
                counts.stop_failures
            );
        }
    };
    if let Some(stop) = &report.withdrawn {
        log::error!("servo_command_withdrawn now_ms={now_ms} reason=reply_timeout");
        log_stop(stop);
    }
    if let Some(change) = &report.session {
        if change.discarded {
            log::warn!("servo_held_motion_discarded reason=new_session now_ms={now_ms}");
        }
        if let Some(stop) = &change.stop {
            log::warn!("servo_stop_on_new_session now_ms={now_ms}");
            log_stop(stop);
        }
    }
    if let Some(lost) = &report.link_lost {
        log::error!("pi_link_lost now_ms={now_ms} losses={}", lost.losses);
        log_stop(&lost.stop);
    }
    if let Some(held) = report.held {
        let reason = match held {
            HeldEvent::Started => None,
            HeldEvent::LinkLost => Some("link_lost"),
            HeldEvent::TouchUnknown => Some("touch_unknown"),
            HeldEvent::Expired => Some("expired"),
        };
        match reason {
            None => log::info!("servo_held_motion_started now_ms={now_ms}"),
            Some(reason) => log::warn!(
                "servo_held_motion_discarded reason={reason} now_ms={now_ms} discards={}",
                counts.held_discards
            ),
        }
    }
    if let Some(err) = &report.resume_error {
        log::error!(
            "servo_resume_failed error={err} resume_failures={}",
            counts.resume_failures
        );
    }
    if let Some(ended) = &report.ended {
        let (level, event) = match ended.reason {
            RunEnd::Completed => (log::Level::Info, "servo_motion_completed"),
            RunEnd::Touched => (log::Level::Info, "servo_motion_touched"),
            RunEnd::TouchUnknown => (log::Level::Warn, "servo_motion_touch_unknown"),
            RunEnd::TimeLimit => (log::Level::Error, "servo_motion_time_limit"),
            RunEnd::PointRejected(rejection) => {
                log::error!("servo_motion_point_rejected reason={rejection}");
                (log::Level::Error, "servo_motion_aborted")
            }
        };
        // 上限を過ぎてから止めたら、理由によらず警告にする（`Level`は重いほど小さい）。
        let level = if ended.over_ms > 0 {
            level.min(log::Level::Warn)
        } else {
            level
        };
        log::log!(
            level,
            "{event} now_ms={now_ms} ran_ms={} over_ms={} time_stops={} late_ends={} touch_lost_stops={}",
            ended.ran_ms,
            ended.over_ms,
            counts.time_stops,
            counts.late_ends,
            counts.touch_lost_stops
        );
        log_stop(&ended.stop);
    }
    if let Some(failed) = &report.tick_failed {
        log::error!("servo_tick_failed_stopped error={}", failed.error);
        log_stop(&failed.stop);
    }
    match &report.stop_retry {
        None => {}
        Some(Ok(())) => log::warn!(
            "servo_stop_retry_succeeded stop_failures={}",
            counts.stop_failures
        ),
        Some(Err(err)) => log::error!(
            "servo_stop_retry_failed error={err} stop_failures={}",
            counts.stop_failures
        ),
    }
}

/// decodeで拒否した行を扱う（module docの表）。
fn on_rejected(rejection: &Rejection) {
    match rejection.cause() {
        Cause::InvalidUtf8 { valid_up_to } => {
            log::error!("pi_rx_invalid_utf8 valid_up_to={valid_up_to}");
        }
        Cause::Decode => log::error!("pi_rx_decode_rejected code={}", rejection.code().as_str()),
        Cause::Oversize => log::error!("pi_rx_oversize_line"),
        _ => log::error!("pi_rx_rejected_unknown_cause"),
    }
}

fn rejection_ack(reply_sid: u32, reply_to: u32, code: ErrorCode) -> Message {
    Message::Ack(Ack {
        reply_sid,
        reply_to,
        status: AckStatus::Rejected,
        code: Some(code),
        detail: None,
    })
}

/// ESP32からのevent（`tapped`など。仕様の「ESP32からPiへのmessage」）を1つ送る。
///
/// **ACKを待たず、再送しない。**仕様の「受信動作」の表はeventを要求として扱わない（応答を返さない）が、ACKの要否そのものは仕様の「Retryとduplicate処理」の
/// 受け入れ前TBD（「ACKを必要とするmessage」）で未決である。`write_line`が失敗した場合は、その行のeventを失い、
/// logにだけ残る（`pi_uart_write_failed`か`pi_uart_write_stalled`）。
///
/// Pi sessionが確立している（[`PiLink::session_established`]）ことは、呼び出し側が確かめる。
pub fn send_event(
    message: Message,
    boot: &mut BootSession,
    health: &Health,
    uart: &mut UartDriver<'_>,
) {
    send(vec![message], boot, health, uart);
}

/// `messages`を順に新しい`(sid, id)`でencodeし、連結して1回の[`write_line`]で書く。
///
/// `id`を払い出せない、またはencodeできないmessageがあれば、そこから後ろは書かない
/// （`get_status`のACKを書けないときに、`status`だけを書かないため。仕様の「`get_status`」）。
fn send(
    messages: Vec<Message>,
    boot: &mut BootSession,
    health: &Health,
    uart: &mut UartDriver<'_>,
) {
    let mut out = String::new();
    let mut sent: Vec<(&'static str, u32)> = Vec::new();
    for message in messages {
        let Some(envelope) = boot.next_envelope(health.uptime_ms()) else {
            break;
        };
        let type_name = message.type_str();
        let id = envelope.id;
        match encode_line(&Frame::new(envelope, message)) {
            Ok(line) => {
                out.push_str(&line);
                sent.push((type_name, id));
            }
            Err(err) => {
                log::error!("pi_tx_encode_failed type={type_name} id={id} error={err}");
                break;
            }
        }
    }
    if !out.is_empty() && write_line(uart, out.as_bytes()) {
        log::info!("pi_tx frames={sent:?} bytes={}", out.len());
    }
}

/// encode済みの1行、または連結した複数行を、Pi linkのUARTの送信のring bufferへ積む。
/// 全byteを積めたら`true`を返す。
pub fn write_line(uart: &mut UartDriver<'_>, bytes: &[u8]) -> bool {
    // 仕様の「Transport」は行の分断を禁じている。この保証は、esp-idf-hal
    // `UartDriver::write`が呼ぶ`uart_write_bytes`→`uart_tx_all`が
    // `portMAX_DELAY`でblockし、1回の呼び出しで渡した全byteを
    // tx ring bufferへ積み終える（wireへ送り終えるまでではない）か
    // （成功時は常に`Ok(bytes.len())`）、入力検証エラーで即座に
    // 失敗するかのどちらかであること（`esp_driver_uart/src/uart.c`の
    // `uart_tx_all`で確認済み。部分書き込みで戻る経路が無い）に依る。
    // **このloopが部分書き込みを繰り返して完了させているわけではない。**
    // `Ok(0)`／`Err`は現状の実装では実質到達しないが、型として
    // 有り得る以上、到達したら送出を諦める（行の途中で戻り値を無視して
    // 送り続けることはしない）。
    let mut written = 0;
    while written < bytes.len() {
        match uart.write(&bytes[written..]) {
            Ok(0) => {
                log::error!("pi_uart_write_stalled written={written}");
                return false;
            }
            Ok(n) => written += n,
            Err(err) => {
                log::error!("pi_uart_write_failed error={err} written={written}");
                return false;
            }
        }
    }
    true
}
