# ESP32 Rust Toolchain

> 状態：下の構成に決めた。確かめた範囲は [検証済みコマンド](verified-commands.md#esp32-firmware) が持つ。周辺回路、servo、Protocol、電源品質は含まない。

## 結論

ESP32 firmware は、`std` を使える ESP-IDF ベースの Rust 構成にする。classic ESP32 は Xtensa なので、`espup` が導入する Espressif Rust toolchain を使う。target は `xtensa-esp32-espidf` である。

- module：ESP-WROOM-32D（識別は [hardware-bom.md](../hardware/hardware-bom.md) の MCU-01）。中核は `ESP32-D0WD`、Xtensa dual-core 32-bit LX6。PSRAM を内蔵する variant は無い（[ESP32-WROOM-32D & ESP32-WROOM-32U Datasheet v2.7](https://documentation.espressif.com/esp32-wroom-32d_esp32-wroom-32u_datasheet_en.pdf)）
- target の出典：[esp-idf-template `08115a06` の `pre-script.rhai`](https://github.com/esp-rs/esp-idf-template/blob/08115a069d167a5ee37363e84f168a565f17bbca/cargo/pre-script.rhai)（MCU `esp32`、gcc target `xtensa-esp32-elf`）

## 調査した公式構成

`firmware/esp32` は [esp-idf-template `08115a06`](https://github.com/esp-rs/esp-idf-template/tree/08115a069d167a5ee37363e84f168a565f17bbca) から生成した。
使っている版は、次の file が持つ。

| 入力 | 固定する場所 |
|---|---|
| Rust compiler | `firmware/esp32/rust-toolchain.toml` の版付きの `channel` |
| ESP-IDF | `firmware/esp32/.cargo/config.toml` の `[env]`（`force = true`） |
| 依存 | `firmware/esp32/Cargo.lock`（`--locked`） |

## 生成条件の候補

Advanced options は `true`、ほかは既定のまま。ESP-IDF は v5.5.3。

導入する道具と手順は [ESP32 開発端末セットアップ](../runbooks/esp32-development-machine-setup.md) が持つ。

## chip 識別の満たし方

chip は module の金属シールドの内側にあり、刻印は非破壊では読めない。そこで、実機へつないだときに `esptool` が報告する chip 名で確かめる。

| 項目 | 内容 |
|---|---|
| command | `"$IDFPY" "$ESPTOOL" --port <port> chip_id`（`IDFPY` と `ESPTOOL` は `firmware/esp32/.embuild/espressif/python_env/idf5.5_py3.12_env/bin/` の `python` と `esptool.py`。pin した ESP-IDF v5.5.3 の tool に含まれる `esptool` 4.12.0。[2026-08-20 の記録](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records/2026-08-20-esp32-flash-boot-native.md) で実行した） |
| 期待値 | `ESP32-D0WD` または `ESP32-D0WD-V3`（major revision 3 の個体には `-V3` が付く）。照合するのは chip 名だけで、revision の書式は照合しない |
| 結果 | `ESP32-D0WD` を報告した（同じ記録） |
| `espflash` では満たせない | `espflash` が出すのは family 名 `esp32` だけである |
| 担保しないこと | efuse の値は package／variant を示すもので、刻印ではない。`esptool` の対応表の正しさは検証していない |
