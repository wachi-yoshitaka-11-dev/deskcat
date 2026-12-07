# Version Records

実際の開発端末で確認した環境記録を置く。様式は [Version Record Template](../version-record-template.md) に従う。

## 記録一覧

file 名と Record ID は初回検証日で固定し、以後の再検証でも変更しない。最新の検証日時は各記録の `最終有効な検証日時` を参照する。

| 記録 | Profile | 判定 | 初回検証日 | 最終検証日 |
|---|---|---|---|---|
| [ESP32 Build (Linux x86_64)](2026-08-06-esp32-build-linux.md) | ESP32 Build | `Partial` | 2026-08-06 | 2026-10-14 |
| [ESP32 Build (CI)](2026-08-10-esp32-build-ci.md) | CI | `Partial` | 2026-08-10 | 2026-08-10 |
| [Host Rust Development (Linux x86_64)](2026-08-10-host-rust-linux.md) | Host Rust Development | `Verified` | 2026-08-10 | 2026-08-10 |
| [Host Rust Development (実機 Linux x86_64)](2026-08-15-host-rust-native-linux.md) | Host Rust Development | `Verified` | 2026-08-15 | 2026-08-15 |
| [ESP32 Build (実機 Linux x86_64)](2026-08-15-esp32-build-native-linux.md) | ESP32 Build | `Partial` | 2026-08-15 | 2026-08-15 |
| [host workspace format／lint／test (CI)](2026-08-15-host-rust-ci.md) | CI | `Verified` | 2026-08-15 | 2026-08-16 |
| [Raspberry Pi Direct Build (実機 Raspberry Pi Zero W)](2026-08-17-pi-direct-build-native.md) | Raspberry Pi Direct Build | `Partial` | 2026-08-17 | 2026-08-26 |
| [ESP32 Flash / HIL (実機 Linux x86_64)](2026-08-20-esp32-flash-boot-native.md) | ESP32 Flash / HIL | `Partial` | 2026-08-20 | 2026-08-25 |
| [ESP32 Build 既定構成＋bringup-display-13 (実機 Linux x86_64)](2026-09-26-esp32-build-bringup-display-13-native-linux.md) | ESP32 Build | `Partial` | 2026-09-26 | 2026-09-26 |
| [ESP32 Build deskcat-servoの共有 (実機 Linux x86_64)](2026-09-29-esp32-build-servo-limiter-native-linux.md) | ESP32 Build | `Partial` | 2026-09-29 | 2026-10-04 |
| [#522 Cloud Speech Host Rust (VM)](2026-10-14-cloud-speech-host-vm.md) | Host Rust Development | `Verified`（hostのみ） | 2026-10-14 | 2026-10-14 |
| [#16 BME280 firmware (VM)](2026-10-16-env-16-vm.md) | ESP32 Build | `Partial` | 2026-10-16 | 2026-10-16 |
| [#15 ADXL345 sample firmware (実機 Linux x86_64)](2026-10-17-accel-15-native-linux.md) | ESP32 Build | `Partial` | 2026-10-17 | 2026-10-20 |
| [#512 KiCad の読み込みと ERC (VM)](2026-11-15-kicad-erc-vm.md) | Docs / Review＋KiCad | `Partial` | 2026-11-15 | 2026-11-15 |
| [#512 PROTO-02 の基板ファイルの更新と DRC (実機 Linux x86_64)](2026-11-23-kicad-pcb-native-linux.md) | Docs / Review＋KiCad | `Partial` | 2026-11-23 | 2026-11-24 |
| [#829 筐体の 3D モデルの STL の出力 (container)](2026-11-29-openscad-enclosure-container.md) | CAD（候補） | `Partial` | 2026-11-29 | 2026-11-29 |
| [#862 回路図の注記と netlist の書き出し (container)](2026-12-01-kicad-netlist-container.md) | Docs / Review＋KiCad | `Partial` | 2026-12-01 | 2026-12-01 |
| [#903 製品 build の書き込みと起動 (実機 Linux x86_64)](2026-12-07-product-build-flash-native.md) | ESP32 Build・ESP32 Flash / HIL | `Partial` | 2026-12-07 | 2026-12-07 |

**同じ profile の記録も、端末・日時・対象作業を区別する。**`2026-08-06`と`2026-08-10`は VM 上、
`2026-08-15`の2件は実機で取得した。`2026-10-16`の #16 記録は VM 上の当該差分に限る。
`Container / VM / native:`と対象が異なるため、下の規則に従い別記録としている。
**片方をもう片方の根拠にしない。**

`2026-08-15`の2件は同じ端末だが profile が違うため、これも別記録である。

CI の記録は開発端末の記録を置き換えない。**別環境で再現したことの記録**であり、
[ESP32 Rust Toolchain](../esp32-rust-toolchain.md) の確定条件のうち
「別の開発端末または clean environment で再現した」に対応する。
host workspace 側も同じ位置づけで、`2026-08-15-host-rust-ci` が開発端末の 2 記録を再現している。

## 規則

- 一つの記録は、一台の端末と一つの profile に対応させる。ある端末の成功記録を、別端末や別 profile の根拠にしない。
- **判定語とその選び方は [Version Record Template](../version-record-template.md) の「判定」節が正本である。**値も規則もここへ再掲しない。
- 秘密情報、個人名、端末名、個人の絶対 path、USB serial を記録しない。build log を載せる場合は、home directory の path を `<home>` のような表記へ置換する。
- Markdown 以外の拡張子で証拠 file を置かない。`docs/` 配下は Markdown だけが公開対象であり、それ以外は未公開として報告される。log は記録本文へ埋め込む。
