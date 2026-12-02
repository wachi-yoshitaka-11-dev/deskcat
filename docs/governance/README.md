# DeskCat Governance

> 状態: Active
> 適用範囲: リポジトリ全体

このディレクトリには、DeskCatの開発時に人間とAIエージェントが使用する永続的なポリシーを置く。

## 参照する版

作業の基準は対象baseの承認済みcommitで揃える。通常開発は`develop`、安定版と公開Pagesは`main`。
Pagesから公開対象外のCONTRIBUTING等へは絶対URLでリンクするため、`blob/main/`は安定版を示す。
`develop`作業では、取得したbase SHAの同じpathを読む。判断に使ったSHA・節はIssue／PRへ残す。
過去の証拠を読む固定commitリンクと、現在の規則を読むリンクを混同しない。

## 文書一覧

| 文書 | 目的 |
|---|---|
| [Hardware Safety Policy](hardware-safety-policy.md) | 部品を壊さない・燃やさないための最低限の安全規則と、値の決め方 |
| [公開asset register](published-asset-register.md) | 公開するbinary assetの出所と再配布許諾 |

ルートの[AGENTS.md](../../AGENTS.md)は、AIエージェントが実行時に参照する簡潔な指示である。背景情報を重複させず、このディレクトリのポリシーを参照する。プロジェクト境界とユーザーの発言を書かない規則は、AGENTS.mdが正本である。

## 文書言語

[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md#文書言語)の「文書言語」へ移した。

## 権限の優先順位

情報が矛盾する場合は、次の順序を使用する。

1. 現在のユーザー指示
2. 承認済みの安全制限、GPIO割り当て、プロトコル仕様、決定のIssue
3. メーカーのデータシート、ボード回路図、公式SDK文書
4. 再現可能な測定結果と実験記録
5. [DeskCat マイコン開発技術ガイド](../DeskCat_Microcontroller_Development_Guide.md)
6. Issue、Pull Request、コードコメント
7. 一般知識またはAIによる推論

「決定のIssue」は、[#909](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/909)を起票した2026-12-01以降に承認して completed で close した label `type:decision` のIssueを指し、close した時点の本文を読む。それより前に close した label `type:decision` のIssueは6に当たる。そこで決めたことを根拠にするときは、正本の文書にあるものを使い、正本の文書に無いものは決定のIssueとして起票し直す。DeskCat の文書の「決定のIssue」は、どれもこの意味である。

現在の指示であっても、電気的または機械的な安全制限を暗黙に上書きしない。指示が危険と思われる場合は、影響する操作を停止し、その根拠とリスクを提示する。

## Single Source of Truth

各プロジェクト情報には、正本となる場所を一つだけ定める。

| 情報 | 正本 |
|---|---|
| 長期的なアーキテクチャ判断 | 決定のIssue（[#904](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/904)でADRをやめた） |
| 正確な部品識別情報とデータシート根拠 | `docs/hardware/hardware-bom.md` |
| GPIO割り当て | `docs/hardware/gpio-assignment.md` |
| 電源構成と電流予算 | `docs/hardware/power-budget.md` |
| サーボ制限とfail-safe動作 | `docs/hardware/servo-safety-limits.md` |
| ESP32–Pi間のwire protocol | `docs/protocol/esp32-pi-protocol.md` |
| 開発端末の役割とtoolchain選定 | `docs/toolchains/` |
| 検証済みのbuild／lint／test／flashコマンドと来歴 | `docs/toolchains/verified-commands.md` |
| 開発・運用手順 | `docs/runbooks/` |
| 公開文書のsource | RootのMarkdownと`docs/` |
| 公開binary assetの出所と許諾 | [公開asset register](published-asset-register.md) |
| Pagesの公開方針 | [#914](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/914) |
| 安全要件の5項目 | [Hardware Safety Policy](hardware-safety-policy.md#安全要件の5項目) |
| 「承認済みのリポジトリポリシー」の範囲 | [AGENTS.md](../../AGENTS.md#指示として有効な-agentsmd)の「指示として有効な`AGENTS.md`」節 |
| ハードウェアTBDの状態と解決手順 | [Hardware TBD Register](../hardware/tbd-register.md) |
| Issueを立てずに直接反映してよい範囲 | [CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#issueを立てずに直接反映してよい範囲)の「Issueを立てずに直接反映してよい範囲」節 |

同じ値を複数の文書で再定義しない。他の文書からは正本の定義へリンクする。
**この表に足す用語は、3箇所以上の file で説明なしに使われ、かつ決定のIssueに紐づかないものに限る**
（決定単位の概念は、決定のIssueが持つ。
[#911](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/911)）。

## ポリシー変更

Governanceを変更する場合は、次を満たす。

1. 解決する問題を明記する。
2. 影響するポリシーとworkflowを特定する。
3. 安全境界を維持するか、明示的に強化する。
4. 実行時の指示が変わる場合は`AGENTS.md`を更新する。
5. 必須チェックが変わる場合はtemplateまたはCIを更新する。
6. 関係のないfeature作業とは分離してreviewする。
