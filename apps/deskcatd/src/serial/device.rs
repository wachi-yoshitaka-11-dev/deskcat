//! 実serial deviceのbackend。
//!
//! [`serial2::SerialPort`]は[`std::io::Read`]と[`std::io::Write`]を実装するため、
//! `transport.rs`のblanket implによって**そのままでも既に[`Transport`]である。**
//! それでもnewtypeを1つ置くのは、**下層のerrorを2点だけ正規化するため**である。
//! この理由が無ければこの型は要らない。消す前に下の2節を読む。
//!
//! [`SerialDevice`]は[`std::io::Read`]／[`std::io::Write`]を**実装しない。**
//! 実装するとblanket implと重なってcompileが通らない（E0119）。
//! 同じ理由で[`std::ops::Deref`]も張らない。derefは衝突しないが、
//! 正規化していない`read`／`write`を経路として再び露出させてしまう。
//!
//! # 正規化1: 切断を表すerrno
//!
//! [`IoDisposition::classify`](crate::serial::IoDisposition::classify)は[`std::io::ErrorKind`]だけで判定し、
//! **知らないkindは意図的に[`Fatal`](crate::serial::IoDisposition::Fatal)へ落とす。**`Fatal`は再接続せずに
//! sessionを止める。
//!
//! ところが、USB serialのadapterをLinux上で抜くと、下層は`EIO`／`ENXIO`／`ENODEV`を返す。
//! standard libraryはこれらに対応する`ErrorKind`を持たず`Uncategorized`にするため、
//! **そのままでは切断が`Fatal`になり、再接続の経路へ入らない。**
//!
//! この3つを[`std::io::ErrorKind::BrokenPipe`]へ包み直し、`classify`が
//! [`Disconnected`](crate::serial::IoDisposition::Disconnected)と読めるようにする。`read`／`write`／`flush`の
//! **3つすべてに掛ける**。hangup中の`tcdrain`も`EIO`を返すため、`flush`を外すと
//! 「flush中に抜かれた」だけが`Fatal`になる。
//!
//! `EBADF`と`ENOTTY`は**写さない。**前者はこちらのfd管理の誤り、後者はtty以外のpathを
//! 設定した誤りであり、いずれも再接続では直らない。`Fatal`が正しい。
//!
//! 正規化を[`classify`](crate::serial::IoDisposition::classify)側へ入れない理由は2つある。errnoの意味はdeviceの
//! 種別に依存する（regular fileの`EIO`は切断ではない）こと、そして`classify`はtestの
//! fakeも通る共通の関数であり、そこへ`libc`を持ち込むと分類の中心が特定OSへ寄ることである。
//!
//! # 正規化2: 読みの`TimedOut`
//!
//! [`serial2`]のunix実装は`read`の先頭で`poll(POLLIN, read_timeout)`を行い、満了すると
//! [`std::io::ErrorKind::TimedOut`]を返す。一方[`Transport`]の契約は
//! **「今はdataが無い」を[`std::io::ErrorKind::WouldBlock`]で表すと定めている。**
//! そのままつなぐと2つ困る。
//!
//! - 契約に反する
//! - 待っているだけのlinkが[`SessionCounters::timeouts`]を延々と増やす。
//!   [`Pump::TimedOut`]は「linkが生きているとも死んでいるとも言えない」＝異常として
//!   定義されているのに、idleを数える時計になってしまう
//!
//! そこで`read`に限り`TimedOut`を`WouldBlock`へ移す。ttyの`read(2)`は`ETIMEDOUT`を
//! 返さないため、[`serial2`]の`read`から出る`TimedOut`はpoll満了以外にありえない。
//!
//! **`write`は移さない。**`POLLOUT`の満了は「送信bufferが窓のあいだ詰まったまま」であり、
//! これは実際に異常である。[`SessionCounters::timeouts`]の意味をこちら側で保つ。
//!
//! # 決めていないこと（`HUPCL`）
//!
//! 既定では、portをcloseするときに`DTR`が落ちる。**本projectの`ESP32` boardで
//! `DTR`／`RTS`が自動resetへ繋がっているかは確認していない。**繋がっていれば、
//! 再接続のたびに`ESP32`が再起動することになり、`boot`／`hello`のhandshake
//! に直接効く。
//!
//! **確認していない以上、ここでは決めない。**現物の確認と、再起動させるか否かの判断は
//! protocol側の話であり、backendが黙って選ぶことではない。**触らない**（＝既定のまま）。
//! `TBD`として残す。
//!
//! **Pi linkはGPIOのUART（TX／RX／GNDだけ。`docs/hardware/gpio-assignment.md`の
//! `Pi–ESP32間のtransport`節）であり、Piの`DTR`は`ESP32`へつながらないため、Pi linkでは
//! この再起動は起きない。**当てはまるのは、hostが`ESP32` board上のUSB-UARTブリッジ（USB）を
//! 開く場合だけである（Pi linkの試験中に、PCのserial monitorで`ESP32`のdebug logを読む場合も
//! これに当たる。再起動が起きるかは確かめていない）。
//!
//! # portの排他
//!
//! [`SerialDevice::open`]は、portを1回だけ開き、その同じhandleへ排他のlock（`flock`の advisory lock）を取る。
//! 取れなければopenを失敗させ、portの設定にも触らない。この失敗は[`SerialDevice::is_port_locked`]で、
//! OSが返す`EBUSY`（一時的なもので、再試行してよい）と区別できる。lockを取ったhandleから
//! そのまま[`serial2::SerialPort`]を作るので、lockの掛かったdeviceと書く先のdeviceは同じである（pathを2回引くと、
//! 間にsymlinkの付け替えやUSBの再列挙があれば別のdeviceになりうる）。lockはportを閉じるときに外れる。
//! これで、`deskcatd`と診断の実行体（`examples/`。同じ`flock`を取る`scripts/link_stress.py`も）が同じportへ同時に書くことは無い。ESP32がPiの`sid`を
//! 直前の1件だけ覚える形は、Piの書き手が同時に1つであることに頼っている（`docs/protocol/esp32-pi-protocol.md`の
//! 見出し「Session IDが必要な理由」）。
//!
//! **advisory lockなので、lockを取らない別のprogram（`screen`など）は防げない。**そうしたprogramでPi linkの
//! portを開かない（`deploy/README.md`）。
//!
//! [`Pump::TimedOut`]: crate::serial::Pump::TimedOut
//! [`SessionCounters::timeouts`]: crate::serial::SessionCounters::timeouts

