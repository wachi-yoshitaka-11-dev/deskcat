//! Firmware の設定値。
//!
//! 周期などの調整可能な値をここへ集める。**呼び出し側へ数値を直接書かない。**
//! 散在させると、根拠を確認する場所と変更する場所が分かれる。

/// Board-configuration ID。
///
/// `crates/deskcat-core/tests/fixtures/` の protocol の fixture が `"esp32"` を使っており、それへ揃える。
/// 値の意味は同 crate の `Boot` message の `board` field である。
pub const BOARD: &str = "esp32";

/// Heartbeat の周期（milliseconds）。
///
/// **暫定値である。**仕様の「`ping`」が決めた `ping`（Pi→ESP32）の間隔とは別のもので、
/// この値に一次資料の根拠は無い。
/// 用途が決まった時点で置き換える。
///
/// この定数が heartbeat の rate limit そのものである。**長期の出力 rate は
/// `1 / この周期` を超えない。**保証の正確な範囲（slot ごとに 1 回 ＝ burst 1。
/// 連続する 2 回の間隔が必ずこの周期以上、とまでは保証しない）は
/// `main.rs` の `next_deadline` の doc comment にある。**ここへ再掲しない。**
pub const HEARTBEAT_PERIOD_MS: u32 = 1_000;

/// Health snapshot の周期（milliseconds）。
///
/// **暫定値である。**根拠は [`HEARTBEAT_PERIOD_MS`] と同じく無い。
///
/// Heartbeat より粗くしてある。Heartbeat は「task が進んでいる」ことだけを示す
/// 安価な行であり、snapshot は counter を含む重い行である。同じ頻度で出す必要が無い。
pub const HEALTH_SNAPSHOT_PERIOD_MS: u32 = 10_000;

/// I2Cの1 transactionのtimeout（milliseconds）。`crate::accel`・`crate::env`が
/// tick数へ換算して`I2cDriver::write_read`へ渡す。
///
/// **一般値である。一次資料に基づく値ではない。**安全要件の5項目には効かない
/// （[Hardware Safety Policy](../../../docs/governance/hardware-safety-policy.md)の`値の決め方`）。
///
/// 「正常なら確実に終わっている時間」として決めた。100 kHzで1 byteのregisterを読むのは約0.36 ms（計算）、
/// timeoutの分解能はFreeRTOSの1 tick＝10 ms（ESP-IDF v5.5.3の`CONFIG_FREERTOS_HZ`の既定値100）で、この値は10 tickである。
/// 戻るまでの時間がこの値より長くなる分と、`Config`の`timeout`を設定しない理由は、`main.rs`の`run_i2c_bringup`のdocが持つ。
pub const I2C_TRANSACTION_TIMEOUT_MS: u64 = 100;

/// `DISP-01`のbring-upで、単色fillの各色と向きのpatternを表示したまま保つ時間（milliseconds）。
///
/// 人が写真を撮るための待ちである。**一般値で、安全要件の5項目には効かない。**backlightの点灯時間は延びるが、流れる電流は変わらない。
/// 5色とpatternの合計でこの値の6倍と、描画の時間と、描画の段ごとの待ち（1段で最大1 tick＝10 ms、約100段）だけ、`run_i2c_bringup`のlogが遅れて出る（計算で、実測ではない）。
#[cfg(feature = "bringup-display-13")]
pub const DISPLAY_HOLD_MS: u32 = 3_000;

/// `SERVO-PWM`（SG90への制御信号）のGPIO番号。出所は
/// [gpio-assignment.md](../../../docs/hardware/gpio-assignment.md)の`信号inventory`。
/// `esp-idf-hal`はpinをtype levelで選ぶためpin選択には使えず、確認用途のみ
/// （呼び出し側との一致を[`crate::servo::Sg90::new`]の`debug_assert_eq!`で確認）。
/// 既定buildでは未到達のため`#[allow(dead_code)]`（本fileの他のservo定数も同じ理由）。
#[allow(dead_code)]
pub const SERVO_PWM_GPIO: u8 = 27;

/// Servo制御PWMの周期（Hz）。一般値であり一次資料の確定値ではない
/// （根拠は[servo-safety-limits.md](../../../docs/hardware/servo-safety-limits.md)の
/// `サーボ識別情報`表`PWM周期／rate`行、`HW-TBD-026`）。
#[allow(dead_code)]
pub const SERVO_PWM_FREQUENCY_HZ: u32 = 50;

