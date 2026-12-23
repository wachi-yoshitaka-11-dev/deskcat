# GitHub metadataの操作と読み戻し

規則の正本は[CONTRIBUTINGの起票項目](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#起票時に設定する項目)と
[PRの手順](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#pull-request)。
`scripts/github_metadata.py`は既存の認証済み`gh`を使う。tokenや認証headerをplan、journal、報告へ保存しない。
検査の対象の表と経路ごとの限界の表は[消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/718fac3deaa07898bdaa6cfa1c7df9d1750bbfcb/docs/runbooks/github-metadata.md)にある。

## 読み取りと操作

```bash
python3 scripts/github_metadata.py audit --output before.local.json
python3 scripts/github_metadata.py check --number 466
python3 scripts/github_metadata.py check --number 466 --expect update.local.json
python3 scripts/github_metadata.py apply --plan update.local.json --journal update-journal.local.json
```

`audit`と`check`は読み取りだけで、現在値を現行規則へ照合する。`violation`は確定した不一致、`pending`は値の決定に根拠が要る欠落、`notice`は古い予定である。
exit 0は指定した範囲で非noticeの指摘なし、1はviolation/pendingあり、2は取得・操作・入力失敗。
`coverage_pending`は未検証の範囲（本文の意味、Issueの実着手日など）で、あるときは全面準拠と報告しない。CIのexit 0はProjectsの合格ではない。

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

- `expected`には変更・照合するfieldだけを書く。`labels`/`assignees`は正確な集合、`milestone`は番号（PRから外すならnull）、`state`はopen/closed。
- `before`へ監査時の実値を渡せば、適用前に他者が変えた値は上書きせず停止する。渡さなければ、初回の実値をjournalへ保存する。
- Project所属が無ければ追加する。既存itemの削除・archive解除・他Projectへの移動はしない。
- 新規作成は`number`の代わりに`create: {"title": "...", "body": "..."}`を指定する。PRでは`base`/`head`も要る。bodyはtemplateに従って完成させる（Issue templateの表示名は`template`へ書ける）。完全な`expected`（label/assignee/Status/両日付、Issueならmilestone）と`context`が要る。
- PRのStart dateには`@created`を使える。`context.related_issues`へ対応Issueの番号の配列を書くと、`expected`の`labels`（`area:*`・`type:*`・`priority:*`）と`assignees`を照合し、違えば止まる。`expected`で省いたものは、対応Issueの値でPRの集合を置き換える（体系の外のlabelと、`context`に無い`status:*`・`needs:*`は外れる）。`status:blocked`・`needs:*`は`context`に書き、`expected.labels`も書くときはそこにも同じものを入れる。
- closeは`state: closed`、`Status: Done`、`Target date: @closed`を同じplanへ書く（stateを省いたDoneは拒否する）。reopenは`state: open`、active Status、新しいTarget dateのplanと新しいjournalを使う。
- PRのmergeはこのscriptで行わない。merge後にcheck/applyで実績を確認する。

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

- Project UIの変更など、イベントを受けない操作は監視されない。ローカルの全件auditで検出する。
- Issueイベントでは`main`の版のworkflowが動く。PRイベントではworkflowのfileはPRの版、scriptはbaseの版で動く（PRが自分の検査を変えられる）。**そのため、このcheckをrequiredに登録しない。**

公開するのは必要なmetadataの差分と非秘密の結果だけにする。token・認証header・個人pathは載せない。
新たな台帳やテストIssueを量産せず、失敗・再開は`scripts/test_github_metadata.py`のfixtureで検証する。
