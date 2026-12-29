//! 診断の実行体（`serial_link`と`show_text_probe`）が共に使う部分。
//!
//! 送る内容、止まる条件、終了codeは実行体ごとに違うので、ここには置かない。

use std::time::Instant;

use deskcat_core::protocol::{Frame, Outcome};
use deskcatd::serial::{Received, RetryOutcome};

/// 起動からの経過（milliseconds）。仕様の「Envelope」の`ts_ms`はwall-clock timeではない。
///
/// `u128`から`u64`へは飽和させる。切り捨てると値が巻き戻り、**単調増加という
/// 仕様上の性質が壊れる。**飽和なら止まるだけで、逆行しない。
pub fn uptime_ms(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// 受信した1行の結果をlogにし、frameなら`frames`へ集める。
///
/// **payloadを出さない。**種類だけを出す。中身の扱いは`handle_frame`である。
pub fn collect_frame(outcome: Outcome, frames: &mut Vec<Frame>) {
    match outcome {
        Outcome::Frame(frame) => {
            let (sid, id) = frame.envelope.identity();
            log::info!(
                "行を復元した: sid={sid} id={id} type={}",
                frame.message.type_str()
            );
            frames.push(frame);
        }
        Outcome::Rejected(rejection) => log::warn!(
            "行を拒否した: code={:?} cause={:?} detail={}",
            rejection.code(),
            rejection.cause(),
            rejection.detail()
        ),
    }
}

/// `handle_frame`の判断を1行のlogにする。**`status`とeventの中身は出さない。**`boot`の`outcome`（ESP32の`sid`を
/// 覚えた`boot`の`firmware`／`board`／`reset_reason`を含む）と、ACKの`reply_to`／`status`／`code`と、
/// eventの`type`と`id`は出す。
pub fn log_received(received: &Received) {
    match received {
        Received::Boot(outcome) => log::info!("bootを処理した: outcome={outcome:?}"),
        Received::Ack(correlated) => log::info!(
            "ackを相関した: request={:?} reply_to={} status={:?} code={:?}",
            correlated.request,
            correlated.ack.reply_to,
            correlated.ack.status,
            correlated.ack.code
        ),
        Received::Status(accepted) => {
            log::info!("statusを受理した: solicited={}", accepted.solicited);
        }
        Received::Event(frame) => log::info!(
            "eventを受けた: type={} id={}",
            frame.message.type_str(),
            frame.envelope.id
        ),
        // 拒否と無視は`handle_frame`自身が`log::warn!`へ残している。ここでは重ねて出さない。
        Received::Rejected { .. } | Received::UndefinedType(_) => {}
        // `Received`は`#[non_exhaustive]`である。増えたvariantを黙って捨てない。
        other => log::warn!("未知のReceived: {other:?}"),
    }
}

/// `retry_due_requests`の再送をlogにする。
///
/// 再送の失敗と取り下げは`retry_due_requests`自身が`log::warn!`へ残している。ここでは重ねて出さない。
pub fn log_retries(outcomes: &[RetryOutcome]) {
    for outcome in outcomes {
        match outcome {
            RetryOutcome::Resent(id, kind) => log::info!("再送した: id={id} kind={kind:?}"),
            RetryOutcome::ResendFailed(..) | RetryOutcome::GaveUp(..) => {}
            // `RetryOutcome`は`#[non_exhaustive]`である。増えたvariantを黙って捨てない。
            other => log::warn!("未知のRetryOutcome: {other:?}"),
        }
    }
}

pub fn install_logger(verbose: bool) -> Result<(), ()> {
    // 長時間観察のread timeoutを埋めないよう、既定はInfoとする。
    let level = if verbose {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Info
    };
    logger::install(level).map_err(|error| {
        eprintln!("loggerを入れられない: {error}");
    })
}

/// logの出力に失敗した件数を出す。**握りつぶしていないことをここで示す。**0件でも出す。
pub fn report_log_failures() {
    let failures = logger::write_failures();
    if failures > 0 {
        eprintln!("log出力の失敗: {failures} 件");
    } else {
        log::info!("log出力の失敗: 0 件");
    }
}

/// 出力先を持たない最小のlogger。
///
/// **libraryは`log` facadeだけに依存し、実装の選択は呼び出し側に残す**という
/// `Cargo.toml`の方針に従い、ここで選ぶ。依存を増やさないため自前で書く。
mod logger {
    use std::io::Write as _;
    use std::sync::atomic::{AtomicU64, Ordering};

    /// 出力に失敗した件数。
    ///
    /// **loggerの失敗をlogへ書けない。**書けばそれ自体が失敗しうる経路へ再入する。
    /// counterへ落として、終了時に1度だけ読む。**握りつぶしとの違いはここである。**
    static WRITE_FAILURES: AtomicU64 = AtomicU64::new(0);

    /// 出力に失敗した件数を読む。
    pub fn write_failures() -> u64 {
        WRITE_FAILURES.load(Ordering::Relaxed)
    }

    struct Stderr;

    impl log::Log for Stderr {
        fn enabled(&self, _metadata: &log::Metadata<'_>) -> bool {
            true
        }

        fn log(&self, record: &log::Record<'_>) {
            let mut err = std::io::stderr().lock();
            if writeln!(err, "[{:5}] {}", record.level(), record.args()).is_err() {
                WRITE_FAILURES.fetch_add(1, Ordering::Relaxed);
            }
        }

        fn flush(&self) {
            if std::io::stderr().lock().flush().is_err() {
                WRITE_FAILURES.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    static LOGGER: Stderr = Stderr;

    /// loggerを1度だけ入れる。
    ///
    /// `set_boxed_logger`ではなく`set_logger`を使うのは、`log`の`std` featureを
    /// 要求しないためである（`tests/serial_simulator.rs`と同じ理由）。
    ///
    /// `level`より下は`log`側で捨てられる。
    ///
    /// # Errors
    ///
    /// 既にloggerが入っている場合に[`log::SetLoggerError`]を返す。**捨てない。**
    /// 捨てると、logが1行も出ない状態のまま走り続ける。
    pub fn install(level: log::LevelFilter) -> Result<(), log::SetLoggerError> {
        log::set_logger(&LOGGER)?;
        log::set_max_level(level);
        Ok(())
    }
}

/// 一時fileのlockを別の`File`で持ったまま、`SerialDevice::open`が返すerrorを作る。
#[cfg(test)]
pub fn locked_open_error(name: &str) -> std::io::Error {
    /// 一時fileを、panicしても消す。
    struct TempPath(std::path::PathBuf);
    impl Drop for TempPath {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    // 前の実行がSIGKILLで残したfileと名前が当たらないよう、実行ごとに違う時刻を足す。
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let path = std::env::temp_dir().join(format!(
        "deskcat-{name}-{}-{:?}-{nanos}",
        std::process::id(),
        std::thread::current().id()
    ));
    // 既に在るpath（symlinkを含む）は開かない。自分で作れたpathだけを、後で消す。
    let holder = std::fs::File::options()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
        .expect("一時fileを新しく作れる");
    let temp = TempPath(path);
    holder.try_lock().expect("1つ目のlockは取れる");
    let config =
        deskcatd::serial::SerialConfig::new(temp.0.to_str().expect("utf-8 path"), 115_200).unwrap();
    let Err(error) = deskcatd::serial::SerialDevice::open(&config) else {
        panic!("lockを持たれたportは開けない");
    };
    error
}
