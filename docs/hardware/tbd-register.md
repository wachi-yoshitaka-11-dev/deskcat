# Hardware TBD Register

> 状態: Active
> 目的: 安全な実装を妨げる未確定情報を追跡する

優先度：P0は電源、配線、または最初の関連driverを妨げる。P1はFeatureの受け入れまたは安全な統合を妨げる。P2は後のmilestoneまで保留できる。

## 未解決項目

`HW-TBD-022`〜`028`・`030`・`034`・`037`は、[下の項目別表](#現在状態と根拠の読み方)で読む。

| ID | 優先度 | 不足している情報／判断 | 必要な根拠 | 妨げる対象 | 対応Issue | Owner | 状態 |
|---|---|---|---|---|---|---|---|
| HW-TBD-008 | P0 | GPIO割り当て。`ADC-5V`の分圧（`R11`・`R12`。番号はB1の配線表）が今の板に入っていることは未確認。ほかの項目は[競合check](gpio-assignment.md#競合check)が持つ | 競合reviewと、分圧の読み（条件は[#803][i803]の`HW-TBD-008`を閉じる項目） | すべてのhardware driver（`段階Cの通電の表`のUSBの行を除く） | [#803][i803] | Joint | Open |
| HW-TBD-009 | P0 | 電源予算とbackfeed review。servoが動く間の5 Vの上がり | 部品電流＋回路図＋測定計画。上がりは、その値（資料か実測）、Pi・ESP32の部品の限界の値と出所、扱いを決めた記録 | Servoと全体統合 | [#525][i525]、[#809][i809]（上がり） | Joint | 022、023、024、025、028、030、034によりBlocked。合成給電（段階C）の実測は無い。servoをつないだときのPiの5 Vは確かめていない。上がり：`007`の行の`EXP-030`（3回、約208 µsごと。Pi・ESP32・コンデンサは同じ5 Vに無い）で、541カウントを5.35 Vと置くと5.52〜5.62 Vまで上がり、1回の動きで5.50 V以上が合計6.7〜71.6 ms、続いて最長5.8〜40.6 ms在った（数え直し、2026-12-28。確度は無い）。Piの電源IC（[公式回路図](https://datasheets.raspberrypi.com/rpizero/raspberry-pi-zero-w-reduced-schematics.pdf) Rev 1.1の`PAM2306AYPKE`。手元の板では見ていない）の入力は、推奨5.5 Vまで、絶対最大6.5 V（[Diodes](https://www.diodes.com/assets/Datasheets/PAM2306.pdf) p.3）。段階ごとの条件は[power-budget.md](power-budget.md)が持つ |
| HW-TBD-010 | P1 | サーボの機械的可動域とneutral。Stall／peak電流と、無負荷・動作時の電流の実測（011と合わせて） | 監視下calibration | 首振り動作の受け入れ | [#18][i18] | Human | 008、009、026、首機構（[#34](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/34)）によりBlocked。#18 の段3は[servo-safety-limits](servo-safety-limits.md)の`段3の止め`の扱いのとおり進める |
| HW-TBD-011 | P1 | サーボの速度／加速度制限 | 電流・動作試験 | Motion profile | [#18][i18] | Joint | 010によりBlocked |
| HW-TBD-013 | P1 | 軽打／持ち上げしきい値 | サーボ動作を含む取得済みraw sample | 軽打／持ち上げ動作の受け入れ | [#22](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/22) | Joint | 008によりBlocked |
| HW-TBD-017 | P0 | 通信断の検知方式（heartbeat source、loss timeout） | Protocol合意＋latency測定。正本: [servo-safety-limits](servo-safety-limits.md#通信断時動作)、[protocol](../protocol/esp32-pi-protocol.md#57-ping) | サーボの実機動作全般 | [#18][i18]、[#20][i20] | Joint | Open。**loss timeoutの値は7000 ms**（2026-11-21、[#20][i20]）。残り：連続動作時間の上限（`HW-TBD-020`）を7000 msより短く決めること、今のbuildの実機での確認（断と判定しないこと、Piを止めたらloss timeoutで断と判定すること。前のbuildは、Piを止めた後に断と判定した。`EXP-069`） |
| HW-TBD-018 | P0 | 通信断時のfail-safe sequenceの選択と検証、および**recovery／reconnect動作**（断からの復帰時にサーボ出力を再有効化してよい条件と手順） | 監視下の機械試験（PWM断時の首の挙動、および復帰時の挙動）。正本: [servo-safety-limits](servo-safety-limits.md#通信断時動作) | #20、MVP受け入れ | [#18][i18] | Joint | 010、017、PROTO-TBD-013によりBlocked |
| HW-TBD-019 | P0 | 起動時とdriver故障時のサーボ出力状態（項目は正本の節） | 無負荷でのPWM測定＋起動時glitch確認。正本: [servo-safety-limits](servo-safety-limits.md#起動時とdriver故障時の動作) | 初回統合通電（段階Cのサーボなしの通電を除く） | [#809][i809] | Joint | 010、027によりBlocked。製品buildで取る項目の窓と、承認の未決は、正本の同節が持つ |
| HW-TBD-020 | P1 | 実行時のサーボ安全制御 | 電流測定手段の選定＋温度／電流試験。**正はfield単位**で[下表](#hw-tbd-020のfield単位の正)に定める。要件は[servo-safety-limits](servo-safety-limits.md#拘束stallと過負荷)、link側は[protocol][p13] | 長時間動作とM6耐久試験 | [#18][i18]（連続動作時間、duty、休み、最大変化量）、[#19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)（検知・停止・復帰、fault event）、[#1032](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/1032)（通信の行） | Joint | 009、全fieldのresolution evidence未記録、およびPROTO-TBD-013／014未解決によりBlocked |
| HW-TBD-036 | P2 | PiとESP32の間のUARTで、片方だけ電源が入っているときの回り込みについて、採った対策が安全だという根拠と、GNDを共通にしたときのPC–Pi間の電流経路 | 流れ込み電流の許容値を示す一次資料、または実測 | なし（接続は[gpio-assignment.md](gpio-assignment.md)の`信号線をつないでよい条件`に従い、この行では止めない） | [#809][i809] | Joint | 対策は決定済み。中身、決定の記録、限界は、同じ条件の節が持つ。案B（[power-budget.md](power-budget.md)の`ESP32の給電経路`）での再評価（J8の線が抜けた場合の片側給電、4.7 kΩとX3の扱い）が残る。同条件の5との関係と、それまで線をつながないことは、同書の`案Bを採る条件`(e)が持つ |
| HW-TBD-041 | P1 | **#18 の段3の`範囲と margin`に使う、軸の実移動の上限。**k は回の終わりの軸の角度だけから出し、動いている間の行き過ぎを測っていない（[#18 の記録](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18#issuecomment-7702865204)）ため、`D × k` は上限ではない。正本: [servo-safety-limits.md](servo-safety-limits.md)の段3の`範囲と margin` | 軸の実移動の上限を与える方法と、その値の根拠（一次資料または実測）。出所は無い | `動作制限`の表を埋める Pull Request | [#18][i18]（作業リスト4） | Joint | Open |
| HW-TBD-042 | P0 | **`IdleTouch`を持つbuild（`firmware/esp32/README.md`の「build構成と通電」の表の下の段落）での`XPT2046`（`TOUCH-01`）の電源電流。**5項目に効く値である（[hardware-safety-policy.md][policy]の`値の決め方`）。正本: [power-budget.md](power-budget.md)の`touchを読まない製品build（no-touch-487）の通電の条件`の`XPT2046`の電流の箇条 | `IdleTouch` を持つ build を、power-budget.md の `XPT2046` の電流の箇条が受け入れの対象とする配線（入力が浮かない配線）で動かしたときの、通電からの 3.3 V での電源電流が、policy の値の決め方で決まること（資料の値か実測） | `IdleTouch`を持つbuildの通電（受け入れによる通電を除く） | なし（未起票） | Joint | Open（2026-12-07、[#996](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/996)で登録） |
| HW-TBD-043 | P0 | **`DISP-01`の、(1) [logic IOの電圧](gpio-assignment.md#msp2807のlogic-ioの電圧)と、(2) `RESET`・`SDO`・`T_IRQ`の線**（今の板でつながっている記録が無い） | (1)を閉じる条件は、#994の作業リスト2で決める。touchを読むbuildの分と、`PENIRQ`・`VDDI`の扱いを含む。(2)は線を挿し直した後の[項目2](gpio-assignment.md#電源pinの短絡誤配線の確認非通電)の目視 | `DISP-01`をつなぐ通電（所有者の1件ごとの受け入れを除く。浮く入力は[受け入れの対象にしない][policy]。**危険の中身に、入力の上限を超えて`DISP-01`が傷みうることを書く**）。`HW-TBD-042`が閉じても止める | [#994][i994] | Joint | Open |

## 現在状態と根拠の読み方

値・安全条件の正本は各行のリンク先（下でこの台帳を正とする値を除く）、状態と妨げる対象はこの台帳が持つ。
縮める前の行の全文は[固定した版（`6ac05c46`）][old]、その前の経緯と承認の出所は[判断記録（`0354a26f`）][hist]の、同じIDの行・節にある。**固定した版（URLに40桁のcommitを含むリンク）の字は、今の値・安全条件ではない。**今の値は同じ名前の今の文書で読む。
`HW-TBD-022`・`028`・`030`・`034`の判定は、[#809][i809]で設計を決めたときに書き直す。

### HW-TBD-022

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Human |
| 不足している情報／判断 | 大電流経路の線材・接続部材。許容電流は(1)〜(3)、配線の確認は(4)。(1) 案Bの`J8`の枝の線とつなぎ、5V-NODEに載るB1の上の要素。(2) ingressの上限を出す定格の最小値を、幹線だけで取るか、分岐も含めるか。(3) `PSU-PI-A-02`のcable一体の線（未確認。[hardware-bom.md](hardware-bom.md)の同行）。(4) `PROTO-02`の分岐点の節点の配置・導通・絶縁 |
| 必要な根拠 | (1)(3)は、線材・cableなら公開された許容電流か導体抵抗、接続部材ならメーカーが公開する電流定格。ほかの経路の値と、今の判定は、[経路部品と定格](power-budget.md#経路部品と定格)が持つ |
| 妨げる対象 | ingressの上限の確定、合成給電（段階C） |
| 対応Issue | [#809][i809]、[#405][i405]（(4)） |
| 状態 | Open。確定した線材の値は連続の電流だけで、**短絡の安全の受け入れを表さない。**star pointの構成の確認は[HW-TBD-034](#hw-tbd-034)の(5)が持つ |

### HW-TBD-023

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Human |
| 不足している情報／判断 | ESP32 boardのregulator `U2`について、(a) 出力の全体が限界の内側にあると判定する材料（board自身とGPIOの負荷の資料の値の上界と、`3V3` pinから外のmoduleの分を確度の分かる方法で測る手段。または、全体を確度の分かる方法で測る手段）、(c) 短絡・折り返し特性、(d) decouplingの内訳・容量。(b) LDO種別は確定 |
| 必要な根拠 | (a)の限界は、[電源文書](power-budget.md#3v3-pinの限界2026-12-06)が持つ。**`3V3` pinから外へ出せる量ではない。**周りの温度の上界（[#809][i809]）と、このboardの`Rθja`は未確認である。(c)は電流制限と熱shutdownだけ確定、(d)は個数まで確認 |
| 妨げる対象 | 給電の構成によらず、`3V3` pinから新しい外部負荷を取ること。**出力の全体が(a)の限界の内側にあると判定でき、かつ(c)が満たされない限り許可しない。**(a)の限界が決まったことは、判定したことではない。例外は、ESP32をPCのUSBから給電する構成での、`ACCEL-01`／`ENV-01`（[#445](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/445)）、`DISP-01`の通常接続（[HW-TBD-024](#hw-tbd-024)）、LEDの2枝（[承認と条件](led-514-demo.md#3v3-pinへ負荷を足す条件)）と、段階Cのサーボなしの通電での、[段階Cの通電の表](power-budget.md#段階cの通電の表)の「`3V3`の負荷」である。**どれも本項の値の解決ではない** |
| 対応Issue | [#809][i809] |
| 状態 | Open。今の接続で125 ℃を超えうることは、**受け入れた残る危険**である（場合・条件・期限は、(a)の限界と同じ節の`所有者の承認`） |

### HW-TBD-024

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Human |
| 不足している情報／判断 | MSP2807（`DISP-01`）が耐えられる電流の上限。`U1`の供給能力だけでは決まらない |
| 必要な根拠 | 公開資料からも、壊さない方法からも得られていない（`U1`の`Ilimt`はtypのみ。backlightの経路とLEDの個数を確定できない）。分解して確かめない（[測定は現物を改変しない](../governance/hardware-safety-policy.md#測定は現物を改変しない)）。調べた資料は[電源文書](power-budget.md)の`MSP2807の電流上限の扱いと、段階Cの測定4`が持つ |
| 妨げる対象 | `DISP-01`を、次の通常接続のほかの構成で給電すること。**ESP32の`3V3` pinへの通常接続（backlightの点灯、`ACCEL-01`／`ENV-01`への追加を含む）は、[#461](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/461)の承認範囲である**（2026-09-23、ユーザー承認）。外部電源・段階Cへ広げない（`HW-TBD-023`の段階Cの例外を除く） |
| 対応Issue | [#809][i809] |
| 状態 | Open |

**#461は残る危険の受け入れで、上限値やmoduleの保護の証明ではない。**実行には、人間の当日の判断を得る。実行の承認と、条件・停止条件は、[電源文書](power-budget.md)の`DISP-01`追加接続の手順が持つ。
featureなしの製品buildで`XPT2046`が`touch panel`へ流す駆動電流は、別の`TBD`として[電源文書](power-budget.md#製品buildfeatureなしの通電の条件)が持つ。

今の接続の電流と熱の計算は、[電源文書](power-budget.md#3v3-pinの限界2026-12-06)の`3V3 pinの限界（2026-12-06）`が持つ（LEDの2枝を含む）。その計算の限界：

- 0.31 Wがbacklightだけの消費かmodule全体の消費かは確認できておらず、電流が大きくなる側で足した。`TJ`は、その電流が流れ続けると仮定した値である。
- `R5`の6.8 Ωは刻印の読み取り（2026-08-13）で、公差は分からない。`R5`が先に壊れて電流が止まるか、`U2`が先に止まるかは、断定しない。
- 既知の経路だけの計算で、`VCC`から出るほかの枝が無いことは確認していない。
- backlightが`U1`の出力側にあれば、合計（約144 mA）は`U1`の保証出力100 mA（min）を超える。`U1`の`PD`（最大300 mW）を超える条件は検討していない。

### HW-TBD-025

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Human |
| 不足している情報／判断 | 周辺module3点へ給電する条件。(a) moduleとしての許容電圧範囲、(b) 全moduleの安全な電流の上限（moduleの上の5項目に効く部品の特定と、その部品の資料の値） |
| 必要な根拠 | (a) [電源文書](power-budget.md#33-v-railの許容電圧範囲)。**条件付きの設計判断で、保証値ではない**（下限を導き直す条件も同節が持つ）。(b) `ACCEL-01`は、5項目に効く部品が載っていないことを刻印と接写で確認済みとしているが、**写真の保管先は`TBD`で、[policy][policy]の「写真で残す」を満たしたかは確かめられていない。**`ENV-01`は、moduleの資料の部品表と回路図で同じことを確かめたが、**刻印での特定を試すまで未了**とする。`DISP-01`は未達 |
| 妨げる対象 | 外部の3.3 V電源から周辺module3点へ給電すること（例外は無い）。給電の構成によらず、[HW-TBD-023](#hw-tbd-023)の例外のほかの接続で周辺module3点へ給電すること。(a)は給電経路に関わらず要る。`HW-TBD-024`の接続の判断と電流の計算を、(b)の代わりにしない |
| 対応Issue | [#809][i809] |
| 状態 | Open。`DISP-01`の最終の構成での確認は[#809][i809]が持つ。`ACCEL-01`と`ENV-01`の残りを誰がいつ確かめるかは決めていない |

### HW-TBD-026

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Joint |
| 不足している情報／判断 | **SG90の電気的駆動条件。**(a) 制御logic要件（3.3 V driveで確実に動くかと、level shifterの要否）、(b) PWM周期／rate、(c) 許容最小／最大pulse幅（機械的可動域は`HW-TBD-010`）。今の値と要件は[servo-safety-limits.md](servo-safety-limits.md#サーボ識別情報)の識別情報表が持つ |
| 必要な根拠 | 無負荷試験と実測。**メーカー資料では埋まらない**：datasheet PDFは無く、製品ページの仕様表（[hardware-bom.md](hardware-bom.md)の`SERVO-01`）と[Download](https://towerpro.com.tw/download/)（2026-08-24取得）に3項目の記載が無い。Q&A欄の可動域0〜150度（2022-03-02）は値に採らない。第三者掲載の`Soldered_101246.pdf`を一次資料に採らない |
| 妨げる対象 | `SERVO-PWM`の駆動条件の確定、servoの実機動作全般。未決のままservoを駆動するときの扱いは、[測定のための駆動](servo-safety-limits.md#測定のための駆動承認の状態の項目6)の表にある |
| 対応Issue | [#809][i809]（(a)(b)）、[#18][i18]（(c)） |
| 状態 | Open（009によりBlocked。値は1つも確定していない）。level shifterの要否と、どちらの品かは、人間が判断する |

**品の特定：**現物は`SG90 360 degree`ではない（高さの実測27 mm。2026-08-28、巻尺で筐体の底面から出力軸側の最上部まで、誤差は校正していない。[#257](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/257)。仕様表は`Digital`／`Analog`が29 mm、`360 degree`が22 mm）。**`Digital`と`Analog`は寸法が同じで分けられず、どちらかは未確定である。**確定させずに初回動作へ進めることは、2026-09-22に所有者が承認した（[出所][hist]）。

### HW-TBD-027

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Human |
| 不足している情報／判断 | **`RES-PULL-01`（`SERVO-PWM`の外部pull-down）の、今の板でのreset中の実測。**GPIO27はreset時に内部pullの無いhigh-Zなので、外部pull-downは、PWM driverの初期化前にservoが不定pulseを受けないための**必須**部品である |
| 必要な根拠 | [HW-TBD-027の証拠契約](#hw-tbd-027の証拠契約)の4点 |
| 妨げる対象 | 初回統合通電（段階Cのサーボなしの通電を除く）、`HW-TBD-019`の起動時状態の確定 |
| 対応Issue | [#809][i809] |
| 状態 | Open。証拠契約の1〜3は満たし、**4は今の板で未了である** |

### HW-TBD-028

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P1／Joint |
| 不足している情報／判断 | **電源品質の数値制限。**(a)〜(e)の項目、規則、値は[受け入れ条件](power-budget.md#受け入れ条件)が持つ。(b)の4.6 Vは、合否の閾値として確定させるかが残る |
| 必要な根拠 | 各deviceの動作電圧範囲と、線材・connectorの温度の条件（一次資料）。実測は、その後の受け入れ試験で照らす。資料に無い値を代わりに置かない |
| 妨げる対象 | 電源系の受け入れ承認、合成給電（段階C）の合否判定 |
| 対応Issue | [#525][i525]、[#809][i809] |
| 状態 | Open。(a)とPi側の(c)(d)は対象外（理由と戻す条件は同節）。(b)〜(e)は`HW-TBD-022`／`023`と`025`(a)に従属し、AIが提案し人間が承認して決める。照合は未着手である。閾値が確定しても、`HW-TBD-034`が解けるまで判定できない |

### HW-TBD-030

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P1／Human |
| 不足している情報／判断 | **逆極性保護の実装と確認。**承認済みの方式と、守らない区間は[逆極性保護のdesign review](power-budget.md#逆極性保護のdesign-review)が持つ |
| 必要な根拠 | (ii) MOSFET（`PROT-RP-01`）の実装。(iii) 色分けを成立させる接続部材の選定。(iv) `3V3` pin → 周辺module3点の区間に、`通電前の配線確認手順`を実施した記録。ほかに、実回路の`VGS`が−4 Vより深いという根拠が無い |
| 妨げる対象 | 合成給電（段階C）の配線承認（`段階Cの通電の表`の承認は、残りを示して得る） |
| 対応Issue | [#405][i405]（(ii)(iii)）、[#809][i809]（(iv)と`VGS`） |
| 状態 | Open。2026-08-26に人間がcloseしないと判断した。closeの条件は、方式が決まったことでなく、守れる状態になったことである。(ii)〜(iv)が解けたら、人間が改めて判断する |

### HW-TBD-034

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P1／Human |
| 不足している情報／判断 | **電源過渡の測定方式と、合格主張を張ってよい範囲。**方式1（独立した外部観測）を採った範囲、値、規則は[電源文書](power-budget.md)の`測定計画`が持つ |
| 必要な根拠 | closeには次の全部が要る。(2) 方式1の実装。(5) GND topologyへの影響の確認（star point構成の、実配線での確認）。(6) 必要な帯域の一次資料。(6b) Power Treeのschematic粒度の確認（`F1`／`T1`／`OPAMP`の役割、どちらが電源電流の経路に直列でどちらが制御側か、GNDとbackfeedの経路の一致。block図では足りない）。(7b) 実配線に対して、4文書（技術ガイド、[policy](../governance/hardware-safety-policy.md)、power-budget.md、[#3](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/3)）の合格主張を照合し直すこと（(5)の後） |
| 妨げる対象 | **[技術ガイド](../development/DeskCat_Microcontroller_Development_Guide.md)のゲートA**（起動時の電源過渡の実測）、および`HW-TBD-009` |
| 対応Issue | [#405][i405]（(5)）、[#525][i525]（(7b)は段階Cの段2の前提、(2)(6)(6b)は[#809][i809]の`段階C で残る測り`の前提） |
| 状態 | Open。**測定値から受け入れの合否を導けない。実装と文書の整合だけでcloseしない。**(7a) 設計に対する4文書の照合の残りはM1（policyの独立5 Vサーボ電源と、入力1系統の関係）だけで、今の読みは[電源文書](power-budget.md)の`電源rail構成案`が持つ |

### HW-TBD-037

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Joint |
| 不足している情報／判断 | **#514のLEDの回路・表示の実機での成立。**回路・部品・表示の意味と、未了の項目は[LEDの回路](led-514-demo.md)が持つ |
| 必要な根拠 | (1) LEDの回路の`未了`の項目。(2) 製品buildで、`happy`受信、Pi停止・再接続・撫で操作でのLEDの表示を実機で確認する。(3) 段階Cの境界（電源文書の`#514のLEDを追加する場合の差分`）を、LED電流の実測の後に見直す。**`DT830B`の読みは合否に使わない**（電源文書の`電流の測定点と読みの確かさの基準`）。白が暗い場合は駆動回路を見直す |
| 妨げる対象 | LEDの配線・通電・hardware依存driver・統合表示。承認はLEDの回路の`判断の出所`が持つ。**色の割当てはAIの選定で、人間の承認はまだ無い** |
| 対応Issue | [#20][i20]（(1)(2)）、[#809][i809]（(3)） |
| 状態 | Open。LEDの2枝を足すことは、2026-10-12にユーザーが承認した（[HW-TBD-023](#hw-tbd-023)の例外）。書き込みと初回通電の承認は、その都度別に取る（[led-514-demo.md](led-514-demo.md)の`段階的な確認`）。`no-touch-487,led-no-touch-514`のbuildでは、白の点灯・点滅の切り替えと、`happy`での赤の1秒点灯を実機で見た（2026-11-22）。製品build（featureなし）は2026-12-15に2回通電し、撫でてLCDが`Happy`になる所までを見た（[Version Record](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/toolchains/version-records/2026-12-15-product-build-window-native.md)、#903の[1回目](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7738465516)と[2回目](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7738966144)）。**製品buildでLEDの表示を確かめた記録は無い** |

## 対応Issue列

その`TBD`を解消する作業を範囲に持つ、開いているIssueを書く。無ければ`なし（未起票）`と書く。
**Issueがcloseされても、本文から`TBD`の字が消えても、行を自動でcloseしない。**

## Owner列

残っている行為を行う者。`Human`は人間しかできない行為だけ、`AI`は机上で閉じる行為だけ、`Joint`は両方。どの行でも、提案はAIが出し、承認は人間が行う。2026-09-07より前に付けた値は、この定義に照らしていない。

## 登録範囲

- 正本文書に`TBD`と書いた安全・電気・機械項目は、必ずこの台帳へ行を足す。Protocol側の未決事項は`PROTO-TBD-*`で管理する。
- Issueの着手可否（`status:blocked`）は、**この台帳と[Protocolの未決定事項][p13]の両方**で、妨げる行が解決済みかを見て判断する。

両方に関係する項目は、IDではなくfieldの単位で、片方を正、もう片方を参照とする。片方が解決しても、もう片方を自動でcloseしない。

| このIDの正 | 対応するprotocol側ID | field単位の正 |
|---|---|---|
| HW-TBD-017 | —（`PROTO-TBD-010`は解決済み） | heartbeat方式（何をheartbeatとするか）はProtocol側。loss timeoutの実測値はこの台帳 |
| HW-TBD-018 | PROTO-TBD-013 | fail-safe sequenceの選択と機械試験、**recovery／reconnect動作（復帰時の物理的な再有効化条件と手順）**はこの台帳。Stale commandの拒否条件と、復帰時に受理するcommandはProtocol側 |
| HW-TBD-019 | — | この台帳 |
| HW-TBD-020 | PROTO-TBD-013、PROTO-TBD-014 | [下の表](#hw-tbd-020のfield単位の正)による |

### HW-TBD-027の証拠契約

「実装した」「測ってLowだった」という主張だけではcloseしない。次の4点がすべて揃うまでOpenとする。値を決めた文書だけでcloseすると、pull-downが無いのに`HW-TBD-019`のBlockedが外れる。

| # | 条件 | 記録先 | 記録する内容 | 今 |
|---|---|---|---|---|
| 1 | 抵抗値と本数の選定 | [gpio-assignment.md](gpio-assignment.md#信号inventory)の`SERVO-PWM`行 | 値・本数と、ESP32のGPIO駆動能力およびservo側入力インピーダンスから導いた根拠 | `4.7 kΩ`×`1本`（2026-08-25）。一般値で始めてよい側に置くことは、2026-08-26に人間が承認した（[出所と範囲][hist]） |
| 2 | 購入 | [hardware-bom.md](hardware-bom.md)の`RES-PULL-01` | 型番と入手日 | 済み |
| 3 | 実装 | この表 | 実装日と接続先（`SERVO-PWM`とGNDの間であること） | `R3`。2026-10-31の板の組み直しで、`SERVO-PWM`（GPIO27）とGNDの間に実装した（[配線表](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/wiring/breadboard-rebuild/wiring-table.md)） |
| 4 | reset中の実測 | この表 | 下の測定条件と、測定した電圧値 | **未了。**組み直す前の板では0.00 V（2026-08-29、`DT830B`の20 Vレンジ。servoとservo電源は無し、ENを押し続けてresetに保持）。取り直すまで満たさない。要らないと決めるには、所有者の承認が要る（[#809][i809]。[手順](servo-safety-limits.md#reset中のservo-pwmの読み801)） |

測定条件は次を満たす。**満たさない測定はこの行の根拠にしない。**

- **servoを接続せず**、servo電源も投入しない（servo側の入力が並列に入ると、pull-downだけの効果を分離できない）
- **ESP32をresetに保持した状態**で測る（GPIO27がhigh-Zになるのはこの区間である）
- 測定点は`SERVO-PWM`の信号線とGNDの間である

**判定閾値は`HW-TBD-026`(a)（SG90がLowと解釈する電圧の上限）が決まるまで確定しない。したがって`HW-TBD-027`は`HW-TBD-026`より先にcloseできない。**測定値だけで「Lowだった」と結論しない。

### HW-TBD-020のfield単位の正

**[servo-safety-limits](servo-safety-limits.md)は安全要件と有効化ゲートの正本**（何を満たすべきか、検知したら何をするか）、**この台帳は実測値の正本**（しきい値、時間、上限の数値）である。
正でない側では、値や要件を確定しない。

| 正 | Field |
|---|---|
| [servo-safety-limits](servo-safety-limits.md#拘束stallと過負荷)（安全要件） | 採用する検知／予防手段（この台帳は選定試験のevidence）、検知したときの物理動作（trajectory中止かPWM disableか。この台帳は機械試験のevidence）、復帰を許す条件（この台帳は冷却時間の実測値） |
| この台帳（安全要件側は値を再掲しない） | 電流しきい値と判定時間（電流測定）、連続動作時間の上限（温度試験）、Duty cycle窓と上限（温度試験）、動きの後の休み（温度／電流試験）、単一commandの最大変化量（動作・安全試験）、Command timeout（Protocol／fail-safe試験。stale commandの拒否条件はPROTO-TBD-013） |
| [protocol §3.1](../protocol/esp32-pi-protocol.md#31-session-idが必要な理由) | ESP32がPiの`sid`について持つ記録、`sid`の衝突、起動し直しと`hello`の再送の上限（この台帳は値を持たない。記録が足りる条件は[gateの行](servo-safety-limits.md#サーボ出力を有効化してよい条件)が持つ） |
| PROTO-TBD-014（形は[protocol §4.4](../protocol/esp32-pi-protocol.md#44-servo_fault)） | 実行時の安全制限の超過の知らせ |

- `HW-TBD-017`は、行の「残り」が済むまでcloseしない。
- `HW-TBD-018`は、断の検知、断時の動作（fail-safe sequence）、復帰時の動作（recovery／reconnect）の3つが確定するまでcloseしない。
- `HW-TBD-020`は、上表の**全field**について、確定した要件または値、根拠へのlink、適用条件、review結果が正本に記録され、`PROTO-TBD-013`・`014`がProtocolの未決定事項表からすべて削除されて「解決した TBD」に解決根拠が残るまで、closeしない。**一つでも欠ける場合は、サーボ出力の有効化gateを開かない。**
- `HW-TBD-017`〜`020`の4つがすべてcloseしたら、[#913](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/913)のモデル検査を見送った決定を見直す（決定は自動では反転しない）。

## 解決手順

- 状態を変える前に、そのID（`010／011`のような略記も）と関わる部品IDで、repo全体とIssueを検索し、状態を写した文を直す。
- 手順の開始・停止の条件は、状態が変わっても自動で外さない。
- 承認と実測の要点は消さない。
- `PROTO-TBD-*`は、[Protocolの未決定事項][p13]に行が残る限り未解決とし、それをfieldに含む`HW-TBD-*`はcloseしない。行を消す前に、同文書の「解決した TBD」へ書く。
- 解決した`HW-TBD-*`の行は、[解決済み項目](#解決済み項目)へ移し、解決内容、根拠、Close日を書く。

## 解決済み項目

次の番号の解決内容と根拠は、[行を消す前の版（`6a5a584a`）の解決済み項目][resolved]にある。ほかの記述がこれらの番号の行を指すときは、その版の行を読む。

`HW-TBD-001`・`003`・`005`・`006`・`012`・`015`・`016`・`021`・`029`・`031`・`032`・`038`・`039`・`040`。

`HW-TBD-014`（Close日 2026-12-25）の解決内容と根拠は、[Protocolの固定した版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/a801ec7a468bf8246a61eda0dec959d8f31d5672/docs/protocol/esp32-pi-protocol.md#解決した-tbd)の`PROTO-TBD-001`・`002`の段落にある。

`HW-TBD-012`で採った値を後で変える場合は、製品buildを書き込む実機の窓で判定の回数を数える（`EXP-044`と同じ形）。

次の行は、値・適用条件・限界か根拠がほかの今の文書に無いので残す。

| ID | 解決内容 | 根拠 | Close日 |
|---|---|---|---|
| HW-TBD-002 | **`DISP-01`（MSP2807）のpin配列、電源pin、board上のdecoupling実装を現物で確かめた。**裏面ラベルは左→右に`T_IRQ`〜`VCC`で、datasheetの1=VCC…14=T_IRQとは逆順である。decouplingは`C1`（積層セラミック、`U1`近傍）1個の存在を確認した。容量表記は無く、値は不明のままである。backlight回路のLED接続経路は`HW-TBD-024`の範囲であり、この行には含まれない | pin配列：現物写真（2026-08-13）。電源pin：2026-09-05の非通電導通測定（[sensor-datasheet-notes.md](sensor-datasheet-notes.md)のBacklight行）。decoupling：2026-09-05の接写。[縮める前の行][resolved] | 2026-09-06 |
| HW-TBD-004 | **`ACCEL-01`のI2C addressは`0x53`である**（`SDO`→GND）。moduleへ入れてよい電圧は2.0–3.6 V（人間の承認、2026-09-21）。正しく製造された個体を前提とし、headerからICまでの経路は未確認 | 今の板で`0x53`から`0xE5`を読んだ（`EXP-052`）。電圧の[出所][hist] | 2026-12-25 |
| HW-TBD-007 | **`M-12001`の公称5 Vと無負荷の読み5.35 V（`EXP-013`、2026-09-14、`DT830B`の20 V）を、公式の電源の出力5.1 V±5 %（4.845〜5.355 V）の内なので、Piの使い方の内と読む。**弱い所：±5 %はload regulationの値で、電源の側の仕様である。上端との差は0.005 Vで、読みの確度は無い。負荷のときの読みは、Piの`pin2`で平均5.293 V、build中5.279 V（`EXP-010`、2026-09-01、ADCの換算）、ESP32の32.2 mAで5.3 V（末尾の桁は不明。`EXP-013`の試験3、2026-09-14）、計算で約9.8 mAのとき5.30 V（`EXP-028`、2026-10-17）、330 Ωの20本（公称値からの計算で約0.3 A）で4.90 V（`EXP-035`、2026-10-22）と5.10 V（`EXP-048`、2026-10-28）である。20本の2つは負荷の側（PTC・線・シャント・板の接点の先）の値で、`M-12001`の出口の電圧ではない。`EXP-010`のほかは`DT830B`で、どれも確度は無い。ほかの負荷で下端を下回らないことは確かめていない。servoを動かした回では、手前の端子台の分圧の読みが541から505〜568カウントへ振れた（`EXP-030`、2026-10-18、Arduino。Piはつないでいない。分圧の抵抗の位置とA0のつなぎ替えは未申告。記録の仮定で換算すると約4.9〜5.6 Vで、上は上端5.355 Vを超える。確度は無い）。**servoが動く間は、この「使い方の内」の読みに含めない（#809）** | [公式の電源のproduct brief](https://datasheets.raspberrypi.com/power-supply/micro-usb-power-supply-product-brief.pdf)（2021-11、p.3）。承認の記録は、この行を足したPRの本文 | 2026-12-27 |
| HW-TBD-035 | **`SERVO-01`（TowerPro SG90）は`M-12001`（公称5 V）から給電して使う、と決めた。**上限は、メーカーが答えた4.8–6 Vの6 Vによる。仕様表の`Operating voltage: 4.8v`は、トルクと速度の値を書いた条件の1つの値で、上限ではないと読む（#936の決定1）。**限界：**servoの入力端の電圧は動作中も停止中も測っていない。手前の端子台の分圧の読みは、動かした回に振れた（`EXP-030`。値と限りは`HW-TBD-007`）。`EXP-028`（2026-10-17。ホーンを外したかは未確認）で異常なしと申告されたのは1回目だけで、その回は起動のlogが無く、指令との対応は未確認である。2回目は、熱・異音・異臭を聞いていない。メーカーの答えは`SG90 Digital`のページのReviewsの中にあり、利用者の問いは電流についてだった。現物は`Digital`と`Analog`を分けていない（`HW-TBD-026`）。荷重のある駆動を守るのは電圧ではなく、[servo-safety-limits](servo-safety-limits.md#サーボ出力を有効化してよい条件)の`HW-TBD-020`の電流と時間の上限である | 決定：[#936](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/936)の決定1。メーカーの答え：[TowerPro公式 SG90 Digital](https://towerpro.com.tw/product/sg90-7/)のReviewsの`admin`の答え（2021-11-07、"Voltages from 4.8V – 6V are fine."）。取得 2026-12-11、保存した写しの sha256 `ff8bbc41ff1538d1f679c0dd126610ea3685f49aa03ece06b6ef8d0ddab580a1`（ページは取るたびに関連商品の欄が変わり、取り直しても一致しない）。実測：[EXP-028・030](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md) | 2026-12-02 |

[old]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/6ac05c46a6afdca989aed2a821f8aec0a3ec042f/docs/hardware/tbd-register.md
[hist]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/0354a26fa2f45c0092b8e387f125db8f537952f4/docs/hardware/tbd-register-history.md
[policy]: ../governance/hardware-safety-policy.md#値の決め方
[i18]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18
[i20]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/20
[i405]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/405
[i525]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/525
[i803]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/803
[i994]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/994
[i809]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/809
[resolved]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/6a5a584a06cf1377c2ac539a4fa2e6f0895c3f06/docs/hardware/tbd-register.md#解決済み項目
[p13]: ../protocol/esp32-pi-protocol.md#13-未決定事項
