# Version Record: Raspberry Pi Direct Build (実機 Raspberry Pi Zero W)

様式は [Version Record Template](../version-record-template.md) に従う。この file は要点だけを持つ。
全文（実行した command の出力、float ABI の判定、測り方）は [消す直前の commit の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records/2026-08-17-pi-direct-build-native.md) にある。

```text
Record ID: 2026-08-17-pi-direct-build-native
Date: 2026-08-17（環境と target の確定）、2026-08-26（依存を持つ crate の build・lint・test）
Machine profile: Raspberry Pi Direct Build
Operator role: 開発者（human）の監督下での AI agent 作業。SSH 経由
Repository commit: 2026-08-26 の測定は 4a91ee18fa41ce0398ca0e710fb586cfde0c590c（git archive で Pi へ転送）

OS: Raspbian GNU/Linux 13 (trixie)。Kernel 6.18.34+rpt-rpi-v6、armv6l、userspace 32-bit
Container / VM / native: native
Rust: rustup 1.29.0、stable rustc 1.97.1、cargo 1.97.1、rustfmt 1.9.0-stable、clippy 0.1.97
Rust host / target: arm-unknown-linux-gnueabihf
Linker: cc (Raspbian 14.2.0-19+rpi1) 14.2.0、GNU ld 2.44

Raspberry Pi only:
  Board model: Raspberry Pi Zero W Rev 1.1（BCM2835）。Revision 9000c1
  libc: glibc 2.41
  Memory: MemTotal 437156 kB（約 426 MiB）、zram swap
  Storage: 空き約 24.7 GiB（2026-08-26 の測定前）

Target の確定（2026-08-17）:
  raspberry-pi-rust-toolchain.md の8条件をすべて満たした。float ABI は6つの判定の手段が
  すべて hard-float で一致した。最小 Rust program を build し、reboot 後も実行できた。

Commands run（2026-08-26、-p で1つずつ）:
  cargo build  --locked -p deskcat-serial        clean 1344 秒（22 分 24 秒）、cache あり 3 秒
  cargo fmt --all -- --check                     5 秒
  cargo clippy --locked -p deskcat-serial --all-targets   569 秒、警告 0
  cargo test   --locked -p deskcat-serial        190 秒
  cargo test   --locked -p deskcat-protocol      339 秒
  合計 138 tests passed、0 failed

Peak memory: 単一 process の RSS の最大 247364 kB（MemTotal の 56.6%）。OOM なし。
  zram swap の使用は最大 53680 kB。/proc を1秒ごとに読んだ近似値
Storage delta: target/ が約 232 MiB 増えた。toolchain は約 820 MiB

Conclusion: Partial。この1台に限る。
  未達：--workspace の build・lint・test、release profile、実際の serial port、ESP32 との通信。
  測った deskcat-serial と deskcat-protocol は、今の tree には無い（#903 で apps/deskcatd と
  crates/deskcat-core へ移した）。
```
