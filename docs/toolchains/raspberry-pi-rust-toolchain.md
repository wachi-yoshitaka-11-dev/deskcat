# Raspberry Pi Rust Toolchain

> 状態: 実機で確かめた（Raspberry Pi Zero W V1.1 の1台）。記録は [Version Record](version-records/2026-08-17-pi-direct-build-native.md)。
> 測った crate は今の tree に無い。今の tree を Pi で build した記録は無い。

## 結論

Raspberry Pi Zero W は BCM2835（single-core Arm11 / Armv6、512 MB）であり、Zero 2 W とは違う。64-bit Arm と Armv7 を前提にしない。target は次である。

```text
arm-unknown-linux-gnueabihf
```

Rust 公式の platform support では、この target は Armv6 Linux hard-float（kernel 3.2+、glibc 2.17）である（[Rust Arm Linux targets](https://doc.rust-lang.org/rustc/platform-support/arm-linux.html)）。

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

- 3・4・5 は互いに別の条件である。hard-float であることは Armv6 であることを意味しない。`Tag_CPU_arch` は ELF が要求する architecture で、CPU を測った値ではない。
- 物理 CPU の根拠に、`uname -m`（kernel 側の値）と `/proc/cpuinfo` の `CPU architecture` を使わない。この機体は `CPU architecture: 7` と表示するが、`CPU part: 0xb76` は ARM1176JZF-S（Armv6）である。
- 確かめたのは1台だけである。別の機体、別の OS image、入れ直した後は、8条件を確かめ直す。判別できないときは [runbook](../runbooks/raspberry-pi-development-machine-setup.md#abiを判別できなかったとき)に従う。

## 候補 toolchain

| 項目 | 値 | 状態 |
|---|---|---|
| OS | Raspberry Pi OS 32-bit（Raspbian GNU/Linux 13 trixie） | 確定 |
| Rust channel | rustup の stable（distribution の `rustc` は root `Cargo.toml` の `rust-version` を満たさないので使わない） | 確定 |
| Native host/target | `arm-unknown-linux-gnueabihf` | 確定 |
| Linker | OS の native GNU linker | 確定 |
| Build method | Pi 上の direct build | 確定 |
| Cross compilation | 採らない（下の条件に当たらない） | 確定 |

`確定` は、上の条件を確かめた1台についての記録である。確かめていない機体へは引き継がない。

ESP32 用の `esp` toolchain を Pi の build に使わない。端末名、ユーザー名、IP address、Wi-Fi の情報、machine ID は記録しない。

## Cross compilationへ移る条件

次のどれかを実測して Issue に証拠を残したら、cross compilation を検討する。

| 条件 | 実測（[Version Record](version-records/2026-08-17-pi-direct-build-native.md)） | 判断 |
|---|---|---|
| clean build が開発の周期として許容できない | 依存 16 crate を含む `deskcat-serial` の clean build が 22 分 24 秒、cache ありの再 build は 3 秒 | 当たらない |
| 依存の build が memory 不足で安定しない | peak の単一 process RSS 247364 kB（MemTotal 437156 kB の 56.6%）、OOM なし | 当たらない |
| storage の消費や書き込みの負荷が大きい | toolchain 約 820 MiB、`target/` 232 MiB、空き約 24.5 GiB | 当たらない |
| 複数の Pi への配布を自動化する必要がある | 対象は1台 | 当たらない |

次のどれかが起きたら、判定をやり直す：clean build が今（22 分 24 秒）の倍を超える、`--workspace` を回す必要があってそれが memory で通らない、配布する Pi が2台以上になる。
測ったのは debug の build で、1 crate ずつ `-p` で絞った。`--workspace`、release profile、実際の serial port は測っていない。

cross compilation では、Armv6 hard-float の linker と target libc が要る。build host の library へ誤って link していないことを、`file`、ELF metadata、実機での実行で確かめる。

## 公式資料

- [Raspberry Pi computer hardware](https://www.raspberrypi.com/documentation/computers/raspberry-pi.html)
- [Rust platform support](https://doc.rust-lang.org/rustc/platform-support.html)
- [Rust Arm Linux targets](https://doc.rust-lang.org/rustc/platform-support/arm-linux.html)
- [Rustup installation](https://rustup.rs/)
