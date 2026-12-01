# Version Record: #862 回路図の注記と netlist の書き出し（container）

> 判定: `Partial`。`kicad-cli` での ERC・DRC・netlist の出力は通った。KiCad の GUI では開いていない。

[Version Record Template](../version-record-template.md)に沿い、この作業の実行環境と範囲を記録する。
Rust・ESP32・Raspberry Pi の項目は、この作業で使っていないため省く。

- 最終有効な検証日時: 2026-12-01

```text
Record ID: VR-2026-12-01-KICAD-NETLIST-CONTAINER
Date: 2026-12-01
Machine profile: Docs / Review に KiCad を追加（2026-11-15 の記録と同じ書き方。machine-profiles.md の Profile一覧に
  KiCad を扱う profile は無い）
Operator role: AI agent（KiCad の導入は人がホストから root で行った（docker exec -u root）。
  container の作業用の user は sudo を使えない。版の確かめは AI が行った）
  導入の承認: 承認者 wachi-yoshitaka-11-dev、2026-12-01、出所は PM のセッションの確認の画面（PM の中継）、
  範囲は AI の問い「KiCad を入れるため、ホストで md の6行を打ってもらえますか」
Repository commit: 8c95f41c（develop base）
Working tree clean: no（#862 の回路図の注記2つの差分で実行した）

OS name / version: Ubuntu 24.04.5 LTS
CPU architecture / userspace: x86_64 / 64 bit
Container / VM / native: container（Docker。/.dockerenv がある）

KiCad: 8.0.9（kicad-cli version）。package 8.0.9-0~ubuntu24.04.1（dpkg -s kicad）
KiCad source: KiCad project の公式 PPA ppa:kicad/kicad-8.0-releases。版を 8.0.9-0~ubuntu24.04.1 に固定した
  導入: apt-get install --no-install-recommends kicad=8.0.9-0~ubuntu24.04.1（symbol・footprint・3D の library package は入れていない）
  この導入は、この container の間だけ有効である。container を作り直すと KiCad は消える

Commands run / Actual result:
  回路図と project file を作業用の複製へ写し、複製に対して実行した（repository の file を KiCad に書き換えさせない）。
  注記を足す前の回路図（8c95f41c）で kicad-cli sch export netlist --format kicadxml を実行し、
    hardware/overview/generate.py の docstring の置き換え（<source> と library の <uri>）をした結果を、
    commit 済みの deskcat-netlist.xml と比べた: 違いは <date> の行だけ（<tool> の行も同じ）。
  注記を足した回路図で同じ書き出しと置き換えをし、deskcat-netlist.xml を置き換えた: 違いは <date> の行だけ。
  kicad-cli sch erc --format report --severity-all: 注記の前後とも Errors 0、Warnings 168
    （endpoint_off_grid 148、lib_symbol_issues 20。種類と件数は前後で同じ）。
  kicad-cli pcb drc --schematic-parity --severity-all（deskcat.kicad_pcb）: 注記の前後とも、違反 0、未接続 0、
    footprint の誤り 0。
  python3 -I hardware/overview/generate.py --check: OK（SCHEMATIC_SHA256 と NETLIST_SHA256 を新しい組に直した後）。

Expected result: 注記の前後で netlist の違いが <date> の行だけで、ERC と DRC の件数と種類が変わらない（注記は部品・配線・net を変えないため）
Generated artifact identity: hardware/overview/deskcat-netlist.xml の sha256 は、hardware/overview/generate.py の NETLIST_SHA256 と同じ
  （--check が照らす。値はそこが持ち、ここへ写さない）
Log or evidence path: この記録の本文（ERC・DRC の report は作業用の複製に出し、repository に置いていない）

Known differences from documented profile:
  machine-profiles.md に KiCad の扱いが無い。この記録は、この container でこの版の kicad-cli が
  この回路図を読めたことに限る。GUI での表示、別の版、別の端末は確かめていない。
  出力は file の出力（netlist、ERC、DRC）の根拠に限り、実機の根拠にはしない。

Conclusion: Partial（kicad-cli での ERC・DRC・netlist の出力は成功。GUI での表示は未実施）
Next action: 回路図を GUI で開いて注記の位置を確かめる場合は、KiCad 8 以上の GUI がある端末で行う。
```
