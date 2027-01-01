#!/usr/bin/env python3
"""`gh`のIssue／Pull Request操作に、必須metadataが付いているかを検査する。

Claude CodeのPreToolUse hookとして、Bash tool呼び出しの前に走る。stdinからhookの
入力JSONを読み、`tool_input.command`だけを見る。実行はしない。

止める対象は8つ、確認の画面（ask）だけに回す対象は2つ（下の8と10）である。

1. `gh issue create`／`gh pr create`に`--project`が無い。Projects v2 boardへの
   item追加は`CONTRIBUTING.md`の起票規約で必須だが、**#204／#205／#206は3件とも
   作成時に入っておらず、5分55秒〜18分29秒後に追加されている**（`added_to_project_v2`の
   event時刻と作成時刻の差）。文書に書いても実行されないため、作成の一部にする。
2. `gh pr create`に`--base`が無い。**`gh`は省略時にrepositoryのdefault branchを
   使い、このrepositoryのdefaultは`main`である。**2026-08-28に
   [PR #250](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/250)がbase `main`で
   作られ、baseの変更まで1時間17分かかった（timelineの`base_ref_changed`で実測）。
   **`gh issue create`に`--base`は存在しないため、そちらへは要求しない。**
3. `gh pr merge`に`--subject`と`--body`／`--body-file`が無い。messageを渡さないと
   GitHubが合成したmessageでmergeされ、検証の経緯や測定値がcommitに残らない
   （main昇格の`#383`／`afc86cf`で実際に失われた）。
4. `gh issue create`／`gh pr create`に`--body`／`--body-file`が付いており、その
   本文が対応するtemplate（`.github/ISSUE_TEMPLATE/*.md`／
   `.github/pull_request_template.md`）の`## `節を欠いている。`--body`系は
   templateを丸ごと迂回できる唯一の経路であり、既存Issueの記載漏れの根本原因だった
   （[#348](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/348)）。
   **`--body`系が付いていない呼び出し（対話prompt／`-e`）は対象外である。**
   その経路は既にtemplateを経由するため、迂回にならない。
   **本文を特定できない場合（stdin `-`、読めないfile）は素通りさせない。**
   [#267](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/267)で
   `coderabbit_gate.py`が同じ理由でfail-openを廃止した前例に倣い、`_body_text`の
   「特定できない」は3の`_check_merge`と同じ扱い（`deny`）にする。
   作業 directory を移る語（`command_line.changes_directory`）と、相対 path の本文 file が同じ command に
   あれば、節が揃っていても ask にする（#977）。

**helpの表示だけを求める呼び出し（`--help`／`-h`）は、1〜4の対象外にする**（下の5〜7も同じく対象外にする）。helpの表示は何も作らず、
mergeもしない。metadataを要求しても誤検知しか生まない。**2026-08-28に
`gh issue create --help`／`gh pr create --help`／`gh pr merge --help`の3つとも
拒否されることを実測した。**`gh pr merge`はとりわけ効く。`--subject`と`--body-file`の
明示をCONTRIBUTINGが要求しているのに、**そのoption名を`--help`で確認できなかった。**

**どの検査も、値の位置の`--help`／`-h`では抜けない**（mergeの3・5・7は#867、ほかは#977）。
`-`で始まる語の直後の`--help`／`-h`をhelpと見なさない。**本当にhelpを求めても、
`gh pr merge 7 --squash --help`はわざと止める**（optionの名前は`gh pr merge --help`で調べる）。

**判定は字句だけで行う。**意味は判定しない。検査するのは`command_line.invocations`が拾った`gh`の
呼び出しだけで、`gh`の綴りでは先に抜けない。字句で決められない段は、`command_line.unreadable_command_reason`が
理由を返せば、skip の指定に関わらず deny にし、書き直させる（#983・#977）。

5. `gh pr merge`の対象Pull Requestが慎重に扱うpath（`REVIEW_TARGET_PREFIXES`・
   `REVIEW_TARGET_FILES`。一覧はCONTRIBUTINGの「慎重に扱う path」と同じ）を含むのに、
   CodeRabbitのreviewが1度も完走していない（#688）。CONTRIBUTINGの「手動で依頼する前に
   状態を確認する」が「reviewが完走するまでmergeしない」と定めるが、2026-11-01〜02に
   #680と#684が`Review skipped`のままmergeされた。人が覚えていても守られなかったため、
   mergeの時点で止める。**この検査は`DESKCAT_SKIP_GH_GUARD`で無効化できない**
   （`_check_coderabbit_review`）。

6. Issueのcloseの操作（`gh issue close`、およびboardの`Status`を`Done`にする
   `gh project item-edit`）で、そのIssueの`受け入れ条件`の節に`- [ ]`が残っている（#693）。
   2026-11-02に受け入れ条件を照合せずに#679がcloseされた。走査するとclose済み193件のうち
   122件に未チェックが残っていた。人が覚えていても守られなかったため、closeの時点で止める。
   Issueはboardの`Done`で自動closeされるため、`item-edit`が主な経路である。画面からのcloseは見ない。
   **節が無い本文もdenyする**（CONTRIBUTINGの「Issueの範囲」が受け入れ条件を必須と
   しており、無ければ照合できない）。**この検査は`DESKCAT_SKIP_GH_GUARD`で無効化できない**
   （`_check_issue_close`／`_check_item_done`）。

7. `gh pr merge`の対象Pull Requestで、レビューの記録が merge-base から head まで
   途切れずにつながっていない。本文の「自己レビュー」の範囲の欄に書いた範囲が手元の log の完了した
   記録と一致しない。慎重に扱うpathに触れるのに、head の SHA を書いた承認のコメントが無い
   （#814 の作業リストの9）。#815・#816 でレビューしていない commit を本文に「自己レビューで
   見た」と書き、#817 ではレビューしていない直しを commit・push した。**この検査は
   `DESKCAT_SKIP_GH_GUARD`で無効化できない**（`_check_review_coverage`）。

8. `gh api`の呼び出しが書き込みかもしれない（#852）。上の1〜7は`gh`の subcommand だけを見るので、
   同じ操作を`gh api`で呼ぶと、どの検査も掛からない。**構文は解かず、字句で当てる**（`_api_may_write`）。
   - 読めない形：`coderabbit_gate._unreadable_api_args`が挙げる形（`$`・backtick、つなげた短い option、
     `-`で始まる値など）と、改行の前に backslash がある語は ask。基準は coderabbit_gate と同じものを使う。
   - 宛先によらず、method の判定より前に：引数のどこかに`mutation`の字があるか、`@`で始まる値（file か
     stdin から読む。`-F query=@file`の`@file`）があるか、`--input`があれば ask。読む GraphQL の query に
     `mutation`の字があっても ask になる。
   - 上に当たらず、**`api`の直後の語がちょうど`graphql`のときだけ通す。**GraphQL で書くには mutation が
     要るからである。宛先の見分けはこの通す側の1点だけで、綴りや位置を変えた形は下の判定（止める側）へ落ちる。
   - それ以外は、method（`-X`／`--method`）に`GET`以外があれば ask。method が無く、field（`-f`・`-F`・
     `--field`・`--raw-field`）があれば、`gh`は POST で送るので ask。
   - option の値は、coderabbit_gate の`_option_values`と同じく、`=`の後ろか直後の1語として読む。
   - **この repository のコメントの書き直しと、review thread への返信だけは、決めた形なら通す**
     （`_is_comment_write`。#977）。CONTRIBUTING の「承認の区分」で、承認の要らない書き込みである。
   - **打ち直せば画面が要らないか、読める形になる物は、ask でなく deny にして書き直させる**（#977）。確認の出ない同じ操作が
     ある mutation（`_api_rewrite_reason`）と、読めない形か`gh api`1つだけでない command（`_api_split_reason`）である。
     `DESKCAT_SKIP_GH_GUARD=1`なら ask に戻る。
   - coderabbit_gate を読めないか、判定の途中で例外が出たら ask にする。黙って通さない。
   - **限界**：bash の brace 展開（`,`か`..`を伴う`{`）と glob（`[`・`*`・`?`）は見ない。hook は展開の
     後の語を見られず、引用を外した後の語では jq や GraphQL の`{`と区別できないからである。展開で
     option の名前か`mutation`の字ができる形は、ask にならずに通る。
   **skipの指定に関わらず ask にする。**同じ command に deny があれば、deny を先に返す。

9. 読むだけの`gh api`の引数で、`merge`の字が、読む field の位置にある決めた名前（`API_MERGE_FIELDS`）の中だけに
   ある（#977）。`.claude/settings.json`の ask が merge と区別できずに確認の画面を出すので、`gh pr view`へ
   書き直させる。`merge`の字がほかに1つでも残るか、8に当たれば何もせず、設定の ask に任せる。

10. `gh pr merge`のある command は、決めた形の`develop`への merge のほかは ask にする（`_merge_ask_reason`。#977）。

**この hook の登録は Bash の tool だけである。**PowerShell の tool の command は見ないので、
「無効化できない」も Bash の tool での話である（Windows は #913 で support の対象外）。

`DESKCAT_SKIP_GH_GUARD=1`で5〜7以外を丸ごと無効化できる。**誤検知で作業が止まったときの
逃げ道であり、常用するものではない。**使ったら理由をPull Request本文へ書く。
**ただしcommand行頭へ置く形では効かない**（`SKIP_ENV`の隣に実測を書いてある）。
"""

import functools
import json
import os
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from concurrent.futures import TimeoutError as FuturesTimeout
from pathlib import Path

import command_line
import hook_input

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import review_coverage  # noqa: E402

# 検査する`gh`のsubcommand。`gh`の呼び出しに続く2語がこの組のときだけ見る。
# 呼び出しの切り出しは`command_line.invocations`が行う。
PR_CREATE_SUBCOMMAND = ("pr", "create")
CREATE_SUBCOMMANDS = (("issue", "create"), PR_CREATE_SUBCOMMAND)
MERGE_SUBCOMMAND = ("pr", "merge")
ISSUE_CLOSE_SUBCOMMAND = ("issue", "close")
ITEM_EDIT_SUBCOMMAND = ("project", "item-edit")

# boardの`Status`fieldの`Done`のoption id（2026-11-02に`gh project field-list 5`で実測した値）。
# **boardを作り直すと変わり、検査は素通りになる。**`Done`への変更だけを見る。
STATUS_DONE_OPTION_ID = "98236657"

# 上の検査する組をすべて。subcommandを読み違えて検査が抜ける形を見つけるのに使う（#873）。
# 別名（`gh pr new` など）の表と、隠れた組を探す判定は `command_line` が持つ（#874）。
GUARDED_SUBCOMMANDS = CREATE_SUBCOMMANDS + (MERGE_SUBCOMMAND, ISSUE_CLOSE_SUBCOMMAND,
                                            ITEM_EDIT_SUBCOMMAND)

# `gh api`の書き込みかもしれない呼び出しを ask にする（#852）。option の名前は`gh api --help`。
API_SUBCOMMAND = ("api",)
API_GRAPHQL_ENDPOINT = "graphql"
API_METHOD_OPTIONS = ("-X", "--method")
API_FIELD_OPTIONS = ("-f", "-F", "--field", "--raw-field")
API_INPUT_OPTION = "--input"
API_READ_METHOD = "GET"
API_MUTATION_WORD = "mutation"
# 確認なしで通す書き込みの method と宛先（#977）。宛先は字のまま照らす。
REPOSITORY = command_line.REPOSITORY
API_COMMENT_WRITES = {
    "PATCH": re.compile(rf"repos/{REPOSITORY}/(?:issues|pulls)/comments/[0-9]+"),
    "POST": re.compile(rf"repos/{REPOSITORY}/pulls/[0-9]+/comments/[0-9]+/replies"),
}
# 確認なしで通す GraphQL の書き込み。review thread を1つ解決するものだけで、答えは解決したかと ID だけを読む（#977）。
# ID の頭の字は、この repository の番号を含む（2026-12-24 に、記録の49個で確かめた）。
API_THREAD_RESOLVE = re.compile(
    r'query=mutation ?\{ ?resolveReviewThread\(input: ?\{ ?threadId: ?"PRRT_kwDOTg9Ros[A-Za-z0-9_-]+" ?\}\) ?'
    r"\{ ?thread ?\{ ?(?:id )?isResolved ?\} ?\} ?\}")
