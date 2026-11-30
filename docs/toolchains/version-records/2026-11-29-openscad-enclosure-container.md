# Version Record: #829 筐体の 3D モデルの STL の出力（container）

> 判定: `Partial`。STL の出力とモデルの `assert` は通った。印刷と現物への当て合わせはしていない。

[Version Record Template](../version-record-template.md)に沿い、この作業の実行環境と範囲を記録する。
Rust・ESP32・Raspberry Pi の項目は、この作業で使っていないため省く。

```text
Record ID: VR-2026-11-29-OPENSCAD-ENCLOSURE-CONTAINER
Date: 2026-11-29
Machine profile: CAD（候補。machine-profiles.md の Profile一覧に、この記録と同じ変更で足した）
Operator role: AI agent（OpenSCAD の導入は人が行った。container の作業用の user は sudo を使えない）
Repository commit: ce8e767e（feature/829-printed-enclosure。最初の実行は 906042c3 の develop の上）
Working tree clean: no（ce8e767e の上に、#829 のレビューの3回目の指摘の直しを足した差分で実行した。
  下の外形と結果は、この記録を足した commit の .scad から出したもの）

OS name / version: Ubuntu 24.04.5 LTS
CPU architecture / userspace: x86_64 / 64 bit
Container / VM / native: container（Docker。/.dockerenv がある）

OpenSCAD: 2021.01（openscad --version）。package 2021.01-6build4（dpkg -s openscad）
OpenSCAD source: Ubuntu 24.04 の標準 repository（apt）。container を作り直すと消える

Commands run / Actual result:
  hardware/enclosure/ で、verified-commands.md の「筐体の 3D モデル（OpenSCAD）」の6行を実行した。
  STL の5つ（body-shell、body-rear、body-lid、head-shell、head-back）: 出力に成功。ERROR と WARNING なし。
    外形（STL の頂点の最小と最大から）: body-shell 159.79 × 132.38 × 57.4、body-rear 134.8 × 6.4 × 57.4、
    body-lid 134.8 × 124.8 × 6.4、head-shell 109.0 × 57.6 × 100.0、head-back 109.0 × 6.4 × 80.0（mm）。
    どれも Bambu Lab A1 mini の 180 × 180 × 180（slicer の設定値）の内に収まる。
  assembly.scad: assert がすべて通った。ECHO の値は「モデルの値（現物で確かめていない）」で、
    #829 の Pull Request の本文に書く。
  TBD を残した状態（-D ALLOW_TBD=false、既定）で need() の assert が止まることを、作業中に確かめた
    （ESP32_H_ON_B1、HORN_TOP_ABOVE_EAR が TBD だった間）。
  ふたの STL を2回出して比べた: file のハッシュは一致しない。行を並べ替えると一致する（三角形の並び順だけが違う）。
  --imgsize による PNG の出力: 0 byte の file になった。画面（X）が無いためと見ているが、確かめていない。

Known differences from documented profile:
  CAD profile は、この記録と同じ変更で候補として足した。別の版の OpenSCAD、別の端末は確かめていない。
  形は STL の外形の寸法と assert で確かめ、画面での表示はしていない。

Conclusion: Partial（STL の出力と assert は成功。画面での表示、slicer への読み込み、印刷は未実施）
Next action: slicer（Bambu Studio）への読み込みと印刷は人が行う（#829 の作業リストの3）。
```
