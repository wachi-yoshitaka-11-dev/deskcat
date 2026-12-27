# GitHub Pages公開

> 方針: [#914](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/914)

GitHub公式のJekyll Pages Actionで公開する。起動条件、権限、Actionの固定commitは[`pages.yml`](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/.github/workflows/pages.yml)、公開対象とlayoutは[`pages/README.md`](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/pages/README.md#公開対象)、`github-pages` environmentの設定は[Repository設定](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/.github/REPOSITORY_SETTINGS.md#pageswiki)が持つ。

## 公開対象

**`docs/`の`.md`は、HTMLに加えて`.md`のままでも配信される。**公開しない内容を`docs/`に置かない。

次は公開しない。

- `.git`、`.github`、local設定、credential
- Software／firmware source
- Build artifactとtool cache
- PDF
- 個人の絶対path

## ローカルで可能なcheck

公開sourceの生成・検査と回帰testは、[`scripts/README.md`](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/scripts/README.md#実行環境の前提)が持つ。

Jekyll buildはGitHub Actionsで行う。`_site/`が生成された後に、次で検査する。

```bash
python3 scripts/validate_pages_output.py --site-root ./_site
```

## 失敗時

- Workflowを成功扱いにしない。
- Pages設定をbranch sourceへ切り替えて迂回しない。
- Actionのmajor tagへ戻して固定を弱めない。
- Deploy済みsiteに公開禁止情報がある場合は、siteを非公開化または安全なversionへ戻す操作を優先し、原因と影響を記録する。
