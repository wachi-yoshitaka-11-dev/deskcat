# Version Record: Raspberry Pi Direct Build (実機 Raspberry Pi Zero W)

この file は要点だけを持つ。実行した command の出力、float ABI の判定、測り方は [最初の全文](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records/2026-08-17-pi-direct-build-native.md) に、測った値の一覧は [消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/toolchains/version-records/2026-08-17-pi-direct-build-native.md) にある。

```text
Date: 2026-08-17（環境と target の確定）、2026-08-26（依存を持つ crate の build・lint・test）
Machine profile: Raspberry Pi Direct Build
Repository commit: 2026-08-26 の測定は 4a91ee18fa41ce0398ca0e710fb586cfde0c590c（git archive で Pi へ転送）

OS: Raspbian GNU/Linux 13 (trixie)。Kernel 6.18.34+rpt-rpi-v6、armv6l、userspace 32-bit
Container / VM / native: native
Rust: rustup 1.29.0、stable rustc 1.97.1、cargo 1.97.1、rustfmt 1.9.0-stable、clippy 0.1.97
Rust host / target: arm-unknown-linux-gnueabihf
Linker: cc (Raspbian 14.2.0-19+rpi1) 14.2.0、GNU ld 2.44

Board model: Raspberry Pi Zero W Rev 1.1（BCM2835）
libc: glibc 2.41
Memory: MemTotal 437156 kB（約 426 MiB）

Target の確定（2026-08-17）: raspberry-pi-rust-toolchain.md の8条件をすべて満たした。
Build（2026-08-26、-p deskcat-serial）: clean 22 分 24 秒、cache あり 3 秒。
  cargo clippy・cargo test（-p deskcat-serial）、cargo test（-p deskcat-protocol）、cargo fmt --all -- --check も成功
  単一 process の RSS の最大 247364 kB（MemTotal の 56.6%）、OOM なし
Storage: target/ が約 232 MiB 増えた。toolchain は約 820 MiB。空き約 24.7 GiB（測定前）

Conclusion: Partial。この1台に限る。
  未達：--workspace の build・lint・test、release profile、実際の serial port、ESP32 との通信。
  測った deskcat-serial と deskcat-protocol は、今の tree には無い（#903 で apps/deskcatd と
  crates/deskcat-core へ移した）。
```
