# Version Record: #829 筐体の脚を別の部品にした STL の出力（container）

> 判定: `Partial`。STL の出力とモデルの `assert` は通った。印刷と現物への当て合わせはしていない。

[Version Record Template](../version-record-template.md)に沿い、この作業の実行環境と範囲を記録する。
Rust・ESP32・Raspberry Pi の項目は、この作業で使っていないため省く。
端末と OpenSCAD の版は [2026-11-29 の記録](2026-11-29-openscad-enclosure-container.md) と同じ profile である。

```text
Record ID: VR-2026-12-05-OPENSCAD-ENCLOSURE-LEGS-CONTAINER
Date: 2026-12-05
Machine profile: CAD（候補）
Operator role: AI agent
Repository commit: この記録を最後に直した commit（fix-829-separate-legs の branch の最後の head。
  40桁は Pull Request の本文に書く。base は develop 34987468）
Working tree clean: no（直しを commit する前の作業ツリーで実行し、同じ内容を commit した。
  下の結果は、その最後の head の .scad から出したもの）

OS name / version: Ubuntu 24.04.5 LTS（/etc/os-release）
CPU architecture / userspace: x86_64（uname -m）
Container / VM / native: container（Docker。/.dockerenv がある）

OpenSCAD: 2021.01（openscad --version）

Commands run / Actual result:
  hardware/enclosure/ で、verified-commands.md の「筐体の 3D モデル（OpenSCAD）」のうち、
  body-shell・body-legs・body-peg-test の出力と assembly.scad の行を実行した。
  脚の留め方を、抜け止めの爪（腕2枚と爪。殻は床を貫く穴と座ぐり）に直した後の .scad で実行した。
  body-shell.stl、body-legs.stl、body-peg-test.stl: 出力に成功。ERROR と WARNING なし。
  assembly.scad: assert がすべて通った（check_leg_pegs を含む）。
  STL の閉じ方: 頂点の座標の一致（丸めない）で辺を数え、body-shell、body-legs、body-peg-test のどれも
    各辺に面が2つだけ付く。
  面積 0 の三角形: 頂点の座標を倍精度で読み、2辺の外積がちょうど 0 になる三角形を数えた。
    body-shell.stl は 10012 のうち3つ（頂点が一直線に並ぶ）。body-legs.stl（6220）と body-peg-test.stl（2524）は 0。
    body-shell.stl の3つは OpenSCAD の出力のままで、直していない（STL は手で直さない）。
  形の照合（体積は STL から数えた）:
    body-shell は、爪の前の形（head 356d40fa）より 45.3 mm³ 大きい。止まり穴4つ（約 32.2 ずつ）を埋め、
      貫く穴と座ぐり（約 10.1 ずつ）と口の面取りを開けた計算値（約 45）と合う。
    body-legs は 92.77 cm³ で、爪の前より 346 mm³ 小さい。逃げの溝を彫り、丸い突起を腕2枚と爪に替えた
      粗い計算値（約 352。爪の斜面と重ねの 0.01 は見ていない）と、約 2 % の幅で合う。
    脚を刷る向きでの高さ: 脚の上の面 14.0、爪の掛かる面 15.5、斜面の始まり 15.58、爪の先 16.1、逃げの溝の底 5.5。
  -D で値を変え、assert が止めることを確かめた: LEG_CLIP_H=1.0（爪の先が床の上の面より出る）、
    LEG_CLIP_DELTA=1.4（腕の間の隙間が足りない）、LEG_CLIP_L=4（腕のひずみ 2.8 % が目安 2 % を超える）、
    LEG_PEG_HIND_T=1/3（左の後ろ足の座ぐりが USB の線の受けの柱に近い）。
  body-rear、body-lid、head-shell、head-back は、この変更で .scad の形が変わらないので出し直していない。

Known differences from documented profile:
  別の版の OpenSCAD、別の端末は確かめていない。画面での表示はしていない。

Conclusion: Partial（STL の出力と assert は成功。slicer への読み込み、印刷、脚のはめ合いは未実施）
Next action: 印刷と、脚の爪の合いの確かめ（試し刷りの3つ）は人が行う（#829 の作業リストの3）。
```
