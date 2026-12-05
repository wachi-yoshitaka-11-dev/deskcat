# Repository設定計画

> 最終remote確認: 2026-12-05（`develop`と`main`の`required_status_checks`・`enforce_admins`・`required_conversation_resolution`・`required_approving_review_count`を、[#903](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903)で`main`のrequiredにFirmwareを足した後に読み戻した。branch protectionのほかの値は2026-12-02の[#814](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/814)の作業リストの8、ほかは2026-12-01の[#884](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/884)）。この文書は今の設定だけを持つ。過去の設定、事故、照合の記録はGitの履歴にある。

## 確認済み

- Repository: `wachi-yoshitaka-11-dev/deskcat`
- 公開範囲: public
- Default branch: `main`
- Stable／Pages branch: `main`
- Integration branch: `develop`
- Branch strategy: [#909](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/909)

## 認証後の適用結果

- [x] Issueが有効
- [x] 利用目的が生じるまでDiscussionsを無効
- [x] Private vulnerability reportingを有効
- [x] Secret scanningとpush protectionを有効
- [x] GitHub標準label 9件のdescriptionとDeskCat固有label 18件を`.github/labels.yml`に同期（GitHub側 計27件。2026-12-01に[#884](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/884)で読み戻した）
- [x] `.github/MILESTONES.md`のM0–M7 title／descriptionを同期（2026-12-01に8件とも一致を読み戻した）
- [x] `main`へのforce pushを禁止
- [x] `main`の削除を禁止
- `main`の`enforce_admins`は**有効化しない**（`false`）。2026-08-22にrepository所有者が不要と判断した決定であり、driftではないので、照合で未解決として再度上げない。**そのため管理者はforce pushと削除の禁止に拘束されず、`main`でこの2つを止めているのはGovernanceの規約とユーザー承認である**
- [x] Repository description、homepage、topicsを設定
- [x] `delete_branch_on_merge`を有効化
- [x] `develop`: Branch protectionでrequired status checks、Pull Requestの必須（承認0）、`Require conversation resolution before merging`を有効化し、管理者にも適用する（`enforce_admins`は`true`。下記「[developのbranch protection](#developのbranch-protection)」）
- [x] `develop`のbranch削除だけをRepository Rulesetで禁止（下記「[developの削除の禁止](#developの削除の禁止)」）
- [x] `main`: required status checksを有効化（下記「[Branch protectionの値](#branch-protectionの値)」）

## Branch protectionの時期

- [x] 存在しないstatus checkを必須にしない
- [x] 必須承認review数は`0`（所有者は自分のPull RequestをGitHubでapproveできないため。REST APIの`required_approving_review_count`は「0 to not require reviewers」）
- [x] pathで絞らないcheckをrequiredにした（2026-12-02、[#814](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/814)の作業リストの8）。pathで絞っているPages（`Build and validate`）とHost（`Format, lint, and test`）はrequiredにしていない。pathに触れないPull Requestではcheckが作られず、Pendingのままmergeを止めるためである
- [x] Firmware（`Format, lint, and build`）を`develop`のrequiredに足した（2026-12-04、[#903](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903)の作業リスト7）。Pull Requestでは`paths`で絞らずに常に起動し、firmwareのbuildに効く変更が無ければ中のstepを飛ばしてsuccessで終わる形にした後である（[`.github/workflows/README.md`](workflows/README.md)）。`main`のrequiredにも足した（2026-12-05、#903。承認の記録は[#967](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/967)の本文）。飛ばしてsuccessになったcheckがrequiredを満たすことは、base `develop`の[#965](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/965)で確かめた（Firmwareのrun 47384920203は以降のstepをskippedにしてsuccess。2026-12-04T17:16:33Zに`gh pr checks 965 --required`で必須の5つがpass、17:17:43Zに`mergeStateStatus`が`CLEAN`）。base `main`のPull Requestでは、飛ばす側をまだ通っていない（未確認）
- branchの最新化（`strict`）は必須にしない（`false`）。必須にすると`develop`が進むたびに開いているPull Requestへ`develop`を取り込むことになり、merge-baseが動いて本文のレビューの範囲を取り直すことになる
- [ ] 外部contributionにreviewを必須化
- 必須承認review数: 外部contribution受付時は`1`
- [ ] signed commitとlinear historyを別途評価
- [x] `Require conversation resolution before merging`を評価し、`main`と`develop`の両方で有効化した。導入の契機は[PR #40](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/40)で未解決thread 1件を残したmergeが起きたことである

## Branch protectionの値

`main`:

```text
allow_force_pushes:               false
allow_deletions:                  false
enforce_admins:                   false
required_pull_request_reviews:
  required_approving_review_count: 0
  dismiss_stale_reviews:           false
  require_code_owner_reviews:      false
  require_last_push_approval:      false
required_status_checks:
  strict: false
  checks（どれもapp_id 15368＝GitHub Actions）:
    - Ruff check
    - Check hardware and stress scripts
    - Format, lint, and build
required_conversation_resolution: true
```

`main`のrequiredは、base `main`のPull Request（昇格とDependabot security update）でも走る3つだけである。Firmware（`Format, lint, and build`）は、`pull_request`をbaseで絞っていないので、base `main`のPull Requestでも走る。
`Verify review ranges reach the head`と`Verify wiring figure is updated with wiring records`はbase `develop`だけで走るので、`main`では required にしない。

### developのbranch protection

目的は、**Pull Requestを通さない変更、requiredのcheckが通らない変更、未解決review threadを残したmergeを、管理者を含めてGitHub側で止める**ことである。

| 項目 | 値 | 理由 |
|---|---|---|
| `required_conversation_resolution` | **`true`** | 本設定の目的。未解決threadがあると`mergeStateStatus`が`BLOCKED`になる |
| `required_pull_request_reviews` | 有り、`required_approving_review_count` **`0`**（ほかの3項目は`false`） | CONTRIBUTINGの「repositoryへの変更は必ずPull Requestを通す」をGitHub側で強制する。承認数は上記「Branch protectionの時期」 |
| `required_status_checks` | `strict` `false`。checks（どれもapp_id 15368＝GitHub Actions）：`Ruff check`、`Check hardware and stress scripts`、`Verify review ranges reach the head`、`Verify wiring figure is updated with wiring records`、`Format, lint, and build`（Firmware。2026-12-04に足した） | pathで絞らないcheckだけを選んだ。app_idを指定し、ほかのappが同じ名前のcheckを出しても満たさないようにする |
| `allow_force_pushes` | `false` | force pushを禁止 |
| `allow_deletions` | `false` | Rulesetに加えてprotection側でも削除を防ぐ |
| `enforce_admins` | **`true`** | 所有者とAIは同じaccountで動く。`false`だと、上の設定がそのaccountを止めない（GitHubの文書は、既定ではbranch protectionの制限が管理者に適用されないと書く）。**管理者の直接pushが実際に拒まれることは、まだ試していない** |

conversation resolutionでblockされることは[PR #88](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/88)で確かめた（2026-08-10。threadをunresolveすると`mergeStateStatus`が`BLOCKED`、resolveすると`CLEAN`）。
requiredのcheckは、設定の後に開いているPull Requestで required として表示されることを確かめた（2026-12-02、[#814](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/814)のコメント）。**PRのreopenでcheckが作られるかは未確認である。**

設定の前と後の値と戻す手順は、[#814](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/814)のコメントにある。

**`Review rate limited`はcheckが`pass`と表示されGitHubは止めない**ため、その確認は手作業として残している（[CONTRIBUTING](../CONTRIBUTING.md#githubが強制しないもの)）。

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

`develop`は[#909](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/909)が定める恒久的な統合branchであり、
昇格Pull Request（`develop`→`main`）ではheadになる。`delete_branch_on_merge`はheadが使い捨てのbranchかどうかを
区別せずに削除するため、このrulesetで`develop`の削除を禁止する。

このrulesetは削除だけを禁止する。reviewとstatus checkの必須はbranch protection側にある。
`delete_branch_on_merge`はrepository全体で有効のままとする。無効化すると、
merge済みのfeature branchの自動削除が失われ、手動cleanupの運用に戻るため、ここでは選ばない。

## Actions権限

workflow追加時:

- [x] `GITHUB_TOKEN`のdefaultがread-onlyであることを確認する
- [x] write権限はPagesのdeploy jobだけに付与する
- [x] 使用するGitHub公式Actionをreview済みcommitへ固定する
- [x] Pull Requestのbuild jobにsecretとwrite権限を渡さない
- [x] checkoutに`persist-credentials: false`を指定し、runner上へtokenを残さない（PR側scriptが残存tokenを読めないようにする措置であり、token露出全般を防ぐものではない。`actions/checkout` v6.0.0以降、tokenの保存先は`.git/config`ではなく`$RUNNER_TEMP`配下の別fileであり、`.git/config`からは`includeIf.gitdir`で条件付きincludeされる）
- [x] Hardware-in-the-Loopを通常のhosted CIから分離する
- [x] 固定したActionの更新を受け取るため`.github/dependabot.yml`を追加する

- [x] `sha_pinning_required`を有効化し、SHA固定を設定として強制する
- [x] Vulnerability alertsとDependabot security updatesを有効化する

```text
sha_pinning_required:             true
dependabot_security_updates:      enabled
default_workflow_permissions:     read
can_approve_pull_request_reviews: false
```

`Vulnerability alerts`は別endpointのため上のblockに現れない。

```text
GET .../vulnerability-alerts -> HTTP 204 No Content   # 有効
```

204は有効、404は無効を意味する。bodyを返さないendpointであり、
他の設定と同じ形式では記録できない。

SHA固定は改竄耐性を与えるが、更新機構がなければ修正版が届かない。
`dependabot.yml`（月次のversion更新）とsecurity updates（脆弱性検知時の更新）は役割が異なるため、両方を使用する。

`.github/dependabot.yml`の[`target-branch`](https://docs.github.com/en/code-security/reference/supply-chain-security/dependabot-options-reference#target-branch)
`develop`が適用されるのはversion updateである。Dependabot security updateは
repositoryのdefault branchである`main`を対象にする。
Security updateを`main`へmergeした場合は、[CONTRIBUTING](../CONTRIBUTING.md#branches)の「Branches」の
hotfix規則に従い、同じ修正を直ちに`develop`へ取り込む。両branchへ自動で反映されると仮定しない。

- [x] host workspace（`/`）と`firmware/esp32`のcargo ecosystemを追加する（`firmware/esp32`は[#41](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/41)）

Dependabotの設定はdefault branchの`main`から読まれる。github-actions、cargoの`/`、cargoの`/firmware/esp32`の3つとも、`main`の`dependabot.yml`に登録済みである。

`schedule`、`target-branch`、`open-pull-requests-limit`、`commit-message.prefix`は3つとも同じ値へ揃えた。
cargoの`labels`には、対象のcomponentのlabelを加えている（`/`は`area:raspberry-pi`と`area:protocol`、`firmware/esp32`は`area:firmware`）。Pull Requestの仕分けに要るためである。

**上の`target-branch`と security update の使い分けは、cargoにもそのまま当てはまる。**
version updateは`develop`へ、security updateは default branch の`main`へ来る。

存在しないlabelを指定するとDependabotが付与に失敗する。指定したlabelは、どれもGitHub側に実在する。

GitHub側が設定を認識したかは、実際のDependabot Pull Requestで見る。github-actionsとcargoの`/`は、
Dependabot Pull Requestが作られている（例: [#515](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/515)、[#674](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/674)）。
**`firmware/esp32`は、Dependabot Pull Requestを確認できておらず、認識したかは未確認である。**
`firmware/esp32`は custom toolchain（`rust-toolchain.toml`）と`build-std`を使うため、
**Dependabotがlockfileを更新できずに失敗する可能性がある。**その場合はerrorの内容を本文書へ記録する。

- [x] 外部contributorのPull Requestに承認を必須化する

Pages workflowの`pull_request` jobは、PR側の`scripts/*.py`をrunner上で実行する。
GitHub既定の`first_time_contributors`では、一度merge実績のあるcontributorのPRが
承認なしで実行される。`all_external_contributors`へ変更し、fork由来のworkflow実行に
毎回人間の承認を必要とする。

```text
approval_policy: all_external_contributors
```

### GitHub Actionsの供給元制限

- [x] `allowed_actions`を`selected`へ絞る

**方針は「GitHub所有Action＋明示的に許可した`esp-rs/xtensa-toolchain`」である。**
`patterns_allowed`へ1件追加しているため、`selected`＝GitHub所有のみ、ではない（下記）。

使用中のActionは次のとおりである。

| workflow | Action | 供給元 |
|---|---|---|
| `pages.yml` | `actions/checkout`、`actions/configure-pages`、`actions/jekyll-build-pages`、`actions/upload-pages-artifact`、`actions/deploy-pages` | GitHub所有 |
| `firmware.yml` | `actions/checkout`、`actions/cache` | GitHub所有 |
| `host.yml` | `actions/checkout`、`actions/cache` | GitHub所有 |
| `metadata-audit.yml` | `actions/checkout` | GitHub所有 |
| `promotion-closing-keywords.yml` | `actions/checkout` | GitHub所有 |
| `python-lint.yml` | `actions/checkout` | GitHub所有 |
| `review-coverage.yml` | `actions/checkout` | GitHub所有 |
| `scripts-checks.yml` | `actions/checkout` | GitHub所有 |
| `wiring-figure-sync.yml` | `actions/checkout` | GitHub所有 |
| `firmware.yml` | `esp-rs/xtensa-toolchain` | **サードパーティ。`patterns_allowed`で個別に許可** |

`all`のままにすると、workflowを1行変えるだけで任意のサードパーティActionを導入できる。
`sha_pinning_required`は「固定された何か」であることを保証するだけで、供給元は制限しない。
SHA固定と供給元制限は別の統制であり、片方で他方を代替できない。

Rust CIでサードパーティActionが必要になった場合は、`patterns_allowed`へ個別に追加し、採用理由と確認日を本文書へ記録する。

#### `esp-rs/xtensa-toolchain` の許可（2026-08-10、[#42](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/42)）

- [x] `patterns_allowed`へ`esp-rs/xtensa-toolchain@*`を追加する

```text
github_owned_allowed: true
verified_allowed:     false
patterns_allowed:     ["esp-rs/xtensa-toolchain@*"]
allowed_actions:      selected
sha_pinning_required: true
```

**採用理由**: `firmware.yml`がXtensa Rust toolchainを導入するのに必要である。
GitHub所有のActionに同等品が無い。shellで`espup`を導入する案も採れるが、
version、toolchain名、`ldproxy`、環境変数のexportを自前で並べることになり、
`espup`の仕様変更を追う負担がworkflow側へ移る。**採否は供給元制限を1件緩めることとの比較で判断した。**

**緩めていない統制**:

- `github_owned_allowed`は`true`のまま。上表のGitHub所有Actionの扱いは変わらない
- `verified_allowed`は`false`のまま。Verified creatorを一括で許可していない
- `sha_pinning_required`は`true`のまま。**このAction自身もcommit SHAへの固定が強制される**
- 追加したのは1 patternだけである。`esp-rs/*`のようなnamespace全体の許可はしていない

**このAction自体はreviewの対象である。**`v1.7.0`（`ec6d365`）へ固定した。
2026-08-10時点でrepositoryはarchivedでなく、最終pushは2026-04-20である。
版を上げるときは、上げ先のcommitをreviewしてからSHAを差し替える。

## Pages／Wiki

- GitHub Pagesは有効
- 公開URL: `https://wachi-yoshitaka-11-dev.github.io/deskcat/`
- Build type: GitHub Actions workflow
- Source metadata: `main`／repository root
- HTTPS enforcement: 有効
- Pages APIの`custom_404` metadata: `false`

- [x] `github-pages` environmentの`can_admins_bypass`を無効化

```text
can_admins_bypass: false
protection_rules:  branch_policy
許可branch:        main（1件。deployment-branch-policies）
```

このenvironmentは`branch_policy`による保護が有効である。`can_admins_bypass`が
`true`のままだと、管理者はその方針の外からdeployできる。workflow側の`main`限定は
workflowを変更すれば外せるため、環境側の統制の代わりにならない。
deployは引き続き`main`から実行できる。制限されるのは方針外branchからのdeployだけである。

Wiki: 無効（`has_wiki: false`。2026-12-01に[#884](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/884)で無効にし、読み戻した）。
中身は案内用の`Home.md` 1件だけで、同じ案内はREADMEとPagesにある。無効にしても中身は消えず、有効に戻せば戻る（[Disabling wikis](https://docs.github.com/en/communities/documenting-your-project-with-wikis/disabling-wikis)）。
有効に戻すときは、先にSettings → Features → Wikisの「Restrict editing to collaborators only」が有効かを画面で確かめる。この値はAPIで読めず、無効だと誰でもWikiを編集できる。
Wikiの無効は、所有者が承認した設定の変更である（[#884](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/884)、2026-12-01、PMのセッションの確認の画面）。元の決定のWikiの部分をやめたことは、[#914](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/914)の「やめた決定」にある（#813の項目4、#904）。

承認済み方針:

- [x] [当時の公開の決定の文書](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/44ec171c36b1175e6308465663268004876c1fe8/docs/decisions/0003-public-documentation-publishing.md)で`docs/`とPagesの責務と正本を決定する
- [x] RootのMarkdownと`docs/`を正本とし、Pagesを正本から生成する
- [x] [#26](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/26)でPages workflowを実装する
- [x] Workflowと`github-pages` environmentの両方でdeploy元を`main`に限定する
- [x] Stagingでsecret、個人path、local専用資料、未承認形式を検査する
- [x] `docs/`はMarkdownだけを複製し、画像等が人手のreviewを経ずに公開されないようにする

## Projects

- Repositoryは`repository.projectsV2`（GraphQL）で**Projects v2のboard 1件**にlinkされている
  - Owner: `wachi-yoshitaka-11-dev`（**user**単位。organizationではない）
  - Number: `5`、Title: `deskcat`、Visibility: Public
  - URL: `https://github.com/users/wachi-yoshitaka-11-dev/projects/5`
  - 使用中のfield: `Status`（single select）、`Milestone`、`Repository`、`Start date`、`Target date`（他にTitle／Assignees／Labels等のdefault field）
- `Start date`／`Target date`はProjects v2のcustom fieldであり、Issueの開始日・終了日を設定する運用に対応する
- Repository REST APIの`has_projects`は`true`

workflow（`user.projectV2(number:5).workflows`）:

| Workflow | 有効 |
|---|---|
| `Auto-add sub-issues to project` | true |
| `Auto-close issue` | true |
| `Item added to project` | true |
| `Item closed` | true |
| `Pull request linked to issue` | true |
| `Pull request merged` | true |

`Item status changed`という名前のworkflowは存在しない。`Status`が`Done`になったitemの
Issueをcloseするのは`Auto-close issue`である。

`Pull request merged`が`Status`を`Done`にするのはPull Request item側であり、
Issue itemには波及しない。mergeだけではIssueがcloseされないため、Issue itemの`Status`を`Done`にする操作が必要である。
運用手順は[CONTRIBUTING.md](../CONTRIBUTING.md)のPull request節に記載する。

`has_projects`は`has_issues`／`has_wiki`と同種の機能有効化トグルであり、classic project
（repository単位のclassic project board）が実在するかどうかを示す値ではない。project数0でも
`true`になり得る。Projects v2のboardがlinkされているかどうかも反映しない。三者は別の仕組みである。

```text
GET repos/{owner}/{repo}/projects -> HTTP 404 Not Found
```

GitHubはProjects（classic）のREST APIを2025-04-01にsunsetしており（機能自体のsunsetは
2024-08-23）、`has_projects`の値に関わらずこのendpointは404を返す。つまり`has_projects`は
現在、classic projectの実在や利用可能性を示す情報としてほぼ無意味なlegacy flagである。

方針: `has_projects`は`true`のまま変更しない。classic projectとしては使っていないが、
このflag自体がGitHub側で実質的な意味を失っているため、無効化のための追加操作は行わない。
実際のIssue進行管理は上記Projects v2のboardで行う。

## merge方式の設定

```text
allow_squash_merge:  true
allow_merge_commit:  true
allow_rebase_merge:  true
allow_auto_merge:    false
```

[CONTRIBUTING.md](../CONTRIBUTING.md#merge方式)が認めるのは、base `develop`のsquash mergeと
base `main`のmerge commitだけである。**rebase mergeは規約に無いが、設定では選べる。**

**2026-08-22に、repository所有者が`allow_rebase_merge`を無効化しないと判断した。**
これをdesired stateとして記録する。**merge方式は設定では絞らず、
[CONTRIBUTING.md](../CONTRIBUTING.md#merge方式)の規約とreviewで守る。**
次の照合で「規約と設定が食い違っている」として再度上げない。

rebase mergeを選んだ場合、それは規約違反であって設定の不備ではない。
**設定が選択肢を残していることと、規約が1つに定めていることは両立する。**

## secretの検出

### 自前の全体走査scriptは追加しない

**事後の検出はGitHubのsecret scanningが持ち、push protectionはその前段である。**両方`enabled`である
（上記「認証後の適用結果」）。secret scanningは、全branchのGitの履歴と、Issue・Pull Requestの本文と
commentを走査する。push protectionは、そのうち一部のpatternをpushの時点で止めるもので、範囲は
secret scanningより狭い。
**これはGitHubの仕様であり、こちらの実測ではない。**読んだ公式文書と日付は
[#898の確認](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/898#issuecomment-7439578739)にある。
確認したのは両設定が有効であることだけである。

**自前で全体走査を足せば、GitHubが検出しないものまで見られる。**個人pathと、repository levelで
検出を無効にしているnon-provider patternがそれに当たりうる（下記「残る隙間」）。それでも追加しないのは、次の弊害が
得られる範囲より大きいと判断したためである。provider patternの維持をGitHubに任せられることも理由に
含めるが、これは公式文書に明記の無い推論である。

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
`AGENTS.md`が「永続文書に個人のlocal pathを記載しない」と定めており、**この範囲は規約と
reviewが担保する。**継続的な機械検査は無い。

**push protectionが止めないsecretがある。**push protectionは、Issue・Pull Requestの本文とcomment、
対応していないpattern、古い形式のtoken、public repositoryで50 MBを超えるpush、時間切れになったpush、
bypassされたpushを止めない（出所は上記の[#898の確認](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/898#issuecomment-7439578739)と、
[About push protection](https://docs.github.com/en/code-security/secret-scanning/introduction/about-push-protection)、
[Troubleshooting secret scanning](https://docs.github.com/en/code-security/secret-scanning/troubleshooting-secret-scanning-and-push-protection/troubleshooting-secret-scanning)）。
secret scanningが検出するpatternなら、そのalertで事後に知り、そのcredentialを失効させる。
**secret scanningも検出しないpatternは、alertも出ない。**repository levelのnon-provider patternの検出は
`disabled`であり、検知範囲の扱いは
[Repository Safety Baseline](../docs/runbooks/repository-safety-baseline.md)に従う。

## 保留

- CODEOWNERS: 安定したreviewer／owner対応が複数になった時点で追加
- Code of Conduct: 外部communityへ積極的に参加を求める前に追加
- Release workflow: versionとartifact方針の確定後に追加
- Discussions: community supportにIssueだけでは不足した場合に追加
- Signed commit: SSH署名で導入コストが小さいため、次のrepository運用変更で評価する