# 上の書き込みに1つだけ付けてよい、答えの表示の option と、その値の形（field の名前だけ。`,`で並べてよい）。
API_JQ_OPTIONS = ("--jq", "-q")
API_JQ_FIELD = re.compile(r"(?:\.[A-Za-z_]+)+(?:, ?(?:\.[A-Za-z_]+)+)*")
# Pull Request の状態を読む field の名前（GraphQL と REST）。`gh pr view --json`で同じことを読める物だけを置く。
# `merged`は、label・event・検索の条件の値にもなる語なので置かない。
API_MERGE_FIELDS = (r"(?:mergeStateStatus|mergeable|mergeable_state|mergeCommit|merge_commit_sha"
                    r"|mergedAt|merged_at)(?![\w/-])")
# 読む field の位置にある名前（`_only_reads_merge_fields`）。`"`の文字列は、値なので group 1 として残す。
# 閉じない文字列は最後まで値と読む（閉じるのを必須にすると、`\"`が続く長い入力で、長さの2乗で遅くなる）。
API_STRING = r'("(?:[^"\\]|\\.)*"?)'
API_MERGE_JQ = re.compile(API_STRING + r"|([.{,]\s*)" + API_MERGE_FIELDS, re.DOTALL)
# jq の文字列の中で field を読む形（`\(.名前)`）。
API_MERGE_JQ_IN_STRING = re.compile(r"(\\\((?:\.\w+)*\.)" + API_MERGE_FIELDS)
API_QUERY_ARG = re.compile(r"(?:--(?:raw-)?field=)?query=")
API_MERGE_QUERY = re.compile(API_STRING + r"|(?<![\w/-])" + API_MERGE_FIELDS, re.DOTALL)
API_MERGE_WORD = re.compile("merge", re.IGNORECASE)
# 値を file か stdin から読む印（`-F query=@file`、`@-`）。
API_FILE_MARK = "@"
# 改行の前の backslash。bash は消して前後をつなぐが、hook の語には残る（`command_line.segments`）。
API_LINE_CONTINUATION = "\\\n"
# 確認の画面の文で言い切ってよい option と宛先の形、mutation の最初の操作の名前（`_api_write_reason`。#977）。
API_SAID_OPTIONS = (*API_METHOD_OPTIONS, *API_FIELD_OPTIONS, API_INPUT_OPTION, *API_JQ_OPTIONS)
API_TARGET = re.compile(r"[\w./{}?=&%\[\]+,-]+")
API_MUTATION_NAME = re.compile(r"query=\s*mutation\b[^{\"]*\{\s*(?:\w+\s*:\s*)?(\w+)\s*[({]")
# mutation に並ぶ操作の名前と、`gh project`の item-edit・item-add で同じことができる操作（`_api_rewrite_reason`。#977）。
# 頭の`\b`を外さない。外すと、切れ目の無い長い字の列で長さの2乗の時間がかかる。`,`は GraphQL では空白と同じ。
API_MUTATION_CALL = re.compile(r"\b(\w+)[\s,]*\([\s,]*input[\s,]*:")
API_FIELD_UPDATE = "updateProjectV2ItemFieldValue"
API_ITERATION_WORD = "iterationId"
API_BOARD_WRITES = {API_FIELD_UPDATE, "addProjectV2ItemById"}


# 見出しの書き方は揃っていない（`## この Issue の受け入れ条件・成果物`＝#546、
# `### 測定可能な受け入れ条件`＝#236・#237）。「受け入れ条件」を含む見出しを節の始まりにする。
HEADING = re.compile(r"^(#{1,6})\s+(.*?)\s*$")
ACCEPTANCE_WORD = "受け入れ条件"
NOT_PLANNED_REASON = "not planned"
UNCHECKED_ITEM = re.compile(r"^\s*(?:[-*+]|\d+\.)\s+\[ \]\s*(.*)$")
ISSUE_CLOSE_VALUE_OPTIONS = ("--comment", "-c", "--reason", "-r", "--duplicate-of", "--repo", "-R")
ITEM_QUERY = (
    "query($id: ID!) { node(id: $id) { ... on ProjectV2Item { content {"
    " __typename ... on Issue { number state body } } } } }"
)

# repositoryの正本template。**hookの起動位置に依存させない。**`__file__`から
# 辿るため、cwdがどこであっても同じfileを見る。
REPO_ROOT = Path(__file__).resolve().parent.parent.parent
ISSUE_TEMPLATE_DIR = REPO_ROOT / ".github" / "ISSUE_TEMPLATE"
PR_TEMPLATE_PATH = REPO_ROOT / ".github" / "pull_request_template.md"

SKIP_ENV = "DESKCAT_SKIP_GH_GUARD"

# CodeRabbitのreviewが完走するまでmergeさせない対象（#688）。CONTRIBUTINGの「慎重に扱う path」と
# 同じ一覧にする（`scripts/test_hooks.py`が両者の一致を検査する）。
REVIEW_TARGET_PREFIXES = (
    "firmware/esp32/src/",
    "crates/deskcat-core/src/protocol/",
    "crates/deskcat-core/src/safety/",
    ".github/workflows/",
    "scripts/hooks/",
    ".githooks/",
    ".claude/agents/",
    "hardware/DeskCat.pretty/",
    "hardware/overview/",
    "hardware/breadboard/",
    "hardware/breadboard-rebuild/",
    "hardware/universal-board/",
    "hardware/enclosure/",
)
REVIEW_TARGET_FILES = (
    ".claude/settings.json",
    # libmのfeature（`force-soft-floats`）が、limiterの`braking_velocity`の計算の経路を決める（#903）。
    "crates/deskcat-core/Cargo.toml",
    "scripts/review_coverage.py",
    "scripts/lib/publication_guard.py",
    "scripts/lib/publish_guards.py",
    "scripts/check_publication.py",
    "AGENTS.md",
    "CLAUDE.md",
    "CONTRIBUTING.md",
    "docs/protocol/esp32-pi-protocol.md",
    "docs/hardware/gpio-assignment.md",
    "docs/hardware/power-budget.md",
    "docs/hardware/servo-safety-limits.md",
    "docs/governance/hardware-safety-policy.md",
    "hardware/deskcat.kicad_pcb",
    "hardware/deskcat.kicad_sch",
    "hardware/DeskCat.kicad_sym",
    "hardware/deskcat.kicad_pro",
    "hardware/fp-lib-table",
    "hardware/sym-lib-table",
)

# 版ごとに所有者が承認する path（CONTRIBUTINGの「Pull Requestのレビュー」）。触れる Pull Request の merge では、
# 確認の画面を省かない（`_merge_ask_reason`。#977）。
OWNER_APPROVAL_PREFIXES = (".github/workflows/", "scripts/hooks/", ".githooks/", ".claude/", "scripts/lib/")
OWNER_APPROVAL_FILES = (
    "scripts/review_coverage.py", "scripts/check_publication.py", "scripts/precommit_lint.py",
    "AGENTS.md", "CLAUDE.md", "CONTRIBUTING.md", "SECURITY.md",
)
# GitHub の API が返す file の数の上限。届いていれば、残りの file を見られていない。
PULL_FILES_LIMIT = 3000

# CodeRabbitの結果を持つcheck-runの名前。**2026-11時点の結果はcheck-runに残り、
# commit statusには出ない**（#678の全commitでstatus 0件。
# https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/29e1af0b9e538a86f95e8d44dc8f6bbe5e09ea95/docs/runbooks/coderabbit-review-observations.md
# の「check-runの表示」）。旧い記録（#397・#399）は
# commit statusの`Review completed`で残るため、両方を見る。
CODERABBIT_CHECK_NAME = "CodeRabbit"
REVIEW_COMPLETED_TEXT = "Review completed"
# check-runのsummaryにあるreviewのlink（`…/deskcat/pull/<番号>`）。commitは複数のPull Requestに入りうるので、
# どのPull Requestのreviewかをこの番号で見分ける。
CODERABBIT_PULL_NUMBER = re.compile(r"/pull/([0-9]+)")

# ghを待つ上限（秒）。超えたら確認できなかったものとして扱いdenyする。
# **hook全体の上限は`.claude/settings.json`の60秒である。**超えるとhookが落ち、
# 通る側に倒れるおそれがあるため、commitごとの確認は並列で行い（昇格は100件を超える）、
# 検査ごとにも期限（`CHECK_DEADLINE_SECONDS`）を置く。**期限はhook全体ではなく、検査ごとに
# 数え始める。**合計は、hookの実行全体の期限（`HOOK_DEADLINE_SECONDS`）で切る**（#822の
# 作業リストの3。1つのcommandに`gh pr merge`が2つ以上あると、検査ごとの期限の合計が60秒を超えうるため）。
#
# **最初の1回は遅い（#760）。**しばらく照会しない後の最初の`gh`は、endpointによらず
# （`pr view`のgraphqlも`gh api`のRESTも）10.4〜10.7秒かかり、続く照会は0.4〜1秒で返る。
# DNS（`GODEBUG=netdns`の違い）にも依らなかった。**この遅れは照会の方法では避けられない。**
# 上限が10秒だと、この遅れだけで「確認できない」としてmergeを止める。そのため1回の上限は
# 遅れの約1.5倍に置く。**遅れが無ければ上限まで待たない。**照会できなければdenyする性質は同じ。
GH_TIMEOUT_SECONDS = 15
# **最初の`gh`照会の前に始め、残りを各照会へ渡す。**走っているworkerも同じ期限で
# 終わるため、denyを出した後にprocessが残って時間切れになることもない。
# **`gh pr merge`では、CodeRabbitの検査とレビューの記録の検査（#814 の作業リストの9）が
# それぞれこの期限を持つ。**合わせて36秒になるので、`.claude/settings.json`でこのhookの
# timeoutを60秒にした。merge 1つの合計がhookの60秒に収まる値にする（最初の遅れの後に残りの照会も収まる）。
# 1つのcommandに検査が並ぶときの合計は、`HOOK_DEADLINE_SECONDS`が切る。
# **レビューの記録の検査では、gitの呼び出しも同じ期限の下で走る**（#822）。時間切れのhookは
# 止める側に倒れない。
CHECK_DEADLINE_SECONDS = 18
# **hookの実行全体の期限（秒）**（#822の作業リストの3）。`main()`の始めから数える。検査ごとの期限は、
# この全体の残りより後にならない。1つのcommandに`gh pr merge`が2つ以上あっても、`gh issue close`と
# 並んでも、合計はここで切れる。gh と git の1回ごとのtimeoutも全体の残りで切る（`_gh_json`、
# `review_coverage._git`）。並列の照会の後始末（`shutdown(wait=True)`）は、各workerのghが
# 残りで切れるので、待ちも残りの中に収まる。値は`.claude/settings.json`のtimeout（60秒）から、
# 余裕の10秒（`main()`より前のpythonの起動とimport、期限を超えた最後の呼び出しの後始末）を引いた。
# `gh pr merge`1つの実測は約4秒（2026-11-29、container）で、最初の遅れ（#760）を入れても約15秒の見積もりである。
HOOK_DEADLINE_SECONDS = 50
COMMIT_CHECK_WORKERS = 16

# `main()`が設定する、hookの実行全体の期限（`time.monotonic()`の値）。`None`なら全体の期限は無い
# （moduleを直接呼ぶtestのため）。
_hook_deadline = None

# `gh pr merge`の値を取るoption。selector（PR番号・URL・branch）を探すときに値を飛ばす。
MERGE_VALUE_OPTIONS = (
    "--subject", "-t", "--body", "-b", "--body-file", "-F",
    "--author-email", "-A", "--match-head-commit", "--repo", "-R",
)

# **この逃げ道は`DESKCAT_SKIP_GH_GUARD=1 gh ...`という形では効かない。**hookは対象
# commandとは別のprocessとして起動されるため、command行頭の代入はhookのenvironmentへ
# 届かない（2026-08-28に`gh issue create --help`で実測。拒否された）。効かせるには
# hookのprocessが継ぐenvironmentへ入れる必要がある。**診断文はCONTRIBUTINGの記述に
# 合わせてあり、記述側の扱いは別途判断する。**


