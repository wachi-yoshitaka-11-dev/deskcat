# 公開asset register

> 状態: Active
> 適用範囲: GitHub Pagesへ公開するimage、font、その他のbinary
> 方針: [#914](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/914)

公開するbinary assetの出所と再配布許諾を記録する。binaryは内容scanが効かないため、この文書を、公開してよいと確認したassetの根拠を残す唯一の場所とする。
出所が不明なimageやfontは、[GitHub Pages公開runbook](../runbooks/github-pages-publishing.md)の公開対象外である。

## 登録の要件

Assetを追加する前に、次をすべて満たす。

1. 作成者または権利者を特定する。
2. 作成または取得の方法を記録する。
3. 再配布許諾の根拠を記録する。
4. 確認日を記録する。
5. SHA-256を記録する。差し替え時は、この文書と、検証に使う正本の`pages/assets-manifest.json`の両方を必ず更新する。**この要件はbinary assetに適用する。**
   Text asset（`.svg`、`.css`、`.scss`、`.txt`）と、scriptがsourceから生成するbinaryは、内容がdiff reviewと内容scanの対象なので記録せず（manifestはtext assetの`sha256`を**誤りとして拒否する**）、該当欄に固定していない理由を書く。
6. 実機写真ではないimageは、その旨をpage上へ明記する。

許諾の根拠は、assetの由来で書き分ける。

- **権利者がrepository所有者本人の場合**: 本repositoryの[MIT License](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/c69f9a7d7767a6b4572e9f6920939529765316fc/LICENSE)に従って公開・再配布する旨を記録する。個別の許諾文書は不要である。linkはcommit固定にする。`main`を指すと、後の変更で法的根拠が黙って書き換わる。
- **第三者が権利を持つ場合**: license名または書面での許諾と、その取得元を記録する。

いずれかを確認できない場合は、assetをrepositoryへ追加しない。

## 登録済みasset

次の4つに共通する事項：

- 作成者・権利者：wachi-yoshitaka-11-dev（repository所有者）
- 再配布許諾の根拠：権利者本人による許諾。本repositoryの[MIT License](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/c69f9a7d7767a6b4572e9f6920939529765316fc/LICENSE)（commit `c69f9a7d`時点）に従って公開・再配布する
- 実機写真ではない

### `pages/assets/deskcat-concept.jpg`

| 項目 | 内容 |
|---|---|
| 用途 | GitHub Pages入口pageのconcept image。実機写真ではないことを入口pageのcaptionへ明記済み |
| 作成方法 | repository所有者がChatGPTを用いて生成し、1254 x 1254から720 x 720へ縮小 |
| 確認日 | 2026-07-29 |
| SHA-256 | `615063ED60596F55066D602E1C44ACFB46D6D3103B9D234AEB8170E864FBB5B2` |
| 寸法・size | 720 x 720、77,305 bytes |

### `pages/assets/deskcat-paw.svg`

| 項目 | 内容 |
|---|---|
| 用途 | 肉球のmotif |
| 作成方法 | repository所有者がconcept image（mugとnotebookに描かれた肉球）を基に、幾何形状だけで作図 |
| 確認日 | 2026-08-21 |
| SHA-256 | 記録しない。text assetであり内容はdiff reviewとscanの対象 |
| 寸法・size | viewBox 24 x 24、1 KiB未満 |

### `pages/assets/deskcat-paw-tile.svg`

| 項目 | 内容 |
|---|---|
| 用途 | 背景の透かし専用のtile |
| 作成方法 | repository所有者が`deskcat-paw.svg`の肉球を、720 x 720のtileの中へ90個、seed `20260823`の擬似乱数で位置・角度・大きさを変えて配置した。**新しい図形は描いていない**（`deskcat-paw.svg`の派生） |
| 確認日 | 2026-08-23 |
| SHA-256 | 記録しない。text assetであり内容はdiff reviewとscanの対象 |
| 寸法・size | viewBox 720 x 720、約8 KiB |

### `favicon.ico`

| 項目 | 内容 |
|---|---|
| 用途 | 全pageの`<link rel="icon">`が参照するfavicon。`prepare_pages.py`がstaging時に生成するため、`pages/assets/`にもmanifestにも無い |
| 作成方法 | repository所有者が`pages/assets/deskcat-concept.jpg`の猫顔を32 x 32と16 x 16のpixel artへ落とし（concept imageの派生）、`scripts/prepare_pages.py`が`FAVICON_ART_32`／`FAVICON_ART_16`からICOを組み立てる |
| 確認日 | 2026-08-21 |
| SHA-256 | 記録しない。正本はsourceのASCII artであり、内容はdiff reviewで読める。形式と寸法は`scripts/test_pages_guards.py`が検証する |
| 寸法・size | 32 x 32と16 x 16の2枚、5,430 bytes |
