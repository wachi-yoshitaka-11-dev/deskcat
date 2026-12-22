# Raspberry Pi Rust Toolchain

> 状態：Raspberry Pi Zero W V1.1 の1台で確かめた（[Version Record](version-records/2026-08-17-pi-direct-build-native.md)）。コマンドと範囲は [検証済みコマンド](verified-commands.md#raspberry-pi) が持つ。

## 結論

Raspberry Pi Zero W は BCM2835（single-core Arm11 / Armv6、512 MB）であり、Zero 2 W とは違う。64-bit Arm と Armv7 を前提にしない。target は `arm-unknown-linux-gnueabihf` である。

## `arm-unknown-linux-gnueabihf` を適用してよい条件

次をすべて満たす機体にだけ適用する。1つでも満たせない、または確かめられないなら適用しない。`eabihf` の実行物は `eabi` の system では正しく動かない。

| # | 条件 | 確認手段 |
|---|---|---|
| 1 | board が Raspberry Pi Zero W である | 現物の silkscreen と `/sys/firmware/devicetree/base/model` |
| 2 | userspace が 32-bit である | `getconf LONG_BIT` が `32` |
| 3 | float ABI が hard-float である | [runbook の float ABI 判定](../runbooks/raspberry-pi-development-machine-setup.md#float-abiの判定)。複数の手段の結果が一致すること |
| 4 | 物理 CPU が Armv6 である | board model と SoC の公式情報（BCM2835 の ARM1176JZF-S） |
| 5 | 対象 system の ELF が Armv6 を超える命令セットを要求しない | `readelf -A` の `Tag_CPU_arch` |
| 6 | libc が glibc 2.17 以上である | `ldd --version` と `getconf GNU_LIBC_VERSION` |
| 7 | kernel が 3.2 以上である | `uname -r` |
| 8 | `rustc -Vv` の `host` が `arm-unknown-linux-gnueabihf` である | `rustc -Vv` |

- 物理 CPU の根拠に、`uname -m`（kernel 側の値）と `/proc/cpuinfo` の `CPU architecture` を使わない。この機体は `CPU architecture: 7` と表示するが、`CPU part: 0xb76` は ARM1176JZF-S（Armv6）である。
- 確かめたのは1台だけである。別の機体、別の OS image、入れ直した後は、8条件を確かめ直す。判別できないときは [runbook](../runbooks/raspberry-pi-development-machine-setup.md#abiを判別できなかったとき)に従う。

## 採用した構成

- OS：Raspberry Pi OS 32-bit（Raspbian GNU/Linux 13 trixie）
- Rust：rustup の stable。distribution の `rustc` は root `Cargo.toml` の `rust-version` を満たさないので使わない。ESP32 用の `esp` toolchain も使わない
- build：Pi 上の direct build。linker は OS の native GNU linker。cross compilation は採らない

## Cross compilationへ移る条件

Pi 上の direct build を続ける。次のどれかを実測して Issue に証拠を残したら、判定をやり直す。

- clean build が開発の周期として許容できない、または `deskcat-serial`（今の tree に無い crate）の 22 分 24 秒（[記録](version-records/2026-08-17-pi-direct-build-native.md)）の倍を超える。`deskcatd`（`72def39f`）は 39分01秒だった（[記録](version-records/2026-12-15-product-build-window-native.md)。この記録に memory の値は無い）
- `--workspace` を回す必要があってそれが memory で通らない、または依存の build が memory 不足で安定しない
- 配布する Pi が2台以上になる
- storage の消費や書き込みの負荷が大きい

`--workspace` と release profile は測っていない。

## 公式資料

- [Raspberry Pi computer hardware](https://www.raspberrypi.com/documentation/computers/raspberry-pi.html)
- [Rust Arm Linux targets](https://doc.rust-lang.org/rustc/platform-support/arm-linux.html)
