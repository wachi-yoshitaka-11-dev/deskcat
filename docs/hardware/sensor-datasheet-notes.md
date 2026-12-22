# Sensor and Display Datasheet Notes

> 状態: Blocked — 正確なmoduleの現物確認が必要
> 正本とする情報: Driverに必要な、データシート由来のdevice動作
>
> 残る`TBD`は次のいずれかである。
> (a) 現物確認が要るもの（jumper状態、address、backlight回路）、
> (b) メーカーが公開していないもの（MSP2807のSPI mode／max clock、初期化sequence、消費電流）、
> (c) bench試験で決めるもの。**推定で埋めない**（[AGENTS.md](../../AGENTS.md) 推測禁止）。

## LCD module

出典: メーカーdatasheet [`msp2807.pdf`](https://akizukidenshi.com/goodsaffix/msp2807.pdf)（[秋月商品ページ](https://akizukidenshi.com/catalog/g/g116265/) 添付、revision表記なし）、
[LCD Wiki MSP2807](http://www.lcdwiki.com/2.8inch_SPI_Module_ILI9341_SKU:MSP2807)。2026-08-10取得。
controllerの挙動は`ILI9341 Datasheet V1.13`（Ilitek、2011-08-05）による。2026-08-12取得。
Ilitek公式の配布先は見つかっていないため、[Adafruitがhostする版](https://cdn-shop.adafruit.com/datasheets/ILI9341.pdf)を開いた
（PDF metadataのTitleが`ILI9341_DS_V1.13_20110805.doc`。245page）。**mirrorであり、公式配布物との同一性は確認していない。**

| 項目 | 値 |
|---|---|
| Module識別情報 | MSP2807（touch付。touch無しは MSP2806）。PCB 50.0×86.0 mm、AA 43.2×57.6 mm（datasheet記載のまま） |
| Controller IC | `ILI9341` |
| 解像度 | 現物silkは`2.8 TFT SPI 240X320 V1.2`である（2026-08-13確認。パネルは`HSD028309 A2`）。メーカーdatasheetの表記は`320×240`で向きが逆である。**firmwareは横向き（論理座標320×240、MADCTL `0x28`）を基準にする**（2026-09-28、[EXP-018][exp-018]。下の`対応orientation command`行） |
| Color format／order | RGB 65K color（16 bit/pixel、RGB565）。(1) byte order: 1 pixelを上位byteから送る（big-endian）。`0xF800`（赤）・`0x07E0`（緑）・`0x001F`（青）が、それぞれ赤・緑・青に表示された（[EXP-018][exp-018]の写真）。(2) 色の並び: **BGR**。MADCTL（36h）の`BGR`（B3）が0のままでは赤と青が入れ替わり（2026-09-27、`EXP-016`）、`BGR=1`で正しい色になった（`EXP-017`の目視、2026-09-28の`EXP-018`の写真） |
| Interface | 4-wire SPI（14pin。LCDとtouchでbusを共有し、CSを分ける） |
| 供給電圧 | VCC 3.3–5 V |
| Logic電圧 | **3.3 V TTL**。`hardware-bom.md` DISP-01のとおり、5 V給電時の出力levelがメーカー資料で不明なため3.3 V給電とする |
| SPI mode／max clock | TBD（datasheetに記載なし。**現物のbench試験で確認する**） |
| Reset polarity／timing | polarityは**low activeでreset**（`RESET` pin）。timingはTBD |
| Chip-select timing | `CS`は**low activeで有効**。timingはTBD |
| Data／command動作 | `DC/RS` pin。**`low`＝command、`high`＝data。**`ILI9341 Datasheet V1.13`が`When DCX = '1', data is selected. When DCX = '0', command is selected.`と定める。**MSP2807のメーカーdatasheetは`high level: register, low level: data`と逆に記載しているが、この値は採らない。**`DC/RS`はcontrollerの`D/CX`へ直結し、送出byteの解釈を決めるのはILI9341であるためである。**現物での確認はLCD bring-up（[#13](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/13)）のbench試験で行う** |
| Backlight回路／電流／polarity | polarityは**highで点灯**（datasheet記載）。`LED` pinは、公式User Manual（LCDWIKI、`2.8inch_SPI_Module_MSP2807_User_Manual_EN.pdf`、Interface Description表、Pin 8）が「LCD backlight control signal (high level lighting, if you do not need control, please connect 3.3V)」と定める制御信号線であり、電源ラインではない。**回路と電流は未公開**であり、メーカーdatasheet（`msp2807.pdf`）の`Power Consumption`欄は`TBD`と印字されている。**2026-09-05に現物の非通電導通測定を行った。**`LED` pinは、`VCC` pinおよび`U1`（3.3V LDO、刻印`662K`／`UMW S4T`）の3本の足のいずれとも導通しない（オーバーレンジ）。`U1`の足は、1本が`VCC`と導通（入力側）、1本が`GND`と導通（安定した再測定で確認）、残る1本はどちらとも非導通（出力側、消去法）である。**物理LEDへ電力を供給しているライン（`R5`の先）が`VCC`側か`U1`出力側かは、非通電の導通測定では確定できない。**`R5`（6.8Ω）は両脚とも`VCC`・`U1`出力側と非導通と読めたが、部品が小さく読み取りの信頼性が低い。`Q1`（SOT-23、刻印`J3Y`）は3本とも両方に非導通だったが、トランジスタは接合の向き次第で導通を示さないため、この方法では判定できない。**LED個数と、`R5`／`R6`／`Q1`／`J1`を経た正確な電流経路は、カプトンテープに隠れており未確認のまま**（分解を要するため確認しない）。配線規則の正本は[power-budget.md](power-budget.md)、接続可否と阻害対象の現在状態は[HW-TBD-024](tbd-register.md#hw-tbd-024)である |
| 初期化sequence | TBD（datasheetに記載なし） |
| 対応orientation command | MADCTL（36h、`ILI9341 Datasheet` §8.2.29の`MY`／`MX`／`MV`）。DeskCatの判定の向き（横向き320×240、14 pinの`J2`のheaderを右の辺。[#13の判断(2)](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/13#issuecomment-5860773100)）では**`0x28`**（`MV=1`、`BGR=1`、他は0）で、論理座標の原点が左上、`x`が右、`y`が下へ増える。§9.3（p.208）の表で決め、四隅が一致することを写真で確かめた（2026-09-28、`EXP-018`）。値の置き場所は`firmware/esp32/src/display.rs`の`MADCTL_LANDSCAPE`。**[#34](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/34)の仮筐体で頭への載せ方が決まったら見直す** |
| Readback機能 | `SDO(MISO)`あり。**read機能が不要なら未接続でよい**とdatasheetが明記。**実機では、IDの読み出しが期待する値を返さなかった**（D3hは2026-09-27の`EXP-016`〜2026-09-28の`EXP-018`、DAh〜DChは`EXP-018`。`EXP-018`ではすべて`00`）。firmwareは読み出しを行わない |
| 電源投入後に必要なdelay | TBD |
| 動作／保存温度 | 動作 -20〜60 ℃、保存 -30〜70 ℃ |
| Driver／library候補 | TBD |

### pin定義（datasheet記載、14pin）

| No. | ラベル | 説明 |
|---|---|---|
| 1 | `VCC` | 5V／3.3V power input |
| 2 | `GND` | Ground |
| 3 | `CS` | LCD chip select（low有効） |
| 4 | `RESET` | LCD reset（low有効） |
| 5 | `DC/RS` | command（`low`）／data（`high`）選択。**メーカーdatasheetの14pin表は逆に記載している**（上表`Data／command動作`欄） |
| 6 | `SDI(MOSI)` | SPI write |
| 7 | `SCK` | SPI clock |
| 8 | `LED` | backlight制御（high点灯） |
| 9 | `SDO(MISO)` | SPI read（不要なら未接続可） |
| 10 | `T_CLK` | touch SPI clock |
| 11 | `T_CS` | touch chip select（low有効） |
| 12 | `T_DIN` | touch SPI input |
| 13 | `T_DO` | touch SPI output |
| 14 | `T_IRQ` | touch割り込み（touch検出時low） |

### pin定義（LCDWiki公式User Manual原文、9pin。touch用5pinを除く）

メーカーdatasheet（`msp2807.pdf`）とは別文書であるLCDWiki公式User Manual
（`2.8inch_SPI_Module_MSP2807_User_Manual_EN.pdf`、
sha256 `0e0d3e57ca24213841907d845e509545819ec7303f0f43584c521a3f57a1d72c`、2026-09-16取得）の
`Interface Description`表（3〜4ページ）を、原文のまま並べる。

| No. | Module Pin | 原文（User Manual, Interface Description表） |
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

同User Manualは、ESP32向けの推奨接続例を持たない。ESP32側のGPIO割り当ての正本は
[gpio-assignment.md](gpio-assignment.md)の`信号inventory`、`VCC`／`GND`の電源経路の安全条件の正本は
[power-budget.md](power-budget.md)と[tbd-register.md](tbd-register.md)の`HW-TBD-024`である。

## Touch controller

出典: moduleは上記と同じdatasheet（`msp2807.pdf`）。
controllerの挙動は、メーカー（SHENZHEN XPTEK TECHNOLOGY CO.,LTD）の`XPT2046 Data Sheet`（表紙は`2007.5`、全30ページ）による。

- URL: `https://grobotronics.com/images/datasheets/xpt2046-datasheet.pdf`（販売店のmirror。**XPTEK公式配布物との同一性は確認していない**）
- sha256: `90d1c9dcf8c53fc79e40c53f5045c3b6d7634826daece83326ff80e6076bc6c4`、取得日: 2026-10-21
- **資料の欠陥**: 表4（p.15、`VBAT`／`AUXIN`／`TEMP`を含む表）の見出しは`Differential Reference Mode (SER/DFR low)`だが、**単一端（`SER/DFR`＝1）の表の誤記と読む**（本文に基づく読み。資料内の訂正は無い）。pin表（p.9）の`DOUT`の説明は文が途切れている。本文が表を引く番号は実際の表番号とずれている（この節は表の見出しと中身で引く）

**電源電流の行（下表）だけは、メーカー自身のsiteの版による**（[#487](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/487)）。

- URL: `http://www.xptek.com.cn/uploadfile/download/201707171401161883.pdf`（中国語、26ページ。表紙に版の表記は読めなかった）
- sha256: `4041f60a16fe76523a53b689b2276b83b70844e48553c75a171622ed4a982073`、取得日: 2026-11-10
- **上の2007.5の版と同じ版かどうかも、2つの版の間で値が違うかも、確かめていない**
- **現物`U2`の刻印の`XPT2046`と、この資料の`XPT2046`（`-90`版かどうかを含む）が同じ品かは、刻印だけでは確かめられていない**

**下表の値のうち、「導出」と書いたものは、資料の記載から読んだ結果であり、資料が明記した値ではない。**
実機で確かめるまでは、導出と明記したまま扱う。

| 項目 | 値 |
|---|---|
| Module／controller識別情報 | Moduleは MSP2807（DISP-01と同一）。**controller ICは`XPT2046`（確定）。**現物裏面`U2`（TSSOP-16）の刻印を2026-08-13に読み取った（`XPT`ロゴ、`XPT2046`、ロット`ABDEAB`）。**メーカーdatasheetには型番の記載が無いため、刻印が唯一の根拠である**。`-90`版（`PENIRQ`のpull-upが約90 kΩ）かどうかは判別していない |
| Touch方式 | **4線式抵抗膜のtouch screen controller。**12 bit・125 kHz samplingのSAR型ADCを内蔵する（`General Description`、p.3）。入力は`XP`／`YP`／`XN`／`YN`の4線 |
| Interface | SPI（LCDとbusを共有し、`T_CS`で分ける）。信号は`T_CLK`／`T_CS`／`T_DIN`／`T_DO`／`T_IRQ`（資料の端子名は`DCLK`／`CS`／`DIN`／`DOUT`／`PENIRQ`）。資料にある`BUSY`は、14pinのmoduleには出ていない |
| 供給／logic電圧 | DISP-01と同一（VCC 3.3–5 V、logic 3.3 V TTL）。ICの規格は、`+VCC`が`Specified Performance`で2.7–3.6 V、`Operating Range`で2.2–5.25 V、`IOVDD`が1.5 V〜`VCC`（`Electrical Characteristics`、p.6）。3.3 V給電は`Specified Performance`の範囲内である |
| 電源電流（`VCC`と`IOVDD`の合計） | **XPTEK site版（2026-11-10取得）の`表1 XPT2046電気特性表`による。**条件は`VCC`＝+2.7 V、`fSAMPLE`＝125 kHz、`fCLK`＝2 MHz、内部参考電圧2.5 V。**静止電流**: 内部参考off、typ 280 µA・max 650 µA。内部参考on、780 µA（max欄なし）。`fSAMPLE`＝12.5 kHzで220 µA。power-down（`CS`＝`DCLK`＝`DIN`＝`IOVDD`）3 µA。同じ頁の図（p.8）は、`VCC`＝3.3 V付近・125 kHzで約280 µA、`IOVDD`側は約30 µAを示す（図から読んだ概数）。**`CS`をhighにすると直ちにpower-downに入り、変換は打ち切られる**（`PD`＝00は変換の間だけ上電する。同資料の電源管理の節）。**touch panelの駆動**: 駆動switchの導通抵抗`YP`・`XP`が5 Ω、`YN`・`XN`が6 Ω、`X`・`Y`の駆動電流は100 ms保持で50 mA（同表の注2は「50 mAを超えない」）。**touch panelの層の抵抗は、この資料にも本repositoryにも無い**。`PENIRQ`のpull-up（公称50 kΩ）は上の`IRQ polarity／type`行 |
| AddressまたはSPI mode | **Mode 0（`CPOL=0, CPHA=0`）。導出。**(a) `DIN`は`DCLK`の立ち上がりで取り込まれる（pin表、p.9）。(b) `DOUT`は`DCLK`の立ち下がりで出る（同。`tDO`＝`DCLK`の立ち下がりから`DOUT`有効まで最大200 ns、`Table 9`）。(c) Figure 12（p.23）の`DCLK`は、先頭のclockが立ち上がるまでlowである（idle low）。addressは無い（`CS`で選ぶ） |
| 検証済み最大bus速度 | **検証済みは無い（TBD。実機で`DOUT`が読めることを確かめる）。**資料から導ける上限は**2.5 MHz**（`tCH`＝`DCLK` high最小200 ns、`tCL`＝`DCLK` low最小200 ns、`Table 9`から周期400 ns以上。導出）。電気特性表の測定条件は`fCLK = 16 × fSAMPLE = 2 MHz`（`fSAMPLE`＝125 kHz） |
| IRQ polarity／type | **touch検出時にlow。**`PENIRQ`はactive lowで、`X+`入力が`Y−`側（power-down中は`Y−`switchがon）へtouch screenを介して引かれることでlowになる（`PENIRQ Output`、p.24）。内部pull-up付きの出力（公称50 kΩ、36 k〜67 kΩ。`logic low 0.35 × (+VCC)`を保証するには`X+`と`Y−`の間の合成抵抗が21 kΩ未満。`-90`版は公称90 kΩで30 kΩまで）。touch中lowが保たれるlevel出力と読める（導出。edge／levelの語は資料に無い）。`X`／`Y`／`Z`測定のあいだ`PENIRQ`は無効でlowになり、`VBAT`／`AUX`／温度の測定のあいだは無効でhighになる。最後の制御byteが`PD0=1`だと無効のままである。**資料は、制御byteを送るあいだ`PENIRQ`に結ぶ割り込みをmaskするよう勧める**（`PENIRQ Output`） |
| 制御byte | `S`（bit7、常に1）\|`A2 A1 A0`（bit6–4）\|`MODE`（bit3。0＝12 bit、1＝8 bit）\|`SER/DFR`（bit2。0＝差動、1＝単一端）\|`PD1 PD0`（bit1–0）（表6）。`PD`: `00`＝変換ごとにpower-down（`PENIRQ`有効。**最初の変換から有効**）、`01`＝reference off・ADC on（`PENIRQ`無効）、`10`＝reference on・ADC off（`PENIRQ`有効）、`11`＝常時電源on（`PENIRQ`無効）（表8）。差動modeのチャネル（表5）: `A2 A1 A0`＝`001`が`Y`位置、`101`が`X`位置、`011`が`Z1`、`100`が`Z2`。12 bit・差動・`PD=00`の制御byteは、`Y`＝`0x90`、`X`＝`0xD0`、`Z1`＝`0xB0`、`Z2`＝`0xC0`（導出。bit配置から組み立てた値） |
| Raw出力 | **12 bit、straight binary**（`DIGITAL INPUT/OUTPUT`表の`Data Format`、`Data Format`節）。**1回の変換は8 clockの転送3回（計24 clock）。**1回目で制御byteを送り（`DOUT`は無視する）、変換結果は2回目の転送から`DOUT`へ上位bitから出る（Figure 12）。2回目の転送の先頭bitは0、続く7 bitが`D11`〜`D5`、3回目の転送の上位5 bitが`D4`〜`D0`で、残りは0。したがって12 bitの値は`((rx[1] << 8) \| rx[2]) >> 3`と読める（**このbit位置と式は図からの導出であり、実機で、復号した値がtouch無しとtouch有りで妥当な範囲に収まることを確かめるまで確定しない**） |
| 座標／強度の動作 | `X`・`Y`は差動modeで測る（`ratiometric`。資料が推奨）。圧力は`Z1`と`Z2`（または`X`・`Y`・`Z1`）から接触抵抗を求める（`Pressure Measurement`、p.20。式(3)`Rtouch = RX-plate × X-Position/4096 × (Z2/Z1 − 1)`、式(4)）。**`RX-plate`（`X`面板の抵抗）はmoduleのtouch panelについて未測定であり、TBD** |
| Reset／起動sequence | **reset端子は無い。**電源投入後は、`CS=0`かつ`DCLK=IOVDD`で立ち上げるのでなければ、制御byteに`PD0=0`を書くまで約20 µAを流す（`Power Dissipation`、p.30）。**電源投入後は`PD1=0`の書き込みでreferenceをoffにする必要がある**（`Internal Reference`、p.15。後の書き込みなしにはoffにならない）。**`PD=00`の制御byteを送れば両方を満たす。**`CS`がhighになると変換を打ち切ってpower-downに入る（internal referenceはoffにならない） |
| 変換timing | `tACQ`（acquisition time）最小1.5 µs（`Table 9`）。`CS`の立ち下がりから最初の`DCLK`まで最小100 ns（`tCSS`）。`DIN`のsetupは`DCLK`の立ち上がりの前に最小100 ns、holdは立ち上がりの後に最小50 ns。`DOUT`は`CS`の立ち下がりから最大200 nsで有効、`CS`の立ち上がりから最大200 nsでdisable（**非選択時は`DOUT`がhigh impedanceになる**と読める。導出）。**`LCD-MISO`と`TOUCH-DOUT`は同じ線であり、`T_CS`がhighの間に`T_DO`が線を駆動しないことは、実機（`T_CS`の外部pull-upが効くこと）で確認していない** |
| Module pull-up | TBD（moduleの回路図は未確認。`T_CS`の外部10 kΩ pull-upは[gpio-assignment.md](gpio-assignment.md)が選定済み） |
| Calibration方法 | TBD。資料にcalibrationの手順の記載は無い |

## Accelerometer

**ICの値とmodule boardの値を分けて記録する。**ICの値はメーカーdatasheetで決まるが、module boardの値は
**そのboardの資料か現物でしか決まらない**（[AGENTS.md](../../AGENTS.md) 推測禁止）。

| 資料 | 状況 |
|---|---|
| [Analog Devices ADXL345 Data Sheet](https://www.analog.com/media/en/technical-documentation/data-sheets/adxl345.pdf) | **Rev. G。これを正の出典とする。**2026-08-12にブラウザで取得した（36page、sha256 `87ae2212498c35a6759d8732adee0ec9b9d8d60fa95688bc5904f1f07ceb8ff6`）。**CLIからは取得できない** |
| [Octopartがhostする ADXL345 Data Sheet](https://datasheet.octopart.com/ADXL345BCCZ.-Analog-Devices-datasheet-43345133.pdf) | **Rev. E**（作成日2015-05-28、40page）。2026-08-12にcurlで取得した。電気的特性はRev. Gと一致した |
| [SparkFunがhostするADXL345 Data Sheet](https://www.sparkfun.com/datasheets/Sensors/Accelerometer/ADXL345.pdf) | **Rev. 0**（作成日2009-05-29、24page）。2026-08-12に開けた |

**下表のICの値は、公式のRev. Gで確認した範囲である（ただし`tap・揺れの検出のregister`行を除く）。**page番号はRev. Gのものである。

**Rev. 0（[Revision 4](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/e7ee26ec0ad1ca3fdf9446bbc8cca98c6101bdfa/docs/hardware/sensor-datasheet-notes-history.md#revision履歴)までの出典）とRev. Gには差がある。**

| 項目 | Rev. 0 | Rev. G |
|---|---|---|
| 絶対最大定格 `VS`／`VDD I/O` | −0.3 V to +3.6 V | **−0.3 V to +3.9 V** |
| `Interface Voltage Range (VDD I/O)` | `VS ≤ 2.5 V`／`VS ≥ 2.5 V`の条件分岐 | 1.7 V–`VS`の単一表記 |
| `Supply Current` | 145 µA（>100 Hz）／40 µA（<10 Hz） | 140 µA（ODR ≥ 100 Hz）／30 µA（ODR < 10 Hz） |
| `Standby Mode Leakage Current` | 0.1 µA typ／2 µA max | 0.1 µA typ（max欄なし） |
| `Device Weight` | 20 mg | 30 mg |

Rev. Gの`REVISION HISTORY`によれば、**絶対最大定格はRev. 0→Aで改訂されている。Rev. 0の3.6 Vはsupersededである。**

### ICの値（Analog Devices ADXL345）

| 項目 | 値 |
|---|---|
| IC識別情報 | Analog Devices ADXL345 |
| 供給電圧（動作範囲） | `VS` 2.0–3.6 V（typ 2.5 V）。interface用の電源は別系統の`VDD I/O`で1.7 V–`VS`（typ 1.8 V）である（pin 6＝`VS`、pin 1＝`VDD I/O`）。Table 1、page 4。**これは動作範囲であって絶対最大定格ではない** |
| 絶対最大定格 | `VS`／`VDD I/O`とも**−0.3 V to +3.9 V**。Digital Pinsは`VDD I/O` + 0.3 Vか3.9 Vの**小さい方**、All Other Pinsは−0.3 V to +3.9 V。Acceleration 10,000 g（Unpowered／Poweredとも）。Output Short-Circuit Duration（Any Pin to Ground）は`Indefinite`。Temperature RangeはPowered／Storageとも−40°C to +105°C。Table 2、page 5。**電流の上限はこの表に記載が無い**（`HW-TBD-025`(b)、Issue [#3](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/3)） |
| 測定range | ±2 g／±4 g／±8 g／±16 g 選択式 |
| Interface（ICの対応） | I2C／SPI（3線式・4線式）の両対応 |
| Filter／FIFO機能 | **32段のFIFOを内蔵**（`embedded 32-level FIFO`）。modeは`bypass`／`FIFO`／`stream`／`trigger`の4種で、`FIFO_CTL` registerの`FIFO_MODE` bitsで選ぶ。**各modeの詳細な挙動と、driverでどれを使うかはTBD。**`accel-sample-15`の試験buildが使うmodeは、暫定の一般値として`deskcat_core::sensor::accel`が持つ（Rev. Gで確認していない） |
| Device ID register／value | `DEVID`（address `0x00`、Read Only）。**reset値`11100101`＝`0xE5`**（`The DEVID register holds a fixed device ID code of 0xE5 (345 octal)`）。Table 19 page 23、Register 0x00節 page 24 |
| Sensitivity変換 | 全g-rangeのfull resolutionで**256 LSB/g typ**（min 230／max 282）、Scale Factorは**3.9 mg/LSB typ**（min 3.5／max 4.3）。Table 1、page 3。**10-bit固定分解能で使う場合はg-rangeごとに異なる**（同表） |
| Output data rate | ICは**0.1–3200 Hz**に対応する（Table 1 page 3）。`BW_RATE` register（address `0x2C`）のrate codeで選び、reset値は`00001010`＝100 Hzである（Table 19 page 23）。data rateごとの消費電流はTable 7 page 13。tap検出のために100 Hz（`BW_RATE`＝`0x0A`）を明示して書くbuildは、`firmware/esp32/README.md`の「build構成と通電」の表にある |
| Interrupt pinと動作 | INT1（pin 8）／INT2（pin 9）の2本。**駆動形式はpush-pull固定である**（`Both interrupt pins are push-pull, low impedance pins`、page 19）。polarityは`DATA_FORMAT` register（address `0x31`）の`INT_INVERT` bitで選び、reset値が`00000000`であるため既定はactive-highである（Table 19 page 23、page 27）。割り当ては[gpio-assignment.md](gpio-assignment.md)が持つ |
| 起動／reset sequence | 電源投入時は**standby mode**であり、measurement modeへ入るcommandを待つ（Table 6 `Power Sequencing`、page 12）。`VS`がonで`VDD I/O`がoffの状態（`Bus Disabled`）は通信busへ競合を起こすため、**power-up時のこの状態を最短にする**と定めている。register map（Table 19、page 23）にsoftware reset registerは無い |
| I2Cアドレスの選択方式 | pin 12 `SDO/ALT ADDRESS`で選ぶ。**7-bit addressは`0x1D`（同pinをhigh）／`0x53`（同pinをGNDへ）**。**どちらになるかはmodule board上の実装で決まる**（下表`実装済みI2C address`と[tbd-register HW-TBD-004](tbd-register.md#hw-tbd-004)） |
| Calibration要件 | offset補正用に`OFSX`／`OFSY`／`OFSZ` register（address `0x1E`–`0x20`、reset値`00000000`）を持つ。scale factorは15.6 mg/LSBで、選択したg-rangeに依存しない（page 24）。手順は`OFFSET CALIBRATION`節（page 30） |
| tap・揺れの検出のregister | 正本は[tap/mod.rs](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/crates/deskcat-core/src/sensor/tap/mod.rs)（tap。**Rev. 0で読んだ値**）と[tap/shake.rs](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/crates/deskcat-core/src/sensor/tap/shake.rs)（揺れ。**Rev. Eで読んだ値**）のdocである。**どちらも公式のRev. Gとは照合していない** |

### module boardの値（秋月 M-06724）

**商品ページが404で資料が無いため、現物確認が唯一の根拠である**（[tbd-register HW-TBD-004](tbd-register.md#hw-tbd-004)）。

| 項目 | 値 |
|---|---|
| Module識別情報 | ADXL345モジュール（秋月 M-06724）。**IC刻印は`345B` / `#727` / `750B` / `PHIL`**（2026-08-13読了）。`345B`はAnalog DevicesのADXL345の刻印である |
| pin列 | 上段 `CS` `Vs` `GND` `VDD`、下段 `INT1` `INT2` `SDO` `SDA` `SCL`（2026-08-13確認。headerのsilkラベル）。**`Vs`ピンと`VDD`ピンの間は導通している（同一net。2026-09-05の非通電導通測定）。**2系統を独立に給電できる設計ではない。**この共通netがICの`VS`／`VDD I/O`それぞれへ直結しているか、直列抵抗が入るかは、IC足が小さくプローブを直接当てられずパターンを追っていないため未解決のまま残る** |
| 実装されているinterface（jumper設定） | TBD。**裏面の半田ジャンパ2箇所はいずれもオープンである**（2026-08-13確認）。ただし各ジャンパが何を選ぶかはboard資料が無く、パターンも追っていないため不明 |
| 実装済みI2C address | TBD。**`SDO`はheaderへ出ており、基板上で固定されていない。**したがってaddressは配線時に決まる |
| board上のregulatorの有無 | **非搭載（確定）。**2026-08-13の現物確認で、IC＋`C1`×2＋抵抗のみであり3端子部品が無いことを確認した |
| moduleへ入れてよい電圧 | 判定は済んでいる（[tbd-register HW-TBD-004](tbd-register.md#hw-tbd-004)）。**ICの動作上限3.6 Vも絶対最大定格3.9 Vも、それだけではboardの許容値と同一視しない。**headerからICまでの経路は未確認のまま残る。5 Vへ直結しない決まりは[power-budget.md](power-budget.md)の「周辺moduleを5 V railへ直結しない」が持つ |
| Module搭載pull-up | **`01C`（EIA-96で10 kΩ、1%）が4個**（2026-08-13確認）。ほかに`R2`＝`0`（0 Ωジャンパ）が1個。SDAへ2本、SCLへ2本付く（[gpio-assignment.md](gpio-assignment.md)の`I2C busの実効pull-up`節） |

必要なベンチ試験の根拠:

- 机の振動sample
- サーボ動作時sample

## Environmental sensor

出典: [Bosch BME280 Data Sheet](https://www.bosch-sensortec.com/media/boschsensortec/downloads/datasheets/bst-bme280-ds002.pdf)
（`BST-BME280-DS001-24`、Revision 1.24、2024年2月）、
[AE-BME280 製品説明書](https://akizukidenshi.com/goodsaffix/AE-BME280_manu_v1.1.pdf)（v1.1、2015-06-02）。2026-08-10取得。

| 項目 | 値 |
|---|---|
| Module／IC識別情報 | Module: AE-BME280（秋月 K-09421）。IC: Bosch BME280。6pin SIP（2.54 mmピッチ）、基板16×10 mm |
| 測定量 | 温度、湿度、気圧 |
| Interface | I2C（最大3.4 MHz）または SPI 4線式／3線式（最大10 MHz）、選択式。DeskCatはI2Cで使う（[hardware-bom.md](hardware-bom.md)の`ENV-01`）。`J1`〜`J3`の状態は下の`jumper（AE-BME280）`節が持つ |
| 供給／logic電圧（動作範囲） | VDD 1.71–3.6 V、VDDIO 1.2–3.6 V。**module上でVDDとVDDIOは接続済み**のため実効は1.71–3.6 V。**これは動作範囲であって絶対最大定格ではない** |
| 絶対最大定格 | `Voltage at any supply pin`（VDDとVDDIO）は**−0.3 V to +4.25 V**、`Voltage at any interface pin`は−0.3 V to `VDDIO` + 0.3 V。Storage temperature（≤65 % RH）は−45 °C to +85 °C、Pressureは0 to 20,000 hPa、ESDはHBM ±2 kV／CDM ±500 V／Machine model ±200 V。Bosch datasheet Revision 1.24のTable 5、page 13。**電流の上限はこの表に記載が無い**（`HW-TBD-025`(b)、Issue [#3](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/3)） |
| Address／select pin | I2C: `0x76`（`SDO`→GND、既定）／`0x77`（`SDO`→VDD）。I2C選択時は`J3`をはんだジャンパする |
| Device ID | register `0xD0`、reset値 `0x60` |
| 起動時間 | `t_startup` 2 ms（VDD > 1.58 V かつ VDDIO > 0.65 V を満たしてから最初の通信まで） |
| 測定／変換時間 | oversampling設定に依存。詳細はBosch datasheet |
| 測定range | 温度 -40〜+85 ℃、湿度 0〜100 %、気圧 300〜1100 hPa |
| 精度と分解能 | 精度（Bosch Rev 1.24の`Table 2`〜`Table 4`。条件つきの値）: 温度 ±0.5 ℃（0〜65 ℃。内部の温度センサーの値で、PCB温度・自己加熱・周囲温度に依存し、周囲より高いのが典型、と脚注7）、湿度 ±3 %RH（20〜80 %RH、25 ℃、hysteresis込み）、気圧 ±1.0 hPa（300〜1100 hPa、0〜65 ℃）。分解能: 温度 0.01 ℃、湿度 0.008 %、気圧 0.18 Pa |
| Calibration coefficientの処理 | `0x88`–`0xA1` と `0xE1`–`0xF0` の calibration data を読み出して補償演算に使う |
| CRC／data integrity動作 | 対象外 |
| Heaterがある場合の動作／電流 | Heaterなし |
| 推奨測定rate | firmwareは、Bosch datasheetのTable 7（weather monitoring）の推奨設定を使う。レジスタの値は[env.rs](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/firmware/esp32/src/env.rs)、周期は[env_report.rs](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/firmware/esp32/src/env_report.rs)が持つ |
| Module pull-up | I2C用 4.7 kΩ×2（SDA用R1、SCL用R2）を搭載。**`J1`／`J2`のはんだジャンパで接続を選択する。**DeskCatは`J1`／`J2`を付けない（[tbd-register.md](tbd-register.md)の`HW-TBD-005`の解決行）。bus全体の実効pull-upの式は[gpio-assignment.md](gpio-assignment.md)の`I2C busの実効pull-up`節が持つ |
| 消費電流 | sleep 0.1 µA（typ）／0.3 µA（max）、standby 0.2／0.5 µA、湿度測定 340 µA（85 ℃でのmax）、気圧測定 714 µA（-40 ℃でのmax）、温度測定 350 µA（85 ℃でのmax）。**いずれも動作値であって絶対最大定格ではない** |

pin配列: 1=`VDD`, 2=`GND`, 3=`CSB`, 4=`SDI`, 5=`SDO`, 6=`SCK`。

必要なベンチ試験の根拠:

- サーボ動作中の動作

### jumper（AE-BME280）

| jumper | 意味 | 2026-08-22の実測 | 現在の状態（2026-09-22時点。**根拠はユーザーの申告であり、実測ではない**） |
|---|---|---|---|
| `J1` | I2C時の SDA 用プルアップ（R1 4.7 kΩ）の選択 | **開放** | **開放のまま** |
| `J2` | I2C時の SCL 用プルアップ（R2 4.7 kΩ）の選択 | **開放** | **開放のまま** |
| `J3` | **I2C時にはんだでジャンパする**（`CSB`→VDD） | **開放** | **はんだ付け済み**（下の`J3をはんだ付けした（2026-09-07）`節） |

**SPI 4線式／3線式で使う場合は`J1`〜`J3`をすべてオープンにする。**

#### 現物の実装状態を実測で確定させた（2026-08-22）

2026-08-22時点では3つとも開放だった。

**方法**: モジュール単体、**電源を接続しない状態**で、pin間の抵抗を測った
（DT830Bの`Ω`の`20k`レンジ、最小単位10 Ω。`MEAS-03`）。
**判定は抵抗値で行う。**`J1`／`J2`が閉なら4.7 kΩのプルアップが繋がり、`J3`が閉なら`CSB`が`VDD`へ直結する。

| 測定 | 読み | 判定 |
|---|---|---|
| ゼロ点（プローブ同士を接触） | `0` | 測定が有効であることの確認 |
| `VDD`(pin1) ↔ `SDI`(pin4) | **開放** | **`J1`は開放** |
| `VDD`(pin1) ↔ `SCK`(pin6) | **開放** | **`J2`は開放** |
| `VDD`(pin1) ↔ `CSB`(pin3) | **開放** | **`J3`は開放** |
| `VDD`(pin1) ↔ `GND`(pin2) | 開放 | 電源間の短絡が無いことの確認 |
| `SDO`(pin5) ↔ `VDD`(pin1) | 開放 | **`SDO`は基板上でどこにも固定されていない** |
| `SDO`(pin5) ↔ `GND`(pin2) | 開放 | 同上 |

**`SDO`は基板上で固定されていない。**配線しないとI2Cアドレスが定まらない。開放か導通かの判定であり、`4.7 kΩ`の実測値は得ていない。

##### closeまでに要ること（実装と確認を含む）

`HW-TBD-005`は2026-11-11に閉じた（[tbd-register.md](tbd-register.md)）。

| # | 要ること | 状態 |
|---|---|---|
| 1 | `J1`／`J2`／`J3`の実装状態の確定 | **済**（2026-08-22。上の実測） |
| 2 | I2Cで使う場合の`J3`のはんだ付け | **済**（2026-09-07。**根拠はユーザーの申告で、測定値を持たない**） |
| 3 | bus全体の実効pull-upの計算と、`J1`／`J2`の判断 | **`J1`／`J2`の判断は済**（付けない）。**`Cb`は測っておらず、実効pull-upが有効範囲内であることの確認は[gpio-assignment.md](gpio-assignment.md)の受け入れchecklistが持つ** |
| 4 | I2Cアドレスの配線 | **済**（`SDO`→`GND`。2026-09-22、[EXP-015][exp-015]） |
| 5 | 実装後の動作確認（Device ID register `0xD0`の読み出し） | **読み出しで生byte `0x60`を得た**（2026-09-22、[EXP-015][exp-015]）。**`EXP-015`自身は一致の判定をしていない** |

#### J3をはんだ付けした（2026-09-07）

**`J3`ははんだ付け済みである。**閉じると`CSB`(pin3)が`VDD`(pin1)へ繋がる。実施日（2026-09-07）と確認方法（写真とテスター）は、
**2026-09-22のユーザーの申告による**（[EXP-014][exp-014]）。測定点・レンジ・読みの記録は残っていない。

- **`VDD`↔`CSB`間の導通を測定値として持っていない。**
- **`J1`／`J2`を2026-09-22に測り直していない。**
- **はんだ付けの品質（ブリッジ・未接合・隣接pinへの流れ）を判定していない。**

## Local decoupling

**この節がdatasheet由来のdecoupling指定の正である**（[tbd-register HW-TBD-029](tbd-register.md)）。
module搭載分で足りるか外付けが要るかの判断は、[power-budget.md](power-budget.md)の`local decouplingの外付け要否`節にある。

| device | datasheetの指定 | 出典 | module boardの実装 |
|---|---|---|---|
| **BME280（IC）** | `C1`／`C2`の推奨値は**100 nF**。`C1`はVDD–GND間、`C2`はVDDIO–GND間 | Bosch Revision 1.24のFigure 17（I2C）／Figure 18（4-wire SPI）／Figure 19（3-wire SPI）のNote | **AE-BME280は`C1` 0.1 µF（VDD用）／`C2` 0.1 µF（VDDIO用）を実装済み**（[AE-BME280説明書](https://akizukidenshi.com/goodsaffix/AE-BME280_manu_v1.1.pdf) v1.1の◆部品表）。推奨値100 nFと一致する |
| **ADXL345（IC）** | `CS` **1 µF tantalum**を`VS`へ、`CI/O` **0.1 µF ceramic**を`VDD I/O`へ、**supply pinの近くに**置くことを推奨する。追加のdecouplingが要る場合は**100 Ω以下**の抵抗またはferrite beadを`VS`と直列に入れるとよい。さらに`VS`のbypassを**10 µF tantalum ∥ 0.1 µF ceramic**へ増やすとノイズが改善しうる。**あわせて`VS`と`VDD I/O`を別電源にすることを推奨し、それができない場合は上記の追加filteringが要るとする。**ADXL345のGNDからpower supply GNDへの接続を**低impedance**に保つことも求めている（`noise transmitted through ground has an effect similar to noise transmitted through VS`） | Rev. Gの`POWER SUPPLY DECOUPLING`、page 29 | **TBD。**M-06724のboard資料が無く、実装済みの部品を現物でしか読めない（[tbd-register HW-TBD-004](tbd-register.md)の確認項目）。**`VS`と`VDD I/O`がboard上で結線されているかも未確認である** |
| **MSP2807（module）** | **記載が無いことを確認した。**[msp2807.pdf](https://akizukidenshi.com/goodsaffix/msp2807.pdf)の`Product Parameters`が持つ電気的仕様は`VCC power voltage`／`Logic IO port voltage`／`Power Consumption`（`TBD`と印字）の3つだけであり、decouplingにもbacklight駆動回路にも触れない | 同上（2026-08-12確認） | **TBD。**現物確認は[tbd-register HW-TBD-002](tbd-register.md)の確認項目であり、`HW-TBD-024`のbacklight回路確認と同じ機会に行える |

**`CS`は推奨値の1 µFを採る。**Table 1（page 3）の`CS = 10 µF tantalum, CI/O = 0.1 µF`は、datasheetの電気的特性を再現するための測定条件であって、
設計要件として提示されたものではない。page 29は10 µF ∥ 0.1 µFを「ノイズが改善しうる」追加策として位置づけている。
**先に推奨値を採り、実機で不足した場合に10 µF ∥ 0.1 µFへ上げる。**

**これはICへの指定に対する選択であって、外付け部品を発注する決定ではない。**
M-06724に何が実装済みかが未確認である以上、外付けの要否そのものが決まっていない（`HW-TBD-004`）。

## 共有I2Cのreview

正確なdevice選定後、次を確認する。

- [ ] Clock stretchingとrepeated-start要件に対応している
- [ ] Timeoutとbus recovery動作を定義した
- [ ] 組み立て後の配線でwaveformを取得した

## 共有SPIのreview

正確なdevice選定後、次を確認する。

- [ ] 非選択時のMISO動作が明確である
- [ ] 組み立て後のハードウェアを基準に速度を検証した

[exp-014]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-014-env-01bme280のj3はんだジャンパの実施記録
[exp-015]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-015-accel-01adxl345env-01bme280のesp323v3-pin給電による初回通電とdevice-id読み出し
[exp-018]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-018-disp-01msp2807横向きの向きの決定と単色fill色の並び四隅の写真記録idの読み出しの打ち止め
