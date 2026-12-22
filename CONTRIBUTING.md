# DeskCatへのcontribution

変更はreview可能で、証拠に基づく必要がある。

## 作業開始前

1. `git fetch origin`し、最新の`origin/develop`を基点にする。
2. 対象baseのcommit SHAを記録し、その版の[AGENTS.md](AGENTS.md)とリンク先の規則を読む。未mergeの差分は規則として適用しない。
3. [Governance](docs/governance/README.md)と[ハードウェアTBD](docs/hardware/tbd-register.md)を確認する。
4. 一つの目的に絞ったIssueを探すか作成し、依存関係と受け入れ条件を確認する。
5. 編集前にworking treeを確認する。

公開文書の`blob/main/`リンクは安定版を指す。`develop`の作業では、記録したbase SHAの同じpathを開く。

正確な部品、関連GPIO、電源、安全値が`TBD`のときはhardware driverへ着手しない。

## 作業の受け渡し

人間・PM・別のAIセッションから作業を渡すとき（指示書・引き継ぎ）は、次を守る。受け取る側の確かめ方は[AGENTS.md](AGENTS.md#セッションの役割)の「セッションの役割」が持つ。

- 次の担当に要ることはIssueかPull Requestに書き、そのURLを渡す。指示書（`WORK-INSTRUCTIONS-*.md`）はGitに入らないので、唯一の置き場にしない。
- 冒頭に基点を書く：対象のbase branch、確かめたcommitの40桁のSHA、確かめた日時。
- 走らせる端末を[Machine Profiles](docs/toolchains/machine-profiles.md)の名前で書く。人が判断や現物を担う段でも、セッションが走る端末を書く。
- 触ってよい範囲と、触ってはいけないもの（file、Pull Requestの番号）を書く。
- 誰の判断か（人間・PM・AI）を書く。承認の書き方は[AGENTS.md](AGENTS.md#ユーザーの発言を書かない)の「ユーザーの発言を書かない」に従う。未承認のものは未承認と書き、PMの続行の判定やAIの「承認済み」の申告だけで承認済みにしない。
- 承認するのは[承認の区分](#承認の区分)の人間で、PMではない。PMは承認の出所（承認者・日時・セッション・範囲）を伝え、作業セッションは出所を開いて確かめる。
- 縮める作業では、新しい主張を足さず、範囲はリンクで指し、この作業が加えた目的の外の変更はbaseへ戻す。
- 完了の条件を書く。引き継ぐときは、成果と検証の記録の場所、未実行の確かめと残件を書く。
- その作業に固有のことだけを書き、この文書の中身を写さない。機械で確かめられる手順は[deskcat-preflight](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/.claude/skills/deskcat-preflight/SKILL.md)の名前を挙げる。

## Issueの範囲

Issueには、背景、一つの目的、対象範囲と対象外、依存関係、正式な基準文書、測定可能な受け入れ条件（何ができたら終わりか）、[作業リスト](#作業リストの決まり)（そのために何をするか）、PC確認、実機確認、保存する証拠を書く。
無関係なrefactor、新たに見つけた不具合、別実験には別Issueを使う。

### 作業リストの決まり

- 作業リストの1項目は1つのPull Requestである。調査や設定の変更のようにPull Requestを伴わない項目は、結果をIssueのコメントに残してチェックする。
- Pull Requestは、Issueの作業リストのどれかの項目を埋めるものだけを立て、本文に埋める項目を書く。
  例外は[Issueが不要なもの](#issueを立てずに直接反映してよい範囲)だけで、本文の「作業リストの項目」に「Issueなし：」と理由を書く（節は消さない）。
  この例外は、レビューと承認を外さない。
- 途中で要る作業が見つかったら、先に理由を添えて作業リストに足してから着手する。済んだ作業に合わせて、後から項目を足して埋めない。
- mergeしたら、mergeした者がその項目にチェックを付ける。すべての項目が済んでも受け入れ条件が満たされないなら、作業リストを見直す。

### Issueを立てずに直接反映してよい範囲

| 対象 | Issue | Pull Request |
|---|---|---|
| boardのmetadata記入漏れ。repositoryの変更ではない | 不要 | 不要 |
| typo、リンク修正、表記ゆれ、言い回しの修正で、**意味を変えないもの** | 不要 | **必要** |
| 規約、仕様、安全、電気、protocol、GPIO、電源、toolchain、CI、依存の**意味**を変えるもの | **必須** | **必要** |
| 複数のPull Requestに跨る、または他の作業をblockするもの | **必須** | **必要** |

**repositoryへの変更は必ずPull Requestを通す。**Issueが要るか迷ったら、「意味を変えるもの」として扱う。
Issueが不要でも、[人間の承認](#pull-requestのレビュー)と[承認の区分](#承認の区分)は変わらない。

## 承認の区分

AIの作業の承認の区分である。

### AIが個別承認なしで実行できること

依頼されたタスクとリポジトリの範囲内で、次を実行できる。

- リポジトリ内のファイルを読む
- 状態を変更せずGit statusと履歴を確認する
- 既存仕様を整理する
- ローカル文書を作成・編集する
- 小さく可逆的なローカルコード変更を行う
- 依頼された動作のテストを追加する
- format、lint、unit test、buildを実行する
- ログ、エラー、diff、取得済み測定値を分析する
- `TBD`、リスク、regression、根拠不足を特定する
- 公式資料から検証項目を抽出する
- GitHubのcommentを投稿・修正する、Issue／Pull Request本文を修正する、review threadへ返信・resolveする、起票・Pull Request作成の直後または以後にmetadataを設定する（boardの`Status`を`Done`にする操作を除く）

GitHubへの書き込みで個別承認なしに行える操作は上記の列挙に限る。列挙にない操作は人間の確認を要する。

### 人間の確認が必要なこと

- 部品、GPIO、電源、しきい値、機械的制限の最終決定
- 回路変更と初回通電
- 初回サーボ動作と可動域の拡張
- 重要な新規外部依存またはtoolの導入
- 資格情報または秘密鍵の取り扱い
- GitHubのvisibility変更
- push、release、deploy、外部公開
- Issue／Pull Requestの作成、merge、close、reopen、commentの削除、boardの`Status`を`Done`にする操作
- 上記の承認不要の列挙にない外部serviceへの書き込み
- 既に依頼されていない破壊的な削除
- `unsafe`の導入
- 安全境界またはsecurity境界の縮小

共有branchの履歴書き換えとforce pushは、確認で許す操作ではない。[AGENTS.md](AGENTS.md#git-と公開)の「Git と公開」が持つ。

### AIが影響する操作を停止する条件

- 正確なハードウェア対象を特定できない。
- 不明な電圧または電流を印加する可能性がある。
- サーボ制限またはfail-safe動作が不明である。
- 要求された値が公式制限と矛盾する。
- 破壊的操作の対象が曖昧である。
- 完了に必要なsecretを安全に利用できない。
- 外部公開の範囲が不明確である。

停止した操作から独立した作業は継続してよい。

## Issueの命名

Issue titleは`<概要>`だけの説明文にする。種別は`type:*`のlabelで表し、`[Bug]`のようなprefixや連番のIDを付けない。

### 起票時に設定する項目

| 項目 | 必須／任意 | 値の決め方 |
|---|---|---|
| milestone | 必須 | 対応するM0〜M7。Issueだけに設定し、Pull Requestには設定しない |
| label（`type:*`／`priority:*`） | 必須 | それぞれ1つ |
| label（`area:*`） | 対象componentがある場合のみ | 対象componentのlabel |
| label（`status:blocked`／`needs:*`） | 該当時のみ | 依存未解決なら`status:blocked`、実機証拠や人間の判断が必要なら`needs:hardware-test`／`needs:decision` |
| assignee | 必須 | 担当する人。未定なら起票者 |
| project | 必須 | [`deskcat` board](https://github.com/users/wachi-yoshitaka-11-dev/projects/5)にitemとして追加し、`Status`を設定する |
| `Start date`／`Target date` | 必須 | 着手予定日と完了目標。予定でよく、確定していないことを理由に空欄にしない。変わったら更新する |

close後は、close実施者が`Start date`を着手日、`Target date`をclose日にする（boardのworkflowは日付を更新しない）。日付はJSTで判断する。
作成・更新・close・reopenの後は、[metadata操作手順](docs/runbooks/github-metadata.md)で保存された実値を読み戻す。checkboxだけを設定済みの証拠にしない。

## Branches

`main`は安定版とGitHub Pages公開元、`develop`は通常開発の統合先である。
最新の`develop`からIssue branchを作成し、Pull Requestのbaseも`develop`にする。
Releaseまたはmilestoneの基準を満たした時点で、`develop`から`main`へPull Requestする。

branch名は`<種類>/<issue>-<short-name>`（種類は`feature`・`fix`・`docs`・`chore`・`experiment`・`hotfix`）を推奨し、一つのbranchを一Issue、一つの目的に絞る。
緊急の`hotfix/`は`main`から行い、同じ修正を直ちに`develop`にも取り込む。

共有branchは`main`と`develop`である。他者がpullした可能性のあるbranchと、判断に迷うものも共有として扱う。
共有branchで行わない操作は[AGENTS.md](AGENTS.md#git-と公開)の「Git と公開」が持つ。

## 実装

[AGENTS.md](AGENTS.md#変更規則)の「変更規則」に加えて、次に従う。

- buffer、queue、retry、timeout、入力sizeに上限を設ける。
- 可能であれば、先に失敗するtestを追加または更新する。
- 依存を追加するときは、「変更規則」の確認に加えて、対応するtargetとtoolchain、security上の考慮事項も記録する。
- device register、CRC、calibration、変換処理の詳細はadapter内に閉じ込める。
- 共有busごとに明示的なownerとlocking規則を定め、初期化の依存関係を明示する。
- ISRで行ってよいのは、発生源の特定とclear、最小限のdataまたはtimestampの取得、queue・task・flagへの通知、overflow counterの増加である。禁止は「変更規則」が持つ。

### Rust

- 互換性のあるRust、ESP-IDF、target、crateのversionを、現在の公式文書で確認する。
- 再現可能なapplication buildに必要なlockfileを維持する。
- 保守対象のコードではwarningをfailureとして扱う。
- 単位、ID、状態、検証済みの値を型で区別する。
- real-timeまたは長時間動作するpathでは、上限のないallocationを避ける。

## 検証

変更に関係する検証commandをすべて実行する。commandの正本は[検証済みコマンド](docs/toolchains/verified-commands.md)である。
PC testはLCD、電気、timing、sensor、機構の検証を代替しない。

### 検証マトリクス

| 変更種別 | 最低限のcheck |
|---|---|
| Markdownのみ | 構造、リンク、参照path、整合性 |
| 純粋なRust logic | format、lint、unit test |
| Protocol | format、lint、unit test、境界値、不正入力、互換性test |
| ESP32設定 | buildと文書化されたハードウェアreview |
| Driver | host logic test、ESP32 build、独立したdevice test |
| Integration | component regression、組み合わせtest、counterとlog |
| Release | clean build、final profile、受け入れtest、fault test |

Servoの行は[Hardware Safety Policy](docs/governance/hardware-safety-policy.md#9-サーボの変更の最低限のcheck)の9節にある（安全要件に効くため）。

未実行のcheckが受け入れ条件ならIssueをopenのままにする。

## ハードウェア実験

[ハードウェア実験Issue template](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/.github/ISSUE_TEMPLATE/hardware_experiment.md)を使用する。

初回通電、初回サーボ動作、動作範囲拡張、電源・GPIO変更後のtestでは、人間がactuator電源を切れる状態にする。

**配線を変えたら、同じPull Requestで配線図も更新する。**図の一覧と作り方は[hardware/README.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/README.md)が持つ。
`Wiring figure sync` workflow（baseが`develop`のときだけ走る）は生成物と写しの一致だけを検査し、データが現物の配線と合っているかは判定しない。照合は人が行う。

## 文書

アーキテクチャ、GPIO、電源、部品identity、protocol、サーボ安全、toolchain、build・flash・test手順、受け入れ条件を変更する場合は、正式文書を更新する。
同じ定数を複数のMarkdownファイルへコピーせず、正本へリンクする。現在の状態は正本へ集約する。

複数componentに影響する判断、戻すコストが高い判断、projectの慣例を定める判断は、label `type:decision` のIssueに書いてcloseする。
TBD変更では[状態変更時の参照確認](docs/hardware/tbd-register.md#状態変更時の参照確認)を行う。

### 文書言語

文書とIssue／PRテンプレートの本文は日本語で書く。
ファイル名、コード、command、label、milestone、API名、公式名称、状態の語（`Active`、`TBD`等）、引用するログは原文のままにする。

## Pull request

本文は[template](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/.github/pull_request_template.md)の節をすべて埋める。

作成直後に、対応するIssueと同じassigneeと`type:*`・`priority:*`・`area:*`のlabel（`area:*`は対象componentがある場合のみ）を設定し、boardへitemを追加して`Status`と日付を設定し、[metadata操作手順](docs/runbooks/github-metadata.md)で読み戻す。
`status:blocked`／`needs:*`はIssueから写さず、そのPull Requestに当てはまるときだけ付ける。

- `Start date`は作成日で、後から変えない。
- `Target date`はmergeを見込む日で、mergeまたはcloseの**後**に、その操作の実施者が実績日へ直す。reopenしたら、実施者が新しい見込み日へ戻す。

### 関連Issueの書き方

- Issueの作業を終えるPull Request（base `develop`）では`Closes #N`を、途中の項目を埋めるだけでIssueを閉じないものでは`Refs: #N`を使う。
- `develop`から`main`への昇格では`Closes #N`を使わない（GitHubの自動closeが働く）。`Refs #N`かplain linkで列挙する。
- **`develop`へのmergeだけではIssueはcloseされない。**merge後にIssue itemの`Status`を`Done`にすると、boardのworkflowがIssueをcloseする。
- **closeの前に、受け入れ条件を1つずつ照合し、満たしたものをIssue本文でチェックする。**満たせない項目があるIssueはcloseせず、openのまま残りを書く。方針として閉じる場合だけ、`gh issue close --reason "not planned" --comment <理由>`を使う。

**IssueをcloseしないPull Requestをmergeしたら、mergeした者がIssueへ1コメント書く。**書くのは、このmergeで済んだこと、まだ残っていること（無ければ「残り無し」）、参照するPull Requestとcommitである。
同じ者が、このmergeで満たしたと確かめた受け入れ条件だけに、Issue本文でチェックを付ける。

### 自己レビュー

Pull Requestを作る前に、作業者が次を行う。

- 変更は小さく保つ。
- build・test・lintを走らせ、その出力をPull Request本文に示す。
- commitし、`git status --porcelain --untracked-files=all`で未commitの変更が無いことを確かめてから、`/code-review`か`.claude/agents/fresh-context-reviewer.md`のsubagentで差分をレビューする。レビューは周りのコードを作業ツリーから読む。
- `/code-review`のeffortは毎回指定し、`--max-findings all`を付ける。安全・電気・サーボの制限・配線図と基板の変更は`high`で走らせる。
- `/security-review`も走らせる。`main`との差分を見るので、このPull Requestの差分の外の指摘はPre-existingとして扱う。
- 1巡は、レビューを1回走らせ、その指摘を直すまでとする。巡を重ねるのは危険度の高い変更でよい。

**レビューの記録は、最後のcommitまで途切れずにつなぐ。**記録するのは`scripts/hooks/review_record.py`で、`gh pr merge`の前にhookが、記録がmerge-baseからheadまでつながり、本文の範囲と一致するかを確かめる。CIは本文の範囲のつながりだけを見る。

- `/code-review`はsubagent（fork）の中で、範囲`A..B`を1つだけ渡して走らせる。Aは前の記録の終わりのSHA（初回はbaseとのmerge-base）、BはHEADである。forkへの依頼の文は`/code-review`に届かない。
- `...`（3点）、PR番号、mainの文脈、ユーザーが打った`/code-review`での実行は、記録に数えない。
- 乗せ直した後（`develop`のmergeも同じ）は、新しいmerge-baseからheadまでを1回走らせてつなぐ。
- 記録はcloneごとにある（同じcloneのworktreeの間では共有する）。レビューしたcloneでmergeする。
- ターミナルのセッションは`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1`を付けて起動する。付けないと、`/code-review`がbackgroundで走り、記録に数えられない。desktopのCode tabでは要らない。
- Pull Request本文の`<!-- review-ranges -->`と`<!-- /review-ranges -->`の2行の間に、記録の範囲をbacktickで囲んだ`A..B`の形で、40桁のSHAですべて書く。
- 昇格では、範囲の各commitが`develop`へmerge済みのPull Requestのsquashのcommitかを見る。Pull Requestを通らずに入ったcommitには、それを含む範囲の記録が要る。

`fresh-context-reviewer`を使うときは、次に従う。

- baseとの差分（2巡目からは前の巡のheadからの差分も）をセッションのscratchpadのfileに書き出し、そのpathを渡す（subagentはgitを使えない）。
- 差分がレビューの基準の文書（`AGENTS.md`、`CLAUDE.md`、`CONTRIBUTING.md`、`.claude/`配下、`AGENTS.md`の「作業開始時に読むもの」に挙がる文書）を変えるときは、baseに在った文書ごとにbaseの版（`git show <base>:<path>`）も書き出し、元のpathとの組を渡す。subagentはmerge前の基準を使わない。
- `.claude/agents/fresh-context-reviewer.md`そのものを変えるPull Requestでは使わない。

### Pull Requestのレビュー

- **CI（lint、test、build）が通らない間はmergeしない。**requiredでないcheckも、赤のままmergeしない。どれがrequiredかは[Repository設定](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/.github/REPOSITORY_SETTINGS.md)が持つ。
- **すべてのPull Requestで、Claudeのレビューを走らせる。**`/code-review`に`--comment`を付けない。作業者が見る前に、公開しない中身を含む指摘も公開の行に投稿するためである。
- **[慎重に扱う path](#慎重に扱う-path)に触れるPull Requestでは、加えてCodeRabbitに[`full review`で依頼する](#手動で依頼する前に状態を確認する)。**
- **誤りのレビューとセキュリティのレビューの指摘が未解決の間はmergeしない。**扱いは[指摘の重さと扱い](#指摘の重さと扱い)が持つ。
- **人間の承認は、作った人ではなく変更の中身で決める。**
  - [慎重に扱う path](#慎重に扱う-path)：必ず所有者が承認する。
  - それ以外の、文書や言葉だけの変更：自動のレビューとセキュリティの確認が通れば要らない。
  - それ以外：所有者が承認する。AIに作らせたPull Requestでは、作らせた人が承認する。
- AIの承認は人間の承認に数えない。**承認は、そのcommitにだけ効く。**新しいcommitが入ったら承認し直す。承認は、承認するcommitのSHAを書いたPull Requestのコメントで残す。
- 人間が見るものは、作るべきかどうか、後の作りを決める設計、示された証拠である。検査が何を見逃し得るか言えないときは、すぐ承認せず、しっかりしたレビューを求める。

#### 指摘の重さと扱い

| 重さ | 意味 | 扱い |
|---|---|---|
| Important | mergeの前に直すべき誤り | 直す。指摘が誤りなら、理由を書く |
| Nit | 小さな問題。止めない | 直すか、理由を書く |
| Pre-existing | このPull Requestが持ち込んだのではない誤り | このPull Requestでは直さない。追跡Issueを作るか似たIssueへ足し、指摘に番号を書く。安全・電気・サーボの制限・配線図と基板に関わるものは`priority:high`にし、その作業リストより先に着手する |

- 重さは作業者（Pull Requestを作る人かセッション）が付け、扱いはその重さで決める。ほかの節が重さを決めている指摘は、その節に従う。
- AIの指摘は、コード、公式文書、test、測定のいずれかで裏付けられるまでは仮説として扱う。
- **レビュー役のすべての指摘を、Pull Request本文の`## 指摘の重さ`の節に1件1行の箇条で書く。**書くのは、指摘、reviewerとそのreviewerが付けた重さ（無ければ「なし」）、作業者が付けた重さ、理由である。同じ指摘は1行にまとめ、1件も無ければ「指摘なし」と書く。
- **Important以外の重さを付けた指摘にはその重さにした理由を、直さなかった指摘には直さなかった理由を書く。**ユーザーの発言は書かない（[AGENTS.md](AGENTS.md#ユーザーの発言を書かない)）。
- 承認の後に`## 指摘の重さ`の節を変えたら（指摘を足すときも）、承認し直してもらう。hookはこれを確かめない。人間の承認が要らないPull Requestでは、作業者が付けた重さを誰も確かめない。
- 同じ指摘が繰り返し出たら、元で直す：skill、lintの規則、`AGENTS.md`のどれかに足す。
- **[SECURITY.md](SECURITY.md)が公開しないとする中身を含む指摘は、公開の場に書かない**
  （[#830](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/830)）。中身は、SECURITY.mdのいずれかの節が
  公開しないとするものすべてで、例は「脆弱性の報告」に挙がる項目、「ハードウェア安全報告」の危険な正確なcommand、
  実際の秘密情報である。公開の場は、このrepositoryで誰でも読めるすべての場所で、例はIssueとそのコメント、
  Pull Requestのtitle・本文・行のコメント・review thread、commit message、branch名、repositoryのfileである。
  この箇条は、上の表とほかの節（[自己レビュー](#自己レビュー)、[Merge前の確認](#merge前の確認)など）より先に効く。
  - 本文の`## 指摘の重さ`の節では、その行に「非公開」とだけ書く。reviewerとそのreviewerが付けた重さ、
    作業者が付けた重さ、理由は書かない。
  - 作業者は、中身に重さ（Important／Nit／Pre-existing）を付けて、公開の場の外で所有者に伝える
    （作業セッションでは、セッションの確認の画面で伝える）。実際の秘密情報は、値を書かず、SECURITY.mdの
    「秘密情報の露出」に従う。**扱いのすべて（push、merge、CodeRabbitに依頼する時期、記録を残す場所を含む）は
    所有者が決め、決めるまでそのbranchをpushせず、mergeせず、CodeRabbitにも依頼しない。**
    実際の秘密情報のrevoke・rotateは、ほかの扱いの決定を待たない。資格情報の扱いは[人間の確認](#人間の確認が必要なこと)が
    要るので、作業者はすぐ所有者に伝え、所有者がSECURITY.mdの「秘密情報の露出」に従って行う。残す場所の例は、SECURITY.mdの非公開の報告の場（GitHubのPrivate vulnerability reporting）である。
  - Pre-existingでも、公開の追跡Issueを作らない。公開の行に既に出たthreadは、先に消すか隠すかを所有者が決め
    （commentの削除は[人間の確認](#人間の確認が必要なこと)が要る）、その後で理由を書かずにresolveする。
- **限界（公開の場に書かない箇条）：** 守れるのは指摘の文だけで、pushしたcommitとPull Requestの差分は公開になり、
  差分から中身が分かりうる。所有者が決めるまでは、当たる指摘と関係の無い直しもそのbranchへpushできない。
  CodeRabbitは、依頼すると指摘を自分で公開の行に投稿する。当たる指摘に気づく前の依頼はこの箇条では防げない。隠したcommentは、開けば読める。レビューの範囲`A..B`、「非公開」の行から、
  当たる指摘があったこと自体は分かる。`/code-review`に`--comment`を付けても、hookは止めない。作業セッションは、確認の画面の
  相手が所有者かを確かめられない。外部のcontributorのPull Requestでの経路は決めていない。

レビュー役への指示は[AGENTS.md](AGENTS.md#レビュー役への指示)の「レビュー役への指示」が持つ。

### 慎重に扱う path

次のpathに触れるPull Requestは、CodeRabbitの`full review`の完走と所有者の承認が要る。`gh pr merge`の前に`scripts/hooks/gh_metadata_guard.py`が確かめる。
承認を得たら、本文の全体が`承認 <承認したheadの40桁のSHA>`の1行だけのコメントを残す。承認の記録（承認者・日時など）は、Pull Requestの本文か別のコメントに書く。
**hookが見るのは記録であって、承認そのものではない。**所有者とAIは同じaccountで書くため、書き手で見分けられない。
この一覧とhookの一覧（`REVIEW_TARGET_PREFIXES`・`REVIEW_TARGET_FILES`）は一致させる（`scripts/test_hooks.py`が検査する）。`/`で終わるものはその配下のすべてである。

- CIのworkflow：`.github/workflows/`
- hook：`scripts/hooks/`、`.githooks/`、`.claude/settings.json`、`scripts/review_coverage.py`（hook と CI が共有するレビューの記録の判定）、
  `scripts/lib/publication_guard.py`、`scripts/lib/publish_guards.py`、`scripts/check_publication.py`、`.claude/agents/`
- 指示と規則：`AGENTS.md`、`CLAUDE.md`、`CONTRIBUTING.md`
- 安全・電気・サーボの制限・ピンの割り当て・電源の正本の文書：`docs/governance/hardware-safety-policy.md`、
  `docs/hardware/servo-safety-limits.md`、`docs/hardware/gpio-assignment.md`、`docs/hardware/power-budget.md`
- 基板（KiCadのfile）：`hardware/deskcat.kicad_pcb`、`hardware/deskcat.kicad_sch`、`hardware/deskcat.kicad_pro`、
  `hardware/DeskCat.kicad_sym`、`hardware/DeskCat.pretty/`、`hardware/fp-lib-table`、`hardware/sym-lib-table`
- 配線図、結線表、netlistとその生成の道具：`hardware/overview/`、`hardware/breadboard/`、
  `hardware/breadboard-rebuild/`、`hardware/universal-board/`
- 筐体のモデル（首の隙間、頭の大きさ、線の通り道。頭が胴や線に当たって servo が拘束されるかを決める）：`hardware/enclosure/`
- ピンと安全の強制：`firmware/esp32/src/`
- サーボの制限：`crates/deskcat-core/src/safety/`、`crates/deskcat-core/Cargo.toml`（libm の feature が limiter の計算の経路を決める。#903）
- 通信が切れたときの止め方：`crates/deskcat-core/src/protocol/`、`docs/protocol/esp32-pi-protocol.md`

`hardware/`のうち対象外は次だけである（`scripts/test_hooks.py`が、`hardware/`の追跡fileがすべて上の一覧かこの一覧のどちらかに入ることを検査する）：`hardware/README.md`、`hardware/.gitignore`、`hardware/measurement/`、`hardware/bench-18/`、`hardware/wokwi/`。

### Merge前の確認

**未解決のreview threadを残してmergeしない。**

- base が`develop`では、GitHubが止める。手作業でthreadを数える必要はない。
- base が`main`のPull Requestでは、昇格に限らず、merge前に[preflight](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/.claude/skills/deskcat-preflight/SKILL.md#merge前)で0件を確かめる。管理者は未解決のままでもmergeできるためである。

threadは、直したらcommitのSHAを、直さないなら理由を返信し、レビューした側がその返信を確かめてからresolveする（CodeRabbitには返信で確かめを頼む）。レビューした側が答えないか同意しないthreadは、mergeの問いで名指しして所有者の承認を受けてからresolveする。
SECURITY.mdが公開しないとする中身を含む指摘は、[指摘の重さと扱い](#指摘の重さと扱い)の「公開の場に書かない」の箇条が先に効く。

#### GitHubが強制しないもの

CodeRabbitの自動reviewは行わない。**checkが`pass`でも、説明文が`Review rate limited`（枠切れ）か`Review skipped`（対象の外。既定の状態）なら、reviewは走っていない。**
`Review stopped after lock loss`はcheckが赤くなり、完走していない。merge前にcheckの説明文を読み、`Review completed`のときだけreviewを受けたと書く。

#### 手動で依頼する前に状態を確認する

- 依頼するのは[慎重に扱う path](#慎重に扱う-path)に触れるPull Requestで、PR担当のセッションが`@coderabbitai full review`を投稿する。`review`だけでは、走っていないPRで空振りする。
- **投稿は1時間に1本である。**投稿前に開いている全PRの最新の`@coderabbitai`投稿時刻を確認し、いずれかが1時間以内なら待ち、投稿直前に再確認する。
- **reviewが開始したら依頼は最大1回。**対応commitは自己レビューで見て、投げ直さない。
- `Review rate limited`で開始しなかった投稿と、`Review stopped after lock loss`で完走しなかったreviewは、この1回に数えない。確定したらPMへ知らせ、上の間隔と再確認を満たせば、1回につき1回だけ`full review`を再依頼できる。結果が確定していない間は再依頼しない。
- **[慎重に扱う path](#慎重に扱う-path)に触れる変更は、reviewが完走するまでmergeしない。**

依頼の形は`coderabbit_gate.py`が検査する。
**mergeは所有者が確認の画面で許可する。**`.claude/settings.json`のpermissionsが、ghを直接呼ぶmergeを`ask`にする。別のshellを通す形など当たらない形があり、画面が必ず人に届くことも未確認なので、これを承認の代わりにしない。

#### 昇格Pull Requestでの手動reviewと未解決thread

base が`main`のPull Requestについて定める。3〜5は昇格（headが`develop`）だけに当たり、6は`hotfix/`ではheadをそのbranchにする。

1. 範囲が[慎重に扱う path](#慎重に扱う-path)に触れるときは、手動reviewの対象である。[回数](#手動で依頼する前に状態を確認する)も例外ではない。
2. 未解決threadは[Merge前の確認](#merge前の確認)に従う。
3. 内容への指摘は、Issueを立てて`develop`側のPull Requestで直す（headへ直すと共有branchへの直接pushになる）。本文への指摘は昇格Pull Requestで直す。
4. 範囲が変わっても作り直さず、本文を更新する。増えたcommitは自己レビューで見る。
5. 作るのは、範囲が確定し、3で立てたIssueがすべて`develop`へ入った後である。
6. 作る前に、範囲内commitのclosing keywordを走査する。baseが`main`ではmerge時に発火し、Pull Request本文の確認では検出できない。

```bash
git fetch origin
promotion_head="$(git rev-parse origin/develop)"
python3 scripts/report_promotion_closing_keywords.py --base origin/main --head "$promotion_head"
gh pr view <N> --json headRefOid --jq .headRefOid
```

**作成直後とmergeの直前の2回、`headRefOid`が走査したSHAと同じかを照合する。**headの`develop`は動く。食い違ったらmergeせず、走査からやり直して本文を更新する。

走査で見つけたIssueは、IssueがCLOSEDでも、Issue itemの`Status`を実測する。`Done`でなければmergeの前に`Done`にし、更新できない場合はmergeしない。

### Merge方式

| base | 方式 | 理由 |
|---|---|---|
| `develop` | **squash merge** | 履歴を「1 Issue = 1 commit」に保つ |
| `main` | **squashせず、merge commitにする** | squashすると`develop`側のcommitが`main`の履歴から消え、両branchが別系列になる |

```bash
gh pr merge <N> --squash --subject "<Pull Requestの題名>" --body-file <path> --match-head-commit <headの40桁のSHA>
```

- `--subject`と`--body-file`を明示する。省略すると、検証の経緯がcommitに残らない。
- `--match-head-commit`に、mergeするheadの40桁のSHAを1つ渡す。許可した後にpushされたcommitをmergeさせないためである。
- commit・Pull Request本文・squashの本文にCo-Authored-Byの行を付けない。
- 短いoptionは1つずつ分け、値は空白で区切る。`-`で始まる件名は`--subject=-ab`のように`=`でつなぐ。`-R`（`--repo`）はsubcommandの後ろに置く。外れた形はhookが止める。

squash mergeしたbranchは`git branch -d`が「未merge」と判定する。`git diff <branch> origin/develop`が空であることを確認してから`-D`する。

## hookが止めたとき

hookの一覧は`.claude/settings.json`、何を見て何を見ないかは`scripts/hooks/`の各fileのdocstringが持つ。
**hookを「通った」ことを「正しい」と読まない。**検査できない形がある。

**hookで安全要件を代替しない。**hookが直すのは「忘れる」であって、
[Hardware Safety Policy](docs/governance/hardware-safety-policy.md)が要求する根拠ではない。

### 止まったときにどうするか

**まず、指摘が当たっているかを見る。**当たっていれば、足りないものを足して再実行する。

**誤検知で止まったときは、所有者の承認を得て通す。**解除の手段が無い検査もある（各fileのdocstring）。
`DESKCAT_SKIP_*`の環境変数をcommand行頭に書いても効かない。

## Gitと秘密情報

- `.env`、資格情報、token、秘密鍵をcommitしない。
- commit前にstage対象pathとdiffを確認する。
- build生成物をcommitしない。
- 許可なく第三者参考資料を公開しない。ローカルで提供された参考資料は、再配布が明示的に許可されていない限り公開しない。
- 永続文書に個人のローカルpathを書かない。
- 外部のsource、font、image、design assetの出所とlicenseを確かめる。
- 関係のないfileを整形しない。
- 未使用に見えるという理由だけで不明なfileを削除しない。
- 可能な限り復元可能な操作を使用する。
- 一つのcommitには一つのまとまった目的だけを含める。
- 命令形のsummaryを使用する。
- 指示なしにユーザーのcommitをamendまたはrewriteしない。
- 外部へ書き込む前に正確なremoteとbranchを確認する。

## Security上の報告

脆弱性や秘密情報をpublic Issueで開示しない。[SECURITY.md](SECURITY.md)に従う。