/// LEDCへの出力（`set_duty`）と`Limiter`の1 stepを、N tick（制御周期）に1回にするときのN。
/// [#915](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/915) の間引きの決定。
///
/// **回ごとの実行承認の値ではなく、設計の定数である。**ESP32のLEDCは`ledc_set_duty_and_update`が
/// 前の更新の効くまで（約40.1〜40.2 ms。2回目のPWMの周期の頭）critical sectionの中でbusy-waitする
/// （ESP-IDF v5.5.3 `ledc.c:1596-1611`）。呼ぶ間隔が約40.2 ms以上ならこの待ちがほぼ起きない。
/// 制御周期20 msなら2では足りない周がありうるので、3から始める
/// （`SERVO_OUTPUT_DECIMATION_TICKS × 制御周期 ≥ PWMの周期 × 2`は[`decimation_meets_pwm_floor`]が
/// compile時に検査する。**これは必要条件であり、十分条件ではない**）。
/// **2へ変えるときはcodeの変更（Pull Request）で行い、`servo_calib_18_phase_trace`の出力したtickの時間で判断する。**
#[allow(dead_code)]
pub const SERVO_OUTPUT_DECIMATION_TICKS: u32 = 3;

/// 新しいdutyを書いてから、次の`set_duty`が待たされなくなるまでの時間（ms）。PWMの周期の2つ分に、
/// 周期の端数（分周の丸めで約20.12 msまで伸びる）と時刻のmsの切り捨ての分として2 msを足す。
#[allow(dead_code)]
pub const SERVO_DUTY_SETTLE_MS: u32 = 2 * 1000_u32.div_ceil(SERVO_PWM_FREQUENCY_HZ) + 2;

/// 間引きの間隔（制御周期の数）が、LEDCの更新の遅れの**必要条件**を満たすか。
/// `n × 制御周期(ms) × PWM周波数(Hz) ≥ 2000`、つまり`n × 制御周期 ≥ PWMの周期 × 2`。
///
/// **十分条件ではない。**実際の更新の遅れ（約40.1〜40.2 ms）を超えるかは、PWMの周期がLEDCの
/// timer分周の丸めで決まる（約20.06〜20.12 ms）ことと、「2回目の周期の頭」で落ちる理由がTRMで
/// 未確認なことから、compile時には検査できない。その確認は、出力したtickの時間のlogで行う。
#[allow(dead_code)]
pub const fn decimation_meets_pwm_floor(
    n: u32,
    control_period_ms: u32,
    pwm_frequency_hz: u32,
) -> bool {
    (n as u64) * (control_period_ms as u64) * (pwm_frequency_hz as u64) >= 2_000
}

/// `angle_deg`から制御pulse幅への変換に用いる角度規約（`40`〜`140`度が
/// `deskcat_core::servo_angle`の`PULSE_WIDTH_MIN_US`〜`PULSE_WIDTH_MAX_US`へ線形対応、1度＝10 µs、`90`度が中央）。
/// この個体の機械的可動域（`HW-TBD-010`）ではない。値と、前の規約（`0`〜`180`度）からの直し方は
/// `deskcat_core::servo_angle`が持つ。
#[allow(dead_code)]
pub const SERVO_ANGLE_CONVENTION_MIN_DEG: f32 = deskcat_core::servo_angle::MIN_DEG;
#[allow(dead_code)]
pub const SERVO_ANGLE_CONVENTION_MAX_DEG: f32 = deskcat_core::servo_angle::MAX_DEG;

// `bench-servo-calib-18`（#18の校正build）のbuild定数。仕様は
// [servo-safety-limits.md](../../../docs/hardware/servo-safety-limits.md)の`#18の校正（案）`の
// `校正buildの仕様（案）`節の表（定数の意味、決め方、出所はそこが正本。**ここへ写さない**）。
//
// **どの定数にも値を置かない（`None`）。**「運用上の値」を含め、既定値を置かない。**回ごとの実行承認が
// 決めた値を、その回の版として`Some(..)`で書く**（`承認の状態`の項目6の(c)）。**値が1つでも`None`の間、
// このfeature付きのbuildは、`servo_calib`の定数の評価（`calib_18_required`の`panic!`）で
// compileが止まる。**型検査やhost testのための値を、この形で置かない。
//
// 単位は名前のとおり（`_DEG`は角度規約の度、`_MS`はミリ秒、`_S`は秒、`_DEG_S`は度毎秒、`_DEG_S2`は度毎秒毎秒）。

