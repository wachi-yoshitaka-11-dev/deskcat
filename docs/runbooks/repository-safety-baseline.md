# Repository Safety Baseline

> 日付つきの確認の記録と訂正の記録は[消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/718fac3deaa07898bdaa6cfa1c7df9d1750bbfcb/docs/runbooks/repository-safety-baseline.md)にある。

## 確認済み状態

Marker scanは基本的な予防策であり、任意の内容にsecretがないことの証明ではない。外部公開の前には、毎回staged changeをreviewする。

GitHubのpush protectionは、**検知を保証しない**。2026-07-29のread-back結果は次のとおりである。
このread-backで確認できるのは**repository levelの設定だけ**であり、
organization／enterprise levelのcustom patternは未確認である（`TBD`）。

```text
secret_scanning                        enabled
secret_scanning_push_protection        enabled
secret_scanning_non_provider_patterns  disabled
secret_scanning_validity_checks        disabled
```

`secret_scanning_non_provider_patterns`は**repository levelで無効**である。
このread-backだけでは、Wi-Fi PSK、社内APIのendpoint、独自形式の鍵といった
特定のsecret形式が**検知対象外だとは判断しない**。organization／enterprise levelの
custom patternが有効であれば検知されうるが、その有無をこのrepositoryのAPIからは
確認できないためである。provider patternの対象範囲もGitHub側の更新で変わりうる。

より広い主張を記録する前に、
権限のあるscopeでorganization／enterprise levelのcustom patternをread-backする。

custom patternはrepository、organization、enterpriseのいずれでも定義でき、
それぞれpush protectionを個別に有効化できる。2026-08-01時点で
`GET /repos/{owner}/{repo}/secret-scanning/custom-patterns`は
`404 Feature not available in this repository`を返し、repository levelの
custom patternは利用できない。organizationとenterprise levelの定義有無は
このrepositoryのAPIからは確認できず、未確認である。

したがって`.gitignore`とstaged diffのreviewを省略しない。
検知pattern構成を変更した場合は、この記録を更新する。

端末名、個人path、token、shell履歴は記録しない。

## 公開ポリシー

- 規則は[承認の区分](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md#承認の区分)と[Gitと秘密情報](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md#gitと秘密情報)が持つ。
- `.env`、資格情報、key、token、ローカルのsecretをcommitしない。
- Commit前とpush前にstaged file一覧をreviewする。

## GitHub認証

認証状態は期限切れまたは失効する可能性がある。以後のGitHub書き込み前に毎回確認する。Tokenをproject file、文書、command引数、logへ記載しない。