def _deny(reason):
    """PreToolUse hookの拒否を出力して終了する。"""
    _decide(reason, "deny")


def _decide(reason, decision):
    """PreToolUse hookの判定（`deny`か`ask`）を出力して終了する。"""
    json.dump(
        {
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": decision,
                "permissionDecisionReason": reason,
            }
        },
        sys.stdout,
    )
    sys.stdout.write("\n")
    raise SystemExit(0)


# `--project`の短縮形。`gh issue create`と`gh pr create`はどちらも`-p, --project`を持つ
# （`gh <sub> create --help`で確認した）。**長い方だけを見ると、`-p deskcat`を
# 誤って拒否する。**誤検知はhookごと無効化される側の失敗である。
PROJECT_OPTIONS = ("--project", "-p")

# `--base`の短縮形。**`gh pr create`は`-B, --base`を持ち、大文字である**
# （`gh help pr create`で確認した。小文字の`-h`はhelp、`-H`は`--head`）。
# `gh issue create`の option 一覧に`--base`は無い（同じく確認した。出現0件）。
BASE_OPTIONS = ("--base", "-B")

# 本文を渡すoption。**存在するかどうかだけをまず見る。**この組が1つも無い呼び出しは
# 対話prompt（またはeditor）経由であり、templateを迂回していない。対象外にする。
BODY_OPTIONS = ("--body", "-b", "--body-file", "-F")

# labelを渡すoption。**繰り返し指定でき、値はcomma区切りでも複数持てる**
# （`gh label`系の一般的な仕様。`gh issue create --help`で確認した）。
LABEL_OPTIONS = ("--label", "-l")

# `gh issue create`のtemplate選択option。値はfile名ではなくtemplateの`name:`
# frontmatter（表示名）である（`gh issue create --template "Bug Report"`の例が
# `gh issue create --help`に載っている）。
TEMPLATE_OPTIONS = ("--template", "-T")

# helpの表示だけを求める呼び出し。**何も作らないため、metadataを要求しない。**
# **docstringの1〜7の検査すべてで見る**（`_check_create`（1・2・4）、`_check_merge`（3）、
# `_check_coderabbit_review`（5）、`_check_issue_close`と`_check_item_done`（6）、
# `_check_review_coverage`（7）の先頭）。
#
# `gh <sub> <cmd> --help`は option 一覧の確認に使う。**ここを拒否すると、hookが
# 要求しているoption名を調べる手段そのものが塞がる。**2026-08-28に
# `gh issue create --help`が拒否され、`gh help issue create`へ回避した。
# **規則を守るために要る情報を、規則が隠している状態だった。**
# `gh pr merge`では`--subject`と`--body-file`の名前がそこにある。
#
# **完全一致だけを見る。**`_has_option`の連結判定を当てると`-hello`がhelpになる。
# `--title -h`のような値としての`-h`は、`_is_help`が`-`で始まる語の直後として除く（#867・#977）。
HELP_OPTIONS = ("--help", "-h")


def _has_option(args, *names):
    """`--name value`／`--name=value`／短縮形の連結（`-pvalue`）を拾う。"""
    for arg in args:
        for name in names:
            if arg == name or arg.startswith(name + "="):
                return True
            # 短縮形は値を連結して書ける（`-pdeskcat`）。長い形には当てない。
            if (
                not name.startswith("--")
                and not arg.startswith("--")
                and arg.startswith(name)
                and len(arg) > len(name)
            ):
                return True
    return False


def _is_help(args, value_options):
    """helpの表示だけを求める呼び出しかを返す。**完全一致だけを見る。**

    `--help=false`のように値を付けた help は表示を取り消せるので、1つでもあれば help と見なさない（#977）。
    次の2つを help と見なさない（#867・#977）。

    - `value_options`（値を取る option の一覧）の option の直後の語。値である
      （`--subject --help` の `--help` は件名）。
    - `-` で始まる語の直後の `--help`／`-h`。一覧に無い option（`-st` のようにまとめた短い option を
      含む）が値を取るかを読み解かず、**検査を掛ける側に倒す。**`gh pr merge 7 --squash --help` も
      help と見なさない（`gh pr merge --help` で調べれば済む）。値の位置の `--help` は必ず option の
      語の直後に来るので、一覧が空でもこの箇条で抜けない（gh の option を読み解かない。#947）。
    """
    if any(re.match(r"--help=|-\w*h=", arg) for arg in args):
        return False
    previous = None
    index = 0
    while index < len(args):
        arg = args[index]
        if arg in value_options:
            previous = args[index + 1] if index + 1 < len(args) else arg
            index += 2
            continue
        if arg in HELP_OPTIONS:
            if previous is not None and previous.startswith("-"):
                return False
            return True
        previous = arg
        index += 1
    return False


def _option_value(args, *names):
    """`--name value`／`--name=value`の値を返す。無ければ`None`。"""
    for index, arg in enumerate(args):
        for name in names:
            if arg == name:
                if index + 1 < len(args):
                    return args[index + 1]
                return None
            if arg.startswith(name + "="):
                return arg[len(name) + 1:]
    return None


def _repo_option(args, global_repo, value_options):
    """`-R`／`--repo`の値を返す。`-Rowner/repo`（値をつなげた短い形）も読む。

    `_option_value`は連結形を読まないため、`gh issue close 9 -Rowner/target`が
    別のrepositoryではなく作業中のcheckoutのIssueを検査していた（#751）。
    """
    value = _option_value(args, "--repo", "-R")
    if value is None:
        # 値を取るoptionの直後の語は値である（`--comment -Rx/y`のghは`-Rx/y`を値に取る）。
        index = 0
        while index < len(args):
            arg = args[index]
            if arg in value_options:
                index += 2
                continue
            if arg.startswith("-R") and len(arg) > 2:
                value = arg[2:]
                break
            index += 1
    return value or global_repo


def _option_values(args, *names):
    """`--name value`／`--name=value`の値を、繰り返し分すべて返す。

    `_option_value`は最初の1つしか返さない。`--label`のような繰り返し可能な
    optionは、2回目以降を見落とすと存在するlabelを見落とす。
    """
    values = []
    index = 0
    while index < len(args):
        arg = args[index]
        for name in names:
            if arg == name:
                if index + 1 < len(args):
                    values.append(args[index + 1])
                index += 1
                break
            if arg.startswith(name + "="):
                values.append(arg[len(name) + 1:])
                break
        index += 1
    return values


def _body_text(args):
    """`--body`系optionで渡された本文を返す。

    戻りは`(text, source)`。`text`が`None`のときは本文を特定できなかったことを表し、
    `source`がその理由を持つ。**特定できないことを「入っている」と扱わない。**
    `gh pr merge`のsquash messageと`gh issue create`／`gh pr create`の本文は、
    同じoption（`--body`／`-b`／`--body-file`／`-F`）で渡される。判定を複製しない
    ため、subcommandを問わずここで一本化する。
    """
    path = _option_value(args, "--body-file", "-F")
    if path is not None:
        if path == "-":
            return None, "本文がstdin（`-`）から渡されており、hookからは読めない"
        try:
            with open(path, encoding="utf-8") as handle:
                return handle.read(), f"--body-file {path}"
        except OSError as error:
            return None, f"`--body-file`の読み出しに失敗した: {error}"
    body = _option_value(args, "--body", "-b")
    if body is not None:
        return body, "--body"
    return None, "本文が渡されていない"


def _section_headings(text):
    """`## `見出しの並びを返す。字句だけで見る。Markdownの意味解釈はしない。"""
    return [heading.strip() for heading in re.findall(r"(?m)^## (.+)$", text)]


def _frontmatter_field(text, field):
    """templateの frontmatter（先頭の`---`〜`---`）から`field:`の値を返す。"""
    match = re.match(r"^---\n(.*?\n)---\n", text, re.DOTALL)
    if not match:
        return None
    field_match = re.search(
        rf"^{re.escape(field)}:\s*(.+)$", match.group(1), re.MULTILINE
    )
    if not field_match:
        return None
    return field_match.group(1).strip().strip('"')


def _issue_template_catalog():
    """`.github/ISSUE_TEMPLATE/*.md`から`{表示名: path}`と`{type:*label: path}`を作る。

    値は起票時に実際に使われる2つの手がかり、`--template`の表示名（frontmatterの
    `name:`）と`type:*` label（frontmatterの`labels:`）である。**filename には
    紐付けない。**`gh issue create --template`が受け取るのは表示名であり、
    filenameではない。
    """
    by_name = {}
    by_label = {}
    if not ISSUE_TEMPLATE_DIR.is_dir():
        return by_name, by_label
    for path in sorted(ISSUE_TEMPLATE_DIR.glob("*.md")):
        try:
            text = path.read_text(encoding="utf-8")
        except OSError:
            continue
        name = _frontmatter_field(text, "name")
        if name:
            by_name[name] = path
        labels = _frontmatter_field(text, "labels")
        if labels:
            for label in labels.split(","):
                label = label.strip()
                if label.startswith("type:"):
                    by_label[label] = path
    return by_name, by_label


def _expected_template(subcommand, args):
    """検査に使うtemplateの`(見出しの並び, path)`を返す。決められなければ`(None, 理由)`。

    `gh pr create`は`.github/pull_request_template.md`の1つしか無く、曖昧さが無い。
    `gh issue create`は5つある。**`--template`の指定があればそれを最優先する**
    （明示された意図と食い違うfallbackをしない）。無ければ`--label`のうち
    `type:*`のものを見る。**該当が0件でも複数件でも決められない。**PMの判断で、
    決められない場合は実装者ではなくこの呼び出し自体を止める
    （[#348](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/348)受け入れ条件）。
    """
    if subcommand == PR_CREATE_SUBCOMMAND:
        try:
            text = PR_TEMPLATE_PATH.read_text(encoding="utf-8")
        except OSError as error:
            return None, f"pull request templateを読めない（{error}）"
        return _section_headings(text), None

    by_name, by_label = _issue_template_catalog()
    template_name = _option_value(args, *TEMPLATE_OPTIONS)
    if template_name is not None:
        path = by_name.get(template_name)
        if path is None:
            return None, (
                f"`--template {template_name}`が`.github/ISSUE_TEMPLATE/`のどのtemplateの"
                f"`name:`とも一致しない（候補: {'／'.join(sorted(by_name)) or 'なし'}）"
            )
        return _section_headings(path.read_text(encoding="utf-8")), None

    type_labels = [
        label.strip()
        for value in _option_values(args, *LABEL_OPTIONS)
        for label in value.split(",")
        if label.strip().startswith("type:")
    ]
    matches = {label: by_label[label] for label in type_labels if label in by_label}
    if len(matches) == 1:
        path = next(iter(matches.values()))
        return _section_headings(path.read_text(encoding="utf-8")), None
    if not matches:
        return None, (
            "どのIssue templateと突き合わせるか決められない"
            "（`--template`も、templateに対応する`type:*` labelも無い）。"
            " `--template <name>`（`.github/ISSUE_TEMPLATE/*.md`の`name:`と一致する表示名）"
            " か、`type:*` labelを1つ指定する。"
        )
    return None, (
        f"どのIssue templateと突き合わせるか決められない"
        f"（`type:*` labelが複数の候補に一致した: {'／'.join(sorted(matches))}）。"
        " `--template <name>`で明示する。"
    )


def _check_body_sections(subcommand, args, moved=None):
    """`--body`系で渡された本文が、templateの`## `節を欠いていないかを見る。

    **`--body`系が付いていない呼び出しは対象外である。**対話prompt／`-e`は
    templateを経由しており、迂回にならない（module docstringの4を参照）。
    `moved`（`_moved_body_reason`の戻り）があれば、読んだ file が送る file と限らないので、denyの文に直し方を足す。
    """
    if not _has_option(args, *BODY_OPTIONS):
        return
    hint = "" if moved is None else (
        " 作業 directory を移る語があり、別の file を読んだかもしれない。"
        "`cd`を外すか、本文の file を絶対 path で書く。")
    text, source = _body_text(args)
    if text is None:
        _deny(
            f"`gh {' '.join(subcommand)}`の本文（{source}）を確認できない。{hint}"
            " templateの節が揃っているか判定できないため、確認できる形で本文を渡す。"
            " `--body-file`にfileのpathを渡すと判定できる。"
            f" 意図して確認させない場合は{SKIP_ENV}=1を付けて実行し、理由を残す。"
        )
    expected, error = _expected_template(subcommand, args)
    if expected is None:
        _deny(error)
        return
    present = set(_section_headings(text))
    missing = [heading for heading in expected if heading not in present]
    if missing:
        _deny(
            f"`gh {' '.join(subcommand)}`の本文（{source}）が、templateの節を"
            f"{len(missing)}個欠いている: {'／'.join(missing)}。{hint}"
            " `--body`はtemplateを丸ごと迂回できる経路であり、欠けた節は記載漏れとして"
            " 残る。欠けている節を本文へ足すか、templateを埋めたfileを用意して"
            " `--body-file`で渡す。"
            f" 意図して外す場合は{SKIP_ENV}=1を付けて実行し、理由を残す。"
        )