use std::fmt;
use std::fs::File;
use std::io;
use std::path::Path;
use std::time::Duration;

use crate::serial::config::SerialConfig;
use crate::serial::transport::Transport;

/// 実serial portの上で[`Transport`]を満たす型。
///
/// 生成方法は[`SerialDevice::open`]である。詳細と、この型が存在する理由は
/// [module doc](self)にある。
pub struct SerialDevice {
    port: serial2::SerialPort,
}

/// lockが取れなかったことを表すerror。OSの`EBUSY`と区別するために包む。
#[derive(Debug)]
struct PortLocked;

impl fmt::Display for PortLocked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("portは別の実行体がlockしている")
    }
}

impl std::error::Error for PortLocked {}

/// `path`を読み書きで開き、排他のlockを取って返す。
///
/// **unix専用である**（`O_NOCTTY`と、fdから[`serial2::SerialPort`]を作ること）。`deskcatd`はunix向けである。
///
/// 開き方は[`serial2::SerialPort::open`]と同じにする。`O_NOCTTY`（ttyを、このprocessの制御端末にしない）と
/// `O_NONBLOCK`（modem制御線の状態でopenが止まらないようにする）を付ける。
///
/// # Errors
///
/// 開けなければ、その下層のerrorを返す。別の実行体がlockを持っていれば、
/// [`SerialDevice::is_port_locked`]が真になるerrorを返す。
/// portのlockが取れずに終わる実行体の終了code。
///
/// 75はsysexitsの`EX_TEMPFAIL`（一時的な失敗。少し待てばまた試せる）で、`deskcatd`の
/// `EXIT_SESSION_REDO`（同じ75）も、lockの失敗もその意味に合う。値が同じなので、終了codeだけでは
/// 2つを見分けない（見分けはlogで）。`scripts/link_stress.py`の`PORT_LOCKED_EXIT`も同じ値である。
pub const PORT_LOCKED_EXIT: u8 = 75;

