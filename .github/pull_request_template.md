## 結果

<!-- 達成する結果を先に書く。Issueを閉じないなら`Refs: #N`にする（CONTRIBUTINGの「関連Issueの書き方」）。 -->

Closes #

## 作業リストの項目

<!-- 埋める項目を書く（CONTRIBUTINGの「作業リストの決まり」）。Issueが不要なら「Issueなし：」と理由を書く（この節は消さない）。 -->

## 範囲

対象:

-

明示的な対象外:

-

## 変更

-

## 検証

| 確認 | 結果／証拠 |
|---|---|
| 実機test | 未実行／結果 |

ハードウェア構成と測定証拠:

## 安全とsecurity

- [ ] 秘密情報またはlocal資格情報を含まない
- [ ] ハードウェア定数に正式な根拠がある
- [ ] サーボと電源の安全制限を維持する
- [ ] 不正入力・最大長超過を有界に処理する
- [ ] `unsafe`を追加していない、または別のreviewをlinkした

## 自己レビュー

- [ ] [自己レビュー](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#自己レビュー)と[Pull Requestのレビュー](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#pull-requestのレビュー)に従い、build・test・lintの出力を「検証」に示した
- [ ] `/code-review`（effortを指定し、`--max-findings all`を付けた）で差分をレビューした
- [ ] `/security-review`を走らせた
- [ ] [慎重に扱う path](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#慎重に扱う-path)に触れる場合は、CodeRabbitに`full review`で依頼した（触れないなら「触れない」と書く）

使ったレビューとeffort:

レビューの範囲（次の2行の印の間に、backtickで囲んだ40桁のSHAの`A..B`をすべて書く。印は消さない）:

<!-- review-ranges -->

<!-- /review-ranges -->

Pre-existingの追跡Issue:

## 指摘の重さ

<!-- レビュー役のすべての指摘を1件1行で書く。無ければ「指摘なし」と書く（CONTRIBUTINGの「指摘の重さと扱い」）。 -->

## Review thread

**merge直前に確認して更新する。**作成時は空欄でよい。

- [ ] CodeRabbitに依頼した場合、checkの**説明文**が`Review completed`であることを確かめた（`pass`でもreviewが走っていないことがある。[GitHubが強制しないもの](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#githubが強制しないもの)）
- [ ] 未解決のreview threadは[Merge前の確認](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#merge前の確認)に従った
- [ ] 承認が要る変更では、SHAを書いた承認のコメントがある。[慎重に扱う path](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#慎重に扱う-path)に触れる変更では、そのコメントの全体が`承認 <mergeするheadの40桁のSHA>`の1行だけで、承認の記録は、この本文か別のコメントに書いた

## 消した規則

<!-- 消した規則ごとに、移した先かやめた理由を書く。無ければ「無し」と書く。 -->

| 消した規則 | 扱い | 移した先／やめた理由 |
|---|---|---|

## Riskと残作業

TBD:

別環境または人間による確認:

既知の制限:
