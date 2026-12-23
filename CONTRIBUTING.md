# DeskCatへのcontribution

## 作業開始前

`git fetch origin`し、最新の`origin/develop`を基点にして、そのSHAを記録する。規則は、そのSHAの版の[AGENTS.md](AGENTS.md)とリンク先を読む。公開文書の`blob/main/`のリンクも、そのSHAの同じpathを読む。

正確な部品、関連GPIO、電源、安全値が`TBD`のときはhardware driverへ着手しない。

## 作業の受け渡し

- 次の担当に要ることはIssueかPull Requestに書き、URLを渡す。指示書（`WORK-INSTRUCTIONS-*.md`）はGitに入らないので、唯一の置き場にしない。
- 次を書く。この文書の中身は写さない。
  - 基点：base branch、確かめたcommitの40桁のSHA、日時
  - セッションが走る端末：[Machine Profiles](docs/toolchains/machine-profiles.md)の名前
  - 触ってよい範囲と、触ってはいけないfile・Pull Request
  - 誰の判断か（人間・PM・AI）と、未承認のもの
  - 完了の条件。引き継ぎでは、成果と検証の記録の場所、未実行の確かめ、残件
- 承認するのは人間で、PMではない。PMは承認の出所（承認者・日時・セッション・範囲）を伝え、作業セッションは出所を開いて確かめる。PMの続行の判定やAIの「承認済み」の申告だけで承認済みにしない。
- 縮める作業では、新しい主張を足さず、範囲はリンクで指し、この作業が加えた目的の外の変更はbaseへ戻す。

## Issueの範囲

