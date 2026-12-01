# Hardware Safety Policy

> 状態: Active
> 適用範囲: DeskCatの電子回路、firmware出力、ベンチ試験、機械動作

この文書は、部品を壊さない・燃やさないための最低限だけを持つ（[#813](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/813)の方針）。
5項目に効かない値は一般値で始め、動かして確かめる。5項目に効く値は、通電の前に確かめる。

## 1. 安全原則

いかなるfirmware機能も、損傷、予期しない動作、過熱を防ぐことより優先しない。

**下の5項目に効く値が分からないなら、その部分に通電・出力しない。**5項目に効かない値では止めない。

### 安全要件の5項目

次の5項目は、外したときの帰結が部品またはboardの破損である。通電の前に確かめる。この5項目を減らさない。減らすには[ADR-0014](../decisions/0014-safety-requirements-and-general-values.md)の改訂を要する。

| 項目 | 外したときに起きること | 値と状態の正本 |
|---|---|---|
| **短絡** | **電源の供給能力が、経路の最弱部品の定格を上回る。****過電流保護部品（`PROT-OC-01`）が入るまで、故障電流を制限するものが経路に無い。**connectorと線材の発熱は秒から分のorderで進むため、人が読み取って電源を落とすのでは止まらない | [過電流保護（段階Cのgate）](../hardware/power-budget.md#過電流保護段階cのgate)、[power-budget](../hardware/power-budget.md)の`配線・保護表`。`HW-TBD-021`／`HW-TBD-022` |
| **逆極性** | 5 Vを逆に入れると、Pi・ESP32・moduleが同時に死ぬ | [逆極性保護のdesign review](../hardware/power-budget.md#逆極性保護のdesign-review)。`HW-TBD-030` |
| **給電経路の重複** | 電源系統は排他であり、2つ以上から同時に給電するとboardまたは電源が破損する | [ESP32の給電経路](../hardware/power-budget.md#esp32の給電経路)。[§3 電源](#3-電源)のbackfeed確認と合わせて読む |
| **電圧違いのpinへ挿す** | 3.3 Vのpinへ5 Vを入れると、その部品が死ぬ | [§4 Logic信号とGPIO](#4-logic信号とgpio)。[GPIO割り当て](../hardware/gpio-assignment.md)。servoへ入れてよい電圧は`HW-TBD-035` |
| **servoの持続的拘束** | 開放loopのhobby servoは、機構に押し付けられても最大torqueを出し続け、静かに過熱してギアボックスが焼ける | [拘束（stall）と過負荷](../hardware/servo-safety-limits.md#拘束stallと過負荷)。`HW-TBD-020` |

値と状態はここへ再掲しない。未確定項目の状態は[TBD台帳](../hardware/tbd-register.md)が正本である。
この5項目を定めることは、[サーボ出力を有効化してよい条件](../hardware/servo-safety-limits.md#サーボ出力を有効化してよい条件)のgateを開くことではない。

### 値の決め方

- **5項目に効く値**（電源電圧の上限、pinの電圧、電流の上限、servoの可動域など）は、データシートの値（代表値でよい）か、測った値で確かめる。販売店のページやAIの記憶だけで決めない。
- **5項目に効かない値**（I2Cのaddressと速度、しきい値、pull-upの値など）は、AIの記憶を含む一般値で始め、動かして確かめる。
- 迷ったら5項目の側に置く。
- 測った値は、値・測り方・日付を、その値の正本の文書に書く。

### 測定は現物を改変しない

メーカーが公開していない内部を、分解・被覆除去など不可逆な手段で調べない。その値が要る構成を採らず、構成を変える。
ケーブルのコネクタを切って端子台へつなぐような、普通の電子工作はこの節の対象ではない。

## 2. 接続前に確かめること

deviceを接続する前に、型番、電源電圧、logic電圧、pin配置とconnectorの向きを確かめる。
bus address、速度、外付け部品の値は一般値で始める。

## 3. 電源

- サーボをESP32のGPIO、3.3 V rail、board regulatorから給電しない。独立した5 Vのサーボ電源を使う。
- ESP32、サーボ電源、周辺deviceのGNDを共通にする。
- USBと外部電源の経路にbackfeedがないか確かめる。

## 4. Logic信号とGPIO

- 正確なboard文書に別の記載がない限り、ESP32信号を3.3 V domainとして扱う。
- 不明な出力や5 V出力を、ESP32の入力へ直接つながない。
- サーボPWM、LCDのresetとbacklightは、起動時の出力を確かめる。

GPIO割り当ては[GPIO割り当て](../hardware/gpio-assignment.md)を正本とする。

## 5. 統合の順序

最初に電源と静的な電気checkを行い、次にdeviceを1つずつ足す。すべてを一度につないで統合しない。

## 6. サーボ

最初のPWM出力の前に次を行う。

- 狭いpulse範囲と可動域から始める。
- すぐ操作できる電源遮断手段を用意する。
- 手やcableを動作範囲の外へ置く。
- 外せるならサーボhornや機械負荷を外す。
- 故障電流を制限する手段を明記する。手段が無い場合は、無いことと、代わりに何が守るのかを書く。

servoの角度・速度・加速度・連続動作・拘束・通信断の扱いはfirmwareが強制し、debug commandでも外さない。
中身と計数の規則は[Servo Safety Limits](../hardware/servo-safety-limits.md)が正本である。

次の場合は試験を停止する。

- 予期しない方向への動作
- 衝突または拘束
- 異音
- 過熱
- resetまたはbrownoutの反復
- 過電流
- commandまたは緊急停止応答の喪失

## 7. 人間の監視が必要な操作

次の操作では、人間が立ち会い、電源を遮断できる状態にする。

- 初回通電
- 初回サーボ動作
- 回路を変えた後の試験

AIエージェントはcommandとchecklistを準備できるが、人間の観察または測った値がなければ、物理的結果を確認済みと書かない。

## 8. 通信のfail-safe

通信が切れたらservoを止める。条件は[Servo Safety Limits](../hardware/servo-safety-limits.md)と[Protocol](../protocol/esp32-pi-protocol.md)が正本である。

## 9. サーボの変更の最低限のcheck

サーボに関わる変更では、build、電気check、人間の監視の下での狭い可動域のtestを行う。

## 10. 測った値の記録

測った値の書き方は、上の「[値の決め方](#値の決め方)」のとおりである。試験の様式は定めない。

## 11. 緊急時の対応

危険な動作が起きたら、次の手順を取る。

1. actuator電源を遮断する。
2. 同じcommandを繰り返し再実行しない。
3. 原因の候補を絞ってから、より小さい試験で再開する。