def _moved_body_reason(args, command):
    """作業 directory を移る語と、相対 path の本文 file が同じ command にあれば、`ask`の理由を返す。"""
    path = _option_value(args, "--body-file", "-F")
    if path is None or os.path.isabs(path) or _is_help(args, ()) \
            or not command_line.changes_directory(command):
        return None
    return ("gh_metadata_guard: 作業 directory を移る語と、相対 path の本文 file が同じ command にあり、"
            "節を確かめた file が送る file と同じかを決められない。file は絶対 path で書く（#977）。")


def _option_names(names):
    """診断文に出す option 名の並び。定数から作り、文面へ値を複製しない。"""
    return "／".join(f"`{name}`" for name in names)


def _check_project(subcommand, args):
    if _has_option(args, *PROJECT_OPTIONS):
        return
    _deny(
        f"`gh {' '.join(subcommand)}`にprojectの指定が無い"
        f"（{_option_names(PROJECT_OPTIONS)}のいずれかが要る）。"
        " Projects v2 boardへのitem追加は起票・作成時に必要である"
        "（CONTRIBUTINGの「起票時に設定する項目」）。"
        " #204／#205／#206は3件とも作成時に入っておらず後から追加している。"
        " 注意ではなく、作成の一部として強制している。"
        f" 意図してboardへ入れない場合は{SKIP_ENV}=1を付けて実行し、理由を残す。"
    )


def _check_base(args):
    """`gh pr create`にbaseの指定があるかを見る。**値の正しさは見ない。**

    存在するかだけを見る。`develop`と書くべきか`main`と書くべきかは、その
    Pull Requestの目的で決まり、字句からは読めない。**明示させることだけを強制する。**
    """
    if _has_option(args, *BASE_OPTIONS):
        return
    _deny(
        "`gh pr create`にbaseの指定が無い"
        f"（{_option_names(BASE_OPTIONS)}のいずれかが要る）。"
        " 省略すると`gh`はrepositoryのdefault branchを使い、"
        "このrepositoryのdefaultは`main`である。"
        " 2026-08-28にPR #250がbase `main`で作られ、baseの変更まで1時間17分かかった。"
        " 日常のPull Requestのbaseは`develop`であり、`main`は昇格と`hotfix/`でだけ使う"
        "（CONTRIBUTINGの「Branches」）。"
        " **どちらが正しいかはhookは判定しない。明示することだけを求めている。**"
        f" 意図して既定へ委ねる場合は{SKIP_ENV}=1を付けて実行し、理由を残す。"
    )


def _check_create(subcommand, args, moved=None):
    # 値を取る option の一覧は持たない。値の位置の`--help`は`_is_help`の`-`の箇条で除く（#977）。
    if _is_help(args, ()):
        # helpの表示だけを求める呼び出しは何も作らない。**metadataを要求しない。**
        return
    _check_project(subcommand, args)
    # `--base`は`gh pr create`だけが持つ。`gh issue create`へ要求しない。
    if subcommand == PR_CREATE_SUBCOMMAND:
        _check_base(args)
    _check_body_sections(subcommand, args, moved)


def _check_merge(args):
    """`gh pr merge`に`--subject`と`--body`／`--body-file`があるかを見る。

    messageを渡さないとGitHubが合成したmessageでmergeされ、検証の経緯や測定値が
    commitに残らない（main昇格の`#383`／`afc86cf`）。strategyを問わず見る。
    helpの表示は何もmergeしないため対象外である。
    """
    if _is_help(args, MERGE_VALUE_OPTIONS):
        return
    text, source = _body_text(args)
    if text is None:
        _deny(
            f"`gh pr merge`のmessageを確認できない（{source}）。"
            " messageを渡さない場合はGitHubが合成したmessageになり、"
            " 検証経緯や測定値が失われる（main昇格の`#383`／`afc86cf`で実際に起きた）。"
            " `--subject`と`--body-file`を明示する（CONTRIBUTINGの「Merge方式」）。"
        )
    if not _has_option(args, "--subject", "-t"):
        # 値は使わず、有無だけを見る。`-t`は結合形（`-ts`）でも値を渡せるため、
        # `_option_value`ではなく`_has_option`を使う（結合形は、後の`_pinned_head`が止める。#870）。
        _deny(
            "`gh pr merge`に`--subject`が無い。"
            " `--subject`と`--body-file`の両方を明示する（CONTRIBUTINGの「Merge方式」）。"
            " 省略すると、GitHubがPull Request titleで補い、messageを呼び出し側が"
            "制御できなくなる。"
        )


def _merge_selector(args):
    """`gh pr merge`のselector（PR番号・URL・branch）を返す。無ければ`None`。"""
    index = 0
    while index < len(args):
        arg = args[index]
        if arg in MERGE_VALUE_OPTIONS:
            index += 2
            continue
        if not arg.startswith("-"):
            return arg
        index += 1
    return None


def _late_hint(error, check_deadline=False):
    """期限切れの deny に足す、取れる手当て。期限切れでなければ空文字列。

    書くのは、その検査に効く期限の値と、取れる手当てだけである。何が遅かったか（gh か git か、
    commit が多いか）は推測して書かない。検査ごとに当たる原因が違い、外れた原因を書くと読んだ
    人が見当違いの所を調べる。`check_deadline` は、検査ごとの期限を持つ検査（merge の前の
    CodeRabbit とレビューの記録の検査）で真にする。Issue の close と `Done` にする item-edit の
    検査は持たない。
    範囲を分けて昇格する手順は書かない。head が `develop` でない PR は昇格と見なされず、
    記録の鎖の判定で止まる（`PROMOTION_REFS`）。
    """
    if not isinstance(error, (subprocess.TimeoutExpired, FuturesTimeout)):
        return ""
    limits = []
    if check_deadline:
        limits.append(f"検査の期限は{CHECK_DEADLINE_SECONDS}秒")
    limits.append(f"hook の実行全体の期限は{HOOK_DEADLINE_SECONDS}秒")
    limits.append(f"gh の1回の上限は{GH_TIMEOUT_SECONDS}秒")
    return (f" 照会が期限の中で終わらなかった（{'、'.join(limits)}）。"
            "1つの command に `gh pr merge`、`gh issue close`、`Done` にする"
            " `gh project item-edit` を並べたときは、全体の期限で切れる。別々の command に分けて"
            "実行する。1つだけでも起きるなら、時間を置いて再実行し、続けて起きるなら"
            "所有者に相談する（#822）。")


def _check_deadline():
    """検査1つの期限。検査の`CHECK_DEADLINE_SECONDS`と、hookの実行全体の残りの早い方。"""
    deadline = time.monotonic() + CHECK_DEADLINE_SECONDS
    return deadline if _hook_deadline is None else min(deadline, _hook_deadline)


def _gh_json(command, deadline=None):
    """`gh`を実行して標準出力を返す。**失敗は例外のまま上げる。**

    `deadline`（`time.monotonic()`の値）を渡すと、残りの時間を超えて待たない。
    期限を過ぎていれば実行せず`TimeoutExpired`を上げる。**hookの実行全体の期限
    （`_hook_deadline`）も見る。**`deadline`を渡さない呼び出し（`gh issue close`と
    `gh project item-edit`の検査）も、全体の残りを超えて待たない（#822の作業リストの3）。
    """
    if _hook_deadline is not None:
        deadline = _hook_deadline if deadline is None else min(deadline, _hook_deadline)
    timeout = GH_TIMEOUT_SECONDS
    if deadline is not None:
        timeout = min(timeout, deadline - time.monotonic())
        if timeout <= 0:
            raise subprocess.TimeoutExpired(["gh", *command], 0)
    result = subprocess.run(
        ["gh", *command],
        capture_output=True, text=True, encoding="utf-8",
        timeout=timeout, check=True,
    )
    return result.stdout


def _changed_files(repo, number, deadline):
    """Pull Request が触れる path を返す。名前を変えた file は、前の名前も入れる。"""
    return [name for name in _gh_json([
        "api", "--paginate", f"repos/{repo}/pulls/{number}/files?per_page=100",
        "--jq", ".[] | .filename, (.previous_filename // empty)",
    ], deadline).split("\n") if name]


def _review_targets(files):
    return [
        name for name in files
        if name in REVIEW_TARGET_FILES or name.startswith(REVIEW_TARGET_PREFIXES)
    ]


def _coderabbit_records(repo, number, sha, deadline=None):
    """commit 1つにある、Pull Request `number`のCodeRabbitの記録を`(記録の一覧, 表示用の文字列)`で返す。

    記録は`{"completed", "pending", "text"}`。完走は`success`かつsummaryが`Review completed`。
    **別のPull Requestの番号を持つcheck-runは、無いものとして扱う。**番号を読めない完走は、どのPull Requestの
    物か分からないので`completed`を`None`にする。進行中とそのほかは、番号を読めなくても数える。
    同じcommitのcheck-runは全件を読み（既定では、後の別のPull Requestの1件だけが返りうる）、完走の全部と、
    最新の1件を数える。終わった後も`in_progress`のまま残る古い記録がある。
    commit statusには番号が無いので照らさない。
    """
    runs = json.loads(_gh_json([
        "api", f"repos/{repo}/commits/{sha}/check-runs?check_name={CODERABBIT_CHECK_NAME}&filter=all&per_page=100",
    ], deadline)).get("check_runs", [])
    runs = [run for run in runs if run.get("name") == CODERABBIT_CHECK_NAME]
    runs.sort(key=lambda run: run.get("id") or 0, reverse=True)
    if runs:
        records, shown = [], "このPRのCodeRabbitの記録なし"
        for run in runs:
            output = run.get("output") or {}
            title, summary = output.get("title") or "", output.get("summary") or ""
            pull = CODERABBIT_PULL_NUMBER.search(summary)
            if pull and int(pull.group(1)) != number:
                continue
            completed = (run.get("status") == "completed" and run.get("conclusion") == "success"
                         and REVIEW_COMPLETED_TEXT in summary)
            if records and not completed:
                continue
            shown = shown if records else f"check-run `{title or run.get('conclusion')}`"
            records.append({
                "completed": None if completed and not pull else completed,
                "pending": run.get("status") != "completed",
                "text": f"{title} {summary}".lower(),
            })
        return records, shown
    statuses = json.loads(_gh_json([
        "api", f"repos/{repo}/commits/{sha}/statuses?per_page=100",
    ], deadline))
    # statusは履歴を全件、新しい順に返す。**進行中は最新の1件だけで見る**
    # （`Review in progress`の後に`Review rate limited`で止まった記録がある）。
    statuses = [
        item for item in statuses if item.get("context") == CODERABBIT_CHECK_NAME
    ]
    return [
        {
            "completed": item.get("state") == "success"
            and (item.get("description") or "").startswith(REVIEW_COMPLETED_TEXT),
            "pending": index == 0 and item.get("state") == "pending",
            "text": (item.get("description") or "").lower(),
        }
        for index, item in enumerate(statuses)
    ], f"status `{statuses[0].get('description')}`" if statuses else "CodeRabbitの記録なし"


