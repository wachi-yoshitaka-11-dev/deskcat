#!/usr/bin/env python3
"""CodeRabbitのreviewを起動するcommandを、規則に反するものは`deny`、それ以外は人間の許可を求める形で止める。

Claude CodeのPreToolUse hookとして、Bash tool呼び出しの前に走る。stdinからhookの
入力JSONを読み、`tool_input.command`だけを見る。実行はしない。

**止めるのはreviewを起動するものだけである。**判定は「`@coderabbitai`と同じ行に
`review`という語があるか」の1点で入る。**枠を消費する操作の名前はどれも`review`を含む。**
`rate limit`、`resolve`、`help`は素通りする。**免除listを持たせると、`rate limit`で
始めて後ろに`full review`を置く形で抜ける**（実測した）。

**返す判定は次のとおりである**（#781・#977）。

1. **`full`の付かない`review`は`deny`。**CONTRIBUTINGの「手動で依頼する前に状態を確認する」は
   初回を`full review`と定め、`review`は新しい変更だけを見るため、reviewがまだ走っていない
   PRでは空振りして枠だけ消える。**`full`の付かない`review`が正しい場面は無い**
   （再依頼の例外も`full review`である）。人間の依頼も`full review`と書けば通る。
2. **対象PRでCodeRabbitのreviewが既に走っているなら、`full review`も`deny`。**完走
   （`Review completed`）、または進行中（`Review in progress`）のcommitが1つでもあれば走っている。
   **例外は、走っていない原因がcheckの説明文の`Review rate limited`か
   `Review stopped after lock loss`だけのとき**で、この場合は下の`ask`に戻る。
3. **`gh api`の引数に`$`かバッククォートがあれば`deny`。**値を書けば読めるので、人間に聞かずに書き直させる（#977）。
4. **初めての`full review`の依頼は、決めた形なら確認なしで通す**（`_is_first_request`。#977）。通すときは、
   受け付けを確かめる手順をClaudeに伝える（`additionalContext`）。
5. **それ以外の`full review`は`ask`。**対象のPR番号やcheckの状態を判定できないとき
   （`gh`の失敗、graphqlなど宛先を読めない`gh api`、本文を読めない経路）も`ask`である。
   **判定できないことを素通りにしない。**字句で決められない段は、`command_line.unreadable_command_reason`が
   理由を返せば`deny`にし、書き直させる（#983・#977）。検査するのは`command_line.invocations`が拾った
   `gh`の呼び出しだけで、`gh`の綴りでは先に抜けない。

**`ask`は人間に届くか**（#781。2026-11-20に公式資料で確認した）。
https://code.claude.com/docs/en/permission-modes は、hookによる`ask`には
「auto modeでもpromptを出す」と書く（hookの`ask`にはclassifierが関与しない）。
https://code.claude.com/docs/en/hooks は、auto modeのhookの`ask`は
「通常はpermission promptへ送られ、classifierは決めない」と書き、promptに答える人がいない
`-p`の実行では、Claude Codeが呼び出しを拒否してreasonをClaudeに返すと書く。
**資料の上では、auto modeの`ask`は人間に届く。**2026-11-19に`ask`をすり抜けた3回の原因は
資料からは説明できず、**未確認のままである。**`dontAsk`と`bypassPermissions`での`ask`の扱いは、
読んだ範囲に記述が無い。**そのため、`ask`に頼る範囲を最小にした。**規則に反すると
字句と記録で決まるもの（上の1と2）と、書き直せば判定できるもの（3）は`deny`にし、人間の判断が要るもの（4に当たらない`full review`、再依頼の条件に当たりうる場合、
判定できない場合）と、本文を読めず判定できない経路だけを`ask`にする。**確認のために実際に`@coderabbitai`へ投稿はしていない。**

**環境変数によるバイパスを設けていない。**他のhookの`SKIP_ENV`に当たるものが無いのは
意図である。**AIが自分で外せる抑制は抑制ではない。**この判断は#240で人間が決めた。

**2026-08-28に、承認を経ずに通る経路を3つ塞いだ**（PR #254のreviewで出た）。
`-X GET -X POST`の後勝ち、`--input <file>`、`-F key=@<path>`。**3つとも実測で再現した。**

**2026-08-29に、本文を読めない場合の扱いを素通りからaskへ変えた。**
**`-F body=@-`は意図して選べる経路であり、外したい側が自分で選べる穴だった。**
誤検知の代償は人への確認1回で、見逃しの代償はこのhookが在る理由そのものである。

なぜ必要か。**AIはこの型の失敗を繰り返した。**

1. #153（1 file、+2 −1）に対し、誰も頼んでいないreviewを取りに行き`rate limit`を投げた
2. PR #146／#148／#150。待ち時間を告げられているのに`rate limit`を約60秒ごとに
   投げ続け、**34件**のゴミコメントを積んだ
3. PR #238／#239。承認なしに`full review`を連投し、2本目が`Review rate limited`で
   空振りして安全に関わる変更のreviewが59分止まった
4. 2026-11-19。規則を開かずに`@coderabbitai review`を3回投げた（#781）。うち2回は
   reviewが走った後の直しの commit、1回は初回で空振りした。

**AI側の記憶には禁止規則が既にあり、すべて破った。**記憶は参照するかどうかが
AIの判断に依存する。**同じ型を記憶では止められていない。**そのため機構で止める。

**判定は字句と、対象PRのcheck-runの状態で行う。**意味は判定しない。
GitHubの読み方と、読めないときに通さない扱いは
`gh_metadata_guard.py`の完走の判定に揃えた。
"""

import json
import os
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from concurrent.futures import TimeoutError as FuturesTimeout

import command_line
import gh_metadata_guard as guard

# `@coderabbitai`を呼ぶ本文が渡されうるsubcommand。`gh`の呼び出しに続く2語で見る。
# `gh api`は1語だが、`gh api ... -f body=@coderabbitai ...`の形で投げられるため含める。
COMMENT_SUBCOMMANDS = (("pr", "comment"), ("issue", "comment"), ("pr", "review"))
API_SUBCOMMAND = ("api",)

