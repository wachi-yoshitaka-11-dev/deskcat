# GitHub metadataの操作と読み戻し

規則の正本は[CONTRIBUTINGの起票項目](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#起票時に設定する項目)と
[PRの手順](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#pull-request)。
`scripts/github_metadata.py`は既存の認証済み`gh`を使う。tokenや認証headerをplan、journal、報告へ保存しない。
使い方、planの書き方、終了code、途中で止まったときの復旧は、`python3 scripts/github_metadata.py --help`が持つ。

## CIと強制力

- Project UIの変更など、イベントを受けない操作は監視されない。ローカルの全件auditで検出する。
- Issueイベントでは`main`の版のworkflowが動く。PRは自分の検査を変えられる（理由は`metadata-audit.yml`の冒頭）。**そのため、このcheckをrequiredに登録しない。**

公開するのは必要なmetadataの差分と非秘密の結果だけにする。token・認証header・個人pathは載せない。
新たな台帳やテストIssueを量産せず、失敗・再開は`scripts/test_github_metadata.py`のfixtureで検証する。