Issueは一つの目的に絞り、templateの項目（測定可能な受け入れ条件と[作業リスト](#作業リストの決まり)を含む）を書く。無関係なrefactor、新たに見つけた不具合、別実験には別Issueを使う。

### 作業リストの決まり

- 1項目は1つのPull Requestである。Pull Requestを伴わない項目は、結果をIssueのコメントに残してチェックする。
- Pull Requestは、作業リストの項目を埋めるものだけを立て、埋める項目を本文に書く。[Issueが不要なもの](#issueを立てずに直接反映してよい範囲)では「Issueなし：」と理由を書く（節は消さない）。
- 途中で要る作業が見つかったら、先に理由を添えて作業リストに足してから着手する。済んだ作業に合わせて後から足さない。
- mergeした者が、その項目にチェックを付ける。すべて済んでも受け入れ条件が満たされないなら、作業リストを見直す。

### Issueを立てずに直接反映してよい範囲

**repositoryへの変更は必ずPull Requestを通す。**Issueが不要なのは、typo、リンク修正、表記ゆれ、言い回しの修正で**意味を変えないもの**だけである（boardのmetadataの記入漏れはrepositoryの変更ではなく、どちらも不要）。複数のPull Requestに跨るもの、他の作業をblockするもの、迷うものはIssueを立てる。
Issueが不要でも、レビューと承認は変わらない。

## 承認の区分

### AIが個別承認なしで実行できること

依頼されたタスクとリポジトリの範囲内で、次を実行できる。

- リポジトリ内のファイルを読む
- 状態を変更せずGit statusと履歴を確認する
- 既存仕様を整理する
- ローカルの文書と、小さく可逆的なcodeを変更する
- 依頼された動作のtest、format、lint、buildを行う
- 公式資料、log、diff、測定値を分析する
- 自己レビューを済ませて作業用のbranchへpushし、Pull Requestを作り、要る承認がそろえば`develop`へmergeして、結果を報告する。決まりか部品の壊れやすさを変えるもののpush（[承認し直さない直し](#pull-requestのレビュー)を除く）と、forceの付くpushは、先に聞く
- GitHubのcommentを投稿・修正する、Issue／Pull Request本文を修正する、review threadへ返信・resolveする、起票・Pull Request作成の直後または以後にmetadataを設定する（boardの`Status`を`Done`にする操作を除く）

GitHubへの書き込みで個別承認なしに行える操作は上記の列挙に限る。列挙にない操作は人間の確認を要する。

### 人間の確認が必要なこと

- 部品、GPIO、電源、しきい値、機械的制限の最終決定
- 回路変更と初回通電
- 初回サーボ動作と可動域の拡張
- 重要な新規外部依存またはtoolの導入
- 資格情報または秘密鍵の取り扱い
- GitHubのvisibility変更
- 共有branchへのpush、release、deploy、外部公開
- Issueの作成、`main`へのmerge、close、reopen、commentの削除、boardの`Status`を`Done`にする操作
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

### 起票時に設定する項目

titleは概要だけの説明文にし、`[Bug]`のようなprefixや連番のIDを付けない。

| 項目 | 値 |
|---|---|
| milestone | M0〜M7。Issueだけに設定し、Pull Requestには設定しない |
| `type:*`／`priority:*` | それぞれ1つ |
| `area:*` | 対象componentがある場合のみ |
| `status:blocked`／`needs:*` | 該当時のみ。依存未解決、実機証拠（`needs:hardware-test`）、人間の判断（`needs:decision`） |
| assignee | 担当する人。未定なら起票者 |
| project | [`deskcat` board](https://github.com/users/wachi-yoshitaka-11-dev/projects/5)に追加し、`Status`を設定する |
| `Start date`／`Target date` | 着手と完了の予定日（JST）。空欄にしない。変わったら更新する |

Issueのclose後は、close実施者が`Start date`を着手日、`Target date`をclose日にする。日付の更新のためにCIへ長期secretを置かない。
作成・更新・close・reopenの後は、[metadata操作手順](docs/runbooks/github-metadata.md)で実値を読み戻す。

## Branches

`main`は安定版とPagesの公開元、`develop`は通常開発の統合先で、この2つが共有branchである。他者がpullした可能性のあるbranchと、迷うものも共有として扱う。
Issue branchは最新の`develop`から作り、Pull Requestのbaseも`develop`にする。Releaseかmilestoneの基準を満たしたら`develop`から`main`へPull Requestする。`hotfix/`だけは`main`から作り、同じ修正を直ちに`develop`にも入れる。
branch名は`<種類>/<issue>-<short-name>`（`feature`・`fix`・`docs`・`chore`・`experiment`・`hotfix`）を推奨し、一つのIssueに絞る。

## 実装

[AGENTS.md](AGENTS.md#変更規則)の「変更規則」に加えて、次に従う。

- buffer、queue、retry、timeout、入力sizeに上限を設ける。
- 可能であれば、先に失敗するtestを追加または更新する。
- device register、CRC、calibration、変換処理はadapter内に閉じ込める。
- 共有busごとにownerとlocking規則を定め、初期化の依存関係を明示する。
- ISRで行ってよいのは、発生源の特定とclear、最小限のdataまたはtimestampの取得、queue・task・flagへの通知、overflow counterの増加だけである。

### Rust

- 依存とtoolchainのversionの互換性を現在の公式文書で確認し、applicationのlockfileを維持する。
- 保守対象のコードではwarningをfailureとして扱う。
- 単位、ID、状態、検証済みの値を型で区別する。
- real-timeまたは長時間動作するpathでは、上限のないallocationを避ける。

## 検証マトリクス

commandは[検証済みコマンド](docs/toolchains/verified-commands.md)が持つ。

| 変更種別 | 最低限のcheck |
|---|---|
| Markdownのみ | 構造、リンク、参照path、整合性 |
| 純粋なRust logic | format、lint、unit test |
| Protocol | 上に加えて、境界値、不正入力、互換性test |
| ESP32設定 | buildと文書化されたハードウェアreview |
| Driver | host logic test、ESP32 build、独立したdevice test |
| Integration | component regression、組み合わせtest、counterとlog |
| Release | clean build、final profile、受け入れtest、fault test |
| Servo | [Hardware Safety Policy](docs/governance/hardware-safety-policy.md#9-サーボの変更の最低限のcheck)の9節 |

未実行のcheckが受け入れ条件ならIssueをopenのままにする。

## ハードウェア実験

初回通電、初回サーボ動作、動作範囲拡張、電源・GPIO変更後のtestでは、人間がactuator電源を切れる状態にする。faultとreset reasonも記録する。

**配線を変えたら、同じPull Requestでブレッドボード配線図も更新する**（作り方は`hardware/README.md`）。CIは生成物と写しの一致だけを検査する。現物の配線との照合は人が行う。

## 文書

- 仕様、手順、受け入れ条件を変えたら、正本の文書も更新する。同じ値や決まりを2か所に書かず、正本へリンクする。
- 複数componentに影響する判断、戻すコストが高い判断、慣例を定める判断は、label `type:decision` のIssueに書いてcloseする。
- TBD変更では[状態変更時の参照確認](docs/hardware/tbd-register.md#状態変更時の参照確認)を行う。

### 文書言語

文書とtemplateの本文は日本語で書く。ファイル名、コード、command、label、API名、公式名称、状態の語（`Active`、`TBD`等）、引用するログは原文のままにする。

## Pull request

本文は`.github/pull_request_template.md`に従う。作成直後に、対応するIssueと同じassigneeと`type:*`・`priority:*`・`area:*`のlabelを設定し、boardへ追加して`Status`と日付を設定し、読み戻す。

- `area:*`は、Pull Requestでは必須である。Issueに無ければ、変えたfileのcomponentのlabel（無ければ`area:docs`）をPull Requestにだけ付け、`scripts/github_metadata.py`のplanに`related_issues`を書かない。
- `status:blocked`／`needs:*`は写さず、そのPull Requestに当てはまるときだけ付ける。
- `Start date`は作成日で、変えない。`Target date`はmergeを見込む日で、mergeかcloseの後に実施者が実績日へ直す。reopenしたら新しい見込み日へ戻す。

### 関連Issueの書き方

- Issueの作業を終えるもの（base `develop`）は`Closes #N`、途中の項目を埋めるものは`Refs: #N`を使う。`main`への昇格では`Closes`を使わない（GitHubの自動closeが働く）。
- **`develop`へのmergeだけではIssueはcloseされない。**作業を終えるPull Requestのmerge後に、Issue itemの`Status`を`Done`にする（boardがcloseする）。
- **closeの前に、受け入れ条件を1つずつ照合し、満たしたものをチェックする。**満たせない項目があればopenのまま残りを書く。方針として閉じるときだけ`gh issue close --reason "not planned" --comment <理由>`を使う。
- **`Refs: #N`だけのものをmergeしたら、mergeした者がIssueへ、済んだこと、残り（無ければ「残り無し」）、Pull Requestとcommitを1コメントで書く。**満たしたと確かめた受け入れ条件だけにチェックを付ける。

### 自己レビュー

Pull Requestを作る前に、作業者が次を行う。

- 変更は小さく保つ。build・test・lintを走らせ、出力をPull Request本文に示す。
- commitし、`git status --porcelain --untracked-files=all`が空であることを確かめてから、`/code-review`で差分をレビューする。
- `/code-review`には、effortを毎回指定し、`--max-findings all`を付ける。安全・電気・サーボの制限・配線図と基板の変更は`high`にする。
- 1巡は、レビューを1回走らせ、その指摘を直すまでとする。差分の全体を見るのは最初の1巡で、次の巡からは直した分だけを見る。全体を見直すのは、上の`high`にする変更だけでよい。3巡で収まらなければ、直し方そのものを見直す。
- `/security-review`も走らせる。`main`との差分を見るので、このPull Requestの外の指摘はPre-existingとして扱う。

**レビューの記録は、最後のcommitまで途切れずにつなぐ。**`gh pr merge`の前にhookが、CIでは本文の範囲だけを、確かめる。数え方と限界は`scripts/review_coverage.py`のdocstringが持つ。

- `/code-review`はsubagent（fork）の中で、範囲`A..B`を1つだけ渡して走らせる。Aは前の記録の終わりのSHA（初回はbaseとのmerge-base）、BはHEADである。引数のほかの依頼の文は届かない。
- 乗せ直した後（`develop`のmergeも同じ）は、新しいmerge-baseからheadまでを1回走らせる（巡に数えない）。
- 記録はcloneごとにある。レビューしたcloneでmergeする。
- ターミナルのセッションは`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1`を付けて起動する。
- 本文の`<!-- review-ranges -->`と`<!-- /review-ranges -->`の間に、範囲を40桁のSHAの`A..B`（backtickで囲む）ですべて書く。
- 昇格では、範囲の各commitが`develop`へmerge済みのPull Requestのsquashのcommitかを見る。Pull Requestを通らずに入ったcommitには、`<sha>^..<sha>`を含み、昇格の範囲のcommitで終わる記録が要る。

### Pull Requestのレビュー

- **CIが通らない間と、指摘が未解決の間はmergeしない。**requiredでないcheckも、赤のままmergeしない。
- **すべてのPull Requestで、Claudeのレビューを走らせる。**`/code-review`に`--comment`を付けない（公開しない中身を含む指摘も、作業者が見る前に公開の行に投稿するため）。
- **人間の承認は、作った人ではなく変更の中身で決める。**
  - [慎重に扱う path](#慎重に扱う-path)：必ず所有者が承認する。加えてCodeRabbitの`full review`が要る。
  - `AGENTS.md`、`CLAUDE.md`、`CONTRIBUTING.md`、`SECURITY.md`、`.claude/`、`scripts/hooks/`、`.githooks/`、`scripts/lib/`、`scripts/check_publication.py`、`scripts/precommit_lint.py`、`scripts/review_coverage.py`：版ごとに所有者が承認する。次の文書だけの変更の扱いも、下の例外も当てない。
  - それ以外の、文書や言葉だけの変更：自動のレビューとセキュリティの確認が通れば要らない。
  - それ以外：所有者が承認する。AIに作らせたPull Requestでは、作らせた人が承認する。
- AIの承認は人間の承認に数えない。**承認は、そのcommitにだけ効く。**新しいcommitが入ったら承認し直す。承認するcommitのSHAを書いたPull Requestのコメントで残す。
  - **例外：**所有者の承認の後に、指摘を小さく直したcommitは、次の全部を満たせば承認し直さない（[人間の確認が必要なこと](#人間の確認が必要なこと)に当たる直しを除く）：決まり・値・止める条件・動きの守りを緩めていない、直した分のレビューに残る指摘が無い、直した本人でない側（AIでもよいが、直したセッションのsubagentは数えない）が差分を読み、守りを緩めていないことに同意した。承認の記録に、所有者が承認したhead、直した範囲`A..B`、同意した側と日時を書く。
- 人間が見るもの：作るべきかどうか、後の作りを決める設計、示された証拠。検査が何を見逃し得るか言えないときは、すぐ承認せず、しっかりしたレビューを求める。

#### 指摘の重さと扱い

| 重さ | 意味 | 扱い |
|---|---|---|
| Important | mergeの前に直すべき誤り | 直す。指摘が誤りなら、理由を書く |
| Nit | 小さな問題。止めない | 直すか、理由を書く |
| Pre-existing | このPull Requestが持ち込んだのではない誤り | ここでは直さず、追跡Issueを作るか似たIssueへ足し、番号を書く。安全・電気・サーボの制限・配線図と基板に関わるものは`priority:high`にし、その作業リストより先に着手する |

- 重さは作業者が付ける。承認が要るPull Requestでは、承認する人が重さを確かめる。
- AIの指摘は、コード、公式文書、test、測定のいずれかで裏付けられるまでは仮説として扱う。
- **すべての指摘を、本文の`## 指摘の重さ`の節に1件1行で書く。**指摘、reviewerとその付けた重さ（無ければ「なし」）、作業者が付けた重さ、Important以外にした理由、直さなかった理由を書く。無ければ「指摘なし」と書く。`<details>`で畳むなら、見出しは外に置く。
- 承認の後にこの節を変えたら、承認し直してもらう（上の例外で直した指摘の行を除く）。
- 同じ指摘が繰り返し出たら、skill、lintの規則、`AGENTS.md`のどれかで元を直す。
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
- **限界：** 人間の承認が要らないPull Requestでは、作業者が付けた重さを誰も確かめない。「非公開」の行は、承認する人も確かめられない。
- **限界（公開の場に書かない箇条）：** 守れるのは指摘の文だけで、pushしたcommitとPull Requestの差分は公開になり、
  差分から中身が分かりうる。所有者が決めるまでは、当たる指摘と関係の無い直しもそのbranchへpushできない。
  CodeRabbitは、依頼すると指摘を自分で公開の行に投稿する。当たる指摘に気づく前の依頼はこの箇条では防げない。隠したcommentは、開けば読める。レビューの範囲`A..B`、「非公開」の行から、
  当たる指摘があったこと自体は分かる。`/code-review`に`--comment`を付けても、hookは止めない。作業セッションは、確認の画面の
  相手が所有者かを確かめられない。外部のcontributorのPull Requestでの経路は決めていない。

### 慎重に扱う path

次のpathに触れるPull Requestは、CodeRabbitの`full review`の完走（どれか1つのcommitで）と所有者の承認が要る。承認を得たら、本文の全体が`承認 <mergeするheadの40桁のSHA>`の1行だけのコメントを残し（上の例外でも）、承認の記録は別に書く。`gh pr merge`の前にhookが確かめるのは記録だけで、承認そのものではない。
この一覧とhookの一覧は一致させる（`scripts/test_hooks.py`が検査する）。`/`で終わるものはその配下のすべてである。

- CIのworkflow：`.github/workflows/`
- hook：`scripts/hooks/`、`.githooks/`、`.claude/settings.json`、`scripts/review_coverage.py`、
  `scripts/lib/publication_guard.py`、`scripts/lib/publish_guards.py`、`scripts/check_publication.py`、`.claude/agents/`
- 指示と規則：`AGENTS.md`、`CLAUDE.md`、`CONTRIBUTING.md`
- 安全・電気・サーボの制限・ピンの割り当て・電源の正本の文書：`docs/governance/hardware-safety-policy.md`、
  `docs/hardware/servo-safety-limits.md`、`docs/hardware/gpio-assignment.md`、`docs/hardware/power-budget.md`
- 基板（KiCadのfile）：`hardware/deskcat.kicad_pcb`、`hardware/deskcat.kicad_sch`、`hardware/deskcat.kicad_pro`、
  `hardware/DeskCat.kicad_sym`、`hardware/DeskCat.pretty/`、`hardware/fp-lib-table`、`hardware/sym-lib-table`
- 配線図、結線表、netlistとその生成の道具：`hardware/overview/`、`hardware/breadboard/`、
  `hardware/breadboard-rebuild/`、`hardware/universal-board/`
- 筐体のモデル（頭が胴や線に当たって servo が拘束されるかを決める）：`hardware/enclosure/`
- ピンと安全の強制：`firmware/esp32/src/`
- サーボの制限：`crates/deskcat-core/src/safety/`、`crates/deskcat-core/Cargo.toml`（libm の feature が limiter の計算の経路を決める。#903）
- 通信が切れたときの止め方：`crates/deskcat-core/src/protocol/`、`docs/protocol/esp32-pi-protocol.md`

`hardware/`のうち対象外は次だけである：`hardware/README.md`、`hardware/.gitignore`、`hardware/measurement/`、`hardware/bench-18/`、`hardware/wokwi/`。

### Merge前の確認

**未解決のreview threadを残してmergeしない。**base が`main`では管理者が未解決のままmergeできるので、deskcat-preflightの「merge前」で0件を確かめる。

threadは、直したらcommitのSHAを、直さないなら理由を返信し、レビューした側がその返信を確かめてからresolveする（CodeRabbitには返信で確かめを頼む）。レビューした側が答えないか同意しないthreadは、名指しして所有者の承認を受けてからresolveする。

#### GitHubが強制しないもの

**CodeRabbitのcheckは`pass`でも、説明文が`Review rate limited`（枠切れ）か`Review skipped`（対象の外）ならreviewは走っていない。**「受けた」と書かず、2つを区別して書く。`Review stopped after lock loss`も完走していない。merge前に説明文を読み、知らない文言は推測しない。

#### 手動で依頼する前に状態を確認する

PR担当のセッションが、[慎重に扱う path](#慎重に扱う-path)に触れるPull Requestだけに`@coderabbitai full review`を投稿する。形は`coderabbit_gate.py`が検査する。

- **投稿は1時間に1本である。**開いている全PRの最新の`@coderabbitai`投稿時刻を投稿の直前に確認し、1時間以内のものがあれば待つ。
- **reviewが開始したら依頼は最大1回。**対応commitは自己レビューで見て、投げ直さない。
- `Review rate limited`か`Review stopped after lock loss`と確定したものは1回に数えない。PMへ知らせ、上の間隔を守って、そのつど1回だけ再依頼できる。

#### 昇格Pull Requestでの手動reviewと未解決thread

1. 慎重に扱うpathに触れるときの手動reviewと回数は、昇格でも同じである。
2. 内容への指摘は、Issueを立てて`develop`側のPull Requestで直す（headへ直すと共有branchへの直接pushになる）。本文への指摘は昇格Pull Requestで直す。
3. 作るのは、範囲が確定し、2のIssueがすべて`develop`へ入った後である。範囲が変わっても作り直さず、本文を更新する。増えたcommitは自己レビューで見る。
4. base が`main`のPull Requestでは、作る前に範囲内commitのclosing keywordを走査する（`hotfix/`ではheadをそのbranchにする）。

```bash
git fetch origin
promotion_head="$(git rev-parse origin/develop)"
python3 scripts/report_promotion_closing_keywords.py --base origin/main --head "$promotion_head"
gh pr view <N> --json headRefOid --jq .headRefOid
```

**作成直後とmergeの直前の2回、`headRefOid`が走査したSHAと同じかを照合する。**食い違ったらmergeせず、走査からやり直す。
走査で見つけたIssueは、CLOSEDでもIssue itemの`Status`を実測し、`Done`でなければmergeの前に`Done`にする。更新できない場合はmergeしない。

### Merge方式

`develop`へは**squash merge**（1 Issue = 1 commit）、`main`へは**squashせずmerge commit**にする（squashすると両branchが別系列になる）。mergeの前の確認の画面は、別のshellを通す形、fileから読ませたquery、GitHubの画面からのmergeには出ず、必ず人に届くとは確かめていない。画面を避けるために、これらの経路を使わない。

```bash
gh pr merge <N> --squash --subject "<Pull Requestの題名>" --body-file <path> --match-head-commit <headの40桁のSHA>
```

- `--subject`・`--body-file`・`--match-head-commit`は省かない。短いoptionは1つずつ分け、`-`で始まる件名は`--subject=-ab`とし、`-R`はsubcommandの後ろに置く。
- commit・Pull Request本文・squashの本文にCo-Authored-Byの行を付けない。
- squash mergeしたbranchは、`git diff <branch> origin/develop`が空であることを確認してから`-D`する。

### 止まったときにどうするか

hookに止められたら、まず指摘が当たっているかを見て、足りないものを足す。**誤検知なら、所有者の承認を得て通す。**`DESKCAT_SKIP_*`をcommand行頭に書いても効かない。見る範囲は各hookのdocstringが持つ。
**hookを「通った」ことを「正しい」と読まない。hookで安全要件を代替しない。**

## Gitと秘密情報

- `.env`、資格情報、token、秘密鍵、ローカル設定、build生成物をcommitしない。
- commit前にstage対象pathとdiffを、外部へ書き込む前に正確なremoteとbranchを確認する。
- 第三者の参考資料は、ローカルで提供されたものも、再配布が明示的に許可されていない限り公開しない。
- 永続文書に個人のローカルpathを書かない。
- 外部のsource、font、image、design assetの出所とlicenseを確かめる。
- 未使用に見えるという理由だけで不明なfileを削除しない。
- 可能な限り復元可能な操作を使い、指示なしにユーザーのcommitをamendまたはrewriteしない。
- 脆弱性や秘密情報をpublic Issueで開示しない。[SECURITY.md](SECURITY.md)に従う。
