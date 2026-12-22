# Repository設定計画

この文書は今の設定だけを持つ。過去の設定、事故、照合の記録はGitの履歴にある。

## 確認済み

- Repository: `wachi-yoshitaka-11-dev/deskcat`
- 公開範囲: public
- Default branch: `main`
- Stable／Pages branch: `main`
- Integration branch: `develop`
- Branch strategy: [#909](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/909)

## 認証後の適用結果

- Issueは有効。Discussionsは、利用目的が生じるまで無効
- Private vulnerability reporting、Secret scanning、push protectionは有効
- labelは`.github/labels.yml`、milestone（M0–M7）のtitle／descriptionは`.github/MILESTONES.md`に同期する
- Repository description、homepage、topicsを設定済み
- `delete_branch_on_merge`は有効

## Branch protectionの値

| 項目 | `main` | `develop` | 理由 |
|---|---|---|---|
| `required_status_checks`のchecks（どれもapp_id 15368＝GitHub Actions） | `Ruff check`、`Check hardware and stress scripts`、`Format, lint, and build` | 左の3つと、`Verify review ranges reach the head`、`Verify wiring figure is updated with wiring records` | 下の「requiredのcheckの選び方」。app_idを指定し、ほかのappが同じ名前のcheckを出しても満たさないようにする |
| `required_status_checks`の`strict` | `false` | `false` | `true`にすると、`develop`が進むたびに開いているPull Requestへ取り込むことになり、merge-baseが動いて本文のレビューの範囲を取り直すことになる |
| `required_pull_request_reviews` | 有り | 有り | CONTRIBUTINGの「repositoryへの変更は必ずPull Requestを通す」をGitHub側で強制する |
| `required_approving_review_count` | `0` | `0` | 所有者は自分のPull RequestをGitHubでapproveできない。外部contribution受付時は`1`にする |
| `dismiss_stale_reviews`、`require_code_owner_reviews`、`require_last_push_approval` | `false` | `false` | — |
| `required_conversation_resolution` | `true` | `true` | 未解決threadがあると`mergeStateStatus`が`BLOCKED`になる（base `develop`の[PR #88](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/88)で確かめた）。導入の契機は[PR #40](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/40)で未解決thread 1件を残したmergeが起きたことである |
| `allow_force_pushes`、`allow_deletions` | `false` | `false` | force pushと削除を禁止する（`develop`の削除はRulesetでも禁止） |
| `enforce_admins` | `false` | `true` | 下の「`enforce_admins`」 |

`enforce_admins`:

- `develop`：所有者とAIは同じaccountで動き、`false`だと上の設定がそのaccountを止めない。**管理者の直接pushが実際に拒まれることは、まだ試していない**
- `main`：**有効化しない。**2026-08-22にrepository所有者が不要と判断した決定であり、driftではないので、照合で未解決として再度上げない。**そのため管理者はforce pushと削除の禁止に拘束されず、`main`でこの2つを止めているのはGovernanceの規約とユーザー承認である**

requiredのcheckの選び方:

- 存在しないstatus checkを必須にしない。
- pathで絞らないcheckだけを選ぶ。Pages（`Build and validate`）とHost（`Format, lint, and test`）はpathで絞っており、pathに触れないPull Requestではcheckが作られず、Pendingのままmergeを止めるので、requiredにしていない。
- Firmware（`Format, lint, and build`）は、Pull Requestでは`paths`で絞らずに常に起動し、firmwareのbuildに効く変更が無ければ中のstepを飛ばしてsuccessで終わる。飛ばしてsuccessになったcheckがrequiredを満たすことは、base `develop`の[#965](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/965)で確かめた。base `main`では、[#1089](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/1089)で、飛ばしたcheckがrequiredのpassと表示されることを確かめた。
- `main`では、base `main`のPull Request（昇格とDependabot security update）でも走る3つだけを選ぶ。`Verify review ranges reach the head`と`Verify wiring figure is updated with wiring records`はbase `develop`だけで走る。
- **PRのreopenでcheckが作られるかは未確認である。**

設定の前と後の値と戻す手順は、[#814](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/814)のコメントにある。

**`Review rate limited`はcheckが`pass`と表示されGitHubは止めない**ため、その確認は手作業として残している（[CONTRIBUTING](../CONTRIBUTING.md#githubが強制しないもの)）。

未了:

- [ ] 外部contributionにreviewを必須化
- [ ] signed commitとlinear historyを別途評価

### developの削除の禁止

```text
ruleset id: 20296953
name:       Protect develop from deletion
target:     branch
enforcement: active
conditions.ref_name.include: [refs/heads/develop]
rules:      [{type: deletion}]
bypass_actors: []（current_user_can_bypass: never。管理者も含めbypassできない）
```

昇格Pull Request（`develop`→`main`）では`develop`がheadになり、`delete_branch_on_merge`はheadが使い捨てのbranchかどうかを
区別せずに削除するため、このrulesetで`develop`の削除を禁止する。
`delete_branch_on_merge`を無効化すると、merge済みのfeature branchの自動削除が失われるため、ここでは選ばない。

## Actions権限

```text
sha_pinning_required:             true
dependabot_security_updates:      enabled
default_workflow_permissions:     read
can_approve_pull_request_reviews: false
approval_policy:                  all_external_contributors
GET .../vulnerability-alerts -> HTTP 204 No Content   # 有効（無効なら404）
```

- write権限はPagesのdeploy jobだけに付与する。Pull Requestのbuild jobにsecretとwrite権限を渡さない。
- checkoutに`persist-credentials: false`を指定する（理由は[`pages.yml`](workflows/pages.yml)の注記）。
- `approval_policy`：Pages workflowの`pull_request` jobは、PR側の`scripts/*.py`をrunner上で実行する。
  GitHub既定の`first_time_contributors`では、一度merge実績のあるcontributorのPRが承認なしで実行されるため、
  fork由来のworkflow実行に毎回人間の承認を必要とする。

SHA固定は改竄耐性を与えるが、更新機構がなければ修正版が届かない。
version updateとsecurity updateは役割が異なるため、両方を使用する。version updateの対象と値は[`dependabot.yml`](dependabot.yml)にある。

- version updateは`develop`へ、security updateはdefault branchの`main`へ来る。security updateを`main`へmergeした場合は、
  [CONTRIBUTING](../CONTRIBUTING.md#branches)の「Branches」のhotfix規則に従う。
- Dependabotの設定はdefault branchの`main`から読まれる。
- **`firmware/esp32`は、Dependabot Pull Requestを確認できておらず、GitHub側が設定を認識したかは未確認である。**
  custom toolchain（`rust-toolchain.toml`）と`build-std`を使うため、**Dependabotがlockfileを更新できずに失敗する可能性がある。**
  その場合はerrorの内容を本文書へ記録する。

### GitHub Actionsの供給元制限

**方針は「GitHub所有Action＋明示的に許可した`esp-rs/xtensa-toolchain`」である。**

```text
allowed_actions:      selected
github_owned_allowed: true
verified_allowed:     false
patterns_allowed:     ["esp-rs/xtensa-toolchain@*"]
```

`all`のままにすると、workflowを1行変えるだけで任意のサードパーティActionを導入できる。
`sha_pinning_required`は「固定された何か」であることを保証するだけで、供給元は制限しない。

Rust CIでサードパーティActionが必要になった場合は、`patterns_allowed`へ個別に追加し、採用理由と確認日を本文書へ記録する。

`esp-rs/xtensa-toolchain`の採用理由（2026-08-10、[#42](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/42)）：`firmware.yml`がXtensa Rust toolchainを導入するのに必要で、
GitHub所有のActionに同等品が無い。shellで`espup`を導入する案は、`espup`の仕様変更を追う負担がworkflow側へ移る。
`esp-rs/*`のようなnamespace全体の許可はしていない。
**版を上げるときは、上げ先のcommitをreviewしてからSHAを差し替える。**

## Pages／Wiki

- GitHub Pagesは有効
- 公開URL: `https://wachi-yoshitaka-11-dev.github.io/deskcat/`
- Build type: GitHub Actions workflow
- Source metadata: `main`／repository root
- HTTPS enforcement: 有効
- Pages APIの`custom_404` metadata: `false`

`github-pages` environment:

```text
can_admins_bypass: false
protection_rules:  branch_policy
許可branch:        main（1件。deployment-branch-policies）
```

`can_admins_bypass`が`true`のままだと、管理者は`branch_policy`の外からdeployできる。workflow側の`main`限定は
workflowを変更すれば外せるため、環境側の統制の代わりにならない。

公開対象は[`pages/README.md`](../pages/README.md#公開対象)、公開の手順は[GitHub Pages公開](../docs/runbooks/github-pages-publishing.md)が持つ。

Wiki: 無効（`has_wiki: false`。[#884](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/884)）。無効にしても中身は消えず、有効に戻せば戻る（[Disabling wikis](https://docs.github.com/en/communities/documenting-your-project-with-wikis/disabling-wikis)）。
有効に戻すときは、先にSettings → Features → Wikisの「Restrict editing to collaborators only」が有効かを画面で確かめる。この値はAPIで読めず、無効だと誰でもWikiを編集できる。

## Projects

- Repositoryは`repository.projectsV2`（GraphQL）で**Projects v2のboard 1件**にlinkされている
  - Owner: `wachi-yoshitaka-11-dev`（**user**単位。organizationではない）
  - Number: `5`、Title: `deskcat`、Visibility: Public
  - URL: `https://github.com/users/wachi-yoshitaka-11-dev/projects/5`
  - 使用中のfield: `Status`（single select）、`Milestone`、`Repository`、`Start date`、`Target date`（他にTitle／Assignees／Labels等のdefault field）

workflow（`user.projectV2(number:5).workflows`）:

| Workflow | 有効 |
|---|---|
| `Auto-add sub-issues to project` | true |
| `Auto-add to project` | true |
| `Auto-close issue` | true |
| `Item added to project` | true |
| `Item closed` | true |
| `Pull request linked to issue` | true |
| `Pull request merged` | true |

Issueのcloseの手順は[CONTRIBUTING.md](../CONTRIBUTING.md#関連issueの書き方)が持つ。

`has_projects`は`true`のまま変更しない。classic projectの機能の有効化のflagで、Projects v2のboardがlinkされているかを示さない。
classic projectは使っておらず、GitHubで既にsunsetしている。

## merge方式の設定

```text
allow_squash_merge:  true
allow_merge_commit:  true
allow_rebase_merge:  true
allow_auto_merge:    false
```

rebase mergeは[CONTRIBUTING.md](../CONTRIBUTING.md#merge方式)の規約に無いが、設定では選べる。
**2026-08-22に、repository所有者が`allow_rebase_merge`を無効化しないと判断した。**
merge方式は設定では絞らず、規約とreviewで守る。次の照合で「規約と設定が食い違っている」として再度上げない。

## secretの検出

### 自前の全体走査scriptは追加しない

**GitHubのsecret scanningとpush protectionが両方`enabled`である。**
secret scanningは、全branchのGitの履歴と、Issue・Pull Requestの本文とcommentなどを走査する。
push protectionは、そのうち一部のpatternをpushの時点で止める。
**これはGitHubの仕様であり、こちらの実測ではない。**出所は
[About secret scanning](https://docs.github.com/en/code-security/secret-scanning/introduction/about-secret-scanning)と
[Troubleshooting secret scanning](https://docs.github.com/en/code-security/secret-scanning/troubleshooting-secret-scanning-and-push-protection/troubleshooting-secret-scanning)
（どちらも2026-12-05に読んだ）、要点は[#898の確認](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/898#issuecomment-7439578739)にある。

**自前の走査を足せば、GitHubが見ないpattern（個人pathなど。下記「残る隙間」）も見られる。**それでも、次の弊害の方が重いので、足さない（判断：#898）。

自前で全体走査を持つと、`scripts/lib/publish_guards.py`のpatternに一致する検出器自身のpattern定義と
そのfixtureを通すための除外一覧が必要になる。除外は**最も編集されるfile**を対象にすることになり、
**除外を保ちながら検出力を保つことができない。**同じ条件を2箇所で持つ弊害でもある。

`publish_guards.py`のpatternが担うのは**公開境界**である。`prepare_pages.py`と
`validate_pages_output.py`が公開対象に対して適用し、GitHub Pagesへ出る内容を止める。
この役割は変えない。

### 残る隙間

**個人pathは、公開対象でないfileについては機械的に見ていない。**GitHubのsecret scanningは
credentialを対象とし、Linuxのhome配下やWindowsのUsers配下を指す絶対pathは検出しない。
**この節に例を書かないのは、書けばそれ自身がpatternに一致するためである。**patternの正本は
`scripts/lib/publish_guards.py`にある。
`CONTRIBUTING.md`（「Gitと秘密情報」）が「永続文書に個人のlocal pathを記載しない」と定めており、**この範囲は規約と
reviewが担保する。**継続的な機械検査は無い。

## 保留

- CODEOWNERS: 安定したreviewer／owner対応が複数になった時点で追加
- Code of Conduct: 外部communityへ積極的に参加を求める前に追加
- Release workflow: versionとartifact方針の確定後に追加
- Discussions: community supportにIssueだけでは不足した場合に追加
- Signed commit: SSH署名で導入コストが小さいため、次のrepository運用変更で評価する