pub(crate) fn lock_port(path: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt as _;

    let file = File::options()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(std::fs::TryLockError::WouldBlock) => {
            Err(io::Error::new(io::ErrorKind::ResourceBusy, PortLocked))
        }
        Err(std::fs::TryLockError::Error(error)) => Err(error),
    }
}

impl SerialDevice {
    /// 読みのtimeoutの既定値。
    ///
    /// **暫定値であり、確定値ではない。**[`Transport::read`]がこの時間だけ待って
    /// dataが来なければ`WouldBlock`を返す（[module doc](self)の正規化2）。
    /// pumpのloopが空回りする間隔でもあるため、短くするとCPUを、長くすると
    /// 送信の待ち時間を食う。確定は実機での測定を待つ。
    ///
    /// [`serial2`]の既定値は読み書きとも3秒であり、そのままでは単線のloopが
    /// idle時に1周3秒止まる。**明示的に設定する必要がある。**
    pub const DEFAULT_READ_TIMEOUT: Duration = Duration::from_millis(50);

    /// 書きのtimeoutの既定値。
    ///
    /// **暫定値であり、確定値ではない。**送信bufferがこの時間ずっと詰まったままなら
    /// `TimedOut`を返す。読みと違い、これは異常として数える（[module doc](self)）。
    pub const DEFAULT_WRITE_TIMEOUT: Duration = Duration::from_millis(500);

    /// 設定されたportを開く。
    ///
    /// baudは[`SerialConfig::baud`]から採る。8 data bits、parityなし、stop bit 1、
    /// flow controlなしのraw modeで開く。timeoutは[`Self::DEFAULT_READ_TIMEOUT`]と
    /// [`Self::DEFAULT_WRITE_TIMEOUT`]である。
    ///
    /// # Errors
    ///
    /// 下層のopenと設定適用の失敗をそのまま返す。別の実行体がportのlockを持っていれば、
    /// [`Self::is_port_locked`]が真になるerrorを返す（[module doc](self)の「portの排他」）。
    ///
    /// **lockの失敗は再試行しない。**開き直しを続けると、lockを持つ実行体が終わった隙にportを取り、
    /// 次に起こされた`deskcatd`を締め出す。呼び出し側は終了する。
    ///
    /// **この errorを[`IoDisposition::classify`](crate::serial::IoDisposition::classify)へ渡さない。**同関数が分類するのは
    /// 確立済みのlinkの上で起きたI/O errorである。openの失敗のうち`ENOENT`（device nodeが
    /// まだ無い）、`EACCES`（`udev`のruleが当たる前）、`EBUSY`はいずれもUSBの再列挙中に
    /// 起きる一時的なものだが、`classify`はこれらを[`IoDisposition::Fatal`](crate::serial::IoDisposition::Fatal)にする。
    /// **復帰しようとしているまさにその場面でsessionを永久に止めることになる。**
    /// 再接続のloopは、lockの失敗を除くopenの失敗を、[`Session::begin_reconnect`](crate::serial::Session::begin_reconnect)が
    /// `None`を返すまで単純に再試行する。下の例がその形である。
    ///
    /// # 例
    ///
    /// 呼び出し側のloop。**`serial`はloopを持たない**（[`Session`](crate::serial::Session)はtransportを
    /// 所有せず、pumpの引数で受け取る）。実portを開くため`no_run`である。
    ///
    /// ```no_run
    /// use std::thread::sleep;
    ///
    /// use deskcatd::serial::{Pump, SerialConfig, SerialDevice, Session};
    ///
    /// // device名は呼び出し側が設定として渡す。**ここに実機の名前を書かない。**
    /// // 実機のdevice名は現物で確かめていない。
    /// let config = SerialConfig::new("/dev/example", 115_200)?;
    /// let mut session = Session::new(config.clone(), 90_312);
    ///
    /// loop {
    ///     // openの失敗はclassifyへ渡さない。lockの失敗なら終わり、ほかは予算が尽きるまで再試行する。
    ///     let mut device = match SerialDevice::open(&config) {
    ///         Ok(device) => device,
    ///         Err(error) if SerialDevice::is_port_locked(&error) => break,
    ///         Err(_) => {
    ///             let Some(backoff) = session.begin_reconnect() else {
    ///                 break; // 上限に達した。session側がStoppedになっている
    ///             };
    ///             sleep(backoff);
    ///             continue;
    ///         }
    ///     };
    ///
    ///     session.note_connected();
    ///
    ///     loop {
    ///         let read = session.pump_read(&mut device, |outcome| {
    ///             let _ = outcome; // 上位（`PeerSession`）が受け取る
    ///         });
    ///         let write = session.pump_write(&mut device);
    ///
    ///         if matches!(read, Pump::Disconnected | Pump::Fatal)
    ///             || matches!(write, Pump::Disconnected | Pump::Fatal)
    ///         {
    ///             break;
    ///         }
    ///     }
    ///
    ///     let Some(backoff) = session.begin_reconnect() else {
    ///         break;
    ///     };
    ///     sleep(backoff);
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn open(config: &SerialConfig) -> io::Result<Self> {
        Self::open_with_timeouts(
            config,
            Self::DEFAULT_READ_TIMEOUT,
            Self::DEFAULT_WRITE_TIMEOUT,
        )
    }

