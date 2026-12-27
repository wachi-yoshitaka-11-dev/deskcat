# Repository設定計画

この文書は今の設定だけを持つ。過去の設定、事故、照合の記録はGitの履歴にある。

## 基本の設定

- Repository: `wachi-yoshitaka-11-dev/deskcat`（public）
- Default branch: `main`（[#909](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/909)）
- Issueは有効。Discussionsは、利用目的が生じるまで無効。`has_projects`は`true`
- Private vulnerability reportingは有効
- labelは`.github/labels.yml`に同期する。milestone（M0–M7）のtitleとdescriptionはGitHubの側だけが持ち、完了条件は下の「milestoneの完了条件」が持つ
- Repository description、homepage、topicsを設定済み
- `delete_branch_on_merge`は有効

## Branch protectionの値

| 項目 | `main` | `develop` | 理由 |
|---|---|---|---|
| `required_status_checks`のchecks（どれもapp_id 15368＝GitHub Actions） | `Ruff check`、`Check hardware and stress scripts`、`Format, lint, and build` | 左の3つと、`Verify review ranges reach the head`、`Verify wiring figure is updated with wiring records` | 下の「requiredのcheckの選び方」。app_idを指定し、ほかのappが同じ名前のcheckを出しても満たさないようにする |
| `required_status_checks`の`strict` | `false` | `false` | `true`だと、`develop`が進むたびに開いているPull Requestへ取り込むことになり、merge-baseが動いてレビューの範囲を取り直すことになる |
| `required_pull_request_reviews` | 有り | 有り | CONTRIBUTINGの「repositoryへの変更は必ずPull Requestを通す」をGitHub側で強制する |
| `required_approving_review_count` | `0` | `0` | 所有者は自分のPull RequestをGitHubでapproveできない。外部contribution受付時は`1`にする |
| `dismiss_stale_reviews`、`require_code_owner_reviews`、`require_last_push_approval` | `false` | `false` | — |
| `required_conversation_resolution` | `true` | `true` | 未解決threadがあると`mergeStateStatus`が`BLOCKED`になる（base `develop`の[PR #88](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/88)で確かめた） |
| `allow_force_pushes`、`allow_deletions` | `false` | `false` | force pushと削除を禁止する（`develop`の削除はRulesetでも禁止） |
| `enforce_admins` | `false` | `true` | 下の「`enforce_admins`」 |

`enforce_admins`:

- `develop`：所有者とAIは同じaccountで動き、`false`だと上の設定がそのaccountを止めない。**管理者の直接pushが実際に拒まれることは、まだ試していない**
- `main`：**有効化しない。**2026-08-22にrepository所有者が不要と判断した決定であり、driftではないので、照合で未解決として再度上げない。**そのため管理者はforce pushと削除の禁止に拘束されず、`main`でforce pushを止めているのは`AGENTS.md`の決まり（依頼があってもしない）、削除を止めているのはユーザー承認である**

requiredのcheckの選び方:

- 存在しないstatus checkを必須にしない。
- pathで絞らないcheckだけを選ぶ。Pages（`Build and validate`）とHost（`Format, lint, and test`）は、pathに触れないPull Requestではcheckが作られず、Pendingのままmergeを止めるので、requiredにしていない。
- Firmware（`Format, lint, and build`）は、対象の変更が無ければ中のstepを飛ばす（`firmware.yml`）。それがrequiredを満たすことをbase `develop`の[#965](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/965)で、requiredのpassと表示されることをbase `main`の[#1089](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/1089)で確かめた。
- `main`では、base `main`のPull Request（昇格、hotfix、Dependabot security update）でも走る3つだけを選ぶ。ほかの2つはbase `develop`だけで走る。
- **PRのreopenでcheckが作られるかは未確認である。**

設定の前と後の値と戻す手順は、[#814](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/814)のコメントにある。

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

昇格Pull Request（`develop`→`main`）では`develop`がheadになり、`delete_branch_on_merge`が削除しようとするため、このrulesetで止める。
`delete_branch_on_merge`の無効化は、merge済みのfeature branchの自動削除が失われるので選ばない。

## Actions権限

```text
sha_pinning_required:             true
dependabot_security_updates:      enabled
default_workflow_permissions:     read
can_approve_pull_request_reviews: false
approval_policy:                  all_external_contributors
GET .../vulnerability-alerts -> HTTP 204 No Content   # 有効（無効なら404）
```

- write権限はPagesのdeploy jobだけに付与する。Pull Requestのbuild jobにsecretとwrite権限を渡さない。checkoutに`persist-credentials: false`を指定する（理由は[`pages.yml`](workflows/pages.yml)の注記）。
- `approval_policy`：Pages workflowの`pull_request` jobは、PR側の`scripts/*.py`をrunner上で実行する。
  GitHub既定の`first_time_contributors`では、一度mergeされたcontributorのPRが承認なしで走るため、fork由来の実行に毎回人間の承認を求める。

version updateとsecurity updateは役割が異なるため、両方を使う。version updateの対象と値は[`dependabot.yml`](dependabot.yml)にある。

- version updateは`develop`へ、security updateはdefault branchの`main`へ来る。security updateを`main`へmergeした場合は、
  [CONTRIBUTING](../CONTRIBUTING.md#branches)の「Branches」のhotfix規則に従う。
- Dependabotの設定はdefault branchの`main`から読まれる。
- **`firmware/esp32`は、Dependabot Pull Requestを確認できておらず、GitHub側が設定を認識したかは未確認である。**
  custom toolchain（`rust-toolchain.toml`）と`build-std`を使うため、lockfileを更新できずに失敗する可能性がある。その場合はerrorの内容をここへ記録する。

### GitHub Actionsの供給元制限

**方針は「GitHub所有Action＋明示的に許可した`esp-rs/xtensa-toolchain`」である。**

```text
allowed_actions:      selected
github_owned_allowed: true
verified_allowed:     false
patterns_allowed:     ["esp-rs/xtensa-toolchain@*"]
```

`all`では、workflowを1行変えるだけで任意のサードパーティActionを導入できる。`sha_pinning_required`は供給元を制限しない。

Rust CIでサードパーティActionが必要になった場合は、`patterns_allowed`へ個別に追加し、採用理由と確認日をここへ記録する。

`esp-rs/xtensa-toolchain`の採用理由（2026-08-10、[#42](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/42)）：`firmware.yml`がXtensa Rust toolchainを導入するのに必要で、
GitHub所有のActionに同等品が無い。shellで`espup`を導入する案は、仕様変更を追う負担がworkflowへ移る。`esp-rs/*`のようなnamespace全体は許可していない。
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

`can_admins_bypass`が`true`だと、管理者は`branch_policy`の外からdeployできる。workflow側の`main`限定は、workflowを変えれば外せるので代わりにならない。

公開対象と`_site/`の検査は[`pages/README.md`](../pages/README.md)が持つ。

`.git`、`.github`、credential、local設定、個人の絶対path、PDF、source、build生成物、tool cacheは公開しない。`docs/`の`.md`はHTMLに加えて`.md`のままでも配信されるので、公開しない内容を`docs/`に置かない。

公開が失敗したとき：

- Workflowを成功扱いにしない。
- Pages設定をbranch sourceへ切り替えて迂回しない。
- Actionのmajor tagへ戻して固定を弱めない。
- Deploy済みsiteに公開禁止情報がある場合は、siteを非公開化または安全なversionへ戻す操作を優先し、原因と影響を記録する。

Wiki: 無効（`has_wiki: false`。[#884](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/884)）。中身は消えず、有効に戻せば戻る（[Disabling wikis](https://docs.github.com/en/communities/documenting-your-project-with-wikis/disabling-wikis)）。
戻すときは、先にSettings → Features → Wikisの「Restrict editing to collaborators only」が有効かを画面で確かめる（APIで読めず、無効だと誰でもWikiを編集できる）。

## Projects

Projects v2の[`deskcat` board](https://github.com/users/wachi-yoshitaka-11-dev/projects/5)（Public）を使う。
次のworkflowはすべて有効である：`Auto-add sub-issues to project`、`Auto-add to project`、`Auto-close issue`、`Item added to project`、`Item closed`、`Pull request linked to issue`、`Pull request merged`。

## merge方式の設定

```text
allow_squash_merge:  true
allow_merge_commit:  true
allow_rebase_merge:  true
allow_auto_merge:    false
```

使う方式は[CONTRIBUTING.md](../CONTRIBUTING.md#merge方式)が持つ。
**`allow_rebase_merge`を無効化しないのは、repository所有者の決定である（2026-08-22）。**規約との食い違いとして再度上げない。

## secretの検出

### 自前の全体走査scriptは追加しない

**GitHubのsecret scanningとpush protectionが両方`enabled`である。**secret scanningは、全branchのGitの履歴と、Issue・Pull Requestの本文とcommentなどを走査する。push protectionは、そのうち一部のpatternをpushの時点で止める。
**これはGitHubの仕様であり、こちらの実測ではない。**出所は[About secret scanning](https://docs.github.com/en/code-security/secret-scanning/introduction/about-secret-scanning)と[Troubleshooting secret scanning](https://docs.github.com/en/code-security/secret-scanning/troubleshooting-secret-scanning-and-push-protection/troubleshooting-secret-scanning)（どちらも2026-12-05に読んだ）、要点は[#898の確認](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/898#issuecomment-7439578739)にある。

自前の走査を足せば、GitHubが見ないpattern（下の「残る隙間」）も見られる。それでも足さない（判断：#898）。検出器自身のpattern定義とfixtureを通す除外一覧が要り、除外は**最も編集されるfile**を対象にするので、検出力を保てない。同じ条件を2か所で持つ弊害もある。

`scripts/lib/publish_guards.py`のpatternが担うのは**公開境界**である。`prepare_pages.py`と`validate_pages_output.py`が公開対象に適用し、GitHub Pagesへ出る内容を止める。この役割は変えない。秘密のpatternは`gh`の投稿とcommitの前の検査も、個人pathのpatternは`gh`の投稿を見るhookも使う。

### 残る隙間

**GitHubのpush protectionも、commitと投稿の前の検査（[`scripts/README.md`](../scripts/README.md)）も、検知を保証しない。**そのため`.gitignore`とstaged diffのreviewを省略しない。patternの構成を変えたら、ここを更新する。

- non-provider patternとvalidity checkは`disabled`である（2026-07-29に、repository levelの設定だけを読み戻した。secret scanningとpush protectionは`enabled`だった）。provider patternの範囲もGitHub側の更新で変わりうる。
- organization／enterprise levelのcustom patternは未確認である（`TBD`。このrepositoryのAPIからは確認できない）。Wi-Fi PSK、社内APIのendpoint、独自形式の鍵が検知対象かは判断しない。より広い主張を記録する前に、権限のあるscopeで読み戻す。
- repository levelのcustom patternは利用できない（2026-08-01、`GET /repos/{owner}/{repo}/secret-scanning/custom-patterns`が`404 Feature not available in this repository`を返した）。custom patternはorganizationとenterpriseでも定義でき、push protectionはそれぞれ個別に有効化できる。

**個人pathを機械的に見るのは、Pagesの公開対象と、hookが読む`gh`の投稿の文だけである。**GitHubのsecret scanningはcredentialを対象とし、Linuxのhome配下やWindowsのUsers配下を指す絶対pathは検出しない。
例をここに書かないのは、書けばそれ自身がpatternに一致するためである（patternの正本は`scripts/lib/publish_guards.py`）。
**それ以外（commit messageなど）は、`CONTRIBUTING.md`の「Gitと秘密情報」とreviewが担保する。**

GitHubの認証は期限切れや失効がありうるので、書き込みの前に毎回確かめる。tokenをproject file、文書、commandの引数、logへ書かない。端末名、個人path、token、shell履歴は記録しない。

## milestoneの完了条件

### M0 Development Foundation

- [当時のrepository安全基準](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/cbd18fb6a0fe95a8c8e4e541ccdba655ece890c9/docs/runbooks/repository-safety-baseline.md)をreview済み
- Governanceと`AGENTS.md`が有効
- [当時のmonorepo構成の決定の文書](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/44ec171c36b1175e6308465663268004876c1fe8/docs/decisions/0001-monorepo-layout.md)とrepository構成が存在
- ハードウェア情報の正式文書が存在
- READMEとGitHub templateが存在
- 初期backlogが準備済み

### M1 ESP32 Bring-up

- 対応するRust／ESP-IDF toolchainを固定
- 最小firmwareのbuildとflashに成功
- 起動logにfirmware identityとreset reasonを出力
- power cycleをまたいでheartbeatが動作
- debug／release sizeの証拠を保存

### M2 ESP32–Pi Protocol

- 正式なv1 fixtureが存在
- hostとfirmwareが最大長制限付きJSON Linesをparse
- `boot`、`ping`、`get_status`、ACK、error経路が動作
- 分割、結合、不正、最大長超過、重複、reconnect testに成功

### M3 Display and Input

- LCDが承認済みMVP表情を描画
- touchから検証済みpetting eventを生成
- 加速度sensorから検証済みtap eventを生成
- sensor faultが分離され観測可能

### M4 Servo Integration

- 電源と機械制限を実測
- 強制動作制限を適用
- 承認済み動作がbrownoutなしで動作
- 通信断、reset、緊急停止を検証

### M5 DeskCat MVP

- pettingにより喜び表情と安全動作を生成
- 軽いtapにより驚き表情を生成
- local fallback付きのアイドル独り言が動作
- reconnect後にPiとESP32の同期が復旧
- MVP受け入れscenarioを記録

### M6 Reliability

- 目標時間の長時間testに成功
- power cycleとdisconnectのfault injectionに成功
- queue、memory、parser、sensor、reset counterが制限内
- deploymentとrecovery runbookを検証

### M7 Expansion

- 拡張の方向と購入品が正本文書に反映されている
- 着手した拡張ごとに、安全要件と実機確認を個々の Issue で満たしている
