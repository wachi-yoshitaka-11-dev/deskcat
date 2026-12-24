# GitHub Pages公開

> 方針: [#914](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/914)

GitHub公式のJekyll Pages Actionで公開する。起動条件、権限、Actionの固定commitは[`pages.yml`](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/.github/workflows/pages.yml)、公開対象とlayoutは[`pages/README.md`](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/pages/README.md#公開対象)、`github-pages` environmentの設定は[Repository設定](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/.github/REPOSITORY_SETTINGS.md#pageswiki)が持つ。初回公開とdependency reviewの記録は[固定した版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/818a8c0d5e1ef659640f8c358b3d75f78ba3979c/docs/runbooks/github-pages-publishing.md)、このrunbookの元の説明は[消す直前の版](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/runbooks/github-pages-publishing.md)にある。

## 公開対象

**`docs/`の`.md`は、HTMLに加えて`.md`のままでも配信される。**公開しない内容を`docs/`に置かない。

次は公開しない。

- `.git`、`.github`、local設定、credential
- Software／firmware source
- Build artifactとtool cache
- PDF
- 個人の絶対path
- 再配布権が確認できないimage、font、binary

## ローカルで可能なcheck

`python3`の標準ライブラリだけで、公開sourceの生成・検査と回帰testを行う。

```bash
python3 scripts/prepare_pages.py
python3 scripts/test_pages_guards.py
```

Jekyll buildはGitHub Actionsで行う。`_site/`が生成された後に、次で検査する。

```bash
python3 scripts/validate_pages_output.py --site-root ./_site
```

## 失敗時

- Workflowを成功扱いにしない。
- Pages設定をbranch sourceへ切り替えて迂回しない。
- Actionのmajor tagへ戻して固定を弱めない。
- Deploy済みsiteに公開禁止情報がある場合は、siteを非公開化または安全なversionへ戻す操作を優先し、原因と影響を記録する。
