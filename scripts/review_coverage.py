#!/usr/bin/env python3
"""レビューの記録の範囲が、PR の base から head まで途切れずにつながっているかを判定する。

#814 の作業リストの9。`scripts/hooks/review_record.py`（手元の log を書く hook）、
`scripts/hooks/gh_metadata_guard.py`（`gh pr merge` の前の検査）、
`.github/workflows/review-coverage.yml`（CI）が、この module の判定を共有する。

**証拠に数えるのは、subagent の中（手順では fork）で、範囲 `A..B` を明示して走らせ、
報告の形の結果を返した `/code-review` だけである。**ターミナルのセッションは
`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` で起動する（付けないと background で走り、記録の hook が
始める前に止める。#828）。main の文脈での実行と、ユーザーが打った
`/code-review` は、hook に `agent_id` も結果も届かないので数えない（2026-11-28 の実験）。

範囲のつながりの判定（`uncovered`）：
- 始まりは PR の base と head の merge-base である。
- 範囲 `A..B` は、A が今の到達点の祖先（同じでもよい）で、今の到達点が B の祖先のとき、
  到達点を B まで進める。B が head の祖先でない範囲（rebase の前の範囲など）は使わない。
- 到達点が head に届けば、つながっている。

**git を呼ぶ回数：**log は clone ごとに消えずに増え続ける（#822）。`gh pr merge` の前の
hook は、log の範囲を先に `within` で、終わり（`to`）が merge-base..head の commit のものだけに
絞る（git の呼び出しは `rev-list` の1回）。終わりがそれ以外の範囲は、つながりの判定に使われえない
（終わりが head の祖先なら、merge-base かその祖先であり、到達点より先へ進めない）。
hook は期限（`deadline`、`time.monotonic()` の値）を渡し、git の呼び出しごとに残りを見て、
超えたら `subprocess.TimeoutExpired` を上げる（hook は止める側へ倒す）。

**限界：**
- hook は、fork が範囲の全部を実際に読んだかまでは確かめない。
- 所有者が画面から merge する経路は、手元の hook を通らない。その経路では CI だけが見るので、
  PR の本文の「自己レビュー」の範囲の欄に書いた範囲を信じるしかない。
"""

import argparse
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

LOG_NAME = "deskcat-review-log.jsonl"

# PR の本文で範囲を探す節。template（`.github/pull_request_template.md`）の見出しと同じ。
BODY_SECTION = "自己レビュー"

# 本文の code fence の開き（#849）。group(1) は開きの字の並び。
FENCE_OPEN_RE = re.compile(r"^ {0,3}(`{3,}|~{3,})")

# 節の中の範囲の欄の始まりと終わりの印。template と同じ。この2行の間だけを読む（#825）。
BODY_FIELD_START = "<!-- review-ranges -->"
BODY_FIELD_END = "<!-- /review-ranges -->"

# 本文の範囲は backtick で囲んだ `<hex>..<hex>` だけを読む。`...`（3点）は範囲として読まない。
BODY_RANGE_RE = re.compile(r"`([0-9a-fA-F]{7,40})\.\.([0-9a-fA-F]{7,40})`")

# `/code-review` の引数の範囲。字句は git の revision の書き方に限る。
ARG_RANGE_RE = re.compile(r"^([^.\s]+(?:\.[^.\s]+)*)\.\.([^.\s]+(?:\.[^.\s]+)*)$")

SHA_RE = re.compile(r"^[0-9a-f]{40}$")

# レビューの報告の、指摘の一覧の囲み。
REPORT_FENCE = "```json"
REPORT_FENCE_RE = re.compile(r"```json[ \t]*\r?\n(.*?)\r?\n[ \t]*```", re.S)


GIT_TIMEOUT_SECONDS = 30


def _git(args, cwd=None, deadline=None):
    """git を実行して `(終了コード, 標準出力)` を返す。

    `deadline`（`time.monotonic()` の値）を渡すと、残りの時間を超えて待たない。
    期限を過ぎていれば実行せず `subprocess.TimeoutExpired` を上げる。
    """
    timeout = GIT_TIMEOUT_SECONDS
    if deadline is not None:
        timeout = min(timeout, deadline - time.monotonic())
        if timeout <= 0:
            raise subprocess.TimeoutExpired(["git", *args], 0)
    result = subprocess.run(
        ["git", *args], cwd=cwd, capture_output=True, text=True, encoding="utf-8",
        timeout=timeout,
    )
    return result.returncode, result.stdout.strip()


def resolve(rev, cwd=None, deadline=None):
    """revision を 40 桁の commit の SHA に直す。直せなければ `None`。"""
    if rev.startswith("-"):
        return None
    code, out = _git(["rev-parse", "--verify", "--quiet", f"{rev}^{{commit}}"], cwd, deadline)
    return out if code == 0 and SHA_RE.match(out) else None


