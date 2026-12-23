---
name: deskcat-preflight
description: DeskCatの作業で、着手前・push前・merge前・merge後に機械で確かめられることを実行し、作業セッションへの依頼文の型を持つ。規則そのものはCONTRIBUTINGが正本であり、このskillは規則を持たない。
---

# DeskCat preflight

規則は[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md)とAGENTS.mdが持つ。ここへ書き写さない。

## 着手前

```bash
git fetch origin && git rev-parse --short origin/develop
git rev-list --count HEAD..origin/develop
python3 scripts/issue_checklist.py <番号>
```

2つ目が0でなければ、基点が古いので先に揃える（hookが止めるのはbranchを作るときだけで、既にあるbranchの遅れは止めない）。

### 作業セッションへの依頼文

`<>`を埋め、要らない行は消す。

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

`git status`が汚れていたら`git restore pages/assets-manifest.json`。

## merge前

```bash
gh pr checks <番号>
gh api graphql -f query='query { repository(owner:"wachi-yoshitaka-11-dev", name:"deskcat") {
  pullRequest(number:<番号>) { reviewThreads(first:100) { totalCount nodes { isResolved } } } } }' \
  --jq '.data.repository.pullRequest.reviewThreads | if .totalCount > (.nodes|length) then "INCOMPLETE" else ([.nodes[]|select(.isResolved==false)]|length) end'
```

2つ目は未解決のreview threadの数である。読み方と条件は、CONTRIBUTINGの「Merge前の確認」から「Merge方式」までに従う。承認が要るかは「Pull Requestのレビュー」が持つ。

## merge後

```bash
python3 scripts/merge_cleanup.py -h
```

Issueをcloseしたら、boardの`Target date`をJSTのclose実績日へ設定する。
