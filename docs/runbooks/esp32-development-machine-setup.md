# ESP32開発端末Setup

> 適用範囲: ESP32 Build profileとESP32 Flash / HIL profile
> 前提OS: 実機のLinux（[#913](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/913)）。flashは実機Linuxに限る

開発端末へ ESP32 の Rust build 環境を導入する。端末の役割と導入の承認は [Machine Profiles](../toolchains/machine-profiles.md) に従う。採用版は [ESP32 Rust Toolchain](../toolchains/esp32-rust-toolchain.md)、記録は [Version Records](../toolchains/version-records/README.md) が持つ。template からの生成の手順と細かい説明は [消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/runbooks/esp32-development-machine-setup.md) にある。

## 1. Host事前要件

### Linux

ESP-IDF Programming Guide が対象 distribution に指定する package を導入する。package 名は distribution ごとに公式手順を使う。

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

## 5. Review済みtemplateから生成

`firmware/esp32` は生成済みである。生成し直すときの commit と値は [ESP32 Rust Toolchain](../toolchains/esp32-rust-toolchain.md#生成条件の候補) が持つ。

## 6. 生成物のreview

- template 由来の `.gitignore` が `/Cargo.lock` を除外していたら、その行を外す（application の `Cargo.lock` は追跡する）。
- `Cargo.toml` の `authors` を消す。`cargo generate` が git 設定の氏名とメールを埋め込むためである。
- 新しい依存は [AGENTS.md](../../AGENTS.md#変更規則) の「変更規則」に従って確認する。

## 7. Build-only検証

[検証済みコマンド](../toolchains/verified-commands.md#esp32-firmware) のとおりに実行する。初回は ESP-IDF 本体を取得するため長い。この段階では flash しない。

## 8. 証拠

[Version Record Template](../toolchains/version-record-template.md) を使って記録する。

## 9. Flashへの移行

**次の前提を満たすまで実行しない。**

- 実機 Linux 端末である。VM と container 上での flash は [#913](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/913) により対象外である
- exact board と USB-UART を確認済み
- unknown output を駆動しない firmware
- servo 電源を切り離している
- 対象 port を確認した
- 人間が監視している
- rollback または再flash 手順がある