    /// timeoutを明示して開く。
    ///
    /// 既定値で足りる場合は[`Self::open`]を使う。
    ///
    /// # Errors
    ///
    /// [`Self::open`]と同じである。**openのerrorを
    /// [`IoDisposition::classify`](crate::serial::IoDisposition::classify)へ渡さない。**
    pub fn open_with_timeouts(
        config: &SerialConfig,
        read_timeout: Duration,
        write_timeout: Duration,
    ) -> io::Result<Self> {
        let baud = config.baud();
        // **設定する前にlockを取る。**取れなければportの設定にも触らない。lockを取ったhandleから
        // portを作り、pathを引き直さない（[module doc](self)の「portの排他」）。
        let locked = lock_port(Path::new(config.port()))?;
        let mut port = serial2::SerialPort::from(std::os::fd::OwnedFd::from(locked));

        let configure = move |mut settings: serial2::Settings| -> io::Result<serial2::Settings> {
            // **必ず最初に呼ぶ。**`set_raw`はICANONを落とし`VMIN = 1`／`VTIME = 0`を立てる。
            // これを飛ばすとcanonical modeのままになり、受信byte列に`VEOF`（`0x04`）が
            // 現れた時点で`read`が`Ok(0)`を返す。呼び出し側はそれをEOF＝切断と読むため、
            // **線のnoiseが偽の切断になる。**`VMIN = 0`も同じく`Ok(0)`を生む。
            settings.set_raw();
            settings.set_baud_rate(baud)?;

            // `CLOCAL`を立てて、DCDの状態でhangup扱いにされないようにする。
            // `cfmakeraw`はこのbitを触らない。3線のUSB-TTL adapterやPiの2線UARTでは
            // DCDが配線されておらず、立てないと**生きているportで`Ok(0)`が出うる。**
            //
            // `serial2`側にsetterが無いためtermiosを直接触るが、これはfieldへの代入で
            // あり`unsafe`を要さない（workspaceは`unsafe_code = "forbid"`である）。
            //
            // **VM上では確認できない。**driverが`CLOCAL`を受け付けなければ、
            // `serial2`の読み戻し検証がopenを失敗させる。実機では確かめていない。
            #[cfg(unix)]
            {
                settings.as_termios_mut().c_cflag |= libc::CLOCAL;
            }

            Ok(settings)
        };
        // `serial2::SerialPort::open`が中で行う手順（今の設定を読み、変え、書く）と同じである。
        let settings = configure(port.get_configuration()?)?;
        port.set_configuration(&settings)?;

        // unixでは、この2つはuserspaceのfieldへ代入するだけでioctlを伴わない。
        port.set_read_timeout(read_timeout)?;
        port.set_write_timeout(write_timeout)?;

        Ok(Self { port })
    }

    /// `error`が、別の実行体がportのlockを持っていたための[`Self::open`]の失敗かを返す。
    ///
    /// OSが返す`EBUSY`も[`io::ErrorKind::ResourceBusy`]になるため、kindでは区別できない。
    #[must_use]
    pub fn is_port_locked(error: &io::Error) -> bool {
        error
            .get_ref()
            .is_some_and(|inner| inner.is::<PortLocked>())
    }