def is_ancestor(a, b, cwd=None, deadline=None):
    """a が b の祖先（同じ commit を含む）か。"""
    code, _ = _git(["merge-base", "--is-ancestor", a, b], cwd, deadline)
    return code == 0


def merge_base(a, b, cwd=None, deadline=None):
    code, out = _git(["merge-base", a, b], cwd, deadline)
    return out if code == 0 and SHA_RE.match(out) else None


def commits_between(base, head, cwd=None, deadline=None):
    """`base..head` の commit の SHA の一覧。求められなければ例外を上げる。"""
    code, out = _git(["rev-list", f"{base}..{head}"], cwd, deadline)
    if code != 0:
        raise ValueError(f"{base[:7]}..{head[:7]} の commit を列挙できない")
    return [line for line in out.splitlines() if SHA_RE.match(line)]


def within(ranges, ends):
    """範囲 `(from, to)` のうち、終わり（`to`）が `ends`（SHA の集合）に入るものだけを、重複を除いて返す。

    git を呼ばない。log の範囲を、照らし合わせる前に PR の commit で絞るために使う（#822）。
    同じ範囲を何度もレビューすると、log に同じ範囲の記録が重なる。重なった分だけ git を
    呼ばないよう、重複を除く。
    """
    ends = set(ends)
    return sorted({(a, b) for a, b in ranges if b in ends})


def covers_commit(sha, ranges, head, cwd=None, deadline=None):
    """完了した記録の範囲のどれかが、commit `sha` 1つの変更（`sha^..sha`）を含むか。

    範囲 `(a, b)` が含むのは、a が `sha^` の祖先（同じを含む）で、`sha` が b の祖先（同じを含む）の
    ときである。b は `head` の祖先に限る（呼ぶ側が `within` で絞る）。
    **git を呼ぶ回数は、範囲の本数によらず3回である**（#822）。範囲ごとに祖先かを問わず、
    `sha^` の祖先の集合と、`sha` から `head` までの子孫の集合を1回ずつ取り、集合で照らす。
    求められなければ例外を上げる。
    """
    if not ranges:
        return False
    code, parent = _git(["rev-parse", "--verify", "--quiet", f"{sha}^"], cwd, deadline)
    if code != 0 or not SHA_RE.match(parent):
        return False
    code, out = _git(["rev-list", parent], cwd, deadline)
    if code != 0:
        raise ValueError(f"{parent[:7]} の祖先を列挙できない")
    ancestors = set(out.splitlines())
    code, out = _git(["rev-list", "--ancestry-path", f"{sha}..{head}"], cwd, deadline)
    if code != 0:
        raise ValueError(f"{sha[:7]}..{head[:7]} の子孫を列挙できない")
    descendants = set(out.splitlines()) | {sha}
    return any(a in ancestors and b in descendants for a, b in ranges)


def log_path(cwd=None, deadline=None):
    """手元の log の path。worktree でも同じ場所になるよう、git の共通の dir に置く。"""
    code, out = _git(["rev-parse", "--path-format=absolute", "--git-common-dir"], cwd, deadline)
    if code != 0 or not out:
        return None
    return Path(out) / LOG_NAME


def parse_arg_range(args):
    """`/code-review` の引数から、範囲の字句（A, B）を1つだけ取る。

    範囲の字句が無い、2つ以上ある、`...`（3点）である、引数が文字列でない、のどれでも `None` を返す。
    """
    if not isinstance(args, str):
        return None
    found = []
    for token in args.split():
        if ".." not in token:
            continue
        if "..." in token:
            return None
        match = ARG_RANGE_RE.match(token)
        if not match:
            return None
        found.append((match.group(1), match.group(2)))
    return found[0] if len(found) == 1 else None


def read_log(path):
    """log の行を読む。読めない行は飛ばす（壊れた行を証拠に数えない）。

    書き込みが多バイト文字の途中で切れても読み続ける。行ごとに UTF-8 として厳密に読み、
    読めない行は飛ばす（log を直すまでどの merge も通らない、を避ける。壊れた byte を
    置き換えて読んだ行を、証拠に数えない）。
    """
    records = []
    try:
        with open(path, "rb") as handle:
            for raw in handle:
                try:
                    record = json.loads(raw.decode("utf-8"))
                except (UnicodeDecodeError, json.JSONDecodeError):
                    continue
                if isinstance(record, dict):
                    records.append(record)
    except FileNotFoundError:
        return []
    return records


