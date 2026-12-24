# Version Record: #903 作業リスト9 製品 build の窓（ESP32 の書き込みと Pi の deskcatd の build）

> 判定: `Partial`。製品 build（feature なし）の検査・build・書き込み・起動と、Pi の `deskcatd` の build・入れ替えは成功。未達：CI での再現、firmware の unit test、別の端末での再現。

要点だけを持つ。全文は [消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/toolchains/version-records/2026-12-15-product-build-window-native.md) にある。
窓で見た動作の結果は #903 の [1回目の通電](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7738465516)と [2回目の通電](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7738966144)のコメントにある。
OS、host の rustc、target、board、espflash、ESP-IDF の版は [2026-12-07 の記録](2026-12-07-product-build-flash-native.md) と同じである。

```text
Date: 2026-12-15
Machine profile: ESP32 Build と ESP32 Flash / HIL（同じ端末。host の crate の検証を含む）、Raspberry Pi Direct Build
Repository commit: develop 72def39f1448631ab8fc8d568309eec0652be6e4（Working tree clean: yes）
ESP の toolchain の版: この記録では取っていない
検査と build: verified-commands.md の「host workspace」と「ESP32 firmware」。host の clippy は警告2件
書き込み: espflash flash --chip esp32 --port <port> --non-interactive --after no-reset <ELF>
  verified-commands.md のコマンドと違い、--after no-reset を付け、--monitor を付けていない。
  起動は、console を開いて reset を放したときと、USB を挿したときに見た
Pi: Raspberry Pi Zero W。cargo build --locked -p deskcatd（debug）が 39分01秒、exit 0。systemd の unit で起動。
  撫でと叩くの確かめの間だけ、unit を止め、引数を足した一時の unit で起動した
取っていない: 入れ替える前の binary の sha256、Pi の Rust の版、kernel、libc、空き容量
範囲: この端末・この SDK・この tree の build と、この1台の board と1台の Pi に限る
```
