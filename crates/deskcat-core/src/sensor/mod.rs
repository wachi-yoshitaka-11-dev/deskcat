//! センサーごとの設定・復号・判定。busは知らない（I2C・SPIを動かすのは`firmware/esp32`）。

pub mod accel;
pub mod env;
pub mod tap;
pub mod touch;