def _check_coderabbit_review(args, global_repo):
    """対象fileを含むPull Requestは、CodeRabbitのreviewが完走するまでmergeさせない。

    **headのcommitだけを見ない。**CONTRIBUTINGは「依頼したreviewが走った後の対応commitは
    自己レビューで見て、投げ直さない」と定めており、review完走の後に指摘対応のcommitを
    足すとheadは`Review skipped`になる（#678の`0629fc7`）。**Pull Requestのどれかの
    commitで完走していればよい。**commitごとの確認は並列で行い、完走が見つかれば止める。
    数えるのはこのPull Requestの完走だけで、番号を読めない完走は数えない（`_coderabbit_records`）。

    **確認できない場合もdenyする。**`gh`が失敗する、応答を読めない、のいずれでも
    「完走している」とは言えない。**逃げ道は足さない**（`DESKCAT_SKIP_GH_GUARD`も効かない）。
    base（`main`の昇格を含む）は区別しない。CONTRIBUTINGの昇格の節1も、範囲が
    慎重に扱うpathに触れるときに手動reviewの対象と定めている。
    """
    if _is_help(args, MERGE_VALUE_OPTIONS):
        return
    deadline = _check_deadline()
    repo_option = _repo_option(args, global_repo, MERGE_VALUE_OPTIONS)
    selector = _merge_selector(args)
    try:
        view = ["pr", "view"] + ([selector] if selector else [])
        view += (["-R", repo_option] if repo_option else [])
        view += ["--json", "number,url"]
        info = json.loads(_gh_json(view, deadline))
        number = info["number"]
        match = re.match(r"https://[^/]+/([^/]+/[^/]+)/pull/\d+", info["url"])
        repo = match.group(1)
        files = _changed_files(repo, number, deadline)
        targets = _review_targets(files)
        if not targets:
            return
        shas = _gh_json([
            "api", "--paginate", f"repos/{repo}/pulls/{number}/commits?per_page=100",
            "--jq", ".[].sha",
        ], deadline).split()
        head_state, unnumbered = None, False
        # 新しいcommitから順に並列で見る。完走が1つでもあれば通す。
        pool = ThreadPoolExecutor(max_workers=COMMIT_CHECK_WORKERS)
        try:
            futures = {
                pool.submit(_coderabbit_records, repo, number, sha, deadline): sha
                for sha in reversed(shas)
            }
            for future in as_completed(
                futures, timeout=max(0, deadline - time.monotonic())
            ):
                records, state = future.result()
                if any(record["completed"] for record in records):
                    return
                unnumbered = unnumbered or any(record["completed"] is None for record in records)
                if futures[future] == shas[-1]:
                    head_state = state
        finally:
            # **待つ。**走っているworkerは同じ期限で終わる。待たずに抜けると、
            # denyを出してもprocessが残り、hookの時間切れでdenyが捨てられる（#751）。
            pool.shutdown(wait=True, cancel_futures=True)
    except (OSError, subprocess.SubprocessError, ValueError, KeyError,
            AttributeError, TypeError, FuturesTimeout) as error:
        _deny(
            "`gh pr merge`の対象が、CodeRabbitのreviewを要する変更かを確認できなかった"
            f"（{type(error).__name__}: {error}）。**確認できないまま通さない。**"
            f"{_late_hint(error, check_deadline=True)}"
            " この検査に解除の手段は無い（#688）。"
        )
    shown = ", ".join(f"`{name}`" for name in targets[:8])
    more = f"（ほか{len(targets) - 8}件）" if len(targets) > 8 else ""
    _deny(
        f"PR #{number}は、CodeRabbitのreviewが完走するまでmergeしない変更を含むが、"
        "どのcommitでもreviewが完走していない。"
        f" 対象file: {shown}{more}。"
        f" CodeRabbitの状態（head）: {head_state or 'commitを取得できない'}。"
        f"{' 完走の記録はあるが、どのPRのreviewかを示す番号をsummaryから読めない。' if unnumbered else ''}"
        " CONTRIBUTINGの「慎重に扱う path」に触れる変更は、reviewの完走までmergeしない。"
        " `@coderabbitai full review`の依頼は手順に従い、完走を待つ。"
        " この検査に解除の手段は無い（#688）。"
    )


def _acceptance_denial(number, body):
    """Issue本文の`受け入れ条件`の節を見て、止める理由を返す。通してよければ`None`。

    節は「受け入れ条件」を含む見出し（`##`〜`######`）から、次の同じかそれより上の階層の
    見出しまでである。字句だけで見る。
    """
    open_items = []
    found = False
    section_level = None
    for line in (body or "").splitlines():
        heading = HEADING.match(line)
        if heading:
            level = len(heading.group(1))
            if section_level is not None and level <= section_level:
                section_level = None
            if section_level is None and ACCEPTANCE_WORD in heading.group(2) and level >= 2:
                section_level = level
                found = True
            continue
        item = UNCHECKED_ITEM.match(line) if section_level is not None else None
        if item:
            open_items.append(item.group(1).strip() or "（空の項目）")
    if not found:
        return (
            f"Issue #{number}の本文に`受け入れ条件`の節が無く、照合できない。"
            " CONTRIBUTINGの「Issueの範囲」は測定可能な受け入れ条件をIssueに含めると定める。"
            " 本文へ「受け入れ条件」を含む`##`見出しの節を足し、満たしたものをチェックしてからcloseする。"
            " この検査に解除の手段は無い（#693）。"
        )
    if not open_items:
        return None
    shown = "／".join(f"`{item}`" for item in open_items[:8])
    more = f"（ほか{len(open_items) - 8}件）" if len(open_items) > 8 else ""
    return (
        f"Issue #{number}の`受け入れ条件`に未チェックの項目が{len(open_items)}件残っている: "
        f"{shown}{more}。"
        " 満たしたものをチェックし、満たせないものはIssueをopenのままにして残りを書く"
        "（CONTRIBUTINGの「検証マトリクス」の「未実行のcheckが受け入れ条件ならIssueをopenのままにする」）。"
        " この検査に解除の手段は無い（#693）。"
    )


def _unverifiable_close(error):
    _deny(
        "Issueのcloseの対象が、受け入れ条件を満たしているかを確認できなかった"
        f"（{type(error).__name__}: {error}）。**確認できないまま通さない。**{_late_hint(error)}"
        " この検査に解除の手段は無い（#693）。"
    )


def _check_issue_close(args, global_repo):
    """`gh issue close`の対象Issueの受け入れ条件に、未チェックが残っていないかを見る。

    **確認できない場合もdenyする。**逃げ道は足さない（`DESKCAT_SKIP_GH_GUARD`も効かない）。
    """
    if _is_help(args, ISSUE_CLOSE_VALUE_OPTIONS):
        return
    if (
        _option_value(args, "--reason", "-r") == NOT_PLANNED_REASON
        and (_option_value(args, "--comment", "-c") or "").strip()
    ):
        # 方針として閉じるIssue（close済みのうち3件がnot planned）。完了扱いではないため、
        # 理由のコメントが付いているときだけ受け入れ条件を見ない。boardの`Done`は完了扱いで、
        # `_check_item_done`が見る。
        return
    repo_option = _repo_option(args, global_repo, ISSUE_CLOSE_VALUE_OPTIONS)
    selector = None
    index = 0
    while index < len(args):
        if args[index] in ISSUE_CLOSE_VALUE_OPTIONS:
            index += 2
            continue
        if not args[index].startswith("-"):
            selector = args[index]
            break
        index += 1
    try:
        if selector is None:
            raise ValueError("Issueの番号またはURLが指定されていない")
        view = ["issue", "view", selector] + (["-R", repo_option] if repo_option else [])
        info = json.loads(_gh_json(view + ["--json", "number,body"]))
        reason = _acceptance_denial(info["number"], info["body"])
    except (OSError, subprocess.SubprocessError, ValueError, KeyError, TypeError) as error:
        _unverifiable_close(error)
        return
    if reason:
        _deny(reason)


def _check_item_done(args):
    """boardの`Status`を`Done`にする`gh project item-edit`の対象を見る。

    `Done`はIssueを自動closeする。Pull Request itemとDraft issueは対象外である。
    既にCLOSEDのIssueは、`Done`が閉じるものが無いため止めない。
    """
    # `_check_create`と同じく、一覧は持たない（#977）。
    if _is_help(args, ()):
        return
    if _option_value(args, "--single-select-option-id") != STATUS_DONE_OPTION_ID:
        return
    try:
        item_id = _option_value(args, "--id")
        if item_id is None:
            raise ValueError("`--id`（item id）が指定されていない")
        node = json.loads(_gh_json([
            "api", "graphql", "-f", f"query={ITEM_QUERY}", "-f", f"id={item_id}",
        ]))["data"]["node"]
        content = node["content"]
        if content["__typename"] != "Issue":
            return
        if content["state"] == "CLOSED":
            return
        reason = _acceptance_denial(content["number"], content["body"])
    except (OSError, subprocess.SubprocessError, ValueError, KeyError, TypeError) as error:
        _unverifiable_close(error)
        return
    if reason:
        _deny(reason)


def _merged_into_develop(repo, sha, deadline):
    """commit `sha` が、`develop` へ merge 済みの PR の squash の commit かを返す。"""
    pulls = json.loads(_gh_json(["api", f"repos/{repo}/commits/{sha}/pulls"], deadline))
    return any(
        pull.get("merge_commit_sha") == sha
        and pull.get("merged_at")
        and (pull.get("base") or {}).get("ref") == "develop"
        for pull in pulls
    )


def _check_promotion_commits(number, repo, base, head, deadline):
    """昇格の範囲の各 commit が、PR を通ったか、範囲を明示したレビューの記録を持つかを見る。

    `develop` の commit は、PR の squash で入ったものなら、その PR が merge の前に
    `_check_review_chain` を通っている。**`develop` の branch protection は PR を求めておらず、
    PR を通らずに入った commit がある**（2026-11-28 時点の `main..develop` に `006d12e` と
    `8137320`）。そうした commit は、`<sha>^..<sha>` を含む範囲の完了した記録があるときだけ通す。
    **記録の範囲の終わりは、昇格の範囲（`base..head`）の commit でなければならない**（#822）。
    終わりが範囲の外の記録（消えた branch、squash の前の commit）は、log の大きさで git の
    呼び出しを増やさないために照らさない。判定は前より厳しい（止めすぎの側）。
    """
    if not review_coverage.resolve(head, deadline=deadline) \
            or not review_coverage.resolve(base, deadline=deadline):
        _deny(
            f"PR #{number} の base（{base[:7]}）か head（{head[:7]}）の commit が手元に無い。"
            " `git fetch` してから merge する。"
        )
    shas = review_coverage.commits_between(base, head, deadline=deadline)
    path = review_coverage.log_path(deadline=deadline)
    # 終わりが昇格の範囲の commit でない記録は照らさない（log の大きさで git の呼び出しを
    # 増やさない。#822）。`<sha>^..<sha>` の記録の終わりは、範囲の commit そのものである。
    logged = review_coverage.within(review_coverage.completed_ranges(
        review_coverage.read_log(path) if path else []), shas)
    pool = ThreadPoolExecutor(max_workers=COMMIT_CHECK_WORKERS)
    try:
        futures = {pool.submit(_merged_into_develop, repo, sha, deadline): sha for sha in shas}
        direct = [futures[future] for future in as_completed(
            futures, timeout=max(0, deadline - time.monotonic())) if not future.result()]
    finally:
        pool.shutdown(wait=True, cancel_futures=True)
    unreviewed = [sha for sha in direct
                  if not review_coverage.covers_commit(sha, logged, head, deadline=deadline)]
    if unreviewed:
        shown = ", ".join(f"`{sha[:7]}`" for sha in sorted(unreviewed)[:8])
        _deny(
            f"昇格 PR #{number} の範囲に、PR を通らずに `develop` へ入り、その commit を含み"
            f"終わりが昇格の範囲の中にあるレビューの記録も無い commit がある: {shown}。"
            "各 commit を `<sha>^..<sha>` の範囲で、subagent（fork） の `/code-review` で"
            "見てから merge する（#814 の作業リストの9、#822）。"
        )


