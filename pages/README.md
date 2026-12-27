# GitHub Pages source

GitHub Pages固有の入口、Jekyll設定、404 page、layout、page表示用assetだけを置く。
技術文書の正本はrootのMarkdownと`docs/`である。Pages用に技術仕様、設計値、決定、runbook、hardware値、進捗、live statusを複製せず、正本かGitHub Issuesへlinkする。
方針は[#914](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/914)、起動条件、権限、Actionの固定commitは[`pages.yml`](../.github/workflows/pages.yml)、`github-pages` environmentの設定は[Repository設定](../.github/REPOSITORY_SETTINGS.md#pageswiki)が持つ。

## 入口pageの責務

`pages/index.md`は、projectが何であるかを短く示し、主要文書への導線を読み手の目的別に並べる。

Concept素材は、下の手順で登録し、実機の外観、部品構成、動作を示すものではない旨をpage上へ明記したものだけを置いてよい。

## 公開対象

`scripts/prepare_pages.py`が、次だけを`.pages-src/`へ複製する。

- `pages/_config.yml`、`pages/index.md`、`pages/404.md`
- `PORTAL_LAYOUTS`（`scripts/prepare_pages.py`）が列挙した`pages/_layouts/`のlayout
- `pages/assets-manifest.json`が列挙した`pages/assets/`のasset
- Rootの公開文書（`README.md`、`AGENTS.md`、`CONTRIBUTING.md`、`SECURITY.md`、`LICENSE`）
- `docs/`配下の**Markdownだけ**

公開しないものと、公開が失敗したときの決まりは[Repository設定](../.github/REPOSITORY_SETTINGS.md#pageswiki)が持つ。

Gitが追跡していないfileは複製しない。1 fileの大きさの上限は`scripts/lib/publish_guards.py`の`FILE_SIZE_LIMIT`である。layoutとassetは、列挙外のfileを置くとbuildが失敗する。

`docs/`の画像は、公開前の内容scanが効かず、EXIFや写り込みを検出できないため複製しない。文書向けの図版を公開する必要が生じたら、下の手順で`pages/assets/`へ登録する。

`pages/_config.yml`の`baseurl`は、top-levelのplain keyとして1件だけ、単一行のscalarで書く（検査は`scripts/validate_pages_output.py`）。

### assetを追加する手順

Hardware写真は置かない。

1. [公開asset register](../docs/governance/published-asset-register.md)の要件を満たして登録する。
2. Imageは表示寸法の2倍程度へ縮小する。
3. `pages/assets-manifest.json`へpathを追加する。
4. Gitへ追跡させる。`.githooks`の検査はbinaryを止め、通す手順は決めていない。止まったら人に確認する。追跡外のfileをmanifestへ書くと、staging全体が止まる。

## Layoutとstylesheet

**layoutとstylesheetの正本はこのdirectoryにある。**

| layout | 当たるpage |
|---|---|
| `default.html` | `pages/404.md`と、`page.html`が無いときのfallback |
| `home.html` | `pages/index.md` |
| `page.html` | `docs/`配下とroot直下の公開文書（front matterが無くても、`jekyll-default-layout`が当てる） |

- `pages/_config.yml`の`theme: jekyll-theme-cayman`は**削除しない**（理由は同fileのcomment）。
- 文字色と背景色の組は、明暗いずれのmodeでもWCAG AAのcontrast比を満たす（値は`pages/assets/css/style.scss`の先頭）。
- Sassのcompileを確かめられるのは、GitHub Actionsのbuildだけである。

`.pages-src/`と`_site/`は生成物であり、commitしない。

## 検査

localの検査は[`scripts/README.md`](../scripts/README.md#実行環境の前提)が持つ。Jekyll buildはGitHub Actionsで行い、`_site/`が生成された後に次で検査する。

```bash
python3 scripts/validate_pages_output.py --site-root ./_site
```

## Link基準の注意

`index.md`と`404.md`の相対linkは、**`.pages-src/`のroot基準**で書く（例：`docs/governance/README.md`）。GitHubのrepository画面で開くと404になるが、誤りではない。ほかのfileのlinkは、そのfile自身の位置から解決する。
link先を変更したら`scripts/validate_doc_links.py`を実行する。