# `gh api`で読み取りと明示されたmethod。**この場合はcommentを投げられない。**
# `-f`を付けると`gh`は既定でPOSTになるが、`-X GET`を明示すると読み取りのままである。
# **endpointのwhitelistは作らない。**`gh api graphql`のmutationでもcommentは投げられ、
# **endpoint名からは判別できない。**methodだけで絞る。
READ_ONLY_METHODS = ("get", "head")
METHOD_OPTIONS = ("-X", "--method")

# 止める対象。**`review`という語が現れたら止める。**
# `full review`は完全なreview、`review`はincrementalで、**どちらも枠を1件消費する。**
# incrementalは#910の決定で自動reviewを無効にしているこのrepositoryでは必ず空振りするが、
# **空振りでも枠は消える**（2026-08-24に実測）。
#
# **語の並びを列挙するのではなく、`review`の1語だけを見る。**列挙すると
# `full-review`のような表記の揺れで抜ける。**枠を消費する操作の名前は
# どれも`review`を含む**ため、これで足りる。
REVIEW_WORD = re.compile(r"\breview\b")

# 枠を消費しない操作。**別扱いにしていない。**いずれも`review`という語を含まないため、
# 上の判定で自動的に素通りする。**免除listを持たせると、`rate limit`で始めて
# 後ろに`full review`を置く形で抜けてしまう**（実測した）。
NOT_A_REVIEW = ("rate limit", "resolve", "help", "configuration", "status")

MENTION = "@coderabbitai"


def _note(message):
    """素通りさせた理由をstderrへ1行で残す。**判定は変えない。**

    hookのstdoutは`permissionDecision`のJSONに使うため、**診断はstderrへ出す。**
    素通りはこのhookの設計であって異常ではないが、**黙って通ると
    「止めているはず」と食い違ったことに気付けない。**
    """
    sys.stderr.write(f"coderabbit_gate: {message}\n")


class AskStop(Exception):
    """この呼び出しの判定が`ask`になった。**`main`が集め、`deny`を優先してから出す。**"""

    def __init__(self, reason):
        super().__init__(reason)
        self.reason = reason


def _ask(reason):
    """この呼び出しの判定を`ask`にする（人間へ許可を求める）。

    **`deny`ではない。**AIの独断を止めるのが目的であり、人間の依頼を塞ぐのではない。
    **その場で終了しない。**同じcommandの後ろの呼び出しに`deny`があれば`deny`を優先する
    （先の呼び出しの`ask`で抜けると、後ろの`deny`が`ask`に下がる）。
    """
    raise AskStop(reason)


def _emit_ask(reason):
    json.dump(
        {
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "ask",
                "permissionDecisionReason": reason,
            }
        },
        sys.stdout,
    )
    sys.stdout.write("\n")
    raise SystemExit(0)


def _deny(reason):
    """PreToolUse hookとして、人間の許可も求めずに拒否して終了する。

    **規則に反すると字句と記録で決まるものと、書き直せば判定できるものだけに使う。**`ask`が人間に届かなかった
    と見られる事例があり（#781）、届かないなら`ask`はAIの判断で通る。
    """
    json.dump(
        {
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": reason,
            }
        },
        sys.stdout,
    )
    sys.stdout.write("\n")
    raise SystemExit(0)


# `full review`。`full-review`の表記の揺れも`full`付きとして扱う（`ask`の側に残す）。
FULL_REVIEW = re.compile(r"\bfull[\s\-]+review\b")

# 行の区切り。**`str.splitlines()`は使わない**（`_review_kinds`の注を見る）。
LINE_BREAK = re.compile(r"\r\n|\r|\n")


def _review_kinds(text):
    """`@coderabbitai`と同じ行にある`review`の種類を返す。戻りは`{"full", "bare"}`の部分集合。

    **行単位で見る。**CodeRabbitへのcommandは`@coderabbitai <command>`の形で書き、
    1つのcommentに複数書ける。**本文全体で見ると、mentionと無関係な行の`review`まで
    拾う**（「reviewで出た指摘を反映した」という返信を止めてしまう）。
    **mentionの直後の1語だけで見ると、`rate limit`で始めて後ろに`review`を置く形で抜ける。**
    同じ行という範囲がその中間である。

    **`full review`を取り除いた後に`review`が残れば`bare`である。**
    `full review`と`review`が同じ行にあっても`bare`を落とさない。
    **止めすぎる側へ倒す。**
    """
    kinds = set()
    # **改行（`\r\n`／`\r`／`\n`）だけで分ける。**`splitlines()`はU+2028・U+2029・`\x0b`・
    # `\x0c`・`\x1c`〜`\x1e`・`\x85`でも切るため、mentionと`review`の間にそれを置くと
    # 別の行になって素通りする（`splitlines()`で分けた場合）。
    for line in LINE_BREAK.split(text.lower()):
        if MENTION not in line:
            continue
        rest = line.split(MENTION, 1)[1]
        if not REVIEW_WORD.search(rest):
            continue
        if FULL_REVIEW.search(rest):
            kinds.add("full")
        if REVIEW_WORD.search(FULL_REVIEW.sub(" ", rest)):
            kinds.add("bare")
    return kinds


# 本文が載りうるoption。`gh api`は`-f body=...`を複数持てるため、**全件を見る。**
# `gh_metadata_guard.py`の`_option_value`は最初の1件だけを返すので使えない。
BODY_OPTIONS = ("--body", "-b", "-f", "--field", "--raw-field", "-F")
BODY_FILE_OPTIONS = ("--body-file",)

# `gh api`はbody全体をfileから読める（`-`はstdin）。**`BODY_OPTIONS`では拾えない。**
# 値がpathであって本文ではないためである。**塞ぐまでは`--input`に本文を置けば
# 素通りした**（2026-08-28に実測）。
INPUT_OPTIONS = ("--input",)

# `-F`／`--field`は値の`@<path>`をfileとして読む（`@-`はstdin）。
# **`-f`／`--raw-field`は展開せず、文字列のまま送る**（`gh api --help`で確認した）。
# そのため`@`の展開はこの2つの綴りにだけ当てる。**`-f body=@x`をfileとして読むと、
# 実際には送られない内容でaskを出すことになる。**
FIELD_FILE_OPTIONS = ("-F", "--field")


