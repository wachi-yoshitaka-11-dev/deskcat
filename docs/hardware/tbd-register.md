# Hardware TBD Register

> 状態: Active
> 目的: 安全な実装を妨げる未確定情報を追跡する

優先度：P0は電源、配線、または最初の関連driverを妨げる。P1はFeatureの受け入れまたは安全な統合を妨げる。P2は後のmilestoneまで保留できる。

## 未解決項目

`HW-TBD-007`・`022`〜`028`・`030`・`034`・`037`は、[下の項目別表](#現在状態と根拠の読み方)で読む。

| ID | 優先度 | 不足している情報／判断 | 必要な根拠 | 妨げる対象 | 対応Issue | Owner | 状態 |
|---|---|---|---|---|---|---|---|
| HW-TBD-009 | P0 | 電源予算とbackfeed review | 部品電流＋回路図＋測定計画 | Servoと全体統合 | [#525][i525] | Joint | 007、022、023、024、025、028、030、034によりBlocked。合成給電（段階C）の実測は無い。段階ごとの条件は[power-budget.md](power-budget.md)が持つ |
| HW-TBD-010 | P1 | サーボの機械的可動域とneutral。Stall／peak電流と、無負荷・動作時の電流の実測（011と合わせて） | 監視下calibration | 首振り動作の受け入れ | [#18][i18] | Human | 007、009、026、首機構（[#34](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/34)）によりBlocked。#18 の段3は[servo-safety-limits](servo-safety-limits.md)の`段3の止め`の扱いのとおり進める |
| HW-TBD-011 | P1 | サーボの速度／加速度制限 | 電流・動作試験 | Motion profile | [#18][i18] | Joint | 010によりBlocked |
| HW-TBD-013 | P1 | 軽打／持ち上げしきい値 | サーボ動作を含む取得済みraw sample | 軽打／持ち上げ動作の受け入れ | [#22](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/22) | Joint | Open |
| HW-TBD-014 | P1 | 最終serial baudと最大line length | Pi／ESP32 transport test | Protocol v1の受け入れ | [#802](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/802) | Joint | 候補値あり |
| HW-TBD-017 | P0 | 通信断の検知方式（heartbeat source、loss timeout） | Protocol合意＋latency測定。正本: [servo-safety-limits](servo-safety-limits.md#通信断時動作)、[protocol](../protocol/esp32-pi-protocol.md#13-未決定事項) | サーボの実機動作全般 | [#18][i18]、[#20][i20] | Joint | Open。**loss timeoutの値は7000 ms**（2026-11-21、[#20][i20]）。根拠と`ping`の間隔は[protocol §5.7](../protocol/esp32-pi-protocol.md#57-ping)が持つ。見張りは`hello`によるPi sessionの確立から始める。残り：`HW-TBD-020`の連続動作時間の上限との比較（servo出力の有効化の前に行う）、値を入れたbuildの実機での確認（断と判定しないこと、Piを止めたらloss timeoutで断と判定すること。未実施）、heartbeat方式（`PROTO-TBD-010`。案のまま） |
| HW-TBD-018 | P0 | 通信断時のfail-safe sequenceの選択と検証、および**recovery／reconnect動作**（断からの復帰時にサーボ出力を再有効化してよい条件と手順） | 監視下の機械試験（PWM断時の首の挙動、および復帰時の挙動）。正本: [servo-safety-limits](servo-safety-limits.md#通信断時動作) | #20、MVP受け入れ | [#18][i18] | Joint | 010、017、PROTO-TBD-013によりBlocked |
| HW-TBD-019 | P0 | 起動時とdriver故障時のサーボ出力状態（PWM driver初期化前のGPIO state、開始mode、enableまでのdelay、Pi未接続時、reset後、driver故障検知時） | 無負荷でのPWM測定＋起動時glitch確認。正本: [servo-safety-limits](servo-safety-limits.md#起動時とdriver故障時の動作) | 初回統合通電 | [#801][i801] | Joint | 010、027によりBlocked。servoを駆動する製品buildで取る項目（開始mode、enableまでのdelay、Pi未接続時、reset後、driver故障時）は、[#20][i20]の作業リスト3の窓で取る。**[サーボ出力を有効化してよい条件](servo-safety-limits.md#サーボ出力を有効化してよい条件)の行がすべて解決するまで製品buildでservoの出力を有効にしないため、どの承認の下で取るかは未決であり、#20で決める** |
| HW-TBD-020 | P1 | 実行時のサーボ安全制御（採用する検知／予防手段、電流しきい値と判定時間、連続動作時間の上限、duty cycle窓と上限、検知時の物理動作、復帰条件、秒あたり受理command数、単一commandの最大変化量、command timeout） | 電流測定手段の選定＋温度／電流試験。**正はfield単位**で[下表](#hw-tbd-020のfield単位の正)に定める。要件は[servo-safety-limits](servo-safety-limits.md#拘束stallと過負荷)、link側は[protocol](../protocol/esp32-pi-protocol.md#13-未決定事項) | 長時間動作とM6耐久試験 | [#18][i18]（連続動作時間、duty、受理数、最大変化量）、[#19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)（検知・停止・復帰、fault event）、[#1032](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/1032)（通信の行） | Joint | 009、全fieldのresolution evidence未記録、およびPROTO-TBD-011／012／013／014未解決によりBlocked |
| HW-TBD-036 | P2 | PiとESP32の間のUARTで、片方だけ電源が入っているときの回り込みについて、採った対策が安全だという根拠と、GNDを共通にしたときのPC–Pi間の電流経路。ESP32の入力の上限はVDD＋0.3 Vで、ESP32の電源が切れているときにPiの送信線がHighだと超える。**流れ込んでよい電流はESP32にもPiにも公開されておらず、計算上の最大約0.7 mAが安全だという保証は無い** | 流れ込み電流の許容値を示す一次資料、または実測 | なし（接続は[gpio-assignment.md](gpio-assignment.md)の`信号線をつないでよい条件`に従い、この行では止めない） | [#803][i803]、[#809][i809] | Joint | 対策は決定済み（2026-09-28、ユーザー決定。弱点を記録したうえで採った。[#488](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/488)）：信号線2本に直列4.7 kΩを入れ、信号線は両方の電源が入っている間だけつなぎ、電源を切る前に外す。**予期しない電源断では手順が働かず、直列抵抗だけが電流を抑える。**案B（[power-budget.md](power-budget.md)の`ESP32の給電経路`）での再評価（J8の線が抜けた場合の片側給電、4.7 kΩとX3の扱い）は[#803][i803]が持つ。案Bは同条件の5（別々に給電）と両立せず、関係は[#809][i809]で決める。**それまで案Bの構成では、UARTの信号線とGNDの線をつながない** |
| HW-TBD-041 | P1 | **#18 の段3の`範囲と margin`に使う、軸の実移動の上限。**k は回の終わりの軸の角度だけから出し、動いている間の行き過ぎを測っていない（[#18 の記録](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18#issuecomment-7702865204)）ため、`D × k` は上限ではない。正本: [servo-safety-limits.md](servo-safety-limits.md)の段3の`範囲と margin` | 軸の実移動の上限を与える方法と、その値の根拠（一次資料または実測）。出所は無い | `動作制限`の表を埋める Pull Request | なし（未起票） | Joint | Open |
| HW-TBD-042 | P0 | **`IdleTouch`を持つbuild（`firmware/esp32/README.md`の「build構成と通電」の表の下の段落）での`XPT2046`（`TOUCH-01`）の電源電流。**`IdleTouch`は`PD`＝00の制御byteを1回送るが、届いたかは確かめられず、referenceがonのままでありうる。3.3 Vでの値は資料に無い（見積もりは正本）。`T_CS`を挿さない配線では入力が浮く。5項目に効く値である（[hardware-safety-policy.md](../governance/hardware-safety-policy.md#値の決め方)の`値の決め方`）。正本: [power-budget.md](power-budget.md)の`touchを読まない製品build（no-touch-487）の通電の条件`の`XPT2046`の電流の箇条 | `IdleTouch` を持つ build を、power-budget.md の `XPT2046` の電流の箇条が受け入れの対象とする配線（入力が浮かない配線）で動かしたときの、通電からの 3.3 V での電源電流が、policy の値の決め方で決まること（資料の値か実測） | `IdleTouch`を持つbuildの通電（受け入れによる通電を除く） | なし（未起票） | Joint | Open（2026-12-07、[#996](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/996)で登録） |
| HW-TBD-043 | P0 | **`DISP-01`の、(1) [logic IOの電圧](gpio-assignment.md#msp2807のlogic-ioが33vで動作することを現物で確認した)と、(2) 信号の線の`pin header対応`。**(2)のうち`RESET`・`SDO`・`T_IRQ`は、今の板でつながっている記録が無い。ほかの9本は、描画と撫での読みで見た | (1)は、backlightを点けて描画している間の`3V3`とlogicの電源の差が、0.2 V以内だという実測（入力の上限の0.3 Vと、`VOH`が`VIH`に足りる差`0.0625×VDD`の、小さい方）と、同じ節の`PENIRQ`・`VDDI`の扱いの決定。(2)は線を挿し直した後の目視（[項目2](gpio-assignment.md#電源pinの短絡誤配線の確認非通電)）の記録 | `DISP-01`をつなぐ通電（所有者の1件ごとの受け入れによる通電を除く。**受け入れの危険の中身に、入力の上限を超えて`DISP-01`が傷みうることを書く**）。`HW-TBD-042`が閉じても止める | [#803][i803] | Joint | Open |

## 現在状態と根拠の読み方

値・安全条件の正本は各行のリンク先、状態と妨げる対象はこの台帳が持つ。
縮める前の行の全文は[固定した版（`6ac05c46`）][old]、その前の経緯と承認の出所は[判断記録（`0354a26f`）][hist]の、同じIDの行・節にある。**固定した版（URLに40桁のcommitを含むリンク）の字は、今の値・安全条件ではない。**今の値は同じ名前の今の文書で読む。
`HW-TBD-022`・`028`・`030`・`034`の判定は、[#809][i809]で設計を決めたときに書き直す。

### HW-TBD-007

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Human |
| 不足している情報／判断 | **Raspberry Piの公式文書が求める5.1 Vと、`M-12001`の公称5 Vの差が、Piの使い方の内かどうか。**残るのはこれだけである。Piの`PWR IN`と`CABLE-PI-PWR-01`の嵌合接点の限界の値は、[値の決め方][policy]の2つ目の箇条により求めない |
| 必要な根拠 | Raspberry Piの公式文書の電源の要求と、`M-12001`の公称 |
| 妨げる対象 | 初回統合通電 |
| 対応Issue | [#809][i809] |
| 状態 | Open |

### HW-TBD-022

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Human |
| 不足している情報／判断 | 大電流経路の線材・接続部材について、次の4つ。許容電流は(1)〜(3)、配線の確認は(4)。(1) 案Bの`J8`の枝の線とつなぎ、5V-NODEに載るB1の上の要素。(2) ingressの上限を出す定格の最小値を、幹線だけで取るか、分岐も含めるか。(3) `PSU-PI-A-02`のcable一体の線の許容電流（未確認。[hardware-bom.md](hardware-bom.md)の同行）。(4) `PROTO-02`の分岐点の節点の配置・導通・絶縁の確認 |
| 必要な根拠 | (1)(3)は、線材・cableなら公開された許容電流か導体抵抗、接続部材ならメーカーが公開する電流定格。ほかの経路の値と、今の判定は、[経路部品と定格](power-budget.md#経路部品と定格)が持つ |
| 妨げる対象 | ingressの上限の確定、合成給電（段階C） |
| 対応Issue | [#809][i809]、[#405][i405]（(4)） |
| 状態 | Open。確定した線材の値は連続の電流だけで、**短絡の安全の受け入れを表さない。**star pointの構成の確認は[HW-TBD-034](#hw-tbd-034)の(5)が持つ |

### HW-TBD-023

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Human |
| 不足している情報／判断 | ESP32 boardのregulator `U2`について、(a) 出力の全体が限界の内側にあると判定する材料（board自身とGPIOの負荷の資料の値の上界と、`3V3` pinから外のmoduleの分を確度の分かる方法で測る手段。または、全体を確度の分かる方法で測る手段）、(c) 短絡・折り返し特性、(d) decouplingの内訳・容量。(b) LDO種別は確定 |
| 必要な根拠 | (a)の限界は`U2`の出力の全体で538.8 mA（`TJ` 125 ℃。[電源文書](power-budget.md#3v3-pinの限界2026-12-06)）。**`3V3` pinから外へ出せる量ではない。**周りの温度の上界（[#809][i809]）と、このboardの`Rθja`は未確認である。(c)は電流制限と熱shutdownだけ確定、(d)は個数まで確認 |
| 妨げる対象 | ESP32をPCのUSBから給電する構成で、`3V3` pinから新しい外部負荷を取ること。**出力の全体が(a)の限界の内側にあると判定でき、かつ(c)が満たされない限り許可しない。**(a)の限界が決まったことは、判定したことではない。例外は、`ACCEL-01`／`ENV-01`（[#445](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/445)）、`DISP-01`の通常接続（[HW-TBD-024](#hw-tbd-024)）、LEDの2枝（[2026-10-12のユーザーの承認](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514#issuecomment-6124265343)。電流は`3V3`系に数える。書き込みと初回通電は別の承認を取る）である。**どれも本項の値の解決ではない** |
| 対応Issue | [#803][i803]、[#809][i809] |
| 状態 | Open。今の接続で、ESP32が0.5 Aを流し続けると置いた場合と、`DISP-01`の`R5`の先の短絡のときは125 ℃を超える。これは**受け入れた残る危険**である（所有者の承認、2026-12-06T04:07:55Z。条件：Wi-Fi・Bluetoothを使わない。期限：3.3 V側の対策〔#809〕が入るまで） |

### HW-TBD-024

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Human |
| 不足している情報／判断 | MSP2807（`DISP-01`）が耐えられる電流の上限。`U1`の供給能力だけでは決まらない |
| 必要な根拠 | 公開資料からも、壊さない方法からも得られていない（`U1`の`Ilimt`はtypのみ。backlightの経路とLEDの個数を確定できない）。分解して確かめない（[測定は現物を改変しない](../governance/hardware-safety-policy.md#測定は現物を改変しない)）。調べた資料は[電源文書](power-budget.md)の`MSP2807の電流上限の扱いと、段階Cの測定4`が持つ |
| 妨げる対象 | `DISP-01`を、次の通常接続のほかの構成で給電すること。段階Cの測定4は、MSP2807を接続せず行わない。**ESP32の`3V3` pinへの通常接続（backlightの点灯、`ACCEL-01`／`ENV-01`への追加を含む）は、[#461](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/461)の承認範囲である**（2026-09-23、ユーザー承認）。外部電源・段階Cへ広げない |
| 対応Issue | [#809][i809] |
| 状態 | Open |

**#461は残る危険の受け入れで、上限値やmoduleの保護の証明ではない。**接続の許可と実行の承認は別である。実行には[電源文書](power-budget.md)の`DISP-01`追加接続の手順の条件(1)〜(7)と停止条件を用い、人間の当日の判断を得る。
featureなしの製品buildで`XPT2046`が`touch panel`へ流す駆動電流は、別の`TBD`として[電源文書](power-budget.md#製品buildfeatureなしの通電の条件)が持つ。

判断に使った計算（前提はWi-Fi・Bluetooth不使用、周囲40 ℃の仮定、LEDの2枝を含まない。0.31 Wがbacklightだけの消費かmodule全体の消費かは確認できておらず、電流が大きくなる側で足した。`TJ`は、その電流が流れ続けると仮定した値である。式の全文は[固定した版][old]）：

| 場合 | `3V3`系の電流 | 熱（`U2`） |
|---|---|---|
| 通常 | 101.54（ESP32とセンサ2点）＋93.9（backlight。LCD Wikiの0.31 W）＋50（ILI9341）＝約245.4 mA | `TJ` 約81.1 ℃ |
| `R5`の先の短絡 | 101.54＋495.0（3.366 V ÷ 6.8 Ω）＋50＝約646.5 mA | `TJ` 約141 ℃。限界の125 ℃を超え、熱shutdown（typ 150 ℃）まで約9 ℃ |

- 短絡のときの電流は`U2`の電流制限（min 1.25 A）に届かず、働きうる保護は熱shutdownだけである。5 Vの入口の`PROT-OC-01`もこの故障を止めない。この超過の受け入れと期限は[HW-TBD-023](#hw-tbd-023)の状態が持つ。
- `R5`の6.8 Ωは刻印の読み取りで、公差は分からない。`R5`が先に壊れて電流が止まるか、`U2`が先に止まるかは、断定しない。
- 既知の経路だけの計算で、`VCC`から出るほかの枝が無いことは確認していない。
- backlightが`U1`の出力側にあれば、合計（約144 mA）は`U1`の保証出力100 mA（min）を超える。`U1`の`PD`（最大300 mW）を超える条件は検討しておらず、3.3 V railの下限の導き直しも要る。

### HW-TBD-025

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Human |
| 不足している情報／判断 | 周辺module3点へ給電する条件。(a) moduleとしての許容電圧範囲、(b) 全moduleの安全な電流の上限（moduleの上の5項目に効く部品の特定と、その部品の資料の値） |
| 必要な根拠 | (a) [電源文書](power-budget.md#33-v-railの許容電圧範囲)の`3.3 V railの許容電圧範囲`。**条件付きの設計判断で、保証値ではない**（下限を導き直す条件も同節が持つ）。(b) `ACCEL-01`は、5項目に効く部品が載っていないことを刻印と接写で確認済みとしているが、**写真の保管先は`TBD`で、[policy][policy]の「写真で残す」を満たしたかは確かめられていない。**`ENV-01`は、moduleの資料の部品表と回路図で同じことを確かめたが、**刻印での特定を試すまで未了**とする。`DISP-01`は未達 |
| 妨げる対象 | 外部の3.3 V電源から周辺module3点へ給電すること（例外は無い）。ESP32をPCのUSBから給電する構成で、[HW-TBD-023](#hw-tbd-023)の例外のほかの接続で周辺module3点へ給電すること。段階Cの測定では、`DISP-01`を使わないので(b)は条件に入らない（[電源文書](power-budget.md)の`MSP2807の電流上限の扱いと、段階Cの測定4`）。(a)は給電経路に関わらず要る。`HW-TBD-024`の接続の判断と電流の計算を、(b)の代わりにしない。今の`3V3` pinの接続は、[HW-TBD-023](#hw-tbd-023)の例外の承認による |
| 対応Issue | [#809][i809] |
| 状態 | Open。段階Cでは`DISP-01`を使わず、最終の構成での確認は[#809][i809]が持つ。`ACCEL-01`と`ENV-01`の残りを誰がいつ確かめるかは決めていない |

### HW-TBD-026

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Joint |
| 不足している情報／判断 | **SG90の電気的駆動条件。**(a) 制御logic要件（3.3 V driveで確実に動くかと、level shifterの要否）、(b) PWM周期／rate（50 Hzは一般値で、確定値として採らない）、(c) 許容最小／最大pulse幅（機械的可動域は`HW-TBD-010`）。今の値と要件は[servo-safety-limits.md](servo-safety-limits.md#サーボ識別情報)の識別情報表が持つ |
| 必要な根拠 | 無負荷試験と実測。**メーカー資料では埋まらない**：datasheet PDFは無く、製品ページの仕様表（[Digital](https://towerpro.com.tw/product/sg90-7/)、[Analog](https://towerpro.com.tw/product/sg90-analog/)、[Download](https://towerpro.com.tw/download/)。2026-08-24取得）に3項目の記載が無い。`Dead band width: 1 us`からpulse幅範囲を導かない。Q&A欄の可動域0〜150度（2022-03-02）は値に採らない。第三者掲載の`Soldered_101246.pdf`を一次資料に採らない |
| 妨げる対象 | `SERVO-PWM`の駆動条件の確定、servoの実機動作全般。未決のままservoを駆動するときの扱いは、[測定のための駆動](servo-safety-limits.md#測定のための駆動承認の状態の項目6)の表にある |
| 対応Issue | [#801][i801] |
| 状態 | Open（007／009によりBlocked。値は1つも確定していない）。level shifterの要否と、どちらの品かは、人間が判断する |

**品の特定：**現物は`SG90 360 degree`ではない（高さの実測27 mm。2026-08-28、巻尺で筐体の底面から出力軸側の最上部まで、誤差は校正していない。[#257](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/257)。仕様表は`Digital`／`Analog`が29 mm、`360 degree`が22 mm）。**`Digital`と`Analog`は寸法が同じで分けられず、どちらかは未確定である。**確定させずに初回動作へ進めることは、2026-09-22に所有者が承認した（[出所][hist]）。

### HW-TBD-027

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Human |
| 不足している情報／判断 | **`RES-PULL-01`（`SERVO-PWM`の外部pull-down）の、今の板でのreset中の実測。**GPIO27はreset時に内部pullの無いhigh-Zなので、外部pull-downは、PWM driverの初期化前にservoが不定pulseを受けないための**必須**部品である |
| 必要な根拠 | [HW-TBD-027の証拠契約](#hw-tbd-027の証拠契約)の4点 |
| 妨げる対象 | 初回統合通電、`HW-TBD-019`の起動時状態の確定 |
| 対応Issue | [#801][i801] |
| 状態 | Open。証拠契約の1〜3は満たし、**4は今の板で未了である**（下） |

1. `4.7 kΩ`×`1本`（2026-08-25。導出は[gpio-assignment.md](gpio-assignment.md#起動時状態を確定させる外部pull)）。この値を一般値で始めてよい側に置くことは、2026-08-26に人間が承認した（[出所と範囲][hist]）。
2. [hardware-bom.md](hardware-bom.md)の`RES-PULL-01`が満たす。
3. `R3`を、2026-10-31の板の組み直しで`SERVO-PWM`（GPIO27）とGNDの間に実装した（[配線表](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/breadboard-rebuild/wiring-table.md)）。
4. 組み直す前の板では0.00 V（2026-08-29、`DT830B`の20 Vレンジ。servoとservo電源は無し、ENを押し続けてresetに保持）。**今の板では測っていない。**[#801][i801]の作業リスト3の窓で取り直す（手順は[servo-safety-limits](servo-safety-limits.md#reset中のservo-pwmの読み801)）。

### HW-TBD-028

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P1／Joint |
| 不足している情報／判断 | **電源品質の数値制限。**(a) Pi入力の最低電圧、(b) ESP32入力／3.3 Vの最低電圧、(c) 最大定常ripple、(d) 最大transient droopと継続時間、(e) connector／wireの最大温度上昇。規則と値は[受け入れ条件](power-budget.md#受け入れ条件)が持つ。確定しているのは(d)の継続時間0である。(b)のESP32の5 V入力側は4.6 Vを導いてあり、合否の閾値として確定させるかが残る。3.3 V側の下限は[HW-TBD-025](#hw-tbd-025)(a)の条件付きの設計判断に従う。許容するbrownout／reset回数の0回は確定済みで、この行に含めない |
| 必要な根拠 | 各deviceの動作電圧範囲と、線材・connectorの温度の条件（一次資料）。実測は、その後の受け入れ試験で照らす。資料に無い値を代わりに置かない |
| 妨げる対象 | 電源系の受け入れ承認、合成給電（段階C）の合否判定 |
| 対応Issue | [#525][i525]、[#809][i809] |
| 状態 | Open。(a)は一次資料が無く、要件から外した（2026-09-06、PM決定。Pi側の(c)(d)も対象外。戻す条件は同節）。(b)〜(e)は`HW-TBD-022`／`023`と`025`(a)に従属し、AIが提案し人間が承認して決める。照合は未着手である。**測れることと合否を判定できることは別で、測定値から合否を導かない。**閾値が確定しても、`HW-TBD-034`が解けるまで判定できない |

### HW-TBD-030

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P1／Human |
| 不足している情報／判断 | **逆極性保護の実装と確認。**要否と方式は2026-08-24に人間が承認した。内容（1：ingressのP-ch MOSFET、2：極性が決まる接続と通電前の配線確認手順）は[逆極性保護のdesign review](power-budget.md#逆極性保護のdesign-review)が持つ |
| 必要な根拠 | (ii) MOSFET（`PROT-RP-01`）の実装。(iii) 色分けを成立させる接続部材の選定。(iv) `3V3` pin → 周辺module3点の区間に、`通電前の配線確認手順`を実施した記録。ほかに、実回路の`VGS`が−4 Vより深いという根拠が無い |
| 妨げる対象 | 合成給電（段階C）の配線承認。方式が決まっただけでは与えない |
| 対応Issue | [#405][i405]（(ii)(iii)）、[#809][i809]（(iv)と`VGS`） |
| 状態 | Open。**MOSFETを実装するまで、経路に逆極性の保護部品は1つも無い。実装しても、下流の手配線の区間は守らない**（守るのは承認内容の2）。2026-08-26に人間がcloseしないと判断した。closeの条件は、方式が決まったことでなく、守れる状態になったことである。(ii)〜(iv)が解けたら、人間が改めて判断する |

### HW-TBD-034

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P1／Human |
| 不足している情報／判断 | **電源過渡の測定方式と、合格主張を張ってよい範囲。**ESP32自身のADCは、自身の給電のもとになるrailを読むので、brownout／resetで止まる区間を観測できない。方式1（独立した外部観測）を採り（2026-08-16、人間の決定）、記録係はArduino Uno R3だけとする（提案PM、承認ユーザー、2026-09-13）。**採用は記録係の役割に限り、必要な帯域を満たす主張を含まない。**値と規則は[電源文書](power-budget.md)の`測定計画`が持つ |
| 必要な根拠 | closeには次の全部が要る。(2) 方式1の実装。(5) GND topologyへの影響の確認（star point構成の、実配線での確認）。(6) 必要な帯域の一次資料。(6b) Power Treeのschematic粒度の確認（`F1`／`T1`／`OPAMP`の役割、どちらが電源電流の経路に直列でどちらが制御側か、GNDとbackfeedの経路の一致。block図では足りない）。(7b) 実配線に対して、4文書（技術ガイド、[policy](../governance/hardware-safety-policy.md)、power-budget.md、[#3](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/3)）の合格主張を照合し直すこと（(2)と(5)の後） |
| 妨げる対象 | **[技術ガイド](../DeskCat_Microcontroller_Development_Guide.md)のゲートA**（起動時の電源過渡の実測）、および`HW-TBD-009` |
| 対応Issue | [#405][i405]（(5)）、[#525][i525]（(2)(6)(6b)(7b)。段階Cの初回通電の前提）、[#809][i809] |
| 状態 | Open。**測定値から受け入れの合否を導けない。実装と文書の整合だけでcloseしない。**(1) 測定器の採否、(3) 基準電圧の校正、(4) SRAM 2 KBに対する取得方式は済んだ。(7a) 設計に対する4文書の照合は、M1（policyの独立5 Vサーボ電源と、入力1系統の関係）を除いて済んだ（[#3](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/3)の達成の行、[照合表](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/537)）。M1の今の読みは[電源文書](power-budget.md)の`電源rail構成案`が持つ |

### HW-TBD-037

| 項目 | 現在の判定 |
|---|---|
| 優先度／Owner | P0／Joint |
| 不足している情報／判断 | **#514のLEDの回路・表示の実機での成立。**回路・部品・表示の意味と、未了の項目は[回路案](led-514-demo.md)が持つ |
| 必要な根拠 | (1) 回路案の`未了`の項目。(2) protocolの継続通信（`PROTO-TBD-010`）を実装・検証し、製品buildの`happy`受信と合わせて、Pi停止・再接続・撫で操作でのLEDの表示を実機で確認する。(3) 段階Cの境界（[電源文書](power-budget.md)の`#514のLEDを追加する場合の差分`。計算で、実測の前の値）を、LED電流の実測の後に見直す。**`DT830B`の読みは合否に使わない**（条件は[#525][i525]が持つ）。白が暗い場合は駆動回路を見直す |
| 妨げる対象 | LEDの配線・通電・hardware依存driver・統合表示。用途と本数はユーザーが、抵抗の型番と回路は人間が承認した（2026-11-15、VM側のPMのセッション）。**色の割当てはAIの選定で、人間の承認はまだ無い** |
| 対応Issue | [#20][i20]（Pi停止後の再接続と`PROTO-TBD-010`）、[#21](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21)（撫で操作） |
| 状態 | Open。通電は2026-10-12にユーザーが承認した（[HW-TBD-023](#hw-tbd-023)の例外）。`no-touch-487,led-no-touch-514`のbuildでは、白の点灯・点滅の切り替えと、`happy`での赤の1秒点灯を実機で見た（2026-11-22）。製品build（featureなし）は2026-12-15に2回通電し、撫でてLCDが`Happy`になる所までを見た（[Version Record](../toolchains/version-records/2026-12-15-product-build-window-native.md)、#903の[1回目](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7738465516)と[2回目](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7738966144)）。**製品buildでLEDの表示を確かめた記録は無い** |

## 対応Issue列

- その`TBD`を**解消する側**の、開いているIssueだけを、主従を付けずにすべて書く。解けるのを待つ側は書かない（`妨げる対象`列が表す）。`必要な根拠`が求める作業を範囲に含むかで決める。どれか一つが解決しても行はcloseしない。
- 無ければ`なし（未起票）`と書き、空欄にしない。
- **Issueがcloseされても、`TBD`が解決したことにはならない。**[解決手順](#解決手順)の1〜8を満たしていなければ行を残し、残作業を担うIssueが無くなったなら、起票してこの列へ追加する。
- 本文から`TBD`の字が消えても、行を自動でcloseしない。

`HW-TBD-041`を登録した[#862](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/862)と、`HW-TBD-042`を登録した[#996](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/996)は、値を得る作業を範囲に持たない。

## Owner列

**その行に残っている行為を誰が行うかを示す。**`Human`は人間しかできない行為（現物を見る、はんだ付けする、買う、監視下で通電する）だけ、`AI`は机上で閉じる行為だけ、`Joint`は両方が残っている。提案はどの行でもAIが出し、承認は人間が行う。
**`Owner`を、AIが提案を出さない理由として引用しない。**理由になるのは、一次資料が無いことと、実測が要ることだけである。
2026-09-07より前に付けた値は、この定義に照らしていない。`対応Issue`を進めるときに合わせる。

## 登録範囲

- 正本文書の本文に`TBD`と書いた安全・電気・機械項目は、必ずこの台帳へ行を追加し、値を確定させる正本文書へリンクする。表の`TBD`セルだけで管理しない。
- Protocol側の未決事項は`PROTO-TBD-*`で管理し、ここでは行を重複させない。
- Issueの着手可否（`status:blocked`）は、**この台帳の`HW-TBD-*`と[Protocol TBD register](../protocol/esp32-pi-protocol.md#13-未決定事項)の`PROTO-TBD-*`の両方**で、そのIssueを妨げる行が解決済みかを見て判断する。両者は同じ強さで扱う。

両方に関係する項目は、IDではなくfieldの単位で、片方を正、もう片方を参照とする。片方が解決しても、もう片方を自動でcloseしない。

| このIDの正 | 対応するprotocol側ID | field単位の正 |
|---|---|---|
| HW-TBD-014 | PROTO-TBD-001、PROTO-TBD-002 | baudと最大line長の値はProtocol側。実機transport testの実施責任はこの台帳 |
| HW-TBD-017 | PROTO-TBD-010 | heartbeat方式（何をheartbeatとするか）はProtocol側。loss timeoutの実測値はこの台帳 |
| HW-TBD-018 | PROTO-TBD-013 | fail-safe sequenceの選択と機械試験、**recovery／reconnect動作（復帰時の物理的な再有効化条件と手順）**はこの台帳。Stale commandの拒否条件はProtocol側であり、復帰時にどのcommandを受理するかは`PROTO-TBD-013`が決める |
| HW-TBD-019 | — | この台帳 |
| HW-TBD-020 | PROTO-TBD-011、PROTO-TBD-012、PROTO-TBD-013、PROTO-TBD-014 | [下の表](#hw-tbd-020のfield単位の正)による |

### HW-TBD-027の証拠契約

「実装した」「測ってLowだった」という主張だけではcloseしない。次の4点がすべて揃うまでOpenとする。値を決めた文書だけでcloseすると、pull-downが無いのに`HW-TBD-019`のBlockedが外れる。

| # | 条件 | 記録先 | 記録する内容 |
|---|---|---|---|
| 1 | 抵抗値と本数の選定 | [gpio-assignment.md](gpio-assignment.md#信号inventory)の`SERVO-PWM`行 | 値・本数と、ESP32のGPIO駆動能力およびservo側入力インピーダンスから導いた根拠 |
| 2 | 購入 | [hardware-bom.md](hardware-bom.md)の`RES-PULL-01` | 型番と入手日 |
| 3 | 実装 | [HW-TBD-027](#hw-tbd-027) | 実装日と接続先（`SERVO-PWM`とGNDの間であること） |
| 4 | reset中の実測 | [HW-TBD-027](#hw-tbd-027) | 下の測定条件と、測定した電圧値 |

測定条件は次を満たす。**満たさない測定はこの行の根拠にしない。**

- **servoを接続せず**、servo電源も投入しない（servo側の入力が並列に入ると、pull-downだけの効果を分離できない）
- **ESP32をresetに保持した状態**で測る（GPIO27がhigh-Zになるのはこの区間である）
- 測定点は`SERVO-PWM`の信号線とGNDの間である

**判定閾値は`HW-TBD-026`(a)（SG90がLowと解釈する電圧の上限）が決まるまで確定しない。したがって`HW-TBD-027`は`HW-TBD-026`より先にcloseできない。**測定値だけで「Lowだった」と結論しない。

### HW-TBD-020のfield単位の正

**[servo-safety-limits](servo-safety-limits.md)は安全要件と有効化ゲートの正本**（何を満たすべきか、検知したら何をするか）、**この台帳は実測値の正本**（しきい値、時間、上限の数値）である。
正でない側では、値や要件を確定しない。

| Field | 正 | もう一方の役割 |
|---|---|---|
| 採用する検知／予防手段 | [servo-safety-limits](servo-safety-limits.md#拘束stallと過負荷)（安全要件としての選択） | この台帳は選定試験のevidence |
| 検知したときの物理動作 | [servo-safety-limits](servo-safety-limits.md#拘束stallと過負荷)（trajectory中止かPWM disableか） | この台帳は機械試験のevidence |
| 復帰条件 | [servo-safety-limits](servo-safety-limits.md#拘束stallと過負荷)（復帰を許す条件） | この台帳は冷却時間の実測値 |
| 電流しきい値と判定時間 | この台帳（電流測定） | 安全要件側は値を再掲しない |
| 連続動作時間の上限 | この台帳（温度試験） | 同上 |
| Duty cycle窓と上限 | この台帳（温度試験） | 同上 |
| servoの秒あたり受理command数 | この台帳（温度／電流試験） | 同上 |
| 単一commandの最大変化量 | この台帳（動作・安全試験） | 同上 |
| Command timeout | この台帳（Protocol／fail-safe試験） | 同上。Protocol側のstale command拒否条件はPROTO-TBD-013 |
| ESP32がPiの`sid`について持つ記録 | [protocol §3.1](../protocol/esp32-pi-protocol.md#31-session-idが必要な理由) | この台帳は値を持たない。足りる条件は[servo-safety-limits.mdのgateの行](servo-safety-limits.md#サーボ出力を有効化してよい条件)が持つ |
| `sid`の衝突許容確率と、`stale_session`による選び直しの回数の上限（session回復契約） | PROTO-TBD-011 | — |
| `hello`の再送回数の上限と、`rate_limited`の後のcooldown | PROTO-TBD-012（protocol負荷試験） | — |
| fault eventの名前とpayload schema（3原因を区別） | PROTO-TBD-014 | — |

- `HW-TBD-017`は、heartbeat方式とloss timeoutの両方が確定するまでcloseしない。
- `HW-TBD-018`は、fail-safe sequenceとrecovery／reconnect動作の両方が確定するまでcloseしない。
- `HW-TBD-020`は、上表の**全field**について、確定した要件または値、根拠へのlink、適用条件、review結果が正本に記録され、`PROTO-TBD-011`〜`014`がProtocolの未決定事項表からすべて削除されてRevision履歴に解決根拠が残るまで、closeしない。**一つでも欠ける場合は、サーボ出力の有効化gateを開かない。**
- `HW-TBD-017`〜`020`の4つがすべてcloseしたら、[#913](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/913)のモデル検査を見送った決定を見直す（決定は自動では反転しない）。

## 解決手順

### 状態変更時の参照確認

状態を変える前に、対象IDと関連ID・部品IDで`docs/`全体を検索し（例：`rg -n 'HW-TBD-024|HW-TBD-025|DISP-01' docs`。履歴や計画文書も除外しない）、関連Issue／PRの本文・コメントも確認する。

| 分類 | 更新の扱い |
|---|---|
| 現在の値・条件・状態の正本 | 該当fieldと判断根拠を更新する。ID全体のcloseと部分解決を区別する |
| 現在状態を写した派生文（「Xが未解決だからY不可」等） | 適用対象を照合し、状態を重記せず正本のID・節へリンクする |
| 手順固有の開始・停止条件 | 維持する。状態が変わっても自動解除せず、その手順への適用を判断する |
| 日付付きの観測・承認・旧判断・Revision行・固定commit引用 | 承認と実測の要点は保持する。旧判断と直した経緯は消してよく、指すときはcommit SHAを固定したリンクにする。一括置換しない |

検索範囲・採否・変更前後・残件は同じIssue／PRに残す。現在の参照には節へのリンク、過去の証拠にはcommit SHAを固定したリンクを使い、行番号だけで引用しない。

`PROTO-TBD-*`は、[Protocol](../protocol/esp32-pi-protocol.md#13-未決定事項)の未決定事項表に行が残っている限り未解決として扱い、
その`TBD`をfieldに含む`HW-TBD-*`はcloseしない。解決した行を表から削除する前に、同文書のRevision履歴の節へ
**そのIDそのもの**、解決日、根拠へのlink、解決したfieldを記録する。

次の手順1〜8は`HW-TBD-*`にだけ適用する。

1. 現物の正確な表示を記録する。
2. 公式文書を添付またはリンクする。
3. 関連する制限を正本文書へ記録する。
4. 文書だけでは不十分な場合は必要な測定を実行する。
5. 試験のIssueをリンクする。
6. [状態変更時の参照確認](#状態変更時の参照確認)で分類し、影響するGPIO、電源、protocol、安全文書の現在の記述を更新する。
7. 関連Issueをblockedからreadyへ変更する。
8. 行を[解決済み項目](#解決済み項目)へ移し、解決内容・根拠・Close日を書く。

## 解決済み項目

次の番号の解決内容と根拠は、[行を消す前の版（`6a5a584a`）の解決済み項目](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/6a5a584a06cf1377c2ac539a4fa2e6f0895c3f06/docs/hardware/tbd-register.md#解決済み項目)にある。ほかの記述がこれらの番号の行を指すときは、その版の行を読む。

| Close日 | ID |
|---|---|
| 2026-08-05 | `HW-TBD-006` |
| 2026-08-12 | `HW-TBD-029` |
| 2026-08-15 | `HW-TBD-001`、`HW-TBD-003`、`HW-TBD-015` |
| 2026-08-25 | `HW-TBD-031` |
| 2026-09-07 | `HW-TBD-032` |
| 2026-11-10 | `HW-TBD-012`、`HW-TBD-016` |
| 2026-11-11 | `HW-TBD-005` |
| 2026-12-12 | `HW-TBD-021`、`HW-TBD-038`、`HW-TBD-039`、`HW-TBD-040` |

`HW-TBD-012`で採った値を後で変える場合は、製品buildを書き込む実機の窓で判定の回数を数える（`EXP-044`と同じ形）。

次の行は、値・適用条件・限界か根拠がほかの今の文書に無いので残す。

| ID | 解決内容 | 根拠 | Close日 |
|---|---|---|---|
| HW-TBD-002 | **`DISP-01`（MSP2807）のpin配列、電源pin、board上のdecoupling実装を現物で確かめた。**裏面ラベルは左→右に`T_IRQ`〜`VCC`で、datasheetの1=VCC…14=T_IRQとは逆順である。decouplingは`C1`（積層セラミック、`U1`近傍）1個の存在を確認した。容量表記は無く、値は不明のままである。backlight回路のLED接続経路は`HW-TBD-024`の範囲であり、この行には含まれない | pin配列：現物写真（2026-08-13）。電源pin：2026-09-05の非通電導通測定（[sensor-datasheet-notes.md](sensor-datasheet-notes.md)のBacklight行）。decoupling：2026-09-05の接写。[縮める前の行](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/6a5a584a06cf1377c2ac539a4fa2e6f0895c3f06/docs/hardware/tbd-register.md#解決済み項目) | 2026-09-06 |
| HW-TBD-004 | **`ACCEL-01`のI2C addressは`0x53`である**（`SDO`→GND）。moduleへ入れてよい電圧は、ICの範囲と同じ2.0–3.6 Vとする（人間の承認、2026-09-21）。**限界：**正しく製造された個体を前提とし、headerからICまでの経路は確かめていない。応答しなかった起動が1回ある（`EXP-071`。原因は未記録） | 今の板で`0x53`からDevice ID `0xE5`を読んだ記録（[experiment-log](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md)の`EXP-052`）。電圧の承認の[出所][hist] | 2026-12-25 |
| HW-TBD-008 | **GPIO割り当ての[競合check](gpio-assignment.md#競合check)を済ませた。**`DISP-01`のlogic IOの電圧と信号の線は`HW-TBD-043`、UARTの回り込みは`HW-TBD-036`へ分けた。**限界：**`ADC-5V`の分圧が今の板に入っていることは確かめていない。線どうしの短絡は総当たりで測っておらず、動きに出ない弱い短絡と、穴の中の接触の不良は、見つけられないまま残る | 競合checkの各項目 | 2026-12-25 |
| HW-TBD-035 | **`SERVO-01`（TowerPro SG90）は`M-12001`（公称5 V）から給電して使う、と決めた。**上限は、メーカーが答えた4.8–6 Vの6 Vによる。servoの入力の設計どおりの値は`M-12001`の公称の出力5 Vで、この上限の内である（[値の決め方](../governance/hardware-safety-policy.md#値の決め方)の1つ目と2つ目の箇条）。メーカーの答えは"our SG90"と型番を名指ししており、同節の「現物と同じ型番の資料に限る」に当たると読む。仕様表の`Operating voltage: 4.8v`は、トルクと速度の値を書いた条件の1つの値で、上限ではないと読む（この2つの読みは#936の決定1による）。**限界：**servoの入力端の電圧は動作中も停止中も測っていない。異常が無かった記録は無負荷の単発の指令（EXP-028、2026-10-17）で、記録された電圧は`M-12001`の無負荷の出力`+5.35 V`（テスターの読み）である。メーカーの答えは`SG90 Digital`のページのReviewsの中にあり、利用者の問いは電流についてだった。現物は`Digital`と`Analog`を分けていない（`HW-TBD-026`）。荷重のある駆動を守るのは電圧ではなく、[servo-safety-limits](servo-safety-limits.md#サーボ出力を有効化してよい条件)の`HW-TBD-020`の電流と時間の上限である | 決定：[#936](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/936)の決定1（所有者の承認 2026-12-02T07:59:22Z と、根拠の直しの承認 2026-12-02T08:11:26Z。同Issueの`承認`の節）。メーカーの答え：[TowerPro公式 SG90 Digital](https://towerpro.com.tw/product/sg90-7/)のReviewsの`admin`の答え（2021-11-07、"Voltages from 4.8V – 6V are fine."）。取得 2026-12-11、保存した写しの sha256 `ff8bbc41ff1538d1f679c0dd126610ea3685f49aa03ece06b6ef8d0ddab580a1`（ページは取るたびに関連商品の欄が変わり、取り直しても一致しない）。実測：[EXP-028](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-028-sg90の初回のサーボ動作の試み測定用buildジャンパー線の接続2回試みた) | 2026-12-02 |

[old]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/6ac05c46a6afdca989aed2a821f8aec0a3ec042f/docs/hardware/tbd-register.md
[hist]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/0354a26fa2f45c0092b8e387f125db8f537952f4/docs/hardware/tbd-register-history.md
[policy]: ../governance/hardware-safety-policy.md#値の決め方
[i18]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18
[i20]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/20
[i405]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/405
[i525]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/525
[i801]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/801
[i803]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/803
[i809]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/809
