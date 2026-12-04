//! Serial simulator test。
//!
//! 受け入れ条件は「**Serial simulator testで一般的なfailureを網羅する**」であり、
//! 「動く場合」だけのtestにしない。ここで再現するのは次である。
//!
//! - 1byteずつしか読めない／書けない（partial I/O）
//! - lineの途中でEOF（`Ok(0)`）
//! - `WouldBlock`／`Interrupted`／`TimedOut`／`BrokenPipe`／`PermissionDenied`
//! - 行長上限を超えた行が流れてくる
//! - 送信queue満杯時のdropとcounter増加
//! - reconnect試行が上限に達して停止する
//! - JSON化されていない行（debug logの見た目、invalid UTF-8）が混ざる
//!
//! 実deviceは開かない。[`Transport`]へfakeを注入する。

use core::time::Duration;
use std::collections::VecDeque;
use std::io;

use deskcat_core::protocol::{
    Ack, AckStatus, Boot, Cause, DisplayStatus, Envelope, ErrorCode, Frame, Hello, HelloReason,
    Message, Outcome, ProtocolCounters, SensorStatus, ServoStatus, Status, decode_line,
    encode_line, limits,
};
use deskcatd::serial::{
    ConfigError, ConnectionState, Enqueued, Outbox, Pump, ReconnectPolicy, SendError, SerialConfig,
    Session, StopReason, Transport,
};

/// 台本どおりに振る舞うfake transport。
#[derive(Debug, Default)]
struct Sim {
    /// `read`が1回ごとに返すもの。
    reads: VecDeque<io::Result<Vec<u8>>>,
    /// `write`が1回で受け付ける最大byte数。`None`は全部受け付ける。
    write_chunk: Option<usize>,
    /// `write`が返すerror。先頭から消費する。
    write_errors: VecDeque<io::Error>,
    /// 実際に書けたbyte列。
    written: Vec<u8>,
    /// `flush`が呼ばれた回数。**bufferを持つtransportでは、`write`が受け取った
    /// だけではbyteは届かない。**呼ばれていないことを検出できるようにする。
    flushes: usize,
    /// `flush`が返すerror。先頭から消費する。
    flush_errors: VecDeque<io::Error>,
}

impl Sim {
    fn with_reads(reads: Vec<io::Result<Vec<u8>>>) -> Self {
        Self {
            reads: reads.into(),
            ..Self::default()
        }
    }

    /// 入力を1byteずつ配る台本を作る。
    fn byte_at_a_time(input: &[u8]) -> Self {
        Self::with_reads(input.iter().map(|b| Ok(vec![*b])).collect())
    }
}

impl Transport for Sim {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self.reads.pop_front() {
            Some(Ok(bytes)) => {
                let n = bytes.len().min(buf.len());
                buf[..n].copy_from_slice(&bytes[..n]);
                // **入りきらなかった分を捨てない。**捨てるfakeは実物より
                // 都合がよく、行長上限のような境界のtestを素通りさせる。
                if n < bytes.len() {
                    self.reads.push_front(Ok(bytes[n..].to_vec()));
                }
                Ok(n)
            }
            Some(Err(err)) => Err(err),
            // 台本を使い切ったら「今はdataが無い」を表す。EOFと混ぜない。
            None => Err(io::Error::from(io::ErrorKind::WouldBlock)),
        }
    }

    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if let Some(err) = self.write_errors.pop_front() {
            return Err(err);
        }
        let n = self
            .write_chunk
            .map_or(buf.len(), |chunk| chunk.min(buf.len()));
        self.written.extend_from_slice(&buf[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flushes += 1;
        if let Some(err) = self.flush_errors.pop_front() {
            return Err(err);
        }
        Ok(())
    }
}

fn config() -> SerialConfig {
    // device名は台本の中だけの値である。実機のdevice名は未確認であり、
    // ここで確定させない。
    SerialConfig::new("/dev/simulated", 115_200).expect("設定は妥当である")
}

/// test用のduplicate履歴の方針。**値はtestの都合であり、`PROTO-TBD-005`の候補ではない。**
fn duplicate_policy() -> deskcatd::serial::DuplicatePolicy {
    deskcatd::serial::DuplicatePolicy::new(8, Duration::from_secs(1)).expect("0ではない")
}

fn connected_session() -> Session {
    let mut session = Session::new(config(), 90_312);
    session.note_connected();
    session
}

fn hello() -> Message {
    Message::Hello(Hello {
        host: "deskcatd".to_owned(),
        version: "0.1.0".to_owned(),
        reason: HelloReason::Startup,
    })
}

fn ping_line(id: u32) -> String {
    let frame = Frame::new(
        Envelope {
            v: limits::PROTOCOL_VERSION,
            sid: 41_207,
            id,
            ts_ms: 100,
        },
        Message::Ping,
    );
    encode_line(&frame).expect("encodeできる")
}

/// 1byteずつしか読めなくてもlineは復元される。
#[test]
fn a_line_delivered_one_byte_at_a_time_is_reassembled() {
    let line = ping_line(7);
    let mut sim = Sim::byte_at_a_time(line.as_bytes());
    let mut session = connected_session();

    let mut frames = Vec::new();
    for _ in 0..line.len() {
        let _ = session.pump_read(&mut sim, |outcome| {
            if let Outcome::Frame(frame) = outcome {
                frames.push(frame);
            }
        });
    }

    assert_eq!(frames.len(), 1, "分割されても1件だけ復元される");
    assert_eq!(frames[0].envelope.identity(), (41_207, 7));
    assert_eq!(session.counters().frames_in, 1);
    assert_eq!(session.state(), ConnectionState::Connected);
}

/// `Ok(0)`はEOFである。「今はdataが無い」と読み違えない。
#[test]
fn eof_in_the_middle_of_a_line_is_a_disconnect_not_a_lack_of_data() {
    let line = ping_line(1);
    let half = &line.as_bytes()[..line.len() / 2];
    let mut sim = Sim::with_reads(vec![Ok(half.to_vec()), Ok(Vec::new())]);
    let mut session = connected_session();

    assert!(matches!(
        session.pump_read(&mut sim, |_| {}),
        Pump::Progress(_)
    ));
    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::Disconnected);
    assert_eq!(session.state(), ConnectionState::Disconnected);
    assert_eq!(session.counters().disconnects, 1);
    assert_eq!(session.counters().frames_in, 0, "途中の行は復元されない");
}

/// `WouldBlock`と`Interrupted`は再試行であって切断ではない。
#[test]
fn wouldblock_and_interrupted_are_retryable_and_do_not_disconnect() {
    let mut sim = Sim::with_reads(vec![
        Err(io::Error::from(io::ErrorKind::WouldBlock)),
        Err(io::Error::from(io::ErrorKind::Interrupted)),
    ]);
    let mut session = connected_session();

    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::Idle);
    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::Idle);

    assert_eq!(session.state(), ConnectionState::Connected);
    assert_eq!(session.counters().disconnects, 0);
    assert_eq!(session.counters().retries, 2);
}

/// timeoutは切断と区別する。
#[test]
fn timed_out_is_distinguished_from_a_disconnect() {
    let mut sim = Sim::with_reads(vec![Err(io::Error::from(io::ErrorKind::TimedOut))]);
    let mut session = connected_session();

    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::TimedOut);
    assert_eq!(session.state(), ConnectionState::Connected);
    assert_eq!(session.counters().timeouts, 1);
    assert_eq!(session.counters().disconnects, 0);
}

/// GPIO `UART`の信号線喪失ではdevice errorが無い。ACK監視から明示的に
/// 喪失を通知した後だけ、既存の有界な再接続経路へ進む。
#[test]
fn silent_peer_loss_disconnects_and_uses_the_bounded_reconnect_policy() {
    let policy =
        ReconnectPolicy::new(2, Duration::from_millis(100), Duration::from_millis(400)).unwrap();
    let mut session = Session::new(config().with_reconnect(policy), 90_312);
    session.note_connected();
    let mut sim = Sim::with_reads(vec![Err(io::Error::from(io::ErrorKind::TimedOut))]);
    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::TimedOut);
    assert_eq!(session.counters().disconnects, 0);

    session.note_peer_unresponsive();
    assert_eq!(session.state(), ConnectionState::Disconnected);
    assert_eq!(session.counters().disconnects, 1);
    session.note_peer_unresponsive();
    assert_eq!(
        session.counters().disconnects,
        1,
        "同じ喪失を二重計上しない"
    );

    assert_eq!(session.begin_reconnect(), Some(Duration::from_millis(100)));
    session.note_connected(); // device openだけでは応答確認にならない
    session.note_peer_unresponsive();
    assert_eq!(session.begin_reconnect(), Some(Duration::from_millis(200)));
    session.note_connected();
    session.note_peer_unresponsive();
    assert_eq!(session.begin_reconnect(), None);
    assert_eq!(
        session.state(),
        ConnectionState::Stopped(StopReason::ReconnectExhausted)
    );
    assert_eq!(session.counters().disconnects, 3);
    assert_eq!(session.counters().reconnect_attempts, 2);
}

/// `BrokenPipe`は再接続の対象、`PermissionDenied`は再接続で直らない。
#[test]
fn broken_pipe_disconnects_while_permission_denied_stops_the_session() {
    let mut sim = Sim::with_reads(vec![Err(io::Error::from(io::ErrorKind::BrokenPipe))]);
    let mut session = connected_session();
    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::Disconnected);
    assert_eq!(session.state(), ConnectionState::Disconnected);

    let mut sim = Sim::with_reads(vec![Err(io::Error::from(io::ErrorKind::PermissionDenied))]);
    let mut session = connected_session();
    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::Fatal);
    assert_eq!(
        session.state(),
        ConnectionState::Stopped(StopReason::Fatal),
        "権限errorを再接続で直そうとしない"
    );
}

/// 行長上限を超えた行は拒否され、bufferは上限を超えて伸びない。
#[test]
fn an_oversize_line_is_rejected_and_the_next_line_still_decodes() {
    let mut oversize = vec![b'x'; limits::MAX_LINE_BYTES * 2];
    oversize.push(b'\n');
    let good = ping_line(9);

    let good_bytes = good.into_bytes();
    let oversize_len = oversize.len();
    let good_len = good_bytes.len();
    let mut sim = Sim::with_reads(vec![Ok(oversize), Ok(good_bytes)]);
    let mut session = connected_session();

    let mut causes = Vec::new();
    let mut frames = 0_usize;
    // oversizeな行は1回のreadに収まらない。読み切るまで回す。
    // **回数は入力長から導出する。**定数で置くと`MAX_LINE_BYTES`を変えたときに
    // 必要な回数が増え、testが黙って落ちる。1回のreadで最低1byteは進むため、
    // 全入力byte数だけ回せば必ず読み切れる。
    for _ in 0..=(oversize_len + good_len) {
        let _ = session.pump_read(&mut sim, |outcome| match outcome {
            Outcome::Rejected(rejection) => causes.push(rejection.cause()),
            Outcome::Frame(_) => frames += 1,
        });
    }

    assert_eq!(causes, vec![Cause::Oversize], "oversizeは1回だけ返る");
    assert_eq!(frames, 1, "oversizeの後続の行は通常どおり復元される");
    assert_eq!(session.counters().rejected_in, 1);
}

/// 非JSON行が1行混ざっても、続く正常なframeは拒否されずに復元される。
///
/// `ESP-IDF`のlog行の見た目（`I (356) tag: message`）を模した非JSON行を1本混ぜる。
/// **これは受信byte streamの方向を模したものではない。**`Session::pump_read`の
/// 行境界での再同期が、message種別や方向によらず機能することを確認する
/// generic testであり、混ぜるprotocol行には`ping`（`Pi→ESP32`）を使うが、
/// 実際にESP32が送る行に`ping`が現れるわけではない。
#[test]
fn a_debug_log_line_interleaved_with_a_protocol_line_does_not_corrupt_the_next_frame() {
    let log_line = b"I (356) deskcat_esp32: hb seq=1 uptime_ms=1006\n".to_vec();
    let good = ping_line(9).into_bytes();

    let mut batch = log_line;
    batch.extend_from_slice(&good);
    let mut sim = Sim::with_reads(vec![Ok(batch)]);
    let mut session = connected_session();

    let mut causes = Vec::new();
    let mut frames = 0_usize;
    let _ = session.pump_read(&mut sim, |outcome| match outcome {
        Outcome::Rejected(rejection) => causes.push(rejection.cause()),
        Outcome::Frame(_) => frames += 1,
    });

    assert_eq!(
        causes,
        vec![Cause::Decode],
        "log行はJSONとして解釈できず拒否される"
    );
    assert_eq!(frames, 1, "直後のprotocol行は正常に復元される");
    assert_eq!(session.counters().rejected_in, 1);
}