def _check_review_chain(number, base, head, body, deadline):
    """記録と本文の範囲が merge-base から head までつながるかを見る（`_check_review_coverage` の1と2）。

    git の呼び出しは、`deadline` を過ぎたら `subprocess.TimeoutExpired` を上げる（#822）。
    """
    if not review_coverage.resolve(head, deadline=deadline) \
            or not review_coverage.resolve(base, deadline=deadline):
        _deny(
            f"PR #{number} の base（{base[:7]}）か head（{head[:7]}）の commit が手元に無い。"
            " `git fetch` してから merge する（レビューの記録を手元の履歴で照らすため）。"
        )
    start = review_coverage.merge_base(base, head, deadline=deadline)
    if not start:
        raise ValueError("base と head の merge-base を求められない")

    def ancestor(a, b):
        return review_coverage.is_ancestor(a, b, deadline=deadline)

    # 鎖の判定では、終わりが merge-base..head の commit の記録だけを照らす。それ以外の記録は
    # 鎖に入りえない（`review_coverage` の docstring）。log が増えても git の呼び出しを増やさない（#822）。
    # 本文の範囲が log にあるかの照合（下の `missing`）は git を呼ばないので、絞る前の記録で見る。
    ends = review_coverage.commits_between(start, head, deadline=deadline)
    path = review_coverage.log_path(deadline=deadline)
    completed = review_coverage.completed_ranges(review_coverage.read_log(path) if path else [])
    logged = review_coverage.within(completed, ends)
    reached = review_coverage.uncovered(start, head, logged, ancestor)
    if reached:
        _deny(
            f"PR #{number} のレビューの記録が、merge-base（{start[:7]}）から head（{head[:7]}）"
            f"までつながっていない。{reached[:7]} から先が抜けている。"
            f" `{reached[:7]}..{head[:7]}` を subagent（fork） の `/code-review` で見る"
            "（CONTRIBUTING の「自己レビュー」）。main の文脈での実行と、ユーザーが打った"
            " `/code-review` は記録に数えない（#814 の作業リストの9）。"
        )
    written, unresolved = review_coverage.resolve_ranges(
        review_coverage.body_ranges(body), deadline=deadline)
    if unresolved:
        # CI と同じく、読めない範囲は飛ばす（`review_coverage.skipped_ranges_message`）。
        # 読めない範囲は鎖に入りえないので、飛ばしても判定は緩まない。
        hook_input.report("gh_metadata_guard: "
                          + review_coverage.skipped_ranges_message(unresolved))
    logged_set = set(completed)
    missing = [
        f"{a[:7]}..{b[:7]}" for a, b in written if (a, b) not in logged_set]
    if missing:
        _deny(
            f"PR #{number} の本文の「自己レビュー」の範囲の欄に書いた範囲のうち、手元の log に完了した"
            f"記録が無いものがある: {', '.join(missing)}。本文には、記録のある範囲だけを書く"
            "（CI は本文の範囲を読む。#814 の作業リストの9）。"
        )
    if review_coverage.body_field(body) is None:
        # CI と同じ文で知らせる（`review_coverage.broken_field_message`。#825）。つながりの判定と
        # 切り離し、merge-base と head が同じでも止める。
        _deny(f"PR #{number} の" + review_coverage.broken_field_message())
    body_reached = review_coverage.uncovered(start, head, written, ancestor)
    if body_reached:
        _deny(
            f"PR #{number} の本文の「自己レビュー」の範囲の欄に書いた範囲が、merge-base（{start[:7]}）から"
            f" head（{head[:7]}）までつながっていない。{body_reached[:7]} から先の範囲を"
            "本文に書く。"
        )


# 承認のコメント。本文の前後の空白（全角の空白、改行、tab を含む）を除いたものの**全体**が、
# 「承認」と空白と head の 40 桁の SHA だけのものを数える。行に分けず、場合分けもしない。
# 本文の中から行を探したり、字下げや空白の場合を足したりすると、そのたびに markdown の読み方の
# 端の場合が残る。他の文を含むコメント
# （承認を頼むもの、code block に承認の行を示すもの）は、全体が合わないので数えない。
# 字下げした1行だけの本文も数えるが、本文がその1行だけなら承認の意図は変わらない。
# 承認の日時や範囲の記録は、このコメントに書かず、PR の本文か別のコメントに書く（CONTRIBUTING）。
APPROVAL_RE = re.compile(r"承認\s+([0-9a-fA-F]{40})")


def _approved(comments, head):
    """所有者のアカウントのコメントに、本文の全体が `承認 <head の 40 桁の SHA>` のものがあるか。"""
    for comment in comments:
        if not isinstance(comment, dict):
            raise TypeError("コメントの形が想定と違う")
        user = comment.get("user") or {}
        if not isinstance(user, dict) or user.get("type") != "User" or comment.get("author_association") != "OWNER":
            continue
        body = comment.get("body") or ""
        if not isinstance(body, str):
            raise TypeError("コメントの本文の形が想定と違う")
        match = APPROVAL_RE.fullmatch(body.strip())
        # head の SHA は API から小文字で返る。コメントの側を小文字にそろえて比べる。
        if match and match.group(1).lower() == head.lower():
            return True
    return False


# `--match-head-commit` の値。40 桁の16進だけを数える。短い SHA は deny にする（どの commit かが
# 曖昧になり、承認した head と照らせない）。
FULL_SHA_RE = re.compile(r"[0-9a-fA-F]{40}")


def _match_head_values(args):
    """`gh pr merge` の `--match-head-commit` の値を、繰り返し分すべて返す。

    値を取る option（`MERGE_VALUE_OPTIONS`）の直後の語は値なので飛ばす
    （`--subject --match-head-commit` の `--match-head-commit` は件名である）。
    """
    values = []
    index = 0
    while index < len(args):
        arg = args[index]
        if arg == "--match-head-commit":
            if index + 1 < len(args):
                values.append(args[index + 1])
            else:
                values.append("")
            index += 2
            continue
        if arg.startswith("--match-head-commit="):
            values.append(arg[len("--match-head-commit="):])
        elif arg in MERGE_VALUE_OPTIONS:
            index += 2
            continue
        index += 1
    return values


def _is_short_cluster(arg):
    """`-` 1つの後に2文字以上が続く語（`-st`、`-tSubject`）かを返す。`--` で始まる語は当たらない。

    **gh の解釈を当てに行かず、止める側に倒す**（#870 の CodeRabbit の指摘。判断：TL）。
    `-st --match-head-commit=H` を gh が `--squash --subject` と読めば、`--match-head-commit=H` は
    件名の値になり、pin が効かない。`_match_head_values` はこの読み方をしないので、hook は pin が
    あると見て通してしまう。gh が実際にそう読むかは確かめていない。値を続けた形（`-ts`、`-Ro/r`）は
    次の語を食わないはずだが、読み方を当てにしないため、**わざと広く止める。**英字に限らず2文字
    以上で当てる。値の語も見るので、`-` で始まる件名や本文（`--subject -ab`、`--body "- …"`）も
    止まる（`=` でつなぐか `--body-file` を使えば通る）。
    """
    return arg.startswith("-") and not arg.startswith("--") and len(arg) > 2


def _pinned_head(args):
    """merge を縛る head の SHA を返す。無いか、1つでないか、40 桁でなければ deny する。

    **確認の画面で待つ間に push された commit を、前の承認で merge させない**（#853 の
    CodeRabbit の指摘）。hook が読む head は、command の開始の時点のものである。
    `gh pr merge` を `.claude/settings.json` で `ask` にすると（#814 の作業リストの11）、hook の後に
    所有者の確認が入り、その間に head が進みうる。`--match-head-commit` を渡すと、gh が実行の時点の head を照らし、
    違えば merge しない。値が2つ以上あると gh がどれを使うかに頼ることになるので、1つに限る。
    **まとめた短い option（`-st`）と値を続けた短い option（`-ts`、`-Ro/r`）は止める**（`_is_short_cluster`。#870）。
    """
    clustered = [arg for arg in args if _is_short_cluster(arg)]
    if clustered:
        _deny(
            f"`gh pr merge` に、まとめて書いた短い option か、値を続けて書いた短い option がある（{clustered}）。"
            " gh がどう読むかによっては、後ろの `--match-head-commit` が別の option の値として"
            "食われ、hook の読みと gh の読みがずれる。分けて書けば通る（`-s -t s`、`-R owner/repo`、"
            "`-` で始まる件名は `--subject=-ab`。CONTRIBUTING の「Merge方式」）。"
        )
    values = _match_head_values(args)
    if len(values) != 1 or not FULL_SHA_RE.fullmatch(values[0]):
        _deny(
            "`gh pr merge` に、head の 40 桁の SHA を書いた `--match-head-commit` が1つだけ無い"
            f"（読めた値: {values or '無し'}）。承認した head に merge を縛るために必須である"
            "（短い SHA も通さない。CONTRIBUTING の「Merge方式」）。"
        )
    return values[0].lower()


# 昇格の Pull Request の (base, head)。CONTRIBUTING の「Branches」の共有 branch である。
PROMOTION_REFS = ("main", "develop")


def _check_review_coverage(args, global_repo):
    """レビューの記録が、PR の merge-base から head まで途切れずにつながるまで merge させない。

    #814 の作業リストの9。判定は `scripts/review_coverage.py` と共有する。次の3つを見る。

    1. 手元の log（`scripts/hooks/review_record.py` が書く）の完了した記録の範囲が、
       PR の base と head の merge-base から head までつながっている。
    2. PR の本文の「自己レビュー」の範囲の欄に書いた範囲が、すべて log の完了した記録にある。
       そのうえで、本文の範囲もつながっている（CI が読むのは本文だけなので、本文を log に結び付ける）。
    3. 慎重に扱う path に触れる PR では、本文の全体が `承認 <head の 40 桁の SHA>` だけの人のコメントがある。
       **これは記録の確認であって、承認そのものの確認ではない。**所有者と AI は同じ
       account で書くので、書き手で見分けられない（承認の関門は #814 の作業リストの11）。

    昇格（base `main`、head `develop`）は1と2の代わりに、範囲の各 commit が `develop` へ merge 済みの
    PR の squash の commit か、その commit を含み、終わりが昇格の範囲の中にある完了した記録を持つかを見る
    （`_check_promotion_commits`）。3は見る。

    **確認できない場合も deny する。**逃げ道は置かない（`DESKCAT_SKIP_GH_GUARD` も効かない）。
    **限界：**fork が範囲の全部を実際に読んだかまでは確かめない。所有者が画面から merge する
    経路はこの hook を通らない。hook が時間切れになると、止める側に倒れない（Claude Code の
    hook の時間切れは拒否にならない。timeout は `.claude/settings.json` で60秒にした）。
    そのため git の呼び出しも、gh の照会と同じ期限（`_check_deadline()`。`CHECK_DEADLINE_SECONDS`
    と hook の実行全体の期限の早い方）の下で走らせ、超えたら deny する（#822）。1つの command に
    検査が並び、前の検査が全体の期限を使っていれば、検査の期限より早く期限切れになる。
    """
    if _is_help(args, MERGE_VALUE_OPTIONS):
        return
    pinned = _pinned_head(args)
    deadline = _check_deadline()
    repo_option = _repo_option(args, global_repo, MERGE_VALUE_OPTIONS)
    selector = _merge_selector(args)
    try:
        view = ["pr", "view"] + ([selector] if selector else [])
        view += (["-R", repo_option] if repo_option else [])
        view += ["--json", "number,url,baseRefOid,headRefOid,baseRefName,headRefName,body"]
        info = json.loads(_gh_json(view, deadline))
        number, body = info["number"], info.get("body") or ""
        base, head = info["baseRefOid"], info["headRefOid"]
        # 慎重に扱う path に触れない PR でも見る。確認の画面で許可した head に縛る。
        if pinned != head.lower():
            _deny(
                f"`--match-head-commit` の値（{pinned[:7]}）が、PR #{number} の head（{head[:7]}）と"
                "違う。確認の画面で許可した head でなければ merge させない。"
            )
        host, repo = re.match(r"https://([^/]+)/([^/]+/[^/]+)/pull/\d+", info["url"]).groups()
        # 昇格（`develop` → `main`）は、範囲のつながりの代わりに、各 commit が PR を通ったか、
        # レビューの記録を持つかを見る。squash の commit は記録の SHA と別物なので、
        # 昇格の範囲を記録でつなぐことはできない。承認のコメントの確認は残す。
        if (info.get("baseRefName"), info.get("headRefName")) == PROMOTION_REFS:
            _check_promotion_commits(number, repo, base, head, deadline)
        else:
            _check_review_chain(number, base, head, body, deadline)
        files = _changed_files(repo, number, deadline)
        target = (f"{host}/{repo}", info.get("baseRefName"), files)
        if not _review_targets(files):
            return target
        # bot（CodeRabbit など）のコメントは数えない。本文に head の SHA を載せることがある。
        comments = json.loads(_gh_json([
            "api", "--paginate", "--slurp",
            f"repos/{repo}/issues/{number}/comments?per_page=100",
        ], deadline))
        approved = _approved([item for page in comments for item in page], head)
    except (OSError, subprocess.SubprocessError, ValueError, KeyError,
            AttributeError, TypeError, FuturesTimeout) as error:
        # 期限切れのときは、読んだ人が取れる手当てを書く（`_late_hint`）。
        late = _late_hint(error, check_deadline=True)
        _deny(
            "`gh pr merge` の前に、レビューの記録がつながっているかを確認できなかった"
            f"（{type(error).__name__}: {error}）。**確認できないまま通さない。**{late}"
            " この検査に解除の手段は無い（#814 の作業リストの9）。"
        )
    if not approved:
        _deny(
            f"PR #{number} は慎重に扱う path に触れるが、head（{head[:7]}）の承認のコメントが無い。"
            "所有者の承認を得て、本文の全体が `承認 <head の 40 桁の SHA>` だけのコメントを書く"
            "（CONTRIBUTING の「慎重に扱う path」）。この確認は記録の確認であって、"
            "承認そのものの確認ではない。"
        )
    return target


