# Version Records

実際の開発端末で確かめた環境の記録を置く。様式と判定語は [Version Record Template](../version-record-template.md) が正本である。
今の版の記録は次の表のとおりである。

| 記録 | Profile | 判定 | 検証日 |
|---|---|---|---|
| [製品 build の窓の書き込みと Pi の deskcatd の build (実機 Linux x86_64・Raspberry Pi Zero W)](2026-12-15-product-build-window-native.md) | ESP32 Build・ESP32 Flash / HIL・Raspberry Pi Direct Build（host の検査を含む） | `Partial` | 2026-12-15 |
| [製品 build の検査・build・書き込み・起動 (実機 Linux x86_64)](2026-12-07-product-build-flash-native.md) | ESP32 Build・ESP32 Flash / HIL（host の検査を含む） | `Partial` | 2026-12-07 |
| [Raspberry Pi Direct Build (実機 Raspberry Pi Zero W)](2026-08-17-pi-direct-build-native.md) | Raspberry Pi Direct Build | `Partial` | 2026-08-26 |
| [回路図の注記と netlist の書き出し (container)](2026-12-01-kicad-netlist-container.md) | Docs / Review＋KiCad | `Partial` | 2026-12-01 |
| [筐体の 3D モデルの STL の出力 (container)](2026-11-29-openscad-enclosure-container.md) | CAD（候補） | `Partial` | 2026-11-29 |

次の3本は、前の版の記録の案内だけを持つ（指す文書をすべて直した後に消す）：`2026-08-06-esp32-build-linux.md`、`2026-08-20-esp32-flash-boot-native.md`、`2026-11-23-kicad-pcb-native-linux.md`。前の記録の全文は、[消す直前の commit](https://github.com/wachi-yoshitaka-11-dev/deskcat/tree/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records) で読める。

## 規則

- 1つの記録は、1台の端末と、その端末が担う profile に対応させる。ある端末の記録を、別の端末の根拠にしない。
- 秘密情報、個人名、端末名、個人の絶対 path、USB serial を記録しない。log の home directory の path は `<home>` などへ置き換える。
- 証拠の file を Markdown 以外の拡張子で置かない（`docs/` の下は Markdown だけが公開の対象である）。log は記録の本文へ埋め込む。
