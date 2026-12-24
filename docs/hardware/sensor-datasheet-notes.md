# Sensor and Display Datasheet Notes

> 状態: Blocked — 正確なmoduleの現物確認が必要
> 正本とする情報: Driverに必要な、データシート由来のdevice動作
>
> 残る`TBD`は、現物確認が要るもの、メーカーが公開していないもの、bench試験で決めるもののいずれかである。**推定で埋めない。**

`EXP-*`は[実験記録][log]にある。

## LCD module

出典: メーカーdatasheet [`msp2807.pdf`][msp]（秋月の商品ページ添付、revision表記なし）、[LCD Wiki MSP2807](http://www.lcdwiki.com/2.8inch_SPI_Module_ILI9341_SKU:MSP2807)。2026-08-10取得。
controllerは`ILI9341 Datasheet V1.11`（[Adafruitのmirror](https://cdn-shop.adafruit.com/datasheets/ILI9341.pdf)。版は表紙の印字で、PDF metadataは`V1.13`）。**公式配布物との同一性は確認していない。**

このPDFのsha256、初期化、向き、色の並び、SPIのmodeとclock、resetのtiming、IDを読み出さない理由は、[display.rs](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/firmware/esp32/src/display.rs)のdocが持つ。

| 項目 | 値 |
|---|---|
| Module識別情報 | MSP2807（touch付）。controllerは`ILI9341`。PCB 50.0×86.0 mm、AA 43.2×57.6 mm |
| 解像度 | 現物silkは`2.8 TFT SPI 240X320 V1.2`（パネルは`HSD028309 A2`）。firmwareは横向き（320×240、14pinの`J2`のheaderが右の辺）で使う |
| Interface | 4-wire SPI（LCDとtouchでbusを共有し、CSを分ける） |
| 供給電圧 | VCC 3.3–5 V |
| Logic電圧 | **3.3 V TTL**。5 V給電時の出力levelがメーカー資料で不明なため3.3 V給電とする |
| Data／command動作 | `DC/RS` pin。**`low`＝command、`high`＝data**（ILI9341の資料）。**MSP2807のメーカーdatasheetは逆に記載しているが、採らない。**実機では色が正しく表示された（`EXP-018`。`DC/RS`の向きだけを単独で確かめた記録ではない） |
| Backlight回路／電流／polarity | **highで点灯**（datasheet記載）。`LED` pinは制御信号線であり、電源ラインではない（下の9pinの表の8番）。**回路と電流は未公開**（`msp2807.pdf`の`Power Consumption`欄は`TBD`）。**2026-09-05の非通電導通測定：**`LED` pinは、`VCC` pinとも`U1`（3.3V LDO、刻印`662K`／`UMW S4T`）の3本の足とも導通しない（オーバーレンジ）。`U1`の足は、1本が`VCC`、1本が`GND`と導通し、残る1本を消去法で出力とした。**LEDへ電力を供給するライン（`R5`の先）が`VCC`側か`U1`出力側かは、確定できない**（`R5`〔6.8Ω〕は両側と非導通と読めたが信頼性が低く、`Q1`〔SOT-23、刻印`J3Y`〕はこの方法で判定できない）。**LED個数と電流経路は、カプトンテープに隠れて未確認のまま**（分解を要するため確認しない）。配線規則は[power-budget.md](power-budget.md)、接続可否は[HW-TBD-024](tbd-register.md#hw-tbd-024)が持つ |
| 動作／保存温度 | 動作 -20〜60 ℃、保存 -30〜70 ℃ |

touch用の5pin（`msp2807.pdf`。1〜9番は下の表と同じ並び）: 10=`T_CLK`、11=`T_CS`（low有効）、12=`T_DIN`（input）、13=`T_DO`（output）、14=`T_IRQ`（touch検出時low）。

### pin定義（LCDWiki公式User Manual原文、9pin。touch用5pinを除く）

[User Manual](https://www.lcdwiki.com/res/MSP2807/2.8inch_SPI_Module_MSP2807_User_Manual_EN.pdf)（sha256は[power-budget.md](power-budget.md)の表）の`Interface Description`表（3〜4ページ）の原文である。`CS`と`RESET`はlow有効（`msp2807.pdf`）。

| No. | Module Pin | 原文 |
|---|---|---|
| 1 | `VCC` | LCD power supply is positive (3.3V~5V) |
| 2 | `GND` | LCD Power ground |
| 3 | `CS` | LCD selection control signal |
| 4 | `RESET` | LCD reset control signal |
| 5 | `DC/RS` | LCD register / data selection control signal |
| 6 | `SDI(MOSI)` | LCD SPI bus write data signal |
| 7 | `SCK` | LCD SPI bus clock signal |
| 8 | `LED` | LCD backlight control signal (high level lighting, if you do not need control, please connect 3.3V) |
| 9 | `SDO(MISO)` | LCD SPI bus read data signal (can not be connected if not needed) |

## Touch controller

出典: SHENZHEN XPTEK TECHNOLOGY CO.,LTD `XPT2046 Data Sheet`（表紙は`2007.5`、全30ページ）。

- URL: `https://grobotronics.com/images/datasheets/xpt2046-datasheet.pdf`（販売店のmirror。**XPTEK公式配布物との同一性は確認していない**）
- sha256: `90d1c9dcf8c53fc79e40c53f5045c3b6d7634826daece83326ff80e6076bc6c4`、取得日: 2026-10-21

**電源電流の行だけは、メーカー自身のsiteの版による。**

- URL: `http://www.xptek.com.cn/uploadfile/download/201707171401161883.pdf`（中国語、26ページ。版の表記は読めなかった）
- sha256: `4041f60a16fe76523a53b689b2276b83b70844e48553c75a171622ed4a982073`、取得日: 2026-11-10

**2つの版が同じか、値が違うかは、確かめていない。現物`U2`（刻印`XPT2046`）が資料の品と同じか、`-90`版かどうかも、確かめられていない。**
**「導出」と書いた値は、資料の記載から読んだ結果で、資料が明記した値ではない。**
制御byteと応答の復号は[sensor/touch.rs](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/crates/deskcat-core/src/sensor/touch.rs)が持つ。

| 項目 | 値 |
|---|---|
| 供給／logic電圧 | moduleはMSP2807と同一（VCC 3.3–5 V、logic 3.3 V TTL）。ICの`+VCC`は`Specified Performance`で2.7–3.6 V、`Operating Range`で2.2–5.25 V、`IOVDD`は1.5 V〜`VCC`（p.6） |
| 電源電流（`VCC`と`IOVDD`の合計） | `表1`の条件は`VCC`＝+2.7 V、`fSAMPLE`＝125 kHz、`fCLK`＝2 MHz、内部参考電圧2.5 V。**静止電流**: 内部参考off、typ 280 µA・max 650 µA。内部参考on、780 µA（max欄なし。3.3 Vでの値は資料に無い）。power-down（`CS`＝`DCLK`＝`DIN`＝`IOVDD`）3 µA。図（p.8）は、`VCC`＝3.3 V付近・125 kHzで約280 µA、`IOVDD`側は約30 µA（図から読んだ概数）。**touch panelの駆動**: 駆動switchの導通抵抗`YP`・`XP`が5 Ω、`YN`・`XN`が6 Ω、`X`・`Y`の駆動電流は100 ms保持で50 mA（注2は「50 mAを超えない」）。**touch panelの層の抵抗は、この資料にも本repositoryにも無い** |
| SPI mode | **Mode 0（`CPOL=0, CPHA=0`）。導出**（`DIN`は`DCLK`の立ち上がりで取り込まれ、`DOUT`は立ち下がりで出る。p.9。`DCLK`はidle low。Figure 12、p.23） |
| 検証済み最大bus速度 | **TBD。**資料から導ける上限は**2.5 MHz**（`tCH`・`tCL`とも最小200 ns、`Table 9`。導出）。電気特性表の測定条件は2 MHz |
| IRQ polarity／type | **touch検出時にlow。**`PENIRQ`は内部pull-up付きの出力（公称50 kΩ、36 k〜67 kΩ。`-90`版は公称90 kΩ）。`X`／`Y`／`Z`測定のあいだは無効でlowになる。**資料は、制御byteを送るあいだ割り込みをmaskするよう勧める**（`PENIRQ Output`、p.24） |
| Calibration方法 | TBD（資料に記載は無い）。圧力の計算に使う`RX-plate`（`X`面板の抵抗）も未測定でTBD |
| Reset／起動sequence | **reset端子は無い。**電源投入後は、`CS=0`かつ`DCLK=IOVDD`で立ち上げるのでなければ、制御byteに`PD0=0`を書くまで約20 µAを流す（p.30）。**電源投入後は`PD1=0`の書き込みでreferenceをoffにする必要がある**（p.15。後の書き込みなしにはoffにならない）。**`PD=00`の制御byteを送れば両方を満たす。**`CS`がhighになると変換を打ち切ってpower-downに入る（internal referenceはoffにならない） |
| 非選択時の`DOUT` | `CS`の立ち上がりから最大200 nsでdisable（`Table 9`。high impedanceになると読める。導出）。**`LCD-MISO`と`TOUCH-DOUT`は同じ線であり、`T_CS`がhighの間に`T_DO`が線を駆動しないことは、実機（`T_CS`の外部pull-upが効くこと）で確認していない** |
| Module pull-up | TBD（moduleの回路図は未確認） |

## Accelerometer

| 資料 | 状況 |
|---|---|
| [Analog Devices ADXL345 Data Sheet](https://www.analog.com/media/en/technical-documentation/data-sheets/adxl345.pdf) | **Rev. G。これを正の出典とする。**2026-08-12取得（sha256 `87ae2212498c35a6759d8732adee0ec9b9d8d60fa95688bc5904f1f07ceb8ff6`）。**CLIからは取得できない** |
| [Octopartがhostする版](https://datasheet.octopart.com/ADXL345BCCZ.-Analog-Devices-datasheet-43345133.pdf) | **Rev. E**（2015-05-28）。電気的特性はRev. Gと一致した |
| [SparkFunがhostする版](https://www.sparkfun.com/datasheets/Sensors/Accelerometer/ADXL345.pdf) | **Rev. 0**（2009-05-29） |

**Rev. 0（Revision 4までの出典）とRev. Gには差がある。Rev. 0の絶対最大定格3.6 Vはsupersededである。**

| 項目 | Rev. 0 | Rev. G |
|---|---|---|
| `Supply Current` | 145 µA（>100 Hz）／40 µA（<10 Hz） | 140 µA（ODR ≥ 100 Hz）／30 µA（ODR < 10 Hz） |

### ICの値（Analog Devices ADXL345）

断りが無い値とpage番号は、Rev. Gのものである。

| 項目 | 値 |
|---|---|
| 供給電圧（動作範囲） | `VS`（pin 6）2.0–3.6 V（typ 2.5 V）。interface用の`VDD I/O`（pin 1）は別系統で1.7 V–`VS`（typ 1.8 V）。Table 1、page 4。**絶対最大定格ではない** |
| 絶対最大定格 | `VS`／`VDD I/O`とも**−0.3 V to +3.9 V**。Digital Pinsは`VDD I/O` + 0.3 Vか3.9 Vの**小さい方**、All Other Pinsは−0.3 V to +3.9 V。Output Short-Circuit Duration（Any Pin to Ground）は`Indefinite`。Table 2、page 5。**電流の上限はこの表に記載が無い**（`HW-TBD-025`(b)） |
| Device ID register／value | `DEVID`（address `0x00`、Read Only）。**reset値`11100101`＝`0xE5`**（`The DEVID register holds a fixed device ID code of 0xE5 (345 octal)`）。Table 19 page 23、Register 0x00節 page 24 |
| Output data rate | `BW_RATE` register（address `0x2C`）のrate codeで選び、reset値は`00001010`＝100 Hzである（Table 19 page 23）。ICは**0.1–3200 Hz**に対応する（Table 1 page 3） |
| Interrupt pinと動作 | INT1（pin 8）／INT2（pin 9）。**駆動形式はpush-pull固定である**（page 19）。polarityは`DATA_FORMAT` register（address `0x31`）の`INT_INVERT` bitで選び、既定はactive-highである（page 23、27） |
| 起動／reset sequence | 電源投入時は**standby mode**である（page 12）。`VS`がonで`VDD I/O`がoffの状態は通信busへ競合を起こすため、**power-up時のこの状態を最短にする**と定めている。software reset registerは無い（page 23） |
| I2Cアドレスの選択方式 | pin 12 `SDO/ALT ADDRESS`で選ぶ。**7-bit addressは`0x1D`（同pinをhigh）／`0x53`（同pinをGNDへ）**。**どちらになるかはmodule board上の実装で決まる**（[HW-TBD-004](tbd-register.md#hw-tbd-004)） |
| FIFO、測定の設定、tap・揺れの検出のregister | [crates/deskcat-core/src/sensor/](https://github.com/wachi-yoshitaka-11-dev/deskcat/tree/develop/crates/deskcat-core/src/sensor)の`accel.rs`、`tap/mod.rs`、`tap/shake.rs`のdocが持つ。**公式のRev. Gとは照合していない** |

### module boardの値（秋月 M-06724）

商品ページが404で資料が無く、根拠は現物確認（断りが無い行は2026-08-13）だけである。状態は[HW-TBD-004](tbd-register.md#hw-tbd-004)が持つ。

| 項目 | 値 |
|---|---|
| IC刻印 | `345B` / `#727` / `750B` / `PHIL`。`345B`はADXL345の刻印である |
| pin列 | 上段 `CS` `Vs` `GND` `VDD`、下段 `INT1` `INT2` `SDO` `SDA` `SCL`（headerのsilk）。**`Vs`ピンと`VDD`ピンの間は導通している（2026-09-05の非通電導通測定）。この共通netがICの`VS`／`VDD I/O`へ直結しているか、直列抵抗が入るかは、未解決のまま残る。** |
| 実装されているinterface（jumper設定） | TBD。**裏面の半田ジャンパ2箇所はいずれもオープンである。**何を選ぶかは不明 |
| 実装済みI2C address | TBD。**`SDO`は基板上で固定されておらず**、addressは配線時に決まる |
| board上のregulatorの有無 | **非搭載（確定）**（IC＋`C1`×2＋抵抗のみで、3端子部品が無い） |
| moduleへ入れてよい電圧 | 判定は[HW-TBD-004](tbd-register.md#hw-tbd-004)が持つ。**ICの動作上限3.6 Vも絶対最大定格3.9 Vも、boardの許容値と同一視しない。**headerからICまでの経路は未確認である。5 Vへ直結しない（[power-budget.md](power-budget.md)） |
| Module搭載pull-up | **`01C`（EIA-96で10 kΩ、1%）が4個**（SDAへ2本、SCLへ2本）。ほかに`R2`＝`0`（0 Ωジャンパ）が1個 |

## Environmental sensor

出典: [Bosch BME280 Data Sheet](https://www.bosch-sensortec.com/media/boschsensortec/downloads/datasheets/bst-bme280-ds002.pdf)（`BST-BME280-DS001-24`、Revision 1.24、2024年2月）、[AE-BME280 製品説明書][ae]（v1.1、2015-06-02）。2026-08-10取得。

| 項目 | 値 |
|---|---|
| Module／IC識別情報 | Module: AE-BME280（秋月 K-09421）。IC: Bosch BME280。6pin SIP（2.54 mmピッチ）、基板16×10 mm |
| pin配列 | 1=`VDD`, 2=`GND`, 3=`CSB`, 4=`SDI`, 5=`SDO`, 6=`SCK` |
| Interface | I2C（最大3.4 MHz）または SPI（最大10 MHz）。DeskCatはI2Cで使う |
| 供給／logic電圧（動作範囲） | VDD 1.71–3.6 V、VDDIO 1.2–3.6 V。**module上でVDDとVDDIOは接続済み**のため実効は1.71–3.6 V。**絶対最大定格ではない** |
| 絶対最大定格 | `Voltage at any supply pin`（VDDとVDDIO）は**−0.3 V to +4.25 V**、`Voltage at any interface pin`は−0.3 V to `VDDIO` + 0.3 V（Table 5、page 13）。**電流の上限はこの表に記載が無い**（`HW-TBD-025`(b)） |
| Address／select pin | I2C: `0x76`（`SDO`→GND、既定）／`0x77`（`SDO`→VDD）。DeskCatは`SDO`を`GND`へ配線した（`EXP-015`） |
| Device ID | register `0xD0`、reset値 `0x60`。`EXP-015`で生byte `0x60`を読んだ（**一致の判定はしていない**） |
| 起動時間 | `t_startup` 2 ms（VDD > 1.58 V かつ VDDIO > 0.65 V を満たしてから最初の通信まで） |
| 測定range | 温度 -40〜+85 ℃、湿度 0〜100 %、気圧 300〜1100 hPa |
| 精度 | 温度 ±0.5 ℃（0〜65 ℃。内部の温度センサーの値で、PCB温度・自己加熱・周囲温度に依存し、周囲より高いのが典型）、湿度 ±3 %RH（20〜80 %RH、25 ℃、hysteresis込み）、気圧 ±1.0 hPa（300〜1100 hPa、0〜65 ℃）（`Table 2`〜`Table 4`） |
| 消費電流 | sleep 0.1 µA（typ）／0.3 µA（max）、standby 0.2／0.5 µA、湿度測定 340 µA（85 ℃でのmax）、気圧測定 714 µA（-40 ℃でのmax）、温度測定 350 µA（85 ℃でのmax）。**絶対最大定格ではない** |

### jumper（AE-BME280）

| jumper | 閉じたときの働き | 現在の状態（2026-09-22時点。**根拠はユーザーの申告であり、実測ではない**） |
|---|---|---|
| `J1` | SDAへmodule上の4.7 kΩ（`R1`）のpull-upが付く | **開放のまま** |
| `J2` | SCLへmodule上の4.7 kΩ（`R2`）のpull-upが付く | **開放のまま** |
| `J3` | `CSB`(pin3)が`VDD`(pin1)へ繋がる（I2C時にはんだでジャンパする） | **はんだ付け済み**（下の節） |

**はんだ付けの前の実測（2026-08-22、`MEAS-03`）：**モジュール単体、電源を接続しない状態で、pin間の抵抗を測った（`Ω`の`20k`レンジ、最小単位10 Ω）。
`VDD`↔`SDI`（`J1`）、`VDD`↔`SCK`（`J2`）、`VDD`↔`CSB`（`J3`）、`VDD`↔`GND`、`SDO`↔`VDD`、`SDO`↔`GND`は、すべて開放だった。開放か導通かの判定であり、`4.7 kΩ`の実測値は得ていない。
**`SDO`は基板上で固定されておらず、配線しないとI2Cアドレスが定まらない。**

#### J3をはんだ付けした（2026-09-07）

実施日と確認方法（写真とテスター）は、2026-09-22のユーザーの申告による（`EXP-014`）。測定点・レンジ・読みの記録は残っていない。

- **`VDD`↔`CSB`間の導通を測定値として持っていない。**
- **`J1`／`J2`を2026-09-22に測り直していない。**
- **はんだ付けの品質（ブリッジ・未接合・隣接pinへの流れ）を判定していない。**

## Local decoupling

datasheetの指定だけを持つ。外付けが要るかの判断は、[power-budget.md](power-budget.md)の`local decouplingの外付け要否`節にある。

| device | datasheetの指定 | 出典 |
|---|---|---|
| BME280 | VDD–GND間、VDDIO–GND間とも**100 nF**を推奨。**AE-BME280は各0.1 µF（`C1`／`C2`）を実装済み** | Bosch Revision 1.24のFigure 17〜19のNote、[AE-BME280説明書][ae]の部品表 |
| ADXL345 | `CS` **1 µF tantalum**を`VS`へ、`CI/O` **0.1 µF ceramic**を`VDD I/O`へ、**supply pinの近くに**置くことを推奨する。追加が要る場合は、**100 Ω以下**の抵抗かferrite beadを`VS`と直列に入れるとよい。`VS`のbypassを**10 µF tantalum ∥ 0.1 µF ceramic**へ増やすとノイズが改善しうる。**`VS`と`VDD I/O`は別電源を推奨し、できない場合は上記の追加filteringが要るとする。**GNDの接続は**低impedance**に保つ | Rev. Gの`POWER SUPPLY DECOUPLING`、page 29 |
| MSP2807 | **記載が無いことを確認した** | [msp2807.pdf][msp]の`Product Parameters`（2026-08-12確認） |

**`CS`は推奨値の1 µFを採り、実機で不足した場合に10 µF ∥ 0.1 µFへ上げる。**Table 1（page 3）の`CS = 10 µF tantalum`は測定条件であって設計要件ではない。
**これはICへの指定に対する選択であって、外付け部品を発注する決定ではない。**

## 共有busの確認

- [ ] 共有I2C：clock stretchingとrepeated-startの要件に対応している
- [ ] 共有I2C：timeoutとbus recoveryの動作を定義した
- [ ] 共有I2C：組み立て後の配線でwaveformを取得した
- [ ] 共有SPI：非選択時のMISO動作が明確である
- [ ] 共有SPI：組み立て後のハードウェアを基準に速度を検証した

必要なベンチ試験の根拠：`ACCEL-01`は机の振動とサーボ動作時のsample、`ENV-01`はサーボ動作中の動作。

[ae]: https://akizukidenshi.com/goodsaffix/AE-BME280_manu_v1.1.pdf
[log]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md
[msp]: https://akizukidenshi.com/goodsaffix/msp2807.pdf