def _option_values(args, names):
    """`--name value`と`--name=value`の値を**全件**返す。

    短縮形の連結（`-fbody=...`）は拾わない。`gh`はこの形を受けるが、
    **拾おうとすると`-F`のような別optionの値まで巻き込む。**取りこぼす側へ倒す。
    """
    found = []
    index = 0
    while index < len(args):
        arg = args[index]
        for name in names:
            if arg == name:
                if index + 1 < len(args):
                    found.append(args[index + 1])
                index += 1
                break
            if arg.startswith(name + "="):
                found.append(arg[len(name) + 1:])
                break
        index += 1
    return found


def _read_body(path, source):
    """fileから本文を読む。戻りは`(本文のlist, 読めなかった理由のlist)`。

    **読めなかったことを呼び出し側へ返す。**以前は空を返して素通りさせていたが、
    **それは外したい側が自分で選べる穴だった**（`-F body=@-`と書けば検査を抜けられる）。
    扱いは`_check`が決める。

    **握りつぶさない。**分類してstderrへ残す
    （AGENTS.mdの「エラーを握りつぶさず、分類、ログ、カウンタを用意する」）。

    **`source`にどのoptionから来たかを渡す。**読める経路が3つ（`--body-file`／
    `--input`／`-F key=@path`）あるため、**どれが読めなかったかを書かないと
    記録から経路を辿れない。**
    """
    if path == "-":
        reason = f"`{source}`のstdin（`-`）から渡されており、hookからは読めない"
        _note(f"本文が{reason}")
        return [], [reason]
    try:
        with open(path, encoding="utf-8") as handle:
            return [handle.read()], []
    except OSError as error:
        reason = f"`{source}`の読み出しに失敗した: {error}"
        _note(f"{reason}ため判定できない")
        return [], [reason]
    except UnicodeDecodeError as error:
        # **`OSError`ではない。**捕まえないとhookが落ち、判定が出ないまま通った。
        reason = f"`{source}`のfileをUTF-8として読めない: {error}"
        _note(f"{reason}ため判定できない")
        return [], [reason]


class _Pairs(list):
    """JSONのobject。**同じkeyが2回あっても、値を全部残す**（`json.loads`の既定は後の値だけを残す）。"""


def _json_strings(value):
    """JSONを解いた値の中の文字列を、入れ子まで全件返す（keyは含めない）。

    **再帰しない。**入れ子のとても深いJSONで`RecursionError`を出さないよう、stackで辿る。
    """
    found = []
    stack = [value]
    while stack:
        item = stack.pop()
        if isinstance(item, str):
            found.append(item)
        elif isinstance(item, _Pairs):
            stack.extend(v for _, v in reversed(item))
        elif isinstance(item, list):
            stack.extend(reversed(item))
    return found


def _read_input_body(path, source):
    """`gh api --input`のfileをJSONとして解き、本文の候補を返す。戻りは`_read_body`と同じ形。

    **`--input`のfileはrequestのbodyそのもの（JSON）である。**JSONのまま分類すると、
    本文の改行が`\\n`の2文字になって全体が1行になり、mentionの行に無関係な文の`review`まで
    入る。**正当な`full review`の初回が`bare`として`deny`されうる**（#863 の指摘8。関数で再現した）。

    **形を問わず、JSONの中の文字列を全件返す。**本文はtop levelの`body`だけでなく、
    GraphQLの`query`・`variables`や、PRのreviewの`comments[].body`にも置ける。
    **同じkeyが2回ある値も全部返す。**GitHubがどちらを採るかを確かめていないため、見る側へ倒す。

    **解けないとき（`RecursionError`を含む）と、文字列が1つも無いときは、読めなかったものとして返す**
    （`ask`。判定できないことを素通りにしない）。
    """
    texts, reasons = _read_body(path, source)
    if reasons:
        return texts, reasons
    try:
        payload = json.loads(texts[0], object_pairs_hook=_Pairs)
    except (ValueError, RecursionError) as error:
        reason = f"`{source}`のfileをJSONとして解けない: {type(error).__name__}: {error}"
        _note(f"{reason}ため判定できない")
        return [], [reason]
    strings = _json_strings(payload)
    if not strings:
        reason = f"`{source}`のJSONに文字列が1つも無い"
        _note(f"{reason}ため判定できない")
        return [], [reason]
    return strings, []


def _texts(args, is_api=False):
    """引数として渡された本文の候補を返す。

    戻りは`(本文のlist, 読めなかった理由のlist)`。

    **fileから読む経路は3つある**（`--body-file`／`--input`／`-F key=@path`）。
    **読めなかった経路を、読んで何も見つからなかったのと同じに扱わない。**
    以前は同じに扱っており、**`-F body=@-`と書けば検査を抜けられた。**
    """
    # `gh pr comment`／`gh issue comment`／`gh pr review`の`-F`は`--body-file`の短い形である
    # （`gh pr comment --help`で確認した）。`gh api`の`-F`はfieldである。
    body_options = BODY_OPTIONS
    body_file_options = BODY_FILE_OPTIONS
    if not is_api:
        body_options = tuple(o for o in BODY_OPTIONS if o != "-F")
        body_file_options = BODY_FILE_OPTIONS + ("-F",)
    found = _option_values(args, body_options)
    unreadable = []
    for option, reader in (
        (body_file_options, _read_body), (INPUT_OPTIONS, _read_input_body),
    ):
        for path in _option_values(args, option):
            texts, reasons = reader(path, option[0])
            found.extend(texts)
            unreadable.extend(reasons)
    # `-F key=@path`は値をfileから読む。**`key=@path`という文字列のままでは
    # `@coderabbitai`を含まないため、読まないと素通りする**（2026-08-28に実測）。
    for value in _option_values(args, FIELD_FILE_OPTIONS if is_api else ()):
        _, separator, right = value.partition("=")
        if separator and right.startswith("@"):
            texts, reasons = _read_body(right[1:], FIELD_FILE_OPTIONS[0])
            found.extend(texts)
            unreadable.extend(reasons)
    return found, unreadable


