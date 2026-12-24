# #514 発光ダイオードのデモ回路案

> 状態: 初回デモの配線案と、点灯試験用のfirmware（`bringup-led-514`）。点灯試験（[EXP-025][exp-025]、[EXP-052][exp-052]）、Piとつないだ表示（`段階的な確認`の4。[EXP-069][exp-069]）、リセット中（USBのRTSでENをLowに保った間）のGPIO2・GPIO5が0であること（[EXP-072][exp-072]）は、実機で確かめた。
> **未了:** 起動の途中（リセットの解除からfirmwareがGPIOを設定するまで）の電位、電流の測定、筐体への取付。`surprised`と拒否された`happy`で赤が点かないことは、実機で確かめていない。2026-12-15に製品build（featureなし）を通電したが、LEDの表示を確かめた記録は無い。
> 対象: 筐体から見える白1本（通信）と赤1本（猫の反応）。フォトICダイオードは使わない。

## 判断の出所

| 判断 | 誰が | 記録 |
|---|---|---|
| 用途と本数（計2本） | ユーザーが承認（2026-10-01） | [#514](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514)本文 |
| 色の割当て（白＝通信、赤＝猫）と表示の意味 | AIが選定（2026-10-01） | 同上 |
| GPIO2／5、10 kΩ、配線、点滅周期・点灯時間 | AIが選定し、人間が承認した（2026-11-15、VM側のPMのセッション） | この文書 |
| LEDの2枝を足して通電すること | ユーザーが承認（2026-10-12）。範囲は下の`3V3 pinへ負荷を足す条件` | [#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-6124265343) |
| 購入した抵抗（330 Ωと10 kΩ）の値をテスターで測らない。品は袋の表示（メーカーと型番）で確かめる | ユーザー（2026-10-12） | [#538のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/538#issuecomment-6124219128) |
| 電流制限抵抗は330 Ω（`CF25J330RB`）にする。W数はメーカーのdatasheetで確かめた値を使う。W数を確かめられない手持ちの270 Ωは使わない | 抵抗値と品はAIが選定し、人間が承認した（2026-11-15、VM側のPMのセッション）。W数の扱いはPMの判断 | [#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-5964034773) |

## 役割と表示

ESP32が両LEDを駆動する。通信LEDはESP32が自分のprotocol受信状態から判定し、Piが停止しても通信未成立を示せるようにする。判定の細目は[led.rs](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/firmware/esp32/src/led.rs)のdocが持つ。

| LED | デモで表示する状態 |
|---|---|
| 白 `LED-COMM-01` | Piとの通信が未成立・喪失なら1秒周期で点滅（0.5秒ずつ）。通信が継続して成立すれば点灯。成立・喪失を決めるheartbeat／timeoutは[PROTO-TBD-010](../protocol/esp32-pi-protocol.md)と[HW-TBD-017](tbd-register.md)に依存する |
| 赤 `LED-REACT-01` | Piが撫でられた反応として`happy`を指示し、ESP32が受理したら1秒点灯する（一般値）。通常時は消灯。拒否された`happy`では点かない |

白の点滅は「通信の成立と継続を確認できていない」の表示であり、点灯が無いことを通信の異常と読まない。ESP32自体の電源断はLEDの消灯にしか見えない。白の消灯を「通信正常」と解釈しない。

## 初回デモの配線案

ESP32 boardのGPIOから電流を出し、GPIOとLEDの間にそれぞれ独立した電流制限抵抗`R`を入れる。LEDの向きは現物の極性を確認する。

```text
白: ESP32 GPIO2 (J3-15) ─ R ─ 白LEDのアノード → カソード ─ GND
    GPIO2 ─ 10 kΩ ─ GND                     (起動時のLowを維持)

赤: ESP32 GPIO5 (J3-10) ─ R ─ 赤LEDのアノード → カソード ─ GND
    GPIO5 ─ 10 kΩ ─ GND                     (起動時のLowを定める)
```

どちらもHighで点灯する。GPIOが電流を引き込む向き（sink）は、絶対最大も保証値（max）も公開されていない（公開は`IOL`のtyp 28 mAだけ。[GPIO Assignment](gpio-assignment.md)）ため使わない。

**起動時の電位。**[ESP32-WROOM-32D／32U datasheet v2.8](https://documentation.espressif.com/esp32-wroom-32d_esp32-wroom-32u_datasheet_en.pdf)の§3 Table 4は、strapping pinの既定をGPIO2がpull-down、GPIO5がpull-upとする。外部10 kΩはどちらもpull-downとして置く。同§3.1 Table 6はdownload bootを「GPIO0＝0かつGPIO2＝0」とし、GPIO2のLowはこれと整合する。同§3.4 Table 8によれば、GPIO5が効くのはMTDOとの組でのSDIO slaveのtimingだけであり、DeskCatはSDIO slaveを使わない。GPIO0／12／15には触れない。**reset中とreset直後の内部pullは[GPIO Assignment](gpio-assignment.md)の`reset時のpin状態`による。その後、bootloaderが動く区間の実際の電位は確かめていない。**

**board上の接続。**[ESP32-DevKitC V4回路図](https://dl.espressif.com/dl/schematics/esp32_devkitc_v4-sch.pdf)（この基板に当てる理由は[GPIO Assignment](gpio-assignment.md#board識別情報)）では、IO2とIO5がつながる先はmodule、未実装の`ESP32_WROVER(NC)` footprint、header `J3`だけである。module内（WROOM-32D datasheet v2.8のFigure 5）でも、GPIO5はpin 29へ出ているだけである。**回路図の上では、board上にLED、pull抵抗、コンデンサは無い。**現物の導通は測っていない。

**抵抗`R`。**330 Ω（`J = ± 5%`、70 ℃まで1/4 W）の`CF25J330RB`を使う。`CF25J330RB`以外の抵抗は使わない。品の識別、資料、定格連続使用電圧は[hardware-bom.md](hardware-bom.md)の`RES-LED-01`が持つ。10 kΩは手持ちの`RES-PULL-01`から2本を使う。電流制限抵抗を省略しない。

### 電流の見積もりと残る観察

抵抗は許容差の下限（公称の−5%の313.5 Ω）、LEDは短絡した最悪側、電圧はESP32 moduleの推奨給電上限3.6 V（ESP-WROOM-32D datasheet v2.8 §5.2 Table 14）で見積もる。pullの10 kΩは許容差の記録が無いため、抵抗の半分（5 kΩ）として見積もる。**これは回路計算であり、実機測定ではない。**

```text
1枝の電流の見積もり    I_max = 3.6 V / 313.5 Ω ≈ 11.5 mA
抵抗の損失の見積もり    P_max = (3.6 V)² / 313.5 Ω ≈ 41.3 mW
pull 1本の電流          3.6 V / 5 kΩ ≈ 0.72 mA
3V3系に数える増分の見積もり 2 × I_max + 2 × 0.72 mA ≈ 24.4 mA
```

- `I_max`は、白LEDのDC絶対最大30 mA、赤LEDの50 mAより低い（品と資料は[hardware-bom.md](hardware-bom.md)の`LED-COMM-01`／`LED-REACT-01`）。
- GPIOの側は、ESP-WROOM-32D datasheet v2.8 §5.1 Table 13（Absolute Maximum Ratings）が`Cumulative IO output current`をmax 1,100 mAとする。drive strengthはESP-IDFの既定のままにする。
- `P_max`は、datasheetの70 ℃での定格1/4 W（250 mW）の約17%である。
- 白LEDのVfは20 mA・25 ℃で2.8–4.0 Vなので、3.3 Vで期待する明るさは保証できない。

## `3V3` pinへ負荷を足す条件

**LEDは`3V3` pinにつながない（GPIO → `R` → LED → GND）。その電流が`3V3` pinを経由するかは記録が無く、安全側の仮定として`3V3`系に数える。この仮定のもとで、LEDをこの条件の対象に入れる。**

**この条件は、2026-10-12にユーザーが承認して満たした**（[#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-6124265343)）。承認の範囲は、LEDの2枝を足して通電してよいこと（その電流は安全側の仮定として`3V3`系に数える）である。規則「起動時GPIOが未確認なら実機駆動しない」の例外として、起動時の状態が未確認のまま駆動することと、白が3.3 Vで見えない可能性と、下の残余riskを含む。

ESP32 boardの`3V3` pinから外部負荷を取ること（段階B-2a）は許可されておらず、許可の条件は[HW-TBD-023](tbd-register.md#hw-tbd-023)の`妨げる対象`が持つ。ほかの例外は`ACCEL-01`／`ENV-01`（[#445](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/445)）と`DISP-01`（[#461](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/461)）である。

通常動作の合計の電流と上限538.8 mAとの比べ、LEDを含む今の接続を続ける所有者の承認と条件・期限は、[Power Budget](power-budget.md)の`3V3 pinの限界（2026-12-06）`の節が持つ。

**残余risk：**

- `U2`の余裕はtyp値を含む見積もりで、worst-caseは未確定である。
- **故障時の熱の余裕が小さくなる。**`DISP-01`の`R5`の先が短絡した場合の電流は約646.5 mA、`TJ`は約141 ℃で、働きうる保護は`U2`の熱shutdown（`TSD` typ 150 ℃）だけである（[HW-TBD-024](tbd-register.md#hw-tbd-024)）。LEDの増分を足すと約671 mA、`TJ`は約144.8 ℃で、**`TSD`までの余裕は約9 ℃から約5.2 ℃に縮む**（計算）。**この温度は、Power Budgetの同じ節が決めた限界の`TJ` 125 ℃を超えている。**それを残る危険として受け入れた承認と、その条件・期限は、2026-10-12の承認とは別で、同節の`所有者の承認`の箇条が持つ。#461の記録は、`U2`の電流制限（`Ilimit` min 1.25 A）か熱shutdownによるrail低下・reset・表示不良を受け入れたとは書いていない。
- firmwareの初期化で、両pinとも、向きの設定と消灯levelの設定の間に出力registerの値が一瞬出る。その値が点灯側（High）か消灯側（Low）かも、長さも確かめていない。電流は`R`で制限される。

GPIO2／GPIO5の起動時の出力registerの値は、ESP32 Technical Reference Manual v5.8の§6.13.1がresetの値を規定しておらず、ESP-IDF v5.5.3とesp-idf-hal 0.46.2にはレベルを先に設定する経路が無い。ROMの挙動と実機の電位は確かめていない（[#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-6124124400)）。

## 点灯試験用のfirmware

両pinを駆動するbuild、表示の動作、logは[led.rs](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/firmware/esp32/src/led.rs)が、値は`firmware/esp32/src/config.rs`の`LED_*`定数が、build commandは[検証済みコマンド](../toolchains/verified-commands.md)が持つ。点灯試験を行うのは`bringup-led-514`付きbuildだけで、赤だけ→白だけ→両方を10秒ずつ点ける。

flashと実機試験は、ESP32 Flash / HIL端末で行う（[Machine Profiles](../toolchains/machine-profiles.md)）。2026-10-12の書き込みと各回の通電の承認の記録は[#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-6125689974)にある。

## 段階的な確認

回路変更後の初回通電は[Hardware Safety Policy](../governance/hardware-safety-policy.md)に従い人間が監視する。書き込みと初回通電の承認は、その都度別に取る。

0. 上の`3V3 pinへ負荷を足す条件`を満たしたことを確認する（人間の承認の記録がある）。
1. 電源を切った状態でGPIO番号、3V3・GND、LEDの極性を確認する。`R`の袋の表示で、メーカーがFAITHFUL LINKで型番が`CF25J330RB`であることを確かめて記録する（[#538](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/538)の袋の表示の記録と同じ品であること）。違う品は使わない。各枝で`R`がLEDと直列に入っていることを目で確かめる。
2. まず赤の枝（`R`、赤LED、GPIO5の10 kΩ pull-down）だけを配線し、GPIO2には何もつながない。`bringup-led-514`付きのbuildで起動し、起動・reset中に消灯していること、logが`lamp_red`と`lamp_both`の区間だけ点灯することを、人間の監視下で確認する。pinの初期化の瞬間に一瞬光ることはありうる。**`lamp_white`の区間や`link_unconfirmed`・`link_up`に入った後も点いたままなら、異常として止める。**点灯中に`R`の両端電圧をテスターで読み、電圧÷330 Ωを電流の推定値として記録する。**この値は記録であり、合否には使わない**（[Power Budget](power-budget.md)の`電流の測定点と読みの確かさの基準`）。次に赤の枝を外し、白の枝（`R`、白LED、GPIO2の10 kΩ pull-down）だけで同じ確認を行う（`lamp_white`と`lamp_both`で点灯し、その後は`link_up`の間は点灯、`link_unconfirmed`の間は点滅）。白が3.3 Vで見えなければ回路を見直す。
3. 両方を接続し、起動・reset・書き込み時に想定外の点灯や起動失敗がないか確認する。ESP32の`boot:` logでstrapping値と起動modeを確認する。電源railの電圧、LEDの電流、発熱の有無を記録する。
4. `no-touch-487,led-no-touch-514`のbuildを書き込み、`役割と表示`のとおり表示することを、Piをつないで確認する（`neutral`／`surprised`と、拒否された`happy`では赤が点かないこと、Pi停止で白が点滅へ戻ること、logに`led_react_pulse`が出ることを含む）。通電は[Power Budget](power-budget.md)の`touchを読まない製品build（no-touch-487）の通電の条件`とユーザーの承認による。表示試験だけでservoの通信断安全試験を代替しない。

段階C（合成給電）の境界は[Power Budget](power-budget.md)の`#514のLEDを追加する場合の差分`にある。

[exp-025]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-025-追加ledの点灯試験赤だけ白だけ両方
[exp-052]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-052-組み直した3枚の板で初回通電しbringup-led-514のled点灯と導通を取った
[exp-069]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-069-514-の段階的な確認4no-touch-487led-no-touch-514-の-build-を-pi-とつなぎ白と赤の-led-の表示を見た
[exp-072]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-072-514-の残りの測定リセット中の-gpio2gpio5-の電位と赤と白の-led-の電流抵抗の両端の電圧から
