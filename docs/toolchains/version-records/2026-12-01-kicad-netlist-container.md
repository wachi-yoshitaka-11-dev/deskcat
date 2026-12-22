# Version Record: #862 回路図の注記と netlist の書き出し（container）

> 判定: `Partial`。`kicad-cli` での ERC・DRC・netlist の出力は成功。未実施：KiCad の GUI での表示。

要点だけを持つ。全文は [消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/toolchains/version-records/2026-12-01-kicad-netlist-container.md) にある。

```text
Date: 2026-12-01
Machine profile: Docs / Review に KiCad を追加（KiCad を扱う profile は無い）
Repository commit: 8c95f41c（develop base）の上の、#862 の注記2つの差分（Working tree clean: no）
OS: Ubuntu 24.04.5 LTS、x86_64 / 64 bit、container（Docker）
KiCad: 8.0.9（package 8.0.9-0~ubuntu24.04.1 に固定。公式 PPA ppa:kicad/kicad-8.0-releases）
結果（注記の前後とも同じ）:
  netlist: hardware/overview/generate.py の docstring の置き換え（<source> と library の <uri>）をした後は、
    commit 済みの deskcat-netlist.xml と <date> の行だけが違った
  kicad-cli sch erc --format report --severity-all: Errors 0、Warnings 168
    （endpoint_off_grid 148、lib_symbol_issues 20）
  kicad-cli pcb drc --schematic-parity --severity-all（deskcat.kicad_pcb）: 違反 0、未接続 0、footprint の誤り 0
確かめていない: 別の版、別の端末。file の出力の根拠に限り、実機の根拠にはしない
```