def _merge_ask_reason(command, called, target):
    """`gh pr merge`のある command で、確認の画面を出す理由を返す。省いてよければ`None`（#977）。

    省くのは、`gh pr merge --help`（`-h`）だけの command と、決めた形（`command_line.plain_squash_merge`）の、
    この repository の`develop`への merge で、`OWNER_APPROVAL_PREFIXES`・`OWNER_APPROVAL_FILES`に触れないもの
    だけである。拒否の検査は、これより前に全部走る。`called`は`invocations`が`gh pr merge`を拾ったか、
    `target`は`_check_review_coverage`が返した（host と repository、merge 先、file）である。
    **この hook が時間切れになると、この確認も出ない。**`.claude/settings.json`の ask が、`--merge`・`--rebase`・
    `--admin`・`--auto`の分を持つ。
    """
    if not called and not command_line.merge_in_unread_place(command):
        return None
    words = command_line.plain_words(command) or []
    if words[:3] == ["gh", *MERGE_SUBCOMMAND] and len(words) == 4 and words[3] in HELP_OPTIONS:
        return None
    if SKIP_ENV in os.environ:
        why = f"環境変数 `{SKIP_ENV}` がある"
    elif not command_line.plain_squash_merge(command) or target is None:
        why = "番号・`--squash`・`--subject`・絶対 path の`--body-file`・`--match-head-commit`だけの、1つの command でない"
    else:
        repo, base, files = target
        owned = [name for name in files
                 if name in OWNER_APPROVAL_FILES or name.startswith(OWNER_APPROVAL_PREFIXES)]
        if repo != f"github.com/{REPOSITORY}" or base != "develop":
            why = f"merge 先が `{repo}` の `{base}` である"
        elif not files or len(files) >= PULL_FILES_LIMIT:
            why = "変わる file の一覧を全部は読めていない"
        elif owned:
            why = f"版ごとに所有者が承認する path に触れる（`{owned[0]}`など{len(owned)}件）"
        else:
            return None
    return f"gh_metadata_guard: Pull Request を merge する。{why}ので、人が確かめる（#977）。"


def _api_may_write(args):
    """`gh api`の引数（`api`の後ろ）が書き込みかもしれないかを返す（#852）。

    **構文は解かない。**GraphQL の本文は`mutation`の字の有無だけを見る。宛先は、`api`の直後の語が
    ちょうど`graphql`なら通す、の1点だけに使う。
    読めない形の判定と値の読み方は coderabbit_gate のものを使う。coderabbit_gate は
    ここで初めて読む。読めなければ例外になり、呼び出し側が ask にする。
    """
    import coderabbit_gate

    if coderabbit_gate._unreadable_api_args(args, False):
        return True
    if any(API_LINE_CONTINUATION in arg for arg in args) or _has_option(args, API_INPUT_OPTION):
        return True
    if any(API_MUTATION_WORD in arg or arg.startswith(API_FILE_MARK) for arg in args):
        return True
    fields = coderabbit_gate._option_values(args, API_FIELD_OPTIONS)
    if any(value.partition("=")[2].startswith(API_FILE_MARK) for value in fields):
        return True
    if args[:1] == [API_GRAPHQL_ENDPOINT]:
        return False
    methods = coderabbit_gate._option_values(args, API_METHOD_OPTIONS)
    if methods:
        return any(method.upper() != API_READ_METHOD for method in methods)
    return _has_option(args, *API_FIELD_OPTIONS)


def _is_comment_write(command):
    """command の全体が、コメントの書き直しか、review thread への返信か解決の1つだけかを返す（#977）。

    解決は、`API_THREAD_RESOLVE`の query を`-f`で渡す形だけを通す。書き直しと返信で
    通すのは、宛先・method・本文が1つずつで、ほかの語が無い形だけである。本文は`-f body=<文>`か、
    `-F body=@<絶対 path>`で渡す。`-f`の本文が`@`で始まる1語なら、`-F`との取り違えで path の字を書き込みうるので
    通さない。`--jq`は、field の名前だけの形（`.html_url, .body`など）に限って1つ付けてよい。秘密の走査と CodeRabbit への依頼の検査は、別の hook が前と同じに掛ける。
    """
    words = command_line.plain_words(command)
    if not words or words[:2] != ["gh", *API_SUBCOMMAND]:
        return False
    targets, methods, bodies, fields = [], [], [], []
    rest = iter(words[2:])
    for word in rest:
        if word in API_METHOD_OPTIONS:
            methods.append(next(rest, ""))
        elif word in API_FIELD_OPTIONS:
            bodies.append((word in ("-f", "--raw-field"), next(rest, "")))
        elif word in API_JQ_OPTIONS:
            fields.append(next(rest, ""))
        else:
            targets.append(word)
    if len(fields) > 1 or not all(API_JQ_FIELD.fullmatch(field) for field in fields):
        return False
    if not len(targets) == len(bodies) == 1:
        return False
    raw, body = bodies[0]
    if targets == [API_GRAPHQL_ENDPOINT]:
        return raw and not methods and API_THREAD_RESOLVE.fullmatch(body) is not None
    if len(methods) != 1:
        return False
    target = API_COMMENT_WRITES.get(methods[0])
    return (target is not None and target.fullmatch(targets[0]) is not None
            and re.match(r"body=(?!@\S*\Z)" if raw else "body=@/", body) is not None)


@functools.lru_cache(maxsize=1)
def _split_calls(command):
    """前の語に付いた`;`・`|`・`&&`で切り直した`gh`の呼び出しを返す（`_only_reads_merge_fields`だけに使う。#977）。

    **書き込みの判定には使わない。**後ろの別の command の語で余分な確認が出ても、確認が消えるよりよい。
    呼び出しごとに解き直すと、行の数の2乗で遅くなるので、1回だけ作る。
    """
    return [call for segment in dict.fromkeys(command_line.segments(command))
            for call in command_line.invocations(command_line._split_glued_separators(segment), "gh")]


def _api_target(args):
    """`gh api`の引数から宛先の語を返す。画面の文だけに使う。

    宛先が path 1つでないか、`API_SAID_OPTIONS`のほかの option（`--hostname`・`-H`など）か、値の無い option があれば`None`。
    """
    targets = []
    rest = iter(args)
    for arg in rest:
        name, equal, _ = arg.partition("=")
        if arg in API_SAID_OPTIONS:
            if next(rest, None) is None:
                return None
        elif not arg.startswith("-"):
            targets.append(arg)
        elif not (equal and name in API_SAID_OPTIONS):
            return None
    return targets[0] if len(targets) == 1 and API_TARGET.fullmatch(targets[0]) else None


def _api_write_reason(command):
    """確認の画面の文を返す（#977）。

    **言い切るのは、command の全体が`gh api`1つだけで、引数を全部読めたときだけである。**ほかの command や変数が
    あると、別の command の option や2つ目の書き込みを取り違えるので、読み解けなかったので止めたと書く。
    **判定はしない。**止めるかは`_api_may_write`が決めた後である。値は、秘密を含みうるので文に出さない。
    """
    import coderabbit_gate

    done = API_DONE_NOTE if all(word in command for word in (API_FIELD_UPDATE, STATUS_DONE_OPTION_ID)) else ""

    def unread(why):
        return f"gh_metadata_guard: `gh api`の呼び出しを読み解けなかったので止めた（{why}）。{done}{API_WRITE_GUIDE}"

    words = command_line.plain_words(command) or []
    if words[:2] != ["gh", *API_SUBCOMMAND]:
        return unread("`gh api`1つだけの command でなく、ほかの command・変数・redirect などがある")
    args = words[2:]
    reasons = coderabbit_gate._unreadable_api_args(args, False)
    if reasons:
        return unread("、".join(reasons))
    fields = coderabbit_gate._option_values(args, API_FIELD_OPTIONS)
    names = [name for name, equal, _ in (field.partition("=") for field in fields)
             if equal and re.fullmatch(r"[\w\[\]]+", name)]
    target = _api_target(args)
    has_input = _has_option(args, API_INPUT_OPTION)
    if target is None or len(names) != len(fields):
        return unread("宛先か、送る field か、ほかの option の働きを決められない")
    if coderabbit_gate._is_graphql(target):
        said = target == API_GRAPHQL_ENDPOINT and names == ["query"] and not has_input
        operation = API_MUTATION_NAME.match(fields[0]) if said else None
        if operation is None or "#" in fields[0] or fields[0].count(API_MUTATION_WORD) > 1:
            return unread("GraphQL の本文が、何を書き込むかを決められない")
        return (f"gh_metadata_guard: GraphQL の mutation で GitHub に書き込む（最初の操作は`{operation.group(1)}`。"
                f"後ろに並ぶ操作は、ここに出ない）。{done}{API_WRITE_GUIDE}")
    methods = coderabbit_gate._option_values(args, API_METHOD_OPTIONS)
    # method が無ければ、field か`--input`があるとき`gh`は POST で送る。
    method = (methods[0] if methods else "POST" if fields or has_input else API_READ_METHOD).upper()
    if method == API_READ_METHOD or not re.fullmatch("[A-Z]+", method):
        return unread("method か、値を読む file を決められない")
    what = [f"`{name}`" for name in dict.fromkeys(names)]
    if has_input:
        what.append("`--input`の中身")
    path, query, _ = target.partition("?")
    if query:
        what.append("宛先の`?`の後ろ")
    return (f"gh_metadata_guard: `{path}`に、`{method}`で書き込む"
            f"（送る物：{'、'.join(what) or 'なし'}）。{API_WRITE_GUIDE}")


API_DONE_NOTE = "**board の`Status`を`Done`にする操作で、受け入れ条件が済んでいるかは、この検査では見ていない。**"
API_WRITE_GUIDE = (
    "`gh api`には、`gh pr merge`などの前の検査が掛からないので、確認の画面で止める（#852）。"
    "同じ操作に gh の subcommand があれば、そちらを使う。"
    "この repository のコメントの書き直し（`-X PATCH`）と review thread への返信（`-X POST …/replies`）は、"
    "宛先・method・本文（`-f body=<文>`か`-F body=@<絶対 path>`）だけの1つの command なら、確認は出ない（#977）。"
    "thread を解決する`resolveReviewThread`も、`-f query=…`に ID を直に書いて1つだけ呼ぶなら出ない。"
    "`--jq`は、field の名前だけの形（`.html_url, .body`など）を1つだけ付けてよい。"
)