/// baud不一致等で生じる不正byte列（invalid UTF-8）が混ざっても、続く正常なframeは
/// 拒否されずに復元される。**§2が明記する既知の例外（UART1のdriverの初期化時の
/// glitch、ROM／bootloader・panic handlerの出力）でもない、一般的な通信noiseへの耐性を確認する。**確認したいのはbaudの
/// 値ではなく、化けたbyte列の後に受信側が復帰できるかである。これは実機・
/// 一次資料の両方に依存せず、host側のreceiverだけで確定できる。
#[test]
fn invalid_utf8_noise_interleaved_with_a_protocol_line_does_not_corrupt_the_next_frame() {
    // 有効なUTF-8として続かない先頭byte（`0xFF`）を含む、改行終端の不正な行。
    let mut noise = vec![0xFF_u8, 0x80, 0x80, 0x00, 0x01, 0x02];
    noise.push(b'\n');
    let good = ping_line(10).into_bytes();

    let mut batch = noise;
    batch.extend_from_slice(&good);
    let mut sim = Sim::with_reads(vec![Ok(batch)]);
    let mut session = connected_session();

    let mut causes = Vec::new();
    let mut frames = 0_usize;
    let _ = session.pump_read(&mut sim, |outcome| match outcome {
        Outcome::Rejected(rejection) => causes.push(rejection.cause()),
        Outcome::Frame(_) => frames += 1,
    });

    assert_eq!(causes.len(), 1, "不正byte列は1回だけ拒否される");
    assert!(
        matches!(causes[0], Cause::InvalidUtf8 { .. }),
        "invalid UTF-8として分類される: {:?}",
        causes[0]
    );
    assert_eq!(frames, 1, "直後のprotocol行は正常に復元される");
}

/// debug logとprotocol行が複数回混ざっても、protocol行はすべて正しい順序で
/// 復元される。
///
/// fixtureの1行目（`main_task: Started on CPU0`）は、#487より前の§2の既知の例外（ESP32のUART0を
/// Pi linkと共有していた頃の、ESP32→Pi方向の起動時出力）の見た目を模した行であり、それ以降のASCII log行（`hb`／
/// `heartbeat_overrun`）は例外の対象外の場面を模した仮想の行である。**混ぜる
/// protocol行（`ping`）は実際にはPi→ESP32方向であり、この fixture は実際の
/// wire上のbyte streamを再現したものではない**（上の単発testと同じ理由）。
/// **このtestはinvalid UTF-8混入は扱わない**
/// （別testが確認している）。この fixture は各行を別々の台本entry（＝別々の
/// `read`）として作っている（`Sim`自体は1 entryに複数行を積むこともできる。
/// 上の単発testが1 entryへ非JSON行とprotocol行を同居させている）。そのため
/// このtestは、**複数の非JSON行が1回の`read`buffer内で連続するcaseは
/// 検証していない**（そのcaseは上の単発testが単一行分だけ確認している）。
/// このtestが一般化するのは、行数と出現順序が複数・固定の並びであっても
/// 正しく復元されることである（順序を変えたfuzzingは行っていない）。
#[test]
fn multiple_interleaved_log_and_protocol_lines_all_resolve_correctly() {
    let lines: Vec<Vec<u8>> = vec![
        b"I (346) main_task: Started on CPU0\n".to_vec(),
        ping_line(1).into_bytes(),
        b"I (356) deskcat_esp32: hb seq=1 uptime_ms=1006\n".to_vec(),
        b"I (2386) deskcat_esp32: hb seq=2 uptime_ms=2006\n".to_vec(),
        ping_line(2).into_bytes(),
        ping_line(3).into_bytes(),
        b"W (9999) deskcat_esp32: heartbeat_overrun uptime_ms=9999\n".to_vec(),
    ];
    let reads = lines.iter().cloned().map(Ok).collect();
    let mut sim = Sim::with_reads(reads);
    let mut session = connected_session();

    let mut ids = Vec::new();
    let mut rejected = 0_usize;
    for _ in 0..lines.len() {
        let _ = session.pump_read(&mut sim, |outcome| match outcome {
            Outcome::Rejected(_) => rejected += 1,
            Outcome::Frame(frame) => ids.push(frame.envelope.id),
        });
    }

    assert_eq!(
        ids,
        vec![1, 2, 3],
        "protocol行は挟まれても順序どおり復元される"
    );
    assert_eq!(
        rejected, 4,
        "log行4本はいずれも拒否されるが停止も破損もしない"
    );
    assert_eq!(session.state(), ConnectionState::Connected);
}

/// `\r\n`終端の行も正しく復元される。
///
/// ESP-IDFのconsole出力は既定で`\n`を`\r\n`へ変換する（`CONFIG_LIBC_STDOUT_LINE_ENDING`
/// 既定`CRLF`。`docs/protocol/esp32-pi-protocol.md`§2参照）。#446のPR Aまでの`pi-protocol-mode`は
/// `write_line`（stdio経由）でUART0へframeを出しており、その行末はこの変換を経て`\r\n`になっていた
/// （今の送信経路は`UartDriver::write`であり、§2のとおり`\n`終端になるはずである）。**この
/// testは、その行末で受信側が実際に正しく復元できることを確認する**（`crates/deskcat-core`の`protocol`
/// の`framing.rs`単体testが`\r`除去を確認しているが、`Session::pump_read`を通した
/// 統合levelでは、それまで`\n`終端のfixtureしか使っていなかった）。
#[test]
fn a_crlf_terminated_line_decodes_the_same_as_lf_terminated() {
    let mut line = ping_line(1).into_bytes();
    assert_eq!(line.pop(), Some(b'\n'), "ping_lineの末尾は\\nである前提");
    line.push(b'\r');
    line.push(b'\n');

    let mut sim = Sim::with_reads(vec![Ok(line)]);
    let mut session = connected_session();

    let mut frames = 0_usize;
    let mut rejected = 0_usize;
    let _ = session.pump_read(&mut sim, |outcome| match outcome {
        Outcome::Rejected(_) => rejected += 1,
        Outcome::Frame(frame) => {
            frames += 1;
            assert_eq!(frame.envelope.id, 1);
        }
    });

    assert_eq!(frames, 1, "\\r\\n終端でもframeは復元される");
    assert_eq!(rejected, 0, "\\rはparse errorにならない");
}

/// 送信queueが満杯なら捨ててcounterを増やす。握りつぶさない。
#[test]
fn a_full_outbox_drops_the_send_and_counts_it() {
    let mut session = Session::new(
        config().with_outbox_capacity(1).expect("容量は1以上である"),
        90_312,
    );
    session.note_connected();

    assert!(session.send(hello(), 10).is_ok());
    assert_eq!(
        session.send(Message::Ping, 20),
        Err(SendError::Dropped),
        "容量を超えた送信は明示的に拒否される"
    );
    assert_eq!(session.pending_out(), 1, "容量を超えて保持しない");
    assert_eq!(session.counters().dropped_out, 1);
}

/// 1byteずつしか書けなくても、重複せず順序どおりに出る。
#[test]
fn partial_writes_resume_without_duplicating_bytes() {
    let mut session = connected_session();
    let expected = {
        let mut sim = Sim::default();
        let mut s = connected_session();
        let _ = s.send(hello(), 40).expect("queueへ入る");
        while !matches!(s.pump_write(&mut sim), Pump::Idle) {}
        sim.written
    };

    let _ = session.send(hello(), 40).expect("queueへ入る");
    let mut sim = Sim {
        write_chunk: Some(1),
        ..Sim::default()
    };
    for _ in 0..expected.len() {
        assert_eq!(session.pump_write(&mut sim), Pump::Progress(1));
    }

    assert_eq!(sim.written, expected, "byte列が重複も欠落もしない");
    assert_eq!(session.pending_out(), 0);
    assert_eq!(
        session.counters().bytes_out,
        u64::try_from(expected.len()).expect("行長は有界である")
    );
    assert_eq!(session.pump_write(&mut sim), Pump::Idle, "送るものが無い");
}

/// 書き込み中の`WouldBlock`は進捗を失わない。
#[test]
fn a_wouldblock_during_write_keeps_the_partial_progress() {
    let mut session = connected_session();
    let _ = session.send(hello(), 40).expect("queueへ入る");

    let mut sim = Sim {
        write_chunk: Some(4),
        write_errors: VecDeque::from(vec![io::Error::from(io::ErrorKind::WouldBlock)]),
        ..Sim::default()
    };

    assert_eq!(session.pump_write(&mut sim), Pump::Idle, "最初はWouldBlock");
    assert_eq!(session.counters().bytes_out, 0);

    assert_eq!(session.pump_write(&mut sim), Pump::Progress(4));
    assert_eq!(session.counters().bytes_out, 4);
    assert_eq!(session.state(), ConnectionState::Connected);
}

/// 再接続は上限に達したら止まる。上限後も試行し続けない。
#[test]
fn reconnect_stops_at_the_attempt_limit() {
    let policy = ReconnectPolicy::new(
        3,
        core::time::Duration::from_millis(10),
        core::time::Duration::from_millis(40),
    )
    .expect("方針は妥当である");
    let mut session = Session::new(config().with_reconnect(policy), 90_312);
    session.note_connected();

    let mut sim = Sim::with_reads(vec![Ok(Vec::new())]);
    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::Disconnected);

    let mut backoffs = Vec::new();
    while let Some(delay) = session.begin_reconnect() {
        backoffs.push(delay);
    }

    assert_eq!(backoffs.len(), 3, "上限回数までしか試行しない");
    assert!(
        backoffs.windows(2).all(|w| w[0] <= w[1]),
        "間隔が縮まない: {backoffs:?}"
    );
    assert_eq!(
        *backoffs.last().expect("3件ある"),
        core::time::Duration::from_millis(40),
        "max_backoffで頭打ちになる"
    );
    assert_eq!(
        session.state(),
        ConnectionState::Stopped(StopReason::ReconnectExhausted)
    );
    assert_eq!(session.counters().reconnect_attempts, 3);
}

/// 切断で保留中の送信を捨て、捨てた分をcounterへ計上する。
#[test]
fn a_disconnect_discards_pending_sends_and_counts_them() {
    let mut session = connected_session();
    let _ = session.send(hello(), 40).expect("queueへ入る");
    assert_eq!(session.pending_out(), 1);

    let mut sim = Sim::with_reads(vec![Ok(Vec::new())]);
    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::Disconnected);

    assert_eq!(session.pending_out(), 0, "古い送信を再接続後へ持ち越さない");
    assert_eq!(
        session.counters().discarded_on_disconnect,
        1,
        "切断による破棄として数える"
    );
    assert_eq!(
        session.counters().dropped_out,
        0,
        "溢れは起きていない。原因の違うdropを混ぜない"
    );
}

/// 停止したsessionは送信を受け付けない。
#[test]
fn a_stopped_session_refuses_further_sends() {
    let mut sim = Sim::with_reads(vec![Err(io::Error::from(io::ErrorKind::PermissionDenied))]);
    let mut session = connected_session();
    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::Fatal);

    assert_eq!(
        session.send(Message::Ping, 50),
        Err(SendError::Stopped(StopReason::Fatal))
    );
}

/// `Outbox`単体でも、上限を超えたpushが存在しないことを固定する。
#[test]
fn the_outbox_never_grows_past_its_capacity() {
    let mut outbox = Outbox::new(core::num::NonZeroUsize::new(3).expect("0ではない"));
    for _ in 0..10 {
        let _ = outbox.enqueue(b"line\n".to_vec());
    }
    assert_eq!(outbox.len(), 3);
    assert_eq!(outbox.dropped(), 7);
    assert_eq!(outbox.enqueue(b"x".to_vec()), Enqueued::Dropped);
}

