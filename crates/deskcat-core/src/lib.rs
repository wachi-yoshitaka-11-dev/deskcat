//! firmware（`firmware/esp32`）とhost（`apps/deskcatd`）が共有する、busを知らない純粋なlogic。
//!
//! I2C・SPI・LCD・ESP-IDFには依存しない。レジスタへ書く値の列、読んだbyteの読み方、判定、表情の図形だけを持ち、
//! hostでtestできる。busを動かすのはfirmwareである。
//!
//! - [`protocol`]：ESP32–Raspberry Pi wire protocolの型、検証、受信器
//! - [`sensor`]：センサーごとの設定・復号・判定（`ACCEL-01`のtapと揺れ・連続測定、`TOUCH-01`、`ENV-01`）
//! - [`face`]：`set_expression`の表情の図形と受理の判定、独り言の文字の帯
//! - [`safety`]：servoのhard limitとtrajectory limiting、通信断の検知、motionの振り分け（値は呼び出し側から受け取る）
//! - [`divider_check`]：5 Vを読む分圧が板に入っているかの、起動時の読みからの判定
//! - [`line_wait`]：Piの送信線がHighで落ち着いたかの判定（ESP32が送り始める前に見る）
//! - [`select_lines`]：LCDとタッチの`CS`とLCDの`RESET`の、Highの強さを切り替える順番
//! - [`servo_angle`]：首のservoの角度規約（度と制御pulse幅の対応。安全制限でもcalibrationでもない）
//!
//! **`no_std`の範囲：**このcrateは`std`を使わない（testだけが使う）。[`protocol`]と[`safety`]は`alloc`を使う
//! （`String`、`Box`、`Vec`、`VecDeque`、`BTreeMap`）。依存の`serde`と`serde_json`も`alloc`だけで使う。

#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod divider_check;
pub mod face;
pub mod line_wait;
pub mod protocol;
pub mod safety;
pub mod select_lines;
pub mod sensor;
pub mod servo_angle;