def is_findings_report(result):
    """Skill の結果が、レビューが行われたときの報告（指摘の一覧）の形か。

    **規則は1つに固定する。**`` ```json `` の囲みがちょうど1つあり、その中身が JSON の配列で、
    要素がすべて object であること。空の配列（指摘が0件）も数える。囲みの外の文は見ない。
    囲みが無い、2つ以上ある、中身が配列でない、のどれでも数えない。要素の key は見ない
    （報告の形に縛りすぎて、skill の小さな変更で止まらないようにする）。

    Skill の結果に付く情報（`success`、`status` など）は、レビューが行われた回と、利用の上限で
    止まった回とで同じだった。違うのは報告の本文だけだった（2026-11-28 に、fork の `/code-review`
    17回で確かめた。行われた16回はどれもこの規則を通り、止まった1回は囲みが無かった）。
    報告の形が変われば止めすぎになるが、止まれば目に見えるので、素通りよりよい。
    """
    if not isinstance(result, str) or result.count(REPORT_FENCE) != 1:
        return False
    blocks = REPORT_FENCE_RE.findall(result)
    if len(blocks) != 1:
        return False
    try:
        findings = json.loads(blocks[0])
    except json.JSONDecodeError:
        return False
    return isinstance(findings, list) and all(isinstance(item, dict) for item in findings)


def completed_ranges(records):
    """完了した記録の範囲 `(from, to)` の一覧。前と後の記録を `tool_use_id` で組にする。

    後の記録の `success` と `report` がどちらも真のものだけを数える。前の記録だけ（途中で
    止まった実行）は数えない。`report` は、報告が指摘の一覧の形だったことの印である
    （`is_findings_report`）。**印の無い記録は数えない。**印を付ける前の記録には、利用の上限で
    止まった実行を完了と記録したものがあった（2026-11-28）。
    """
    started = {}
    done = []
    for record in records:
        key = record.get("tool_use_id")
        if not isinstance(key, str) or not key:
            continue
        if record.get("event") == "started":
            start, end = record.get("from"), record.get("to")
            if isinstance(start, str) and isinstance(end, str) \
                    and SHA_RE.match(start) and SHA_RE.match(end):
                started[key] = (start, end)
        elif record.get("event") == "completed" and record.get("success") is True \
                and record.get("report") is True:
            if key in started:
                done.append(started[key])
    return done


def uncovered(base_sha, head_sha, ranges, ancestor=is_ancestor):
    """merge-base（base_sha）から head_sha までつながらなければ、届いた先の SHA を返す。

    つながっていれば `None` を返す。`ancestor(a, b)` は a が b の祖先（同じを含む）か。
    """
    cache = {}

    def known(a, b):
        # 同じ組の git の呼び出しを繰り返さない（log は消さないので、範囲は増え続ける）。
        if (a, b) not in cache:
            cache[(a, b)] = ancestor(a, b)
        return cache[(a, b)]

    usable = [(a, b) for a, b in sorted(set(ranges)) if known(b, head_sha)]
    # 届く点を幅で探す。1つの道だけを選ぶと、merge commit のある履歴で、別の道でつながるのに
    # 行き止まりを報告する。
    # 抜けの始まりとして報告する点（best）は、届いた点を足すたびに、今の best の子孫なら置き換える。
    # 届いた点の全部の組を比べない（組の数だけ git を呼ぶと、hook の時間切れを超えうる）。
    reached, frontier, best = {base_sha}, [base_sha], base_sha
    while frontier:
        current = frontier.pop(0)
        if current == head_sha:
            return None
        for a, b in usable:
            if b not in reached and known(a, current) and known(current, b):
                reached.add(b)
                frontier.append(b)
                if known(best, b):
                    best = b
    return best


def body_section(body):
    """PR の本文の「自己レビュー」の節の文字列。無ければ空文字列。

    見出しは、行の頭の `# ` か `## ` である。節は次の見出しで閉じる（`###` 以下では閉じない）。
    **code fence の中の行は見出しと読まない**（#849）。fence は、行の頭の空白0〜3個のあとに
    backtick か tilde が3個以上で開き、同じ字が開きと同じ数以上並び、後ろが空白だけの行で閉じる。

    **読み違えたときは止める側に倒す**（空文字列を返し、範囲0本になる）：
    - fence の外の「自己レビュー」の見出しが2つ以上ある（どちらの節が正しいかを決めない）。
    - 本文の終わりまで fence が閉じない。

    限界：行の頭が backtick 3個で始まる inline code の行も fence の開きと読む。後ろに閉じる行が
    あると、その間の見出しを読み飛ばし、節が長く読まれる。閉じる行が無ければ未閉じとして止まる。
    """
    lines = (body or "").splitlines()
    out, inside, headings, fence = [], False, 0, None
    for line in lines:
        if fence:
            if re.match(rf"^ {{0,3}}{re.escape(fence[0])}{{{len(fence)},}}[ \t]*$", line):
                fence = None
        elif match := FENCE_OPEN_RE.match(line):
            fence = match.group(1)
        elif line.startswith(("# ", "## ")):
            inside = line.split(" ", 1)[1].strip() == BODY_SECTION and line.startswith("## ")
            headings += inside
            continue
        if inside:
            out.append(line)
    if fence or headings > 1:
        return ""
    return "\n".join(out)


