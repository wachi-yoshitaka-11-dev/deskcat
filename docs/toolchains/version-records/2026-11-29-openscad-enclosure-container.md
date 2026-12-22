# Version Record: #829 筐体の 3D モデルの STL の出力（container）

> 判定: `Partial`。STL の出力と `assert` は成功。未実施：画面での表示、slicer への読み込み、印刷、現物への当て合わせ。

要点だけを持つ。全文は [消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/toolchains/version-records/2026-11-29-openscad-enclosure-container.md) にある。

```text
Date: 2026-11-29
Machine profile: CAD（候補）
Repository commit: ce8e767e の上の差分（Working tree clean: no）
OS: Ubuntu 24.04.5 LTS、x86_64 / 64 bit、container（Docker）
OpenSCAD: 2021.01（package 2021.01-6build4）
結果: verified-commands.md の「筐体の 3D モデル（OpenSCAD）」の6行を実行し、STL の5つの出力に成功、
  assembly.scad の assert がすべて通った。ECHO の値は現物で確かめていない。
  PNG の出力（--imgsize）は 0 byte の file になった。画面（X）が無いためと見ているが、確かめていない。
確かめていない: 別の版の OpenSCAD、別の端末
```