/// `id`の上限に達したらsessionは停止するが、終端報告は1件だけ送れる。
///
/// 仕様§3の`PROTO-TBD-003`である。wrapさせず、上限値は終端報告のために
/// 予約されており、通常の送出はそこで止まる。
#[test]
fn id_exhaustion_stops_the_session_and_leaves_exactly_one_terminal_report() {
    let mut session = Session::with_first_id(config(), 90_312, u32::MAX - 1);
    session.note_connected();

    assert_eq!(
        session.send(Message::Ping, 10),
        Ok(u32::MAX - 1),
        "上限の1つ手前までは通常どおり送れる"
    );

    assert_eq!(
        session.send(Message::Ping, 20),
        Err(SendError::IdSpaceExhausted),
        "上限値は予約済みであり、通常の送出へは払い出さない"
    );
    assert_eq!(
        session.state(),
        ConnectionState::Stopped(StopReason::IdSpaceExhausted)
    );

    // 停止後も終端報告は送れる。予約はこのためにある。
    assert_eq!(
        session.send_terminal(Message::Ping, 30),
        Ok(u32::MAX),
        "終端報告は予約した上限値を使う"
    );
    assert_eq!(
        session.send_terminal(Message::Ping, 40),
        Err(SendError::IdSpaceExhausted),
        "終端報告はちょうど1件である"
    );
}

/// 停止しても、既にqueueへ入ったbyte列は書き切れる。
///
/// 止まるのは新しい`(sid, id)`を要する送出だけである。**予約した`id`で作った
/// 終端報告を書き切れないなら、予約する意味が無い。**
#[test]
fn a_session_stopped_by_id_exhaustion_still_flushes_what_it_already_queued() {
    let mut session = Session::with_first_id(config(), 90_312, u32::MAX);
    session.note_connected();

    assert_eq!(
        session.send(Message::Ping, 10),
        Err(SendError::IdSpaceExhausted)
    );
    let terminal = session
        .send_terminal(Message::Ping, 20)
        .expect("終端報告は送れる");
    assert_eq!(terminal, u32::MAX);
    assert_eq!(session.pending_out(), 1);

    // 停止していてもlinkは繋がったままであり、書き切れる。
    assert!(session.link_connected());
    let mut sim = Sim {
        write_chunk: Some(3),
        ..Sim::default()
    };
    while matches!(session.pump_write(&mut sim), Pump::Progress(_)) {}

    assert_eq!(session.pending_out(), 0, "終端報告を送り切る");
    let written = String::from_utf8(sim.written).expect("UTF-8である");
    assert!(
        written.contains(&format!("\"id\":{}", u32::MAX)),
        "予約した上限値のidで出ている: {written}"
    );
}

/// `id`空間の枯渇で停止した後も、linkが繋がっていれば既存`id`での再送はできる。
/// 設計の理由はPull Request本文を参照。
#[test]
fn resend_still_works_after_the_session_stops_from_id_exhaustion() {
    let mut session = Session::with_first_id(config(), 90_312, u32::MAX);
    session.note_connected();

    assert_eq!(
        session.send(Message::Ping, 10),
        Err(SendError::IdSpaceExhausted)
    );
    assert_eq!(
        session.state(),
        ConnectionState::Stopped(StopReason::IdSpaceExhausted)
    );
    assert!(session.link_connected(), "id枯渇はlinkを切断しない");

    // 停止前に払い出した既存のidでの再送は、新しいidを要さないため通る。
    assert_eq!(
        session.resend(7, Message::Ping, 20),
        Ok(()),
        "既存idでの再送は新しい(sid, id)を要さないため止まらない"
    );
    assert_eq!(session.pending_out(), 1);
}

/// `id`空間の枯渇で停止し、かつlinkが切れていれば、`resend`は積まない。
/// 上のtestとの対比。設計の理由はPull Request本文を参照。
#[test]
fn resend_does_not_enqueue_after_id_exhaustion_while_disconnected() {
    let mut session = Session::with_first_id(config(), 90_312, u32::MAX);
    session.note_connected();

    assert_eq!(
        session.send(Message::Ping, 10),
        Err(SendError::IdSpaceExhausted)
    );
    assert_eq!(
        session.state(),
        ConnectionState::Stopped(StopReason::IdSpaceExhausted)
    );

    let mut sim = Sim::with_reads(vec![Ok(Vec::new())]);
    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::Disconnected);
    assert!(!session.link_connected(), "EOFで切断済み");
    assert_eq!(
        session.state(),
        ConnectionState::Stopped(StopReason::IdSpaceExhausted),
        "切断してもstopした理由は変わらない"
    );

    assert_eq!(
        session.resend(7, Message::Ping, 20),
        Err(SendError::Stopped(StopReason::IdSpaceExhausted)),
        "id空間の規則は新しいidを要さないだけであり、切れたlinkへは出せない"
    );
    assert_eq!(session.pending_out(), 0);
}

/// 再接続で直らないerrorはlinkも落とす。停止後に書き続けない。
#[test]
fn a_fatal_error_drops_the_link_as_well_as_stopping_the_session() {
    let mut sim = Sim::with_reads(vec![Err(io::Error::from(io::ErrorKind::PermissionDenied))]);
    let mut session = connected_session();

    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::Fatal);
    assert!(!session.link_connected(), "linkは使えない");
    assert_eq!(session.pump_write(&mut sim), Pump::Idle);
}

/// `Fatal`で停止した後は、`resend`がqueueへ積まない。
/// 設計の理由はPull Request本文を参照。
#[test]
fn resend_does_not_enqueue_after_a_fatal_stop() {
    let mut sim = Sim::with_reads(vec![Err(io::Error::from(io::ErrorKind::PermissionDenied))]);
    let mut session = connected_session();
    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::Fatal);
    assert_eq!(session.state(), ConnectionState::Stopped(StopReason::Fatal));
    assert!(
        !session.link_connected(),
        "Fatalは必ず切断処理を経て停止する"
    );

    assert_eq!(
        session.resend(1, Message::Ping, 100),
        Err(SendError::Stopped(StopReason::Fatal))
    );
    assert_eq!(
        session.pending_out(),
        0,
        "linkが死んでいるのでqueueへ積まない"
    );
}

/// `ReconnectExhausted`で停止した後も、実際に切断していれば`resend`がqueueへ積まない。
/// `deskcatd::serial::device`（`SerialDevice::open`のdoc example）が示す参照loopの
/// 慣行どおり、`pump_read`が`Disconnected`を処理してから`begin_reconnect`を
/// 呼ぶ順序で構成する。設計の理由はPull Request本文を参照。
#[test]
fn resend_does_not_enqueue_after_reconnect_exhausted_while_disconnected() {
    let config = config().with_reconnect(
        ReconnectPolicy::new(0, Duration::from_millis(1), Duration::from_millis(1))
            .expect("妥当な設定"),
    );
    let mut session = Session::new(config, 90_312);
    session.note_connected();

    let mut sim = Sim::with_reads(vec![Ok(Vec::new())]);
    assert_eq!(session.pump_read(&mut sim, |_| {}), Pump::Disconnected);
    assert!(!session.link_connected(), "EOFで切断済み");

    assert_eq!(session.begin_reconnect(), None, "上限0なので即座に尽きる");
    assert_eq!(
        session.state(),
        ConnectionState::Stopped(StopReason::ReconnectExhausted)
    );

    assert_eq!(
        session.resend(1, Message::Ping, 100),
        Err(SendError::Stopped(StopReason::ReconnectExhausted))
    );
    assert_eq!(session.pending_out(), 0);
}

/// `begin_reconnect`自身は`link_connected`を変更しない。`ReconnectExhausted`で
/// 停止した時点でlinkが実際にはまだ繋がっているなら、`resend`は積む。
/// 上のtestが前提とする呼び出し順序（切断処理の後に`begin_reconnect`を呼ぶ）を
/// 踏まずに状態を作っている（`begin_reconnect`はその順序を強制しない）。
/// 設計の理由はPull Request本文を参照。
#[test]
fn resend_still_enqueues_when_reconnect_exhausted_but_the_link_is_still_connected() {
    let config = config().with_reconnect(
        ReconnectPolicy::new(0, Duration::from_millis(1), Duration::from_millis(1))
            .expect("妥当な設定"),
    );
    let mut session = Session::new(config, 90_312);
    session.note_connected();

    assert_eq!(session.begin_reconnect(), None, "上限0なので即座に尽きる");
    assert_eq!(
        session.state(),
        ConnectionState::Stopped(StopReason::ReconnectExhausted)
    );
    assert!(
        session.link_connected(),
        "begin_reconnectはlink_connectedへ触れない"
    );

    assert_eq!(
        session.resend(1, Message::Ping, 100),
        Ok(()),
        "linkが繋がっている限り、停止理由だけでは積むのを止めない"
    );
    assert_eq!(session.pending_out(), 1);
}

/// 終端報告は、queueが満杯でも**予約を失わない**。
///
/// 先に予約を消費してからqueueへ入れる実装では、満杯だったときに予約だけが
/// 消え、終端報告を永久に送れなくなる。予約は1件しかなく取り戻せない。
#[test]
fn a_full_outbox_does_not_consume_the_terminal_reservation() {
    // 容量1のqueueを通常の送信でふさいでから、終端報告を試す。
    let mut session = Session::with_first_id(
        config().with_outbox_capacity(1).expect("容量は1以上である"),
        90_312,
        u32::MAX - 1,
    );
    session.note_connected();
    assert_eq!(session.send(Message::Ping, 10), Ok(u32::MAX - 1));
    assert_eq!(
        session.send(Message::Ping, 20),
        Err(SendError::IdSpaceExhausted)
    );

    // queueは満杯である。ここで終端報告は入らないが、予約は残る。
    assert_eq!(
        session.send_terminal(Message::Ping, 30),
        Err(SendError::Dropped),
        "満杯なので入らない"
    );

    // queueが掃ければ、同じ予約で送れる。
    let mut sim = Sim::default();
    while matches!(session.pump_write(&mut sim), Pump::Progress(_)) {}
    assert_eq!(
        session.send_terminal(Message::Ping, 40),
        Ok(u32::MAX),
        "予約は失われていない"
    );
}

/// 不正な設定はpanicではなく分類されたerrorになる。
#[test]
fn invalid_configuration_is_reported_as_a_typed_error() {
    assert_eq!(
        SerialConfig::new("", 115_200).unwrap_err(),
        ConfigError::EmptyPort
    );
    assert_eq!(
        SerialConfig::new("/dev/simulated", 0).unwrap_err(),
        ConfigError::ZeroBaud
    );
    assert_eq!(
        config().with_outbox_capacity(0).unwrap_err(),
        ConfigError::ZeroOutboxCapacity
    );
    assert_eq!(
        ReconnectPolicy::new(3, Duration::ZERO, Duration::from_secs(1)).unwrap_err(),
        ConfigError::ZeroInitialBackoff,
        "0のbackoffはrate limitを消すため受け付けない"
    );
    assert_eq!(
        ReconnectPolicy::new(3, Duration::from_secs(2), Duration::from_secs(1)).unwrap_err(),
        ConfigError::BackoffBoundsInverted
    );
}

/// 送出の準備が失敗しても`id`を消費しない。枯渇を早めない。
#[test]
fn a_dropped_send_does_not_consume_an_id() {
    let mut session = Session::new(
        config().with_outbox_capacity(1).expect("容量は1以上である"),
        90_312,
    );
    session.note_connected();

    assert_eq!(session.send(Message::Ping, 10), Ok(1));
    for _ in 0..5 {
        assert_eq!(session.send(Message::Ping, 20), Err(SendError::Dropped));
    }

    // queueを掃けば、次の`id`は2である。dropで進んでいない。
    let mut sim = Sim::default();
    while matches!(session.pump_write(&mut sim), Pump::Progress(_)) {}
    assert_eq!(
        session.send(Message::Ping, 30),
        Ok(2),
        "dropした5件は`id`を消費していない"
    );
}

