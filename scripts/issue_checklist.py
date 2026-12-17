#!/usr/bin/env python3
"""Issueの作業リストの節を、1行も落とさず、未チェックの行と取りやめの行に印を付けて出す。

Issueの本文を行の途中で切って読むと、項目の後ろや下の行にある注（「取りやめ」
「〜へ」「判断：」など）を見落とす。実際、取りやめた項目を進める件として
出した（#18 の作業リスト8。[#1078](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/1078)）。

**読み取りだけで、GitHubへ書き込まない。**本文は`gh issue view <番号> --json body`で取る。

節は、見出し（`##`〜`######`）に「作業リスト」（`--section`で変える）を含む節で、
次の同じかより浅い見出しの手前までである。code fenceの中の`#`は見出しと読まない。
見出しは`#`で始まる形だけを読む（下線の形の見出しとHTMLのコメントは読み解かない）。
**節の中は何も隠さない。**チェック済みの項目も、注も、そのまま出す。
行の頭に、未チェックの`- [ ]`の行は`▶`、「取りやめ」を含む行は`※`の印を付ける。
"""

import argparse
import json
import re
import subprocess
import sys

TIMEOUT = 60
CANCEL_WORD = "取りやめ"
UNCHECKED_MARK = "▶"
CANCEL_MARK = "※"

_HEADING_RE = re.compile(r"^ {0,3}(#{1,6})(?![^ \t])(?:[ \t]+(.*?))?[ \t#]*$")
_FENCE_OPEN_RE = re.compile(r"^([ \t>]*)(`{3,}(?=[^`]*$)|~{3,})")
_FENCE_CLOSE_RE = re.compile(r"^[ \t>]*(`{3,}|~{3,})[ \t]*$")
_UNCHECKED_RE = re.compile(r"^[ \t>]*(?:[-*+]|\d+[.)])[ \t]+\[ \]")


class ChecklistError(Exception):
    """本文を取れない、または節が無い。"""


def _indent(line):
    expanded = line.expandtabs(4)
    return len(expanded) - len(expanded.lstrip(" "))


def _mark_fences(lines):
    """各行に、code fenceの中（開きと閉じの行を含む）かの印を付けて返す。

    list itemの中で字下げしたfenceも読むため、前の空白の数は問わない。
    開きより浅い字下げの空でない行が来たら、fenceを含むlist itemが終わったとして閉じる。
    閉じないfenceは本文の終わりまで続くと読む（節を長く読む側に倒れる）。
    """
    marked = []
    fence = None
    fence_indent = 0
    for line in lines:
        if fence is not None and line.strip() and _indent(line) < fence_indent:
            fence = None
        if fence is not None:
            closing = _FENCE_CLOSE_RE.match(line)
            if closing and closing.group(1)[0] == fence[0] and len(
                closing.group(1)
            ) >= len(fence):
                fence = None
            marked.append((line, True))
            continue
        opening = _FENCE_OPEN_RE.match(line)
        if opening:
            fence = opening.group(2)
            fence_indent = _indent(opening.group(1))
            marked.append((line, True))
            continue
        marked.append((line, False))
    return marked


def sections(body, name):
    """見出し（`##`〜`######`）に`name`を含む節を、`(見出しの行, 行の列)`の列で返す。

    行の列の各要素は`(行, fenceの中か)`である。該当する節が無ければ
    `ChecklistError`を上げる。
    """
    lines = body.replace("\r\n", "\n").replace("\r", "\n").split("\n")
    found = []
    level = None
    for line, in_fence in _mark_fences(lines):
        heading = None if in_fence else _HEADING_RE.match(line)
        if heading:
            depth = len(heading.group(1))
            if level is not None and depth <= level:
                level = None
            if level is None and depth >= 2 and name in (heading.group(2) or ""):
                level = depth
                found.append((line, []))
                continue
        if level is not None:
            found[-1][1].append((line, in_fence))
    if not found:
        raise ChecklistError(f"見出し（##〜######）に「{name}」を含む節がない")
    return found


def render(found):
    """出す文と、未チェックの行の数と、取りやめを含む行の数を返す。

    各行の頭に、印の2字と空白1字を付ける。行の中身は変えない。
    節の見出しの行にも取りやめの印を付ける。節の後ろの空行だけ落とす。
    """
    blocks = []
    unchecked = cancelled = 0
    for heading, entries in found:
        entries = list(entries)
        while entries and not entries[-1][0].strip():
            entries.pop()
        out = []
        for index, (line, in_fence) in enumerate([(heading, False), *entries]):
            is_unchecked = (
                index > 0 and not in_fence and bool(_UNCHECKED_RE.match(line))
            )
            is_cancel = CANCEL_WORD in line
            unchecked += is_unchecked
            cancelled += is_cancel
            mark = (UNCHECKED_MARK if is_unchecked else " ") + (
                CANCEL_MARK if is_cancel else " "
            )
            out.append(f"{mark} {line}" if line else mark.rstrip())
        blocks.append("\n".join(out))
    return "\n\n".join(blocks), unchecked, cancelled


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
        description="Issueの作業リストの節を、1行も落とさず印を付けて出す（読み取りだけ）。"
    )
    parser.add_argument("number", type=_positive_int, help="Issueの番号")
    parser.add_argument(
        "--section", default="作業リスト",
        help="見出し（##〜######）にこの文字を含む節を読む（既定: 作業リスト）",
    )
    parser.add_argument("--repo", help="gh の --repo に渡す（OWNER/REPO）")
    arguments = parser.parse_args(argv)
    # 印と本文の字は、stdoutの文字コード（Windowsのcp932など）で表せないことがある。
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    if not arguments.section.strip():
        parser.error("--section が空である")

    try:
        body = fetch_body(arguments.number, arguments.repo)
        found = sections(body, arguments.section)
    except ChecklistError as error:
        print(f"error: {error}", file=sys.stderr)
        return 2

    text, unchecked, cancelled = render(found)
    print(
        f"#{arguments.number} {arguments.section}：節 {len(found)}、"
        f"{UNCHECKED_MARK}未チェックの行 {unchecked}、"
        f"{CANCEL_MARK}{CANCEL_WORD}を含む行 {cancelled}"
    )
    print()
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
