#!/usr/bin/env python3
"""Issueの作業リストから、未チェックの項目を、その下の字下げの注まで出す。

Issueの本文を行の途中で切って読むと、項目の後ろや下の行にある注（「取りやめ」
「〜へ」「判断：」など）を見落とす。実際、取りやめた項目を進める件として
出した（#18 の作業リスト8。[#1078](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/1078)）。

**読み取りだけで、GitHubへ書き込まない。**本文は`gh issue view <番号> --json body`で取る。

出す単位は、節の中の一番浅い字下げの項目と、その下に続く行のすべてである
（字下げの深い行、空行をはさんだ字下げの行、項目の段落の続きの行）。
その中に未チェックの`- [ ]`が1つでもあれば、まとめて出す。行は切らない。
「取りやめ」を含む単位には、先頭に印を付ける。
"""

import argparse
import json
import re
import subprocess
import sys

TIMEOUT = 60
CANCEL_WORD = "取りやめ"
CANCEL_MARK = "【取りやめの注あり】"

_HEADING_RE = re.compile(r"^ {0,3}(#{1,6})(?:[ \t]+(.*?))?[ \t#]*$")
_FENCE_RE = re.compile(r"^ {0,3}(`{3,}|~{3,})")
_ITEM_RE = re.compile(r"^([ \t]*)(?:[-*+]|\d+[.)])(?:[ \t]|$)")
_UNCHECKED_RE = re.compile(r"^[ \t]*(?:[-*+]|\d+[.)])[ \t]+\[ \]")


class ChecklistError(Exception):
    """本文を取れない、または節が無い。"""


def _indent(line):
    return len(line.expandtabs(4)) - len(line.expandtabs(4).lstrip(" "))


def section_lines(body, name):
    """見出しの文字が`name`で始まる節の行を、すべて返す。

    節は、同じかより浅い見出しが来るところで終わる。code fenceの中の`#`は
    見出しとして読まない。該当する節が無ければ`ChecklistError`を上げる。
    """
    lines = body.replace("\r\n", "\n").replace("\r", "\n").split("\n")
    found = False
    collected = []
    level = None
    fence = None
    for line in lines:
        fence_match = _FENCE_RE.match(line)
        if fence is not None:
            if fence_match and fence_match.group(1)[0] == fence[0] and len(
                fence_match.group(1)
            ) >= len(fence):
                fence = None
            if level is not None:
                collected.append(line)
            continue
        if fence_match:
            fence = fence_match.group(1)
            if level is not None:
                collected.append(line)
            continue
        heading = _HEADING_RE.match(line)
        if heading:
            depth = len(heading.group(1))
            title = (heading.group(2) or "").strip()
            if level is not None and depth <= level:
                level = None
            if level is None and title.startswith(name):
                level = depth
                found = True
                continue
        if level is not None:
            collected.append(line)
    if not found:
        raise ChecklistError(f"見出しが「{name}」で始まる節がない")
    return collected


def split_units(lines):
    """節の行を、一番浅い字下げの項目ごとの単位に分ける。

    単位は項目の行と、その下に続く行（字下げの深い行、空行、空行の後の
    字下げの深い行、空でない行の直後に続く項目でも見出しでもない行）である。
    単位の外の行（節の前置きの文など）は捨てる。末尾の空行は落とす。
    """
    item_indents = [_indent(line) for line in lines if _ITEM_RE.match(line)]
    if not item_indents:
        return []
    top = min(item_indents)
    units = []
    current = None
    previous_blank = True
    for line in lines:
        blank = not line.strip()
        if current is not None:
            if blank or _indent(line) > top:
                current.append(line)
                previous_blank = blank
                continue
            lazy = (
                not previous_blank
                and not _ITEM_RE.match(line)
                and not _HEADING_RE.match(line)
                and not _FENCE_RE.match(line)
            )
            if lazy:
                current.append(line)
                previous_blank = False
                continue
            units.append(current)
            current = None
        if not blank and _ITEM_RE.match(line) and _indent(line) == top:
            current = [line]
        previous_blank = blank
    if current is not None:
        units.append(current)
    for unit in units:
        while unit and not unit[-1].strip():
            unit.pop()
    return units


def has_unchecked(unit):
    return any(_UNCHECKED_RE.match(line) for line in unit)


def render(units, include_checked):
    """出す単位を選び、取りやめの印を付けた文と、出した数と取りやめの数を返す。"""
    blocks = []
    cancelled = 0
    for unit in units:
        if not include_checked and not has_unchecked(unit):
            continue
        text = "\n".join(unit)
        if CANCEL_WORD in text:
            cancelled += 1
            text = f"{CANCEL_MARK}\n{text}"
        blocks.append(text)
    return "\n\n".join(blocks), len(blocks), cancelled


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
        description="Issueの作業リストの未チェックの項目を、下の注まで行を切らずに出す（読み取りだけ）。"
    )
    parser.add_argument("number", type=_positive_int, help="Issueの番号")
    parser.add_argument(
        "--section", default="作業リスト",
        help="見出しがこの文字で始まる節を読む（既定: 作業リスト）",
    )
    parser.add_argument(
        "--all", action="store_true", help="チェック済みの項目も出す",
    )
    parser.add_argument("--repo", help="gh の --repo に渡す（OWNER/REPO）")
    arguments = parser.parse_args(argv)

    try:
        body = fetch_body(arguments.number, arguments.repo)
        units = split_units(section_lines(body, arguments.section))
    except ChecklistError as error:
        print(f"error: {error}", file=sys.stderr)
        return 2

    text, count, cancelled = render(units, arguments.all)
    kind = "項目" if arguments.all else "未チェックを含む項目"
    print(
        f"#{arguments.number} {arguments.section}：{kind} {count}"
        f"（{CANCEL_WORD}の注あり {cancelled}）"
    )
    if text:
        print()
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
