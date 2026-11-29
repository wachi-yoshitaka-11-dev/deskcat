# 3D プリントの筐体（#829）

[コンセプト画像](../../pages/assets/deskcat-concept.jpg)に寄せた、頭と胴の 3D モデルである。
OpenSCAD で書き、印刷用の STL をそこから作る。部品の配置と線の通り道は、
[enclosure-and-neck.md](../../docs/hardware/enclosure-and-neck.md) の「物理的な完成形」に従う。

| file | 中身 |
|---|---|
| [`params.scad`](params.scad) | **寸法の正本。**値ごとに出所（資料、正本、計算、一般値、選択）か `TBD` を書く |
| [`lib.scad`](lib.scad) | 胴と頭で使う形の部品。寸法の値は持たない |
| [`body.scad`](body.scad) | 胴の殻、後ろの壁、ふた |
| [`head.scad`](head.scad) | 頭の殻、背のふた |
| [`assembly.scad`](assembly.scad) | 頭と胴を首の高さで組んだ形。隙間・傾き・線の離れを `ECHO` に出し、`assert` で確かめる。印刷しない |
| `*.stl` | 印刷用の STL（5つ）。**`.scad` から作った生成物で、手で直さない**。置き場所は、ソースと同じ directory に並べる形にした |

## `TBD` の扱い

資料にも測定にも無い値は、`params.scad` で `undef` にしてある。値を思い出して入れない
（[AGENTS.md](../../AGENTS.md) の「推測禁止」）。`TBD` が1つでも残っていると、
印刷用の出力は `assert` で止まる。

形だけを見るときは `-D ALLOW_TBD=true` を渡す。そのとき、`TBD` に依る形（穴、ボス、
ホーンの受け、線の切り欠き）は描かず、代わりの数字も使わない。描かなかった値の名前は
`ECHO` に出る。**この設定で出した STL は印刷しない。**

## 出力

この directory で実行する。部品は `PART` で選ぶ。

```bash
openscad -D 'PART="shell"' -o body-shell.stl body.scad
openscad -D 'PART="rear"'  -o body-rear.stl  body.scad
openscad -D 'PART="lid"'   -o body-lid.stl   body.scad
openscad -D 'PART="shell"' -o head-shell.stl head.scad
openscad -D 'PART="back"'  -o head-back.stl  head.scad
```

印刷できる大きさは、Bambu Lab A1 mini の 180 × 180 × 180 mm とした（slicer の設定値。
公式の仕様の数字は [#829](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/829) で確かめる）。

## 安全

頭と胴の隙間（`params.scad` の `neck_gap()`）は、首を振ったときに頭が胴や線に当たるかに効く。
当たったままサーボに出力を出し続けると過熱する（持続的拘束。
[Hardware Safety Policy](../../docs/governance/hardware-safety-policy.md) の安全要件の5項目）。
隙間は、寸法表からの計算値（耳の面から軸の先まで 13.3）から、ホーンの受けの深さを引いた下限で設計した。
**計算値＋余裕であり、測っていない。**モデルでの確かめは [`assembly.scad`](assembly.scad) が行う。
**その結果はモデルの値で、現物で確かめた値ではない。**安全の担保は、印刷した筐体にサーボに通電せずに
当てて、当たる位置を確かめることに置く（#829 の受け入れ条件）。#18 の試験はその後に行う。

頭が胴や線に当たるかは、首の隙間だけでなく、頭の大きさ（`HEAD_W`、`HEAD_D`）と線の通り道
（`HEAD_CABLE_X`、`HEAD_CABLE_SLOT`、`CABLE_SLIT_W`）でも決まる（`assembly.scad` の確かめ）。
**首の隙間、頭の大きさ、線の切り欠きの値を変えたら、印刷した筐体にサーボに通電せずに当てて、
当たる位置を確かめ直す。**そのため、この directory は CONTRIBUTING の「慎重に扱う path」に入れてある。

## 作業リストの3で見る項目

`assembly.scad` の値は、モデルの寸法から出した値で、現物で確かめた値ではない。
印刷した筐体に、サーボに通電せずに当てて、次の順に見る。

1. 頭の底と、サーボの本体の上面の隙間（モデルでは 2.3。いちばん狭い）。あわせて、耳を留めたねじの頭が頭の底に触れないか
2. サーボの軸が、胴の真ん中からどれだけ外れたか（モデルは、軸のずれを 0 とみなして本体を真ん中に置いた。
   外れた量で、作業リストの4でふたの切り抜きと下穴を動かす）
3. 一般値＋余裕で決めた値（`params.scad` の `[一般値＋余裕]` の行）。下穴、線の穴と切り込み、ホーンの受けの溝の幅、
   ESP32 と Pi の上の線の余裕。モデルでは、Pi の固いもの（基板とヘッダー）が、B1 の右の ESP32 の USB の空きの
   上に掛かる（高さは、ESP32 の測った高さの上 16.5 に対し、Pi の下の端 20）。USB の線のプラグの高さは測っていないので、
   プラグと線が Pi の下を通るかを見る。Pi のヘッダーの先の線と ESP32 の上の線の余裕も、B1 の右の端の上で重なる。
   ふたの切り込みから下りる頭の線の束も、Pi のヘッダーの先の線の余裕の上を通る
4. LCD の背の面で、M3×6 のなべ小ねじの頭が穴の周りの部品に触れないか（ねじが LCD と Pi の取付穴に通ることは、
   2026-11-29 に確かめた）。LCD と Pi（2.3×6 のなべタッピンねじ）のねじが、下穴に硬すぎず浅すぎずに入るか。Pi のねじの先が、柱の底
   （右の壁の面）に届いていないか。
   **留めるときは、基板を載せてからねじを手で回す。底に当たったように急に固くなったら止め、無理に締めない**
   （壁を割らないため）。最初から固いときは、下穴を手で広げる（`LCD_SCREW_HOLE_D`、`PI_SCREW_HOLE_D` の行）。
   入りきらなければ、作業リストの4で柱の高さか下穴を直す（`params.scad` の
   `LCD_SCREW_L`、`PI_SCREW_L`、`PI_STANDOFF_H` の行。`body.scad` の確かめは、今の値（ねじ 6、柱 6）では、
   基板の厚みを 0 とみなすと先がちょうど届く値で通している）
5. 首を振る範囲で、頭が胴や線に当たる位置（#829 の受け入れ条件）
