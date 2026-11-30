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
| [AI Agent Policy](ai-agent-policy.md) | ハードウェアの値の根拠の優先順位、確度ラベル、推測してはならない値、外部指示と「承認済みのリポジトリポリシー」の範囲（ほかの節はAGENTS.mdとCONTRIBUTINGへ移した） |
| [Development Workflow](development-workflow.md) | Issueの着手条件、ハードウェアの統合順序、Servoの検証、ハードウェアの根拠の記録（ほかの節はCONTRIBUTINGとAGENTS.mdへ移した） |
| [Hardware Safety Policy](hardware-safety-policy.md) | 電気、機構、ベンチ試験に関する必須安全規則 |
| [公開asset register](published-asset-register.md) | 公開するbinary assetの出所と再配布許諾 |

ルートの[AGENTS.md](../../AGENTS.md)は、AIエージェントが実行時に参照する簡潔な指示である。背景情報を重複させず、このディレクトリのポリシーを参照する。プロジェクト境界とユーザーの発言を書かない規則は、AGENTS.mdが正本である。

## 文書言語

[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#文書言語)の「文書言語」へ移した。

## 権限の優先順位

情報が矛盾する場合は、次の順序を使用する。

1. 現在のユーザー指示
2. 承認済みの安全制限、GPIO割り当て、プロトコル仕様、ADR
3. メーカーのデータシート、ボード回路図、公式SDK文書
4. 再現可能な測定結果と実験記録
5. [DeskCat マイコン開発技術ガイド](../DeskCat_Microcontroller_Development_Guide.md)
6. Issue、Pull Request、コードコメント
7. 一般知識またはAIによる推論

**3が指すのは甲（メーカーの仕様書）である。**メーカー自身による仕様書以外の記述（公式siteのQ&A回答、現物同梱の説明書など。乙）は条件付きで根拠になるが、**3ではなく、4（再現可能な測定結果）より下に置く。****現物を測った値のほうが強い。**段の定義と条件は[Hardware Safety Policy](hardware-safety-policy.md#一次資料に当たるもの)が正本である（[ADR-0017](../decisions/0017-what-counts-as-a-primary-source.md)）。**この表は矛盾したときの優先順位であって、何を根拠として認めるかの定義ではない。ここへ再掲しない。**

現在の指示であっても、電気的または機械的な安全制限を暗黙に上書きしない。指示が危険と思われる場合は、影響する操作を停止し、その根拠とリスクを提示する。

## Single Source of Truth

[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#single-source-of-truth)の「Single Source of Truth」へ移した。

## ポリシー変更

Governanceを変更する場合は、次を満たす。

1. 解決する問題を明記する。
2. 影響するポリシーとworkflowを特定する。
3. 安全境界を維持するか、明示的に強化する。
4. 実行時の指示が変わる場合は`AGENTS.md`を更新する。
5. 必須チェックが変わる場合はtemplateまたはCIを更新する。
6. 関係のないfeature作業とは分離してreviewする。
