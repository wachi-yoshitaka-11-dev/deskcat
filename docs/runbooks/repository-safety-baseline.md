# Repository Safety Baseline

## 確認済み状態

GitHubのpush protectionは、**検知を保証しない**。2026-07-29のread-back結果（repository levelの設定だけ）は次のとおりである。

```text
secret_scanning                        enabled
secret_scanning_push_protection        enabled
secret_scanning_non_provider_patterns  disabled
secret_scanning_validity_checks        disabled
```

- organization／enterprise levelのcustom patternは未確認である（`TBD`。このrepositoryのAPIからは確認できない）。そのため、Wi-Fi PSK、社内APIのendpoint、独自形式の鍵が検知対象かは判断しない。provider patternの対象範囲もGitHub側の更新で変わりうる。より広い主張を記録する前に、権限のあるscopeでread-backする。
- repository levelのcustom patternは利用できない（2026-08-01、`GET /repos/{owner}/{repo}/secret-scanning/custom-patterns`が`404 Feature not available in this repository`を返した）。custom patternはrepository、organization、enterpriseのいずれでも定義でき、それぞれpush protectionを個別に有効化できる。

したがって`.gitignore`とstaged diffのreviewを省略しない。検知pattern構成を変更した場合は、この記録を更新する。
端末名、個人path、token、shell履歴は記録しない。

## 公開ポリシー

規則は[承認の区分](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#承認の区分)と[Gitと秘密情報](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#gitと秘密情報)が持つ。

## GitHub認証

認証状態は期限切れまたは失効する可能性がある。以後のGitHub書き込み前に毎回確認する。Tokenをproject file、文書、command引数、logへ記載しない。