/// 先頭messageを書き切ったら`flush`する。bufferに残したまま送れたことにしない。
#[test]
fn a_completed_message_is_flushed() {
    let mut session = connected_session();
    let _ = session.send(hello(), 40).expect("queueへ入る");
    let mut sim = Sim::default();

    while matches!(session.pump_write(&mut sim), Pump::Progress(_)) {}

    assert_eq!(session.pending_out(), 0, "書き切っている");
    assert_eq!(sim.flushes, 1, "書き切った時点で1回だけflushする");
}

/// 書き切っていない間はflushしない。partial writeごとにflushを呼ばない。
#[test]
fn a_partial_write_does_not_flush() {
    let mut session = connected_session();
    let _ = session.send(hello(), 40).expect("queueへ入る");
    let mut sim = Sim {
        write_chunk: Some(1),
        ..Sim::default()
    };

    assert_eq!(session.pump_write(&mut sim), Pump::Progress(1));

    assert!(session.pending_out() > 0, "まだ残っている");
    assert_eq!(sim.flushes, 0, "書き切るまでflushしない");
}

/// `flush`の失敗を握りつぶさない。`write`のerrorと同じ分類へ通す。
#[test]
fn a_flush_failure_is_classified_not_swallowed() {
    let mut session = connected_session();
    let _ = session.send(hello(), 40).expect("queueへ入る");
    let mut sim = Sim {
        flush_errors: VecDeque::from(vec![io::Error::from(io::ErrorKind::BrokenPipe)]),
        ..Sim::default()
    };

    assert_eq!(
        session.pump_write(&mut sim),
        Pump::Disconnected,
        "flushの失敗も切断として分類される"
    );
    assert_eq!(session.counters().disconnects, 1);
}

/// 送出前の自己検証で落ちた送信をcounterに残す。黙って捨てない。
#[test]
fn an_unencodable_message_is_counted() {
    let mut session = connected_session();
    let too_long = Message::Hello(Hello {
        host: "h".repeat(limits::MAX_HOST_BYTES + 1),
        version: "0.1.0".to_owned(),
        reason: HelloReason::Startup,
    });

    let err = session
        .send(too_long, 40)
        .expect_err("上限を超えたhostはencodeできない");

    assert!(matches!(err, SendError::Encode(_)), "分類はEncodeである");
    assert_eq!(session.counters().encode_failed, 1);
    assert_eq!(session.pending_out(), 0, "queueへは入っていない");
    assert_eq!(session.counters().dropped_out, 0, "輻輳とは別に数える");
}

/// 再試行できるerrorで落ちた`flush`を取り残さない。outboxが空になった後も片付ける。
#[test]
fn a_retryable_flush_failure_is_retried_until_it_succeeds() {
    let mut session = connected_session();
    let _ = session.send(hello(), 40).expect("queueへ入る");
    let mut sim = Sim {
        // 書き切った直後のflushだけWouldBlockで落ちる。
        flush_errors: VecDeque::from(vec![io::Error::from(io::ErrorKind::WouldBlock)]),
        ..Sim::default()
    };

    // 書き切りはするが、flushは落ちるため再試行扱いになる。
    while matches!(session.pump_write(&mut sim), Pump::Progress(_)) {}
    assert_eq!(session.pending_out(), 0, "byteはtransportへ渡っている");
    assert_eq!(sim.flushes, 1, "1回目のflushは失敗している");
    assert_eq!(session.counters().retries, 1, "再試行として分類される");

    // **outboxは空である。**ここで再試行できなければbufferの中身は取り残される。
    assert_eq!(session.pump_write(&mut sim), Pump::Idle);
    assert_eq!(sim.flushes, 2, "outboxが空でもflushを片付ける");
    assert_eq!(session.state(), ConnectionState::Connected);
}

/// 切断したlinkへflushを持ち越さない。
#[test]
fn a_disconnect_clears_the_pending_flush() {
    let mut session = connected_session();
    let _ = session.send(hello(), 40).expect("queueへ入る");
    let mut sim = Sim {
        flush_errors: VecDeque::from(vec![io::Error::from(io::ErrorKind::WouldBlock)]),
        ..Sim::default()
    };
    while matches!(session.pump_write(&mut sim), Pump::Progress(_)) {}
    assert_eq!(sim.flushes, 1, "flushは保留になっている");

    // EOFで切断させる。`Ok(0)`は「dataが無い」ではなく切断である。
    sim.reads.push_back(Ok(Vec::new()));
    let _ = session.pump_read(&mut sim, |_| {});
    assert_eq!(session.state(), ConnectionState::Disconnected);

    let flushes_at_disconnect = sim.flushes;
    assert_eq!(session.pump_write(&mut sim), Pump::Idle, "切断中は送らない");
    assert_eq!(
        sim.flushes, flushes_at_disconnect,
        "切断したlinkへflushを持ち越さない"
    );
}

/// I/O errorを分類とcounterだけで済ませず、記録する。
///
/// **`log`のloggerはprocessで1つだけである。**installは`OnceLock`で1回に限り、
/// 記録の検証は`CAPTURE`の中身で行う。
mod logging {
    use std::cell::RefCell;
    use std::sync::OnceLock;

    use deskcatd::serial::Pump;

    use super::{Sim, VecDeque, connected_session, hello, io};

    // **captureはthread局所にする。**loggerはprocessで共有されるため、
    // 共有bufferにすると**このmoduleの外のtest**（`a_flush_failure_is_classified_not_swallowed`
    // なども`serial flush`を記録する）のrecordが混ざる。lockで直列化しても、
    // lockを取らないtestからの混入は防げない。cargoはtestごとに別threadで走らせるため、
    // thread局所にすれば各testは自分のrecordだけを見る。
    thread_local! {
        static CAPTURE: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }
    static INSTALLED: OnceLock<()> = OnceLock::new();

    struct Capture;

    impl log::Log for Capture {
        fn enabled(&self, _: &log::Metadata<'_>) -> bool {
            true
        }

        fn log(&self, record: &log::Record<'_>) {
            let line = format!("{} {}", record.level(), record.args());
            // 記録元のthread（=そのtest）へ入る。
            CAPTURE.with_borrow_mut(|sink| sink.push(line));
        }

        fn flush(&self) {}
    }

    static CAPTURE_LOGGER: Capture = Capture;

    fn install() {
        // **`set_boxed_logger`は`log`の`std` featureを要する。**libraryが要らない
        // featureを増やさないため、`&'static`を取る`set_logger`を使う。
        INSTALLED.get_or_init(|| {
            log::set_logger(&CAPTURE_LOGGER).expect("loggerは1度だけ入れる");
            log::set_max_level(log::LevelFilter::Trace);
        });
    }

    fn take() -> Vec<String> {
        CAPTURE.with_borrow_mut(std::mem::take)
    }

    /// 停止した`Session`へは`get_status`を送り直さず、logも出し続けない（#472）。
    ///
    /// **以前は予約がある限り毎tick`send`を呼び、`Stopped`の`log::warn!`を1行ずつ出していた。**
    /// 予約そのものは残る（以前と同じ。reset後の扱いは変えていない）。
    #[test]
    fn a_stopped_session_does_not_repeat_the_status_sync_attempt() {
        install();
        let mut session = connected_session();
        let mut sim = Sim::with_reads(vec![Err(io::Error::from(io::ErrorKind::PermissionDenied))]);
        assert_eq!(
            session.pump_read(&mut sim, |_| {}),
            Pump::Fatal,
            "前提: 停止する"
        );
        let mut peer = deskcatd::serial::PeerSession::new(super::duplicate_policy());
        peer.mark_status_sync_pending();
        let _ = take();

        for tick in 0..3 {
            let _ = deskcatd::serial::retry_due_requests(&mut session, &mut peer, 1_000 + tick);
        }

        let lines = take();
        assert!(
            !lines.iter().any(|l| l.contains("get_status")),
            "停止したsessionへget_statusを送り直していない: {lines:?}"
        );
        assert!(peer.status_sync_pending(), "予約は残る（以前と同じ）");
    }

    /// `id`空間を使い切った`Session`へも、`get_status`を送り直さない（#472）。
    ///
    /// `IdSpaceExhausted`は`Session`を停止させる。**失敗した1回の後は、tickを重ねても
    /// `get_status`のlogが増えない。**
    #[test]
    fn id_exhaustion_does_not_repeat_the_status_sync_attempt() {
        install();
        let mut session =
            deskcatd::serial::Session::with_first_id(super::config(), 90_312, u32::MAX - 1);
        session.note_connected();
        let _ = session
            .send(hello(), 10)
            .expect("上限の1つ手前までは送れる");
        let mut peer = deskcatd::serial::PeerSession::new(super::duplicate_policy());
        peer.mark_status_sync_pending();
        let _ = take();

        let _ = deskcatd::serial::retry_due_requests(&mut session, &mut peer, 1_000);
        let first = take();
        let tried: Vec<&String> = first.iter().filter(|l| l.contains("get_status")).collect();
        assert_eq!(tried.len(), 1, "最初の1回は試して失敗を記録する: {first:?}");
        assert!(
            tried[0].starts_with("ERROR"),
            "ERROR水準である: {}",
            tried[0]
        );
        assert!(peer.status_sync_pending(), "予約は残る（以前と同じ）");
        for tick in 1..3 {
            let _ = deskcatd::serial::retry_due_requests(&mut session, &mut peer, 1_000 + tick);
        }
        let later = take();
        assert!(
            !later.iter().any(|l| l.contains("get_status")),
            "停止した後は送り直さない: {later:?}"
        );
    }

    /// 切断は`warn`で、操作の種別とerrorと分類が残る。
    #[test]
    fn a_disconnect_is_logged_with_the_operation_and_disposition() {
        install();
        let _ = take();

        let mut session = connected_session();
        let _ = session.send(hello(), 40).expect("queueへ入る");
        let mut sim = Sim {
            write_errors: VecDeque::from(vec![io::Error::from(io::ErrorKind::BrokenPipe)]),
            ..Sim::default()
        };

        assert_eq!(session.pump_write(&mut sim), Pump::Disconnected);

        let lines = take();
        let hit = lines
            .iter()
            .find(|l| l.contains("serial write"))
            .expect("write経路のerrorが記録される");
        assert!(hit.starts_with("WARN"), "切断はWARN水準である: {hit}");
        assert!(hit.contains("Disconnected"), "分類が残る: {hit}");
    }

    /// 再試行できるerrorは`debug`。正常運転で頻発するため水準を上げない。
    #[test]
    fn a_retryable_flush_error_is_logged_at_debug() {
        install();
        let _ = take();

        let mut session = connected_session();
        let _ = session.send(hello(), 40).expect("queueへ入る");
        let mut sim = Sim {
            flush_errors: VecDeque::from(vec![io::Error::from(io::ErrorKind::WouldBlock)]),
            ..Sim::default()
        };
        while matches!(session.pump_write(&mut sim), Pump::Progress(_)) {}

        let lines = take();
        let hit = lines
            .iter()
            .find(|l| l.contains("serial flush"))
            .expect("flush経路のerrorが記録される");
        assert!(hit.starts_with("DEBUG"), "再試行はDEBUG水準である: {hit}");
        assert!(hit.contains("Retry"), "分類が残る: {hit}");
    }
}

/// **openは成功するがlinkが死んでいる場合でも、再接続の上限は効く。**
///
/// device nodeは列挙されるが応答しない、という状態は実際に起きる（USB adapterの
/// 半挿し、相手の電源断）。予算のresetを`note_connected`（＝openが成功しただけ）で
/// 行うと、「open成功 → 予算が戻る → すぐ切断 → 再試行」が延々と回り、
/// 受け入れ条件「Reconnectに上限とrate limitがある」が実質的に無効になる。
///
/// 既存の`reconnect_stops_at_the_attempt_limit`はこの経路を踏まない。
/// あちらはfakeに再openが無く、`note_connected`を1度しか呼ばないためである。
#[test]
fn a_link_that_opens_but_never_carries_bytes_still_exhausts_the_reconnect_budget() {
    let policy = ReconnectPolicy::new(3, Duration::from_millis(10), Duration::from_millis(40))
        .expect("方針は妥当である");
    let config = SerialConfig::new("/dev/simulated", 115_200)
        .expect("設定は妥当である")
        .with_reconnect(policy);
    let mut session = Session::new(config, 90_312);

    let mut backoffs = Vec::new();
    for round in 0..16 {
        assert!(round < 15, "上限に達せず再接続が止まらない");

        // 「openは成功した」。だがlinkは死んでおり、すぐEOFになる。
        session.note_connected();
        let mut dead = Sim::with_reads(vec![Ok(Vec::new())]);
        assert_eq!(session.pump_read(&mut dead, |_| {}), Pump::Disconnected);

        match session.begin_reconnect() {
            Some(backoff) => backoffs.push(backoff),
            None => break,
        }
    }

    assert_eq!(backoffs.len(), 3, "上限は3回である");
    assert_eq!(
        backoffs,
        vec![
            Duration::from_millis(10),
            Duration::from_millis(20),
            Duration::from_millis(40),
        ],
        "予算が戻っているとbackoffが初期値のまま伸びない"
    );
    assert_eq!(
        session.state(),
        ConnectionState::Stopped(StopReason::ReconnectExhausted)
    );
}

