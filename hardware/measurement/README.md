# 測定治具: 電源過渡の独立観測（`HW-TBD-034` 方式1）

`HW-TBD-034` は 2026-08-16 に**方式1（独立した外部観測）で決定済み**である。ここに置くのは、
その方式を成立させるための測定治具の source である。

**これは測定治具であって DeskCat firmware ではない。**Arduino は測定器であり開発端末ではないため、
[machine-profiles.md](../../docs/toolchains/machine-profiles.md) の profile は要さない
（デジタルテスターと同じ扱い）。`crates/` と `firmware/` には何も足していない。

**要件値・合格条件・測定結果はここへ書かない。**正本は次である。

- [power-budget.md](../../docs/hardware/power-budget.md) の `Sample rateとlog形式`、
  `手持ち候補に固有の制約: SRAMと取得方式`、`手持ち候補の現物識別`、
  `基準電圧が未解決である（設計上の論点）`、`5 V railをADCへ直結する条件`、
  `GND topology（測定前に必ず確定させる）`
- [hardware-bom.md](../../docs/hardware/hardware-bom.md) の `MEAS-01`、`MEAS-02`
- [tbd-register.md](../../docs/hardware/tbd-register.md) の `HW-TBD-034`

## 構成

| file | 役割 |
|---|---|
| `arduino-transient-logger/arduino-transient-logger.ino` | Arduino Uno R3 側。ADC を free running で回し、連続 streaming で PC へ流す |
| `arduino-vref-calibrate/arduino-vref-calibrate.ino` | Arduino Uno R3 側。基準電圧の校正用。AV<sub>CC</sub> 基準で内蔵 1.1 V を読む |
| `adc_stream_rate.py` | PC 側。実効 sample rate、取りこぼし、channel別の生値を集計する |
| `test_adc_stream_rate.py` | 合成した byte 列に対する parser の検証。**board を占有せずに回せる** |
| `rail_logger.py` | **Raspberry Pi 側。**`vcgencmd` を一定間隔で polling し、再起動をまたいで残る CSV へ追記する |