def body_field(body):
    """「自己レビュー」の節の中の、範囲の欄（`BODY_FIELD_START` と `BODY_FIELD_END` の行の間）の文字列。

    印は、前後の空白を除くと印だけの行である。欄の外の文（チェックの行、指摘の対応の説明）は
    読まない（#825）。**形が崩れていれば `None` を返す**（範囲0本として止める側に倒す）：
    始まりか終わりが無い、どちらかが2つ以上ある、終わりが始まりより前にある。
    """
    lines = body_section(body).splitlines()
    starts = [i for i, line in enumerate(lines) if line.strip() == BODY_FIELD_START]
    ends = [i for i, line in enumerate(lines) if line.strip() == BODY_FIELD_END]
    if len(starts) != 1 or len(ends) != 1 or ends[0] < starts[0]:
        return None
    return "\n".join(lines[starts[0] + 1:ends[0]])


def body_ranges(body):
    """本文の「自己レビュー」の節の、範囲の欄に書いた範囲の字句 `(A, B)` の一覧。"""
    return BODY_RANGE_RE.findall(body_field(body) or "")


def broken_field_message():
    """範囲の欄が無いか崩れているときに知らせる文。hook と CI で同じ文にする。"""
    return ("本文の「自己レビュー」に範囲の欄が無いか、欄の形が崩れている。"
            f"`{BODY_FIELD_START}` と `{BODY_FIELD_END}` を1行ずつ、この順に書き、"
            "その間に範囲を書く（`.github/pull_request_template.md`）。"
            "印が整っていても、本文の code fence が閉じていないか、"
            "fence の外に「## 自己レビュー」の見出しが2つ以上あると、欄を読まない。")


def resolve_ranges(pairs, cwd=None, deadline=None):
    """字句の範囲を 40 桁に直す。直せないものは `unresolved` に入れて返す。"""
    resolved, unresolved = [], []
    for a, b in pairs:
        full_a, full_b = resolve(a, cwd, deadline), resolve(b, cwd, deadline)
        if full_a and full_b:
            resolved.append((full_a, full_b))
        else:
            unresolved.append(f"{a}..{b}")
    return resolved, unresolved


def skipped_ranges_message(unresolved):
    """本文の範囲のうち、commit を読めずに飛ばしたものを知らせる文。hook と CI で同じ文にする。

    読めない範囲は飛ばす。どの範囲を読めるかは clone によって違う（rebase や force push で
    消えた commit は、CI の clone では読めない）。止めると、clone によって結果が食い違う。
    読めない範囲は merge-base から head への鎖に入りえないので、飛ばしても判定は緩まない。
    """
    return ("本文の「自己レビュー」の範囲のうち、commit を読めないものを飛ばした: "
            + ", ".join(unresolved))


def _main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--base", required=True, help="PR の base の SHA")
    parser.add_argument("--head", required=True, help="PR の head の SHA")
    parser.add_argument("--pr-body-env", required=True,
                        help="PR の本文を入れた環境変数の名前")
    options = parser.parse_args()
    body = os.environ.get(options.pr_body_env, "")
    base, head = resolve(options.base), resolve(options.head)
    if not base or not head:
        print("::error::PR の base か head の commit を読めない。", file=sys.stderr)
        return 1
    start = merge_base(base, head)
    if not start:
        print("::error::PR の base と head の merge-base を求められない。", file=sys.stderr)
        return 1
    pairs = body_ranges(body)
    ranges, unresolved = resolve_ranges(pairs)
    if unresolved:
        print("::warning::" + skipped_ranges_message(unresolved), file=sys.stderr)
    # 欄の確かめは、つながりの判定と切り離す。merge-base と head が同じ（つなぐものが無い）でも、
    # 欄が無いか崩れていれば止める（#825 の受け入れ条件）。
    if body_field(body) is None:
        print("::error::" + broken_field_message(), file=sys.stderr)
        return 1
    reached = uncovered(start, head, ranges)
    if reached:
        print(
            f"::error::本文の「自己レビュー」の範囲の欄に書いたレビューの範囲が、merge-base（{start[:7]}）"
            f"から head（{head[:7]}）までつながっていない。{reached[:7]} から先が抜けている。"
            " 抜けた範囲を subagent（fork）の `/code-review` で見て、範囲を本文に書く"
            "（ターミナルのセッションで走らせるときは CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1 で"
            "起動したものを使う。CONTRIBUTING の「自己レビュー」）。",
            file=sys.stderr,
        )
        return 1
    print(f"レビューの範囲は {start[:7]}..{head[:7]} をつないでいる（{len(ranges)} 本）。")
    return 0


if __name__ == "__main__":
    sys.exit(_main())
