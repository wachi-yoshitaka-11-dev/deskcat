# 測定治具: 電源過渡の独立観測（`HW-TBD-034` 方式1）

`HW-TBD-034` の方式1（独立した外部観測）に使う測定治具の source である。
**DeskCat firmware ではない。**Arduino は測定器であり開発端末ではないため、
[machine-profiles.md](../../docs/toolchains/machine-profiles.md) の profile は要さない。

**要件値・合格条件・測定結果・取得方式の理由はここへ書かない。**正本は
[power-budget.md](../../docs/hardware/power-budget.md)、[hardware-bom.md](../../docs/hardware/hardware-bom.md) の `MEAS-01`・`MEAS-02`、
[tbd-register.md](../../docs/hardware/tbd-register.md) の `HW-TBD-034` である。

## 構成

| file | 役割 |
|---|---|
| `arduino-transient-logger/arduino-transient-logger.ino` | Arduino Uno R3 側。ADC を free running で回し、連続 streaming で PC へ流す |
| `arduino-vref-calibrate/arduino-vref-calibrate.ino` | Arduino Uno R3 側。基準電圧の校正用。AV<sub>CC</sub> 基準で内蔵 1.1 V を読む |
| `adc_stream_rate.py` | PC 側。実効 sample rate、取りこぼし、channel別の生値を集計する |
| `test_adc_stream_rate.py` | 合成した byte 列に対する parser の検証。**board を占有せずに回せる** |
| `rail_logger.py` | **Raspberry Pi 側。**`vcgencmd` を一定間隔で polling し、再起動をまたいで残る CSV へ追記する |

`adc_stream_rate.py` は **Python 3 の標準ライブラリだけ**を使う。`pyserial` は導入しない。
block 形式は `arduino-transient-logger.ino` の `send_block` と `adc_stream_rate.py` の parser が持つ。

## 前提

- 実機 Linux（[#913](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/913)）
- `arduino-cli` と `arduino:avr` core。導入した版は Version Record へ記録する
- serial device を開ける権限。`dialout` group へ追加したうえで、**再 login していない session では
  `sg dialout -c '...'` で包む**

```bash
sg dialout -c 'PATH="$HOME/.local/bin:$PATH" arduino-cli board list'
```

## 使い方

compile（board 不要）。

```bash
arduino-cli compile --fqbn arduino:avr:uno --warnings all hardware/measurement/arduino-transient-logger
```

parser の自己 test（board 不要）。

```bash
python3 hardware/measurement/test_adc_stream_rate.py
```

upload。**port は環境依存なので固定値を document へ書かない。**`arduino-cli board list` で確かめる。

```bash
sg dialout -c 'PATH="$HOME/.local/bin:$PATH" arduino-cli upload --fqbn arduino:avr:uno --port /dev/ttyACM0 hardware/measurement/arduino-transient-logger'
```

測定。生値を CSV へ出すときは `--csv out.csv` を足す。

```bash
sg dialout -c 'python3 hardware/measurement/adc_stream_rate.py --port /dev/ttyACM0 --baud 1000000 --seconds 10'
```

- **取りこぼしか回線上の block 欠落があると、既定では CSV を書かない**（時刻の復元が曖昧になるため）。
  承知のうえで書くなら `--allow-drops` を付ける。**その場合の時刻は近似である。**
- CSV の先頭の `#` 行は、別系統の log と突き合わせるための壁時計の anchor である。**block を PC が受け取った時刻であり、sample した時刻ではない。**
- `--seconds` は 4000 未満に制限してある（`micros()` の wrap を跨ぐと時刻を復元できない）。
- 大容量の計測データは repo に入れない（`.gitignore`）。

## `rail_logger.py`（Pi 側）

Pi の software が動いていた区間の `get_throttled` と `measure_volts` を残す。
**Arduino 側の測定とは別系統であり、Pi の上で、script を置いた場所から実行する。**

```bash
python3 rail_logger.py <出力file> --interval 1
```

- **毎行 SD へ書く。測定窓の外で回し続けない**
- `# session end` 行の欠落は異常終了の印になる
- **引数の検証を持たない。**再利用するときは値（特に `--interval`）を確かめること
- Pi が完全に応答停止した後の状態と、polling 間隔より短い過渡は分からない。`SBC-01`（Pi Zero W）には低電圧検出回路が無いため、
  `under-voltage` 系の bit は期待できない（正本は [power-budget.md](../../docs/hardware/power-budget.md) の `Pi Zero Wには低電圧検出が無い`）

### parameter を振る

sketch 側は compile 時定数である。`arduino-cli` から上書きする。

```bash
arduino-cli compile --fqbn arduino:avr:uno --build-property compiler.cpp.extra_flags="-DLOGGER_BAUD=500000 -DLOGGER_ADPS=6 -DLOGGER_NCH=1" hardware/measurement/arduino-transient-logger
```

| 定数 | 意味 |
|---|---|
| `LOGGER_BAUD` | UART の baud。**PC 側の `--baud` と一致させる** |
| `LOGGER_ADPS` | ADPS2:0。ADC clock = F_CPU / 2^ADPS。`DS40002061B` §24.4 は最大分解能に 50〜200 kHz を要求する |
| `LOGGER_NCH` | 1 または 2。2 のとき `A0` と `A1` を交互に読む |
| `LOGGER_REF` | ADC の基準電圧（ADMUX の REFS1:0）。1 = AVCC（既定）、3 = 内部 1.1 V。**3 は、AREF の pin に外から電圧を加えないことが条件**（`DS40002061B` §24.5.2。加えると、内部基準はその電圧と短絡する）。**測定の前に、AREF の端子に何も挿さっていない（電圧を加える線が無い）ことを確かめる。**1.1 V 基準の実値は個体・AVCC・温度に紐づく |
| `LOGGER_BLOCK` | 1 block の sample 数 |

## 入力の配線（作業1）

`A0` → `3V3` pin、`A1` → `GND`。抵抗は要らない。`DeskCat` 側からは取らない（Arduino 自身の pin だけを使う）。
2 channel の値を意図的に違え、`ch0 > ch1` になることで channel の帰属（`DS40002061B` §24.5.1 の 1 変換の遅れ）を確かめる。
`adc_stream_rate.py` がこの判定を報告する。

## この治具が保証しないこと

- **`sample間` の未観測区間は残る。**「電源過渡をすべて実測済み」とは扱わない（正本は power-budget.md の
  `ESP32自身のADCは測定対象から独立していない`）
- **CSV の時刻は復元値である。**sample 毎の実測時刻ではない
- **基準電圧の校正は別作業である。**生値のままでは絶対電圧の閾値と照合できない（正本は power-budget.md の
  `基準電圧が未解決である（設計上の論点）`）。**電圧へ戻すときの分母は 1024 である**（§24.7）
- **DeskCat 側へ接続する場合は GND topology の確定が先である**（power-budget.md の `GND topology（測定前に必ず確定させる）`）。
  star point 構成を崩すと全 ADC 値がずれる。PC の GND が経路へ入る影響も別に評価する。
  5 V rail をつなぐ条件は、同文書の `5 V railをADCへ直結する条件` が持つ
