# GitHub Pages公開

> 初回公開: [初回公開後の確認と初回公開の検証記録（2026-07-28、固定した版）](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/818a8c0d5e1ef659640f8c358b3d75f78ba3979c/docs/runbooks/github-pages-publishing.md#初回公開後の確認)
> 対象Issue: [#26](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/26)
> 方針: [#914](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/914)

## 目的

RootのMarkdownと`docs/`を正本として維持し、公開対象だけをGitHub Pagesへ再現可能かつ最小権限で公開する。

## 採用方式

GitHub公式のJekyll Pages Actionを使用する。

- この端末へRuby、Jekyll、Bundlerを導入しない。
- `scripts/prepare_pages.py`で公開対象を`.pages-src/`へwhitelist copyする。
- GitHub Actions上でJekyll buildを実行する。
- `scripts/validate_pages_output.py`で必須page、local link、公開禁止patternを検査する。
- Pull Requestではbuildと検査だけを行い、artifactをdeployしない。
- `main`で成功した場合だけ`github-pages` environmentへdeployする。

Actionの固定commitは[`pages.yml`](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/.github/workflows/pages.yml)、theme宣言とlayoutは[`pages/README.md`](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/pages/README.md#layoutとstylesheet)を参照する。2026-07-28の[dependency review（Actionとthemeのlicenseの確認）](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/818a8c0d5e1ef659640f8c358b3d75f78ba3979c/docs/runbooks/github-pages-publishing.md#dependency-review)と[検討した代替](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/818a8c0d5e1ef659640f8c358b3d75f78ba3979c/docs/runbooks/github-pages-publishing.md#検討した代替)は、固定した版にある。

自前layoutが読み込む外部fontは次の1件である。

| Font | 取得元 | License | 用途 |
|---|---|---|---|
| M PLUS Rounded 1c | Google Fonts（`fonts.googleapis.com`／`fonts.gstatic.com`） | SIL OFL 1.1 | 和文・欧文の本文と見出し |

repositoryへfont fileを同梱せず、`<link>`で取得する。Cayman由来のOpen Sansを同じ経路で取得していたため、**通信先hostは増えない。**代替は、外部fontを使わずOSのUI fontへ落とすことである。日本語の丸ゴシックはOSによって存在しないため、見た目が端末ごとに変わることを受け入れる場合に選ぶ。

## 公開対象

公開対象は[`pages/README.md`の公開対象](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/pages/README.md#公開対象)を参照する。

### 生成siteに含まれるもの

Jekyllは`.md`をHTMLへ変換するだけでなく、**`.md`自体も`_site/`へ複製する**。
公開siteでは両方が配信される。

```text
GET /deskcat/docs/protocol/esp32-pi-protocol.html  -> HTTP 200 (text/html)
GET /deskcat/docs/protocol/esp32-pi-protocol.md    -> HTTP 200 (text/markdown)
```

内容はHTML版と同一の公開文書であり、`.md`はsecret／個人pathのscan対象でもある。
公開してよいものだけが`.pages-src/`へ入るため、これ自体は公開境界の問題ではない。
ただし**公開surfaceは想定の倍になる**ため、非公開にしたい内容を`docs/`へ置かない前提は
HTMLだけを見て判断しない。

なお`validate_pages_output.py`は`.md`への**link**を`Unconverted Markdown link`として
拒否する。生成siteでのnavigationはHTML側へ向ける、という規則であり、`.md`が配信されて
いること自体とは別の話である。

`_site/`の実際の内訳は、Pages CIのlogに毎回出る（`EXTENSIONS=`）。

`pages/assets/`と`pages/_layouts/`で`prepare_pages.py`が失敗として扱う条件は、`prepare_pages.py`と[`pages/README.md`の公開対象](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/pages/README.md#公開対象)を参照する。

回帰testは`scripts/test_pages_guards.py`にあり、Pages workflowで実行する。追加toolは不要である。

```bash
python3 scripts/test_pages_guards.py
```

`pages/assets/css/style.scss`はthemeのSCSSを読み込まず、Sassのcompileはこの端末では実行できず、GitHub ActionsのPR buildが唯一の検証経路である。**layoutを変更したときは、CIで数往復する前提を置く。**この端末でできるのは、layoutのliquidを展開した静的mockupをbrowserで確認することまでである。

`validate_pages_output.py`は生成CSSについて次を検査する（[#914](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/914)）。

- Cayman固有の識別子が含まれない（theme SCSSを再びimportしたことの目印）
- `url(...)`のtargetが、HTMLの`href`／`src`と同じ規則で解決する。`data:`と`javascript:`は拒否する

`url(...)`の検査が要るのは、`mask-image`でassetを参照する構成ではpath誤りが静かに404になるためである。

次は公開しない。

- `.git`、`.github`、local設定、credential
- Software／firmware source
- Build artifactとtool cache
- PDF
- 個人の絶対path
- 再配布権が確認できないimage、font、binary

## Workflow

起動条件とjobごとの権限は[`pages.yml`](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/.github/workflows/pages.yml)、`github-pages` environmentの設定は[Repository設定](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/.github/REPOSITORY_SETTINGS.md#pageswiki)を参照する。

## ローカルで可能なcheck

Docs / Review端末では追加toolを導入せず、`python3`の標準ライブラリだけで公開sourceを生成・検査する。

```bash
python3 scripts/prepare_pages.py
```

期待する結果:

```text
PAGES_SOURCE=.pages-src
FILES=<count> MARKDOWN=<count> DOCS_COPIED=<count> DOCS_SKIPPED=<count>
```

Jekyll buildはこの端末では未実施である。GitHub Actionsで`_site/`が生成された後、次を実行する。

```bash
python3 scripts/validate_pages_output.py --site-root ./_site
```

## 失敗時

- Workflowを成功扱いにしない。
- Pages設定をbranch sourceへ切り替えて迂回しない。
- Logとartifact生成段階を確認し、#26へ記録する。
- Actionのmajor tagへ戻して固定を弱めない。
- Deploy済みsiteに公開禁止情報がある場合は、siteを非公開化または安全なversionへ戻す操作を優先し、原因と影響を記録する。

## 公式資料

- [Using custom workflows with GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages)
- [About GitHub Pages and Jekyll](https://docs.github.com/en/pages/setting-up-a-github-pages-site-with-jekyll/about-github-pages-and-jekyll)
- [Adding a theme to your GitHub Pages site using Jekyll](https://docs.github.com/en/pages/setting-up-a-github-pages-site-with-jekyll/adding-a-theme-to-your-github-pages-site-using-jekyll)
- [Deploy Pages Action](https://github.com/actions/deploy-pages)
