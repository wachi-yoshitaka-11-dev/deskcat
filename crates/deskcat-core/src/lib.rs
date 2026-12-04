//! firmware（`firmware/esp32`）とhost（`apps/deskcatd`）が共有する、busを知らない純粋なlogic（#903）。
//!
//! I2C・SPI・LCD・ESP-IDFには依存しない。レジスタへ書く値の列、読んだbyteの読み方、判定、表情の図形だけを持ち、
//! hostでtestできる。busを動かすのはfirmwareである。
//!
//! - [`sensor`]：センサーごとの設定・復号・判定（`ACCEL-01`のtapと揺れ・連続測定、`TOUCH-01`、`ENV-01`）
//! - [`face`]：`set_expression`の表情の図形と受理の判定、独り言の文字の帯
//!
//! **`no_std`の範囲：**このcrateは`std`を使わない（testだけが使う）。ただし[`face`]が`deskcat-protocol`の型を使い、
//! protocolは`std`を使うため、依存を通して`std`を引く。protocolをこのcrateへ移すと解ける（#903の作業リスト3）。

#![cfg_attr(not(test), no_std)]

pub mod face;
pub mod sensor;
