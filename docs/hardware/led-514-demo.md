# #514 発光ダイオードのデモ回路案

> 状態: 初回デモの配線案と、点灯試験用のfirmware（`bringup-led-514`）。実機で確かめたこと：赤だけ・白だけ・両方の点灯試験（2026-10-12、[EXP-025][exp-025]）。組み直した板での書き込み、`R`両端の電圧（赤1.38 V、白0.53 V）、`boot:` logの行（`rst:0x1 (POWERON_RESET),boot:0x12 (SPI_FAST_FLASH_BOOT)`）、3V3の列の電圧（3.34 V）（2026-10-31、[EXP-052][exp-052]）。`段階的な確認`の4（2026-11-22、[EXP-069][exp-069]）。リセット中（USBのRTSでENをLowに保った間）のGPIO2・GPIO5が0であることと、`R`両端の電圧（赤1.37 V、白0.53 V）を330 Ω（表示の値）で割った電流の推定（赤約4.15 mA、白約1.61 mA）（2026-11-23、[EXP-072][exp-072]）。電圧と電流の値は記録で、合否には使わない。
> **未了:** 起動の途中（リセットの解除からfirmwareがGPIOを設定するまで）の電位、電流の測定、筐体への取付。`surprised`と拒否された`happy`で赤が点かないことは、実機で確かめていない。製品build（featureなし）を実機で動かした記録は無い（build-onlyの確認まで）。
> LEDの2枝を足して通電することは、2026-10-12にユーザーが承認した（その電流は安全側の仮定として`3V3`系に数える。[#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-6124265343)。下の`3V3 pinへ負荷を足す条件`）。
> 対象: 筐体から見える白1本（通信）と赤1本（猫の反応）。フォトICダイオードは使わない。

## 判断の出所

| 判断 | 誰が | 記録 |
|---|---|---|
| 用途（通信状態1本、猫の演出1本）と本数（計2本） | ユーザーが承認（2026-10-01） | [#514](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514)本文 |
| 色の割当て（白＝通信、赤＝猫）と表示の意味 | ユーザーの（原文省略）を受けてAIが選定（2026-10-01） | 同上 |
| GPIO2／5、10 kΩ、配線、点滅周期・点灯時間 | AI（作業セッション）が選定し、人間が承認した（2026-11-15、VM側のPMのセッション） | この文書 |
| LEDの2枝を足して通電すること（その電流は安全側の仮定として`3V3`系に数える。規則「起動時GPIOが未確認なら実機駆動しない」の例外として、起動時の状態が未確認のまま駆動すること、`U2`の熱shutdownまでの余裕の縮小、白が3.3 Vで見えない可能性を含む） | ユーザーが承認（2026-10-12） | [#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-6124265343) |
| 購入した抵抗（330 Ωと10 kΩ）の値をテスターで測らない。品は袋の表示（メーカーと型番）で確かめる | ユーザー（2026-10-12） | [#538のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/538#issuecomment-6124219128)。袋の表示の確認は[同6124184737](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/538#issuecomment-6124184737) |
| 電流制限抵抗は330 Ω（FAITHFUL LINK `CF25J330RB`）にする。W数はメーカーのdatasheetで確かめた値を使う。W数を確かめられない手持ちの270 Ωは使わない | 抵抗値と品はAIが選定し、人間が承認した（2026-11-15、VM側のPMのセッション）。W数の扱いはPMの判断 | [#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-5964034773) |

## 役割と表示

ESP32が両LEDを駆動する。通信LEDはESP32が自分のprotocol受信状態から判定し、Piが停止しても通信未成立を示せるようにする。Piは撫でられたときの猫の反応を決め、ESP32は受け取った反応を赤LEDへ反映する。これは[プロジェクトの役割分担](../../AGENTS.md#プロジェクト境界)に沿う。

| LED | デモで表示する状態 | 実装上の前提 |
|---|---|---|
| 白 `LED-COMM-01` | ESP32が起動中でPiとの通信が未成立・喪失なら1秒周期で点滅（0.5秒ずつ）。通信が継続して成立すれば点灯 | 成立・喪失を決めるheartbeat／timeoutは[PROTO-TBD-010](../protocol/esp32-pi-protocol.md)と[HW-TBD-017](tbd-register.md)に依存する。白は見張りが生きている間（`PiLink::link_alive`）だけ点灯する。点滅は「通信の成立と継続を確認できていない」の表示であり、点灯が無いことを通信の異常と読まない |
| 赤 `LED-REACT-01` | Piが撫でられた反応として`happy`を指示したら1秒点灯し、通常時は消灯 | `pi_link`が`set_expression`の`happy`を受理した（session・値の範囲・LCDの準備の判定を通った）ときに赤を1秒（`LED_REACT_PULSE_MS`。一般値）点けて消す。点灯中に再び受理したら、その時刻から数え直す。拒否された`happy`では点かない |

ESP32自体の電源断はLEDの消灯にしか見えない。白の消灯を「通信正常」と解釈しない。

## 初回デモの配線案

ESP32 boardのGPIOから電流を出し、GPIOとLEDの間にそれぞれ独立した電流制限抵抗`R`を入れる。LEDの向きは現物の極性を確認する。

```text
白: ESP32 GPIO2 (J3-15) ─ R ─ 白LEDのアノード → カソード ─ GND
    GPIO2 ─ 10 kΩ ─ GND                     (起動時のLowを維持)

赤: ESP32 GPIO5 (J3-10) ─ R ─ 赤LEDのアノード → カソード ─ GND
    GPIO5 ─ 10 kΩ ─ GND                     (起動時のLowを定める)
```

白はGPIO2を、赤はGPIO5をHighにすると点灯する。どちらもGPIOから電流を出す向き（source）で駆動する。GPIOが電流を引き込む向き（sink）には、絶対最大や保証値（max）が公開されていない。公開されているのは`IOL`のtyp 28 mAだけである（[GPIO Assignment](gpio-assignment.md)）。そのためsinkでは使わない（下の`電流の見積もりと残る観察`）。

**起動時の電位。**[ESP32-WROOM-32D／32U datasheet v2.8](https://documentation.espressif.com/esp32-wroom-32d_esp32-wroom-32u_datasheet_en.pdf)の§3 Table 4は、strapping pinの既定をGPIO2がpull-down、GPIO5がpull-upとする。外部10 kΩはどちらもpull-downとして置く。同§3.1 Table 6はdownload bootを「GPIO0＝0かつGPIO2＝0」とし、GPIO2のLowはこれと整合する。同§3.4 Table 8によれば、GPIO5が効くのはMTDOとの組でのSDIO slaveのtimingだけであり、外部pull-downでGPIO5をLowに定めると、その組は（MTDO＝1、GPIO5＝0）になる。DeskCatはSDIO slaveを使わない。GPIO0／12／15には触れないので、MTDO（GPIO15）は既定のpull-up（boot logを出す側。同§3.3 Table 7）のままである。**reset中とreset直後の内部pullは[ESP32 Series Datasheet](https://documentation.espressif.com/esp32_datasheet_en.pdf) v5.3のA.4 `IO_MUX`による（[GPIO Assignment](gpio-assignment.md)の`reset時のpin状態`）。その後、bootloaderが動く区間の実際の電位は確かめていない。**

**board上の接続。**[ESP32-DevKitC V4回路図](https://dl.espressif.com/dl/schematics/esp32_devkitc_v4-sch.pdf)（`ESP32_DevKitc_V4`、2017-12-06。この基板に当てる理由は[GPIO Assignment](gpio-assignment.md#board識別情報)）では、IO2とIO5がつながる先はmodule、未実装の`ESP32_WROVER(NC)` footprint、header `J3`だけである。WROOM-32D datasheet v2.8のFigure 5（module回路図）では、内蔵flashの`/CS`は`SCS/CMD`であり、GPIO5はmoduleのpin 29（IO5）へ出ているだけである。**回路図の上では、board上にLED、pull抵抗、コンデンサは無い。**現物の導通は測っていない。

**抵抗`R`。**330 Ω（`J = ± 5%`、70 ℃まで1/4 W）の`CF25J330RB`を使う。`CF25J330RB`以外の抵抗は使わない。品の識別と資料は[hardware-bom.md](hardware-bom.md)の`RES-LED-01`が持つ。この抵抗値の定格連続使用電圧は、CF seriesのdatasheetの式 RCWV＝√(定格電力×抵抗値) で約9.1 V（計算）で、想定の最大3.6 Vはその内側である。**使う2本は、袋の表示（メーカーと型番）で品を確かめる。値のテスター実測は行わない**（`判断の出所`）。10 kΩは手持ちの`RES-PULL-01`から2本を使う。電流制限抵抗を省略しない。

### 電流の見積もりと残る観察

抵抗はdatasheetの許容差（`J = ± 5%`）の下限、公称の−5%の313.5 Ωとして、LEDを短絡した最悪側を、ESP32 moduleの推奨給電上限3.6 V（ESP-WROOM-32D datasheet v2.8 §5.2 Table 14）で見積もる。

```text
1枝の電流の見積もり    I_max = 3.6 V / 313.5 Ω ≈ 11.5 mA
抵抗の損失の見積もり    P_max = (3.6 V)² / 313.5 Ω ≈ 41.3 mW
pull 1本の電流          3.6 V / 5 kΩ ≈ 0.72 mA
3V3系に数える増分の見積もり 2 × I_max + 2 × 0.72 mA ≈ 24.4 mA
```

pullの10 kΩ（`RES-PULL-01`）は許容差の記録が無いため、[Power Budget](power-budget.md)と同じく抵抗の半分（5 kΩ）として見積もる。

`I_max`は、白LEDのDC絶対最大30 mA、赤LEDの50 mAより低い。LEDが短絡すると、GPIO2とGPIO5はそれぞれ`I_max`を出す（source）。ESP-WROOM-32D datasheet v2.8 §5.1 Table 13（Absolute Maximum Ratings）は`Cumulative IO output current`をmax 1,100 mAとし、その表のNote 1は、3つのpower domainのIOをHighで出力してGNDへつないだ24時間の試験の後も正常に動いたとする（GPIO2は`VDD3P3_RTC`、GPIO5は`VDD3P3_CPU`）。firmwareはdrive strengthをESP-IDFの既定のままにする。`P_max`（41.3 mW）は、datasheetの70 ℃での定格1/4 W（250 mW）の約17%である（計算）。**これは回路計算であり、実機測定ではない。**

白LED [`OSPW5111B-QR`](https://akizukidenshi.com/goodsaffix/OSPW5111B-QR.pdf)のVfは20 mA・25 ℃で2.8–4.0 Vなので、3.3 Vで期待する明るさは保証できない。不足する場合は5 V系とスイッチ素子を使う回路を別途検討する。赤は[`OSHR5161A-QR`](https://akizukidenshi.com/goodsaffix/OSHR5161A-QR.pdf)である。品の識別は[hardware-bom.md](hardware-bom.md)の`LED-COMM-01`／`LED-REACT-01`が持つ。筐体の取付位置は[#34](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/34)と合わせて決める。

## `3V3` pinへ負荷を足す条件

**LEDは`3V3` pinにつながない（GPIO → `R` → LED → GND）。LEDの電流はGPIOから出るが、その電流が`3V3` pinを経由するかは記録が無く、安全側の仮定として`3V3`系に数える。この仮定のもとで、LEDをこの条件の対象に入れる。**

**この条件は、2026-10-12にユーザーが承認して満たした**（[#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-6124265343)）。承認の範囲は、LEDの2枝を足して通電してよいこと（その電流は安全側の仮定として`3V3`系に数える）である。規則の例外として、起動時の状態が未確認のまま駆動することと、下の残余riskを含む。

ESP32 boardの`3V3` pinから外部負荷を取ること（段階B-2a）は許可されておらず、許可の条件は[HW-TBD-023](tbd-register.md#hw-tbd-023)の`妨げる対象`が持つ。ほかの例外は`ACCEL-01`／`ENV-01`（[#445](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/445)）と`DISP-01`（[#461](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/461)）である。

- **増える電流の見積もり。**LEDが短絡した場合の計算値は、330 Ωの許容差の下限で各枝約11.5 mA、pullを含めた増分は約24.4 mAである（上の`電流の見積もりと残る観察`）。
- **通常動作の余裕。**`3V3`系の合計は、#461の見積もりの約245.4 mAに増分を足して約270 mAで、[Power Budget](power-budget.md)の`3V3 pinの限界（2026-12-06）`の節が決めた上限538.8 mAに対して約2.0倍である。typ値を含む見積もりであり、worst-caseは未確定のままである。LEDを含む今の接続の扱いは、同節の`所有者の承認`の箇条が持つ。`U2`（UMW `LD1117-3.3`）の損失の増分は、USB給電（`Vin`＝5 V）で約41 mW、温度上昇は約3.7 ℃増える（計算）。
- **故障時の熱の余裕が小さくなる。**`DISP-01`の`R5`の先が短絡した場合の電流は約646.5 mA、そのとき働きうる保護は`U2`の熱shutdown（`TSD` typ 150 ℃）だけで、`TJ`は約141 ℃、`TSD`まで約9 ℃である（[HW-TBD-024](tbd-register.md#hw-tbd-024)の2026-09-23追記）。LEDの増分を足すと約671 mA、`TJ`は約144.8 ℃で、**`TSD`までの余裕は約5.2 ℃に縮む**（計算）。**この温度は、[Power Budget](power-budget.md)の`3V3 pinの限界（2026-12-06）`の節が決めた限界の`TJ` 125 ℃を超えている。**それを残る危険として受け入れた承認と、その条件・期限は、同節の`所有者の承認`の箇条が持つ。#461の記録は、`U2`の電流制限（`Ilimit` min 1.25 A）か熱shutdownによるrail低下・reset・表示不良を受け入れたとは書いていない。

- **残余risk（承認の文に入れる）：**
  - `U2`の余裕はtyp値を含む見積もりで、worst-caseは未確定である。`DISP-01`の`R5`の先が短絡する故障では、`TSD`までの余裕が約9 ℃から約5.2 ℃に縮む（計算）。
  - firmwareの初期化で、両pinとも、向きの設定と消灯levelの設定の間に出力registerの値が一瞬出る。その値が点灯側か消灯側かも、長さも確かめていない（下の`点灯試験用のfirmware`の1）。

GPIO2／GPIO5の起動時の出力registerの値は、ESP32 Technical Reference Manual v5.8の§6.13.1（`GPIO_OUT_REG`、`GPIO_ENABLE_REG`）がresetの値を規定しておらず（全bit `x`）、ESP-IDF v5.5.3とesp-idf-hal 0.46.2にはレベルを先に設定する経路が無い。ROMの挙動と実機の電位は確かめていない（[#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-6124124400)）。

## 点灯試験用のfirmware

両pinを駆動するbuild、表示の動作、logは[led.rs](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/firmware/esp32/src/led.rs)のdocが持つ。値は`firmware/esp32/src/config.rs`の`LED_*`定数、build commandは[検証済みコマンド](../toolchains/verified-commands.md)が正本である。点灯試験（下の2）を行うのは`bringup-led-514`付きbuildだけである。

1. `Peripherals::take()`の直後に両pinを出力にし、消灯側（Low）へ設定する（製品buildも同じ）。**向きの設定と消灯levelの設定の間に、出力registerの値が一瞬出る。その値が点灯側（High）か消灯側かも、長さも確かめていない。**`unsafe`を使わずにこの区間を無くす方法は見つけていない（試していない）。電流は`R`で制限される。
2. 起動時のbring-upが終わった時刻（`main.rs`の`bringup_done_ms`）から、赤だけ→白だけ→両方を10秒ずつ点ける（点灯試験）。
3. その後（製品buildは起動直後から）は、上の`役割と表示`のとおり表示する。

UART0のlogには、区間が変わるたびに`led phase=<lamp_red|lamp_white|lamp_both|link_unconfirmed|link_up> white=<on|off> red=<on|off> uptime_ms=<…>`が、赤を点けるたびに`led_react_pulse uptime_ms=<…> hold_ms=<…>`が出る。pinの初期化に失敗すると`led_init_error`を出し、LEDを使わずに起動を続ける。

flashと実機試験は、ESP32 Flash / HIL端末で行う（[Machine Profiles](../toolchains/machine-profiles.md)）。2026-10-12の書き込みと各回の通電の承認の記録は[#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-6125689974)にある。

## 段階的な確認

0. 上の`3V3 pinへ負荷を足す条件`を満たしたことを確認する（人間の承認の記録がある）。
1. 電源を切った状態でGPIO番号、3V3・GND、LEDの極性を確認する。`R`の袋の表示で、メーカーがFAITHFUL LINKで型番が`CF25J330RB`であることを確かめて記録する（[#538](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/538)の袋の表示の記録と同じ品であること）。違う品は使わない。各枝で`R`がLEDと直列に入っていることを目で確かめる。
2. まず赤の枝（`R`、赤LED、GPIO5の10 kΩ pull-down）だけを配線し、GPIO2には何もつながない。`bringup-led-514`付きのbuildで起動する。起動・reset中に消灯していること、logが`lamp_red`と`lamp_both`の区間だけ点灯すること（`lamp_white`と`link_unconfirmed`と`link_up`では消灯）を、人間の監視下で確認する。**pinの初期化の瞬間に一瞬光ることはありうる**（上の`点灯試験用のfirmware`の1）。`lamp_white`の区間や`link_unconfirmed`・`link_up`に入った後も点いたままなら異常として止める。点灯中に`R`の両端電圧をテスターで読み、電圧÷330 Ωを電流の推定値として記録する。**この値は記録であり、合否には使わない**（[Power Budget](power-budget.md)の`電流の測定点と読みの確かさの基準`。読みを合否に使える条件は[#525](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/525)が持つ）。次に赤の枝を外し、白の枝（`R`、白LED、GPIO2の10 kΩ pull-down）だけで同じ確認を行う（`lamp_white`と`lamp_both`で点灯し、その後は`link_up`の間は点灯、`link_unconfirmed`の間は点滅）。白が3.3 Vで見えなければ回路を見直す。
3. 両方を接続し、起動・reset・書き込み時に想定外の点灯や起動失敗がないか確認する。ESP32の`boot:` logでstrapping値と起動modeを確認する。電源railの電圧、LEDの電流、発熱の有無を記録する。
4. `no-touch-487,led-no-touch-514`のbuildを書き込み、起動直後から白が1秒周期で点滅すること、Piから`set_expression`の`happy`を送ったときだけ赤が約1秒点いて消えること（`neutral`／`surprised`と、拒否された`happy`では点かない）、log に`led_react_pulse`が出ることを確認する。白の点灯（見張りが生きている間）と、Pi停止で点滅へ戻る表示も確認する。通電は[Power Budget](power-budget.md)の`touchを読まない製品build（no-touch-487）の通電の条件`とユーザーの承認による。表示試験だけでservoの通信断安全試験を代替しない。

回路変更後の初回通電は[Hardware Safety Policy](../governance/hardware-safety-policy.md)に従い人間が監視する。段階C（合成給電）の境界は[Power Budget](power-budget.md)の`#514のLEDを追加する場合の差分`にある（23 ℃前提、実測前）。LEDの2枝を足して通電することの承認は、上の`3V3 pinへ負荷を足す条件`にある。書き込みと初回通電の承認は、その都度別に取る。

[exp-025]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-025-追加ledの点灯試験赤だけ白だけ両方
[exp-052]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-052-組み直した3枚の板で初回通電しbringup-led-514のled点灯と導通を取った
[exp-069]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-069-514-の段階的な確認4no-touch-487led-no-touch-514-の-build-を-pi-とつなぎ白と赤の-led-の表示を見た
[exp-072]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-072-514-の残りの測定リセット中の-gpio2gpio5-の電位と赤と白の-led-の電流抵抗の両端の電圧から