# 走っていない原因が枠切れ・lock lossのときだけ、`full review`の再依頼を`deny`から外す
# （CONTRIBUTINGの「手動で依頼する前に状態を確認する」）。**checkの説明文で見分ける。**
RETRYABLE_TEXTS = ("review rate limited", "review stopped after lock loss")

# gh api の宛先。issue番号とPR番号は同じ番号空間にあるため`issues`も`pulls`も見る。
API_TARGET = re.compile(r"^(?:https://[^/]+/(?:api/v3/)?)?/?repos/([^/]+/[^/]+)/(?:issues|pulls)/(\d+)(?:/|$)")

CONTRIBUTING_SECTION = "CONTRIBUTINGの「手動で依頼する前に状態を確認する」"


_DEADLINE = None


# 確認なしで通す依頼の本文と、CodeRabbitが走っていないと読む文言（#977）。
FIRST_REQUEST = f"{MENTION} full review"
SKIPPED_TEXT = "review skipped"
PRIVATE_WORD = "非公開"
REQUEST_INTERVAL_SECONDS = 3600


class Undetermined(Exception):
    """対象のPRまたはcheckの状態を判定できなかった。**`ask`に倒す。**"""


def _target(subcommand, args, global_repo, deadline):
    """`(repo, PR番号)`を返す。読めなければ`Undetermined`。"""
    if subcommand == API_SUBCOMMAND:
        for arg in args:
            match = API_TARGET.match(arg)
            if match:
                return match.group(1), int(match.group(2))
        raise Undetermined("`gh api`の宛先からPR番号を読めない")
    selector = guard._merge_selector(args)
    repo_option = guard._repo_option(args, global_repo, guard.MERGE_VALUE_OPTIONS)
    view = ["pr", "view"] + ([selector] if selector else [])
    view += ["-R", repo_option] if repo_option else []
    view += ["--json", "number,url"]
    try:
        info = json.loads(guard._gh_json(view, deadline))
        match = re.match(r"https://[^/]+/([^/]+/[^/]+)/pull/\d+", info["url"])
        return match.group(1), int(info["number"])
    except (OSError, subprocess.SubprocessError, ValueError, KeyError,
            AttributeError, TypeError) as error:
        raise Undetermined(
            f"対象のPRを取得できない（{type(error).__name__}）"
        ) from error


def _commit_coderabbit(repo, sha, deadline):
    """commit 1つのCodeRabbitの記録を`[{"completed", "pending", "text"}]`で返す。"""
    runs = json.loads(guard._gh_json([
        "api", f"repos/{repo}/commits/{sha}/check-runs?per_page=100",
    ], deadline)).get("check_runs", [])
    runs = [run for run in runs if run.get("name") == guard.CODERABBIT_CHECK_NAME]
    if runs:
        return [
            {
                "completed": guard._run_review_completed(run),
                "pending": run.get("status") != "completed",
                "text": " ".join(
                    ((run.get("output") or {}).get("title") or "",
                     (run.get("output") or {}).get("summary") or "")
                ).lower(),
            }
            for run in runs
        ]
    statuses = json.loads(guard._gh_json([
        "api", f"repos/{repo}/commits/{sha}/statuses?per_page=100",
    ], deadline))
    # statusは履歴を全件、新しい順に返す。**進行中は最新の1件だけで見る**
    # （`Review in progress`の後に`Review rate limited`で止まった記録がある）。
    statuses = [
        item for item in statuses if item.get("context") == guard.CODERABBIT_CHECK_NAME
    ]
    return [
        {
            "completed": item.get("state") == "success"
            and (item.get("description") or "").startswith(guard.REVIEW_COMPLETED_TEXT),
            "pending": index == 0 and item.get("state") == "pending",
            "text": (item.get("description") or "").lower(),
        }
        for index, item in enumerate(statuses)
    ]


def _review_state(repo, number, deadline):
    """PRのCodeRabbitの状態を返す。`"ran"`／`"pending"`／`"retryable"`／`"none"`／`"unknown"`。

    **どのcommitで完走していてもranである。**対応commitのheadは`Review skipped`になる。
    `"none"`は、記録が無いか`Review skipped`だけのとき。知らない文言は推測せず`"unknown"`にする。
    読めなければ`Undetermined`。
    """
    try:
        shas = guard._gh_json([
            "api", "--paginate", f"repos/{repo}/pulls/{number}/commits?per_page=100",
            "--jq", ".[].sha",
        ], deadline).split()
        records = []
        pool = ThreadPoolExecutor(max_workers=guard.COMMIT_CHECK_WORKERS)
        try:
            futures = [
                pool.submit(_commit_coderabbit, repo, sha, deadline) for sha in shas
            ]
            for future in as_completed(
                futures, timeout=max(0, deadline - time.monotonic())
            ):
                records.extend(future.result())
        finally:
            # 走っているworkerは同じ期限で終わる。待たずに抜けると時間切れで判定が捨てられる。
            pool.shutdown(wait=True, cancel_futures=True)
    except (OSError, subprocess.SubprocessError, ValueError, KeyError,
            AttributeError, TypeError, FuturesTimeout) as error:
        raise Undetermined(
            f"CodeRabbitのcheckの状態を取得できない（{type(error).__name__}）"
        ) from error
    if any(record["completed"] for record in records):
        return "ran"
    if any(record["pending"] for record in records):
        return "pending"
    if any(word in record["text"] for record in records for word in RETRYABLE_TEXTS):
        return "retryable"
    if not shas or any(SKIPPED_TEXT not in record["text"] for record in records):
        return "unknown"
    return "none"


