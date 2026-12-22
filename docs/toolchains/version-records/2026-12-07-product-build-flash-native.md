# Version Record: #903 作業リスト9 製品 build の書き込みと起動（実機 Linux x86_64）

> 判定: `Partial`。製品 build（feature なし）の検査・build・書き込み・起動は成功。未達：CI での再現、firmware の unit test、別の端末での再現、USB の抜き差しでの起動の再現。

要点だけを持つ。全文は [消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/toolchains/version-records/2026-12-07-product-build-flash-native.md) にある。

```text
Date: 2026-12-07
Machine profile: ESP32 Build と ESP32 Flash / HIL（同じ端末。host の crate の検証を含む）
Repository commit: develop b46399fa0b24a640c1a07e205d2d22c39b8f2eb3
Working tree clean: 検査と書き込んだ ELF の build は yes。main.rs のコメント2か所を直した後の ESP32 の検査は no
OS: Ubuntu 24.04.4 LTS、x86_64 / 64 bit、native
Rust（host）: stable 1.97.1（8bab26f4f 2026-07-14）、cargo 1.97.1、x86_64-unknown-linux-gnu
Rust（ESP）: esp-1.95.0.0 / rustc 1.95.0-nightly（95e5bda86 2026-04-15）、cargo 1.95.0-nightly、
  rustfmt 1.9.0-nightly、clippy 0.1.95、xtensa-esp32-espidf
Linker: ldproxy 使用、版はこの記録では独立確認していない
Physical board: MCU-01（ESP32-DevKitC V4）。書き込み時の表示は esp32 revision v1.0。
  module の刻印と board の revision は、この記録では確認していない
espflash: 4.5.0
ESP-IDF: v5.5.3（firmware/esp32/.cargo/config.toml の ESP_IDF_VERSION）、tools は workspace
Commands: verified-commands.md の「host workspace」「ESP32 firmware」「flash と serial monitor」（debug build）。
  host の clippy は警告1件
範囲: この端末・この SDK・この tree の build と、この1台の board の書き込みと起動に限る
```
