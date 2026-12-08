# ESP32 Rust Toolchain

> 状態: 検証済み（下の [確定条件](#確定条件) をすべて満たした）。語の意味は [状態ラベル](README.md#状態ラベル)。
> 周辺回路、servo、Protocol、電源品質は、この状態に含まない。

## 結論

ESP32 firmware は、`std` を使える ESP-IDF ベースの Rust 構成にする。classic ESP32 は Xtensa なので、`espup` が導入する Espressif Rust toolchain を使う。target は `xtensa-esp32-espidf` である。

| 段階 | 内容 | 出典 |
|---|---|---|
| board | ESP-WROOM-32D 開発ボード（秋月電子 M-13628）。基板裏面の silkscreen は `ESP32_DevKitc_V4`。基板に revision の表示は無い | [hardware-bom.md](../hardware/hardware-bom.md) の MCU-01 |
| module | ESP-WROOM-32D（刻印 `ESPRESSIF` / `ESP32-WROOM-32D`）。中核は `ESP32-D0WD`、Xtensa dual-core 32-bit LX6。PSRAM を内蔵する variant は無い | [ESP32-WROOM-32D & ESP32-WROOM-32U Datasheet v2.7](https://documentation.espressif.com/esp32-wroom-32d_esp32-wroom-32u_datasheet_en.pdf) |
| target | MCU `esp32` → `xtensa-esp32-espidf`（gcc target `xtensa-esp32-elf`） | [esp-idf-template `08115a06` の `pre-script.rhai`](https://github.com/esp-rs/esp-idf-template/blob/08115a069d167a5ee37363e84f168a565f17bbca/cargo/pre-script.rhai) |

## 調査した公式構成

`firmware/esp32` は [esp-idf-template `08115a06`](https://github.com/esp-rs/esp-idf-template/tree/08115a069d167a5ee37363e84f168a565f17bbca) から生成した。
使っている版の正本は、[firmware/esp32/README.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/firmware/esp32/README.md) の表と、次の file である。

| 入力 | 固定する場所 |
|---|---|
| Rust compiler | `firmware/esp32/rust-toolchain.toml` の版付きの `channel`（未導入なら compile の前に止まる） |
| ESP-IDF | `firmware/esp32/.cargo/config.toml` の `[env]`（`force = true`） |
| 依存 | `firmware/esp32/Cargo.lock`（`--locked`） |

`IDF_PATH` が設定されていると、選んだ ESP-IDF より優先される。止め方は [firmware/esp32/README.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/firmware/esp32/README.md) の Build の節にある。

## 生成条件の候補

再生成するときは、対話の項目に次を入れる（template の既定と同じ）。

| 質問 | 値 |
|---|---|
| MCU | `esp32` |
| Advanced options | `true` |
| ESP-IDF version | `v5.5.3` |
| Git crates | `false` |
| ESP-IDF tools install directory | `workspace` |
| Wokwi | `false`（[#913](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/913)） |
| Dev Container | `false` |
| CI | `false` |

導入する道具と手順は [ESP32 開発端末セットアップ](../runbooks/esp32-development-machine-setup.md) が持つ。

## 確定条件

次をすべて満たしたので、状態を `検証済み` にしている。古い記録の全文は、消す直前の commit に固定した URL で指す。

| 条件 | 根拠 |
|---|---|
| 物理基板と module を確かめた（module の刻印） | [hardware-bom.md](../hardware/hardware-bom.md) の MCU-01 |
| 公式 pin 表と現物の pin 表記が一致する | [tbd-register.md](../hardware/tbd-register.md) の HW-TBD-001（close 済み） |
| chip の識別 | 下の [chip 識別の満たし方](#chip-識別の満たし方) |
| レビューした template commit から生成し、環境変数で SDK を上書きしていない（`IDF_PATH present: no`） | [2026-08-06 の記録](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records/2026-08-06-esp32-build-linux.md) |
| 今の製品 build の build、format、lint が通る | [Version Record](version-records/2026-12-07-product-build-flash-native.md)（この1台・この端末、`Partial`） |
| clean な環境で再現する | CI の `ubuntu-24.04` で cache なしの build が通った（run 31359366171、commit `663a486`。[2026-08-10 の記録](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records/2026-08-10-esp32-build-ci.md)） |
| 書き込みと起動 | [Version Record](version-records/2026-12-07-product-build-flash-native.md) |

## chip 識別の満たし方

chip は module の金属シールドの内側にあり、刻印は非破壊では読めない。そこで、実機へつないだときに `esptool` が報告する chip 名で確かめる。

| 項目 | 内容 |
|---|---|
| command | `esptool.py --port <port> chip_id`（pin した ESP-IDF v5.5.3 の tool に含まれる `esptool` 4.12.0。出力の label は `Chip is`。どちらも [2026-08-20 の記録](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records/2026-08-20-esp32-flash-boot-native.md) で実行した事実） |
| 期待値 | `ESP32-D0WD` または `ESP32-D0WD-V3`（major revision 3 の個体には `-V3` が付く）。照合するのは chip 名だけで、revision の書式は照合しない |
| 結果 | `ESP32-D0WD` を報告した（[2026-08-20 の記録](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records/2026-08-20-esp32-flash-boot-native.md)） |
| `espflash` では満たせない | `espflash` が出すのは family 名 `esp32` だけである（[espflash v4.5.0 の `cli/mod.rs`](https://github.com/esp-rs/espflash/blob/v4.5.0/espflash/src/cli/mod.rs)） |
| 担保しないこと | efuse の値は package／variant を示すもので、刻印ではない。`esptool` の対応表（実装の引用は [v5.3.1 の `targets/esp32.py`](https://github.com/espressif/esptool/blob/v5.3.1/esptool/targets/esp32.py)。実行したのは 4.12.0）の正しさは検証していない |

## 公式資料

- [The Rust on ESP Book](https://docs.espressif.com/projects/rust/book/)
- [esp-rs/esp-idf-template](https://github.com/esp-rs/esp-idf-template)
- [ESP-IDF Programming Guide: Get Started](https://docs.espressif.com/projects/esp-idf/en/stable/esp32/get-started/)
- [Rustup installation](https://rustup.rs/)
