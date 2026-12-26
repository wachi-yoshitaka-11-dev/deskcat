# Raspberry Pi開発端末Setup

> 適用範囲: Raspberry Pi RuntimeとRaspberry Pi Direct Build profile

Raspberry Pi Zero W の target と build の方法の決定と、OS、ABI、Rust host を確かめて native build できるようにする手順を持つ。Raspberry Pi Zero W V1.1 の1台で確かめた（[Version Record][vr-0817]）。コマンドと範囲は [検証済みコマンド](../toolchains/verified-commands.md#raspberry-pi) が持つ。細かい説明と出力例は [消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/runbooks/raspberry-pi-development-machine-setup.md) にある。

## 構成

Raspberry Pi Zero W は BCM2835（single-core Arm11 / Armv6、512 MB）であり、Zero 2 W とは違う。64-bit Arm と Armv7 を前提にしない。target は `arm-unknown-linux-gnueabihf` である。

- OS：Raspberry Pi OS 32-bit（Raspbian GNU/Linux 13 trixie）
- Rust：rustup の stable。distribution の `rustc` は root `Cargo.toml` の `rust-version` を満たさないので使わない。ESP32 用の `esp` toolchain も使わない
- build：Pi 上の direct build。linker は OS の native GNU linker。cross compilation は採らない

## 1. BoardとOSの記録

下の表の条件 1〜7 の確認手段を実行し（条件 8 は 3 節で確かめる）、[Version Record Template](../toolchains/README.md#version-record-template) へ記録する。公開する前に hostname、username、IP address などを除く。

### `arm-unknown-linux-gnueabihf` を適用してよい条件

次をすべて満たす機体にだけ適用する。1つでも満たせない、または確かめられないなら適用しない。`eabihf` の実行物は `eabi` の system では正しく動かない。

| # | 条件 | 確認手段 |
|---|---|---|
| 1 | board が Raspberry Pi Zero W である | 現物の silkscreen と `/sys/firmware/devicetree/base/model` |
| 2 | userspace が 32-bit である | `getconf LONG_BIT` が `32` |
| 3 | float ABI が hard-float である | [float ABIの判定](#float-abiの判定)。複数の手段の結果が一致すること |
| 4 | 物理 CPU が Armv6 である | board model と SoC の公式情報（BCM2835 の ARM1176JZF-S） |
| 5 | 対象 system の ELF が Armv6 を超える命令セットを要求しない | `readelf -A` の `Tag_CPU_arch` |
| 6 | libc が glibc 2.17 以上である | `ldd --version` と `getconf GNU_LIBC_VERSION` |
| 7 | kernel が 3.2 以上である | `uname -r` |
| 8 | `rustc -Vv` の `host` が `arm-unknown-linux-gnueabihf` である | `rustc -Vv` |

- 物理 CPU の根拠に、`uname -m`（kernel 側の値）と `/proc/cpuinfo` の `CPU architecture` を使わない。この機体は `CPU architecture: 7` と表示するが、`CPU part: 0xb76` は ARM1176JZF-S（Armv6）である。
- 確かめたのは1台だけである。別の機体、別の OS image、入れ直した後は、8条件を確かめ直す。判別できないときは [ABIを判別できなかったとき](#abiを判別できなかったとき)に従う。

### float ABIの判定

先に `getconf LONG_BIT` が `32` であることを確認する。`readelf` が無ければ、先に 2 節の `binutils` を導入する。次をすべて実行し、結果を突き合わせる。**権威的なのは `readelf -h` の `Flags:` である。**

```sh
dpkg --print-architecture
ls -l /lib/ld-linux-armhf.so.3 /lib/ld-linux.so.3
readelf -h /bin/sh
readelf -A /bin/sh
readelf -l /bin/sh
```

| 手段 | 見る箇所 | hard-float | soft-float |
|---|---|---|---|
| `dpkg --print-architecture` | 出力そのもの | `armhf` | `armel` |
| `ls -l /lib/ld-linux*` | loader の有無 | `/lib/ld-linux-armhf.so.3` がある | `/lib/ld-linux-armhf.so.3` が無い |
| `readelf -h` | `Flags:` 行 | `hard-float ABI` を含む | `soft-float ABI` を含む |
| `readelf -l` | `interpreter` の path | `/lib/ld-linux-armhf.so.3` | `/lib/ld-linux.so.3` |

- `dpkg` が `arm64` を返したら、userspace は 64-bit であり、候補 target の前提を満たさない。
- loader が両方あるときは、`ls` では判定できない。
- `readelf -A` は `Tag_CPU_arch` を記録するために使う（適用してよい条件の 5）。

### ABIを判別できなかったとき

手段の結果が食い違うとき、または `readelf` を導入できず読めないときは、判別できたものとして扱わない。target を適用せず、先へ進まない。手段と出力を匿名化して、対象の Issue に残す。

## 2. Native build事前要件

Raspberry Pi OS の package で、Git、C compiler と native linker、C library の development files、CA certificate、`binutils`（`readelf`）を用意する。dependency が求める library は [検証済みコマンド](../toolchains/verified-commands.md#raspberry-pi) を参照する。

## 3. Rust stable

[rustup.rs](https://rustup.rs/) の公式 installer で、stable の default profile を導入する。先に OS package 版の Rust との競合を確認する。

`rustc -Vv` の `host` が 1 節で確かめた ABI と `Tag_CPU_arch` に一致しないときは、[ABIを判別できなかったとき](#abiを判別できなかったとき)と同じ扱いにする。rustup が選んだ host を根拠に ABI を確定しない。

## Cross compilationへ移る条件

Pi 上の direct build を続ける。次のどれかを実測して Issue に証拠を残したら、判定をやり直す。

- clean build が開発の周期として許容できない、または `deskcat-serial`（今の tree に無い crate）の 22 分 24 秒（[記録][vr-0817]）の倍を超える。`deskcatd`（`72def39f`）は 39分01秒だった（[記録][vr-1215]。この記録に memory の値は無い）
- `--workspace` を回す必要があってそれが memory で通らない、または依存の build が memory 不足で安定しない
- 配布する Pi が2台以上になる
- storage の消費や書き込みの負荷が大きい

`--workspace` と release profile は測っていない。

## 公式資料

- [Raspberry Pi computer hardware](https://www.raspberrypi.com/documentation/computers/raspberry-pi.html)
- [Rust Arm Linux targets](https://doc.rust-lang.org/rustc/platform-support/arm-linux.html)

[vr-0817]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records/2026-08-17-pi-direct-build-native.md
[vr-1215]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/toolchains/version-records/2026-12-15-product-build-window-native.md