/// 予算が戻るのは、相手の相関ACKを受理したときである。
///
/// 上のtestの裏側。**正当な復帰まで塞いでいないこと**を固定する。
#[test]
fn the_reconnect_budget_is_restored_by_peer_response_not_by_bytes() {
    let policy = ReconnectPolicy::new(3, Duration::from_millis(10), Duration::from_millis(40))
        .expect("方針は妥当である");
    let config = SerialConfig::new("/dev/simulated", 115_200)
        .expect("設定は妥当である")
        .with_reconnect(policy);
    let mut session = Session::new(config, 90_312);

    session.note_connected();
    let mut dead = Sim::with_reads(vec![Ok(Vec::new())]);
    assert_eq!(session.pump_read(&mut dead, |_| {}), Pump::Disconnected);
    assert!(session.begin_reconnect().is_some());
    assert_eq!(session.reconnect_attempts(), 1);

    // 再open。openしただけでは戻らない。
    session.note_connected();
    assert_eq!(
        session.reconnect_attempts(),
        1,
        "openが成功しただけでは予算は戻らない"
    );

    // byteが流れても、まだ相手からの有効な応答と確認していない。
    let incoming = ping_line(1);
    let mut healthy = Sim::with_reads(vec![Ok(incoming.as_bytes().to_vec())]);
    assert!(matches!(
        session.pump_read(&mut healthy, |_| {}),
        Pump::Progress(_)
    ));
    assert_eq!(
        session.reconnect_attempts(),
        1,
        "byteだけでは予算を戻さない"
    );
    session.note_peer_responsive();
    assert_eq!(
        session.reconnect_attempts(),
        0,
        "相関ACKを確認したら予算は戻る"
    );
    assert_eq!(
        session.counters().reconnect_attempts,
        1,
        "累計のcounterはresetしない"
    );
}

/// [`PeerSession`]の受け入れ条件（Issue #12）: `boot`のsession遷移、`ping`／
/// `get_status`への応答の相関、`duplicate_expired`、`stale_session`の遮蔽。
///
/// `Session`はbyte<->frameの往復だけを持つ（`peer.rs`のmodule doc参照）。ここでは
/// `Session::pump_read`で復元した[`Frame`]を[`PeerSession`]へ渡し、返ってきた
/// 応答を別の`Session::send`／`pump_write`で実際にwireへ乗せるところまで確認する。
mod peer_protocol {
    use core::time::Duration;

    use super::{
        Ack, AckStatus, Boot, DisplayStatus, Envelope, ErrorCode, Frame, Message, Outcome,
        ProtocolCounters, Pump, SensorStatus, ServoStatus, Sim, Status, config, connected_session,
        decode_line, encode_line, limits,
    };
    use deskcat_core::protocol::{Environment, ExpressionName, HeadTouched, Lifted, SetExpression};
    use deskcatd::serial::{
        BootOutcome, OutstandingKind, PeerRejection, PeerSession, Received, RetryOutcome,
        RetryPolicy, Session, handle_boot, handle_frame, retry_due_requests,
    };

    const ESP32_SID: u32 = 41_207;
    const PI_SID: u32 = 90_312;

    fn boot_payload() -> Boot {
        Boot {
            firmware: "0.1.0".to_owned(),
            board: "esp32".to_owned(),
            reset_reason: "power_on".to_owned(),
        }
    }

    fn boot_line(sid: u32, id: u32) -> String {
        let frame = Frame::new(
            Envelope {
                v: limits::PROTOCOL_VERSION,
                sid,
                id,
                ts_ms: 100,
            },
            Message::Boot(boot_payload()),
        );
        encode_line(&frame).expect("encodeできる")
    }

    fn ack_line(sender_sid: u32, id: u32, ack: Ack) -> String {
        let frame = Frame::new(
            Envelope {
                v: limits::PROTOCOL_VERSION,
                sid: sender_sid,
                id,
                ts_ms: 200,
            },
            Message::Ack(ack),
        );
        encode_line(&frame).expect("encodeできる")
    }

    fn status_line(sender_sid: u32, id: u32) -> String {
        let status = Status {
            firmware: "0.1.0".to_owned(),
            reset_reason: "power_on".to_owned(),
            display: DisplayStatus {
                state: "ready".to_owned(),
                expression: "neutral".to_owned(),
            },
            servo: ServoStatus {
                state: "disabled".to_owned(),
                limiter: None,
            },
            sensors: SensorStatus {
                touch: "unknown".to_owned(),
                acceleration: "unknown".to_owned(),
                environment: "unknown".to_owned(),
            },
            protocol: ProtocolCounters::default(),
        };
        let frame = Frame::new(
            Envelope {
                v: limits::PROTOCOL_VERSION,
                sid: sender_sid,
                id,
                ts_ms: 300,
            },
            Message::Status(Box::new(status)),
        );
        encode_line(&frame).expect("encodeできる")
    }

    /// 受信したlineから、`PeerSession`へ渡す1件のframeを取り出す。
    /// 1件のframeが復元できるまで`pump_read`を回す。
    ///
    /// `status`のような長いlineは`Session::READ_CHUNK`（512 byte）を超えることがあり、
    /// 1回の`pump_read`では改行まで届かない。複数回のreadにまたがっても
    /// 復元されることは他のtest（`a_line_delivered_one_byte_at_a_time_is_reassembled`）
    /// と同じ性質である。**`line_len`はこれから読むlineのbyte長を渡す。**1回の
    /// `pump_read`で最低1byteは進むため、`line_len`回あれば必ず読み切れる
    /// （`an_oversize_line_is_rejected_and_the_next_line_still_decodes`と同じ導出）。
    fn recv_one_frame(session: &mut Session, sim: &mut Sim, line_len: usize) -> Frame {
        let mut frames = Vec::new();
        for _ in 0..=line_len {
            let _ = session.pump_read(sim, |outcome| {
                if let Outcome::Frame(frame) = outcome {
                    frames.push(frame);
                }
            });
            if !frames.is_empty() {
                break;
            }
        }
        assert_eq!(frames.len(), 1, "1件のframeを期待した");
        frames.into_iter().next().expect("1件ある")
    }

    /// 実際にPi自身の`Session`で応答を送り、書き出されたbyte列をACKとして復元する。
    fn send_and_capture_ack(reply: Message) -> Ack {
        let mut pi = connected_session();
        let _ = pi.send(reply, 400).expect("queueへ入る");
        let mut sim = Sim::default();
        while matches!(pi.pump_write(&mut sim), super::Pump::Progress(_)) {}
        let written = String::from_utf8(sim.written).expect("UTF-8である");
        let line = written.lines().next().expect("1行ある");
        match decode_line(line).expect("復元できる").message {
            Message::Ack(ack) => ack,
            other => panic!("Ackを期待した: {other:?}"),
        }
    }

    fn connected_session_with_sid(sid: u32) -> Session {
        let mut session = Session::new(config(), sid);
        session.note_connected();
        session
    }

    /// 受け入れ条件: `boot`を受信するとsessionを確立し、ACKを返せる。
    #[test]
    fn a_boot_over_the_wire_establishes_a_session_and_its_ack_reaches_the_wire() {
        let mut esp32_in = connected_session_with_sid(ESP32_SID);
        let line = boot_line(ESP32_SID, 1);
        let line_len = line.len();
        let mut sim = Sim::with_reads(vec![Ok(line.into_bytes())]);
        let frame = recv_one_frame(&mut esp32_in, &mut sim, line_len);

        let mut peer = PeerSession::new(super::duplicate_policy());
        let Message::Boot(boot) = frame.message else {
            panic!("Bootを期待した");
        };
        let handled = peer.handle_boot(frame.envelope.sid, frame.envelope.id, boot, 0);
        assert!(matches!(
            handled.outcome,
            BootOutcome::Established { sid: ESP32_SID, .. }
        ));
        assert_eq!(peer.esp32_sid(), Some(ESP32_SID));

        let ack = send_and_capture_ack(handled.reply);
        assert_eq!(ack.reply_sid, ESP32_SID);
        assert_eq!(ack.reply_to, 1);
        assert_eq!(ack.status, AckStatus::Ok);
    }

    /// 受け入れ条件: `boot`の再送（duplicate）は同じACKのreplayになる。
    #[test]
    fn a_retried_boot_line_replays_the_same_ack_over_the_wire() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let line = boot_line(ESP32_SID, 1);
        let line_len = line.len();
        let mut sim = Sim::with_reads(vec![Ok(line.clone().into_bytes()), Ok(line.into_bytes())]);
        let mut esp32_in = connected_session_with_sid(ESP32_SID);

        let first_frame = recv_one_frame(&mut esp32_in, &mut sim, line_len);
        let Message::Boot(boot) = first_frame.message.clone() else {
            panic!("Bootを期待した");
        };
        let first = peer.handle_boot(first_frame.envelope.sid, first_frame.envelope.id, boot, 0);

        let retry_frame = recv_one_frame(&mut esp32_in, &mut sim, line_len);
        let Message::Boot(boot) = retry_frame.message else {
            panic!("Bootを期待した");
        };
        let retry = peer.handle_boot(retry_frame.envelope.sid, retry_frame.envelope.id, boot, 0);