    /// 開いた[`serial2::SerialPort`]をそのまま包む。
    ///
    /// **testからしか使わない。**`SerialPort::pair`が返す擬似端末を、openの経路を
    /// 通さずに載せるためにある。公開すると「利用者のいない公開API」になるため
    /// crate内にも出さない。
    #[cfg(all(unix, test))]
    fn from_port(port: serial2::SerialPort) -> Self {
        Self { port }
    }
}

impl fmt::Debug for SerialDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // file descriptorも設定も出さない。呼び出し側のlogへ載る型であり、
        // 出して意味があるのは「実deviceである」ことだけである。
        f.debug_struct("SerialDevice").finish_non_exhaustive()
    }
}

impl Transport for SerialDevice {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        // 空bufferを渡すと`read(2)`が`Ok(0)`を返し、呼び出し側がEOFと読む。
        // **`debug_assert!`にしない。**release buildで消えるため、
        // 「releaseのときだけ偽の切断になる」という最悪の形になる。
        // `Transport`は公開traitであり、`Session`以外の呼び出し側も通る。
        if buf.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "空のbufferを渡すとOk(0)がEOFと区別できない",
            ));
        }
        self.port
            .read(buf)
            .map_err(|error| normalize_read_idle(normalize_disconnect(error)))
    }

    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.port.write(buf).map_err(normalize_disconnect)
    }

    fn flush(&mut self) -> io::Result<()> {
        // `serial2`の`flush`は`tcdrain`であり、byteが物理的に出るまで待つ。
        // `set_raw`がRTS/CTSとXON/XOFFの両方を切っているため、待ち時間は
        // 行長の上限（`deskcat_core::protocol::limits::MAX_LINE_BYTES`）÷ baudで抑えられる。
        // **値をここへ複製しない。**同定数は`PROTO-TBD-002`待ちのCandidateであり、
        // 書き写すと片方だけが古くなる。
        // **flow controlを有効にすると、この上限が無くなる。**
        self.port.flush().map_err(normalize_disconnect)
    }
}

/// 切断を表すerrnoを、[`IoDisposition`](crate::serial::IoDisposition)が切断と読める
/// `ErrorKind`へ移す。
///
/// 元のerrorは包んで残す（[`std::io::Error::get_ref`]で辿れる）。ただし包んだ側の
/// [`std::io::Error::raw_os_error`]は`None`になる。log行には元の`Display`が出る。
fn normalize_disconnect(error: io::Error) -> io::Error {
    #[cfg(unix)]
    if matches!(
        error.raw_os_error(),
        Some(libc::EIO | libc::ENXIO | libc::ENODEV)
    ) {
        return io::Error::new(io::ErrorKind::BrokenPipe, error);
    }
    error
}

/// 読みのpoll満了（`TimedOut`）を、契約どおりの`WouldBlock`へ移す。
///
/// **読みにだけ掛ける。**理由は[module doc](self)の正規化2にある。
fn normalize_read_idle(error: io::Error) -> io::Error {
    if error.kind() == io::ErrorKind::TimedOut {
        return io::Error::new(io::ErrorKind::WouldBlock, error);
    }
    error
}

#[cfg(all(unix, test))]
mod tests {
    use std::io;
    use std::time::Duration;

    use deskcat_core::protocol::{Envelope, Frame, Message, Outcome, encode_line, limits};
    use serial2::SerialPort;

    use super::SerialDevice;
    use crate::serial::config::SerialConfig;
    use crate::serial::session::{ConnectionState, Pump, Session};
    use crate::serial::transport::Transport;

