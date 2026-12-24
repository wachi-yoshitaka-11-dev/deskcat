# Version Record: #862 回路図の注記と netlist の書き出し（container）

> 判定: `Partial`。`kicad-cli` での ERC・DRC・netlist の出力は通った。KiCad の GUI では開いていない。

この file は要点だけを持つ。全文は [消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/toolchains/version-records/2026-12-01-kicad-netlist-container.md) にある。

```text
Date: 2026-12-01
Machine profile: Docs / Review に KiCad を追加（KiCad を扱う profile は無い）
Repository commit: 8c95f41c（develop base）
Working tree clean: no（#862 の回路図の注記2つの差分で実行した）

OS name / version: Ubuntu 24.04.5 LTS
CPU architecture / userspace: x86_64 / 64 bit
Container / VM / native: container（Docker。/.dockerenv がある）

KiCad: 8.0.9（kicad-cli version）。package 8.0.9-0~ubuntu24.04.1（dpkg -s kicad）
KiCad source: KiCad project の公式 PPA ppa:kicad/kicad-8.0-releases。版を 8.0.9-0~ubuntu24.04.1 に固定した

Commands run / Actual result:
  注記の前後とも、回路図から書き出した netlist は、hardware/overview/generate.py の docstring の置き換え
    （<source> と library の <uri>）をした後は、commit 済みの deskcat-netlist.xml と <date> の行だけが違った。
  kicad-cli sch erc --format report --severity-all: 注記の前後とも Errors 0、Warnings 168
    （endpoint_off_grid 148、lib_symbol_issues 20）
  kicad-cli pcb drc --schematic-parity --severity-all（deskcat.kicad_pcb）: 注記の前後とも違反 0、未接続 0、footprint の誤り 0

Known differences from documented profile: GUI での表示、別の版、別の端末は確かめていない。
  出力は file の出力（netlist、ERC、DRC）の根拠に限り、実機の根拠にはしない。
Conclusion: Partial（kicad-cli での ERC・DRC・netlist の出力は成功。GUI での表示は未実施）
```
