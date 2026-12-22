# ハードウェア設計データ

このディレクトリは編集可能な図面を置く。型番、GPIO、抵抗値、電源条件、安全制限、実験結果の正本は [`docs/hardware/`](../docs/hardware/README.md) にある。

- **配線を変える PR は、同じ PR で KiCad 回路図とブレッドボード配線図も更新する。**ブレッドボードの配置は [`breadboard-rebuild/generate.py`](breadboard-rebuild/generate.py) のデータで変え、生成し直して `breadboard/layout.svg` へ写す。生成物か写しが一致しない PR は CI（`Wiring figure sync`）が落とす。この検査は KiCad 回路図を見ない。論理接続が変わる場合の回路図の更新は人が行う。
- **図は最終的な配線を描く。測定のためだけの一時配線は描かない。**
- 図と正本が食い違う場合は変更を止めて照合する。図を、実機の電源・安全の確認や、UART と LED を同時に接続・通電した証拠として使わない。

| データ | 対象と状態 |
| --- | --- |
| [`deskcat.kicad_pro`](deskcat.kicad_pro)、[`deskcat.kicad_sch`](deskcat.kicad_sch) | 論理回路。信号の側と、`PROTO-02` の電源の経路（未実装の計画）。抵抗の `Value` は値の正本文書名を示す（`R19` だけは下の`残っている TBD と、閉じた項目`）。symbol は [`DeskCat.kicad_sym`](DeskCat.kicad_sym) |
| [`universal-board/`](universal-board/plan.md)、[`deskcat.kicad_pcb`](deskcat.kicad_pcb) | `PROTO-02`（電源の基板）の**実装の計画（未実装）。完成図ではない。**正本は `deskcat.kicad_pcb` で、図は KiCad と `universal-board/render_view.py` が書く派生物、`plan.md` は凡例・向き・測る所である。[#405](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/405) のはんだ付けはこの計画に従い、付けた後に現物と照合して完成図にする。GND の star point の規則は `check_star_point.py` が確かめる。footprint は [`DeskCat.pretty/`](DeskCat.pretty) |
| [`overview/`](overview/wiring-table.md) | 最終形の全体の配線のつながり。位置は胴の中の位置関係だけで、寸法は表さない。`generate.py` が、回路図から書き出した netlist（[`deskcat-netlist.xml`](overview/deskcat-netlist.xml)。回路図を変えたら `kicad-cli sch export netlist` で書き出し直す）と `breadboard-rebuild/generate.py` のデータから `layout.svg` と `wiring-table.md` を生成し、図の線と netlist が合うことを検査する。#18 の試験だけの物は描かない |
| [`breadboard/layout.svg`](breadboard/layout.svg)、[`breadboard-rebuild/`](breadboard-rebuild/README.md) | 今のブレッドボードの配線。`layout.svg` と結線表 [`wiring-table.md`](breadboard-rebuild/wiring-table.md) は `generate.py` のデータから生成する。柔らかい線の色と穴は結線表が正である |
| [`bench-18/`](bench-18/wiring-table.md) | #18 の窓と段1の servo 電源の経路の bench の図（#18 の試験の間だけの配線）。正本は `generate.py` のデータで、結線表と `layout.svg` はそこから生成する。**#405 の図とは別物で、`breadboard/layout.svg` は置き換えない。** |
| [`wokwi/esp32-boot-pulls/diagram.json`](wokwi/esp32-boot-pulls/diagram.json) | 起動時 GPIO と外部 pull の初期評価用。全機器をシミュレーションした構成ではない |

- Pi との UART の信号線をつないでよい条件は、[GPIO Assignment](../docs/hardware/gpio-assignment.md) の`信号線をつないでよい条件`を毎回参照する。
- `.kicad_pcb` は既製のユニバーサル基板の上の配置の計画であり、工場へ出す基板ではない（Gerber 等は作らない）。
- 回路図・基板ファイル・部品の library は1つの KiCad project である。回路図と基板の食い違いは `kicad-cli pcb drc --schematic-parity hardware/deskcat.kicad_pcb` が検出する。
- KiCad の個人設定（`*.kicad_prl`）とバックアップは [`.gitignore`](.gitignore) で Git に入れない。写真と地図の画像も Git に入れない。大きな製造用生成物、vendor binary、第三者文書は、追跡方法とライセンスを決めずに追加しない。

## 回路図の pin 番号

- `MCU-01` の header 番号（`J2-*`・`J3-*`）は、[GPIO Assignment](../docs/hardware/gpio-assignment.md) の`公式回路図revision`行（Espressif の ESP32-DevKitC V4 公式回路図と、現物の silk の照合）による。`GPIO34`（`TOUCH-IRQ`）の `J2-5` は、同行の左列の5番目が `34` であることと、公式回路図（`esp32_devkitc_v4-sch.pdf`、sha256 `92961687b5fac64b8870ddc2f5e8528351e515b6cafd49e7d1bba4fb974a7349`）の `J2` の pin 5 が `IO34` であることの両方で確かめた（2026-11-15）。
- `ENV-01` の pin 番号 1〜6 は、[AE-BME280 製品説明書](https://akizukidenshi.com/goodsaffix/AE-BME280_manu_v1.1.pdf)（v1.1、sha256 `903c2e49064f279ff2738391ca6beb24a70a3d91a4e2118621381faef66a1e76`）の`ピン番号と機能`（1 `VDD`、2 `GND`、3 `CSB`、4 `SDI`、5 `SDO`、6 `SCK`）による。pin 3（`CSB`）は module の上の `J3` で `VDD` へつなぐため、回路図では線を引いていない（netlist では未接続の pin になる）。
- `ACCEL-01`（秋月 M-06724）は、製造元の pin 番号が無い。商品ページは 404 で、module の資料が無い（[Sensor Datasheet Notes](../docs/hardware/sensor-datasheet-notes.md) の`module boardの値（秋月 M-06724）`）。**回路図の pin 番号には、header の silk の表記（`Vs`、`GND`、`SCL`、`SDA`、`CS`、`SDO`、`INT1`、`INT2`、`VDD`）をそのまま使った。**silk の表記は module の上で1つずつ違うので、どの端子かは一意に決まる。header の並び順に番号を振ることはしない（端からの順序の資料が無い）。

## KiCad の ERC

2026-11-23 に、KiCad 8.0.9 の `kicad-cli` で ERC を実行した（[Version Record](../docs/toolchains/version-records/2026-11-23-kicad-pcb-native-linux.md)）。**Errors 0、Warnings 168** である。警告は、pin と wire の端が接続の grid の外にある（`endpoint_off_grid`）148件と、KiCad 標準 library `Device` が実行した環境に入っていない（`lib_symbol_issues`、記号は回路図に埋め込み済み）20件で、どちらも接続を変えるものではない。基板ファイルの DRC（`kicad-cli pcb drc --schematic-parity --severity-all`）は、違反 0、未接続 0、回路図との食い違い 0 だった。

**この ERC が保証しないこと：**symbol の pin はすべて passive なので、出力どうしの衝突のような pin の種別の検査は効かない。GUI の窓での表示は確かめていない。描画は作業セッション（AI）が画像にして確かめ、**人は見ていない。**

## Wokwi と Fritzing

**Wokwi は、外部 pull の論理接続の評価にだけ使う**（`esp32-boot-pulls/` のまま広げない）。boot mode は再現されないので、strapping pin の起動挙動は確かめられず、起動の安全の確認には使わない。抵抗の `value` は正本の写しなので、値の変更時は正本と同じ PR で照合する。**Fritzing は採らない。**試した結果と採否の理由は[当時の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/59283d8a09606a87664814f334f9cc5a7ba4c280/hardware/README.md#wokwi-と物理図の評価)にある。

## 残っている TBD と、閉じた項目

- `PROTO-02` の現物：はんだ付けと、現物との照合・完成図の記録は #405 が持つ。計画の`測る所`（[`plan.md`](universal-board/plan.md) の M1〜M8。M1・M3・M5 は決めて閉じた）は、まだ測っていない。
- **LCD の信号線と touch の線（2026-10-31 の組み直し後）：**導通は電源2本と短絡だけを測った（EXP-052）。`CS`・`DC`・`SDI`・`SCK`・`LED` は、組み直し後の製品 build で LCD が描かれた記録（EXP-062 など）で動作を確かめた。**`RESET`（`display.rs` は SWRESET を送るので、描画だけでは線の有無を断定できない）、`SDO`（製品 build は読まない）、`T_DO`・`T_CS`（組み直し後の窓で使った build は touch を読まない `no-touch-487`。既定の製品 build は読む）、`T_IRQ`（製品 build は既定も `no-touch-487` も読まない。`touch.rs`）は、組み直し後の確認が無い。**#512 の受け入れ条件は導通の実測を求めておらず、LCD の touch を使う作業が出たとき、その作業の窓で1本ずつ確かめる。
- **ESP32 の 5 V 入力（`J8`）と LCD の VCC：**未決の項目は [`overview/wiring-table.md`](overview/wiring-table.md) の T2・T3 にある。T3 が決まるまで J8 から ESP32 へ給電しない（条件は [power-budget.md](../docs/hardware/power-budget.md) の`案Bを採る条件`）。
- **回路図の `R19`（サーボ信号の直列抵抗）：**`Value` は現在組んである値（出所は [EXP-028](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-028-sg90の初回のサーボ動作の試み測定用buildジャンパー線の接続2回試みた)。ブレッドボードでは結線表の `R6`）である。**設計値の正本ではない。**
- **`ENV-01` の `CSB`–`VDD` はんだジャンパ `J3` の導通：測らずに閉じた（2026-11-15）。**はんだ付け済みの記録（[EXP-014](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-014-env-01bme280のj3はんだジャンパの実施記録)）と、起動で BME280 が I2C で読めたことによる。測定値は無い。`J3` は安全要件の5項目に効かない（切れて起きるのは、I2C で `ENV-01` が応答しなくなることである）。
