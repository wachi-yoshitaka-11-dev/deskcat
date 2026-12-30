# ハードウェア設計データ

このディレクトリは編集可能な図面を置く。型番、GPIO、抵抗値、電源条件、安全制限、実験結果の正本は [`docs/hardware/`](../docs/hardware/README.md) にある。

- **配線を変える PR は、同じ PR で KiCad 回路図とブレッドボード配線図も更新する。**ブレッドボードの配置は [`wiring/breadboard-rebuild/generate.py`](wiring/breadboard-rebuild/generate.py) のデータで変え、生成し直す。生成物が一致しない PR は CI（`Wiring figure sync`）が落とす。この検査は KiCad 回路図を見ない。
- **測定のためだけの一時配線は、図に描かない。**
- 図と正本が食い違う場合は変更を止めて照合する。図を、実機の電源・安全の確認や、UART と LED を同時に接続・通電した証拠として使わない。

| データ | 対象と状態 |
| --- | --- |
| [`deskcat.kicad_pro`](kicad/deskcat.kicad_pro)、[`deskcat.kicad_sch`](kicad/deskcat.kicad_sch) | 論理回路。信号の側と、`PROTO-02` の電源の経路（未実装の計画）。抵抗の `Value` は値の正本文書名を示す（`R19` だけは下の節）。symbol は [`DeskCat.kicad_sym`](kicad/DeskCat.kicad_sym) |
| [`power-board/`](power-board/plan.md)、[`deskcat.kicad_pcb`](kicad/deskcat.kicad_pcb) | `PROTO-02`（電源の基板）の**実装の計画（未実装）。完成図ではない。**工場へ出す基板ではない（Gerber 等は作らない）。footprint は [`DeskCat.pretty/`](kicad/DeskCat.pretty) |
| [`wiring/overview/`](wiring/overview/wiring-table.md) | 最終形の全体の配線のつながり。寸法は表さない。入力、検査、回路図を変えたときの netlist の書き出し直しは、[`generate.py`](wiring/overview/generate.py) の冒頭が持つ |
| [`wiring/breadboard-rebuild/`](wiring/breadboard-rebuild/README.md) | ブレッドボードの今の配線。柔らかい線の色と穴は結線表 [`wiring-table.md`](wiring/breadboard-rebuild/wiring-table.md) が正である |
| [`wiring/bench-18/`](wiring/bench-18/wiring-table.md) | #18 の窓と段1の servo 電源の経路の bench の図（#18 の試験の間だけの配線）。`generate.py` のデータから生成する。**`wiring/breadboard-rebuild/layout.svg` は置き換えない。** |

- Pi との UART の信号線をつないでよい条件は、[GPIO Assignment](../docs/hardware/gpio-assignment.md) の`信号線をつないでよい条件`を毎回参照する。
- 写真と地図の画像は Git に入れない。大きな製造用生成物、vendor binary、第三者文書は、追跡方法とライセンスを決めずに追加しない。

## 回路図の pin 番号

- `MCU-01` の header 番号（`J2-*`・`J3-*`）は、[GPIO Assignment](../docs/hardware/gpio-assignment.md) の`公式回路図revision`行による（回路図の PDF は sha256 `92961687b5fac64b8870ddc2f5e8528351e515b6cafd49e7d1bba4fb974a7349`）。
- `ENV-01` の pin 番号 1〜6 は、[AE-BME280 製品説明書](https://akizukidenshi.com/goodsaffix/AE-BME280_manu_v1.1.pdf)（v1.1、sha256 `903c2e49064f279ff2738391ca6beb24a70a3d91a4e2118621381faef66a1e76`）の`ピン番号と機能`による。pin 3（`CSB`）は module の上の `J3` で `VDD` へつなぐため、回路図では線を引いていない（netlist では未接続の pin になる）。
- `ACCEL-01`（秋月 M-06724）は、製造元の pin 番号も端からの順序の資料も無い。**回路図の pin 番号には、header の silk の表記（[Sensor Datasheet Notes](../docs/hardware/sensor-datasheet-notes.md) の`module boardの値（秋月 M-06724）`）をそのまま使い、並び順に番号を振らない。**

## KiCad の ERC

ERC と DRC の結果は [`plan.md`](power-board/plan.md) の`データの形式と正本`に、警告の内訳は [Version Record](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/toolchains/version-records/2026-12-01-kicad-netlist-container.md) にある。

**この ERC が保証しないこと：**symbol の pin はすべて passive なので、出力どうしの衝突のような pin の種別の検査は効かない。GUI の窓での表示は確かめていない。描画は作業セッション（AI）が画像にして確かめ、**人は見ていない。**

## 残っている TBD と、閉じた項目

- **LCD の信号線と touch の線（2026-10-31 の組み直し後）：**この行の記録は 2026-12-15 までの物で、その後に LCD を新しい頭へ付け替えた（日は未確認。線は、LCD の側からも小さいブレッドボードの側からも抜いていない：所有者の申告、2026-12-25、[記録](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18#issuecomment-8068193854)）。今の線は、まだ配線表と照らしていない。導通を測ったのは電源2本と短絡だけである（[EXP-052](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md)。ほかの番号も同じ記録）。`CS`・`DC`・`SDI`・`SCK`・`LED` は LCD が描かれたこと（EXP-062 など）で、`T_CLK`・`T_DIN`・`T_DO` は撫でを読めたこと（#903 のコメント）で確かめた。`T_CS` もつながっていた見込みである（受け口までの線だけが切れて Low に落ちた場合は除けない）。**`RESET`・`SDO`・`T_IRQ` は、組み直し後の確認が無い**（`RESET` は、`display.rs` が SWRESET を送るので、描画だけでは線の有無を断定できない）。この3本は [`HW-TBD-043`](../docs/hardware/tbd-register.md) が持つ。
- **回路図の `R19`（サーボ信号の直列抵抗）：**`Value` は現在組んである値（ブレッドボードの `R6`。出所は [wiring/breadboard-rebuild/README.md](wiring/breadboard-rebuild/README.md#値と並びの出所)）で、**設計値の正本ではない。**
- **`ENV-01` の `CSB`–`VDD` はんだジャンパ `J3` の導通：測らずに閉じた**（所有者の承認、2026-12-25、PM のセッション）。根拠は、はんだ付け済みの記録（EXP-014）と、BME280 が I2C で読めたことである。
