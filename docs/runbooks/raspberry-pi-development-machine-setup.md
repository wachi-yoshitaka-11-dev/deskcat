# Raspberry Pi開発端末Setup

> 適用範囲: Raspberry Pi RuntimeとRaspberry Pi Direct Build profile

Raspberry Pi Zero W で OS、ABI、Rust host を確かめ、native build できるようにする。target を適用してよい条件は [Raspberry Pi Rust Toolchain](../toolchains/raspberry-pi-rust-toolchain.md) が持つ。細かい説明と出力例は [消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/runbooks/raspberry-pi-development-machine-setup.md) にある。

## 1. BoardとOSの記録

[適用してよい条件](../toolchains/raspberry-pi-rust-toolchain.md#arm-unknown-linux-gnueabihf-を適用してよい条件) の表の条件 1〜7 の確認手段を実行し（条件 8 は 3 節で確かめる）、[Version Record Template](../toolchains/version-record-template.md) へ記録する。公開する前に hostname、username、IP address などを除く。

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
- `readelf -A` は `Tag_CPU_arch` を記録するために使う（同じ表の条件 5）。

### ABIを判別できなかったとき

手段の結果が食い違うとき、または `readelf` を導入できず読めないときは、判別できたものとして扱わない。target を適用せず、先へ進まない。手段と出力を匿名化して、対象の Issue に残す。

## 2. Native build事前要件

Raspberry Pi OS の package で、Git、C compiler と native linker、C library の development files、CA certificate、`binutils`（`readelf`）を用意する。dependency が求める library は [検証済みコマンド](../toolchains/verified-commands.md#raspberry-pi) を参照する。

## 3. Rust stable

[rustup.rs](https://rustup.rs/) の公式 installer で、stable の default profile を導入する。先に OS package 版の Rust との競合を確認する。

`rustc -Vv` の `host` が 1 節で確かめた ABI と `Tag_CPU_arch` に一致しないときは、[ABIを判別できなかったとき](#abiを判別できなかったとき)と同じ扱いにする。rustup が選んだ host を根拠に ABI を確定しない。

## 4. Buildと検証

確かめたコマンドと範囲は [検証済みコマンド](../toolchains/verified-commands.md#raspberry-pi) が持つ。cross compilation の判断は [Raspberry Pi Rust Toolchain](../toolchains/raspberry-pi-rust-toolchain.md#cross-compilationへ移る条件) が持つ。