/// limiterの承認値の位置範囲の下端。hard boundも同じ値にする。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_APPROVED_MIN_DEG: Option<f32> = None;
/// limiterの承認値の位置範囲の上端。hard boundも同じ値にする。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_APPROVED_MAX_DEG: Option<f32> = None;
/// `LimitedServo::new`へ渡す起動時の位置。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_START_DEG: Option<f32> = None;
/// `ServoLimits::new`へ渡すneutral。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_NEUTRAL_DEG: Option<f32> = None;
/// 単一commandの最大変化量（`Cap`の承認値。hard boundも同じ値にする）。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_MAX_STEP_DEG: Option<f32> = None;
/// limiterの速度上限（`Cap`の承認値。hard boundも同じ値にする）。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_MAX_VELOCITY_DEG_S: Option<f32> = None;
/// 「目標へ着いた」と判定する、位置と目標の差。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_REACHED_TOLERANCE_DEG: Option<f32> = None;
/// limiterの加速度上限（`Cap`の承認値。hard boundも同じ値にする）。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_MAX_ACCELERATION_DEG_S2: Option<f32> = None;
/// `ControlPeriod`の公称。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_CONTROL_PERIOD_NOMINAL_MS: Option<u32> = None;
/// `ControlPeriod`の許容幅。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_CONTROL_PERIOD_TOLERANCE_MS: Option<u32> = None;
/// 1 commandの露出の期限（移動時間を含む。制御の周の単位で判定し、厳密な上限ではない）。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_EXPOSURE_MS: Option<u32> = None;
/// 1回の起動で受理するmotion commandの数。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_MAX_COMMANDS: Option<u32> = None;
/// 前のcommandが終わってから、次を受けるまでの最短間隔。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_MIN_COMMAND_INTERVAL_MS: Option<u32> = None;
/// `GO18`から回を打ち切るまでの時間。
#[cfg(feature = "bench-servo-calib-18")]
pub const SERVO_CALIB_18_MAX_SESSION_S: Option<u32> = None;

/// `SERVO_CALIB_18_*`の値を取り出す。**`None`（未設定）のとき、定数の評価が失敗し、compileが止まる。**
/// 失敗の表示は、評価していた定数の名前（`crate::servo_calib`の同名の定数）を指す。
#[cfg(feature = "bench-servo-calib-18")]
pub const fn calib_18_required<T: Copy>(value: Option<T>) -> T {
    match value {
        Some(value) => value,
        None => panic!(
            "SERVO_CALIB_18_*が未設定である。回ごとの実行承認が決めた値を、config.rsへ書いてからbuildする"
        ),
    }
}

/// Pi link（`PI-UART-TX`／`PI-UART-RX`）のbaud（Hz）。
/// 正本は`docs/protocol/esp32-pi-protocol.md`の「Transport」の`Baud`行である。
/// 直列4.7 kΩを入れたままこのbaudで通信できるかは、初回の接続で確かめる
/// （`docs/hardware/gpio-assignment.md`の`信号線をつないでよい条件`4）。
/// Pi linkはUART0のconsoleとは別のUARTであり、console（`CONFIG_ESP_CONSOLE_UART_BAUDRATE`）と揃える必要は無い。
pub const PI_PROTOCOL_UART_BAUDRATE_HZ: u32 = 115_200;

/// Pi link UARTの受信ring buffer容量（byte）。hardware FIFO（`SOC_UART_FIFO_LEN`＝128 byte）より大きくなければ、
/// `uart_driver_install`が`ESP_FAIL`を返す（ESP-IDF v5.5.3の`esp_driver_uart/src/uart.c`）。
///
/// # 容量の根拠
///
/// **理論値ではなく見込みである。**Piの`hello`に続けて別のmessageがすぐ届く場合を想定し、hardware FIFOの4倍にした。
/// 効くのは、1回の`read`から次の`read`までに溜まる量である。`read`は1 byteでも来れば戻る
/// （esp-idf-hal 0.46.2の`UartRxDriver::read`）ので、渡すtimeoutの長さは効かない。
/// `read`を呼ばない間に入るのは、main loopのほかの処理すべてである。`crate::pi_link::PiLink::on_bytes`の処理（応答の書き込みを含む）、
/// UART0へのlog出力、製品buildでは表情の描画とtouch・tap・`ENV-01`の読み出し、`bringup-display-13`付きbuildではLCDの描画の1段とI2Cのbring-upを含む。
///
/// **log出力の所要時間とhealth snapshotの1行の長さは測っておらず、512 byteに収まるかは確かめていない。**実機で確かめる項目である（`crate::console`のmodule doc）。
/// 溢れはUART driverのeventとして数え、`read`の間隔の最大と一緒にhealth snapshotの行へ出す（`main.rs`の`drain_uart_events`。
/// **数えられない場合もある**）。
pub const PI_PROTOCOL_UART_RX_BUFFER_BYTES: usize = 512;

