# Version Record: #903 作業リスト9 製品 build の窓（ESP32 の書き込みと Pi の deskcatd の build。実機 Linux x86_64 と Raspberry Pi Zero W）

> 判定: `Partial`。製品 build（feature なし）の host・ESP32 の検査、build、書き込みと、Pi の `deskcatd` の build と入れ替えを記録する。**窓で見た動作の結果は [firmware/esp32/README.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/firmware/esp32/README.md) の「現在の状態」が持つ。**README は次の窓で書き換わる。そのときは、この記録を足した commit の版の README を見る。

様式は [Version Record Template](../version-record-template.md) に従う。

```text
Record ID: VR-2026-12-15-PRODUCT-BUILD-WINDOW-NATIVE
Date: 2026-12-15（最終有効な検証日時も 2026-12-15）
Machine profile: ESP32 Build と ESP32 Flash / HIL（同じ端末。host の crate の検証を含む）、
  Raspberry Pi Direct Build（deskcatd の build と入れ替え）
Operator role: 開発者（human）の立ち会いのもとでの AI agent 作業（tool の新規導入なし）
Repository commit: develop 72def39f1448631ab8fc8d568309eec0652be6e4
Working tree clean: yes（72def39f を git archive で repository の外へ展開した tree。
  ESP32 の build は .embuild を checkout のものに link した。Pi へは同じ tree から送った）

OS name / version: Ubuntu 24.04.4 LTS
CPU architecture / userspace: x86_64 / 64 bit
Container / VM / native: native

Rust channel / compiler: host stable 1.97.1（8bab26f4f 2026-07-14）、
  ESP の toolchain の版は、この記録では取っていない（2026-12-07 の記録を参照）
Rust host / target: x86_64-unknown-linux-gnu / xtensa-esp32-espidf

ESP32 only:
  Physical board: MCU-01（ESP32-DevKitC V4）。書き込み時の表示は esp32 revision v1.0
  espflash: 4.5.0
  ESP-IDF version: v5.5.3（firmware/esp32/.cargo/config.toml の ESP_IDF_VERSION）
  sdkconfig.defaults sha256: abc27f3a14ba381a8568541285a00a1b746b2e91674215b94ace10160f6778e9
  USB-UART identity: 記録しない（port の識別子は個人環境の値）

Raspberry Pi only:
  Board model: Raspberry Pi Zero W
  deskcatd: 72def39f の tree を Pi へ送り、Pi の上で cargo build --locked -p deskcatd（debug）。
    39分01秒、exit 0。/usr/local/bin/deskcatd sha256
    c8eaa2cf465f8844e4488860609062b6af989d04c7e0787d641f9e431b6a5a83
  systemd unit: deploy/systemd/deskcatd.service（72def39f）へ入れ替えた。sha256
    9d6d4202510b70a7b6a4a4dfe60e2b951e563c74ac4a83bb5c4a4debade8e14b。
    前の unit が渡していた引数を、#1048 で deskcatd が受けなくなったため
  入れ替える前の binary の sha256: 取っていない
  Pi の Rust の版、kernel、libc、空き容量: この記録では取っていない

Commands run / Actual result:
  Host（72def39f）: cargo fmt --all -- --check、cargo clippy --workspace --all-targets --locked、
    cargo test --workspace --locked: 成功（test は全件成功、失敗0。clippy は警告2件を出し exit 0）
  Firmware（72def39f）: cargo fmt --all -- --check、cargo clippy --all-targets --locked -- -D warnings、
    cargo build --locked: 成功
  書き込み: espflash flash --chip esp32 --port <port> --non-interactive --after no-reset <ELF>。
    port は dialout group で開いた。Flashing has completed!
  起動の数: 1回目の通電は2回。USB を挿したときに前の image が起動したのと、書き込みの後に
    console を開いて reset を放したときの rst:0x1 (POWERON_RESET)。2回目の通電も2回。
    USB を挿したときと、console を開いて reset を放したとき（書き込みなし）。
    書き込みの接続での reset は download mode へ入るもの
  Pi の deskcatd: systemd の unit で起動。撫でと叩くの確かめの間だけ、unit を止め、systemd-run の
    一時の unit で --companion-sleep-at 03:00 --companion-wake-at 04:00 を足して起動し、
    確かめた後に止めて unit で起動し直した。この一時の起動のために /etc の unit は書き換えていない
  Pi の GPIO15: 1回目の通電の途中に、pinctrl で一時に pull-down を掛けて読み、pull なしへ戻した

Generated artifact identity:
  製品 build（feature なし、debug）の deskcat-esp32 ELF sha256
  f83fac49a90d39a18d543932ae63befd0cd5e1e9b2742d10714e36f1cbccab19（72def39f の tree で build）。git 管理外

Log or evidence path: repository の外の deskcat-evidence/windows-20261215/
  （run-A.log sha256 e6c8619fa9785159d0f3767b303756d5f62a3db9206e4714615790f55116cd25、
  run-A2.log sha256 369dc13eeb10105c0ec6254a15369effb9c86836a01187f566704771e98a7ad1）

Known differences from documented profile:
  書き込みは --after no-reset を付け、--monitor を付けずに行った。verified-commands.md の
    flash のコマンド（--monitor あり、--after なし）と違う。
  この確認はこの端末・この SDK・この tree の build と、この1台の board と1台の Pi に限る。

Conclusion: Partial。検査・build・書き込み・起動・Pi の deskcatd の build と入れ替えは成功した。
  未達：CI での再現、firmware の unit test、別の端末での再現。
Next action: 窓の結果の記録先（この記録を足した commit の版の README の「現在の状態」）を参照する。
```
