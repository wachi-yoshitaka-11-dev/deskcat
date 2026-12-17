# Version Record: #903 作業リスト9 製品 build の書き込みと起動（実機 Linux x86_64）

> 判定: `Partial`。製品 build（feature なし）の host・ESP32 の検査、build、書き込み、起動を記録する。**窓で見た動作の結果は [firmware/esp32/README.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/b75e21dae67f102e95f26d6e0f95bb343c2bc3cf/firmware/esp32/README.md) の「現在の状態」が、Pi との GND の線の確かめは [`docs/hardware/experiment-log.md`](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-073-903-作業リスト9製品-build-の窓の前にpi-との-gnd-の線信号線をつないでよい条件6を一部だけ確かめpi-とつないだ) の `EXP-073` が持つ。**

様式は [Version Record Template](../version-record-template.md) に従う。

```text
Record ID: VR-2026-12-07-PRODUCT-BUILD-FLASH-NATIVE
Date: 2026-12-07（最終有効な検証日時も 2026-12-07）
Machine profile: ESP32 Build と ESP32 Flash / HIL（同じ端末。host の crate の検証を含む）
Operator role: 開発者（human）の立ち会いのもとでの AI agent 作業（tool の新規導入なし）
Repository commit: develop b46399fa0b24a640c1a07e205d2d22c39b8f2eb3
Working tree clean: 検査と書き込んだ ELF の build は yes（b46399fa を git archive で repository の外へ展開した tree。
  .embuild は checkout のものを link した）。firmware/esp32/src/main.rs のコメント2か所を直した後の
  ESP32 の検査は no（その未 commit 差分の上）

OS name / version: Ubuntu 24.04.4 LTS
CPU architecture / userspace: x86_64 / 64 bit
Container / VM / native: native（systemd-detect-virt: none）

Rust channel / compiler: host stable 1.97.1（8bab26f4f 2026-07-14）、
  ESP esp-1.95.0.0 / rustc 1.95.0-nightly（95e5bda86 2026-04-15）
Rust host / target: x86_64-unknown-linux-gnu / xtensa-esp32-espidf
Cargo: host 1.97.1、ESP 1.95.0-nightly
rustfmt / Clippy: ESP 1.9.0-nightly / 0.1.95
Linker: ldproxy 使用、版はこの記録では独立確認していない

ESP32 only:
  Physical board: MCU-01（ESP32-DevKitC V4）。書き込み時の表示は esp32 revision v1.0
  Module marking / Board revision: この記録では確認していない
  espflash: 4.5.0
  ESP-IDF version: v5.5.3（firmware/esp32/.cargo/config.toml の ESP_IDF_VERSION）
  ESP-IDF tools location mode: workspace（firmware/esp32/.embuild 配下）
  sdkconfig.defaults sha256: abc27f3a14ba381a8568541285a00a1b746b2e91674215b94ace10160f6778e9
  USB-UART identity: 記録しない（port の識別子は個人環境の値）

Raspberry Pi only:
  deskcatd: Pi に入っていた /usr/local/bin/deskcatd をそのまま使った。sha256
    9464743133614f32431b0c77df0bd86a8c359355ff3ec2ff44f110ca3b40d31d は EXP-053 の
    develop f2c4ea1 の debug build と一致する。この窓では build していない

Commands run / Actual result:
  Host（b46399fa）: cargo fmt --all -- --check、cargo clippy --workspace --all-targets --locked、
    cargo test --workspace --locked: 成功（test は全件成功、失敗0。clippy は警告1件を出し exit 0）
  scripts/validate_doc_links.py: BROKEN=0
  Firmware（b46399fa）: cargo fmt --all -- --check、cargo clippy --all-targets --locked -- -D warnings、
    cargo build --locked: 成功
  Firmware（main.rs のコメントを直した後）: 同じ3つを再実行して成功
  書き込みと起動: verified-commands.md の書き込みの節が指す 2026-08-20 の記録の
    espflash flash --monitor --port <port> --chip esp32 <ELF> に、--non-interactive を足した。
    port は dialout group で開いた。Flashing has completed! の後に起動し、起動 log の
    ELF file SHA256 が下の ELF と一致した
  起動の数: log に rst:0x1 (POWERON_RESET) が2回（書き込みの後の reset と、monitor を開いたときの reset）。
    ほかに、USB を挿したときに前の image が起動した。書き込みの接続での reset は download mode へ入るもの

Generated artifact identity:
  製品 build（feature なし、debug）の deskcat-esp32 ELF sha256
  c83b7cf477925d79bb965412b3dcbf5e791c485f77499b5f624285678a1440c5（b46399fa の tree で build。
  Cargo.lock は checkout と同一）。git 管理外

Log or evidence path: repository の外の deskcat-evidence/window-20261207-903-item9/
  （flash-monitor.log sha256 d3b9b6998af2a26d352e33bf6019778d338332aa31672c63ed154d23d6cbdade、sha256.txt）

Known differences from documented profile:
  2026-08-20 の記録は release build を書き込んだ。この記録は debug build を書き込んだ。
  この確認はこの端末・この SDK・この tree の build と、この1台の board の書き込みと起動に限る。

Conclusion: Partial。検査・build・書き込み・起動は成功した。
  未達：CI での再現、firmware の unit test、別の端末での再現、USB の抜き差しでの起動の再現。
Next action: 窓の結果の記録先（b75e21da の README の「現在の状態」、
  https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/b75e21dae67f102e95f26d6e0f95bb343c2bc3cf/firmware/esp32/README.md）を参照する。
```
