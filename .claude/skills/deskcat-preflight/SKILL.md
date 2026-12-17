---
name: deskcat-preflight
description: DeskCatの作業で、着手前・push前・merge前・merge後に機械で確かめられることを実行する。規則そのものはCONTRIBUTINGが正本であり、このskillは実行だけを持つ。作業指示書へ定型を書き写す代わりに使う。
---

# DeskCat preflight

**このskillは規則を持たない。実行だけを持つ。**

規則の正本は
[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md)と
[AGENTS.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/AGENTS.md)である。
**ここへ規則を書き写さない。**書き写すと同じ規則が3箇所になり、片方だけを見た判断が起きる。
それは
[CONTRIBUTINGの「作業の受け渡し」](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#作業の受け渡し)が
指示書に禁じていることと同じである。

**このskillが要る理由は、指示書へ定型を書き写す運用をやめたためである。**
消えた分を人の記憶に置くと踏まれる。実行できるものは実行へ移す。

## 着手前

```bash
git fetch origin && git rev-parse --short origin/develop
git rev-list --count HEAD..origin/develop
```

**2つ目が0でなければ、その差分だけ基点が古い。**先に揃える。
`.claude/settings.json`のhookが`git checkout -b`を止めるが、**既にあるbranchでは止まらない。**

対象Issueの受け入れ条件を開く。**「担当分が終わった」はIssueの完了ではない。**

```bash
gh issue view <番号> --json body --jq .body | grep -n "^\s*- \[[ x]\]"
```

### 作業セッションへの依頼文

書くことは[作業の受け渡し](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#作業の受け渡し)、
レビューは[自己レビュー](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#自己レビュー)、
PRは[Pull request](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#pull-request)が持つ。
型は空欄と柵だけを置く。`<>`を埋め、要らない行は消さずに「なし」と書く。

```text
Issue #<番号> の作業リスト <項目>。受け入れ条件 <何番目>。
基点：<base branch> <40桁> <日時(UTC)>。端末：<profile>。判断の出所：<誰・いつ・範囲>
引き継ぎ：<成果と検証の記録の場所・未実行の確かめ・残件>
触ってよい file：<path>。触らせない PR：#<番号>
新しい主張を足さない。範囲はリンクで指す。自分の変更のうち目的の外のものは base へ戻す。
commit → fork で Skill code-review（args：<effort> --max-findings all <40桁>..<40桁>、範囲は1つ）。
巡ごとの範囲を、そのまま PR 本文の review-ranges に書く。
3巡で収まらなければ、次の巡の前に止めて直し方の見直しを出す。
push と PR は、所有者の承認を PM から知らされてから。Co-Authored-By を付けない。PR に milestone を付けない。
完了の条件：<…>。報告：head・巡の結果を PM へ SendMessage。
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

**checkの色ではなく説明文を読む。**`pass`でもreviewが走っていない状態がある。
どの表示がどれに当たるかは
[GitHubが強制しないもの](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md#githubが強制しないもの)が持つ。
**ここへ写さない。**

CodeRabbitへ投げる場合の時刻確認、投稿、再依頼の条件は
[手動で依頼する前に状態を確認する](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md#手動で依頼する前に状態を確認する)が持つ。

**承認が要るかと、その残し方は[Pull Requestのレビュー](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#pull-requestのレビュー)が持つ。**
CIが緑でも機械reviewが完走しても承認ではない。

## merge時

`--subject`と`--body-file`を明示する。**messageを渡さないとGitHubが合成したmessageになり、
検証の経緯がcommitに残らない。**`afc86cf`（#383）で実際に起きた。

## merge後

Issueをcloseしたら、boardの`Target date`をJSTのclose実績日へ設定する。

## このskillを長くしない

**長くした瞬間に、指示書の定型と同じ問題が起きる。**読む側が飛ばすようになり、
飛ばす習慣がその中の1行にも及ぶ。

**規則を足したくなったらCONTRIBUTINGへ足す。ここへ書き写さない。**
