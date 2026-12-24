# GitHub metadataの操作と読み戻し

規則の正本は[CONTRIBUTINGの起票項目](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md#起票時に設定する項目)と
[PRの手順](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md#pull-request)。
`scripts/github_metadata.py`は既存の認証済み`gh`とPython標準ライブラリを使う。
tokenや認証headerをplan、journal、報告へ保存しない。新規依存・常駐botはない。

検査の対象の表と経路ごとの限界の表は[消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/718fac3deaa07898bdaa6cfa1c7df9d1750bbfcb/docs/runbooks/github-metadata.md)にある。

## 検査の意味

全件監査は**現在値を現行規則へ照合する**。起票当時からの違反とは断定しない。
古い予定は`notice`、確定した不一致は`violation`、値の決定に根拠が要る欠落は`pending`。
`coverage_pending`は本文の意味・当時の担当・Issue実着手日など未検証範囲であり、空の違反一覧と区別する。
`context`の根拠の真偽は機械が認証しない。閉じたIssueのStartが記入済みでも実績である証明にはならない。

## 読み取りと操作

```bash
python3 scripts/github_metadata.py audit --output before.local.json
python3 scripts/github_metadata.py check --number 466
python3 scripts/github_metadata.py check --number 466 --expect update.local.json
python3 scripts/github_metadata.py apply --plan update.local.json --journal update-journal.local.json
python3 scripts/github_metadata.py audit --output after.local.json
```

`audit`と`check`は読み取りだけ。
全件snapshotは同時刻のtransactionではないため、他操作と競合した場合は取り直す。

exit 0は**指定した検査範囲で非noticeの指摘なし**、1はviolation/pendingあり、2は取得・操作・入力失敗。
CIのexit 0はProjects合格ではない。`coverage_pending`があるときは全面準拠と報告しない。

更新plan例（値とsourceは実際の判断に置き換える。例は承認ではない）:

```json
{
  "repo": "wachi-yoshitaka-11-dev/deskcat",
  "kind": "issue",
  "number": 466,
  "source": "対象Issueのユーザー依頼と着手判断へのURL",
  "expected": {"Status": "In Progress", "Target date": "2026-09-30"},
  "context": {"areas": [], "blocked": false, "needs": [], "source": "対象範囲・依存・必要検証の根拠"}
}
```

`expected`には意図して変更・照合するfieldだけを書く。`labels`/`assignees`は正確な集合、
`milestone`は番号（PRから外すならnull）、`state`はopen/closed。
`before`へ同じfieldの監査時実値を渡せば、適用前に他者が変えた値は上書きせず停止する。
初回にbeforeを指定しなければ、その時の実値をjournalへ保存する。再実行でも保持する。
Project所属が無ければ追加するが、既存itemの削除・archive解除・他Projectへの移動はしない。

新規作成は`number`の代わりに`create: {"title": "...", "body": "..."}`を指定する。
PRではさらに明示的な`base`/`head`が必要。baseは作成後にも読み戻す。
bodyは既存templateに従って完成させる。既存hookのtemplate選択・見出し検査を再利用する。
Issue templateの表示名を明示する場合はplanの`template`へ書く。
完全なexpected（label/assignee/Status/両日付、Issueならmilestone）とcontextが必要。
PRのStart dateには`@created`を使える。contextの`related_issues`へ対応Issue番号の配列を
指定すると現在のlabel/assigneeをAPIで照合する。昇格で複数typeになることを拒否しない。
`context.related_issues`を挙げたPRのplanでは、対応Issueから写すlabelは`area:*`・`type:*`・`priority:*`だけであり、`status:*`・`needs:*`は写さず、`context`で明示したときだけ付く。`expected.labels`を書くときは`context`と同じ`status:blocked`・`needs:*`を入れ、一致しなければ書く前に止まる（[#946](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/946)）。体系の外のlabel（GitHubの標準labelなど）も写さず、`labels`を書かない更新ではPRから外れる。
対応Issueや条件付きlabelの意味を本文の正規表現だけから推定しない。

closeは`state: closed`、`Status: Done`、`Target date: @closed`を同じplanへ書く。
DoneはIssueを自動closeし得るため、stateを省いたDone更新は拒否する。
reopenは`state: open`、active Status、新しいTarget dateのplanと新しいjournalを用意する。
再closeは再び`@closed`を使う。日付は操作後のtimestampを読み戻して決める。
PR merge自体は既存の承認と`--subject`／`--body-file`の手順で実施し、その後にcheck/applyで実績を確認する。

## 部分成功・反映待ちからの復旧

create前にmarkerとattemptをjournalへ原子的に保存する。作成成功後は番号を保存し、
Project更新が失敗しても**同じplan・journal**で既存番号から再開する。
create応答を失った場合は全pageからbodyのmarkerを検索する。1件だけなら採用する。
0件または複数なら停止し、もう一度createを送らない。反映待ちか通信前失敗かを機械で断定しない。
後で同じjournalを再実行するか、GitHub上の結果を人が確認して対応する。
journalを捨てて別のcreate planを作る操作、別clone・別journalからの同時起票までは防げない。
指定更新を読み戻したjournal（`updates_verified`）の再実行は読み取りだけにする。
再更新には、新しい番号指定planとjournalを作る。

write成功は合格ではない。最大3回、2秒間隔でread-backし、期待値の不一致が残ればexit 1。
この待ち時間はAPI反映の保証上限ではない。
同一journalへの同時実行はlockで拒否。停止processの確認前にlockを消さない。
GitHubとのcompare-and-swapは無いためread/write間の競合余地は残る。read-backで検出し、
自動rollbackは行わない。Statusとstateへの介入は他担当と同時に行わない。

## CIと強制力

イベントを受けないProject UI変更、無効化したworkflow、GitHubが再イベントを抑止する操作は
継続監視されない。ローカル全件auditで検出する。Issueイベントではdefault branch（`main`）の版の
workflowが動くため、変更はmain昇格後に有効になる。PRイベントではPRのmerge commitの版が動く。

現在の`Verify repository metadata (Projects excluded)`は
baseのSHAのscriptで動き、workflowのfileはPRの版で動く（PRが自分の検査を変えられる）ため、PR headの検証証拠ではない。**そのままrequired checkに
登録しない。**

## 証拠を残す

before/afterの取得時刻、件数、重複処理、修正した番号・field・旧値・新値・根拠、判断待ちと理由、
実行checkと未実行範囲を既存Issue/PRへ保存する。ローカルだけのjournalを引き継ぎの前提にしない。
公開するのは必要なmetadataの差分と非秘密の結果。token・認証header・個人pathは載せない。
新たな台帳やテストIssueを量産せず、失敗・再開は`scripts/test_github_metadata.py`のfixtureで検証する。