`adc_stream_rate.py` は **Python 3 の標準ライブラリだけ**を使う
（[#913](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/913)）。`pyserial` は導入しない。

## なぜ burst capture ではなく連続 streaming か

ATmega328P の SRAM は 2 KB であり、`Sample rateとlog形式` が定める burst capture の
buffer 長を満たせない。一方 **Arduino の USB は DeskCat の Protocol と無関係で測定に専有できる**ため、
ESP32 側が burst capture を採った理由がそもそも当てはまらない。詳細と帰結は
`手持ち候補に固有の制約: SRAMと取得方式` にある。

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

測定。

```bash
sg dialout -c 'python3 hardware/measurement/adc_stream_rate.py --port /dev/ttyACM0 --baud 1000000 --seconds 10'
```

生値を CSV へ出す場合。**取りこぼしか回線上の block 欠落があると既定では書かない**
（時刻の復元が曖昧になるため）。承知のうえで書くなら `--allow-drops` を付ける。
**その場合の時刻は近似である。**

```bash
sg dialout -c 'python3 hardware/measurement/adc_stream_rate.py --port /dev/ttyACM0 --baud 1000000 --seconds 10 --csv out.csv'
```

CSV の先頭には、**壁時計の anchor が `#` 行として入る。**別系統の log（Pi 上の polling log は
ISO8601、こちらは `micros()` 由来の相対時刻）と突き合わせるための対応点である。
**anchor は block を PC が受け取った時刻であり、sample した時刻ではない。**間には USB の遅延と
block 1 個ぶんの取得時間が入る。差の向きと大きさも同じ `#` 行に書く。

CSV は `.gitignore` で追跡対象から外している。保存場所が未確定のためである
（[development-foundation-plan.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/bfab51efa86da977e2a355c9345aea9dd6f5da66/docs/planning/development-foundation-plan.md)）。

## `rail_logger.py`（Pi 側）

Pi の software が動いていた区間の `get_throttled` と `measure_volts` を残す。
**Arduino 側の測定とは別系統であり、Pi の上で動かす。**

**Pi の上で、script を置いた場所から実行する**（`EXP-006` の時点では `/home/deskcat/`）。
repository の checkout から実行したことは確認していないため、以下は script 名のみで示す。

```bash
python3 rail_logger.py <出力file> --interval 1
```

- 各行ごとに `flush` と `os.fsync` を行う。**再起動をまたいでも直前の行が残る**
- `# session start` 行と `boot_id` 列で、boot の境界が読める。
  **正常終了なら `# session end` 行が付く。**この行の欠落は異常終了の印になる
- `get_throttled` の bit を解釈して合否を出さない。raw 値のまま残す
- **毎行 SD へ書く。測定窓の外で回し続けない**
- **この script は Pi から回収した実体をそのまま置いたものであり、引数の検証を持たない。**
  再利用するときは値（特に `--interval`）を確かめること

**この logger が答えられないこと**は Pi が完全に応答停止した後の状態と、
polling 間隔より短い過渡である。**`SBC-01`（Pi Zero W）には低電圧検出回路が無い**ため、
`under-voltage` 系の bit がこの品で立つことは期待できない
（正本は [power-budget.md](../../docs/hardware/power-budget.md) の `Pi Zero Wには低電圧検出が無い`）。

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
| `LOGGER_REF` | ADC の基準電圧（ADMUX の REFS1:0）。1 = AVCC（既定）、3 = 内部 1.1 V。**3 は `LOGGER_NCH` が 1 でも 2 でも使える**（全 channel で同じ基準で、channel の切り替えで基準は変わらない。2 channel のとき、各 channel の sample 間隔は 2 倍で、2 つの channel の読みには 1 変換ぶん〔ADC clock 125 kHz で約 104 µs〕の時間差が残る）。`DS40002061B` §24.5.2 は、基準を切り替えた後の最初の変換結果は不正確なことがあると述べる（2 channel のときは変換のたびに同じ REFS1:0 の値を書き直すだけで、基準の電圧源は切り替わらない。起動直後の変換は、PC 側が先頭の block を捨てる）。1.1 V 基準の実値は個体・AVCC・温度に紐づく（`EXP-002`、`EXP-005`）。**3 は、AREF の pin に外から電圧を加えないことが条件**（`DS40002061B` §24.5.2。外部の電圧を AREF に加えると、内部基準はその電圧と短絡する。ADMUX の REFS の説明も、AREF に外部の基準電圧を加えているとき内部基準は使えない、と書く。AREF の外付けのコンデンサは前提で、Table 24-3 の REFS1:0＝11 は `Internal 1.1V Voltage Reference with external capacitor at AREF pin`）。Uno R3 の回路図（`UNO-TH_Rev3e`）では、ATmega328P の AREF（21 番）は header の AREF の端子、テストパッド（TP_AREF）、100 nF（C4。GND へ）につながり、AVCC（20 番。L2 を経由）とは別の線である。**測定の前に、AREF の端子に何も挿さっていない（電圧を加える線が無い）ことを確かめる** |
| `LOGGER_BLOCK` | 1 block の sample 数。header 24 B に対する payload の割合を決める |

## 入力の配線（作業1）

`A0` → `3V3` pin、`A1` → `GND`。**抵抗は要らない。**どちらも入力範囲 0〜AV<sub>CC</sub> 内である。
`DeskCat` 側からは取らない（Arduino 自身の pin だけを使う）。

**2 channel の値を意図的に違えるのが要点である。**同電圧では、下に述べる channel 帰属の
1 変換遅れを取り違えても気付けない。

## block 形式

little endian。header は 24 B 固定。

| offset | size | field |
|---|---|---|
| 0 | 2 | magic `0xA5 0x5A` |
| 2 | 2 | block sequence（wrap する） |
| 4 | 4 | `taken`。ISR が取得した sample 数の累計（**捨てたぶんと、ring に滞留中のぶんを含む**） |
| 8 | 4 | `dropped`。ring が満杯で捨てた sample 数の累計 |
| 12 | 4 | `mark_us`。`mark_taken` の時点の `micros()` |
| 16 | 4 | `mark_taken` |
| 20 | 1 | この block の sample 数 |
| 21 | 1 | `pending`。**この block の sample を取り出す前の ring 滞留数** |
| 22 | 1 | cfg。bit0-2 = ADPS、bit3 = (channel 数 == 2)、bit4-5 = REFS1:0（01 = AVCC、11 = 内部 1.1 V。00 は基準を記録していない旧い版）、bit6-7 は 0 で予約。PC 側は bit4-5 を読み、実行時の表示と CSV の `#` 行（`# ADC基準(REFS1:0): …`）に残す（旧い版の記録〔bit4-5 が 00〕には、基準の行を足さない） |
| 23 | 1 | header 全 byte の XOR |

**`dropped` は 32 bit である。**baud 115200 の実測では10秒で約4万件に達したため、
16 bit では**約16秒で wrap**し、境界で差が0に見えて CSV の guard を誤って通す。

`pending` が要るのは、`taken` が ring 滞留分を含むためである。これが無いと
PC 側の収支（`taken の増分 = 届いた + 捨てた + ring滞留の増減 + 回線上の欠落`）が閉じず、
正常な測定に対して「不整合」を誤報しうる。CSV の時刻復元でも、
各 block の先頭 sample の取得 index を `taken - pending` として引き直すために使う。

payload は sample 数 × 2 B。各 sample は bit 0-9 が生 ADC 値、bit 10 が channel、
**bit 11-15 は 0 で予約**する。PC 側はこの予約 bit で framing の健全性を確認する。

## channel 帰属は 1 変換ぶん遅れる（`DS40002061B` §24.5.1）

Free Running mode では、ISR で `ADMUX` を書き換えても**次に上がる結果は「前の channel」のもの**である。

> Since the next conversion has already started automatically, the next result will reflect
> the previous channel selection. Subsequent conversions will reflect the new channel selection.

したがって sketch は「いま読んだ結果の channel」と「すでに飛行中の変換の channel」を別に保持し、
ISR で書く値はそのさらに次の変換に効く、として扱う。

**この段数が正しいかは実測で確かめる。**`A0` に `3V3`、`A1` に `GND` を入れたとき
`ch0 > ch1` になるはずで、逆なら段数が 1 つずれている。`adc_stream_rate.py` はこの判定を報告する。

## この治具が保証しないこと

- **`sample間` の未観測区間は残る。**連続 streaming にしても 0 にはならない。
  「電源過渡をすべて実測済み」とは扱わない（正本は
  `ESP32自身のADCは測定対象から独立していない`）
- **header の完全性検査は XOR であり CRC ではない。**同一 byte 位置で偶数回の bit 反転は見逃す。
  magic と予約 bit の検査を併用して補っているが、通信路の誤り検出を目的とした設計ではない
- **CSV の時刻は復元値である。**block header の `micros()` mark を anchor に、
  sample index から線形に補間している。**sample 毎の実測時刻ではない。**
  index は block ごとに `taken - pending` から引き直すため、回線上で block を失っても
  次の block で自己修復する。**ただし ISR が sample を捨てた場合は、
  取得 index と届いた sample の対応そのものが崩れる。**
  取りこぼしと回線上の block 欠落のどちらかがあれば、既定では CSV を書かない
- **`micros()` の wrap を跨ぐ長時間取得はできない。**`micros()` は約 4295 秒
  （約71.6分）で wrap し、それを跨ぐと Arduino 時計基準の rate と CSV の時刻を復元できない。
  `--seconds` は 4000 未満に制限してあり、超える取得では Arduino 時計基準の rate を出さず
  CSV も書かない（判定には wrap しない PC の単調時計を使う）
- **基準電圧の校正は別作業である。**ADC は基準電圧に対する割合を返すので、
  生値のままでは絶対電圧の閾値と照合できない（正本は `基準電圧が未解決である（設計上の論点）`）。
  **電圧へ戻すときの分母は 1024 である。**§24.7 が `ADC = (V_IN * 1024) / V_REF` と定めている。
  慣習的に使われる 1023 ではない
- **DeskCat 側へ接続する場合は GND topology の確定が先である。**star point 構成を崩すと
  全 ADC 値がずれる。PC の GND が経路へ入る影響も別に評価する
