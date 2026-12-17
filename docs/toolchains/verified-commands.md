# 検証済みコマンド

> 適用範囲: build、lint、test、flash の実行コマンドと、その来歴

**この文書が検証済みコマンドの正本である。**`.claude/rules/` は path ごとにこの文書へリンクする。コマンドを両方へ書かない（[#911](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/911)）。
実行の順序と、実機試験が要る変更の扱いは [AGENTS.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/AGENTS.md) の「検証」が持つ。
CI が何を実行するかは [Workflow](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/.github/workflows/README.md#現在のworkflow) が持つ。Raspberry Pi 上の build と実行は CI では確かめない。

## host workspace

repository root で実行する。ESP32 toolchain は要らない。

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
```

`-D warnings` は付けない。lint の水準（`unsafe_code = "forbid"` を含む）は root `Cargo.toml` の `[workspace.lints]` が持つ。

検証：実機 Linux x86_64、Rust stable 1.97.1（[Version Record](version-records/2026-12-07-product-build-flash-native.md)）。

## ESP32 firmware

ESP32 Build profile の端末で、`firmware/esp32` にて実行する。

```bash
. "$HOME/export-esp.sh"
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo build --locked
```

`--locked` は追跡している `Cargo.lock` からの逸脱を失敗にする。`cargo fmt` はこの option を受け付けない。

検証：実機 Linux x86_64、製品 build（feature なし）（[Version Record](version-records/2026-12-07-product-build-flash-native.md)）。

### 試験 feature の build

試験 feature を触ったときは、[firmware.yml](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/.github/workflows/firmware.yml) の `Build test modes` が並べる組み合わせのそれぞれで、`cargo clippy` と `cargo build` に `--features <組み合わせ>` を足したものも通す。`cargo fmt` には feature を付けない。
feature の意味と、併用できない組み合わせ（`compile_error!`）は `firmware/esp32/src/main.rs` の module doc「buildの構成」節が持つ。

- `mem-probe-23` の build だけが `unsafe` を持つ。水準は `firmware/esp32/src/main.rs` の先頭の `cfg_attr` が持ち、feature なしの build は `forbid` のままである。
- `bench-servo-calib-18`（と、それに足す `accel-log-18`）は、`firmware/esp32/src/config.rs` の `SERVO_CALIB_18_*` が1つでも `None` の間は compile が止まる（`E0080`）。CI には入れない。値を書いた版で、その回の実行の承認の前に `cargo clippy` と `cargo build` を通す。
- worktree の下では firmware の cargo が上位の workspace を拾う。そのときは repository の外へ複製し、複製側の `firmware/esp32/Cargo.toml` の末尾へ `[workspace]` を足して build する。

### workspace との関係

`firmware/esp32` は root workspace から `exclude` している。firmware の manifest は `[workspace]` 節を持たないため、exclude を外すと firmware の build が壊れる。

firmware は `crates/deskcat-core` を path dependency で使う（[#915](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/915)）。この crate の `rust-version` は、host と ESP toolchain の両方を満たす下限にしてある。上げると firmware の build が compile の前に止まる。**`crates/deskcat-core/` を変えたら、host だけでなく ESP32 build も回す。**

### flash と serial monitor

ESP32 Flash / HIL profile の端末に限る。実機を駆動するので、[Hardware Safety Policy](../governance/hardware-safety-policy.md) の条件と、[ESP32 開発端末セットアップの「9. Flashへの移行」](../runbooks/esp32-development-machine-setup.md#9-flashへの移行) の前提を満たしてから行う。

```bash
espflash flash --monitor --port <port> --chip esp32 --non-interactive <ELF>
```

記録の範囲：製品 build の debug build、この1台の board とこの端末、`espflash` 4.5.0。判定は `Partial`（未達は、CI での再現、firmware の unit test、別の端末での再現、USB の抜き差しでの起動の再現）（[Version Record](version-records/2026-12-07-product-build-flash-native.md)）。
主張するのは書き込みと起動までで、周辺回路と servo は含まない。

- chip の識別は `esptool` で行う。`espflash` では代わりにならない（[ESP32 Rust Toolchain](esp32-rust-toolchain.md#chip-識別の満たし方)）。
- USB の抜き差しで電源を入れ直したあと firmware が定常状態に着くこと（`reset_reason=power_on`、3回）は、2026-08-29 に、8月に書き込んだ firmware で確かめた（今の製品 build ではない。[2026-08-29 追加検証](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records/2026-08-20-esp32-flash-boot-native.md#2026-08-29-追加検証usb-の抜き差しによる電源再投入)）。起動の出力そのもの（ROM の boot banner など）は取れない。host 側の serial port は USB の enumerate の後にしか無いためである。

## Raspberry Pi

**今の tree で Pi 上で確かめたコマンドは、`cargo build --locked -p deskcatd`（debug）だけである**（develop `72def39f`、Pi Zero W、2026-12-15。[Version Record](version-records/2026-12-15-product-build-window-native.md)）。ほかのコマンドは、Raspberry Pi Direct Build profile の端末で走らせる場合も、検証済みとして扱わない。

- 確かめた記録は、今は無い crate（`deskcat-serial`・`deskcat-protocol`。#903 で `apps/deskcatd` と `crates/deskcat-core` へ移した）についてのもので、`deskcat-serial` の `cargo build`・`cargo clippy`・`cargo test`、`deskcat-protocol` の `cargo test`（どれも `-p`）と、`cargo fmt --all -- --check` である（[Version Record](version-records/2026-08-17-pi-direct-build-native.md)）。
- `-p deskcatd` は Pi Zero W で `cargo build` した記録がある（移す前の tree、`libssl-dev` が要る。[EXP-027](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-027-pi-zero-wでdeskcatdを直接buildしhttps接続とsystemd-credentialと偽esp32での常駐を観察した)（2026-10-15〜2026-10-17））。clippy と test の記録は無い。
- Pi Zero W の使える memory は 426 MiB である。`-p` で 1 crate ずつ絞る。`--workspace` を一度に回したことは無い。
- 実際の serial port での ESP32 との通信は、2026-12-15 の窓で、この1台の Pi と1台の board の組で確かめた（結果は [firmware/esp32/README.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/firmware/esp32/README.md) の「現在の状態」）。

## 筐体の 3D モデル（OpenSCAD）

CAD（候補）profile の端末で、`hardware/enclosure/` にて実行する。Rust と ESP32 toolchain は要らない。

```bash
openscad -D 'PART="shell"' -o body-shell.stl body.scad
openscad -D 'PART="rear"'  -o body-rear.stl  body.scad
openscad -D 'PART="lid_test"' -o body-lid-test.stl body.scad
openscad -D 'PART="lid"' -o body-lid.stl body.scad
openscad -D 'PART="shell"' -o head-shell.stl head.scad
openscad -D 'PART="back"'  -o head-back.stl  head.scad
openscad -o /tmp/assembly.stl assembly.scad
```

検証：OpenSCAD 2021.01（[Version Record](version-records/2026-11-29-openscad-enclosure-container.md)）。最後の行は組んだ形の確かめで、出力の STL は使わない（`ECHO` の値と `assert` を見る）。
同じ入力から出しても STL の三角形の並びは毎回変わるので、file のハッシュは一致しない。STL の差分は形の変化を示さない。
ふたの溝の幅は、`params.scad` の `LID_GROOVE_PICK`（試し片で選んだ番号。`hardware/enclosure/README.md` の「ふたの留め具」）で決まる。Version Record が持つのは、その記録の commit での5つの STL と組んだ形の確かめだけで、試し片の行と、今の番号でのふたの行は含まない。この2行は、#1058 の検証の欄で確かめた（Version Record は無い）。
主張するのは STL の出力と `assert` が通ることまでで、印刷と現物への当て合わせは含まない。

## まだコマンドが無いもの

Raspberry Pi の実機試験（実際の serial port、ESP32 との通信）と HIL には、正式なコマンドが無い。runbook の手順を検証済みコマンドとして扱わない。