        assert_eq!(retry.outcome, BootOutcome::Replayed);
        assert_eq!(
            send_and_capture_ack(retry.reply),
            send_and_capture_ack(first.reply)
        );
    }

    /// 受け入れ条件: `ping`への応答（ACK）を、Piが送った要求と相関できる。
    #[test]
    fn pings_ack_is_correlated_with_the_outstanding_request() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let _ = peer.handle_boot(ESP32_SID, 1, boot_payload(), 0);

        let mut pi = connected_session_with_sid(PI_SID);
        let id = pi.send(Message::Ping, 500).expect("queueへ入る");
        let _ = peer.note_sent(id, Message::Ping, 500);

        let ack = Ack {
            reply_sid: PI_SID,
            reply_to: id,
            status: AckStatus::Ok,
            code: None,
            detail: None,
        };
        let line = ack_line(ESP32_SID, 2, ack);
        let line_len = line.len();
        let mut sim = Sim::with_reads(vec![Ok(line.into_bytes())]);
        let mut esp32_in = connected_session_with_sid(ESP32_SID);
        let frame = recv_one_frame(&mut esp32_in, &mut sim, line_len);

        let Message::Ack(ack) = frame.message else {
            panic!("Ackを期待した");
        };
        let correlated = peer
            .correlate_ack(frame.envelope.sid, PI_SID, ack)
            .expect("相関が取れる");
        assert_eq!(correlated.request, OutstandingKind::Ping);
    }

    /// 受け入れ条件: `get_status`への応答（ACK＋`status`）を相関し、`status`を受理できる。
    #[test]
    fn get_status_ack_and_status_are_accepted_for_the_current_session() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let _ = peer.handle_boot(ESP32_SID, 1, boot_payload(), 0);

        let mut pi = connected_session_with_sid(PI_SID);
        let id = pi.send(Message::GetStatus, 500).expect("queueへ入る");
        let _ = peer.note_sent(id, Message::GetStatus, 500);

        let ack = Ack {
            reply_sid: PI_SID,
            reply_to: id,
            status: AckStatus::Ok,
            code: None,
            detail: None,
        };
        let ack_line_text = ack_line(ESP32_SID, 2, ack);
        let ack_line_len = ack_line_text.len();
        let status_line_text = status_line(ESP32_SID, 3);
        let status_line_len = status_line_text.len();
        let mut sim = Sim::with_reads(vec![
            Ok(ack_line_text.into_bytes()),
            Ok(status_line_text.into_bytes()),
        ]);
        let mut esp32_in = connected_session_with_sid(ESP32_SID);

        let ack_frame = recv_one_frame(&mut esp32_in, &mut sim, ack_line_len);
        let Message::Ack(ack) = ack_frame.message else {
            panic!("Ackを期待した");
        };
        assert_eq!(
            peer.correlate_ack(ack_frame.envelope.sid, PI_SID, ack)
                .expect("相関が取れる")
                .request,
            OutstandingKind::GetStatus
        );

        let status_frame = recv_one_frame(&mut esp32_in, &mut sim, status_line_len);
        let Message::Status(status) = status_frame.message else {
            panic!("Statusを期待した");
        };
        assert!(
            peer.accept_status(status_frame.envelope.sid, *status)
                .is_ok(),
            "現在sessionからのstatusは受理する"
        );
    }

    // 受け入れ条件の`duplicate_expired`: `boot`単独では、正規のtrafficで容量超過は
    // 起きない（1 sessionにつき1つの`id`しか処理しないため）。容量の境界そのものは
    // `crates/deskcat-core/src/protocol/duplicate.rs`（Issue #19で移した）の
    // `an_id_evicted_by_capacity_is_expired_not_new`が検査する。保持期間を過ぎた再送は
    // `a_repeated_boot_is_not_executed_twice`が公開APIを通して検査する。

    /// 受け入れ条件: retired sessionからの`boot`は`stale_session`として遮蔽する。
    #[test]
    fn a_boot_from_a_retired_esp32_sid_is_screened_as_stale_session() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let _ = peer.handle_boot(ESP32_SID, 1, boot_payload(), 0);
        // 別のsidへ遷移させ、ESP32_SIDをretiredへ移す。
        let _ = peer.handle_boot(ESP32_SID + 1, 1, boot_payload(), 0);

        let mut esp32_in = connected_session_with_sid(ESP32_SID);
        let line = boot_line(ESP32_SID, 2);
        let line_len = line.len();
        let mut sim = Sim::with_reads(vec![Ok(line.into_bytes())]);
        let frame = recv_one_frame(&mut esp32_in, &mut sim, line_len);
        let Message::Boot(boot) = frame.message else {
            panic!("Bootを期待した");
        };

        let rejected = peer.handle_boot(frame.envelope.sid, frame.envelope.id, boot, 0);
        assert_eq!(
            rejected.outcome,
            BootOutcome::Rejected(PeerRejection::StaleSession)
        );
        let ack = send_and_capture_ack(rejected.reply);
        assert_eq!(ack.status, AckStatus::Rejected);
        assert_eq!(ack.code, Some(ErrorCode::StaleSession));
    }

    /// 受け入れ条件: 現在のESP32 sessionを確立していないうちに届いたACKは、
    /// Piの要求と相関しないため遮蔽する（`stale_session`の遮蔽と同じ考え方）。
    #[test]
    fn an_ack_before_any_session_is_established_is_screened_out() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let ack = Ack {
            reply_sid: PI_SID,
            reply_to: 1,
            status: AckStatus::Ok,
            code: None,
            detail: None,
        };
        assert_eq!(
            peer.correlate_ack(ESP32_SID, PI_SID, ack),
            Err(PeerRejection::UnmatchedAck)
        );
    }

    /// 受け入れ条件（Issue #12）: reconnect時に現在状態を同期する。
    ///
    /// `boot`でESP32 sessionを確立したら、ACKに続けて`get_status`を自動で送信し、
    /// 応答を追跡する（§10.1 step1〜4）。`apps/deskcatd/src/serial/coordinator.rs`が
    /// `Session`と`PeerSession`の両方へ実際に書き込む経路をここで確認する。
    #[test]
    fn establishing_an_esp32_session_sends_get_status_and_tracks_it() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);

        let handled = handle_boot(&mut pi, &mut peer, ESP32_SID, 1, boot_payload(), 500);
        assert!(matches!(
            handled.outcome,
            BootOutcome::Established { sid: ESP32_SID, .. }
        ));

        let mut sim = Sim::default();
        while pi.pending_out() > 0 {
            match pi.pump_write(&mut sim) {
                Pump::Progress(_) | Pump::Idle => {}
                other => panic!("書き出しが進まない: {other:?}"),
            }
        }
        let written = String::from_utf8(sim.written).expect("UTF-8である");
        let mut lines = written.lines();

        let ack = decode_line(lines.next().expect("ACKがある")).expect("復元できる");
        assert!(
            matches!(ack.message, Message::Ack(_)),
            "1件目はbootへのACKである"
        );

        let get_status = decode_line(lines.next().expect("get_statusがある")).expect("復元できる");
        assert_eq!(
            get_status.message,
            Message::GetStatus,
            "ACKに続けてget_statusを送る（§10.1 step4）"
        );
        assert!(lines.next().is_none(), "この2件しか送っていない");

        assert_eq!(
            peer.outstanding_len(),
            1,
            "送ったget_statusをoutstandingとして追跡する"
        );
    }

    /// `get_status`のqueueへの投入が失敗しても、session確立という事実は失われない。
    ///
    /// 以前の実装は`?`で早期returnしており、この場合に`Err`だけを返して
    /// `BootOutcome::Established`を呼び出し側から隠していた。`PeerSession`の
    /// session状態は`handle_boot`の時点で既に確定しているため、続く送信の
    /// 失敗で見えなくしてはならない。
    #[test]
    fn establishing_a_session_is_still_visible_when_get_status_fails_to_enqueue() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = Session::new(
            config().with_outbox_capacity(1).expect("容量は1以上である"),
            PI_SID,
        );
        pi.note_connected();
        // outboxを埋めておく。ACKとget_statusのどちらも入らない。
        let _ = pi.send(Message::Ping, 400).expect("1件目は入る");

        let handled = handle_boot(&mut pi, &mut peer, ESP32_SID, 1, boot_payload(), 500);

        assert!(
            matches!(
                handled.outcome,
                BootOutcome::Established { sid: ESP32_SID, .. }
            ),
            "送信が失敗してもsession確立の事実は返り値に残る"
        );
        assert_eq!(
            peer.esp32_sid(),
            Some(ESP32_SID),
            "PeerSessionの状態も巻き戻らない"
        );
        assert_eq!(
            peer.outstanding_len(),
            0,
            "get_statusの送信自体が失敗したので追跡もしない"
        );
        assert!(
            peer.status_sync_pending(),
            "送れなかったことを覚えておき、次のtickで再試行する"
        );
    }

    /// 受け入れ条件（Issue #12）: `boot`確立直後の`get_status`送信が失敗しても、
    /// outboxが空けば次のtickで再試行して送り切る。
    ///
    /// §10.1は通信断からのrecovery手順である。その最初の一歩（step4）が
    /// outbox輻輳で静かに失敗し、二度と送られないのでは「Reconnect時に現在状態を
    /// 同期する」を満たさない。
    #[test]
    fn a_pending_status_sync_is_retried_and_sent_once_the_outbox_has_room() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        // ACK timeoutにはまだ達していない前提のpolicyを、configとして持たせる
        // （`retry_due_requests`は`session.config().retry()`から読む）。
        let config = config()
            .with_outbox_capacity(1)
            .expect("容量は1以上である")
            .with_retry(RetryPolicy::new(Duration::from_millis(500), 3).expect("妥当な設定"));
        let mut pi = Session::new(config, PI_SID);
        pi.note_connected();
        let _ = pi.send(Message::Ping, 400).expect("1件目は入る");

        let _ = handle_boot(&mut pi, &mut peer, ESP32_SID, 1, boot_payload(), 500);
        assert!(peer.status_sync_pending(), "前提: 初回送信は失敗している");

        // outboxを空ける（先に入れていたpingを書き出す）。
        let mut sim = Sim::default();
        while pi.pending_out() > 0 {
            let _ = pi.pump_write(&mut sim);
        }
        assert_eq!(pi.pending_out(), 0);

        // 次のtick。
        let _ = retry_due_requests(&mut pi, &mut peer, 600);

        assert!(!peer.status_sync_pending(), "送れたのでflagは落ちている");
        assert_eq!(
            peer.outstanding_len(),
            1,
            "送れたget_statusはpoll_outstandingの追跡へ引き継がれる"
        );

        sim.written.clear();
        while pi.pending_out() > 0 {
            let _ = pi.pump_write(&mut sim);
        }
        let written = String::from_utf8(sim.written).expect("UTF-8である");
        let sent = decode_line(written.lines().next().expect("1行ある")).expect("復元できる");
        assert_eq!(sent.message, Message::GetStatus, "get_statusが実際に出た");
    }

    /// `boot`の再送（duplicate）では`get_status`を送り直さない。
    ///
    /// session遷移が起きていないため（`BootOutcome::Replayed`）、§10.1 step1〜4は
    /// 実行しない。二重にstate同期要求を送ると、無関係な`get_status`が積み上がる。
    #[test]
    fn a_replayed_boot_does_not_resend_get_status() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);

        let _ = handle_boot(&mut pi, &mut peer, ESP32_SID, 1, boot_payload(), 500);
        let pending_after_first = pi.pending_out();

        let handled = handle_boot(&mut pi, &mut peer, ESP32_SID, 1, boot_payload(), 600);
        assert_eq!(handled.outcome, BootOutcome::Replayed);

        // ACKのreplay 1件だけが増える。get_statusは増えない。
        assert_eq!(pi.pending_out(), pending_after_first + 1);
        assert_eq!(peer.outstanding_len(), 1, "追跡している要求は増えていない");
    }

    /// 受け入れ条件（Issue #12）: retryで同じidを使用する。
    ///
    /// ACK timeoutを超えた`ping`を、`apps/deskcatd/src/serial/coordinator.rs`の
    /// `retry_due_requests`が同じ`id`のままwireへ送り直す（§9）。
    #[test]
    fn retry_due_requests_resends_a_timed_out_ping_with_the_same_id() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let _ = peer.handle_boot(ESP32_SID, 1, boot_payload(), 0);

        let config = config()
            .with_retry(RetryPolicy::new(Duration::from_millis(500), 3).expect("妥当な設定"));
        let mut pi = Session::new(config, PI_SID);
        pi.note_connected();
        let id = pi.send(Message::Ping, 100).expect("queueへ入る");
        let _ = peer.note_sent(id, Message::Ping, 100);

        // 最初の送出をwireから追い出しておく。以降で拾うのは再送分だけにする。
        let mut sim = Sim::default();
        while pi.pending_out() > 0 {
            let _ = pi.pump_write(&mut sim);
        }

        let outcomes = retry_due_requests(&mut pi, &mut peer, 700);
        assert_eq!(
            outcomes,
            vec![RetryOutcome::Resent(id, OutstandingKind::Ping)]
        );

        sim.written.clear();
        while pi.pending_out() > 0 {
            let _ = pi.pump_write(&mut sim);
        }
        let written = String::from_utf8(sim.written).expect("UTF-8である");
        let resent =
            decode_line(written.lines().next().expect("再送した1行がある")).expect("復元できる");
        assert_eq!(resent.envelope.id, id, "同じidで再送している");
        assert_eq!(resent.message, Message::Ping);
    }

    /// 受け入れ条件（Issue #12）: retry予算を使い切ったら取り下げる。
    #[test]
    fn retry_due_requests_gives_up_after_exhausting_the_budget() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let _ = peer.handle_boot(ESP32_SID, 1, boot_payload(), 0);

        let config = config()
            .with_retry(RetryPolicy::new(Duration::from_millis(100), 1).expect("妥当な設定"));
        let mut pi = Session::new(config, PI_SID);
        pi.note_connected();
        let id = pi.send(Message::Ping, 0).expect("queueへ入る");
        let _ = peer.note_sent(id, Message::Ping, 0);

        let first = retry_due_requests(&mut pi, &mut peer, 100);
        assert_eq!(first, vec![RetryOutcome::Resent(id, OutstandingKind::Ping)]);

        let second = retry_due_requests(&mut pi, &mut peer, 200);
        assert_eq!(
            second,
            vec![RetryOutcome::GaveUp(id, OutstandingKind::Ping)]
        );
        assert_eq!(peer.outstanding_len(), 0, "取り下げ後は追跡しない");
    }

    /// `retry_due_requests`は`session.config().retry()`が持つ方針を実際に読む。
    ///
    /// `SerialConfig`が`RetryPolicy`を保持するようになった後、`retry_due_requests`が
    /// 別途受け取っていた`policy`引数と食い違いうる状態だった。関数からその引数を
    /// 外し、`session.config()`から読むよう直した（[`Session::begin_reconnect`]が
    /// `self.config.reconnect()`を読むのと同じ形）。ここでは、`with_retry`で
    /// configへ持たせた短いACK timeoutが実際に効くことを確認する。
    #[test]
    fn retry_due_requests_reads_the_policy_from_session_config() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let _ = peer.handle_boot(ESP32_SID, 1, boot_payload(), 0);

        // configへ持たせたのは50ms timeout。既定のprovisional値（500ms）のままなら、
        // 30ms経過時点ではまだtimeoutしていないはずである。
        let config = config()
            .with_retry(RetryPolicy::new(Duration::from_millis(50), 1).expect("妥当な設定"));
        let mut pi = Session::new(config, PI_SID);
        pi.note_connected();
        let id = pi.send(Message::Ping, 0).expect("queueへ入る");
        let _ = peer.note_sent(id, Message::Ping, 0);

        let outcomes = retry_due_requests(&mut pi, &mut peer, 30);
        assert_eq!(
            outcomes,
            vec![],
            "configの50ms timeoutにはまだ達していない（既定の500msを読んでいたら空でも意味が無い比較になる）"
        );

        let outcomes = retry_due_requests(&mut pi, &mut peer, 60);
        assert_eq!(
            outcomes,
            vec![RetryOutcome::Resent(id, OutstandingKind::Ping)],
            "configの50ms timeoutを超えたら再送する"
        );
    }

    /// `line`をPi自身の`Session`で受信し、[`handle_frame`]へ渡す。
    fn receive(pi: &mut Session, peer: &mut PeerSession, line: &str, now_ms: u64) -> Received {
        let mut sim = Sim::with_reads(vec![Ok(line.as_bytes().to_vec())]);
        let frame = recv_one_frame(pi, &mut sim, line.len());
        handle_frame(pi, peer, frame, now_ms)
    }

    /// Piの送信queueを書き出し、送ったframeを順に返す。
    fn drain_sent(pi: &mut Session) -> Vec<Frame> {
        let mut sim = Sim::default();
        while pi.pending_out() > 0 {
            match pi.pump_write(&mut sim) {
                Pump::Progress(_) | Pump::Idle => {}
                other => panic!("書き出しが進まない: {other:?}"),
            }
        }
        let written = String::from_utf8(sim.written).expect("UTF-8である");
        written
            .lines()
            .map(|line| decode_line(line).expect("復元できる"))
            .collect()
    }

    fn ok_ack(reply_to: u32) -> Ack {
        Ack {
            reply_sid: PI_SID,
            reply_to,
            status: AckStatus::Ok,
            code: None,
            detail: None,
        }
    }

    /// `boot`でESP32 sessionを確立し、`handle_boot`が送った`get_status`の`id`を返す。
    fn establish(pi: &mut Session, peer: &mut PeerSession, esp32_sid: u32, now_ms: u64) -> u32 {
        let received = receive(pi, peer, &boot_line(esp32_sid, 1), now_ms);
        assert!(matches!(
            received,
            Received::Boot(ref handled) if matches!(handled.outcome, BootOutcome::Established { .. })
        ));
        let sent = drain_sent(pi);
        assert_eq!(sent.len(), 2, "bootへのACKとget_status: {sent:?}");
        assert_eq!(sent[1].message, Message::GetStatus);
        sent[1].envelope.id
    }

    /// 受け入れ条件（Issue #12）: `ping`にACKが返る。
    ///
    /// wireから受けたACKを[`handle_frame`]が`ping`と相関し、要求を完了させる。
    #[test]
    fn a_ping_ack_received_over_the_wire_completes_the_ping() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let _ = establish(&mut pi, &mut peer, ESP32_SID, 0);
        let status_id_pending = peer.outstanding_len();

        let ping_id = pi.send(Message::Ping, 10).expect("queueへ入る");
        let _ = peer.note_sent(ping_id, Message::Ping, 10);

        let received = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID, 2, ok_ack(ping_id)),
            20,
        );
        let Received::Ack(correlated) = received else {
            panic!("Ackを期待した: {received:?}");
        };
        assert_eq!(correlated.request, OutstandingKind::Ping);
        assert_eq!(correlated.ack.status, AckStatus::Ok);
        assert_eq!(peer.outstanding_len(), status_id_pending, "pingは完了した");
    }

    /// 受け入れ条件（Issue #12）: `get_status`にACKと`status`が返る。
    ///
    /// ACKを相関した後に届いた`status`は応答（`solicited`）として受理し、
    /// その次の`status`は定期のもの（§4.6）として区別する。
    #[test]
    fn a_get_status_ack_followed_by_status_is_accepted_as_the_reply() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let status_id = establish(&mut pi, &mut peer, ESP32_SID, 0);

        let received = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID, 2, ok_ack(status_id)),
            10,
        );
        assert!(
            matches!(received, Received::Ack(ref c) if c.request == OutstandingKind::GetStatus),
            "{received:?}"
        );
        assert!(peer.status_awaited());

        let received = receive(&mut pi, &mut peer, &status_line(ESP32_SID, 3), 20);
        let Received::Status(accepted) = received else {
            panic!("Statusを期待した: {received:?}");
        };
        assert!(accepted.solicited, "get_statusへの応答である");
        assert!(!peer.status_awaited());

        let received = receive(&mut pi, &mut peer, &status_line(ESP32_SID, 4), 30);
        let Received::Status(accepted) = received else {
            panic!("Statusを期待した: {received:?}");
        };
        assert!(
            !accepted.solicited,
            "待っていないstatusは定期のものとして区別する"
        );
    }

    /// `get_status`が拒否されたら、`status`を応答として待たない。
    #[test]
    fn a_rejected_get_status_does_not_wait_for_a_status() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let status_id = establish(&mut pi, &mut peer, ESP32_SID, 0);

        let rejected = Ack {
            status: AckStatus::Rejected,
            code: Some(ErrorCode::StaleSession),
            ..ok_ack(status_id)
        };
        let received = receive(&mut pi, &mut peer, &ack_line(ESP32_SID, 2, rejected), 10);
        assert!(
            matches!(received, Received::Ack(ref c) if c.ack.status == AckStatus::Rejected),
            "{received:?}"
        );
        assert!(!peer.status_awaited());
        assert_eq!(peer.outstanding_len(), 0, "拒否は終端の応答である");
    }

    /// 受け入れ条件（Issue #12）: Piがsession追跡をresetする（§10.1 step2）。
    ///
    /// ESP32が再起動して新しい`sid`の`boot`を送ると、旧sessionの未完了要求、
    /// `status`の待ち、duplicate履歴を破棄する。旧sessionから遅れて届いたACKは
    /// `stale_session`、新sessionから届いた旧`id`へのACKは相関しない。
    #[test]
    fn a_new_esp32_boot_resets_the_tracking_of_the_old_session() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let old_status_id = establish(&mut pi, &mut peer, ESP32_SID, 0);
        let received = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID, 2, ok_ack(old_status_id)),
            10,
        );
        assert!(matches!(received, Received::Ack(_)));
        assert!(peer.status_awaited(), "前提: 旧sessionのstatusを待っている");
        let ping_id = pi.send(Message::Ping, 20).expect("queueへ入る");
        let _ = peer.note_sent(ping_id, Message::Ping, 20);
        let _ = drain_sent(&mut pi);

        let new_sid = ESP32_SID + 1;
        let _ = establish(&mut pi, &mut peer, new_sid, 30);
        assert_eq!(peer.esp32_sid(), Some(new_sid));
        assert!(!peer.status_awaited(), "旧sessionのstatusの待ちを解いた");
        assert_eq!(
            peer.outstanding_len(),
            1,
            "残るのは新sessionのget_statusだけ"
        );
        assert_eq!(peer.counters().session_switches, 2);

        let late = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID, 3, ok_ack(ping_id)),
            40,
        );
        assert_eq!(
            late,
            Received::Rejected {
                type_str: "ack",
                rejection: PeerRejection::StaleSession
            }
        );
        let unmatched = receive(
            &mut pi,
            &mut peer,
            &ack_line(new_sid, 2, ok_ack(ping_id)),
            50,
        );
        assert_eq!(
            unmatched,
            Received::Rejected {
                type_str: "ack",
                rejection: PeerRejection::UnmatchedAck
            }
        );
        let status = receive(&mut pi, &mut peer, &status_line(new_sid, 3), 60);
        assert!(
            matches!(status, Received::Status(ref a) if !a.solicited),
            "新sessionのget_statusはまだACKされていない: {status:?}"
        );
    }

    /// 受け入れ条件（Issue #12）: duplicateが2回実行されない。
    ///
    /// 同じ`(sid, id)`の`boot`を何度受けても、session遷移と`get_status`の送出（§10.1の
    /// step2〜4）は1回だけであり、再送には保持したACKをそのまま返す。保持期間を過ぎた
    /// 再送は`duplicate_expired`で拒否し、遷移として受け直さない。
    #[test]
    fn a_repeated_boot_is_not_executed_twice() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let _ = establish(&mut pi, &mut peer, ESP32_SID, 0);

        let mut replies = Vec::new();
        for now in [100, 200, 300] {
            let received = receive(&mut pi, &mut peer, &boot_line(ESP32_SID, 1), now);
            assert!(
                matches!(received, Received::Boot(ref h) if h.outcome == BootOutcome::Replayed),
                "{received:?}"
            );
            replies.extend(drain_sent(&mut pi));
        }
        assert_eq!(replies.len(), 3, "ACKのreplayだけを返す: {replies:?}");
        assert!(
            replies
                .iter()
                .all(|f| matches!(&f.message, Message::Ack(a) if a.status == AckStatus::Ok))
        );
        assert_eq!(peer.counters().session_switches, 1);
        assert_eq!(peer.counters().duplicate_replays, 3);

        // test用の保持期間（`duplicate_policy`）を過ぎた再送。
        let received = receive(&mut pi, &mut peer, &boot_line(ESP32_SID, 1), 1_000);
        assert!(
            matches!(
                received,
                Received::Boot(ref h)
                    if h.outcome == BootOutcome::Rejected(PeerRejection::DuplicateExpired)
            ),
            "{received:?}"
        );
        let sent = drain_sent(&mut pi);
        assert_eq!(sent.len(), 1, "拒否ACKだけでget_statusは送らない: {sent:?}");
        assert_eq!(peer.counters().session_switches, 1);
    }

    /// ESP32→Piで定義されていないtypeは、応答せず計上する（§3、§8）。
    #[test]
    fn a_hello_received_by_the_pi_is_ignored_and_counted() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let _ = establish(&mut pi, &mut peer, ESP32_SID, 0);

        let line = encode_line(&Frame::new(
            Envelope {
                v: limits::PROTOCOL_VERSION,
                sid: ESP32_SID,
                id: 2,
                ts_ms: 10,
            },
            super::hello(),
        ))
        .expect("encodeできる");
        let received = receive(&mut pi, &mut peer, &line, 10);
        assert_eq!(received, Received::UndefinedType("hello"));
        assert_eq!(peer.counters().unknown_types, 1);
        assert_eq!(peer.counters().stale_sessions, 0, "sidの判定より先に扱う");
        assert!(drain_sent(&mut pi).is_empty(), "応答しない");
    }

    /// ESP32→Piのeventを`sid`/`id`で1行にする。
    fn event_line(sid: u32, id: u32, message: Message) -> String {
        encode_line(&Frame::new(
            Envelope {
                v: limits::PROTOCOL_VERSION,
                sid,
                id,
                ts_ms: 10,
            },
            message,
        ))
        .expect("encodeできる")
    }

    /// 現在sessionのeventは[`Received::Event`]として呼び出し側へ渡し、応答しない（§4.2〜§4.5、§8）。
    #[test]
    fn an_event_from_the_current_session_is_handed_to_the_caller_without_a_reply() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let _ = establish(&mut pi, &mut peer, ESP32_SID, 0);

        let events = [
            Message::HeadTouched(HeadTouched { duration_ms: 720 }),
            Message::Tapped,
            Message::Lifted(Lifted { duration_ms: 1_200 }),
            Message::Environment(Environment {
                temperature_c: None,
                humidity_pct: None,
                pressure_hpa: None,
            }),
        ];
        for (id, message) in (2_u32..).zip(events) {
            let line = event_line(ESP32_SID, id, message.clone());
            match receive(&mut pi, &mut peer, &line, 10) {
                Received::Event(frame) => {
                    assert_eq!(frame.message, message);
                    assert_eq!(frame.envelope.sid, ESP32_SID);
                    assert_eq!(frame.envelope.id, id);
                }
                other => panic!("Eventを期待した: {other:?}"),
            }
        }
        assert!(drain_sent(&mut pi).is_empty(), "eventへは応答しない");
        assert_eq!(
            peer.counters().unknown_types,
            0,
            "定義されていないtypeではない"
        );
        assert_eq!(peer.counters().stale_sessions, 0);
    }

    /// 現在sessionでない`sid`のeventは`stale_session`として数え、渡さない（§5.1優先順位4）。
    #[test]
    fn an_event_from_an_unapproved_sid_is_rejected_as_stale_session() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);

        // sessionが未確立のとき。
        let line = event_line(ESP32_SID, 2, Message::Tapped);
        assert_eq!(
            receive(&mut pi, &mut peer, &line, 10),
            Received::Rejected {
                type_str: "tapped",
                rejection: PeerRejection::StaleSession
            }
        );

        // 確立した後に、別の`sid`から届いたとき。
        let _ = establish(&mut pi, &mut peer, ESP32_SID, 0);
        let line = event_line(
            ESP32_SID + 1,
            3,
            Message::HeadTouched(HeadTouched { duration_ms: 1 }),
        );
        assert_eq!(
            receive(&mut pi, &mut peer, &line, 10),
            Received::Rejected {
                type_str: "head_touched",
                rejection: PeerRejection::StaleSession
            }
        );
        assert_eq!(peer.counters().stale_sessions, 2);
        assert!(drain_sent(&mut pi).is_empty(), "応答しない");
    }

    /// `set_expression`へのACKを、Piが送った要求と相関できる（§6、#491）。
    #[test]
    fn a_set_expression_ack_is_correlated_with_the_outstanding_request() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let _ = establish(&mut pi, &mut peer, ESP32_SID, 0);
        let _ = drain_sent(&mut pi);

        let command = Message::SetExpression(SetExpression {
            name: ExpressionName::Happy,
            transition_ms: 0,
        });
        let id = pi.send(command.clone(), 20).expect("queueへ入る");
        assert_eq!(
            peer.note_sent(id, command, 20),
            Some(OutstandingKind::SetExpression)
        );

        let ack = Ack {
            reply_sid: PI_SID,
            reply_to: id,
            status: AckStatus::Rejected,
            code: Some(ErrorCode::StaleSession),
            detail: None,
        };
        match receive(&mut pi, &mut peer, &ack_line(ESP32_SID, 5, ack), 30) {
            Received::Ack(correlated) => {
                assert_eq!(correlated.request, OutstandingKind::SetExpression);
                assert_eq!(correlated.ack.code, Some(ErrorCode::StaleSession));
            }
            other => panic!("Ackを期待した: {other:?}"),
        }
        assert_eq!(peer.counters().unmatched_acks, 0);
    }

    /// Piが`hello`を送り、その`id`を記録する。
    fn send_hello(pi: &mut Session, peer: &mut PeerSession, now_ms: u64) -> u32 {
        let id = pi.send(super::hello(), now_ms).expect("queueへ入る");
        peer.note_hello_sent(id);
        let _ = drain_sent(pi);
        id
    }

    /// Piの起動直後、ESP32の`sid`を承認していない状態で届いた`hello`へのACKは、
    /// `hello`の結果として受理しない（§6）。§6の不一致（`unmatched_acks`）とは分けて数える。
    #[test]
    fn a_hello_ack_from_an_unapproved_esp32_session_is_counted_apart_from_unmatched_acks() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let hello_id = send_hello(&mut pi, &mut peer, 0);

        let received = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID, 7, ok_ack(hello_id)),
            10,
        );

        assert_eq!(
            received,
            Received::Rejected {
                type_str: "ack",
                rejection: PeerRejection::UnapprovedHelloAck
            }
        );
        assert_eq!(peer.counters().unapproved_hello_acks, 1);
        assert_eq!(
            peer.counters().unmatched_acks,
            0,
            "本物の不一致と数え分ける"
        );
        assert_eq!(peer.esp32_sid(), None, "ESP32のsidは記録しない");
        assert!(drain_sent(&mut pi).is_empty(), "ACKへは応答しない");

        // 受理しないACKでは記録を消さない。同じACKの2件目も同じ分類で数える。
        let again = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID, 8, ok_ack(hello_id)),
            20,
        );
        assert_eq!(
            again,
            Received::Rejected {
                type_str: "ack",
                rejection: PeerRejection::UnapprovedHelloAck
            }
        );
        assert_eq!(peer.counters().unapproved_hello_acks, 2);
        assert_eq!(peer.counters().unmatched_acks, 0);
    }

    /// 未承認のsessionからのACKを受けた後でも、承認済みのsessionからのACKが届けば相関する。
    #[test]
    fn an_unapproved_hello_ack_does_not_consume_the_pending_hello() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let _ = establish(&mut pi, &mut peer, ESP32_SID, 0);
        let hello_id = send_hello(&mut pi, &mut peer, 10);

        let unapproved = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID + 1, 1, ok_ack(hello_id)),
            20,
        );
        assert_eq!(
            unapproved,
            Received::Rejected {
                type_str: "ack",
                rejection: PeerRejection::UnapprovedHelloAck
            }
        );

        let approved = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID, 2, ok_ack(hello_id)),
            30,
        );
        assert!(
            matches!(approved, Received::Ack(ref c) if c.request == OutstandingKind::Hello),
            "{approved:?}"
        );
    }

    /// 最初のESP32 sessionの確立では、先に送った`hello`の待ちを残す。持ち越す旧sessionが無く、
    /// §6の理由が当たらない。`boot`が`hello`より先に届いていても、`hello`のACKは確立した
    /// そのESP32 sessionから`boot`の後に届き、`hello`の結果として相関する。
    #[test]
    fn a_hello_sent_before_the_first_esp32_session_is_answered_after_it() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let hello_id = send_hello(&mut pi, &mut peer, 0);

        let unapproved = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID, 7, ok_ack(hello_id)),
            10,
        );
        assert_eq!(
            unapproved,
            Received::Rejected {
                type_str: "ack",
                rejection: PeerRejection::UnapprovedHelloAck
            }
        );

        let _ = establish(&mut pi, &mut peer, ESP32_SID, 20);
        let resent = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID, 8, ok_ack(hello_id)),
            30,
        );
        assert!(
            matches!(resent, Received::Ack(ref c) if c.request == OutstandingKind::Hello),
            "{resent:?}"
        );
        assert_eq!(peer.counters().unmatched_acks, 0);
    }

    /// 既知の制限: 2回目以降の確立（ESP32 sessionの遷移）では、遷移前の`hello`への待ちを消す（§6）。
    /// 遷移の後に届いた、遷移前の`hello`へのACKは`UnmatchedAck`になる。
    #[test]
    fn a_hello_ack_resent_after_a_later_session_switch_is_unmatched() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let _ = establish(&mut pi, &mut peer, ESP32_SID, 0);
        let hello_id = send_hello(&mut pi, &mut peer, 10);

        let unapproved = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID + 1, 7, ok_ack(hello_id)),
            20,
        );
        assert_eq!(
            unapproved,
            Received::Rejected {
                type_str: "ack",
                rejection: PeerRejection::UnapprovedHelloAck
            }
        );

        let _ = establish(&mut pi, &mut peer, ESP32_SID + 1, 30);
        let resent = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID + 1, 8, ok_ack(hello_id)),
            40,
        );
        assert_eq!(
            resent,
            Received::Rejected {
                type_str: "ack",
                rejection: PeerRejection::UnmatchedAck
            }
        );
    }

    /// 承認済みのESP32 sessionから届いた`hello`へのACKは、`hello`の結果として相関する。
    /// `rejected`ならそのcodeを呼び出し側へ返す（拒否codeの扱いは呼び出し側が決める。§5.1）。
    #[test]
    fn a_hello_ack_from_the_current_esp32_session_is_correlated() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let _ = establish(&mut pi, &mut peer, ESP32_SID, 0);

        let hello_id = send_hello(&mut pi, &mut peer, 10);
        let received = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID, 2, ok_ack(hello_id)),
            20,
        );
        assert!(
            matches!(received, Received::Ack(ref c) if c.request == OutstandingKind::Hello && c.ack.status == AckStatus::Ok),
            "{received:?}"
        );

        let rejected_id = send_hello(&mut pi, &mut peer, 30);
        let rejected = Ack {
            status: AckStatus::Rejected,
            code: Some(ErrorCode::InvalidPayload),
            ..ok_ack(rejected_id)
        };
        let received = receive(&mut pi, &mut peer, &ack_line(ESP32_SID, 3, rejected), 40);
        assert!(
            matches!(received, Received::Ack(ref c) if c.request == OutstandingKind::Hello
                && c.ack.code == Some(ErrorCode::InvalidPayload)),
            "{received:?}"
        );
        assert_eq!(peer.counters().unmatched_acks, 0);
        assert_eq!(peer.counters().unapproved_hello_acks, 0);
    }

    /// `hello`は自動で再送しない（`PROTO-TBD-011`が決まるまで）。ACK timeoutを過ぎても、
    /// `retry_due_requests`は`hello`を送り直さず、取り下げもしない。
    #[test]
    fn a_hello_is_not_retried_by_retry_due_requests() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let config = config()
            .with_retry(RetryPolicy::new(Duration::from_millis(100), 3).expect("妥当な設定"));
        let mut pi = Session::new(config, PI_SID);
        pi.note_connected();
        let hello_id = send_hello(&mut pi, &mut peer, 0);

        let outcomes = retry_due_requests(&mut pi, &mut peer, 10_000);
        assert!(outcomes.is_empty(), "{outcomes:?}");
        assert!(drain_sent(&mut pi).is_empty(), "送り直さない");
        assert_eq!(peer.outstanding_len(), 0);

        // 記録は残っており、遅れて届いたACKも相関する。
        let received = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID, 7, ok_ack(hello_id)),
            10_010,
        );
        assert_eq!(
            received,
            Received::Rejected {
                type_str: "ack",
                rejection: PeerRejection::UnapprovedHelloAck
            }
        );
    }

    /// 記録するのは最新の`hello`だけである。古い`hello`へ遅れて届いたACKは相関しない。
    /// ESP32 sessionの遷移を確定したときも、記録を消す（§6）。
    #[test]
    fn only_the_latest_hello_is_tracked_and_a_session_switch_forgets_it() {
        let mut peer = PeerSession::new(super::duplicate_policy());
        let mut pi = connected_session_with_sid(PI_SID);
        let _ = establish(&mut pi, &mut peer, ESP32_SID, 0);

        let old_id = send_hello(&mut pi, &mut peer, 10);
        let new_id = send_hello(&mut pi, &mut peer, 20);
        let late = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID, 2, ok_ack(old_id)),
            30,
        );
        assert_eq!(
            late,
            Received::Rejected {
                type_str: "ack",
                rejection: PeerRejection::UnmatchedAck
            }
        );

        let _ = establish(&mut pi, &mut peer, ESP32_SID + 1, 40);
        let after_switch = receive(
            &mut pi,
            &mut peer,
            &ack_line(ESP32_SID + 1, 2, ok_ack(new_id)),
            50,
        );
        assert_eq!(
            after_switch,
            Received::Rejected {
                type_str: "ack",
                rejection: PeerRejection::UnmatchedAck
            }
        );
    }
}