def _is_first_request(command, repo, number, deadline):
    """確認なしで通せる、初めての`full review`の依頼かを返す（#977）。checkが未実施と読めた後に呼ぶ。

    command の全体が、このrepositoryのPRへの依頼1つだけで、次をすべて満たすときだけ通す。1つでも
    読めなければ、人間へ確認する。
    - PRが慎重に扱うpathに触れる。
    - PRの本文に「非公開」の字が無い（あれば、依頼する時期は所有者が決める。CONTRIBUTINGの「指摘の重さと扱い」）。
    - 人が書いた依頼が、このPRのコメント・review・review threadに無い。書き直した人のコメントも、依頼だった
      かもしれないので、無いものとして扱わない。受け付けられなかった依頼の投げ直しは、人間へ確認する。
    - 直近1時間に更新された、repository全体のコメントとreview threadに、人が書いた`@coderabbitai`が無い
      （投稿は1時間に1本）。**限界：**reviewの本文は、この間隔には数えず、書き直されたかも見分けない。
    """
    body, target = ["--body", FIRST_REQUEST], ["--repo", guard.REPOSITORY]
    words = command_line.plain_words(command)
    if repo != guard.REPOSITORY or words not in [
        ["gh", "pr", "comment", str(number), *options]
        for options in (body, body + target, target + body)
    ]:
        return False
    try:
        files = guard._gh_json([
            "api", "--paginate", f"repos/{repo}/pulls/{number}/files?per_page=100",
            "--jq", ".[].filename",
        ], deadline).split("\n")
        view = json.loads(guard._gh_json(["pr", "view", str(number), "-R", repo, "--json", "body"], deadline))
        if not guard._review_targets(files) or PRIVATE_WORD in view["body"]:
            return False
        since = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(time.time() - REQUEST_INTERVAL_SECONDS))
        for path, on_this_pr in (
            (f"issues/comments?since={since}&per_page=100", False),
            (f"pulls/comments?since={since}&per_page=100", False),
            (f"issues/{number}/comments?per_page=100", True),
            (f"pulls/{number}/reviews?per_page=100", True),
            (f"pulls/{number}/comments?per_page=100", True),
        ):
            pages = json.loads(guard._gh_json(
                ["api", "--paginate", "--slurp", f"repos/{repo}/{path}"], deadline))
            if not pages or not all(isinstance(page, list) for page in pages):
                raise TypeError("コメントの一覧の形が想定と違う")
            for item in (item for page in pages for item in page):
                if (item.get("user") or {}).get("type") == "Bot":
                    continue
                body = item["body"] or ""
                if on_this_pr:
                    found = _review_kinds(body) or item.get("created_at") != item.get("updated_at")
                else:
                    found = MENTION in body.lower()
                if found:
                    return False
        return True
    except (OSError, subprocess.SubprocessError, ValueError, KeyError,
            AttributeError, TypeError) as error:
        _note(f"初めての依頼かを確かめられない（{type(error).__name__}）")
        return False


def _tell_acceptance_check(number):
    """判定を付けずに、依頼の後に受け付けを確かめる手順だけをClaudeに伝える（#977）。"""
    json.dump(
        {
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "additionalContext": (
                    "CodeRabbitへの依頼は、投稿しただけでは受け付けられたと分からない。"
                    f"数分のうちに`gh pr checks {number} --repo {guard.REPOSITORY}`で、CodeRabbitのcheckが進行中（pending）に変わったかを確かめる。"
                    "passは枠切れでも出うるので、受け付けの証拠にしない。`gh api`で"
                    f"`repos/{guard.REPOSITORY}/commits/<headのSHA>/check-runs?check_name=CodeRabbit`の"
                    "started_atとoutputの文を読み、依頼の後に始まったreviewかを見る。"
                    "確かめられなければ投げ直さず、PMに知らせる。"
                ),
            }
        },
        sys.stdout,
        ensure_ascii=False,
    )
    sys.stdout.write("\n")


def _check_full_review(subcommand, args, global_repo, command):
    """`full review`の依頼を、対象PRの状態で`deny`か`ask`に振り分ける。初めての依頼は通しうる。"""
    label = " ".join(subcommand)
    # **hook全体で1つの期限を共有する**（最初の呼び出しで始める）。呼び出しごとに持つと、
    # `full review`が複数ある1つのcommandで合計がhookの30秒を超え、時間切れで判定が捨てられる
    # （`gh_metadata_guard.py`と同じ）。期限を過ぎた照会は`Undetermined`になり`ask`へ倒れる。
    global _DEADLINE
    if _DEADLINE is None:
        _DEADLINE = time.monotonic() + guard.CHECK_DEADLINE_SECONDS
    deadline = _DEADLINE
    try:
        repo, number = _target(subcommand, args, global_repo, deadline)
        state = _review_state(repo, number, deadline)
    except Undetermined as error:
        _ask(
            f"`{label}`で`{MENTION}`へ`full review`を投げようとしている。"
            f" **{error}ため、reviewが既に走ったかを判定できない。**"
            " 判定できないまま通さず、人間へ確認する。"
            f" 初回でなければ{CONTRIBUTING_SECTION}に従い投げ直さない。"
        )
    if state in ("ran", "pending"):
        _deny(
            f"`{label}`の対象 {repo}#{number} は、CodeRabbitのreviewが既に完走している"
            "（または進行中である）。"
            " **`full review`を投げ直さない。**"
            f" {CONTRIBUTING_SECTION}は、依頼したreviewが走った後の対応commitを"
            "自己レビューで見て、投げ直さないと定める。"
            " 再依頼してよいのは、checkの説明文が`Review rate limited`か"
            "`Review stopped after lock loss`でreviewが完走していないときだけである。"
        )
    if state == "none" and _is_first_request(command, repo, number, deadline):
        _tell_acceptance_check(number)
        return
    reason_tail = (
        " 直前のcheckは枠切れかlock lossで、再依頼の条件に当たりうる。"
        " 間隔（全PRの最新投稿から1時間以上）と投稿直前の再確認を満たすか確かめる。"
        if state == "retryable"
        else " CodeRabbitのcheckに知らない文言がある。" if state == "unknown"
        else " このPRではreviewがまだ走っていない。"
        " 慎重に扱うpathに触れるPRへの初めての依頼は、直近1時間に`@coderabbitai`の投稿が無く、本文に「非公開」が無ければ、"
        f"`gh pr comment <番号> --repo {guard.REPOSITORY} --body '{FIRST_REQUEST}'`だけの1つのcommandなら、確認は出ない。"
    )
    _ask(
        f"`{label}`で`{MENTION}`へ`full review`を投げようとしている。"
        " **CodeRabbitのreview枠は共有資源であり、AIの判断で消費してよいものではない。**"
        " 投げてよいか人間へ確認する。"
        + reason_tail
        + " 判断材料: 誰が求めたか／対象は新しい内容か／直前に同じ資源を使ったか／"
        "対象が複数なら重要度の高いものを1本ずつか。"
        f" 枠を消費しない{'／'.join(f'`{w}`' for w in NOT_A_REVIEW)}は素通りする。"
    )