    /// 擬似端末（`/dev/ptmx`）の対を開き、こちら側にtimeoutを設定して返す。
    ///
    /// **`SerialDevice::open`は通さない。**openこそがhardware無しに検証できない部分で
    /// あり、通したことにしない。`SerialPort::pair`は`set_raw`を掛けるだけでbaudを
    /// 触らないため、`serial2`の設定読み戻し検証に掛からない。**ここで再設定しない**
    /// ことが、その回避策そのものである。`set_read_timeout`はunixでは
    /// userspaceのfieldへ代入するだけでioctlを伴わない。
    fn pty_pair() -> (SerialDevice, SerialPort) {
        let (mut near, far) = SerialPort::pair().expect("擬似端末の対を開ける");
        near.set_read_timeout(Duration::from_millis(50))
            .expect("timeoutの設定はioctlを伴わない");
        near.set_write_timeout(Duration::from_millis(200))
            .expect("timeoutの設定はioctlを伴わない");
        (SerialDevice::from_port(near), far)
    }

    /// このsessionのsid。
    const SID: u32 = 90_312;

    fn session() -> Session {
        // device名は台本の中だけの値である。この対は擬似端末であり、
        // ここに書いた名前でopenするわけではない。
        let config = SerialConfig::new("/dev/simulated", 115_200).expect("設定は妥当である");
        let mut session = Session::new(config, SID);
        session.note_connected();
        session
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

    /// 実のfile descriptor越しに行が復元される。
    ///
    /// fakeではなく擬似端末を通すため、termiosの設定、kernelのbuffer、
    /// 実際の`read(2)`が経路に入る。
    #[test]
    fn a_line_written_to_a_real_fd_is_reassembled() {
        let (mut device, far) = pty_pair();
        let mut session = session();
        let line = ping_line(7);

        far.write_all(line.as_bytes()).expect("対の片側へ書ける");
        far.flush().expect("flushできる");

        let mut frames = Vec::new();
        // 1回のreadで全部届くとは限らない。届くまで回すが、上限を置く。
        for _ in 0..line.len() {
            let _ = session.pump_read(&mut device, |outcome| {
                if let Outcome::Frame(frame) = outcome {
                    frames.push(frame);
                }
            });
            if !frames.is_empty() {
                break;
            }
        }

        assert_eq!(frames.len(), 1, "実fd越しでも1件だけ復元される");
        assert_eq!(frames[0].envelope.identity(), (41_207, 7));
        assert_eq!(session.state(), ConnectionState::Connected);
    }

    /// 送った行が、そのまま実のfile descriptorの向こう側へ出る。
    #[test]
    fn a_queued_message_reaches_the_other_end_of_a_real_fd() {
        let (mut device, far) = pty_pair();
        let mut session = session();

        // sessionが実際に採番するのは`id = 1`である（このsessionの最初の送出）。
        let expected = encode_line(&Frame::new(
            Envelope {
                v: limits::PROTOCOL_VERSION,
                sid: SID,
                id: 1,
                ts_ms: 100,
            },
            Message::Ping,
        ))
        .expect("encodeできる");

        assert_eq!(session.send(Message::Ping, 100).expect("queueへ入る"), 1);

        // read側と同じく上限を置く。`pump_write`はretryableなerrorでも`Pump::Idle`を
        // 返すため、**上限が無いとqueueが減らないまま回り続け、診断の無いhangになる。**
        //
        // 進捗のある周は最大でも行長分（1周1 byteでも行を書き切る）である。
        // **ただし進捗の無い周もある**（flushの再試行、retryableなerror）ため、
        // その分を予備として足す。実測では1周で終わる。
        let mut rounds = 0;
        while session.pending_out() > 0 {
            rounds += 1;
            assert!(
                rounds <= expected.len() + 16,
                "書き出しが進まないまま回り続けている"
            );
            match session.pump_write(&mut device) {
                Pump::Progress(_) | Pump::Idle => {}
                other => panic!("書き出しが進まない: {other:?}"),
            }
        }

        // 1回のreadで全部届くとは限らない。出したbyte数だけ集める。
        let mut received = Vec::new();
        let mut chunk = [0_u8; 256];
        while (received.len() as u64) < session.counters().bytes_out {
            let read = far.read(&mut chunk).expect("対の片側から読める");
            assert!(read > 0, "書き出したbyteが届く");
            received.extend_from_slice(&chunk[..read]);
        }

        assert_eq!(
            String::from_utf8(received).expect("行はUTF-8である"),
            expected,
            "encodeした行がそのまま実fdへ出る"
        );
        assert_eq!(session.counters().bytes_out, expected.len() as u64);
    }

    /// **この test が正規化1の回帰guardである。**
    ///
    /// 対の片側を落とすと、Linuxのtty層は`EIO`を返す。standard libraryはこれに
    /// 対応する`ErrorKind`を持たないため、正規化しなければ
    /// [`crate::serial::IoDisposition::classify`]の既定に従って`Fatal`になり、
    /// **切断が再接続の経路へ入らない。**
    ///
    /// errnoではなく[`Pump`]で判定する。BSDはこの場面で`Ok(0)`を返すため、
    /// errnoで書くと移植性を失う。どちらでも「切断として観測できる」ことが要件である。
    #[test]
    fn dropping_the_peer_is_observed_as_a_disconnect_not_a_fatal_error() {
        let (mut device, far) = pty_pair();
        let mut session = session();

        drop(far);

        // 残留dataは無い（切る前に書いていない）ので、最初のreadで切断が出る。
        let pump = session.pump_read(&mut device, |_| {});

        assert_eq!(
            pump,
            Pump::Disconnected,
            "EIOを正規化しないとFatalになり、再接続しない"
        );
        assert_eq!(session.state(), ConnectionState::Disconnected);
        assert_eq!(session.counters().disconnects, 1);
    }

    /// **この test が正規化2の回帰guardである。**
    ///
    /// dataが来ないだけの状態は「異常」ではない。正規化しなければ`serial2`の
    /// poll満了が`TimedOut`のまま通り、[`Pump::TimedOut`]と
    /// `counters.timeouts`がidleのあいだ増え続ける。
    #[test]
    fn an_idle_port_is_idle_not_timed_out() {
        let (mut device, _far) = pty_pair();
        let mut session = session();

        for _ in 0..3 {
            assert_eq!(
                session.pump_read(&mut device, |_| {}),
                Pump::Idle,
                "dataが無いだけの状態はIdleである"
            );
        }

        assert_eq!(
            session.counters().timeouts,
            0,
            "idleをtimeoutとして数えない"
        );
        assert_eq!(session.counters().retries, 3);
        assert_eq!(session.state(), ConnectionState::Connected);
    }

    /// 空bufferは、**buildの種類によらず**errorで弾く。
    ///
    /// `debug_assert!`だとrelease buildで消え、`Ok(0)`＝EOFとして返ってしまう。
    /// 「releaseのときだけ偽の切断になる」形を避けるため、このtestにgateを付けない。
    #[test]
    fn reading_into_an_empty_buffer_is_rejected_in_every_build() {
        let (mut device, _far) = pty_pair();
        let error = device.read(&mut []).expect_err("空bufferは弾く");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        // 切断とも再試行とも読ませない。設定の誤りである。
        assert_eq!(
            crate::serial::IoDisposition::classify(&error),
            crate::serial::IoDisposition::Fatal
        );
    }
}

#[cfg(all(unix, test))]
mod normalization_tests {
    use std::io;

