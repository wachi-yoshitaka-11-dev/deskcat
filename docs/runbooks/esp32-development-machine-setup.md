# ESP32開発端末Setup

> 適用範囲: ESP32 Build profileとESP32 Flash / HIL profile
> 前提OS: 実機のLinux（[#913](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/913)）。flashは実機Linuxに限る

ESP32 firmware の構成の決定と、開発端末へその build 環境を導入する手順を持つ。端末の役割と導入の承認は [Machine Profiles](../toolchains/machine-profiles.md) に従う。確かめた範囲は [検証済みコマンド](../toolchains/verified-commands.md#esp32-firmware) が持つ。周辺回路、servo、Protocol、電源品質は含まない。

## 構成

ESP32 firmware は、`std` を使える ESP-IDF ベースの Rust 構成にする。classic ESP32 は Xtensa なので、`espup` が導入する Espressif Rust toolchain を使う。target は `xtensa-esp32-espidf` である。

- module：ESP-WROOM-32D（識別は [hardware-bom.md](../hardware/hardware-bom.md) の MCU-01）。中核は `ESP32-D0WD`、Xtensa dual-core 32-bit LX6。PSRAM を内蔵する variant は無い（[ESP32-WROOM-32D & ESP32-WROOM-32U Datasheet v2.7](https://documentation.espressif.com/esp32-wroom-32d_esp32-wroom-32u_datasheet_en.pdf)）
- target の出典：[esp-idf-template `08115a06` の `pre-script.rhai`](https://github.com/esp-rs/esp-idf-template/blob/08115a069d167a5ee37363e84f168a565f17bbca/cargo/pre-script.rhai)（MCU `esp32`、gcc target `xtensa-esp32-elf`）。`firmware/esp32` もこの template から生成した
- 使っている版は、`firmware/esp32/` の `rust-toolchain.toml`（Rust の版付きの `channel`）、`.cargo/config.toml` の `[env]`（ESP-IDF。`force = true`）、`Cargo.lock`（依存。`--locked`）が持つ

## 1. Host事前要件

ESP-IDF Programming Guide が対象 distribution に指定する package を導入する。

Ubuntu 22.04 では、[ESP-IDF v5.5.3 の公式手順](https://docs.espressif.com/projects/esp-idf/en/v5.5.3/esp32/get-started/linux-macos-setup.html)（2026-08-06 取得）が列挙する次の package で検証した。

```bash
sudo apt-get install git wget flex bison gperf python3 python3-pip python3-venv \
  cmake ninja-build ccache libffi-dev libssl-dev dfu-util libusb-1.0-0 \
  pkg-config
```

- `pkg-config` は ESP-IDF の公式一覧に無い。3 節の `cargo install` に要る。
- `python3-venv` は必須である（`esp-idf-sys` が build 中に使う）。CMake は 3.16 以上が要る。
- Flash profile では、`espflash` に要る `libudev` の development package と USB permission も確認する。

## 2. Rust host環境

[rustup.rs](https://rustup.rs/) の公式 installer を使う。第三者配布の Rust package と混在させない。

`rustfmt` と Clippy は installer の既定 profile に含まれる。

## 3. Rust on ESP tool

次の版を導入する。

```bash
cargo install cargo-generate --version 0.23.14 --locked
cargo install ldproxy --version 0.3.5 --locked
cargo install espup --version 0.17.1 --locked
```

更新するときは、build が成立した版へ書き換える。

Flash / HIL profile の端末だけ追加する。

```bash
cargo install espflash --version 4.5.0 --locked
```

## 4. Espressif Rust toolchain

```bash
espup install --toolchain-version 1.95.0.0 --targets esp32 --name esp-1.95.0.0
```

`firmware/esp32/rust-toolchain.toml` の `channel` が、この版付きの名前を要求する。`--name` を省くと名前が食い違い、build は compile 前に止まる。

**版を上げるときは、`--toolchain-version`、`--name`、`channel` の3か所を同時に変える。**`--toolchain-version` だけを変えると、名前は一致したまま中身が入れ替わり、build は止まらない。

新しい terminal ごとに、`espup install` が作る export file を読み込む。読み込まずに build すると失敗する。

```bash
. "$HOME/export-esp.sh"
```

`IDF_PATH` が設定されていると、選んだ ESP-IDF の版を上書きする。`export-esp.sh` は unset しない。扱いは [firmware/esp32/README.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/firmware/esp32/README.md#build) の Build の節が持つ。

## 5〜6. 生成と生成物のreview

生成し直すときの手順、入力の値、生成物の review は [固定した版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/runbooks/esp32-development-machine-setup.md#5-review済みtemplateから生成) にある。

## 7. Build-only検証

[検証済みコマンド](../toolchains/verified-commands.md#esp32-firmware) のとおりに実行する。初回は ESP-IDF 本体を取得するため長い。この段階では flash しない。

## 8. 証拠

[Version Record Template](../toolchains/README.md#version-record-template) を使って記録する。

## 9. Flashへの移行

**次の前提を満たすまで実行しない。**

- 実機 Linux 端末である。VM と container 上での flash は [#913](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/913) により対象外である
- exact board と USB-UART を確認済み
- unknown output を駆動しない firmware
- servo 電源を切り離している
- 対象 port を確認した
- 人間が監視している
- rollback または再flash 手順がある

## chip 識別の満たし方

chip は module の金属シールドの内側にあり、刻印は非破壊では読めない。そこで、実機へつないだときに `esptool` が報告する chip 名で確かめる。

| 項目 | 内容 |
|---|---|
| command | `"$IDFPY" "$ESPTOOL" --port <port> chip_id`（`IDFPY` と `ESPTOOL` は `firmware/esp32/.embuild/espressif/python_env/idf5.5_py3.12_env/bin/` の `python` と `esptool.py`。pin した ESP-IDF v5.5.3 の tool に含まれる `esptool` 4.12.0。[2026-08-20 の記録](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records/2026-08-20-esp32-flash-boot-native.md) で実行した） |
| 期待値 | `ESP32-D0WD` または `ESP32-D0WD-V3`（major revision 3 の個体には `-V3` が付く）。照合するのは chip 名だけで、revision の書式は照合しない |
| 結果 | `ESP32-D0WD` を報告した（同じ記録） |
| `espflash` では満たせない | `espflash` が出すのは family 名 `esp32` だけである |
| 担保しないこと | efuse の値は package／variant を示すもので、刻印ではない。`esptool` の対応表の正しさは検証していない |
