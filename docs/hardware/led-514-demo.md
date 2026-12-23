# #514 発光ダイオードのデモ回路案

> 対象: 筐体から見える白1本（通信）と赤1本（猫の反応）。フォトICダイオードは使わない。
> **未了:** 起動の途中（リセットの解除からfirmwareがGPIOを設定するまで）の電位、電流の測定、筐体への取付。`surprised`と拒否された`happy`で赤が点かないことは、実機で確かめていない。製品build（featureなし）でLEDの表示を確かめた記録は無い。
> 実機で確かめた物（[実験記録][explog]）: 点灯（`EXP-025`、`EXP-052`）、Piとつないだ表示（`EXP-069`）、リセット中（USBのRTSでENをLowに保った間）のGPIO2・GPIO5が0であること（`EXP-072`）。

## 判断の出所

LEDの2枝を足して通電する承認は、下の`3V3 pinへ負荷を足す条件`が持つ。

| 判断 | 誰が | 記録 |
|---|---|---|
| 用途と本数（計2本） | ユーザーが承認（2026-10-01） | [#514](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514)本文 |
| 色の割当て（白＝通信、赤＝猫）と表示の意味 | AIが選定（2026-10-01） | 同上 |
| GPIO2／5、10 kΩ、配線、点滅周期・点灯時間 | AIが選定し、人間が承認した（2026-11-15、VM側のPMのセッション） | この文書 |
| 購入した抵抗（330 Ωと10 kΩ）の値をテスターで測らない。品は袋の表示（メーカーと型番）で確かめる | ユーザー（2026-10-12） | [#538のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/538#issuecomment-6124219128) |
| 電流制限抵抗は330 Ω（`CF25J330RB`）にする。W数はメーカーのdatasheetで確かめた値を使う。W数を確かめられない手持ちの270 Ωは使わない | 抵抗値と品はAIが選定し、人間が承認した（2026-11-15、VM側のPMのセッション）。W数の扱いはPMの判断 | [#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-5964034773) |

## 役割と表示

ESP32が両LEDを駆動する。判定の細目は`firmware/esp32/src/led.rs`のdocが持つ。

| LED | デモで表示する状態 |
|---|---|
| 白 `LED-COMM-01` | Piとの通信が未成立・喪失なら1秒周期で点滅（0.5秒ずつ）。通信が継続して成立すれば点灯。成立・喪失を決めるheartbeat／timeoutは[PROTO-TBD-010](../protocol/esp32-pi-protocol.md)と[HW-TBD-017](tbd-register.md)に依存する |
| 赤 `LED-REACT-01` | Piが撫でられた反応として`happy`を指示し、ESP32が受理したら1秒点灯する（一般値）。通常時は消灯。拒否された`happy`では点かない |

白の点滅は「通信の成立と継続を確認できていない」の表示であり、点灯が無いことを通信の異常と読まない。ESP32の電源断は消灯にしか見えないので、白の消灯を「通信正常」と読まない。

## 初回デモの配線案

```text
白: ESP32 GPIO2 (J3-15) ─ R ─ 白LEDのアノード → カソード ─ GND
    GPIO2 ─ 10 kΩ ─ GND                     (起動時のLowを維持)

赤: ESP32 GPIO5 (J3-10) ─ R ─ 赤LEDのアノード → カソード ─ GND
    GPIO5 ─ 10 kΩ ─ GND                     (起動時のLowを定める)
```

どちらもHighで点灯する。GPIOが電流を引き込む向き（sink）は、絶対最大も保証値（max）も公開されていないため使わない。

**抵抗`R`。**330 Ω（`J = ± 5%`、70 ℃まで1/4 W）の`CF25J330RB`だけを使い、省略しない（品と資料は[hardware-bom.md](hardware-bom.md)の`RES-LED-01`）。10 kΩは手持ちの`RES-PULL-01`から2本を使う。

**起動時の電位。**[ESP32-WROOM-32D／32U datasheet v2.8](https://documentation.espressif.com/esp32-wroom-32d_esp32-wroom-32u_datasheet_en.pdf)では、strapping pinの既定はGPIO2がpull-down、GPIO5がpull-upである（§3 Table 4）。download bootは「GPIO0＝0かつGPIO2＝0」で、GPIO2のLowはこれと整合する（§3.1 Table 6）。GPIO5が効くのはMTDOとの組でのSDIO slaveのtimingだけで、DeskCatはSDIO slaveを使わない（§3.4 Table 8）。**reset中とreset直後の内部pullは[GPIO Assignment](gpio-assignment.md)の`reset時のpin状態`による。その後、bootloaderが動く区間の実際の電位は確かめていない。**

**board上の接続。**[ESP32-DevKitC V4回路図](https://dl.espressif.com/dl/schematics/esp32_devkitc_v4-sch.pdf)（この基板に当てる理由は[GPIO Assignment](gpio-assignment.md#board識別情報)）では、IO2とIO5がつながる先はmodule、未実装の`ESP32_WROVER(NC)` footprint、header `J3`だけで、LED、pull抵抗、コンデンサは無い。module内（WROOM-32D datasheet v2.8のFigure 5）でも、GPIO5はpin 29へ出ているだけである。現物の導通は測っていない。

### 電流の見積もりと残る観察

抵抗は許容差の下限（−5%の313.5 Ω）、LEDは短絡した最悪側、電圧はmoduleの推奨給電上限3.6 V（同datasheet §5.2 Table 14）で見積もる。pullの10 kΩは許容差の記録が無いため、半分（5 kΩ）とする。**これは回路計算であり、実機測定ではない。**

- 1枝の電流：3.6 V ÷ 313.5 Ω ≈ 11.5 mA。白LEDのDC絶対最大30 mA、赤LEDの50 mAより低い（[hardware-bom.md](hardware-bom.md)の`LED-COMM-01`／`LED-REACT-01`）。
- 抵抗の損失：(3.6 V)² ÷ 313.5 Ω ≈ 41.3 mW。70 ℃での定格1/4 W（250 mW）の約17%である。
- pull 1本の電流：3.6 V ÷ 5 kΩ ≈ 0.72 mA。
- `3V3`系に数える増分：2 × 11.5 mA + 2 × 0.72 mA ≈ 24.4 mA。
- GPIOの側は、同datasheet §5.1 Table 13（Absolute Maximum Ratings）が`Cumulative IO output current`をmax 1,100 mAとする。
- 白LEDのVfは20 mA・25 ℃で2.8–4.0 Vなので、3.3 Vで期待する明るさは保証できない。

## `3V3` pinへ負荷を足す条件

**LEDは`3V3` pinにつながない（GPIO → `R` → LED → GND）。その電流が`3V3` pinを経由するかは記録が無く、安全側の仮定として`3V3`系に数え、この条件の対象に入れる。**

**この条件は、2026-10-12にユーザーが承認して満たした**（[#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-6124265343)）。承認の範囲は、LEDの2枝を足して通電してよいこと（その電流は安全側の仮定として`3V3`系に数える）である。規則「起動時GPIOが未確認なら実機駆動しない」の例外として、起動時の状態が未確認のまま駆動することと、白が3.3 Vで見えない可能性と、下の残余riskを含む。

ESP32 boardの`3V3` pinから外部負荷を取ること（段階B-2a）は許可されていない。許可の条件とほかの例外は[HW-TBD-023](tbd-register.md#hw-tbd-023)の`妨げる対象`が持つ。LEDを含む今の接続の電流と上限の比べ、続ける所有者の承認（2026-10-12の承認とは別）と条件・期限は、[Power Budget](power-budget.md)の`3V3 pinの限界（2026-12-06）`の節が持つ。

**残余risk：**

- `U2`の余裕はtyp値を含む見積もりで、worst-caseは未確定である。
- **故障時の熱の余裕が小さくなる。**`DISP-01`の`R5`の先が短絡した場合、働きうる保護は`U2`の熱shutdown（`TSD` typ 150 ℃）だけである（[HW-TBD-024](tbd-register.md#hw-tbd-024)）。LEDの増分を足すと`TJ`は約144.8 ℃で、**`TSD`までの余裕は約9 ℃から約5.2 ℃に縮む**（計算）。**この温度は、Power Budgetの同じ節が決めた限界の`TJ` 125 ℃を超えている**（受け入れは同節の`所有者の承認`の箇条）。[#461](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/461)の記録は、`U2`の電流制限（`Ilimit` min 1.25 A）か熱shutdownによるrail低下・reset・表示不良を受け入れたとは書いていない。
- firmwareの初期化で、両pinとも、向きの設定と消灯levelの設定の間に出力registerの値が一瞬出る。その値が点灯側（High）か消灯側（Low）かも、長さも確かめていない。電流は`R`で制限される。ESP32 Technical Reference Manual v5.8はresetの値を規定しておらず、ESP-IDF v5.5.3とesp-idf-hal 0.46.2にはレベルを先に設定する経路が無い。ROMの挙動も確かめていない（[#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-6124124400)）。

## 段階的な確認

回路変更後の初回通電は人間が監視する（[Hardware Safety Policy](../governance/hardware-safety-policy.md)）。書き込みと初回通電の承認は、その都度別に取る（2026-10-12の分の記録は[#514のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-6125689974)）。

通電の前に、電源を切った状態でGPIO番号、3V3・GND、LEDの極性と、各枝で`R`がLEDと直列に入っていることを目で確かめる。

点灯試験は`bringup-led-514`付きbuildだけが行い、赤だけ→白だけ→両方を10秒ずつ点ける。次を人間の監視下で確認する。

- 起動・reset・書き込み時に、想定外の点灯や起動失敗がないこと。起動・reset中は消灯している。pinの初期化の瞬間に一瞬光ることはありうる。
- 赤は`lamp_red`と`lamp_both`の区間だけ点灯する。**`lamp_white`の区間や`link_unconfirmed`・`link_up`に入った後も点いたままなら、異常として止める。**
- 白は`lamp_white`と`lamp_both`で点灯し、その後は`link_up`の間は点灯、`link_unconfirmed`の間は点滅する。

点灯中の`R`の両端電圧÷330 Ωは、電流の推定値の記録であり、合否には使わない（[Power Budget](power-budget.md)の`電流の測定点と読みの確かさの基準`）。

表示試験だけでservoの通信断安全試験を代替しない。

[explog]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md