    use super::{normalize_disconnect, normalize_read_idle};

    /// 切断を表すerrnoは、`classify`が切断と読めるkindへ移る。
    #[test]
    fn disconnect_errnos_become_broken_pipe() {
        for errno in [libc::EIO, libc::ENXIO, libc::ENODEV] {
            let normalized = normalize_disconnect(io::Error::from_raw_os_error(errno));
            assert_eq!(
                normalized.kind(),
                io::ErrorKind::BrokenPipe,
                "errno {errno} は切断として扱う"
            );
            assert_eq!(
                crate::serial::IoDisposition::classify(&normalized),
                crate::serial::IoDisposition::Disconnected
            );
        }
    }

    /// **再接続で直らないerrnoは移さない。**
    ///
    /// `EBADF`はこちらのfd管理の誤り、`ENOTTY`はtty以外のpathを設定した誤りである。
    /// 切断として扱うと、直らない状態のまま上限まで再接続を繰り返す。
    #[test]
    fn errnos_that_reconnecting_cannot_fix_are_left_alone() {
        for errno in [libc::EBADF, libc::ENOTTY] {
            let normalized = normalize_disconnect(io::Error::from_raw_os_error(errno));
            assert_eq!(
                crate::serial::IoDisposition::classify(&normalized),
                crate::serial::IoDisposition::Fatal,
                "errno {errno} は再接続では直らない"
            );
        }
    }

