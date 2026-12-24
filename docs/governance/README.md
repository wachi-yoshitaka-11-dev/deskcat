# DeskCat Governance

> 適用範囲: リポジトリ全体

- [Hardware Safety Policy](hardware-safety-policy.md)：部品を壊さない・燃やさないための最低限の安全規則と、値の決め方
- [公開asset register](published-asset-register.md)：公開するbinary assetの出所と再配布許諾

AIエージェントへの指示は[AGENTS.md](../../AGENTS.md)、開発の規則は[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md)が持つ。

## 権限の優先順位

情報が矛盾する場合は、次の順序を使用する。

1. 現在のユーザー指示
2. 承認済みの安全制限、GPIO割り当て、プロトコル仕様、決定のIssue
3. メーカーのデータシート、ボード回路図、公式SDK文書
4. 再現可能な測定結果と実験記録
5. [DeskCat マイコン開発技術ガイド](../DeskCat_Microcontroller_Development_Guide.md)
6. Issue、Pull Request、コードコメント
7. 一般知識またはAIによる推論

「決定のIssue」は、[#909](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/909)を起票した2026-12-01以降に承認して completed で close した label `type:decision` のIssueを指し、close した時点の本文を読む。それより前に close したものは6に当たる。そこで決めたことを根拠にするときは、正本の文書にあるものを使い、無いものは決定のIssueとして起票し直す。

現在の指示であっても、電気的または機械的な安全制限を暗黙に上書きしない。指示が危険と思われる場合は、影響する操作を停止し、その根拠とリスクを提示する。

## Single Source of Truth

各情報の正本は一つだけとし、他の文書からはリンクする。

| 情報 | 正本 |
|---|---|
| アーキテクチャ判断 | 決定のIssue |
| 部品識別情報とデータシート根拠 | `docs/hardware/hardware-bom.md` |
| GPIO割り当て | `docs/hardware/gpio-assignment.md` |
| 電源構成と電流予算 | `docs/hardware/power-budget.md` |
| サーボ制限とfail-safe動作 | `docs/hardware/servo-safety-limits.md` |
| 安全要件の5項目 | [Hardware Safety Policy](hardware-safety-policy.md#安全要件の5項目) |
| ハードウェアTBDの状態と解決手順 | `docs/hardware/tbd-register.md` |
| ESP32–Pi間のwire protocol | `docs/protocol/esp32-pi-protocol.md` |
| 開発端末の役割 | `docs/toolchains/machine-profiles.md` |
| toolchain選定 | `docs/runbooks/`の開発端末のセットアップ2本 |
| 検証済みのコマンドと来歴 | `docs/toolchains/verified-commands.md` |
| 開発・運用手順 | `docs/runbooks/` |
| Pagesの公開方針 | [#914](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/914) |

**この表に足す用語は、3箇所以上の file で説明なしに使われ、かつ決定のIssueに紐づかないものに限る**
（決定単位の概念は、決定のIssueが持つ。
[#911](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/911)）。
