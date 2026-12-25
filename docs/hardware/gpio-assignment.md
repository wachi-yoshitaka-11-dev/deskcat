# GPIO Assignment

> 正本とする情報: ESP32 boardのpin割り当て

GPIO割り当ての完了と、実機接続・サーボ出力の許可は別の判断である。残る`TBD`は、`ADC-5V`の分圧を`HW-TBD-008`が、`DISP-01`のlogic IOの電圧と信号の線を`HW-TBD-043`が、UARTの回り込みを`HW-TBD-036`が持つ（[台帳](tbd-register.md)）。
サーボ出力の有効化は[専用gate](servo-safety-limits.md#サーボ出力を有効化してよい条件)に従う。
Firmwareのpin定数は、この文書と同期させる。

## Board識別情報

| 項目 | 値 | 根拠 |
|---|---|---|
| Board family | ESP-WROOM-32D開発ボード（秋月電子 M-13628）。Espressif ESP32-DevKitC V4 wide版（38pin、flash pin露出タイプ）のpin配置に相当 | [hardware-bom.md](hardware-bom.md) MCU-01、現物写真、基板裏面silk「`ESP32_DevKitc_V4`」 |
| 正確なboard revision | 基板自体にrevision表示なし | 現物確認済み |
| 公式回路図revision | [ESP32-DevKitC V4公式回路図](https://dl.espressif.com/dl/schematics/esp32_devkitc_v4-sch.pdf)（title block `ESP32_DevKitc_V4`、2017-12-06）を番号の正とする。現物のsilkは、公式の`J2`／`J3`と全pinで一致した（2026-08-13）。左列 `3V3 EN VP VN 34 35 32 33 25 26 27 14 12 GND 13 D2 D3 CMD 5V`、右列 `GND 23 22 TX RX 21 GND 19 18 5 17 16 4 0 2 15 D1 D0 CLK` | Espressif公式資料、現物確認 |
| Firmware board configuration ID | TBD | Toolchain bring-up時（#5）に定義する |

## 電圧domain（すべての外部pull-upに適用）

**この設計に5V logicは存在しない。**ESP32のGPIOは3.3V系であり、周辺moduleもすべて3.3Vで給電する。

- この文書で「pull-up」と書いた抵抗は、**すべて3.3Vへ接続する**。5Vへpull-upすると、ESP32のGPIOと周辺module双方が定格超過となり破損しうる。
- 5V railはservoとlogic基板への給電に使用する。**GPIOへ5Vを直接入力してはならない。**
- **例外は`ADC-5V`だけである。**5V railの電圧を測るため、**指定した分圧器（10 kΩ／10 kΩ、比1/2）を介して**GPIO33へ入れる。分圧後は約2.5 Vである。**分圧器を省いて直結すると、ADC定格3.3 Vを超えて破損する。**

## 起動時状態を確定させる外部pull

値と本数の正本である。[I2C busの実効pull-up](#i2c-busの実効pull-up)とは別の計算なので、片方の値を他方へ流用しない。

### 一次資料と、そこから取った値

| 出所 | 取った値 |
|---|---|
| ESP32 Series Datasheet v5.3、Table 5-3（3.3 V, 25 °C、p.52） | `VIH` ≥ 0.75×VDD、`VIL` ≤ 0.25×VDD、`VOH` ≥ 0.8×VDD、`VOL` ≤ 0.1×VDD、`IOH` typ 40 mA（`VDD3P3_CPU`／`VDD3P3_RTC` domain）／20 mA（`VDD_SDIO` domain）、`IOL` typ 28 mA、内部pull `RPU`／`RPD` typ 45 kΩ |
| ILI9341 Datasheet V1.11 §18.2.1（p.236） | `VIH` ≥ 0.7×VDDI、`VIL` ≤ 0.3×VDDI、`VOH` ≥ 0.8×VDDI（`IOL` = −1.0 mA）、`VDDI` 1.65–3.3 V |
| 同 §12.1／§12.2（p.214–215） | `RESX`が電源投入時にHighまたは不定なら、VCIとVDDI投入後にhardware resetを当てる。Lowで安定なら、投入後10 µs以上Lowに保つ |
| XPT2046 Datasheet（2007.5） | `VIH` ≥ 0.7×IOVDD、`VIL` ≤ 0.3×IOVDD、`VOH` ≥ 0.8×IOVDD（`IOH` = −250 µA）。`PENIRQ`は内部pull-up付きの出力（公称50 kΩ） |

ILI9341の`CSX`・`RESX`とXPT2046の`CS`は、同datasheetで**active low**と確定した。現物のpolarity確認は要しない。

### reset時のpin状態（`IO_MUX`から）

ESP32 Series Datasheet v5.3 Appendix `IO_MUX`による。resetの間は全pinがoutput-disable（`oe=0`）である。`wpd`／`wpu`は内部のweak pull-down／pull-upが有効であること、どちらも無い行は内部pullが無いことを示す。

| 信号 | GPIO | `At Reset` |
|---|---|---|
| `SERVO-PWM` | 27 | `oe=0, ie=0`。**真のhigh-Zであり、ESP32側に線をLowへ引く要素が無い** |
| `LCD-BL` | 4 | `oe=0, ie=1, wpd` |
| `LCD-RST` | 16 | `oe=0, ie=0` |
| `LCD-CS` | 22 | `oe=0, ie=0` |
| `TOUCH-CS` | 21 | `oe=0, ie=0` |
| `LED-COMM` | 2 | `oe=0, ie=1, wpd`（`After Reset`も同じ） |
| `LED-REACT` | 5 | `oe=0, ie=1, wpu`（`After Reset`も同じ） |

### 選定した値と本数

本数は各1本である。

| 信号 | 向き | 値 |
|---|---|---|
| **`SERVO-PWM`** | **pull-down（必須）** | **4.7 kΩ** |
| `LCD-CS`、`LCD-RST`、`TOUCH-CS` | pull-up | 10 kΩ |
| `LCD-BL` | pull-down | 4.7 kΩ |
| `TOUCH-IRQ` | **外部pullを付けない** | — |
| `LED-COMM`、`LED-REACT` | pull-down | 10 kΩ |

部品は[hardware-bom.md](hardware-bom.md)の`RES-PULL-01`。LEDの2本の根拠は[回路案](led-514-demo.md)の`起動時の電位`が持つ。

#### `SERVO-PWM`を4.7 kΩにした理由

SG90の`logic閾値`と入力インピーダンスは一次資料に無く（[`HW-TBD-026`](tbd-register.md)(a)）、値を計算できない。servo側から流れ込む電流が同じなら、4.7 kΩは10 kΩの半分の電圧しか持ち上がらないので、手元の2種の低い方を一般値として採った（一般値で始めてよいと、2026-08-26に人間が決めた）。Highを出す間に流れるのは702 µAで、`IOH` typ 40 mA（GPIO27は`VDD3P3_RTC` domain）の1.8 %である。
**pull-down自体が必須であることは変わらない。**値を決めたことと、Lowであることを確かめたことは別である（[`HW-TBD-027`](tbd-register.md#hw-tbd-027)）。

#### `LCD-RST`の2つの注意

1. **`LCD-RST`（GPIO16）は`VDD_SDIO` domainにある。**この電圧は`MTDI`（GPIO12）のreset時の値で決まる（同datasheet §3.2）。既定（内部weak pull-downで0）では3.3 Vであり、この基板でもflashと起動が成立していることから3.3 Vである（[Version Record](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records/2026-08-20-esp32-flash-boot-native.md)）。**`MTDI`をHighへ引く改造を行うと1.8 Vになり、3.3 Vへのpull-upが定格内である前提が崩れる。**
2. **pull-upを付けても、firmwareのhardware resetは省けない**（ILI9341 §12.1）。pull-upの効果は、入力を閾値付近に浮かせないことと、意図しないreset assertを防ぐことである。

#### `LCD-BL`を4.7 kΩにした理由

`LED` pinは`active-high`である（[sensor-datasheet-notes.md](sensor-datasheet-notes.md)の`Backlight回路／電流／polarity`行）。pull-downは、firmware初期化前もbacklightを消したままにする。
backlight回路の入力impedanceが未確定で上限を計算できないため、`SERVO-PWM`と同じ理由で低い方を一般値として採った。点灯時に流れる電流の上限は未確定である（[`HW-TBD-024`](tbd-register.md)）。

#### `TOUCH-IRQ`へ外部pull-upを付けてはならない

XPT2046の`PENIRQ`は内部pull-up付きの出力なので、外部pull-upは不要である。並列に足すとlow levelが`0.35×VCC`の保証を大きく超え、**touchがLowとして読めなくなる。**

## I2C busの実効pull-up

I2Cのpull-upは一般値で始めてよい（[値の決め方](../governance/hardware-safety-policy.md#値の決め方)）。外れてもbusが応答しないだけである。この節は、動かなかったときに診断するためにある。

- **実効値は各line約2.42 kΩである。**ADXL345のmodule上の`01C`（10 kΩ）が`SDA`・`SCL`に2本ずつ付いて5.00 kΩ（現物確認済み）、これと外部4.7 kΩが並列になる。BME280側の4.7 kΩは、`J1`／`J2`が開放なので数えない。
- `Rp(min)`はrail上限3.366 Vで約989 Ωであり、実効値はこれを上回る（式は[UM10204 Rev. 7.0](https://web.archive.org/web/2023/https://www.nxp.com/docs/en/user-guide/UM10204.pdf)の§7.1）。
- **bus容量`Cb`は測っていない。**

| Mode | 規定の`tr`／`Cb`の上限 | 規定`Cb`上限での`Rp(max)` | 約2.42 kΩで`tr`が許す`Cb` |
|---|---|---|---|
| Standard-mode（100 kHz） | 1000 ns／400 pF | 約2.945 kΩ | 約488 pF |
| Fast-mode（400 kHz） | 300 ns／400 pF | 約885 Ω（`Rp(min)`を下回り成立しない） | 約145 pF |

`Cb`が400 pFを超え488 pF以下の場合、rise timeの計算は通っても、Standard-modeの規定範囲内とは言い切れない可能性が残る（rise time以外の制約を確認できていない）。

### 初回bring-upのmode決定

**2026-09-06に、初回bring-upで採るmodeをStandard-mode（100 kHz）と決定した。**
恒久的な確定でも、実測して確認した最大速度でもない。Fast-mode相当の速度が必要になったら、まずpull-up値の再設計から着手する。

## I2C addressの選択

addressは一般値で開始してよい側である（[値の決め方](../governance/hardware-safety-policy.md#値の決め方)）。外れてもdeviceが応答しないだけで壊れない。

- **両moduleとも`SDO`は基板上でどこにも固定されていない。配線しなければaddressが定まらないので、未接続のまま通電しない。**
- 今の板は、両方とも`SDO`→GNDである（[結線表][wiring-table]）。ADXL345は`0x53`、BME280は`0x76`になり、firmwareもこの値を使う。VDD側（`0x1D`／`0x77`）を含むどの組み合わせでも衝突しない。どちらも今の板で応答した（`EXP-052`）。
- `0x76`はmodule資料が「既定」と記す側である。
- どちらのaddressを採るか：上の材料には電気的な優劣が無く、実装コストの差だけである。

## ESP32の使用制限pin（Espressif公式資料より、この基板に適用）

| 区分 | GPIO | 制約 |
|---|---|---|
| Flash通信専用（**使用禁止**） | 6, 7, 8, 9, 10, 11（`CLK`／`D0`／`D1`／`D2`／`D3`／`CMD`） | 外部回路から絶対に使用しない |
| Strapping pin（起動modeを決定。用途を厳選） | 0, 2, 5, 12, 15 | GPIO0: boot button。GPIO2: download mode判定。GPIO12(MTDI): flash電圧選択（Highだと起動しない可能性）。GPIO15(MTDO): boot logのsilence制御。GPIO5: SDIO slaveのtiming（使わない）。GPIO2／5はLEDに割り当てた（承認の記録と起動条件は[回路案](led-514-demo.md)の`判断の出所`、`起動時の電位`、`board上の接続`）。GPIO0／12／15は未使用 |
| UART0（board上USB-UARTブリッジ専用） | 1（TX）, 3（RX） | 書き込みとdebug logに使う。新たな外部配線を追加しない |
| Input-only（出力不可） | 34, 35, 36（VP）, 39（VN） | GPIO39は、SAR ADCの電源投入時に入力が約80 ns Lowに引かれるため、ADC1を使うこの設計ではUARTの受信に使えない（[ESP32 Series SoC Errata](https://docs.espressif.com/projects/esp-chip-errata/en/latest/esp32/esp-chip-errata-en-master-esp32.pdf) v3.0の`[GPIO-3.11]`） |
| WROOM/SOLO-1専用（WROVERでは予約） | 16, 17 | 今回のmoduleはESP-WROOM-32Dのため使用可 |

ADC2はWi-Fi有効時に使えないので割り当てない。

## 信号inventory

今の板の配線は[結線表][wiring-table]が持つ。`Pull`列の抵抗は、分圧器を除き各1本である。

起動時の状態は、7信号を[reset時のpin状態](#reset時のpin状態io_muxから)が、`PI-UART-*`を下の行が持つ。ほかは、`LCD-SCLK`／`LCD-MOSI`／`LCD-MISO`がfloating（CSがinactiveの間はbus上で無害）、`LCD-DC`と`TOUCH-IRQ`がfloating、I2Cの2線がfloating（open-drain想定）、`ADC-*`がhigh-Zである。GPIO34／35／36は入力専用である。

| Signal ID | Device | ESP32側の方向 | GPIO | Pull | Bus設定 | 制約／根拠 |
|---|---|---|---|---|---|---|
| LCD-SCLK | DISP-01 | Output | GPIO18 | 外部pull不要 | VSPI、SPI Mode 0、clock 6 MHz固定（一次資料から導いた値で、実測ではない。根拠は`firmware/esp32/src/display.rs`のmodule doc） | TOUCH-01と共有 |
| LCD-MOSI | DISP-01 | Output | GPIO23 | 外部pull不要 | 同上 | TOUCH-01と共有 |
| LCD-MISO | DISP-01 | Input | GPIO19 | 外部pull不要 | 同上 | TOUCH-01と共有。読むのは`XPT2046`だけである。**ILI9341からの読み出しは期待する値を返さず、原因は特定していない**（[experiment-log][experiment-log]の`EXP-016`〜`EXP-018`） |
| LCD-CS | DISP-01 | Output | GPIO22 | 外部pull-up `10 kΩ` | Active-low | firmware初期化前もHigh（inactive）に保ち、起動直後のbus contentionを防ぐ。Output設定前にinactiveにする |
| LCD-DC | DISP-01 | Output | GPIO17 | 外部pull不要 | Device固有（要現物確認） | Data／command |
| LCD-RST | DISP-01 | Output | GPIO16 | 外部pull-up `10 kΩ` | Active-low。Pulse timingは現物確認後に決定 | [2つの注意](#lcd-rstの2つの注意)を守る |
| LCD-BL | DISP-01 | Output | GPIO4 | 外部pull-down `4.7 kΩ` | `active-high`、digital on/off | 外部pull-downがfirmware初期化前もOffに定める。firmwareまたは外部pullが確定させるまでOffを保証しない。**確認できたのはESP32側の信号レベルまでである**（`EXP-011`）。外部pull-downの存在そのものの確認と、LCD接続後の物理的なbacklight消灯確認の両方が残る（[競合check](#競合check)）。直接大電流をdriveしない（module側で電流制限されている前提、現物確認要） |
| TOUCH-CS | TOUCH-01 | Output | GPIO21 | 外部pull-up `10 kΩ`（LCD-CSと同じ理由） | Active-low | DISP-01とSCLK／MOSI／MISOを共有 |
| TOUCH-IRQ | TOUCH-01 | Input | GPIO34 | **外部pullを付けない**（付けると[有害](#touch-irqへ外部pull-upを付けてはならない)） | Edge／level要確認 | touch検出 |
| ACCEL-SDA | ACCEL-01 | Bidirectional | GPIO25 | 外部pull-up `4.7 kΩ`（一般値での開始値。導出された確定値ではない） | 100 kHz（[Standard-mode](#初回bring-upのmode決定)） | ENV-01と共有。ADXL345はI2C／SPI選択式で、Interface選択jumperの現物確認が必要 |
| ACCEL-SCL | ACCEL-01 | Bidirectional | GPIO26 | 同上 | 同上 | 同上 |
| ACCEL-IRQ | ACCEL-01 | Input | GPIO35 | **外部pull要確認**（今の板では未配線。配線する前に決める） | Edge想定 | tap／free-fall検出。ICの出力は[sensor-datasheet-notes.md](sensor-datasheet-notes.md)の`Interrupt pinと動作`行が持つ。**ICの事実からmoduleの配線条件を導かない。**外部pullの要否とheaderで観測されるpolarityは、現物確認まで確定しない |
| ENV-SDA | ENV-01 | Bidirectional | GPIO25（ACCEL-01と共有） | ACCEL-SDAと同じ1本 | ACCEL-SDAと同じ | BME280の選択jumper（`J1`／`J2`／`J3`）の状態は[sensor-datasheet-notes.md](sensor-datasheet-notes.md)の`jumper（AE-BME280）`節が持つ |
| ENV-SCL | ENV-01 | Bidirectional | GPIO26（ACCEL-01と共有） | ACCEL-SCLと同じ1本 | ACCEL-SCLと同じ | 同上 |
| SERVO-PWM | SERVO-01 | Output | GPIO27 | **外部pull-down必須**（推奨ではない）`4.7 kΩ`×1（[値の根拠](#servo-pwmを47-kωにした理由)）。high-Z期間中もLowを保証する唯一の手段であり、これがないとPWM driver初期化前にservoが動きうる。**実装済みだが、今の板でのreset中の実測は未了である**（[`HW-TBD-027`](tbd-register.md#hw-tbd-027)） | 50Hz、pulse幅は[servo-safety-limits.md](servo-safety-limits.md)の制限に従う | 外部pull-downが確定させるまで、servoは不定pulseを受けうる。Lowと仮定しない。**`PROTO-02`の構成では、shunt（R20）が開放になると、servoの信号入力から`SERVO-SIG`とR19（回路図の番号。B1の配線表のR6）を通って、3.3 Vを超えうる電位がこのpinへ回りうる。**`PROTO-02`の`J6`からservoへ給電する前に、[power-budget.md](power-budget.md)の`サーボ接続前`が求める`通電前の配線確認手順`の行を通す（`HW-TBD-038`）。起動時とdriver故障時の状態は`HW-TBD-019`で検討する |
| ADC-SHUNT | MEAS-01 | Input（ADC1_CH4） | GPIO32 | 外部pull不要（shunt両端が電位を決める） | ADC1、減衰0 dB（0–1.1 V）。0.1 Ω×最大2 A＝0.2 V | Servo rail低側shuntの電圧。`PROTO-02`のW1でつなぐ前に、[power-budget.md](power-budget.md)の`サーボ接続前`が求める`通電前の配線確認手順`の行を通す（`HW-TBD-038`）。低電流側の精度限界は同文書の測定計画を参照 |
| ADC-5V | MEAS-01 | Input（ADC1_CH5） | GPIO33 | **分圧器10 kΩ／10 kΩ（比1/2）。**分圧後の最大は約2.5 V | ADC1、減衰11 dB（約0–3.1 V） | 5 V railの電圧。分圧なしでは5 VがADC定格3.3 Vを超え破損する。**分圧が入っていることは、今の板で確かめていない**（`EXP-052`） |
| ADC-3V3 | MEAS-01 | Input（ADC1_CH0） | GPIO36（VP） | 分圧器10 kΩ／10 kΩ（比1/2）。分圧後の最大は約1.65 V | ADC1、減衰11 dB | ESP32の3.3 V railの電圧。3.3 Vは減衰11 dBのfull scale（約3.1 V）を超えるため直結しない |
| UART-TX | Firmware flashingとdebug log（どのbuildでも） | Output | GPIO1（固定、board上USB-UARTブリッジへ内部接続） | 変更不可（chip内蔵UART0） | ESP-IDFのconsole設定（起動logを出力） | 新たな外部配線用のGPIOとして使用しない |
| UART-RX | Firmware flashing。applicationがstdin（UART0）を読むbuildは`firmware/esp32/src/console.rs`のmodule docが持つ | Input | GPIO3（固定） | 変更不可 | 同上 | 同上 |
| PI-UART-TX | SBC-01（PiのGPIO15＝header pin 10、`RXD`） | Output | GPIO13（`MTCK`） | 外部pullは付けない（5項目に効かない。初期化前の不正なbyteは改行境界で再同期する前提で、**初期化時のglitchそのものは確かめていない**。[protocol](../protocol/esp32-pi-protocol.md)の「Transport」） | UART1。115200 8N1（候補） | 接続は[信号線をつないでよい条件](#信号線をつないでよい条件)に従う。reset中`oe=0, ie=0`、reset直後`oe=0, ie=1, wpd`（`IO_MUX`）。**resetからUART driverの初期化までの区間（ROM／2nd-stage bootloader）の状態は、一次資料でも実機でも確かめていない。**`MTCK`・`MTMS`を使うため、JTAG debugは使えない。**Pi linkを持つbuild（既定buildを含む）は、起動のたびにこのpinをTXとして駆動する。** |
| PI-UART-RX | SBC-01（PiのGPIO14＝header pin 8、`TXD`） | Input | GPIO14（`MTMS`） | 外部pullは付けない（同上） | 同上 | 接続の条件は同上。reset中`oe=0, ie=0`、reset直後`oe=0, ie=1, wpu`。driverの初期化までの区間は同上。何もつないでいない台ではidleのHighに保たれる見込みである（sourceから導いたもので、実機では確かめていない）。**ESP32の電源が切れているときにPiの送信線がHighだと、ESP32の入力の上限（VDD＋0.3 V）を超える。**対策と弱点は`HW-TBD-036` |
| LED-COMM | LED-COMM-01（白） | Output（Highで点灯） | GPIO2（J3-15） | 外部pull-down `10 kΩ` | GPIO | 通信状態の表示。直列に330 Ωを入れる（[回路案](led-514-demo.md)）。Strapping pin。bootloader期間の全波形は未確認、起動時の電位の実測は未実施。駆動するbuildは`firmware/esp32/src/main.rs`のmodule docが持つ |
| LED-REACT | LED-REACT-01（赤） | Output（Highで点灯） | GPIO5（J3-10） | 外部pull-down `10 kΩ` | GPIO | 猫の反応の表示。330 Ω、Strapping pin、駆動するbuildは同上。bootloader期間の全波形は未確認、起動時の電位の実測は未実施 |

## Pi–ESP32間のtransport（GPIO UART、2026-09-28に変更）

PiとESP32の間は、最終の製品構成でもGPIO UARTで直接つなぐ（2026-09-28のユーザー決定）。ESP32のUSB portは書き込みとdebug専用にする。検証の構成の給電は、下の`信号線をつないでよい条件`の5による。
**最終構成でのESP32の給電経路は案Bである**（記録は[power-budget.md](power-budget.md)の`ESP32の給電経路`）。案Bの最終構成ではPiの`J7`とESP32の`J8`が同じ`5V-NODE`で、下の条件5（別々に給電）と両立しない。条件5との関係は#809で決める。それまで、案Bの構成ではPiとESP32のUARTの信号線とGNDの線をつながない。
決定の記録は、条件5の2つと[pinとPi側のUART](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-5864973568)。

| 項目 | 採用する方式 |
|---|---|
| 物理接続 | ESP32のGPIO13（`PI-UART-TX`）→ PiのGPIO15（header pin 10、`RXD`）。PiのGPIO14（header pin 8、`TXD`）→ ESP32のGPIO14（`PI-UART-RX`）。GNDを共通にする |
| ESP32側の経路 | UART0以外のUARTを、GPIO matrixでGPIO13／GPIO14へ割り当てる |
| Pi側のdevice | PL011を`dtoverlay=disable-bt`でGPIO14／GPIO15へ出す（Bluetoothは止める）。login consoleはserialから外す。hostが開くdeviceは`/dev/serial0`（下の`Pi側の設定`） |
| 追加部品 | jumper wireと、条件1の直列抵抗（手持ちの`RES-PULL-01`） |

GPIO13／GPIO14に基板上の部品がつながっていないことは、公式回路図で確かめた（[記録](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-5865068972)）。現物の導通は測っていない。

**ロジック電圧。**両者とも3.3 Vであり、level shifterは要らない（計算）。

| 向き | 送る側の出力 | 受ける側の入力 |
|---|---|---|
| Pi → ESP32 | Pi `VOH` ≥ 3.0 V（`IOH` 2 mA）、`VOL` ≤ 0.14 V（`IOL` −2 mA） | ESP32 `VIH` ≥ 0.75×VDD＝2.475 V、`VIL` ≤ 0.25×VDD＝0.825 V |
| ESP32 → Pi | ESP32 `VOH` ≥ 0.8×VDD＝2.64 V、`VOL` ≤ 0.1×VDD＝0.33 V | Pi `VIH` ≥ 1.6 V、`VIL` ≤ 0.9 V |

ESP32の値は[一次資料と、そこから取った値](#一次資料とそこから取った値)のTable 5-3（VDD＝3.3 Vで計算）。
Piの値はRaspberry Pi公式文書「GPIO」のVoltage specifications（`raspberrypi/documentation` commit `34dfb87`の`gpio-on-raspberry-pi.adoc`、
sha256 `6867ef1baafbb3be2c96b82266ba04c4344e09aad3c6276d588adeec24560b04`、2026-09-28取得）。

### Pi側の設定

設定と`/dev/serial0`の指す先は、信号線をつなぐ前にPiだけで確かめる。手順は同文書「Configure UARTs」（同commitの`interfaces.adoc`、
sha256 `acc0b97d694ac130bfd816446e38c067616558624a8578ec71a12d7b81e68c09`）による。

1. `/boot/firmware/config.txt`へ`dtoverlay=disable-bt`を足す。`hciuart`のunitがあれば`sudo systemctl disable hciuart`で止める（現物のRaspberry Pi OSには無かった）。
2. `raspi-config nonint do_serial_cons 1`（serialのlogin shellを止める）と`raspi-config nonint do_serial_hw 0`（serial portを有効にする）を実行し、再起動する。
3. `/dev/serial0`が`ttyAMA0`（最初のPL011）を指し、`serial-getty@ttyAMA0`が`inactive`であることを確かめる。現物ではそうなった（[experiment-log][experiment-log]の`EXP-020`）。

hostへは`--port /dev/serial0`を渡す（既定値は無い）。

### 信号線をつないでよい条件

次をすべて守る。守れないときは、PiとESP32の間のUARTの信号線とGNDの線をつながない。
電源側の条件は、[power-budget.md](power-budget.md)の`5 V ingress`節の`検証の構成の扱い`が持つ。同節はESP32に周辺moduleをつながない構成を定める。周辺moduleをつないだ台は、power-budget.mdの`DISP-01`追加接続のbring-upの手順の条件(3)(a)が、その手順に限って定める。

1. **2本の信号線（`PI-UART-TX`、`PI-UART-RX`）に、それぞれ4.7 kΩを直列に入れる。**
2. **UARTの信号線は、PiとESP32の両方に電源が入っている間だけつなぐ。**電源を入れるときは両方を
   入れてから信号線をつなぎ、どちらかの電源を切るとき（USBや電源cableを抜くときを含む）は、先に信号線を外す。
3. firmwareとhostがこのUARTに対応している。firmwareはPi linkを持つbuild（製品buildである既定buildを含む。持たないbuildの列挙は`firmware/esp32/src/main.rs`のmodule docの「buildの構成」節）が対応する（どのbuildがどれを送る・受理するかは、`firmware/esp32/README.md`の`build構成と通電`の表と、`firmware/esp32/src/pi_link.rs`のmodule docが持つ。同docの「実装していないもの」は対応しない）。このbuildをつなぐのは、次の試験に限る。
   - ユーザーの決定（[#446のコメント][issue-446-c5863027108]。別電源とUARTの構成で、はんだ付け（#405）の前に進める試験を挙げている）が挙げる試験：#446の受け入れ条件4、#11の実portの確認、#12の実機の確認、#13の受け入れ条件6
   - ユーザーが別に承認した試験：#21のデモ（承認：[#21のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21#issuecomment-6077223726)。記録は[experiment-log][experiment-log]の`EXP-021`）と、#23の実機確認（承認：[#23のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/23#issuecomment-6145032343)。承認の範囲に限る1件である。記録は`EXP-026`）
   - Pi linkを持つbuildをPiとつないだ、ユーザーが窓ごとに承認した試験（承認の出所と範囲は、同文書の各EXPの`承認`の行）

   #13の受け入れ条件6と、#21のデモと#23の実機確認の試験は、`power-budget.md`の`DISP-01`追加接続のbring-upの手順の条件(3)(a)の、Piをつなぐ場合の扱いに従う。**常時接続する製品の構成として使える段階ではない。**理由は`firmware/esp32/src/console.rs`のmodule docが持つ。hostは上の`Pi側の設定`を済ませたPiで`/dev/serial0`を開く（実portでのopenは、hostの側でもまだ確かめていない。`apps/deskcatd/src/serial/README.md`）。
4. 初回の接続と通電は、人間が監視する。baud 115200で直列抵抗を入れたまま通信できるかも、初回の接続で確かめる。
5. **PiとESP32は別々に給電し、GNDを共通にする**（ESP32はPCのUSB、Piは段階Aのadapter。[power-budget.md](power-budget.md)の`ESP32の給電経路`節の`検証の構成`）。**ESP32をPiのUSB OTGから給電した状態では、信号線をつながない。**給電の構成はユーザーの決定である（[#446の決定][issue-446-c5863027108]、[別電源接続の安全][issue-446-c5863142360]）。後半の一文（USB OTG給電ではつながない）は、決定の「別電源にする」から導いたものである。
6. **通電の前に、GNDの線と、UARTの2本の線のPiのheader側の端を確かめる。**方法と記録は[power-budget.md](power-budget.md)の`通電前の配線確認手順`の`確認の方法`の1、3、4、5による（1は、ESP32のUSBも抜いた状態で始める）。
   - GNDの線：Piのheaderの、線を挿していない別のGNDのpinと、ESP32 boardの、線を挿していない別のGNDのpinの間を、`MEAS-03`の`2000Ω` rangeで測る。確認の方法3(ii)の自己確認も同じrangeで行う。開放側の値として、GNDの線を挿す前に同じ2点間を読み、記録する。プローブを当てた瞬間の値だけで判定せず、数秒間読みを見る。**読みが、3(ii)の短絡の表示と同じ程度のまま変わらない場合を導通側として合格とする。**それ以外は通電しない
   - UARTの2本：Piのheader側の端が上の表の`物理接続`のpinに挿さっていることと、条件1の4.7 kΩが入っていることを、目で確かめる。ESP32側の端は、条件2でつなぐ前に、挿す先が`物理接続`のpinであることを目で確かめる
   - pinの位置は、Piは上で引いたRaspberry Pi公式文書「GPIO」（`gpio-on-raspberry-pi.adoc`）のpinout図、ESP32 boardは[Board識別情報](#board識別情報)の`公式回路図revision`の並びで確かめる。ここへ写さない
   - 条件2の抜き差しは、Piのheader側の端では行わない。確かめた後に、GNDの線のどちらかの端、またはUARTの線のPiのheader側の端を抜き差ししたら、この確認をやり直す

**この対策は2026-09-28のユーザー決定であり、弱点を記録したうえで採った**（`HW-TBD-036`）。
ESP32の入力の上限はVDD＋0.3 V（Table 5-3）であり、ESP32の電源が切れているときにPiの送信線が
High（UARTの待機状態）だと上限を超える。4.7 kΩを入れると、流れ込む電流は最大で約0.7 mAになる
（3.3 V ÷ 4.7 kΩの計算）。**ただし、流れ込んでよい電流はESP32にもPiにも公開値が無く、0.7 mAが安全だという
保証は無い。**手順2は、片方の電源が切れた状態で信号線がつながる時間を無くすためのものである。
**予期しない電源断（cableの抜け、PCのsleepによるUSB給電の停止など）では手順2は働かず、回り込みを抑えるのは
直列抵抗だけになる。**Piのcrashのように電源が入ったまま止まる場合は、回り込みは起きない。
GNDを共通にしたときのPC–Pi間の電流経路は確認していない（`HW-TBD-036`）。
決定の記録は[#488のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/488#issuecomment-5868574686)にある。

## 競合check

`[x]`の根拠のうち、ブレッドボードでの実装と実測は、「今の板」と書いたもののほかは、2026-10-31に組み直す前の板の記録である。`EXP-*`は[experiment-log][experiment-log]にある。

- [x] 割り当てたpinがmodule flash用に予約されていない（GPIO6-11を使用していない）
- [x] Outputがbootstrap要件と競合しない（GPIO2／5は`LED-COMM`／`LED-REACT`。[回路案](led-514-demo.md)の`起動時の電位`。今の板で、2枝をつないだまま書き込みと起動ができた。`EXP-052`。GPIO0／12／15は使っていない）
- [x] UART flashingとboot logを引き続き利用できる（GPIO1/3を変更していない）
- [x] Input-only制約を守っている（GPIO34/35/36は入力専用として使用）
- [x] ADC測定pinを予約済みで、ADC2をWi-Fi併用下で使っていない（GPIO32/33/36はすべてADC1）
- [ ] 5 Vと3.3 V railのADC入力に分圧器が実装され、ADC定格3.3 Vを超えない（分圧比1/2。**`ADC-5V`の`R11`・`R12`が今の板に入っていることを、USBを挿す前の目視で記録するまで未達である。**抵抗の個別実測は、しないと人間と合意した。通電しての起動時電圧の検証はこの項目の対象外）
- [x] 共有SPI上の各deviceに個別CSがある（LCD: GPIO22、Touch: GPIO21）
- [x] I2C deviceのaddressが一意、または明示的な対策がある（[I2C addressの選択](#i2c-addressの選択)）
- [x] すべての外部pull-upが3.3Vへ接続され、5Vへ接続されていない（`LCD-CS`／`LCD-RST`／`TOUCH-CS`は接続を確認済み。`ACCEL-SDA`／`ACCEL-SCL`は2026-09-07に3V3帯へ実装した）
- [x] 今の板で、2つのI2C moduleが100 kHzで応答する（`EXP-052`。起動1回だけ`ACCEL-01`が読めなかった記録がある。`EXP-071`、原因は未記録。`Cb`は測っておらず、実効抵抗が規定の範囲内とは主張しない）
- [x] ESP32の電源投入前に外部moduleがESP32 pinをdriveしない（方法は[下の節](#esp32の電源投入前に外部moduleがesp32-pinをdriveしない)。電源pin（`DISP-01`はブレッドボードの受け口まで）とI2Cの2本を今の板で読んだ。`EXP-052`。`DISP-01`の信号の線は`HW-TBD-043`が持つ）
- [x] Resetとbacklight lineが安全な状態で起動する（外部pull-upは2026-08-27に、`LCD-BL`の外部pull-downは2026-09-07に実装した。2026-09-07に`EN`を押し続けてresetに保持し、`LCD-CS`＝3.31 V、`LCD-RST`＝3.31 V、`LCD-BL`＝0.00 Vを得た。`EXP-011`。達成の取り消しではないが、次の2点が残る。(1) `LCD-BL`の0.00 Vは、外部pull-downの存在を内部weak pull-downから切り分けない。(2) 実機LCDを接続した状態での物理的な消灯そのものは未確認である（`EXP-011`はLCD／touch panelを接続せずに行った））
- [x] Servo PWMがdisabledまたは承認済みの安全状態で起動する（外部pull-downを**必須**とした。2026-08-29の通電で、servo・LCD本体を接続していない状態でGPIO27＝0 Vを得た。
  2026-09-06の机上判定：RC servoは周期的なedgeとpulse幅で位置commandを受けるので、edgeを持たないDC levelは有効なPWM pulseとして復号されない。この論はservoの接続有無にも、SG90の`VIH`／`VIL`の値（`HW-TBD-026`）にも依存しない。firmware初期化後のactiveなpulseが`HIGH`と認識されるかは別の判定で、そちらに`HW-TBD-026`が要る。
  **この判定が閉じるのはこの項目だけである。**servoの出力を有効化してよいかの[gate](servo-safety-limits.md#サーボ出力を有効化してよい条件)は依然`Blocked`であり、`HW-TBD-019`もこの1点だけでは閉じない）
- [x] Touch CS lineが安全な状態（inactive＝High）で起動する（2026-09-07に、`Resetとbacklight line`の項目と同じ`EN`保持の測定で、GPIO21＝3.31 Vを得た）

## 実機check（電源off）の確認方法

電源offでの導通とpin header対応だけを確認する。Actuatorは動作させない。

### ESP32の電源投入前に外部moduleがESP32 pinをdriveしない

周辺module3点（`DISP-01`／`ACCEL-01`／`ENV-01`）はESP32 boardの`3V3` pinから給電され、独立した電源を持つmoduleは無い。無給電のICは能動的にlogic levelを駆動できないので、次の2行を両方満たせば達成とする。

| 測定項目 | 測定点 | 計器・レンジ | 判定基準 |
|---|---|---|---|
| module電源pinの独立性 | 各moduleの電源pin（`DISP-01`の`VCC`、`ACCEL-01`の`Vs`／`VDD`、`ENV-01`の`VDD`）⇔ ESP32の`3V3` pin | DT830B、2000 Ωレンジ | **2 kΩ未満の値として読めること。5V rail・他の独立電源へは2 kΩ未満の導通が無いこと** |
| pin header対応 | I2Cの2本。`DISP-01`は測らず、下の項目2の目視で照らす | 同上 | **moduleのheader pinと対応するGPIO pinの間が、2 kΩ未満の値として読めること。**短絡はこの項目で見ない（下の項目6） |

- 閾値を2 kΩ未満に置くのは、pull-upを経由する経路（最小で約2.42 kΩ）を、数十Ωの桁の直結と分けるためである。**buzzer（導通音）単独では判定しない。**
- **意図したGPIOへ直結していることの証明にはならない。**直結の同一性を要求する場合はパターン追跡が要る。受動的な抵抗経路の影響も、この項目では確認しない。

### 電源pinの短絡・誤配線の確認（非通電）

上の表とは目的が異なり、電源経路の短絡、逆極性、電圧違い、給電経路の重複を見る。

**項目1は、固定した抵抗値のしきい値では判定しない。**読みが低い値から上昇することがある（コンデンサの充電によると推定した。原因は確定していない）。**瞬時値で決めない。**瞬時値だけを読んで、正常な経路を短絡と誤判定しかけた例がある（`EXP-013`試験0）。周辺module3点とも起きうるものとして扱う。

| # | 対象 | 項目 | 手順 | 判定基準 |
|---|---|---|---|---|
| 1 | 共通（`DISP-01`／`ACCEL-01`／`ENV-01`） | `VCC`–`GND`間の短絡検出 | 電源off状態（ESP32・moduleとも無給電）で、moduleの`VCC`（`ACCEL-01`は`Vs`／`VDD`、`ENV-01`は`VDD`）pinと`GND` pin間の抵抗をテスターで測り、**プローブを当てた瞬間だけでなく、数秒間読みの変化を観察する** | **低いまま動かない場合だけを短絡とする。**時間とともに上昇する場合と、最初から高い値で安定している場合は、いずれも正常とする。どの挙動を観察したかを記録する |
| 2 | `DISP-01`限定 | 一覧との目視照合 | 実際の配線を、[sensor-datasheet-notes.md](sensor-datasheet-notes.md)の`pin定義（LCDWiki公式User Manual原文、9pin。touch用5pinを除く）`と`信号inventory`の`LCD-*`各行へ1本ずつ照らす | `VCC`／`GND`／`LCD-CS`／`LCD-RST`／`LCD-DC`／`LCD-MOSI`／`LCD-SCLK`／`LCD-BL`／`LCD-MISO`の9本すべてが表と一致すること。touch用5本（`T_CLK`等）は、これから行う手順が定める配線と一致すること（今の板の配線は[結線表][wiring-table]） |
| 3 | `DISP-01`限定 | 逆極性・電圧違いpinの確認 | `VCC`が3.3 V系統以外（5V rail等）へ、`GND`がGND以外へ繋がっていないこと、信号pinへ電源ラインが誤配線されていないことを、上記1・2の結果と照らして確認する | すべて一致すること。**1本でもずれがあれば通電しない** |
| 4 | `DISP-01`限定 | 給電経路の重複確認 | `VCC`が単一の給電源だけから受電し、複数の電源（USBの5V、`3V3` pin、外部3.3V電源）が同時に到達しないことを確認する。給電元は、ESP32の`3V3` pinである（[power-budget.md](power-budget.md)の`DISP-01`追加接続のbring-upの手順） | 単一経路であること |
| 5 | `ACCEL-01`／`ENV-01`限定 | 一覧との目視照合 | 実際の配線を、[sensor-datasheet-notes.md](sensor-datasheet-notes.md)のADXL345の`pin列`とBME280の`pin配列`（`SDI`＝SDA相当、`SCK`＝SCL相当。この行には行単位の出所が無い）へ1本ずつ照らす。`SDA`／`SCL`の4本は`信号inventory`の各行とも照らす | 配線した各pinが表と一致すること。次の3つは未配線ではない。**(a) `SDO`は両方とも`GND`へ配線する**（firmwareのaddress `0x53`／`0x76`の前提）。**(b) ADXL345の`CS`は、I2Cモード選択のためheaderの`VDD`へ配線する**（IC側の`VDD I/O`への直結かは未確認）。**(c) BME280の`CSB`は、I2Cモード選択のため`VDD`へ配線する**（`J3`のはんだジャンパ。状態は同文書の`J3をはんだ付けした（2026-09-07）`節）。`INT1`／`INT2`は、割り込みを使わない段階では両方とも未配線でよい。項目1が拾うのは`VDD`–`GND`間の短絡だけで、未接合や`CSB`以外の隣接pinへの流れは拾わない |
| 6 | `ACCEL-01`／`ENV-01`限定 | 逆極性・電圧違いpinの確認 | `VDD`／`Vs`が3.3 V系統（ESP32の`3V3` pin）以外（5V rail等）へ、`GND`がGND以外へ繋がっていないこと、信号pin（`SDA`／`SCL`相当を含む）へ電源ラインが誤配線されていないことを、上記1・5の結果と照らして確認する。I2Cの配線を変えたときは、`SDA`・`SCL`から5V rail・GND・`3V3`への導通も、DT830Bの2000 Ωレンジで読む | すべて一致し、読んだ導通が2 kΩ未満でないこと。**1本でもずれがあれば通電しない** |
| 7 | `ACCEL-01`／`ENV-01`限定 | 給電経路の重複確認 | `VDD`／`Vs`が単一の給電源（この2点に限りESP32の`3V3` pin。[#445][issue-445]の2026-09-22承認）だけから受電し、複数の電源（USBの5V、外部3.3V電源等）が同時に到達しないことを確認する | 単一経路であること |

**限界：**今の板では、項目6のI2Cの導通を読まないことにした。2つのmoduleが応答したことは、弱い短絡が無い根拠にならない。ほかの線どうしの短絡も測らない。動きに出ない弱い短絡と、穴の中の接触の不良は、見つけられないまま残る。

**実施者はいずれも人間である。**AIはcommandとchecklistを準備するだけである（[Hardware Safety Policy](../governance/hardware-safety-policy.md#7-人間の監視が必要な操作)）。結果はその試験のIssueへ記録する（この文書には実測値を書かない）。

### MSP2807のlogic IOが3.3Vで動作することを現物で確認した

未達である。メーカー資料の「Logic IO port voltage: 3.3 V TTL」だけでは足りない。controller IC（ILI9341・XPT2046）が`VCC`（3.234–3.366 V）から直接給電されるのか、board上の`U1`（3.3 V LDO。このrail電圧ではdropout領域）の出力から給電されるのかが分からないためである。

| logic供給node | module側の`VOH`min（`0.8×VDDI`） | ESP32の`VIH`min（0.75×VDD＝2.4255–2.5245 V）との差 |
|---|---|---|
| `VCC`直結 | 2.587–2.693 V | 約160–170 mVの余裕 |
| `U1`出力経由（約2.99 V。導出値で、実測ではない） | 約2.392 V | **約34–133 mV不足**（ESP32が`VOH`をLowと誤読しうる） |

**不足しうるのは、moduleからESP32への向き（touchの`DOUT`／`PENIRQ`等）だけである。**ESP32からmoduleへの向きは、moduleの`VIH`には足りる。

ほかに、次の3つがある。

- **ESP32のHighは、`U1`出力経由だと、moduleの入力の上限（logicの電源＋0.3 V）を超えうる。**
- `PENIRQ`のLowの保証（`0.35×VCC`）は、ESP32の`VIL`の上限（`0.25×VDD`）より高い。
- `VCC`直結だと、`VDDI`が資料の範囲の上限3.3 Vを超えうる。

[`HW-TBD-043`](tbd-register.md)の(1)は、次の測定で差が値の内にあり、上の`PENIRQ`・`VDDI`と、touchを読むbuildの扱いが決まったときに閉じる。

| 測定 | 条件 |
|---|---|
| 点 | ESP32の`3V3`と`T_IRQ`の間の電圧。`T_IRQ`は、[回路図](https://www.lcdwiki.com/res/MSP2807/MSP2807-2.8-SPI.pdf)では`R4`（10 kΩ）で`U1`の出力`VCC3.3`につながる（現物と同じ版かは未確認）。`VCC`の端子では、降下が見えないので測らない |
| 負荷 | backlightを点けて描画している間 |
| 値 | 差が0.2 V以内。入力の上限の0.3 Vと、`VOH`minが`VIH`minに足りる差`0.0625×VDD`（約0.20〜0.21 V）の小さい方から置いた値で、資料に書いてある値ではない |
| 範囲 | touchを読まないbuildだけ。変換の間は`T_IRQ`がLowになり、この方法では測れない |

[experiment-log]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md
[wiring-table]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/breadboard-rebuild/wiring-table.md
[issue-445]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/445
[issue-446-c5863027108]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-5863027108
[issue-446-c5863142360]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-5863142360
[issue-803]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/803
