# 開発script

このディレクトリには、project作業を再現するための小さくreview可能な補助scriptを置く。

## GitHub 投稿と commit の前の公開情報検査

`check_publication.py`は投稿本文、commit message、staged additionsを同じ判定で検査する。
Issue／PR本文、コメント、review返信は本文をfileへ保存してから投稿し、直前に次を実行する。

```bash
python3 scripts/check_publication.py --file <body-file>
python3 scripts/check_publication.py --staged
```

標準入力から渡す場合は`--stdin`を使う。終了codeは検出なしが0、公開禁止情報の検出が1、
入力を読めない・設定不正・staged binaryを検査できない場合が2である。
診断には種別と行番号だけを出し、検出値は再掲しない。

個人に固有の名前、メール、SSID、その他の識別子は、repository rootの`.publication.local.json`へ置く。
この名前は既存の`*.local.json`でgitignoreされる。fileはUTF-8のJSONで、次の4つの配列を持つ。
実際の値はこのfileだけに記入し、例やtest、Issue、PRへ転記しない。
各値はUnicode正規化と大文字・小文字の差を吸収して照合する。全配列の合計は256件まで。

```json
{"names": [], "emails": [], "ssids": [], "identifiers": []}
```

このfileが無ければ、共通pattern（指定されたプライベートIPv4範囲、区切り付きMAC／BSSID、
秘密情報、証明書、一般的なメール形式）は引き続き検査し、固有文字列だけを省いたことを表示する。
fileが読めない、構造が不正、または入力が読めない場合は失敗する。

commit前の自動検査は`.githooks/pre-commit`と`.githooks/commit-msg`が呼ぶ。
**追跡されているだけではGit hookは動かない。**専用cloneでは
`git config --local core.hooksPath .githooks`で有効にする。
複数worktreeが同じGit設定を共有する環境では、他のworktreeにも効くため、
この設定を無断で変更しない。設定できない場合はcommit時に
`git -c core.hooksPath=.githooks commit ...`を使い、両hookを起動する。
新しいfileもstaged additionsへ含める。binaryの中身は判定できないため止める。
`git commit -v`でeditor用messageに付く差分は、Gitのmarkerとstaged差分が一致した場合だけ
commit messageの走査から外す。Gitの`--cleanup`指定はhookから確定できないため、
comment行は残して走査する。判定できない形は保守的に止める。

Claude Codeでは`.claude/settings.json`が`publication_guard_hook.py`を起動する。
`gh`の本文引数／読める本文file／API fieldを対象にするが、shell展開、対話editor、
GitHub UI、MCP、その他のclientはhookから事前検査できない。これらの経路では、
送信する本文をfileへ保存して手動commandを通す。Codexでも同じ手動commandを使う。
本文を特定できない`gh`の投稿はhookが拒否する。

文書用IPv4範囲は指定のプライベート範囲でないため許可する。プライベートIPv4の例示値を
広く許可せず、文書ではplaceholderへ置き換える。メールは文書用domain、および
bot／noreply形式のmailboxを例外とする。接尾辞だけがbot形のmailboxはcommit trailer内に限り例外とし、
実在の個人メールはcommit trailer内でも検出する。
秘密値の例示は既知のplaceholder語だけを許し、任意の山括弧内の値は許可しない。
例外と検出は`test_publication_guard.py`の合成値で検証する。

## 現在のscript

各scriptの用途と使い方は、そのfileのdocstringが持つ。CIで走るものは`.github/workflows/`の各fileにある。

`hooks/`配下はClaude Codeのhookである。一覧は`.claude/settings.json`、動きと限界は各fileのdocstring、止まったときの手順は[CONTRIBUTINGの「止まったときにどうするか」](../CONTRIBUTING.md#止まったときにどうするか)が持つ。

docstringに無い前提と限界:

- `scan_procurement_mentions.py`と`issue_checklist.py`には、認証済みの`gh`が要る。
- `scan_procurement_mentions.py`はCIに組み込まず、手で走らせる。
- 入力を`hooks/hook_input.py`でUTF-8と明示して読むのは、`hooks/review_record.py`、`hooks/gh_metadata_guard.py`、`hooks/git_hook_bypass_guard.py`、`hooks/top_checkout_guard.py`だけである。

## 実行環境の前提

**Python 3の標準ライブラリだけ**を前提とする（[#913](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/913)）。
サードパーティpackageを導入しない。virtualenvも要らない。

Localでのbuild前検査:

```bash
python3 scripts/validate_doc_links.py
python3 scripts/validate_instruction_entrypoint.py
python3 scripts/validate_table_columns.py
python3 scripts/prepare_pages.py
python3 -m unittest discover --start-directory scripts --pattern "test_*.py" --verbose
```

`validate_pages_output.py`は生成済みの`_site/`を対象とするため、localで実行するにはJekyll build
（Ruby、Jekyll、GitHub Pages gem）が必要である。用意しない端末では、出力検査はPull RequestのCIに任せる。

```bash
jekyll build --source .pages-src --destination _site
python3 scripts/validate_pages_output.py --site-root ./_site
```

CIのPages buildは`actions/jekyll-build-pages`が内部のGemfileで実行し、localのbuild環境とは一致しない。
**localの成功をCIの成功の根拠にしない。**

## 公開物のscan範囲

実際にGitHub Pagesへuploadされるartifactは`_site/`である。`.pages-src/`ではない。
`validate_pages_output.py`のsummaryが、その内訳を毎回logへ残す。

`UNSCANNED=`はsecret／個人pathの内容scanが効かない拡張子である。**binaryは内容scanに
意味が無いため、意図して対象外にしている。** `favicon.ico`は`prepare_pages.py`が
sourceのASCII art（`FAVICON_ART_32`／`FAVICON_ART_16`）から組み立てるため、
内容はdiff reviewで読める。`.jpg`はmanifestがSHA-256で固定する。いずれも内容を
別の手段で押さえている。

`_site/`にも`.pages-src/`と同じ拡張子allowlistとsize上限を課す。Jekyllやpluginが
将来別の拡張子を生成したときに、気付かないまま公開せず止めるために置いている。

`TEXT_EXTENSIONS`へ`.xml`や`.json`を加えることは**しない**。`_site`にそれらは存在せず、
存在しない拡張子へ備えるのは推測になる。`EXTENSIONS=`が変化したら、その時点で判断する。

## scriptの規則

- 前提条件と使用方法を記載する。
- 安全側で失敗し、error時は0以外のstatusを返す。
- 秘密情報を埋め込まない。
- 固定されていないremote contentをdownload・実行しない。
- project固有の必要性がない限り、単純な標準Cargo／ESP-IDF commandを複製しない。