/// Pi link UARTの送信ring buffer容量（byte）。受信側ほど余裕を必要と
/// しない。`UartDriver::write`が呼ぶ`uart_write_bytes`→`uart_tx_all`は
/// `portMAX_DELAY`でblockし、渡した全byteをtx ring bufferへ積み終えるまで
/// 戻らない（wireへ送り終えるまでではない。`crate::boot_session`の`send_boot`の
/// comment参照）ため、tx ring bufferが溢れて送信側がdataを失うことは無い。`uart_driver_install`は`tx_fifo_size`にも
/// `> UART_HW_FIFO_LEN`（または`0`）を要求するため、受信側と同じ値にしておく。
pub const PI_PROTOCOL_UART_TX_BUFFER_BYTES: usize = 512;

/// `main()`のloopで1回の`UartDriver::read`に渡すstack buffer長（byte）。
/// Ring buffer容量（[`PI_PROTOCOL_UART_RX_BUFFER_BYTES`]）より小さくてよい
/// （`read`は複数回に分けて呼ばれ、`crate::pi_link::PiLink`の`LineReceiver`が
/// 受信済みbyteを跨いで行を組み立てる）。stack上に置くため小さく抑えた
/// （ring buffer容量の半分）。**`main()`の他のlocal変数と合わせた合計stack使用量は
/// 測っていない。**task stack sizeを圧迫しないという主張はしない。
pub const PI_PROTOCOL_UART_READ_CHUNK_BYTES: usize = 256;

/// Pi link UARTのevent queueの長さ（件）。受信の異常（ring bufferの満杯、FIFOの溢れ）を
/// 数えるために使う（`main.rs`の`drain_uart_events`）。**導出した値ではない。**
pub const PI_PROTOCOL_UART_EVENT_QUEUE_LEN: usize = 32;

/// `LED-COMM`（白）の
/// GPIO番号。出所は[gpio-assignment.md](../../../docs/hardware/gpio-assignment.md)の`信号inventory`。
/// `SERVO_PWM_GPIO`と同じく確認用途のみ（[`crate::led::Leds::new`]の`debug_assert_eq!`。debug buildだけ）。
#[cfg(any(feature = "bringup-led-514", deskcat_product_led))]
pub const LED_COMM_GPIO: u8 = 2;

/// `LED-REACT`（赤）のGPIO番号。出所と用途は[`LED_COMM_GPIO`]と同じ。
#[cfg(any(feature = "bringup-led-514", deskcat_product_led))]
pub const LED_REACT_GPIO: u8 = 5;

/// `LED-COMM`の点滅周期（milliseconds）。半分ずつ点灯と消灯にする。
///
/// **一般値である。**値は[led-514-demo.md](../../../docs/hardware/led-514-demo.md)の
/// `役割と表示`が選んだ1秒周期であり、一次資料に基づかない。表示の周期は流れる電流を変えず、
/// 外した場合の帰結は見え方が変わるだけなので、
/// [Hardware Safety Policy](../../../docs/governance/hardware-safety-policy.md)の安全要件5項目の
/// いずれにも効かない（**どの値が5項目に効くかの判定は同policyが正本であり、ここへ再掲しない**）。
/// **2以上の偶数**であること（[`crate::led`]の割り算の前提。`led.rs`のconst assertが検査する）。
#[cfg(any(feature = "bringup-led-514", deskcat_product_led))]
pub const LED_BLINK_PERIOD_MS: u32 = 1_000;

/// 起動時の点灯試験で、赤だけ・白だけ・両方の各区間を保つ時間（milliseconds）。
///
/// 人間が極性と明るさを見て、点灯中の電流制限抵抗`R`の両端電圧をテスターで読むための待ちである
/// （[led-514-demo.md](../../../docs/hardware/led-514-demo.md)の`段階的な確認`）。
/// **一般値である。**外した場合の帰結は「試験をやり直す」に留まり、安全要件5項目に効かない。
/// 3区間の合計（この値の3倍）だけ、白の点滅が始まるのが遅れる。
/// 0にしない（`led.rs`のconst assertが検査する）。点灯試験を行うのは`bringup-led-514`付きbuildだけである
/// （製品buildはこの値を使わない）。
#[cfg(any(feature = "bringup-led-514", deskcat_product_led))]
pub const LED_LAMP_TEST_HOLD_MS: u32 = 10_000;

/// `happy`の受理で`LED-REACT`（赤）を点ける時間（milliseconds）。
///
/// **一般値である。**値は[led-514-demo.md](../../../docs/hardware/led-514-demo.md)の`役割と表示`が選んだ
/// 1秒である。安全要件5項目に効かない理由は[`LED_BLINK_PERIOD_MS`]と同じである。
#[cfg(any(feature = "bringup-led-514", deskcat_product_led))]
pub const LED_REACT_PULSE_MS: u32 = 1_000;