    /// 元のerrorは包んで残る。log行に出るのは元の`Display`である。
    #[test]
    fn the_original_error_is_wrapped_not_discarded() {
        let normalized = normalize_disconnect(io::Error::from_raw_os_error(libc::EIO));

        assert!(normalized.get_ref().is_some(), "元のerrorはget_refで辿れる");
        assert_eq!(
            normalized.raw_os_error(),
            None,
            "包んだ側はraw_os_errorを持たない。この点は呼び出し側の前提になる"
        );
        assert!(
            normalized.to_string().contains("os error 5"),
            "log行には元のDisplayが出る"
        );
    }

    /// 読みのpoll満了は「dataが無い」であり、契約どおり`WouldBlock`で表す。
    #[test]
    fn a_read_timeout_becomes_would_block() {
        let normalized = normalize_read_idle(io::Error::from(io::ErrorKind::TimedOut));

        assert_eq!(normalized.kind(), io::ErrorKind::WouldBlock);
        assert_eq!(
            crate::serial::IoDisposition::classify(&normalized),
            crate::serial::IoDisposition::Retry
        );
    }

    /// 読み以外のkindは触らない。
    #[test]
    fn other_kinds_pass_through_the_idle_normalization() {
        for kind in [
            io::ErrorKind::BrokenPipe,
            io::ErrorKind::PermissionDenied,
            io::ErrorKind::Interrupted,
        ] {
            let normalized = normalize_read_idle(io::Error::from(kind));
            assert_eq!(normalized.kind(), kind);
        }
    }
}

#[cfg(all(unix, test))]
mod port_lock_tests {
    use std::fs;
    use std::io;
    use std::path::PathBuf;

    use super::{SerialDevice, lock_port};

    /// testごとに作る一時file。dropで消す（testが落ちても残らない）。
    struct TempFile(PathBuf);

    impl Drop for TempFile {
        fn drop(&mut self) {
            fs::remove_file(&self.0).ok();
        }
    }

    /// testごとに別の一時fileを新しく作る。lockはpathの指すinodeに掛かるため、
    /// regular fileでもttyと同じに確かめられる。既にあるfileやsymlinkは使わない（`create_new`）。
    fn temp_file(name: &str) -> TempFile {
        let path =
            std::env::temp_dir().join(format!("deskcatd-port-lock-{name}-{}", std::process::id()));
        fs::File::options()
            .write(true)
            .create_new(true)
            .open(&path)
            .expect("一時fileを新しく作れる");
        TempFile(path)
    }

    /// 同じportを2つ目の実行体が開こうとすると、lockが取れずにopenが失敗する。
    #[test]
    fn a_second_lock_on_the_same_port_is_refused() {
        let temp = temp_file("second");
        let first = lock_port(&temp.0).expect("1つ目は取れる");
        let second = lock_port(&temp.0).expect_err("2つ目は取れない");

        assert!(SerialDevice::is_port_locked(&second));
        drop(first);
    }

    /// 1つ目の実行体がportを手放せば、次の実行体は開ける。
    #[test]
    fn the_lock_is_released_when_the_holder_is_dropped() {
        let temp = temp_file("release");
        let first = lock_port(&temp.0).expect("1つ目は取れる");
        drop(first);

        let again = lock_port(&temp.0).expect("手放した後は取れる");
        drop(again);
    }

    /// 無いpathは、lockの失敗ではなくopenの失敗として返す。
    #[test]
    fn a_missing_port_is_an_open_error_not_a_busy_port() {
        let path =
            std::env::temp_dir().join(format!("deskcatd-port-lock-missing-{}", std::process::id()));
        let error = lock_port(&path).expect_err("無いpathは開けない");

        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(!SerialDevice::is_port_locked(&error));
    }

    /// OSが返す`EBUSY`は、lockの失敗と読まない（再試行してよい一時的な失敗である）。
    #[test]
    fn an_os_busy_error_is_not_a_lock_failure() {
        let error = io::Error::from_raw_os_error(libc::EBUSY);

        assert_eq!(error.kind(), io::ErrorKind::ResourceBusy);
        assert!(!SerialDevice::is_port_locked(&error));
    }
}
