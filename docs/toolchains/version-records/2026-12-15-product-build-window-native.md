# Version Record: #903 作業リスト9 製品 build の窓（ESP32 の書き込みと Pi の deskcatd の build。実機 Linux x86_64 と Raspberry Pi Zero W）

> 判定: `Partial`。製品 build（feature なし）の host・ESP32 の検査、build、書き込みと、Pi の `deskcatd` の build と入れ替えの記録である。

この file は要点だけを持つ。全文は [消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/toolchains/version-records/2026-12-15-product-build-window-native.md) にある。

```text
Date: 2026-12-15
Machine profile: ESP32 Build と ESP32 Flash / HIL（同じ端末。host の crate の検証を含む）、
  Raspberry Pi Direct Build（deskcatd の build と入れ替え）
Repository commit: develop 72def39f1448631ab8fc8d568309eec0652be6e4
Working tree clean: yes

OS name / version: Ubuntu 24.04.4 LTS
CPU architecture / userspace: x86_64 / 64 bit
Container / VM / native: native

Rust channel / compiler: host stable 1.97.1（8bab26f4f 2026-07-14）、
  ESP の toolchain の版は、この記録では取っていない（2026-12-07 の記録を参照）
Rust host / target: x86_64-unknown-linux-gnu / xtensa-esp32-espidf

Physical board: MCU-01（ESP32-DevKitC V4）。書き込み時の表示は esp32 revision v1.0
espflash: 4.5.0
ESP-IDF version: v5.5.3（firmware/esp32/.cargo/config.toml の ESP_IDF_VERSION）

Board model: Raspberry Pi Zero W
deskcatd: 72def39f の tree を Pi の上で cargo build --locked -p deskcatd（debug）。39分01秒、exit 0
入れ替える前の binary の sha256: 取っていない
Pi の Rust の版、kernel、libc、空き容量: この記録では取っていない

Commands run / Actual result:
  Host と Firmware の検査と build（verified-commands.md の「host workspace」と「ESP32 firmware」）: 成功
    （host の clippy は警告2件）
  espflash flash --chip esp32 --port <port> --non-interactive --after no-reset <ELF>: 書き込みに成功
    起動は、console を開いて reset を放したときと、USB を挿したときに見た
  Pi の deskcatd: systemd の unit で起動。撫でと叩くの確かめの間だけ、unit を止め、引数を足した一時の unit で起動した
  窓で見た動作の結果は firmware/esp32/README.md の「現在の状態」が持つ。README が次の窓で書き換わったら、
    この記録を足した commit の版の README を見る

Known differences from documented profile:
  書き込みは --after no-reset を付け、--monitor を付けずに行った。verified-commands.md の
    flash のコマンド（--monitor あり、--after なし）と違う。
  この確認はこの端末・この SDK・この tree の build と、この1台の board と1台の Pi に限る。

Conclusion: Partial。検査・build・書き込み・起動・Pi の deskcatd の build と入れ替えは成功した。
  未達：CI での再現、firmware の unit test、別の端末での再現。
```