def _check(subcommand, args, command, global_repo=None):
    texts, unreadable = _texts(args, is_api=subcommand == API_SUBCOMMAND)
    kinds = set()
    for text in texts:
        kinds |= _review_kinds(text)
    if "bare" in kinds:
        _deny(
            f"`{' '.join(subcommand)}`で`{MENTION}`へ`full`の付かない`review`を投げようとしている。"
            " **このrepositoryは自動reviewを行わない（#910）ため、`review`は新しい変更だけを"
            "見るため、reviewがまだ走っていないPRでは空振りし、枠だけ消費する。**"
            f" {CONTRIBUTING_SECTION}を開く。初回は`@coderabbitai full review`、"
            "依頼したreviewが走った後の対応commitには投げ直さない。"
        )
    # **読めない本文を足しても、読めた`full review`の`deny`は`ask`に下がらない。**
    # `_check_full_review`は判定できなければ自分で`ask`を返す。
    if "full" in kinds:
        _check_full_review(subcommand, args, global_repo, command)
    if unreadable:
        # **読めない本文を「reviewではない」と扱わない。**判定はaskであり、人が通せる。
        # **誤検知の代償は確認1回、見逃しの代償はこのgateが在る理由そのものである。**
        # `-F body=@-`は意図して選べる経路であり、**外したい側が自分で選べる穴だった。**
        _ask(
            f"`{' '.join(subcommand)}`の本文をhookから読めない"
            f"（{'／'.join(unreadable)}）。"
            f" **`{MENTION}`へreviewを投げようとしているかを判定できない。**"
            " CodeRabbitのreview枠は共有資源であり、AIの判断で消費してよいものではない。"
            " 読めない経路を「reviewではない」と扱うと、その経路が抑制を外す手段になる。"
            " 投げてよいか人間へ確認する。"
            " **reviewを含まない操作なら、本文をfileへ書いて`--body-file`で渡すと判定できる"
            "（`gh api`なら`-f body=...`で渡す）。**"
        )


def main():
    try:
        payload = json.load(sys.stdin)
    except (json.JSONDecodeError, UnicodeDecodeError) as error:
        # hookの入力を読めないことを、対象commandの問題として扱わない。
        # **素通りさせるが、握りつぶさない。**既存hookはここを黙って返すが、
        # `_note()`を用意した以上この経路だけ黙るのは筋が通らない。**return codeとstdoutは変えない。**
        _note(f"hookの入力を読めなかったため判定できない: {error}")
        return 0
    command = command_line.command_from(payload)
    if command is None:
        # 妥当なJSONでもmappingでないことがある（`[]`／`{"tool_input": ["x"]}`）。
        # **判定は`command_line.command_from`が持つ。**5本のhookへ複製しない（#242）。
        _note("hookの入力からcommandを取り出せなかったため判定できない")
        return 0
    # **検査するのは`invocations`が拾った`gh`の呼び出しだけである。**`gh`の綴りで先に抜けない
    # （`"g"h pr comment`も bash は gh として実行する。#983）。
    pending_ask = _outside_gh_reason(command)
    # 同じcommandの中の`cd`の後では、相対pathのfileをhookの作業dirから読み違える（#963）。
    changes_dir = any(
        command_line.invocations(command, name) for name in DIRECTORY_CHANGERS
    )
    repeated = command_line.gh_repeated_repo_reason(command, COMMENT_SUBCOMMANDS)
    if repeated:
        _deny(repeated)
    for args in command_line.invocations(command, "gh"):
        # global optionを外す。理由は`gh_metadata_guard.py`と同じである（#325）。
        global_repo = (
            command_line.global_option_value(args, "gh", "--repo")
            or command_line.global_option_value(args, "gh", "-R")
        )
        args = command_line.skip_global_options(args, "gh")
        hidden = command_line.gh_misplaced_option_hides(
            args, COMMENT_SUBCOMMANDS + (API_SUBCOMMAND,) + ALIAS_SUBCOMMANDS + TOKEN_SUBCOMMANDS
        )
        if hidden:
            # **本文を見ずに`deny`する**（#874。判断：TL）。この形では宛先も本文も
            # 読み違えるため、`@coderabbitai`の有無を判定できない。`ask`にしないのは、
            # 字句だけで決まる形であり、`-R`を後ろへ置けば同じ操作ができるからである。
            # `publication_guard_hook.py`も同じ形を止める。
            _deny(command_line.gh_misplaced_option_reason(hidden))
        head = command_line.gh_command_head(args)
        try:
            _dispatch(head, args, global_repo, command, changes_dir)
        except AskStop as stop:
            # 最初の`ask`を残して次の呼び出しも見る。`deny`はその場で終了する。
            pending_ask = pending_ask or stop.reason
    # 字句で決められない段は、人間に聞くより先に書き直させる（#983・#977）。
    unreadable = command_line.unreadable_command_reason(command)
    if unreadable:
        _deny(unreadable)
    if pending_ask:
        _emit_ask(pending_ask)
    return 0


