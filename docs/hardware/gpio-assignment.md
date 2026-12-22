# GPIO Assignment

> 正本とする情報: ESP32 boardのpin割り当て

GPIO割り当ての完了と、実機接続・サーボ出力の許可は別の判断である。この文書の状態は`Blocked`である（未達の項目は[競合check](#競合check)）。
サーボ出力の有効化は[専用gate](servo-safety-limits.md#サーボ出力を有効化してよい条件)に従う。

## 割り当て規則

- 正確な現物board（下の「Board識別情報」）と搭載moduleの文書を使用する。Tutorialまたは類似boardのGPIO番号をコピーしない。
- flash、bootstrapping、USB-UART、board LED、使用制限のあるpinを考慮する。
- すべてのmoduleについて、電圧と起動時drive stateを確認する。
- Firmwareのpin定数は、この文書と同期させる。

## Board識別情報

| 項目 | 値 | 根拠 |
|---|---|---|
| Board family | ESP-WROOM-32D開発ボード（秋月電子 M-13628）。Espressif ESP32-DevKitC V4 wide版（38pin、flash pin露出タイプ）のpin配置に相当 | [hardware-bom.md](hardware-bom.md) MCU-01、現物写真、基板裏面silk「`ESP32_DevKitc_V4`」 |
| 正確なboard revision | 基板自体にrevision表示なし | 現物確認済み |
| 搭載ESP32 module suffix | ESP-WROOM-32D | 購入履歴、`hardware-bom.md` |
| 公式回路図revision | [ESP32-DevKitC V4公式回路図](https://dl.espressif.com/dl/schematics/esp32_devkitc_v4-sch.pdf)（title block `ESP32_DevKitc_V4`、2017-12-06）を番号の正とする。38pinヘッダ両側のsilkが公式`J2`／`J3`と19pin×2列すべてで一致した（2026-08-13、GNDの位置を含む）。左列 `3V3 EN VP VN 34 35 32 33 25 26 27 14 12 GND 13 D2 D3 CMD 5V`、右列 `GND 23 22 TX RX 21 GND 19 18 5 17 16 4 0 2 15 D1 D0 CLK` | Espressif公式資料 |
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

ESP32 Series Datasheet v5.3 Appendix `IO_MUX`による。resetの間は全pinがoutput-disableである。

| 信号 | GPIO | Power domain | `At Reset` | 意味 |
|---|---|---|---|---|
| `SERVO-PWM` | 27 | `VDD3P3_RTC` | `oe=0, ie=0` | **内部pullが無い。真のhigh-Zであり、ESP32側に線をLowへ引く要素が無い** |
| `LCD-BL` | 4 | `VDD3P3_RTC` | `oe=0, ie=1, wpd` | 内部weak pull-downが有効 |
| `LCD-RST` | 16 | **`VDD_SDIO`** | `oe=0, ie=0` | 内部pullが無い |
| `LCD-CS` | 22 | `VDD3P3_CPU` | `oe=0, ie=0` | 内部pullが無い |
| `TOUCH-CS` | 21 | `VDD3P3_CPU` | `oe=0, ie=0` | 内部pullが無い |
| `LED-COMM` | 2 | `VDD3P3_RTC` | `oe=0, ie=1, wpd` | 内部weak pull-downが有効。strapping pin（`After Reset`も同じ） |
| `LED-REACT` | 5 | `VDD3P3_CPU` | `oe=0, ie=1, wpu` | 内部weak pull-upが有効。strapping pin（`After Reset`も同じ） |

### 選定した値と本数

| 信号 | 向き | 値 | 本数 |
|---|---|---|---|
| **`SERVO-PWM`** | **pull-down（必須）** | **4.7 kΩ** | 1 |
| `LCD-CS` | pull-up | 10 kΩ | 1 |
| `LCD-RST` | pull-up | 10 kΩ | 1 |
| `TOUCH-CS` | pull-up | 10 kΩ | 1 |
| `LCD-BL` | pull-down | 4.7 kΩ | 1 |
| `TOUCH-IRQ` | **外部pullを付けない** | — | 0 |
| `LED-COMM` | pull-down | 10 kΩ | 1 |
| `LED-REACT` | pull-down（内部pull-upに対してLowへ定め、起動中に消灯側へ保つ） | 10 kΩ | 1 |

部品は[hardware-bom.md](hardware-bom.md)の`RES-PULL-01`。LEDの2本の根拠は[回路案](led-514-demo.md)の`起動時の電位`が持つ。

#### `SERVO-PWM`を4.7 kΩにした理由

SG90の`logic閾値`と入力インピーダンスは一次資料に無く（[`HW-TBD-026`](tbd-register.md)(a)）、Lowと解釈される上限電圧から値を計算できない。
未知なのはservo側が信号線へ流し込む電流で、同じ電流に対して4.7 kΩは10 kΩの半分の電圧しか持ち上がらない。駆動側は、Highを出す間に流れるのが702 µA（`IOH` typ 40 mAの1.8 %）で余裕がある。そのため手元の2種の低い方を一般値として採った（一般値で始めてよいと、2026-08-26に人間が決めた）。
**pull-down自体が必須であることは変わらない。**値を決めたことと、Lowであることを確かめたことは別である（[`HW-TBD-027`](tbd-register.md#hw-tbd-027)）。

#### `LCD-RST`の2つの注意

1. **`LCD-RST`（GPIO16）は`VDD_SDIO` domainにある。**この電圧は`MTDI`（GPIO12）のreset時の値で決まる（同datasheet §3.2）。既定（内部weak pull-downで0）では3.3 Vであり、この基板でもflashと起動が成立していることから3.3 Vである（[Version Record](../toolchains/version-records/2026-08-20-esp32-flash-boot-native.md)）。**`MTDI`をHighへ引く改造を行うと1.8 Vになり、3.3 Vへのpull-upが定格内である前提が崩れる。**
2. **pull-upを付けても、firmwareのhardware resetは省けない**（ILI9341 §12.1）。pull-upの効果は、入力を閾値付近に浮かせないことと、意図しないreset assertを防ぐことである。

#### `LCD-BL`を4.7 kΩにした理由

`LED` pinは`active-high`である（[sensor-datasheet-notes.md](sensor-datasheet-notes.md)の`Backlight回路／電流／polarity`行）。pull-downは、firmware初期化前にGPIO4をLowへ保ち、backlightを消したままにする。
backlight回路の入力impedanceが未確定で上限を計算できないため、`SERVO-PWM`と同じ理由で低い方を一般値として採った。点灯時に流れる電流の上限は未確定である（[`HW-TBD-024`](tbd-register.md)）。

#### `TOUCH-IRQ`へ外部pull-upを付けてはならない

XPT2046の`PENIRQ`は内部pull-up付きの出力なので、外部pull-upは不要である。並列に足すとlow levelが`0.35×VCC`の保証を大きく超え、**touchがLowとして読めなくなる。**

## I2C busの実効pull-up

I2Cのpull-upは一般値で始めてよい（[値の決め方](../governance/hardware-safety-policy.md#値の決め方)）。外れてもbusが応答しないだけである。この節は、動かなかったときに診断するためにある。

- **実効値は各line約2.42 kΩである。**ADXL345のmodule上の`01C`（10 kΩ）が`SDA`・`SCL`に2本ずつ付いて5.00 kΩ（現物確認済み）、これと外部4.7 kΩが並列になる。BME280側の4.7 kΩは、`J1`／`J2`が開放なので数えない。
- 式は[UM10204 Rev. 7.0](https://web.archive.org/web/2023/https://www.nxp.com/docs/en/user-guide/UM10204.pdf)の§7.1による。`Rp(max) = tr / (0.8473 × Cb)`、`Rp(min) = (VDD(max) - VOL(max)) / IOL`。
- `Rp(min)`は、`VOL(max)` 0.4 V、`IOL` 3 mAで約967 Ω（3.3 V）、rail上限3.366 Vで約989 Ωであり、実効値はこれを上回る。
- **bus容量`Cb`は測っていない。**

| Mode | 規定の`tr`／`Cb`の上限 | 規定`Cb`上限での`Rp(max)` | 約2.42 kΩで`tr`が許す`Cb` |
|---|---|---|---|
| Standard-mode（100 kHz） | 1000 ns／400 pF | 約2.945 kΩ | 約488 pF |
| Fast-mode（400 kHz） | 300 ns／400 pF | 約885 Ω（`Rp(min)`を下回り成立しない） | 約145 pF |

`Cb`が400 pFを超え488 pF以下の場合、rise timeの計算は通っても、Standard-modeの規定範囲内とは言い切れない可能性が残る（rise time以外の制約を確認できていない）。

### 初回bring-upのmode決定

**2026-09-06に、初回bring-upで採るmodeをStandard-mode（100 kHz）と決定した。**
規定`Cb`上限でも`Rp(max)`約2.945 kΩを実効値が下回り、rise timeの制約だけを見れば余裕がある。ただし、これは実効抵抗が規定範囲内にあることの確認ではない（[競合check](#競合check)で未達）。
初回bring-upの選択であり、恒久的な確定でも、実測して確認した最大速度でもない。Fast-mode相当の速度が必要になったら、まずpull-up値の再設計から着手する。

## I2C addressの選択

addressは一般値で開始してよい側である（[値の決め方](../governance/hardware-safety-policy.md#値の決め方)）。外れてもdeviceが応答しないだけで壊れない。

- **両moduleとも`SDO`は基板上でどこにも固定されていない。配線しなければaddressが定まらないので、未接続のまま通電しない。**
- 今の板は、両方とも`SDO`→GNDである（[結線表][wiring-table]）。ADXL345は`0x53`、BME280は`0x76`になり、firmwareもこの値を使う。VDD側（`0x1D`／`0x77`）を含むどの組み合わせでも衝突しない。ADXL345の実装済みaddressの確認は[`HW-TBD-004`](tbd-register.md)が持つ。
- `0x76`はmodule資料が「既定」と記す側である。
- どちらのaddressを採るか：上の材料には電気的な優劣が無く、実装コストの差だけである。

## ESP32の使用制限pin（Espressif公式資料より、この基板に適用）

| 区分 | GPIO | 制約 |
|---|---|---|
| Flash通信専用（**使用禁止**） | 6, 7, 8, 9, 10, 11（`CLK`／`D0`／`D1`／`D2`／`D3`／`CMD`） | 内蔵SPI Flashとの通信に使用。外部回路から絶対に使用しない |
| Strapping pin（起動modeを決定。用途を厳選） | 0, 2, 5, 12, 15 | GPIO0: boot button。GPIO2: download mode判定。GPIO12(MTDI): flash電圧選択（Highだと起動しない可能性）。GPIO15(MTDO): boot logのsilence制御。GPIO5: MTDOとの組でSDIO slaveのtimingを決める（DeskCatはSDIO slaveを使わない）。GPIO2／5は[#514][issue-514]のLEDに割り当てた（AIの選定、人間が承認した。2026-11-15、VM側のPMのセッション。起動条件は[回路案](led-514-demo.md)の`起動時の電位`と`board上の接続`）。GPIO0／12／15は未使用 |
| UART0（board上USB-UARTブリッジ専用） | 1（TX）, 3（RX） | 書き込みとdebug logに使う。新たな外部配線を追加しない |
| Input-only（出力不可） | 34, 35, 36（VP）, 39（VN） | 純粋なinput信号（interrupt、ADC）にのみ割り当て可。GPIO39は、SAR ADCの電源投入時に入力が約80 ns Lowに引かれるため、ADC1を使うこの設計ではUARTの受信に使えない（[ESP32 Series SoC Errata](https://docs.espressif.com/projects/esp-chip-errata/en/latest/esp32/esp-chip-errata-en-master-esp32.pdf) v3.0の`[GPIO-3.11]`） |
| WROOM/SOLO-1専用（WROVERでは予約） | 16, 17 | 今回のmoduleはESP-WROOM-32Dのため使用可 |

ADC2はWi-Fi有効時に使えないので割り当てない。

## 信号inventory

今の板の配線は[結線表][wiring-table]が持つ。

| Signal ID | Device | 信号 | ESP32側の方向 | GPIO | Boot state | Pull | Bus設定 | 制約／根拠 |
|---|---|---|---|---|---|---|---|---|
| LCD-SCLK | DISP-01 | SCLK | Output | GPIO18 | 起動時floating（input）。CSがinactiveの間はbus上で無害 | 外部pull不要 | VSPI、SPI Mode 0、clock 6 MHz固定（一次資料の上限から導いた値で、実測ではない。根拠は`firmware/esp32/src/display.rs`のmodule doc） | TOUCH-01と共有 |
| LCD-MOSI | DISP-01 | MOSI | Output | GPIO23 | 同上 | 外部pull不要 | 同上 | TOUCH-01と共有 |
| LCD-MISO | DISP-01 | MISO | Input | GPIO19 | 同上 | 外部pull不要 | 同上 | TOUCH-01と共有。**ILI9341からの読み出しは期待する値を返さず、原因は特定していない**（[experiment-log][experiment-log]の`EXP-016`〜`EXP-018`）。firmwareはILI9341からは読まず、touch controller（`XPT2046`）の読み取りに使用する |
| LCD-CS | DISP-01 | Chip select | Output | GPIO22 | 起動時floating→firmware初期化前は不定 | 外部pull-up `10 kΩ`×1（firmware初期化前もinactive＝Highに保つ） | Active-low | Output設定前にinactiveにする。pull-upが無いと、起動直後にbus contentionのriskがある |
| LCD-DC | DISP-01 | Data／command | Output | GPIO17 | floating | 外部pull不要 | Device固有（要現物確認） | — |
| LCD-RST | DISP-01 | Reset | Output | GPIO16 | floating | 外部pull-up `10 kΩ`×1。[2つの注意](#lcd-rstの2つの注意)を守る | Active-low。Pulse timingは現物確認後に決定 | Firmwareが最初にHighを出力するまでの間もHighに保つ |
| LCD-BL | DISP-01 | Backlight | Output | GPIO4 | **不定**。reset時はinput（内部weak pull-downあり）で、backlight回路の入力仕様によっては点灯しうる。firmwareまたは外部pullが確定させるまでOffを保証しない | 外部pull-down `4.7 kΩ`×1（firmware初期化前もOffに確定させる） | `active-high`、digital on/off | **確認できたのはESP32側の信号レベルまでである**（`EXP-011`）。外部pull-downの存在そのものの確認と、LCD接続後の物理的なbacklight消灯確認の両方が残る（[競合check](#競合check)）。直接大電流をdriveしない（module側で電流制限されている前提、現物確認要） |
| TOUCH-CS | TOUCH-01 | Chip select | Output | GPIO21 | 起動時floating→不定 | 外部pull-up `10 kΩ`×1（LCD-CSと同じ理由） | Active-low | DISP-01とSCLK／MOSI／MISOを共有 |
| TOUCH-IRQ | TOUCH-01 | Interrupt（touch検出） | Input | GPIO34 | 入力専用、floating | **外部pullを付けない**（付けると[有害](#touch-irqへ外部pull-upを付けてはならない)） | Edge／level要確認 | — |
| ACCEL-SDA | ACCEL-01 | I2C SDA | Bidirectional | GPIO25 | floating（open-drain想定） | 外部pull-up `4.7 kΩ`×1（一般値での開始値。導出された確定値ではない） | 100 kHz（[Standard-mode](#初回bring-upのmode決定)） | ENV-01と共有。ADXL345はI2C／SPI選択式で、Interface選択jumperの現物確認が必要 |
| ACCEL-SCL | ACCEL-01 | I2C SCL | Bidirectional | GPIO26 | 同上 | 同上 | 同上 | ENV-01と共有。同上 |
| ACCEL-IRQ | ACCEL-01 | Interrupt（tap／free-fall検出） | Input | GPIO35 | 入力専用 | **外部pull要確認**（[`HW-TBD-004`](tbd-register.md)） | Edge想定 | ICはpush-pull固定で、既定はactive-highである（[sensor-datasheet-notes.md](sensor-datasheet-notes.md)の`Interrupt pinと動作`行）。**ICの事実からmoduleの配線条件を導かない。**外部pullの要否とheaderで観測されるpolarityは、現物確認まで確定しない |
| ENV-SDA | ENV-01 | I2C SDA | Bidirectional | GPIO25（ACCEL-01と共有） | ACCEL-SDAと同じ | ACCEL-SDAと同じ1本 | ACCEL-SDAと同じ | BME280の選択jumper（`J1`／`J2`／`J3`）の状態は[sensor-datasheet-notes.md](sensor-datasheet-notes.md)の`jumper（AE-BME280）`節が持つ |
| ENV-SCL | ENV-01 | I2C SCL | Bidirectional | GPIO26（ACCEL-01と共有） | ACCEL-SCLと同じ | ACCEL-SCLと同じ1本 | ACCEL-SCLと同じ | 同上 |
| SERVO-PWM | SERVO-01 | PWM control | Output | GPIO27 | **不定**。reset時はhigh-Zで、Lowにdriveされる保証はない。**Lowと仮定しない。**外部pull-downが確定させるまで、servoは不定pulseを受けうる | **外部pull-down必須**（推奨ではない）`4.7 kΩ`×1（[値の根拠](#servo-pwmを47-kωにした理由)）。high-Z期間中もLowを保証する唯一の手段であり、これがないとPWM driver初期化前にservoが動きうる。**実装済みだが、今の板でのreset中の実測は未了である**（[`HW-TBD-027`](tbd-register.md#hw-tbd-027)） | 50Hz、pulse幅は[servo-safety-limits.md](servo-safety-limits.md)の制限に従う | **`PROTO-02`の構成では、shunt（R20）が開放になると、servoの信号入力から`SERVO-SIG`とR19（回路図の番号。B1の配線表のR6）を通って、3.3 Vを超えうる電位がこのpinへ回りうる。**`PROTO-02`の`J6`からservoへ給電する前に、[power-budget.md](power-budget.md)の`サーボ接続前`が求める`通電前の配線確認手順`の行を通す（`HW-TBD-038`）。起動時とdriver故障時の状態は`HW-TBD-019`で検討する |
| ADC-SHUNT | MEAS-01 | Servo rail低側shuntの電圧 | Input（ADC1_CH4） | GPIO32 | 入力専用扱い、high-Z | 外部pull不要（shunt両端が電位を決める） | ADC1、減衰0 dB（0–1.1 V）。0.1 Ω×最大2 A＝0.2 V | `PROTO-02`のW1でつなぐ前に、[power-budget.md](power-budget.md)の`サーボ接続前`が求める`通電前の配線確認手順`の行を通す（`HW-TBD-038`）。低電流側の精度限界は同文書の測定計画を参照 |
| ADC-5V | MEAS-01 | 5 V railの電圧 | Input（ADC1_CH5） | GPIO33 | 入力専用扱い、high-Z | **分圧器10 kΩ／10 kΩ（比1/2）。**分圧後の最大は約2.5 V | ADC1、減衰11 dB（約0–3.1 V） | 分圧なしでは5 VがADC定格3.3 Vを超え破損する。**分圧が入っていることは、今の板で確かめていない**（`EXP-052`） |
| ADC-3V3 | MEAS-01 | ESP32 3.3 V railの電圧 | Input（ADC1_CH0） | GPIO36（VP） | 入力専用、high-Z | 分圧器10 kΩ／10 kΩ（比1/2）。分圧後の最大は約1.65 V | ADC1、減衰11 dB | 3.3 Vは減衰11 dBのfull scale（約3.1 V）を超えるため直結しない |
| UART-TX | Firmware flashingとdebug log（どのbuildでも） | TX | Output | GPIO1（固定、board上USB-UARTブリッジへ内部接続） | SDK既定（起動logを出力） | 変更不可（chip内蔵UART0） | ESP-IDFのconsole設定 | 新たな外部配線用のGPIOとして使用しない |
| UART-RX | Firmware flashing。applicationがstdin（UART0）を読むbuildは`firmware/esp32/src/console.rs`のmodule docが持つ | RX | Input | GPIO3（固定） | 同上 | 変更不可 | 同上 | 同上 |
| PI-UART-TX | SBC-01（PiのGPIO15＝header pin 10、`RXD`） | UART TX（ESP32→Pi） | Output | GPIO13（`MTCK`） | reset中`oe=0, ie=0`、reset直後`oe=0, ie=1, wpd`（`IO_MUX`）。**resetからUART driverの初期化までの区間（ROM／2nd-stage bootloader）の状態は、一次資料でも実機でも確かめていない** | 外部pullは付けない（5項目に効かない。初期化前の不正なbyteは改行境界で再同期する前提で、**初期化時のglitchそのものは確かめていない**。[protocol](../protocol/esp32-pi-protocol.md)の「Transport」） | UART1。115200 8N1（候補） | 接続は下の[信号線をつないでよい条件](#信号線をつないでよい条件)に従う。**Pi linkを持つbuild（既定buildを含む）は、起動のたびにこのpinをTXとして駆動する。**何もつないでいない台では電流の流れる先が無い（基板上の部品は公式回路図で確認。下の節）。`MTCK`・`MTMS`を使うため、JTAG debugは使えない |
| PI-UART-RX | SBC-01（PiのGPIO14＝header pin 8、`TXD`） | UART RX（Pi→ESP32） | Input | GPIO14（`MTMS`） | reset中`oe=0, ie=0`、reset直後`oe=0, ie=1, wpu`。driverの初期化までの区間は同上。何もつないでいない台ではidleのHighに保たれる見込みである（sourceから導いたもので、実機では確かめていない） | 外部pullは付けない（同上） | 同上 | 同上。**ESP32の電源が切れているときにPiの送信線がHighだと、ESP32の入力の上限（VDD＋0.3 V）を超える。**対策と弱点は`HW-TBD-036` |
| LED-COMM | LED-COMM-01（白） | 通信状態の点灯／点滅 | Output（Highで点灯） | GPIO2（J3-15） | reset時は内部pull-downでLow。bootloader期間の全波形は未確認、起動時の電位の実測は未実施 | 外部pull-down `10 kΩ`×1 | GPIO | 直列の電流制限抵抗330 Ω（[hardware-bom.md](hardware-bom.md)の`RES-LED-01`）を入れる。Strapping pin。GPIO0をLowにして書き込むとき、GPIO2がLowならdownload modeへ入れる。駆動するbuildは`firmware/esp32/src/main.rs`のmodule docが持つ |
| LED-REACT | LED-REACT-01（赤） | 猫の反応 | Output（Highで点灯） | GPIO5（J3-10） | reset時は内部pull-up。外部pull-downでLowに定める。bootloader期間の全波形は未確認、起動時の電位の実測は未実施 | 外部pull-down `10 kΩ`×1 | GPIO | 直列の電流制限抵抗330 Ω（同上）を入れる。Strapping pin。駆動するbuildは同上 |

## Pi–ESP32間のtransport（GPIO UART、2026-09-28に変更）

PiとESP32の間は、GPIO UARTで直接つなぐ（2026-09-28のユーザー決定）。最終の製品構成でもUARTを使い、ESP32のUSB portは書き込みとdebug専用にする。
検証の構成では、PiとESP32を別の電源から給電し（給電元は下の`信号線をつないでよい条件`の5）、GNDを共通にする。
**最終構成でのESP32の給電経路は案Bである**（記録は[power-budget.md](power-budget.md)の`ESP32の給電経路`）。案Bの最終構成ではPiの`J7`とESP32の`J8`が同じ`5V-NODE`で、下の条件5（別々に給電）と両立しない。条件5との関係は#809で決める。それまで、案Bの構成ではPiとESP32のUARTの信号線とGNDの線をつながない（`信号線をつないでよい条件`の冒頭「守れないときは…つながない」による）。
決定の記録：[別電源とUARTの採用][issue-446-c5863027108]、[最終構成でもUART、回り込み対策][issue-446-c5863142360]、[pinとPi側のUART](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-5864973568)。

| 項目 | 採用する方式 |
|---|---|
| 物理接続 | ESP32のGPIO13（`PI-UART-TX`）→ PiのGPIO15（header pin 10、`RXD`）。PiのGPIO14（header pin 8、`TXD`）→ ESP32のGPIO14（`PI-UART-RX`）。GNDを共通にする |
| ESP32側の経路 | UART0以外のUARTを、GPIO matrixでGPIO13／GPIO14へ割り当てる |
| Pi側のdevice | PL011を`dtoverlay=disable-bt`でGPIO14／GPIO15へ出す（Bluetoothは止める）。login consoleはserialから外す。hostが開くdeviceは`/dev/serial0`（下の`Pi側の設定`） |
| 追加部品 | jumper wireと、2本の信号線にそれぞれ直列に入れる4.7 kΩ（手持ちの`RES-PULL-01`） |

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

`[x]`の根拠のうち、ブレッドボードでの実装と実測は、2026-10-31に組み直す前の板の記録である（`EXP-052`）。`EXP-*`は[experiment-log][experiment-log]にある。

- [x] 割り当てたpinがmodule flash用に予約されていない（GPIO6-11を使用していない）
- [ ] Outputがbootstrap要件と競合しない（GPIO2／5を`LED-COMM`／`LED-REACT`へ割り当てた。外部pullで起動時の値を定める設計はdatasheetと整合する（[回路案](led-514-demo.md)の`起動時の電位`）が、起動と書き込みを実機で確かめるまで`[x]`にしない。GPIO0／12／15は使っていない）
- [x] UART flashingとboot logを引き続き利用できる（GPIO1/3を変更していない）
- [x] Input-only制約を守っている（GPIO34/35/36は入力専用として使用）
- [x] ADC測定pinを予約済みで、ADC2をWi-Fi併用下で使っていない（GPIO32/33/36はすべてADC1）
- [x] 5 Vと3.3 V railのADC入力に分圧器が実装され、ADC定格3.3 Vを超えない（分圧比1/2。2026-09-07に実装した。抵抗の個別実測は、しないと人間と合意した。通電しての起動時電圧の検証はこの項目の対象外）
- [x] 共有SPI上の各deviceに個別CSがある（LCD: GPIO22、Touch: GPIO21）
- [x] I2C deviceのaddressが一意、または明示的な対策がある（候補の全組み合わせで衝突しない。[I2C addressの選択](#i2c-addressの選択)）
- [x] すべての外部pull-upが3.3Vへ接続され、5Vへ接続されていない（`LCD-CS`／`LCD-RST`／`TOUCH-CS`は接続を確認済み。`ACCEL-SDA`／`ACCEL-SCL`は2026-09-07に3V3帯へ実装した）
- [ ] Moduleのpull-upを並列合成した実効抵抗が有効範囲内である（**`Cb`が未測定のため未達である。**`Rp(min)`の側は成立する。実配線の`Cb`を測定するか、`Cb`≤400 pFを裏付ける設計上の根拠を得るまで、未達のまま残す。値と、400 pFを超えたときの扱いは[I2C busの実効pull-up](#i2c-busの実効pull-up)。[#803][issue-803]が持つ）
- [ ] MSP2807のlogic IOが3.3Vで動作することを現物で確認した（**未達である。**理由は[下の節](#msp2807のlogic-ioが33vで動作することを現物で確認した)。[#803][issue-803]が持つ）
- [ ] PiとESP32の間のUARTで、片方だけ電源が入っているときに信号線から電流が回り込まない（対策は直列4.7 kΩと、両方の電源が入っている間だけつなぐ手順。**流れ込んでよい電流の公開値が無いため、この項目は達成と判定しない。**`HW-TBD-036`）
- [ ] ESP32の電源投入前に外部moduleがESP32 pinをdriveしない（**未検証であり、未達である。**方法は[下の節](#esp32の電源投入前に外部moduleがesp32-pinをdriveしない)。[#803][issue-803]が持つ）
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
| pin header対応 | `信号inventory`の各signalについて、moduleの header pin ⇔ 対応するESP32 GPIO pin | 同上 | **2 kΩ未満の値として読めること。他のGPIO・5V rail・GND・`3V3`へ2 kΩ未満の導通が無いこと** |

- 閾値を2 kΩ未満に置くのは、pull-upを経由する経路（最小で約2.42 kΩ）を、数十Ωの桁の直結と分けるためである。**buzzer（導通音）単独では判定しない。**
- **意図したGPIOへ直結していることの証明にはならない。**直結の同一性を要求する場合はパターン追跡が要る。受動的な抵抗経路が起動時levelへ与える影響も、この項目では確認しない。
- **`ACCEL-01`／`ENV-01`は未実施である。**`HW-TBD-004`が記録する`Vs`／`VDD`間の導通確認は別の測定である。`DISP-01`も、ESP32の`3V3` pinへ接続する場合は対象であり、未実施である（外部の3.3 V電源を使うB-2bの経路では、`DISP-01`はこの節の対象外である）。

### 電源pinの短絡・誤配線の確認（非通電）

上の表とは目的が異なり、電源経路の短絡、逆極性、電圧違い、給電経路の重複を見る。

**項目1は、固定した抵抗値のしきい値では判定しない。**読みが低い値から上昇することがある（コンデンサの充電によると推定した。原因は確定していない）。**瞬時値で決めない。**瞬時値だけを読んで、正常な経路を短絡と誤判定しかけた例がある（`EXP-013`試験0）。周辺module3点とも起きうるものとして扱う。

| # | 対象 | 項目 | 手順 | 判定基準 |
|---|---|---|---|---|
| 1 | 共通（`DISP-01`／`ACCEL-01`／`ENV-01`） | `VCC`–`GND`間の短絡検出 | 電源off状態（ESP32・moduleとも無給電）で、moduleの`VCC`（`ACCEL-01`は`Vs`／`VDD`、`ENV-01`は`VDD`）pinと`GND` pin間の抵抗をテスターで測り、**プローブを当てた瞬間だけでなく、数秒間読みの変化を観察する** | **低いまま動かない場合だけを短絡とする。**時間とともに上昇する場合と、最初から高い値で安定している場合は、いずれも正常とする。どの挙動を観察したかを記録する |
| 2 | `DISP-01`限定 | 一覧との目視照合 | 実際の配線を、[sensor-datasheet-notes.md](sensor-datasheet-notes.md)の`pin定義（LCDWiki公式User Manual原文、9pin。touch用5pinを除く）`と`信号inventory`の`LCD-*`各行へ1本ずつ照らす | `VCC`／`GND`／`LCD-CS`／`LCD-RST`／`LCD-DC`／`LCD-MOSI`／`LCD-SCLK`／`LCD-BL`／`LCD-MISO`の9本すべてが表と一致すること。touch用5本（`T_CLK`等）は、これから行う手順が定める配線と一致すること（B-2bの手順はtouchの配線を定めていないので、定めるまでその手順では通電しない。今の板の配線は[結線表][wiring-table]） |
| 3 | `DISP-01`限定 | 逆極性・電圧違いpinの確認 | `VCC`が3.3 V系統以外（5V rail等）へ、`GND`がGND以外へ繋がっていないこと、信号pinへ電源ラインが誤配線されていないことを、上記1・2の結果と照らして確認する | すべて一致すること。**1本でもずれがあれば通電しない** |
| 4 | `DISP-01`限定 | 給電経路の重複確認 | `VCC`が単一の給電源だけから受電し、複数の電源（USBの5V、`3V3` pin、外部3.3V電源）が同時に到達しないことを確認する。給電元は、[power-budget.md](power-budget.md)の、B-2b（外部の3.3 V電源）か、`DISP-01`追加接続のbring-upの手順（ESP32の`3V3` pin）のどちらを採るかで決まる | 単一経路であること |
| 5 | `ACCEL-01`／`ENV-01`限定 | 一覧との目視照合 | 実際の配線を、[sensor-datasheet-notes.md](sensor-datasheet-notes.md)のADXL345の`pin列`とBME280の`pin配列`（`SDI`＝SDA相当、`SCK`＝SCL相当。この行には行単位の出所が無い）へ1本ずつ照らす。`SDA`／`SCL`の4本は`信号inventory`の各行とも照らす | 配線した各pinが表と一致すること。次の3つは未配線ではない。**(a) `SDO`は両方とも`GND`へ配線する**（firmwareのaddress `0x53`／`0x76`の前提）。**(b) ADXL345の`CS`は、I2Cモード選択のためheaderの`VDD`へ配線する**（IC側の`VDD I/O`への直結かは未確認。`HW-TBD-004`(5)）。**(c) BME280の`CSB`は、I2Cモード選択のため`VDD`へ配線する**（`J3`のはんだジャンパ。状態は同文書の`J3をはんだ付けした（2026-09-07）`節）。`INT1`／`INT2`は、割り込みを使わない段階では両方とも未配線でよい。項目1が拾うのは`VDD`–`GND`間の短絡だけで、未接合や`CSB`以外の隣接pinへの流れは拾わない |
| 6 | `ACCEL-01`／`ENV-01`限定 | 逆極性・電圧違いpinの確認 | `VDD`／`Vs`が3.3 V系統（ESP32の`3V3` pin）以外（5V rail等）へ、`GND`がGND以外へ繋がっていないこと、信号pin（`SDA`／`SCL`相当を含む）へ電源ラインが誤配線されていないことを、上記1・5の結果と照らして確認する | すべて一致すること。**1本でもずれがあれば通電しない** |
| 7 | `ACCEL-01`／`ENV-01`限定 | 給電経路の重複確認 | `VDD`／`Vs`が単一の給電源（この2点に限りESP32の`3V3` pin。[#445][issue-445]の2026-09-22承認）だけから受電し、複数の電源（USBの5V、外部3.3V電源等）が同時に到達しないことを確認する | 単一経路であること |

**実施者はいずれも人間である。**AIはcommandとchecklistを準備するだけである（[Hardware Safety Policy](../governance/hardware-safety-policy.md#7-人間の監視が必要な操作)）。結果はその試験のIssueへ記録する（この文書には実測値を書かない）。

### MSP2807のlogic IOが3.3Vで動作することを現物で確認した

未達である。メーカー資料の「Logic IO port voltage: 3.3 V TTL」だけでは足りない。controller IC（ILI9341・XPT2046）が`VCC`（3.234–3.366 V）から直接給電されるのか、board上の`U1`（3.3 V LDO。このrail電圧ではdropout領域）の出力から給電されるのかが分からないためである。

| logic供給node | module側の`VOH`min（`0.8×VDDI`） | ESP32の`VIH`min（0.75×VDD＝2.4255–2.5245 V）との差 |
|---|---|---|
| `VCC`直結 | 2.587–2.693 V | 約160–170 mVの余裕 |
| `U1`出力経由（約2.99 V。導出値で、実測ではない） | 約2.392 V | **約34–133 mV不足**（ESP32が`VOH`をLowと誤読しうる） |

**不足しうるのは、moduleからESP32への向き（touchの`DOUT`／`PENIRQ`等）だけである。**ESP32からmoduleへの向きは、どちらのnodeでも余裕がある。
給電のnodeが`VCC`直結だと確かめられれば、High側は上の表の余裕で足りる（`U1`の出力側の脚とcontroller ICの電源pinが非導通なだけでは、直結とは決まらない）。Low側（`PENIRQ`の保証は`0.35×VCC`まで）と`VDDI`の上限（3.3 V）は、直結でも別に照らす。非通電で導通を追う方法は、部品が小さく決まらない可能性が高い。直結と確かめられなければ（`U1`出力経由と決まった場合を含む）、通電を伴う実測（`U1`出力またはcontroller ICの電源pinの電圧）が要る。この項目は[#803][issue-803]が持つ。

[experiment-log]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md
[wiring-table]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/breadboard-rebuild/wiring-table.md
[issue-445]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/445
[issue-446-c5863027108]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-5863027108
[issue-446-c5863142360]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-5863142360
[issue-514]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514
[issue-803]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/803
