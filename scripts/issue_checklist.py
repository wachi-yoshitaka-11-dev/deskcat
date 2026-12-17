#!/usr/bin/env python3
"""Issueの作業リストから、未チェックの項目を、その下の字下げの注まで出す。

Issueの本文を行の途中で切って読むと、項目の後ろや下の行にある注（「取りやめ」
「〜へ」「判断：」など）を見落とす。実際、取りやめた項目を進める件として
出した（#18 の作業リスト8。[#1078](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/1078)）。

**読み取りだけで、GitHubへ書き込まない。**本文は`gh issue view <番号> --json body`で取る。

節は、見出し（`##`〜`######`）に「作業リスト」（`--section`で変える）を含む節である。
受け入れ条件の照合（`hooks/gh_metadata_guard.py`）と同じ読み方にそろえる。

出す単位は、節の中の一番浅い字下げの項目と、次の同じ深さの項目までのすべての行である
（字下げの注、入れ子の項目、空行の後の字下げの無い段落、引用、code fence）。
その中に未チェックの`- [ ]`が1つでもあれば、まとめて出す。行は切らず、捨てない。
最初の項目より前の行は「節の前置き」として、いつも出す。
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
_FENCE_OPEN_RE = re.compile(r"^ {0,3}(`{3,}(?=[^`]*$)|~{3,})")
_FENCE_CLOSE_RE = re.compile(r"^ {0,3}(`{3,}|~{3,})[ \t]*$")
_ITEM_RE = re.compile(r"^([ \t]*)(?:[-*+]|\d+[.)])(?:[ \t]|$)")
_UNCHECKED_RE = re.compile(r"^[ \t]*(?:[-*+]|\d+[.)])[ \t]+\[ \]")
_CHECKBOX_RE = re.compile(r"^[ \t]*(?:[-*+]|\d+[.)])[ \t]+\[[ xX]\]")
PREAMBLE_MARK = "【節の前置き】"


class ChecklistError(Exception):
    """本文を取れない、または節が無い。"""


def _indent(line):
    return len(line.expandtabs(4)) - len(line.expandtabs(4).lstrip(" "))


def _mark_fences(lines):
    """各行に、code fenceの中（開きと閉じの行を含む）かの印を付けて返す。"""
    marked = []
    fence = None
    for line in lines:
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
            fence = opening.group(1)
            marked.append((line, True))
            continue
        marked.append((line, False))
    return marked


def section_lines(body, name):
    """見出し（`##`〜`######`）に`name`を含む節の行を、fenceの印を付けて返す。

    節は、同じかより浅い見出しが来るところで終わる。該当する節が複数あれば、
    順につなげる。code fenceの中の`#`は見出しとして読まない。
    該当する節が無ければ`ChecklistError`を上げる。
    """
    lines = body.replace("\r\n", "\n").replace("\r", "\n").split("\n")
    found = False
    collected = []
    level = None
    for line, in_fence in _mark_fences(lines):
        heading = None if in_fence else _HEADING_RE.match(line)
        if heading:
            depth = len(heading.group(1))
            title = heading.group(2) or ""
            if level is not None and depth <= level:
                level = None
            if level is None and depth >= 2 and name in title:
                level = depth
                found = True
                continue
        if level is not None:
            collected.append((line, in_fence))
    if not found:
        raise ChecklistError(f"見出し（##〜######）に「{name}」を含む節がない")
    return collected


def _is_item(entry):
    line, in_fence = entry
    return not in_fence and bool(_ITEM_RE.match(line))


def split_units(entries):
    """節の行を、前置きと、一番浅い字下げの項目ごとの単位に分けて返す。

    単位は、項目の行から、次の同じ深さの項目の手前までのすべての行である。
    code fenceの中の行は項目として読まない。行は捨てない。前と後ろの空行だけ落とす。
    """
    indents = [_indent(entry[0]) for entry in entries if _is_item(entry)]
    top = min(indents) if indents else None
    preamble = []
    units = []
    for entry in entries:
        if top is not None and _is_item(entry) and _indent(entry[0]) == top:
            units.append([])
        (units[-1] if units else preamble).append(entry)
    for block in [preamble, *units]:
        while block and not block[-1][0].strip():
            block.pop()
    while preamble and not preamble[0][0].strip():
        preamble.pop(0)
    return preamble, units


def _lines(block):
    return [line for line, _ in block]


def has_unchecked(unit):
    """fenceの外に未チェックの`- [ ]`があるか。"""
    return any(not in_fence and _UNCHECKED_RE.match(line) for line, in_fence in unit)


def has_note(unit):
    """項目の行の下に、checkboxの無い空でない行（注）があるか。"""
    return any(
        line.strip() and (in_fence or not _CHECKBOX_RE.match(line))
        for line, in_fence in unit[1:]
    )


def render(preamble, units, include_checked):
    """出す文と数を返す。

    返すのは、文、出した単位の数、そのうち取りやめの印の数、出さなかった
    チェック済みの単位のうち注のある数である。前置きは、空でなければいつも出す。
    """
    blocks = []
    if any(line.strip() for line, _ in preamble):
        blocks.append(PREAMBLE_MARK + "\n" + "\n".join(_lines(preamble)))
    shown = cancelled = hidden_notes = 0
    for unit in units:
        if not include_checked and not has_unchecked(unit):
            if has_note(unit):
                hidden_notes += 1
            continue
        text = "\n".join(_lines(unit))
        if CANCEL_WORD in text:
            cancelled += 1
            text = f"{CANCEL_MARK}\n{text}"
        blocks.append(text)
        shown += 1
    return "\n\n".join(blocks), shown, cancelled, hidden_notes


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
        help="見出し（##〜######）にこの文字を含む節を読む（既定: 作業リスト）",
    )
    parser.add_argument(
        "--all", action="store_true", help="チェック済みの項目も出す",
    )
    parser.add_argument("--repo", help="gh の --repo に渡す（OWNER/REPO）")
    arguments = parser.parse_args(argv)
    if not arguments.section.strip():
        parser.error("--section が空である")

    try:
        body = fetch_body(arguments.number, arguments.repo)
        preamble, units = split_units(section_lines(body, arguments.section))
    except ChecklistError as error:
        print(f"error: {error}", file=sys.stderr)
        return 2

    text, count, cancelled, hidden_notes = render(preamble, units, arguments.all)
    kind = "項目" if arguments.all else "未チェックを含む項目"
    summary = (
        f"#{arguments.number} {arguments.section}：{kind} {count}"
        f"（{CANCEL_WORD}の注あり {cancelled}）"
    )
    if hidden_notes:
        summary += f"。出していないチェック済みの項目のうち、下に注のあるもの {hidden_notes}（--all で出る）"
    print(summary)
    if text:
        print()
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
