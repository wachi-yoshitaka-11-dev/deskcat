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
  body-shell.stl、body-legs.stl、body-peg-test.stl: 出力に成功。ERROR と WARNING なし。
  assembly.scad: assert がすべて通った（check_leg_pegs を含む）。
  STL の閉じ方: 頂点の座標の一致（丸めない）で辺を数え、body-shell、body-legs、body-peg-test のどれも
    各辺に面が2つだけ付く。
  面積 0 の三角形: 頂点の座標を倍精度で読み、2辺の外積がちょうど 0 になる三角形を数えた。
    body-shell.stl は 11372 のうち3つ（STL の 1696 行、12959 行、13001 行から始まる面。頂点が一直線に並ぶ）。
    body-legs.stl（6632）と body-peg-test.stl（2968）は 0。
    body-shell.stl の3つは OpenSCAD の出力のままで、直していない（STL は手で直さない）。
  面積がほぼ 0 の三角形: body-peg-test.stl の 9613 行から始まる面は、面積が約 1.7e-6 mm² で、
    底の面の別の三角形に重なる。これも出力のままで、直していない。
  組んだ形の照合: 新しい body-shell と body-legs の体積の和と、元の body-shell（develop 34987468）の体積の差は、
    止まり穴と突起の体積の差の計算値と合う（外から見える形は変えていない）。
  -D LEG_PEG_D=5.2（効かせる突起を上限まで太くした値）で PART="legs" を出し、出力に成功した。
    -D LEG_PEG_D=5.3 では、上限（LEG_PEG_HOLE_D + LEG_PEG_MAX_OVER）の assert で止まった。
  body-rear、body-lid、head-shell、head-back は、この変更で .scad の形が変わらないので出し直していない。

Known differences from documented profile:
  別の版の OpenSCAD、別の端末は確かめていない。画面での表示はしていない。

Conclusion: Partial（STL の出力と assert は成功。slicer への読み込み、印刷、脚のはめ合いは未実施）
Next action: 印刷と、脚の突起の合いの確かめは人が行う（#829 の作業リストの3）。
```
