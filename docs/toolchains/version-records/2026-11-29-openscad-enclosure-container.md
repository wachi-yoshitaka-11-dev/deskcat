# Version Record: #829 筐体の 3D モデルの STL の出力（container）

> 判定: `Partial`。STL の出力とモデルの `assert` は通った。印刷と現物への当て合わせはしていない。

この file は要点だけを持つ。全文は [消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/toolchains/version-records/2026-11-29-openscad-enclosure-container.md) にある。

```text
Date: 2026-11-29
Machine profile: CAD（候補。machine-profiles.md の Profile一覧に、この記録と同じ変更で足した）
Repository commit: ce8e767e
Working tree clean: no（ce8e767e の上の差分で実行した）

OS name / version: Ubuntu 24.04.5 LTS
CPU architecture / userspace: x86_64 / 64 bit
Container / VM / native: container（Docker。/.dockerenv がある）

OpenSCAD: 2021.01（openscad --version）。package 2021.01-6build4（dpkg -s openscad）

Commands run / Actual result:
  verified-commands.md の「筐体の 3D モデル（OpenSCAD）」の6行を実行した。STL の5つの出力に成功し、
  assembly.scad の assert がすべて通った。ECHO の値は現物で確かめていない。
  PNG の出力（--imgsize）は 0 byte の file になった。画面（X）が無いためと見ているが、確かめていない。

Known differences from documented profile: 別の版の OpenSCAD、別の端末は確かめていない。
Conclusion: Partial（STL の出力と assert は成功。画面での表示、slicer への読み込み、印刷は未実施）
```