def _dispatch(head, args, global_repo, command, changes_dir=False):
    """1つの`gh`呼び出しを検査する。`ask`は`AskStop`、`deny`は終了で返す。"""
    if head in COMMENT_SUBCOMMANDS:
        _check(head, args[2:], command, global_repo)
    elif head in ALIAS_SUBCOMMANDS:
        # **aliasの中身は読まない。**作った後の`gh <alias>`は、hookから依頼かどうかを
        # 判定できない（#963 の作業リスト1で、alias経由の依頼の素通りを実測した）。
        _ask(
            f"`gh {' '.join(head)}`でaliasを作ろうとしている。"
            f" **aliasを経た呼び出しは、`{MENTION}`へreviewを投げるかをhookで判定できない**（#963）。"
            " CodeRabbitのreview枠は共有資源であり、AIの判断で消費してよいものではない。"
            " 作ってよいか人間へ確認する。"
        )
    elif head in TOKEN_SUBCOMMANDS or _shows_token(head, args):
        _ask(_TOKEN_REASON)
    elif tuple(args[:1]) == API_SUBCOMMAND:
        rest = args[1:]
        unreadable = _unreadable_api_args(rest, changes_dir)
        methods = [m.lower() for m in _option_values(rest, METHOD_OPTIONS)]
        # **最後の`-X`が効く。**`gh`のmethodは単一の文字列option
        # （`gh api --help`の`-X, --method string`）であり、複数回渡すと後勝ちになる。
        # **`any()`で見ると`-X GET -X POST`が読み取り扱いになって素通りする**
        # （2026-08-28に実測）。**渡されていなければ見る側へ倒す。**
        # **hookが読み切れない引数があれば、早く抜けない**（#963）。つなげた`-XPOST`は
        # `_option_values`に拾われず、`-X GET`だけが見えて読み取り扱いになった。
        # **`graphql`の宛先も早く抜けない。**`-X GET`でもmutationを書けるためである（#963）。
        if (
            not unreadable
            and methods and methods[-1] in READ_ONLY_METHODS
            and not any(_is_graphql(arg) for arg in rest)
        ):
            # 読み取りと明示されている。**commentは投げられない。**
            return
        rewrite = EXPANSION_REASON in unreadable
        try:
            _check(API_SUBCOMMAND, rest, command, global_repo)
        except AskStop:
            # 書き直せば読めるので、人間に聞くより先に書き直させる。
            if not rewrite:
                raise
        if rewrite:
            _deny(
                "`gh api`の引数か、後ろにつないだcommandに`$`かバッククォートがあり、送る内容をhookで読めない（#977）。"
                " `gh api`だけの呼び出しに分け、変数・置換・GraphQLやjqの変数を使わず、値をそのまま書いて打ち直す"
                "（繰り返しは1件ずつに分ける）。"
                " 本文に字として書く`$`とバッククォートは、絶対pathのJSONのfileに書いて`--input`で渡す。"
                " GraphQLのページ送りは、`--paginate`を使わず、`after:\"<cursor>\"`をqueryに直に書いて1ページずつ呼ぶ。"
                " tokenなどの秘密の値は書かず、`gh`の認証に任せる。"
                " scriptに移して通さない。直せなければ、止まって知らせる。"
            )
        if unreadable:
            _ask(
                f"`gh api`の引数をhookで読み切れない（{'／'.join(unreadable)}）。"
                f" **`{MENTION}`へreviewを投げようとしているかを判定できない**（#963）。"
                " CodeRabbitのreview枠は共有資源であり、AIの判断で消費してよいものではない。"
                " 投げてよいか人間へ確認する。"
                " **reviewを含まない操作なら、本文をliteralで書くか、絶対pathのfileを"
                "`--input`で渡すと判定できる。**"
            )
        _ask_if_backslash_in_body(rest)


# aliasを作るsubcommand（#963）。
ALIAS_SUBCOMMANDS = (("alias", "set"), ("alias", "import"))

# 作業dirを変えるcommand（#963）。
DIRECTORY_CHANGERS = ("cd", "pushd")

# `gh api`の値を取るoption（`gh api --help`）。値が`-`で始まる形は、hookが読み違える（#963）。
API_VALUE_OPTIONS = (
    "-f", "--raw-field", "-F", "--field", "-H", "--header", "-X", "--method",
    "--input", "-q", "--jq", "-t", "--template", "--cache", "--hostname",
    "-p", "--preview",
)

# `-F`の値の`{owner}`・`{repo}`・`{branch}`を、`gh`が置き換える（`gh help api`）。hookは置き換える前を見る。
# `{owner}`・`{repo}`は`GH_REPO`などから取るので、command の外から語を入れられる。
PLACEHOLDERS = ("{owner}", "{repo}", "{branch}")


def _is_graphql(arg):
    """`gh api`の宛先が`graphql`か。query stringの付いた形（`graphql?x=1`）も含める。"""
    return arg.split("?", 1)[0].rstrip("/").rsplit("/", 1)[-1] == "graphql"


# `_unreadable_api_args`が返す理由のうち、値をそのまま書けば無くなるもの。
EXPANSION_REASON = "`$`かバッククォートによる展開がある"


def _unreadable_api_args(args, changes_dir):
    """`gh api`の引数のうち、hookが読み切れないものの説明を返す（#963。判断：TL）。

    **読み解かない。**bashの展開もghの読み方も再現せず、読み違えうる印があれば挙げる。
    呼び出し側は、`$`とバッククォート（`EXPANSION_REASON`）なら`deny`、ほかは`ask`にする（止めすぎの側）。

    - `$`とバッククォート：変数・コマンド置換・`$'...'`は、bashが解いた後の文字列をhookが見られない
    - つなげた短いoption（`-fbody=...`・`-if`・`-XPOST`）：hookは`-f`と値が分かれた形だけを読む
    - 値を取るoptionの値が`-`で始まる形：続くoptionを値として読み落とす
    - `-X`／`--method`が2つ以上：どれが効くかの読み方に頼らない
    - `-F`の値の`{owner}`・`{repo}`・`{branch}`：`gh`が置き換えた後の文字列をhookが見られない
    - 同じcommandの中の`cd`と相対pathの`--input`：hookは自分の作業dirのfileを読む
    """
    reasons = []
    if any("$" in arg or "`" in arg for arg in args):
        reasons.append(EXPANSION_REASON)
    method_count = 0
    for index, arg in enumerate(args):
        if arg.startswith("-") and not arg.startswith("--") and len(arg) > 2:
            reasons.append(f"つなげた短いoption`{arg[:2]}…`がある")
            if arg.startswith("-X"):
                method_count += 1
        elif arg in METHOD_OPTIONS or arg.startswith("--method="):
            method_count += 1
        if arg in API_VALUE_OPTIONS and index + 1 < len(args) and args[index + 1].startswith("-"):
            reasons.append(f"`{arg}`の値が`-`で始まる")
    if method_count > 1:
        reasons.append("`-X`／`--method`が2つ以上ある")
    if any(
        placeholder in value
        for value in _option_values(args, FIELD_FILE_OPTIONS)
        for placeholder in PLACEHOLDERS
    ):
        reasons.append("`-F`の値に`gh`が置き換える`{owner}`・`{repo}`・`{branch}`がある")
    if changes_dir and any(
        path != "-" and not os.path.isabs(path)
        for path in _option_values(args, INPUT_OPTIONS)
    ):
        reasons.append("同じcommandの中に`cd`があり、`--input`が相対pathである")
    # 同じ理由を重ねて書かない（順は残す）。
    return list(dict.fromkeys(reasons))


