# 測定治具: 電源過渡の独立観測（`HW-TBD-034` 方式1）

[HW-TBD-034](../../docs/hardware/tbd-register.md#hw-tbd-034) の方式1（独立した外部観測）に使う測定治具の source である。**DeskCat firmware ではない。**
要件値・合格条件・測定結果は [power-budget.md](../../docs/hardware/power-budget.md)、部品は [hardware-bom.md](../../docs/hardware/hardware-bom.md) の `MEAS-01`・`MEAS-02` が持つ。
Arduino は測定器なので、[machine-profiles.md](../../docs/toolchains/machine-profiles.md) の profile は要さない。

各 file の役割、実行の command、定数は、それぞれの冒頭が持つ。

## 前提

- 実機 Linux（[#913](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/913)）
- `arduino-cli` と `arduino:avr` core。導入した版は Version Record へ記録する
- serial device を開ける権限。`dialout` group へ追加したうえで、**再 login していない session では
  `sg dialout -c '...'` で包む**
- port は環境依存なので固定値を document へ書かない。`arduino-cli board list` で確かめる
- 大容量の計測データは repo に入れない（`.gitignore`）

**`LOGGER_REF` を 3（内部 1.1 V 基準）にするときは、測定の前に、AREF の端子に何も挿さっていない（電圧を加える線が無い）ことを確かめる。**
外から電圧を加えると、内部基準はその電圧と短絡する（`DS40002061B` §24.5.2）。1.1 V 基準の実値は個体・AVCC・温度に紐づく。

## `rail_logger.py`（Pi 側）

- **毎行 SD へ書く。測定窓の外で回し続けない**
- `# session end` 行の欠落は異常終了の印になる
- **引数の検証を持たない。**再利用するときは値（特に `--interval`）を確かめること
- `SBC-01`（Pi Zero W）には低電圧検出回路が無いため、`under-voltage` 系の bit は期待できない

## 入力の配線（作業1）

`A0` → `3V3` pin、`A1` → `GND`。抵抗は要らない。`DeskCat` 側からは取らない（Arduino 自身の pin だけを使う）。
`ch0 > ch1` になることで、channel の帰属を確かめる（`adc_stream_rate.py` が報告する）。

## この治具が保証しないこと

CSV の時刻のほかは、[power-budget.md](../../docs/hardware/power-budget.md) の `測定計画` が正本である。

- **`sample間` の未観測区間は残る。**「電源過渡をすべて実測済み」とは扱わない
- **CSV の時刻は復元値である。**sample 毎の実測時刻ではない
- **基準電圧の校正は別作業である。**生値のままでは絶対電圧の閾値と照合できない
- **DeskCat 側へ接続する場合は `GND topology` の確定が先である。**PC の GND が経路へ入る影響も別に評価する。
  5 V rail は、`測定計画` の条件を満たすまで直結しない
