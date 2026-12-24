# #34 筐体・実装基板・首機構の設計案

> 中の配置と線の通り道は[物理的な完成形](#物理的な完成形)が持つ。刷る部品の寸法は [hardware/enclosure/params.scad](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/enclosure/params.scad)、組む手順と今の現物は [hardware/enclosure/README.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/enclosure/README.md) である。方式の選定の記録は [#34](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/34#issuecomment-6172627887) にある。
> 現物適合は未了。製作、購入、通電、サーボ駆動の許可ではない。本番筐体の寸法は、[#405](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/405) のはんだ付けの前に確定する。

## 頭と胴の14線

[#34 の決定](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/34#issuecomment-5864974935)に従い、[MSP2807](https://akizukidenshi.com/goodsaffix/msp2807.pdf) の 14 pin をそれぞれ首に通し、touch 側の `T_CLK`／`T_DIN`／`T_DO` を胴側で LCD 側の `SCK`／`SDI`／`SDO` と対応付ける。対応表は接続の識別用であり、現物の向きと [GPIO 正本](gpio-assignment.md)との照合前に通電してよいという意味ではない。VCC と GND の電流上限と経路は [電源](power-budget.md)を参照する。

| LCD pin | 表記 | 胴側での接続先 |
|---:|---|---|
| 1 | VCC | LCD 電源経路 |
| 2 | GND | LCD GND 戻り |
| 3 | CS | LCD-CS |
| 4 | RESET | LCD-RST |
| 5 | DC/RS | LCD-DC |
| 6 | SDI | LCD-MOSI |
| 7 | SCK | LCD-SCLK |
| 8 | LED | LCD-BL |
| 9 | SDO | LCD-MISO |
| 10 | T_CLK | pin 7 と同じ信号 |
| 11 | T_CS | TOUCH-CS |
| 12 | T_DIN | pin 6 と同じ信号 |
| 13 | T_DO | pin 9 と同じ信号 |
| 14 | T_IRQ | TOUCH-IRQ |

線そのものの長さは 20cm の申告。組んだ形では、LCD の線は14本とも挿したままにし、抜いて挿し直さない（挿し間違えると電圧違いの pin へ入りうる）。

### 本番筐体の可動部ケーブルと未解決点

- 首の曲げ・ねじりを受ける区間、余長、最小曲げ半径、固定点間隔と被覆の保持方法は `TBD`。接続部に曲げ・引張荷重を受けさせない。手持ち品には反復屈曲の資料が無い（[#488 の決定](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/488#issuecomment-5868574686)）。
- VCC・GND の線の許容電流を含む適合は未確認（LCD の消費電流は `HW-TBD-024` が未解決）。給電する前に、[電源](power-budget.md)の該当 gate と、線材・接点・端末を含む経路の電流条件を満たす根拠を揃える。
- 実ケーブルの長さでの SPI の波形・表示・touch 通信は未確認。#24 の反復動作試験も別途必要である。

## 物理的な完成形

寸法の単位は mm。左右は、前から見たときの左右。胴の中の座標と、刷る部品の寸法は params.scad が持つ。

**頭：**外形は幅 109 × 高さ 100（底板を含む）、底板の奥行きは 60。ホーンは底板の下の面の中央。LCD は表示面を前に向ける。

**背面：**背面から USB・端子・配線へ触れる。後ろの壁は抜いて外せ、何も付けない（外すときに線や板が動かないようにするため）。

**胴（#829、版9）：**内側 128（幅）× 150（奥行き）× 80（高さ）。

2026-11-15 の所有者の承認は発泡スチロールの形のもので、[当時の版のこの節](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/59283d8a09606a87664814f334f9cc5a7ba4c280/docs/hardware/enclosure-and-neck.md#物理的な完成形2026-11-14実機側の-pm-が決めユーザーが承認した)にある。3D 印刷の胴の、この節の形と置き方の承認は次のとおりで、どれも所有者、2026-12-01、#829 の作業セッション C である。

- 版9 の外見の3点（胴を内側 128 × 150 × 80 の奥行きの長い形にする、頭を前寄りにする、横と床の穴を横長のスリットの区画にそろえる）と、香箱座りの脚の形、ENV-01 の真下の床の穴をやめて横の壁の下の段と脚の間の床の穴で代えること、横の上の穴の役目の入れ替え（右の前の2区画を溝に、左の前の2区画を貫通に。外見と面積は同じ）、電源の線の切り欠きを後ろの真ん中から右へ約 26 寄せること。
- LCD の線の出口を軸へ寄せること、ふたの切り込みの位置と、それを後ろへ寄せること、頭の底の溝の形。
- 中の配置の委任：#829 の筐体の中の配置のうち、機能と外見に効かないものを TL の判断で決めること。下の表の B1・B2・B3・Pi・電源の基板の置く所は、この範囲で TL が決めた（2026-12-01）。

| 物 | 置く所 | 留め方 |
|---|---|---|
| servo | ふたの上。軸を胴の幅の真ん中、前の壁の内側から 30 に置く（所有者が 2026-12-01 に承認） | [hardware/enclosure/README.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/enclosure/README.md) の「組んだ現物との違い」 |
| B1（EIC-3901。ESP32 を載せる） | 床の左前。長い辺を前後に置き、ESP32 の USB は後ろを向く。USB のプラグと曲げの空きを B1 の後ろに取る | 床の L 字の縁で位置を決める |
| B2（BB-601。LCD の14本を受ける） | 床の右前 | 同上 |
| B3（BB-601。`ENV-01`・`ACCEL-01`） | 床の真ん中の後ろ。`ENV-01` は板の左の縁の外へ出て、左の壁の下の吸う穴の横に来る（Pi の熱から離し、吸う穴の近くに置くため） | 同上。取り付けた後に揺れと叩くの検出の軸と設定（`deskcat_core::sensor::tap::shake::SHAKE` と、`TAP_AXES` などの叩く検出の設定）を取り直すまで、製品 build の揺れと叩くの検出は使えない |
| 端子台S（#18 の試験の間だけ） | `TBD`（#18 の段2の前に TL と決める） | 床の L 字の縁（大きさは現物に合わせる）。完成形の servo の枝の終端は power-budget.md のとおり電源の基板の上の端子台 |
| Pi Zero W | 右の後ろの床に、長い辺を前後にして寝かせる。ピンは上 | 床の柱にねじで留める |
| 電源の基板（`PROTO-02`） | 右の壁の内側の前寄りに、[plan.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/universal-board/plan.md) の図から 180 度回して立てる（列1が後ろ、行1が上） | 右の壁に刷った柱4本に、四隅の取付穴からねじで留める。ねじと、溝で支えないことは plan.md の A14 |

胴の中の物を留めるのに、テープは使わない。通気の穴の位置と空気の流れは params.scad の通気の節が持つ。

**線の通り道：**

- **LCD の14本：**頭の底の溝から、ふたの切り込みを通して B2 へ。溝は背の縁から、切り込みは右の縁から、線を挿したまま滑り込ませる。束は両端とも留める。留めないと、首を回したときに線が張りうる。溝・切り込み・留める所の位置は params.scad の「線の通り道と開口」と「頭」の節、留め方は hardware/enclosure/README.md が持つ。
- **線から決まる首の角度の上限：`TBD`**（モデルの値は ±78°。束の太さを測って数え直し、通電せず出力軸も回さずに、ホーンを軸に付けずに（付いていれば外して）、頭を首の軸の位置で回して確かめるまで確定しない）。±78° の余りは下限まで約 0.3 しかない。前提と数え方は params.scad の `NECK_CABLE_MAX`・`LCD_BUNDLE_DS`・`LCD_SLACK_MIN` と、assembly.scad の `lcd_slack_checks` が持つ。

  **この数は、servo の軸をモデルの軸の位置（`SERVO_AXIS`）とみなした値である。組んだ現物は出力軸を後ろ寄りに向けて留めていて、寄りの量は測っていないので、その分は含まない［未確かめ］**（`hardware/enclosure/README.md` の「組んだ現物との違い」）。

  この値は #18 の可動域の上限の候補ではない。可動域は、#18 が policy の「値の決め方」で確かめて決める（[Hardware Safety Policy](../governance/hardware-safety-policy.md#値の決め方)）。
- **servo の線：**電源の基板の servo の枝（#18 の試験の間は端子台S）と B1（信号）へ。ふたの切り込みを通るかは、線が servo の本体から出る高さで決まる。高さと線の長さは記録が無いので、測って決める（#829）。
- **ESP32 の USB：**USB の線は胴の中にしまい、外へ出さない。#405 で電源の基板（`J8` を持つ）ができるまでの出し方は、`hardware/enclosure/README.md` の「組んだ現物との違い」にある。**USB を PC などへつなぐときと、給電と書き込みのときは、[power-budget.md](power-budget.md) の`ESP32の給電経路`節の条件に従う**（同節の`案Bを採る条件`(c)：逆流の受け入れ試験に合格するまで、ESP32 に USB と `J8` の両方がつながった状態にしない。M-12001 から給電しているかによらない）。

**電源：**AC アダプター M-12001（5 V）の線は、後ろの壁の下の辺の右寄りの切り欠きから入れ、右の壁の電源の基板の端子台 J5 で受ける。流れと、ESP32・LCD・センサーの給電は [power-budget.md](power-budget.md) に従い、この節では決めない。ベンチ電源と PC は、#18 の試験の間だけの物で、完成形には付かない。

**決めていないこと（この節では決めない）：**LCD の VCC（[overview/wiring-table.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/overview/wiring-table.md) の T2）。servo の枝のコンデンサの値。端子台S の大きさ。全体の高さ（servo のふたより上の高さを測ってから出す）。B3 を取り付けた後の揺れと叩くの検出の軸と設定。`ENV-01` の通気（センサーの向きと壁の穴の位置）と、Pi の熱の影響。ふたの保持が首の振りに耐えるかと、胴に組んだ後の線の余長（胴を組んでから見る）。頭の質量。