# `curl`・`wget`でGitHubのAPIへ書けば、このhookの`gh`の見張りを通らない（#963）。
HTTP_CLIENTS = ("curl", "wget")
GITHUB_API_HOST = "api.github.com"
# 引用の中（`"$(gh auth token)"`）は`gh`の呼び出しとして取れないので、生の文字列でも探す（止めすぎの側）。
GH_AUTH_TOKEN = re.compile(
    r"\bgh\s+auth\s+(?:token\b|status\b[^\n]*?(?:\s-t\b|--show-token))"
)

# tokenを出す`gh`のsubcommand。`gh auth status`は`-t`／`--show-token`のときだけ出す。
TOKEN_SUBCOMMANDS = (("auth", "token"),)
SHOW_TOKEN_OPTIONS = ("-t", "--show-token")

_TOKEN_REASON = (
    "`gh`のtokenを取り出そうとしている。"
    " **取り出したtokenで書けば、このhookの`gh`の見張りを通らない**（#963）。"
    " CodeRabbitのreview枠は共有資源であり、AIの判断で消費してよいものではない。"
    " 実行してよいか人間へ確認する。GitHubへの書き込みは`gh`で行う。"
)


def _shows_token(head, args):
    """`gh auth status`に`-t`／`--show-token`が付いているか。"""
    return head == ("auth", "status") and any(
        arg in SHOW_TOKEN_OPTIONS or arg.startswith("--show-token=") for arg in args[2:]
    )


def _outside_gh_reason(command):
    """`gh`の見張りを経ずにGitHubへ書きうるcommandなら、`ask`の理由を返す（#963。判断：TL）。

    **宛先やmethodを読み解かない。**`curl`・`wget`で`api.github.com`へ向かう形と、
    `gh auth token`でtokenを取り出す形は、読むだけでも`ask`にする（止めすぎの側）。
    """
    to_api = GITHUB_API_HOST in command.lower() and any(
        command_line.invocations(command, name) for name in HTTP_CLIENTS
    )
    if not (to_api or GH_AUTH_TOKEN.search(command)):
        return None
    return (
        "`gh`の見張りを経ずにGitHubのAPIへ書きうるcommandである"
        "（`curl`・`wget`で`api.github.com`へ向かうか、`gh auth token`でtokenを取り出している）。"
        f" **`{MENTION}`へreviewを投げようとしているかを判定できない**（#963）。"
        " CodeRabbitのreview枠は共有資源であり、AIの判断で消費してよいものではない。"
        " 実行してよいか人間へ確認する。GitHubへの書き込みは`gh`で行う。"
    )


# `gh api`の本文の値にbackslashが1つでもあれば、少なくとも`ask`にする（#947。判断：TL）。
BACKSLASH = "\\"


def _ask_if_backslash_in_body(args):
    """`gh api`の本文の値にbackslashが1つでもあれば、語の有無によらず`ask`にする（#947。判断：TL）。

    **`_check`がdenyもaskも出さなかったときにだけ届く**（denyはその場で終わり、askは`AskStop`で抜ける）。
    **見るのは本文の値だけである**（`_texts`が返すもの）。`-f`／`--raw-field`／`-F`／`--field`の値、
    `-F key=@<path>`で読むfileの中身、`--input`のJSONを解いた文字列である。
    `--jq`・`-H`・`--template`の値と宛先のpathは見ない（読むだけの呼び出しの`\\(.x)`などで当たるため）。
    `--input`のbackslashは、**JSONを解いた文字列で見る。**生のfileで見ると、複数行の本文（JSONの`\\n`）や
    `json.dumps`が日本語にした`\\uXXXX`がいつも当たる。JSONとして解けない`--input`は、`_check`が先に`ask`にする。

    **GraphQLやghの読み方をhookの中で再現しない。escapeの種類も数えない。**GraphQLの`query`の
    文字列リテラルのescape（`\\u0072eview`、語そのものを書く`@\\u0063oderabbitai`など）で今の判定を
    すり抜ける形は、読み解いて判定しきろうとすると、読み方の境目の読み違いのたびに片側の誤りが戻った
    （自己レビューで5巡収まらなかった）。**読み解かず、escapeの印（backslash）があれば人間へ確認する。**
    GraphQLのescapeはJSONを解いた後も`\\u0072`のまま残るので、`--input`でも当たる。
    **backslashの無い呼び出しは、今までどおり判定する。**

    **意図どおり**（判断：TL）：backslashを含む`gh api`の本文は、`coderabbit`の語が無くても`ask`になる
    （escapeを説明する本文、Windowsのpathなど。止めすぎの側）。
    **読むだけのGraphQLのqueryも当たる。**`gh api graphql`は読むだけのqueryもPOSTで送るので、
    文字列にbackslashがあれば（`search(query: "label:\\"x\\"")`の`\\"`など）`ask`になる。
    **残る形**（判断：TL）：escapeを含む正当な`full review`をGraphQLで出すと、生の文の`review`で
    `deny`になることがある（直す前から）。
    """
    raw, _ = _texts(args, is_api=True)
    if any(BACKSLASH in text for text in raw):
        _ask(
            "`gh api`の本文にescape（backslash）がある。"
            " **escapeなどで書かれた本文は、CodeRabbitへreviewを投げるかをhookで判定しきれない**（#947）。"
            " CodeRabbitのreview枠は共有資源であり、AIの判断で消費してよいものではない。"
            " CodeRabbitへの依頼でないか、人間へ確認する。"
            f" CodeRabbitへの依頼は`gh pr comment`で`{MENTION} full review`と書く"
            f"（{CONTRIBUTING_SECTION}）。"
        )

if __name__ == "__main__":
    raise SystemExit(main())
