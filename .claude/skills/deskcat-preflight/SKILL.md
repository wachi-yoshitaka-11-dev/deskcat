---
name: deskcat-preflight
description: DeskCatの作業で、着手前・push前・merge前・merge後に機械で確かめられることを実行し、作業セッションへの依頼文の型を持つ。規則そのものはCONTRIBUTINGが正本であり、このskillは規則を持たない。作業指示書へ定型を書き写す代わりに使う。
---

# DeskCat preflight

規則の正本は
[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md)と
[AGENTS.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/AGENTS.md)である。
**規則を足したくなったらそこへ足す。ここへ書き写さない。**

## 着手前

```bash
git fetch origin && git rev-parse --short origin/develop
git rev-list --count HEAD..origin/develop
```

**2つ目が0でなければ、その差分だけ基点が古い。**先に揃える。
`.claude/settings.json`のhookが`git checkout -b`を止めるが、**既にあるbranchでは止まらない。**

対象Issueの受け入れ条件を開く。**「担当分が終わった」はIssueの完了ではない。**

```bash
python3 scripts/issue_checklist.py <番号>
```

### 作業セッションへの依頼文

型は柵と空欄だけを置き、規則の字は写さずに[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md)とAGENTS.mdの節の名前で指す。`<>`を埋め、要らない行は消す。

```text
Issue #<番号> の作業リスト <項目>。
「作業の受け渡し」の欄：<基点・端末・判断の出所・触ってよい範囲と触らせない PR・完了の条件>
<縮める作業なら>「作業の受け渡し」の「縮める作業では」の行に従う。
commit の後は「自己レビュー」に従う。
3巡は AGENTS.md「レビュー役への指示」、push は「承認の区分」、承認の出所は「作業の受け渡し」、
Co-Authored-By は「Merge方式」に従う。milestone は「起票時に設定する項目」に従う。
```

## push前

```bash
python3 scripts/test_hooks.py
python3 scripts/test_link_validators.py && python3 scripts/test_pages_guards.py
python3 scripts/test_instruction_entrypoint.py
python3 scripts/validate_doc_links.py && python3 scripts/validate_instruction_entrypoint.py
python3 scripts/prepare_pages.py && git status --short
```

**`git status`が汚れていたら`git restore pages/assets-manifest.json`。**

Pull Requestを作る前のレビューの手順は
[CONTRIBUTINGの「自己レビュー」](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#自己レビュー)が持つ。

## merge前

```bash
gh pr checks <番号>
gh api graphql -f query='query { repository(owner:"wachi-yoshitaka-11-dev", name:"deskcat") {
  pullRequest(number:<番号>) { reviewThreads(first:100) { totalCount nodes { isResolved } } } } }' \
  --jq '.data.repository.pullRequest.reviewThreads | if .totalCount > (.nodes|length) then "INCOMPLETE" else ([.nodes[]|select(.isResolved==false)]|length) end'
```

**上の数をいつ0件と確かめるかは[Merge前の確認](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#merge前の確認)が持つ。**

checkの説明文の読み方は[GitHubが強制しないもの](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md#githubが強制しないもの)が持つ。

CodeRabbitへ投げる場合の時刻確認、投稿、再依頼の条件は
[手動で依頼する前に状態を確認する](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md#手動で依頼する前に状態を確認する)が持つ。

承認が要るかと、その残し方は[Pull Requestのレビュー](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#pull-requestのレビュー)が持つ。

[Merge方式](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#merge方式)に従う。
merge前の次は、承認とmergeのcommandを表示して止まる（打たない）。

```bash
python3 scripts/merge_cleanup.py <PR> <Issue> <項目> --out <scratchpad>
```

## merge後

表示したcommandを順に走らせ、途中で落ちたら残りを手で続ける。Issueをcloseしたら、boardの`Target date`をJSTのclose実績日へ設定する。