def _only_reads_merge_fields(call, command):
    """`merge`の字があり、どれも、読む field の位置にある決めた名前の中だけにあるかを返す（#977）。構文は解かない。

    読む field の位置は、`"`の外では、`--jq`の値の`.`・`{`・`,`の後ろと GraphQL の query の全体、`"`の中では
    `--jq`の`\\(.名前)`だけである。検索の語、比べる値、
    file の名前にあれば、`gh pr view`では同じことを読めないので止めない。
    `call`は`invocations`が返した引数である。前の語に付いた`;`・`|`・`&&`の後ろの、別の command の語が
    混ざっていれば見ない。区切り直した呼び出しも`invocations`が返すので、そちらで見る。
    """
    found = False
    for before, arg in zip(["", *call], call):
        rest = arg
        if before in API_JQ_OPTIONS or arg.startswith("--jq="):
            rest = API_MERGE_JQ.sub(
                lambda match: API_MERGE_JQ_IN_STRING.sub(r"\1", match.group(1) or match.group(2)), arg)
        elif API_QUERY_ARG.match(arg) and API_GRAPHQL_ENDPOINT in call:
            rest = API_MERGE_QUERY.sub(lambda match: match.group(1) or "", arg)
        if API_MERGE_WORD.search(rest):
            return False
        found = found or rest != arg
    return found and call in _split_calls(command)


API_MERGE_FIELD_REASON = (
    "gh_metadata_guard: 読むだけの`gh api`に merge の状態の field の名前があり、merge を見張る設定の確認が出る（#977）。"
    "この field は、`gh pr view <N> --json mergeStateStatus,mergeable,mergeCommit,mergedAt,state`のうち要る物を"
    "（merge の前の`merge_commit_sha`は`potentialMergeCommit`）、"
    "別の Bash の呼び出しで読む（commit から Pull Request を探すときは`gh pr list --state merged --search <SHA>`）。"
    "`gh api`には、ほかに要る field だけを残す。script や file に移して通さない。"
)


def _api_rewrite_reason(args):
    """確認の出ない同じ操作がある GraphQL の mutation なら、書き直し方を返す（#977）。

    並ぶ操作が、board の書き込みだけか、thread の解決2つ以上だけのときに限る。ほかの操作が
    1つでも混ざれば`None`を返し、確認の画面のままにする。操作は`<名前>(input:`の字で数え、構文は解かない。
    `Status`を`Done`にする値か、`iterationId`か、`--input`があるか、query が1つでないか、`mutation`で始まらないか、
    数え落としうる`#`があるときも`None`を返す。
    """
    import coderabbit_gate

    if args[1:2] != [API_GRAPHQL_ENDPOINT] or any(STATUS_DONE_OPTION_ID in arg for arg in args):
        return None
    if _has_option(args, API_INPUT_OPTION) or any(API_ITERATION_WORD in arg for arg in args):
        return None
    queries = [field for field in coderabbit_gate._option_values(args, API_FIELD_OPTIONS) if field.startswith("query=")]
    if len(queries) != 1 or "#" in queries[0]:
        return None
    if not queries[0].removeprefix("query=").lstrip().startswith(API_MUTATION_WORD):
        return None
    operations = API_MUTATION_CALL.findall(queries[0])
    if operations and set(operations) <= API_BOARD_WRITES:
        return API_BOARD_REASON
    if len(operations) > 1 and set(operations) == {"resolveReviewThread"}:
        return API_RESOLVE_REASON
    return None


def _api_split_reason(command):
    """`gh api`1つだけの command と読めないか、値や option を読めない形なら、書き直し方を返す（#977）。

    `plain_words`と`_unreadable_api_args`で読めた command は、書き直しても変わらないので`None`を返し、確認の画面のままにする
    （働きを決められない option がある形も同じ）。`gh api`1つだけでも、引用の外の`[`や値の中の`$`があれば読めない。
    """
    import coderabbit_gate

    words = command_line.plain_words(command) or []
    if words[:2] == ["gh", *API_SUBCOMMAND] and not coderabbit_gate._unreadable_api_args(words[2:], False):
        return None
    return API_SPLIT_REASON


API_SPLIT_REASON = (
    "gh_metadata_guard: `gh api`の呼び出しを読み解けないので止めた（#977）。"
    "`gh api`だけの1行の command に分け、file への書き出し・ほかの command とは別の呼び出しにする。"
    "option は`-X PATCH`のように値と離して1つずつ書き、値は単引用で囲んで字のまま書く。"
    "`$`・backtick は使わない。送る文に要るときだけ、その field を`-F <field名>=@<絶対 path>`にする。"
    "宛先の owner と repository は字のまま書く（`-R`・`{owner}`を使わない）。"
    "見本の字なら、Write で file に書く。script に移して通さない。直せなければ止めて知らせる。"
)
API_BOARD_REASON = (
    "gh_metadata_guard: board の書き込みは、確認の画面が出る GraphQL でなく、次の形で書き直す（#977）。"
    "欄の値は`gh project item-edit --id <itemのID> --project-id <projectのID> --field-id <欄のID>`に、"
    "`--date`・`--single-select-option-id`・`--text`・`--number`のどれか1つを付ける。"
    "追加は`gh project item-add <boardの番号> --owner <所有者> --url <IssueかPull RequestのURL>`。"
    "どれも1件ずつ、字のままの値で、別の Bash の呼び出しにする。`Status`を`Done`にする操作は、先に承認が要る。"
)
API_RESOLVE_REASON = (
    "gh_metadata_guard: thread の解決を2つ以上並べると確認の画面が出るので、1つずつ、別の Bash の呼び出しにする（#977）。"
    "`gh api graphql -f query='mutation { resolveReviewThread(input: {threadId: \"<threadのID>\"})"
    " { thread { isResolved } } }'`の形で、ID を字のまま書けば、確認は出ない（ID の頭が`PRRT_kwDOTg9Ros`のときだけ）。"
    "閉じてよいかの条件（CONTRIBUTING の「Merge前の確認」）は、画面が出なくても同じ。"
)


def main():
    # 全体の期限は、入力を読む前から数える（#822の作業リストの3）。終わったら戻す。同じprocessで
    # 後から検査の関数を呼ぶ（testの）ときに、古い期限を引き継がせない。
    global _hook_deadline
    _hook_deadline = time.monotonic() + HOOK_DEADLINE_SECONDS
    try:
        return _main()
    finally:
        _hook_deadline = None


def _main():
    skip = os.environ.get(SKIP_ENV) == "1"
    try:
        payload = hook_input.read_payload()
    except hook_input.HookInputError as error:
        # 読めない入力を通さない。通すと、日本語の`--subject`を付けた
        # `gh pr merge`が、解除できないはずのレビューの記録の検査ごと素通りしうる。
        hook_input.report(f"gh_metadata_guard: hookの入力を読めないので止める（{error}）")
        return hook_input.BLOCK
    command = command_line.command_from(payload)
    if command is None:
        return 0
    # `gh api`の ask は、全部の呼び出しを見た後に返す。先に返すと、後ろの deny が ask に弱まる（#852）。
    api_reason = None
    # 本文 file の ask も、同じく後で返す（#977）。
    moved_reason = None
    merge_called, merge_target = False, None
    # repository を読む検査の組だけを見る。**skipの指定に関わらず止める**（#977）。
    repeated = command_line.gh_repeated_repo_reason(command, (MERGE_SUBCOMMAND, ISSUE_CLOSE_SUBCOMMAND))
    if repeated:
        _deny(repeated)
    # **検査するのは`invocations`が拾った`gh`の呼び出しだけである。**`gh`の綴りで先に抜けない
    # （`"g"h pr merge`も bash は gh として実行する。#983）。
    for call in command_line.invocations(command, "gh"):
        args = call
        # **subcommandより前のglobal optionを外す。**外さないと`gh --repo o/r pr create`の
        # ように1語足すだけで検査が抜ける（#325で実測）。
        global_repo = (
            command_line.global_option_value(args, "gh", "--repo")
            or command_line.global_option_value(args, "gh", "-R")
        )
        args = command_line.skip_global_options(args, "gh")
        hidden = command_line.gh_misplaced_option_hides(args, GUARDED_SUBCOMMANDS)
        if hidden:
            # **skipの指定に関わらず止める。**解除の手段を足さない（#873）。
            _deny(command_line.gh_misplaced_option_reason(hidden))
        # 別名（`gh pr new`）は、元の組として検査する（#873）。
        if args[:1] == list(API_SUBCOMMAND) or command_line.gh_misplaced_option_hides(
                args, (API_SUBCOMMAND,)):
            # **skipの指定に関わらず ask にする。**`api`が読めない option の陰にある形
            # （`gh --method POST api …`）も、書き込みかもしれないとして ask にする（#852）。
            try:
                if args[:1] != list(API_SUBCOMMAND) or _api_may_write(args[1:]):
                    if not _is_comment_write(command):
                        rewrite = None if skip else _api_rewrite_reason(args) or _api_split_reason(command)
                        if rewrite:
                            _deny(rewrite)
                        api_reason = api_reason or _api_write_reason(command)
                elif not skip and _only_reads_merge_fields(call, command):
                    _deny(API_MERGE_FIELD_REASON)
            except Exception as error:
                api_reason = ("gh_metadata_guard: `gh api`が書き込みかを判定できなかった（coderabbit_gate を"
                              f"読めないか、判定の途中の例外。{type(error).__name__}: {error}）。"
                              "確認の画面で止める（#852）。")
        head = command_line.gh_command_head(args)
        if head in CREATE_SUBCOMMANDS:
            try:
                if not skip:
                    moved = _moved_body_reason(args[2:], command)
                    _check_create(head, args[2:], moved)
                    moved_reason = moved_reason or moved
            except Exception as error:
                # merge と close／item-edit と同じく、予想しない例外で exit 1 になって検査を
                # しないまま通らないよう、分類を出して exit 2 で止める（#833）。同じ command で
                # 後ろに並ぶ検査も、止めれば走らずに済む。`_deny` の `SystemExit` は受けない。
                hook_input.report("gh_metadata_guard: Issue／Pull Request の作成の前の検査の途中で"
                                  f"予想しない例外が出たので止める（{type(error).__name__}: {error}）")
                return hook_input.BLOCK
        elif head == MERGE_SUBCOMMAND:
            merge_called = True
            try:
                if not skip:
                    _check_merge(args[2:])
                # **skipの指定に関わらず走らせる。**解除の手段を足さない（#688）。
                _check_coderabbit_review(args[2:], global_repo)
                # **skipの指定に関わらず走らせる。**解除の手段を足さない（#814 の作業リストの9）。
                merge_target = _check_review_coverage(args[2:], global_repo)
            except Exception as error:
                # 例外のまま終わると exit 1 になり、Claude Code は tool を止めない。merge の前の
                # 検査の途中の失敗で `gh pr merge` が素通りしないよう、分類を出して exit 2 で止める
                # （#814 の作業リストの9）。`_deny` の `SystemExit` は `Exception` ではないので受けない。
                hook_input.report("gh_metadata_guard: merge の前の検査の途中で予想しない例外が"
                                  f"出たので止める（{type(error).__name__}: {error}）")
                return hook_input.BLOCK
        elif head in (ISSUE_CLOSE_SUBCOMMAND, ITEM_EDIT_SUBCOMMAND):
            try:
                if head == ISSUE_CLOSE_SUBCOMMAND:
                    # **skipの指定に関わらず走らせる。**解除の手段を足さない（#693）。
                    _check_issue_close(args[2:], global_repo)
                else:
                    _check_item_done(args[2:])
            except Exception as error:
                # 予想した例外は各検査が受けて deny する（`_unverifiable_close`）。それ以外
                # （AttributeError など）で exit 1 になると、Claude Code は tool を止めず、受け入れ条件
                # を確かめないまま Issue が閉じる。merge と同じく、分類を出して exit 2 で止める
                # （#822 の作業リストの2）。`_deny` の `SystemExit` は `Exception` ではないので受けない。
                hook_input.report("gh_metadata_guard: Issue の close の前の検査の途中で予想しない例外が"
                                  f"出たので止める（{type(error).__name__}: {error}）")
                return hook_input.BLOCK
    # 字句で決められない段は、skip の指定に関わらず止めて書き直させる（#983・#977）。
    reason = command_line.unreadable_command_reason(command)
    if reason:
        _deny(reason)
    if command_line.merge_beside_heredoc(command):
        _deny("heredoc と`gh pr merge`が同じ command にあり、merge の前の検査を掛けられない。本文の file を先に書き、"
              "gh は単独の command で実行する。見本の字なら、file に置く（#977）。")
    reason = api_reason or moved_reason or _merge_ask_reason(command, merge_called, merge_target)
    if reason:
        _decide(reason, "ask")
    return 0


if __name__ == "__main__":
    sys.exit(main())
