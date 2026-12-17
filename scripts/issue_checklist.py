#!/usr/bin/env python3
"""Issueの本文の全体を、1行も落とさず、未チェックの行と取りやめの行に印を付けて出す。

Issueの本文を行の途中で切って読むと、項目の後ろや下の行にある注（「取りやめ」
「〜へ」「判断：」など）を見落とす。実際、取りやめた項目を進める件として
出した（#18 の作業リスト8。[#1078](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/1078)）。

**読み取りだけで、GitHubへ書き込まない。**本文は`gh issue view <番号> --json body`で取る。

**Markdownの構造は読み解かない。**節で切らず、行を隠さず、行の中身を変えない。
1行ずつ、未チェックの`- [ ]`の行の頭に`◆`、「取りやめ」を含む行の頭に`※`を付けるだけである。
code fenceの中の見本の`- [ ]`にも印が付く（多めに付くだけで、何も隠れない）。
"""

import argparse
import json
import re
import subprocess
import sys

TIMEOUT = 60
CANCEL_WORD = "取りやめ"
UNCHECKED_MARK = "◆"
CANCEL_MARK = "※"
NO_MARK = "　"  # 全角の空白。印と同じ幅にそろえる

_UNCHECKED_RE = re.compile(r"^[ \t>]*(?:[-*+]|\d+[.)])[ \t]+\[ \]")


class ChecklistError(Exception):
    """本文を取れない。"""


def body_lines(body):
    """本文を行に分ける。改行の種類だけをそろえ、行は落とさない。

    本文の終わりの改行の後ろの空は行と数えない。空の本文は0行である。
    """
    if not body:
        return []
    lines = body.replace("\r\n", "\n").replace("\r", "\n").split("\n")
    if len(lines) > 1 and lines[-1] == "":
        lines.pop()
    return lines


def render(lines):
    """印を付けた文と、未チェックの行の数と、取りやめを含む行の数を返す。"""
    out = []
    unchecked = cancelled = 0
    for line in lines:
        is_unchecked = bool(_UNCHECKED_RE.match(line))
        is_cancel = CANCEL_WORD in line
        unchecked += is_unchecked
        cancelled += is_cancel
        mark = (UNCHECKED_MARK if is_unchecked else NO_MARK) + (
            CANCEL_MARK if is_cancel else NO_MARK
        )
        out.append(f"{mark} {line}")
    return "\n".join(out), unchecked, cancelled


def _run_gh(arguments):
    try:
        result = subprocess.run(
            ["gh", *arguments],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=TIMEOUT,
        )
    except (subprocess.TimeoutExpired, OSError) as error:
        raise ChecklistError(
            f"gh {' '.join(arguments)} failed: {type(error).__name__}: {error}"
        ) from error
    if result.returncode != 0:
        raise ChecklistError(
            f"gh {' '.join(arguments)} failed: {result.stdout}{result.stderr}"
        )
    return result.stdout


def fetch_body(number, repo=None):
    arguments = ["issue", "view", str(number), "--json", "body"]
    if repo:
        arguments += ["--repo", repo]
    output = _run_gh(arguments)
    try:
        body = json.loads(output)["body"]
    except (ValueError, KeyError, TypeError) as error:
        raise ChecklistError(f"gh の応答を読めない: {error}") from error
    if not isinstance(body, str):
        raise ChecklistError("gh の応答の body が文字列でない")
    return body


def _positive_int(text):
    if not text.isdigit() or int(text) <= 0:
        raise argparse.ArgumentTypeError(f"Issueの番号ではない: {text}")
    return int(text)


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="Issueの本文の全体を、1行も落とさず印を付けて出す（読み取りだけ）。"
    )
    parser.add_argument("number", type=_positive_int, help="Issueの番号")
    parser.add_argument("--repo", help="gh の --repo に渡す（OWNER/REPO）")
    arguments = parser.parse_args(argv)
    # stdoutの文字コード（Windowsのcp932など）で表せない字があっても落ちないよう、
    # 文字コードは変えず、表せない字だけ置き換える。印の字はcp932で表せる。
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(errors="replace")

    try:
        body = fetch_body(arguments.number, arguments.repo)
    except ChecklistError as error:
        print(f"error: {error}", file=sys.stderr)
        return 2

    lines = body_lines(body)
    text, unchecked, cancelled = render(lines)
    print(
        f"#{arguments.number}：行 {len(lines)}、"
        f"{UNCHECKED_MARK}未チェックの行 {unchecked}、"
        f"{CANCEL_MARK}{CANCEL_WORD}を含む行 {cancelled}"
    )
    print()
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
