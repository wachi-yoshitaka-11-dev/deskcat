# Hardware Bill of Materials

> 状態: Draft — 正確なmoduleは現物確認が必要
> 正本とする情報: 部品識別情報と一次資料

## 規則

- 正確なメーカー、model、suffix、module boardの識別情報と、識別に使った現物の表示または写真を記録する。
- 候補例や類似部品を、採用済み部品として扱わない。
- メーカーのデータシートとmodule回路図を個別にリンクする。
- deviceの識別情報が`TBD`の間はdriver開発を開始しない。
- 部品を交換する場合は、既存行を黙って変更せず新しいBOM revisionとして記録する。

## 状態ラベル

| 状態 | 意味 |
|---|---|
| `Selected` | 初期DeskCat製作で使用する予定 |
| `Required` | 機能は必要だが、正確な部品は未選定 |
| `Candidate` | 評価中 |
| `Deferred` | 初期MVPには含めない |
| `Not used` | 初期製作の対象外と明示済み |

## 計算機とstorage

| Ref | 機能 | 部品／module | 状態 | 正確なメーカー／suffix | 公式文書 | 電源 | Peak電流 | 根拠／残作業 |
|---|---|---|---|---|---|---|---|---|
| MCU-01 | Real-time I/O controller | ESP-WROOM-32D開発ボード（秋月電子 M-13628） | Selected | module刻印`ESPRESSIF`／`ESP32-WROOM-32D`／`FCC ID : 2AC7Z-ESPWROOM32D`／技適`Ⓡ 211-171102`（2026-08-13読了）。基板silk`ESP32_DevKitc_V4`（Espressif ESP32-DevKitC V4、38pin／wide版）、日付コード`30 18` | [秋月](https://akizukidenshi.com/catalog/g/g113628/)（boardのpin配列表・回路図は含まない）、[公式guide](https://docs.espressif.com/projects/esp-idf/en/v5.1/esp32/hw-reference/esp32/get-started-devkitc.html)（`J2`／`J3`のpin）、[公式回路図](https://dl.espressif.com/dl/schematics/esp32_devkitc_v4-sch.pdf)（2017-12-06） | USB Micro-B 5 V入力、board上のregulatorで3.3 V。回路図では`VBUS → D3 BAT760-7 → EXT_5V → U2 → VDD33 → J2 pin1`、`U2`の入出力とも22 µF。回路図にヒューズ・ポリスイッチは無く（`LESD5D5.0CT1G`×3はESD保護で、過電流保護ではない）、現物にも見当たらない。**現物の`U2`は回路図の`AMS1117-3.3`ではない。**刻印`LD1117AG`／`33AQVCUV`（2026-08-13）で、UMWの`LD1117-3.3`（SOT-223。[datasheet](https://www.umw-ic.com/static/pdf/a5e0c99cefdefaf03cfa7777b369e45b.pdf) Mar.2025、2026-08-15取得）である。定格・保護・未確認の点は[HW-TBD-023](tbd-register.md#hw-tbd-023)と[power-budget.md](power-budget.md#段階b-2の測定)、Micro USB／`5V` pin／`3V3` pinの2つ以上から同時に給電すると、boardまたは電源が破損しうる（公式guide。給電の規則は[power-budget.md](power-budget.md#esp32の給電経路)） | TBD（現物測定予定） | Flash予約pinの露出に、GPIO割当のとき注意する |
| SBC-01 | 高水準controller | Raspberry Pi Zero W（ヘッダなし版。ピンヘッダを別途ハンダ付け） | Selected | `V1.1`（基板裏面silk`Raspberry Pi Zero W V1.1 © Raspberry Pi 2017`）。購入履歴の品名は`RPI-ZERO-W` | [製品ページ](https://www.raspberrypi.com/products/raspberry-pi-zero-w/)、[公式documentation](https://www.raspberrypi.com/documentation/computers/raspberry-pi.html)（`Power supply`） | 5 V入力（micro USB）。connectorと電流予算はTBD。公式の要求5.1 Vと`M-12001`の5 Vの差の可否は、この行では判断しない（[HW-TBD-007](tbd-register.md#hw-tbd-007)／[009](tbd-register.md)） | TBD | 低電圧の検出が無いことは[power-budget.md](power-budget.md#pi-zero-wには低電圧検出が無い)が持つ |
| SD-01 | Piのbootとstorage | Samsung EVO Plus microSDHC 32GB | Selected | 本体のprint`SAMSUNG EVO Plus 32 microSDHC U1`（2026-08-10確認。識別は現物printを正とする） | 現行lineupに該当なし。Samsungの[data sheet](https://download.semiconductor.samsung.com/resources/data-sheet/2023_samsung_data_sheet_microsd_card_evo_plus_rev.1.0.pdf)（2023年版 Rev 1.0）は64GB以上のmicroSDXCだけを対象とし、現物の根拠に使わない | SBCから供給 | TBD | 使用前の健全性checkの判定は`Partial`（[sd-health-check.md](sd-health-check.md)） |

## Display、入力、sensor

moduleの電気的な値、pin、jumperは[sensor-datasheet-notes.md](sensor-datasheet-notes.md)、給電の規則は[power-budget.md](power-budget.md#電源rail構成案)が持つ。

| Ref | 機能 | 部品／module | 状態 | 正確なIC／module | Interface | Address／mode | 電源／logic | 公式文書 | 残作業 |
|---|---|---|---|---|---|---|---|---|---|
| DISP-01 | LCDの顔 | MSP2807（2.8インチSPI TFT、タッチパネル付） | Selected | ILI9341、240×320。現物silk`2.8 TFT SPI 240X320 V1.2`、パネル`HSD028309 A2`（2026-08-13確認） | 4-wire SPI | TBD | VCC 3.3–5 V、logic IOは3.3 V TTL。5 V給電時の出力levelがメーカー資料で不明なため、3.3 V給電とする。board上の3.3 V LDO（`U1`）は、刻印`662K`／`UMW S4T`からUMWの`XC6206P332MR`（SOT-23。[datasheet](https://www.umw-ic.com/static/pdf/e442437afc9daa185da86486e2bfe8c5.pdf) Mar.2025、2026-08-15取得）である | [秋月](https://akizukidenshi.com/catalog/g/g116265/)（[datasheet](https://akizukidenshi.com/goodsaffix/msp2807.pdf)）、[LCD Wiki](http://www.lcdwiki.com/2.8inch_SPI_Module_ILI9341_SKU:MSP2807) | backlight回路と、moduleが耐えられる電流の上限（メーカー未公開。[HW-TBD-024](tbd-register.md#hw-tbd-024)） |
| TOUCH-01 | 撫で操作／選択入力 | MSP2807のタッチパネル部（DISP-01と同一module） | Selected | `XPT2046`。根拠は裏面`U2`（TSSOP-16）の刻印だけである（`XPT`ロゴ、`XPT2046`、ロット`ABDEAB`。2026-08-13。メーカーdatasheetに型番の記載は無い） | 4-wire SPI（LCDと共有、CSは別） | TBD | DISP-01と同じ | 同上 | 撫で動作は連続touch座標(x,y)の変化として検出する想定 |
| ACCEL-01 | 軽打／持ち上げ／姿勢 | ADXL345モジュール（秋月 M-06724） | Selected | Analog Devices ADXL345。IC刻印`345B`／`#727`／`750B`／`PHIL`（2026-08-13）。boardにregulatorは無い | I2C（ユーザー承認、2026-09-24。[#472](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/472)の本文の`範囲`節） | TBD（現物のjumper／pin設定の確認が要る） | 3.3 V給電（[HW-TBD-004](tbd-register.md#hw-tbd-004)）。**5 V railへ直結しない** | [製品ページ](https://www.analog.com/en/products/adxl345.html)、[Data Sheet](https://www.analog.com/media/en/technical-documentation/data-sheets/adxl345.pdf)（Rev. G、2022年5月。2026-08-12取得） | headerからICまでの経路は未確認（`HW-TBD-004`） |
| ENV-01 | 温度／湿度／気圧 | BME280使用温湿度・気圧センサモジュールキット（秋月 K-09421） | Selected | Bosch BME280（AE-BME280） | I2C（承認はACCEL-01と同じ） | `SDO`は`GND`へ配線する。`J3`ははんだ付け済み（ユーザーの申告で、実測ではない）、`J1`／`J2`は付けない | 3.3 V給電。**5 Vへ直結しない** | [Bosch Data Sheet](https://www.bosch-sensortec.com/media/boschsensortec/downloads/datasheets/bst-bme280-ds002.pdf)（`BST-BME280-DS001-24`、Revision 1.24、2024年2月）、[秋月](https://akizukidenshi.com/catalog/g/g109421/)、[AE-BME280製品説明書](https://akizukidenshi.com/goodsaffix/AE-BME280_manu_v1.1.pdf)（v1.1、2015-06-02） | — |
| LED-COMM-01 | Pi–ESP32通信状態の外部表示 | 白色発光ダイオード×1（手持ち5本） | Selected | OptoSupply `OSPW5111B-QR`。包装の表示（ユーザー提供の写真、2026-10-01）：`Part NO.: OSPW5111B-QR`、`Lot NO.: JEC10003`、`Color: white`、`QTY: 5pcs` | [回路案](led-514-demo.md) | 該当なし | Vf 2.8–4.0 V（typ 3.4 V、20 mA・25 ℃）、DC順方向電流の絶対最大定格30 mA | [datasheet](https://akizukidenshi.com/goodsaffix/OSPW5111B-QR.pdf) Rev A.0（メーカー作成、販売店掲載）、[秋月](https://akizukidenshi.com/catalog/g/g101170/) | 袋の`Vf: 2.9-3.6 V`は測定条件が不明で、設計の保証値にしない。未了の項目は回路案が持つ（[HW-TBD-037](tbd-register.md#hw-tbd-037)） |
| LED-REACT-01 | 猫の反応の外部演出 | 赤色発光ダイオード×1（手持ち約20本） | Selected | OptoSupply `OSHR5161A-QR`。ユーザーの申告（`K-03249`のセット由来）と[セット写真](https://cba.sakura.ne.jp/imagekit3/kit686i1.jpg)の袋の型番による。個々のロット照合は着手条件にしない | [回路案](led-514-demo.md) | 該当なし | Vf 1.8–2.6 V（typ 2.1 V、20 mA・25 ℃）、DC順方向電流の絶対最大定格50 mA。LED電流の実機測定は未実施 | [datasheet](https://akizukidenshi.com/goodsaffix/OSHR5161A-QR.pdf) | 袋の`Vf: 1.8-2.0V`でなく、datasheetの広い範囲を使う。未了の項目は同上 |
| COLOR-01 | 環境色 | カラーセンサモジュール S11059-02DT（秋月 K-08316） | Deferred | Hamamatsu S11059-02DT | I2C | TBD | TBD | [Hamamatsu公式](https://www.hamamatsu.com/us/en/product/type/S11059-02DT/index.html) | 初期MVPでは選定しない |

部品候補は、正確な現物識別と公式文書の確認後に追加する。

## 駆動系と電源

経路の上限、部品の判定に使う値、配線の条件は[power-budget.md](power-budget.md)が持つ。

| Ref | 機能 | 部品／module | 状態 | 正確なmodel | 定格電圧 | Peak／stall電流 | 公式文書 | 残作業 |
|---|---|---|---|---|---|---|---|---|
| SERVO-01 | 首振り | TowerPro Micro servo 9g SG90 | Selected | TowerPro SG90。現物ラベル`TOWER PRO Micro servo 9g SG90`。袋の印字は`TH270`だけで、識別にも`HW-TBD-035`の根拠にも使わない | 4.8–6 V。Digital側ページのQ&A欄の`admin`（メーカー側）の回答（2021-11-07）にのみ由来する。仕様表の記載は`Operating voltage: 4.8v`だけである | peak／stall電流は未確定（実測が要る。[HW-TBD-010／011](tbd-register.md)）。同じ回答の動作電流は0.5–2 A（負荷依存。`The operation current for our SG90 is about 0.5A - 2A.`）で、peak／stallの実測ではない。Analog側のページにreviewは無く、品が未確定なので、variantに依存しない値として扱わない | 製品ページの仕様表だけ：[SG90 Digital](https://towerpro.com.tw/product/sg90-7/)、[SG90 Analog](https://towerpro.com.tw/product/sg90-analog/)。公式のdatasheet PDFは無い（[Download](https://towerpro.com.tw/download/)と製品ページに無い。2026-08-24確認）。第三者掲載の[Soldered_101246.pdf](https://www.mouser.com/catalog/specsheets/Soldered_101246.pdf)は、TowerPro発行と確認できず、取得もできずsha256を記録できないため、一次資料にしない | `Digital`か`Analog`かは未確定（[HW-TBD-026](tbd-register.md#hw-tbd-026)）。機械的可動域は[servo-safety-limits.md](servo-safety-limits.md)の`#18の校正（案）`に従い実測が必要 |
| PSU-SERVO-01 | サーボ電源（Pi・ESP32と共通の入力から分けたservo rail） | ACアダプター（秋月 M-12001）。PSU-PI-01と同一 | Selected | cableの印字（2026-09-09撮影）：`E520447`／`AWM STYLE 2464`／`20AWG`／`80℃`／`300V`／`VW-1`／`CU AWM I A`／`FTI`／`Xiamen Seebest-B...`（末尾は未確認）。どれも定格の主張には使わない（`HW-TBD-022`）。分岐後の部品は[plan.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/universal-board/plan.md)の`J6`・`C1`・`C2`・`R20` | 5 V／3 A（M-12001の出力） | TBD | [秋月](https://akizukidenshi.com/catalog/g/g112001/) | Servo直近のbulk capacitor（候補は電解470 μF／16 V、秋月 g108426、ルビコンWXA）の容量は実測待ち。logic railへの影響の評価も要る |
| PSU-INGRESS-01 | ACアダプターのplugをbreadboardへ引き込む物理変換 | Micro-Bメスreceptacleの変換基板 | Not used（2026-09-09、案Bにより5 V ingressの経路から外れた。PM確認済み） | 秋月 通販110972 `AE-MRUSB-DIP`（電源専用、`定格電圧：30V`／`定格電流(1ピン)：1.5A`）。2026-08-25に発注する品として確定した。2026-09-03の着荷時は未組立のキット（基板・ピンヘッダ・receptacle）だった。現物は手元に残る | 5 V | — | [秋月](https://akizukidenshi.com/catalog/g/g110972/)（2026-08-25取得） | 案Bが覆った場合の代替経路として再検討しうる |
| CABLE-PI-PWR-01 | `PROTO-02`の分岐点の端子台からPiの`PWR IN`への給電（段階Cから） | Micro-Bオスcable | Selected（許容電流は非公開のまま） | 秋月 通販109314 `USB CABLE A-MICROB(2A L0.5m)`（¥150）。導体の許容電流もAWGも公開が無い。公開値は`長さ：500mm`と`電線外径：3.8mm`だけで、`2A`が何の定格かの説明も無い。資料に無い許容電流は求めない（[経路部品と定格](power-budget.md#経路部品と定格)）。印字は`AWM E337974 2725 VW-1 80℃ 30V 28AWG/1P 22AWG/2C [判読できない記号] AWM I A 80℃ 30V FT1 DePuK`。USB-Aオスplugを切り落とし、VBUSとGNDの2本を`WIRE-PWR-01`の端子台へねじ止めする。Pi側のplugは加工しない（極性がコネクタで固定される） | 5 V | Pi branchの分だけ。上界は[負荷表](power-budget.md#負荷表)のPi Zero Wのstress時350 mA | [秋月](https://akizukidenshi.com/catalog/g/g109314/)（2026-08-25取得） | **安全要件5項目の「短絡」の対象で、公開値の有無で免除されない。**故障のときの値は部品ごとの限界と比べず、`PROT-OC-01`と`通電前の配線確認手順`で扱う（[値の決め方](../governance/hardware-safety-policy.md#値の決め方)）。自作用の候補[107666](https://akizukidenshi.com/catalog/g/g107666/)（Useconn `MOUSB-5BM103AS`、30 V／1 A）に替えると、上限が0.8 Aへ下がり、定常の合計の見積もり840 mAを下回る（最小値が分岐も含むかは決めていない） |
| PSU-PI-A-01 | 段階AのPiの給電 | USB ACアダプター（USB-A） | Not used（2026-10-11に`PSU-PI-A-02`へ差し替えた。[記録][446-out]。`EXP-020`が参照するため行は残す） | ELECOM `NY-PW012-0001000`（手持ち）。labelはユーザーの書き写し（2026-10-02）：入力「100V～240V 50/60Hz MAX0.2A」、出力「5.0V=1.0A」 | 5.0 V（label）。公式の要求5.1 Vを満たすかは未判断 | 1.0 A（label）。公式がZero Wに推奨する1.2 Aを下回る | メーカーの資料は確かめていない | この組み合わせでPiが動いた観察は[EXP-020][exp-020] |
| CABLE-PI-A-01 | `PSU-PI-A-01`からPiの`PWR IN`への給電 | USB-A→Micro-Bのcable（手持ち） | Not used（2026-10-11に`PSU-PI-A-02`のcable一体の線へ差し替えた。[記録][446-out]。`EXP-020`が参照するため行は残す） | `TBD`（印字は無い） | `TBD` | `TBD` | `TBD` | 許容電流とAWGは不明で、短絡安全の対象経路に含まれる（`HW-TBD-022`）。`EXP-009`の「表記なし」と同じ現物かは同定していない。この品を使うための#247の決定への[例外](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-6098371129)は、2026-10-12に[終了した](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-6126183055) |
| PSU-PI-A-02 | 段階Aと段階B-1（検証の構成）のPiの給電（[段階表](power-budget.md#5-v-ingress物理的な引き込み経路)） | AC100-240V入力のACアダプター（cable一体） | Selected（段階Aの給電は[ユーザーの決定](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-5952463629)。112001への差し替えの決定は記録を確認できない。段階B-1は段階表に従う） | ユーザーは`112001`と呼ぶ。labelはユーザーの[書き写し](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-6104039603)（2026-10-11）：入力「AC100-240V 41-55VA 50/60Hz」、出力「DC5V 3.0A」。別に`20AWG`の印字がある。型番は書かれていない。**M-12001と同じ品かは[ユーザーの申告](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-6104068278)で、表記だけでは決めない** | 5 V（label）。公式の要求5.1 Vを満たすかは未判断 | 3.0 A（label） | メーカーの資料は確かめていない | **極性と出力電圧を実測していない。**事前測定を行わない決定は[ユーザーが行った](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-6105175775)。`EXP-012`の極性判定は別の個体のもので、当てはめない。plugの形も確かめていない。**cable一体の線は短絡安全の対象経路に含まれ、許容電流は未確認である**（`20AWG`は定格の主張に使わない。`HW-TBD-022`）。Piが動いた観察は[EXP-023][exp-023]（約6分）と`EXP-024`（uptime 22時間47分。負荷をかけた長時間の運転は試していない） |
| CABLE-PI-LINK-01 | Pi–ESP32間のUSB serial link | USB OTG cableまたはMicro-B ⇔ Micro-B OTG変換（PiのUSB OTG port ⇔ ESP32のMicro USB） | Not used（2026-09-28に、Pi linkがGPIOのUARTへ変わった。[#446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)、[gpio-assignment.md](gpio-assignment.md)の`Pi–ESP32間のtransport`節） | 手持ちのUSBケーブル（2026-08-22、所有者の申告）：OTG 1本とA-microB 4本は表示が無い。A-microBの1 mは`28AWG`の印字があり、この行の役でなく、ESP32とPCの間のflashingに今も使う | — | — | — | **本体表記の無いUSBケーブルは使わない**（[#247](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/247#issuecomment-5863026168)のユーザーの決定。機序は測定していない）。[EXP-009][exp-009]の「表記なし」がどの現物かは同定していない |
| PROTO-01 | 試作用配線 | ブレッドボード（秋月 EIC-3901、6穴版）、ミニブレッドボードBB-601×2、クリップ付コード45 cm×10本、細いピンヘッダ20P×5 | Selected | 手持ち品（現物写真・購入履歴で確認） | 回路に従う | 許容電流をメーカー資料で確認できないため、gate対象の大電流経路には使わない。信号線と、ESP32の`3V3` pinから取る小電流branchに限る（[power-budget.md](power-budget.md#大電流経路にbreadboard接点とジャンパー線を使わない)） | TBD | — |
| PROTO-02 | スルーホール部品の実装先 | 片面ガラス・ユニバーサル基板 Cタイプ（72×47.5 mm） | Selected | 秋月 通販100517（¥120）。FR-4、板厚1.6 mm、ランドピッチ2.54 mm、穴径1 mm、取付穴径3.2 mm、片面、はんだメッキ仕上げ。2枚（1枚は予備）。基板シルク`PICO 94V-0`、`2546`（メーカーは特定していない） | 回路に従う | ランドとはんだ接続に電流定格は無く、この基板の節点に定格は無い。基板上のパターンで大電流を流さず、節点は`WIRE-PWR-01`の線材のはんだ接続で作る。端子台`114217`の6 Aと線材の許容電流は、基板側の根拠ではない | [秋月](https://akizukidenshi.com/catalog/g/g100517/)（2026-08-25取得） | **配置、導通、絶縁の確認が済むまで、この基板上の分岐点を定格の付いた部材として扱わない**（`HW-TBD-022`）。配置は[plan.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/universal-board/plan.md)に従ってはんだ付けし、付けた後に現物と照合する（[#405](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/405)）。筐体への固定は[#34](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/34) |
| PROTO-03 | 試作用の汎用部品（用途は未割り当て） | 秋月 K-03249『武蔵野電波のブレッドボーダーズ　誰でも作れる！　遊べる電子工作』スターターパーツセット（手持ち。ユーザーの申告、2026-10-01） | Candidate | 内訳は[販売元の部品表PDF][k-03249-pdf]（2012-02-16保存の版、2026-10-01取得。sha256 `3abe143c481383e79580d84fc5d774ffa21e75ba103f616b5b6dc06fe58f6a2a`）。現物と照合していない | 全部品で`TBD`（部品表に載っていない）。用途を割り当てるときに[値の決め方](../governance/hardware-safety-policy.md#値の決め方)で確かめる | ブレッドボードとジャンパーワイヤは`PROTO-01`と同じ制限 | — | 現物は未確認 |
| PROT-OC-01 | 5 V ingressの過電流保護 | PTC（ポリマーPTC、自己復帰型）。方式と保持電流1.35 Aは品が替わっても変わらない。品番は候補である | Selected | Bourns `MF-R135`（秋月 通販113013、¥40、スルーホール、8.9×3×18.9 mm）。刻印は`R135`、`5334S`、Bournsのロゴ | `Vmax` 30 V（直流） | `Ihold` 1.35 A／`Itrip` 2.70 A（23 ℃）、`Imax` 40 A。ingressの上限と温度による値は[過電流保護](power-budget.md#過電流保護段階cのgate)が持つ。品を替えるときは、温度による上限を当て直す | [MF-R Series datasheet](https://akizukidenshi.com/goodsaffix/mfr.pdf)（sha256 `7d980de97abdadc53465454d48a39c6926f1287a2fcfca77d0520a7512245fe4`）、[秋月](https://akizukidenshi.com/catalog/g/gP-13013/)。2026-08-26取得 | 未実装 |
| PROT-RP-01 | 5 V ingressの逆極性保護 | P-channel MOSFET | Selected | 東芝 `2SJ334`（秋月 通販102846、¥110、`SC-67`／`2-10R1B`、2.54 mmピッチ、3端子）。`VDSS` −60 V／`VGSS` ±20 V／`ID`(DC) −30 A／`Vth` −0.8〜−2.0 V（`VDS`=−10 V、`ID`=−1 mA）／`RDS(on)` 最大60 mΩ（`VGS`=−4 V、`ID`=−15 A）、最大38 mΩ（`VGS`=−10 V）／`Rth(ch-a)` 62.5 ℃/W。刻印は`J334`、ロット`5Z`で、datasheetの`現品表示`図と一致する | 5 V | 経路を直列に通る | [2SJ334 datasheet](https://akizukidenshi.com/goodsaffix/2sj334.pdf)（2006-11-14。sha256 `c01da93643cb1cb11075d9137897655c556989de647c38368d5c487274d5da46`、2026-08-25取得）、[秋月](https://akizukidenshi.com/catalog/g/g102846/) | 段階Cの配線承認のgate。未実装。向き、Gateの抵抗、言えないこと（完全な遮断など）は[実装方法](power-budget.md#実装方法を決定した2026-09-03)が持つ。下流の手配線区間の逆接は守れない（[HW-TBD-030](tbd-register.md#hw-tbd-030)） |
| WIRE-PWR-01 | 大電流経路の線材・接続部材 | 公称許容電流が公開されている線材と端子台 | Selected | 線材：秋月 通販111641「耐熱電子ワイヤー 1m×10色 導体外径0.75mm(AWG22相当)」（住友電気工業、`イラックスA`、0.3054 mm²＝0.3 sq、より線12本／0.18 mm、仕上がり外径1.55 mm、max. 90 ℃、スズメッキ軟銅）。端子台：秋月 通販114217（Cixi Wanjie Electronic `WJEK254-2.54-02P-140-00A`、2.54 mm 2P、`定格電流：6A`／`定格電圧：150V`、AWG18〜26、ねじ止め、−40〜105 ℃）×6個（使う所は[plan.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/universal-board/plan.md)の`J5`〜`J8`）。2026-09-03着荷。成型品に定格の印字は無く、定格は秋月商品ページの公表値による | 5 V | 線材の許容電流は[経路部品と定格](power-budget.md#経路部品と定格)が持つ。端子台の6 Aは経路の最小ではない | [秋月 111641](https://akizukidenshi.com/catalog/g/g111641/)、[許容電流計算式](https://akizukidenshi.com/goodsaffix/PC-CALCULATION-FORMULA.pdf)（住友電工 2014.02、sha256 `31f3293f0c0c84c527eee9f1f5b4800fb5aa759706ccb5d6ec85be4ce1326dc8`）、[秋月 114217](https://akizukidenshi.com/catalog/g/g114217/)。2026-08-25取得 | 定格が公開されている品だけを使う。分岐の節点は`PROTO-02`のはんだ接続で作る。手配線区間の接続部材は極性が固定される形であること（`HW-TBD-030`）。追跡は`HW-TBD-022` |
| RES-LED-01 | 白・赤LEDの電流制限 | 330 Ωの抵抗×2本（各LEDへ1本ずつ直列） | Selected | FAITHFUL LINK INDUSTRIAL CORP. `CF25J330RB`（秋月 125331）。`CF`／`1/4W = 25`／`J = ± 5%`／`B = Bulk`。330 Ωの`330R`表記は表に例が無く、`2.3K = 2K3`と同じ書き方からの読み。`CF25J330RB`以外の抵抗は使わない | RCWV＝√(0.25 W×330 Ω)≈9.1 V（計算。datasheetの式）。`Max. Working Voltage` 250 Vは、この抵抗値の定格ではない | [回路案](led-514-demo.md)が持つ | [CF series datasheet](https://akizukidenshi.com/goodsaffix/cf.pdf)（メーカー作成、秋月掲載。版と日付の記載は無い。sha256 `0035f42051d04cd054a880826d6d53d4e6c606c44309c9b925262c0b61258f55`、2026-10-03取得）、[秋月](https://akizukidenshi.com/catalog/g/g125331/) | 選定の承認と、テスターで値を実測しない判断は[回路案](led-514-demo.md#判断の出所)が持つ |
| RES-PULL-01 | GPIOの外部pull-up／pull-down | 抵抗一式 | Selected | 10 kΩ（秋月 125103）と4.7 kΩ（秋月 125472）、各1袋100本入。2026-08-08着荷。現物の表示・値の確認はしていない | 3.3 V | 信号線のみ | TBD | 値、本数、実装の記録、残る確認は[gpio-assignment.md](gpio-assignment.md#起動時状態を確定させる外部pull)が持つ。**`SERVO-PWM`のpull-downは必須である。**pullのほかに、UARTの信号線の直列（4.7 kΩ×2）と`PROT-RP-01`のGate（10 kΩ×1、`R18`）にも使う |
| MEAS-01 | 電流波形測定（Oscilloscope代替） | セメント抵抗5 W 0.1 Ω（shunt）と、分圧用カーボン抵抗10 kΩ×4 | Required | shunt：秋月 g117836 `SQP5WJ0R1B`（¥30）×5本。分圧用：秋月 125103 `RD25S 10K`、1袋100本入。どちらも入手済み（2026-08-08着荷） | — | shuntはservo rail全電流を通す。0.1 Ω×(2 A)²＝0.4 Wで、5 W定格の内。電流定格の逆算は約7 A相当 | [秋月 117836](https://akizukidenshi.com/catalog/g/g117836/)、[秋月 125103](https://akizukidenshi.com/catalog/g/g125103/) | 挿入位置は[GND topology](power-budget.md#gnd-topology測定前に必ず確定させる)、ADC pinと分圧比は[gpio-assignment.md](gpio-assignment.md) |
| MEAS-02 | 電源過渡の独立した記録係 | Arduino Uno R3（手持ち） | Candidate | silk`BOARD MODEL UNO R3`。`ATMEGA328P-PU`（DIP-28、socket実装、ロット`1344`）、`MEGA16U2`（QFN、ロット`1336`）。2026-08-16に刻印で確認 | PCのUSBから給電（`VUSBMax` 5.5 V）。DeskCat側のrailから給電しない | — | [UNO R3 User Manual](https://docs.arduino.cc/resources/datasheets/A000066-datasheet.pdf)、[schematic](https://docs.arduino.cc/resources/schematics/A000066-schematics.pdf)（`UNO-TH_Rev3e`）、[ATmega328P Data Sheet](https://ww1.microchip.com/downloads/en/DeviceDoc/ATmega48A-PA-88A-PA-168A-PA-328-P-DS-DS40002061B.pdf) `DS40002061B`（sha256 `b9b9d83cda56a95d999ea8d54fe5a540748ae9020e5e7ae19b913d384ba9320e`、2026-08-16取得） | 独立給電だけでは「独立した観測」は成立しない（[測定計画](power-budget.md#測定計画)）。未解決の項目とclose条件は[HW-TBD-034](tbd-register.md#hw-tbd-034)が持つ |
| MEAS-03 | 電圧・電流の実測（デジタルテスター） | `DT830B`（手持ち） | Candidate | 未確認。本体表示は`DT830B`／`DIGITAL MULTIMETER`だけで、brand表記が無い | 本体表示は`VΩmA`端子`1000V⎓MAX`／`750V~MAX`、`COM`端子`500V⎓MAX`、取扱説明書は`600Vを越える電圧は計測しないで下さい`。**低い方の600 Vを上限とする。**DC電圧の最小単位は`200mV`=0.1 mV／`2000mV`=1 mV／`20V`=10 mV／`200V`=100 mV／`1000V`=1 V | `VΩmA`端子は`500mA⎓MAX FUSED`（`0.5A 250V`、長さ20 mm・直径5 mm）。**`10A`端子は`10A⎓MAX MAX 10SEC EACH 15MIN UNFUSED`**（本体表示）。取扱説明書は`10A端子では保護ヒューズは働きません`、200 mA以上10 A以下は`10A`端子で`15秒以内`とする。DC電流の最小単位は`200µA`=0.1 µA／`2000µA`=1 µA／`20mA`=0.01 mA／`200mA`=0.1 mA／`10A`=10 mA | 『ミニデジタルテスター 取扱説明書』（付属、発行: ウィキャン株式会社）。range別の確度、基準温度、入力インピーダンスは載っていない（2026-08-21確認） | **確度は得られない。**最小単位は不確かさの下限で、確度ではない。電流端子を使わないことと、読みを合否に使わないことは[power-budget.md](power-budget.md#dt830bを電流測定に使うときの制約2026-08-21)が持つ。**`200 Ω`レンジ・ダイオード・電流測定は、既知の値で再確認し、結果をこの行へ記録するまで使わない**（2026-08-22に電池の電圧低下を観測した。電池は交換済み〔ユーザーの申告、2026-10-01〕だが、再確認の記録は無い）。抵抗は`20k`／`200k`／`2000k`を既知の10 kΩで確認した。電池は`006P`／9 V |
| MEAS-04 | 測定時の周囲温度の記録 | SwitchBot 温湿度計（手持ち） | Candidate | 型番は未確認（要件の充足には要らない） | 電池駆動 | — | 未取得 | 要件（摂氏で読め、記録できること。確度は含まない）を満たすことを2026-08-21に確認した。小数第1位まで表示する |
| MEAS-05 | 電源過渡の外部観測の候補だった品 | `DSO Shell`（`QUIMAT`。手持ち） | Candidate | 未確認。筐体の表示は`DSO Shell`と`QUIMAT`だけで、型番・serial・製造元の表示は無い | 電源は`9V DC`（center positive、5.5×2.1 mm plug）。**入力の上限は`Max 50Vpk`（筐体表示）** | 約120 mA（manual）。手持ちのアダプター（`MODEL:0910`、`9V ⎓ 1A`、center positive）が合う | JYE Tech [`DSO150 Shell User Manual Rev. 07`](https://jyetech.com/wp-content/uploads/2019/01/dso150-shell-user-manual.pdf)（sha256 `599fb2b4926c234c26eb110cb76dedb436e0acbde4f9f25f562baf1592a713a2`）。**現物と同一機種である根拠は無く、数値は参考値である**（`1MSa/s`、`0 -- 200KHz`、`12 bits`、`1024 points`、`1M ohm/20pF`）。帯域・sample rate・入力範囲・記録長・入力インピーダンスを確定値として使わない | 記録係には使わない（[測定計画](power-budget.md#測定計画)）。入力はBNC 1系統、結合は`AC`／`DC`／`GND`の切替。垂直確度・帯域・時間軸・分圧比は実測しておらず、DeskCatのrailへ接続していない |

## ベンチ電源

製作物へ組み込む電源とは別の、試験用の機材である。

| Ref | 用途 | 品 | 状態 | 公式資料で確認したこと | 根拠／残作業 |
|---|---|---|---|---|---|
| PSU-BENCH-01 | 電圧・電流を設定するベンチ試験用電源 | Jesverty `SPS-3010V`（型番はユーザーの申告、2026-10-06） | Candidate | 付属の説明書（ユーザーの写真、2026-10-31）：出力0–30 V・0–10 A・300 W、入力`AC100V±5% 50/60Hz`、表示精度`0.5%+5digit`、分解能0.01 V・0.001 A、ヒューズ`T8A`、保護はOCPと過熱保護。[販売ページ](https://www.amazon.co.jp/dp/B0DDPVDWPZ)（2026-10-06取得）の0–32 Vとは異なる（販売者の記載で、メーカーの仕様書ではない）。メーカーの製品ページは未取得。ラベルはユーザーの読みで`3010V SPS`・`AC100V 50/60Hz`。説明書は、接地極の無いコンセントでは筐体を接地するよう求め（接地が無いと、稀に表面から軽い感電を感じる恐れがある）、接地線の付け先は記さない。付属の接地用の線は、プラグの付け根から出ている線だけである（ユーザーの申告） | [EXP-051][exp-051]で、接地なし・無負荷の5.00 V出力（`DT830B` 5.02 V）と、負荷ボードの前でのCC（0.100 A、3.80 V）を観察した。未確認：銘板の型番、OCP、OPN、過熱保護、ヒューズ、USB充電ポート、リップル、10 Aまでの出力、上の2点以外の確度。#18での経路・設定値・条件は[servo-safety-limits.md](servo-safety-limits.md#段1の前のservo-電源の経路の測れる区間の発熱の実測案)の案が持ち、使う回ごとに実行の承認が要る。ほかの回路へつなぐ経路・設定値・接続部材はTBD。初回使用は[Hardware Safety Policy](../governance/hardware-safety-policy.md#7-人間の監視が必要な操作)に従う |

**この品は、`PSU-PI-01`／`PSU-SERVO-01`を交換する決定ではない。**試験に使う場合は、[power-budget.md](power-budget.md)で経路・設定値・保護を決め、測定結果を記録する。

## 購入待ちリスト

**この文書は調達の状態を持たない。**買う物の一覧、在庫、発注の可否、発注と着荷の状態は、発注のIssueが持つ（例: [#205](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/205)）。発注のときは、openな発注Issueをすべて見る。この文書には、部品の識別、定格、出所、販売元の品番と単価、未選定であることだけを書く。

- 部品が必要と判明したら、その時点で部品表へ行を足す。
- 品の確定に実測が要るものは、実測できる状態になってから選び、発注Issueへ何を待っているかを書く。保護部品を先に入れても、この原則は免除されない（連続電流の上限は経路の最弱部品が決める）。

## 初期製作の明示的な対象外

| 部品 | 状態 | 理由 |
|---|---|---|
| Arduino Uno | Not used（controllerとして） | real-time controllerはESP32とする。測定機材としては`MEAS-02` |
| Raspberry Pi Pico | Not used | 同上 |
| Camera、Microphone | Not used | Projectのprivacyとscopeに関する決定 |
| Audio output | Not used | 静かなdesktop動作を維持する |
| LCDキャラクターディスプレイモジュール（HD44780系、手持ち） | Not used | 文字専用で、`DISP-01`の要件（顔の画像表示）を満たさない |

## 部品受け入れchecklist

GPIO割り当てと電源budgetを承認するためのgateである。`状態`列の`Selected`のgateではなく、`Selected`は受け入れ完了を意味しない。

**どの部品についても未完了である。**全部品でpeak電流が未実測で、`MEAS-01`・`RES-PULL-01`・bulk capacitorの受動部品は現物の値を確認していない。**部品ごとに完了するまで、GPIO割り当てと電源budgetを承認済みとして扱わない。**

- [ ] 現物に記載された正確な表示を読んだ
- [ ] Module boardの識別情報が明確である
- [ ] Revision／dateを含む公式データシートへリンクした
- [ ] Module回路図または検証済みpinoutへリンクした
- [ ] 供給電圧とlogic電圧が明確である
- [ ] 3.3 V railの許容電圧範囲を、周辺module3点とESP-WROOM-32D module自身の`VDD33`の積集合と、ESP32のlogic levelから確定した（給電経路に関わらず要る。[HW-TBD-025](tbd-register.md#hw-tbd-025)(a)）
- [ ] 周辺module3点それぞれについて、耐えられる電流の上限を持っている（[HW-TBD-025](tbd-register.md#hw-tbd-025)(b)、MSP2807は[HW-TBD-024](tbd-register.md#hw-tbd-024)）。得られないmoduleへB-2で給電しない
- [ ] B-2a（`3V3` pin給電）を採る場合、[B-2aの条件](power-budget.md#b-2a-3v3-pinから給電する経路)を満たした（regulatorの過電流・短絡の保護を確かめることを含む。`MCU-01`のみ）
- [ ] B-2b（外部3.3 V電源給電）を採る場合、[B-2bの条件](power-budget.md#b-2b-外部の33-v電源から給電する経路)を満たした（電流制限の動作と無負荷電圧を、moduleの接続前に確かめることを含む）
- [ ] 通常電流とpeak電流が明確、または測定予定がある
- [ ] Connector方向とpin 1が明確である
- [ ] Bus設定と起動sequenceが明確である
- [ ] 必要なpull-up、capacitor、level shiftingが明確である
- [ ] 入手性と代替リスクを記録した
- [ ] `gpio-assignment.md`と`power-budget.md`を更新した

## Revision履歴

[従来のRevision履歴](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/bfab51efa86da977e2a355c9345aea9dd6f5da66/docs/hardware/hardware-bom-history.md#revision履歴)を参照する。今後は手動連番を追加せず、GitのcommitとIssue／PRで版を識別する。

[446-out]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446#issuecomment-6109307768
[exp-009]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-009-案aの再現3回と停止時刻の記録
[exp-020]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-020-段階aのpiの給電を手持ちのadapterへ移しwi-fiの切断を切り分けpiのuartを設定した
[exp-023]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-023-piの給電を112001へ差し替えuartの通信を確かめた
[exp-051]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-051-ベンチ電源psu-bench-01を無負荷と負荷ボードで初めて使いccに入ることを確かめた
[k-03249-pdf]: https://web.archive.org/web/20120216184428/http://akizukidenshi.com/download/%83u%83%8C%83b%83h%83%7B%81%5B%83_%81%5B%83Y_%83X%83%5E%81%5B%83%5E%81%5B%83p%81%5B%83c%83Z%83b%83g.pdf
