#!/usr/bin/env python3
"""merge の後の片付けの command を順に表示する（[#1078](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/1078)）。

**GitHubへ書き込まない。**`gh`で読み、書き込みの本文とplanを`--out`のdirに置き、
走らせるcommandを表示するだけである。書き込みは表示した`gh`をBashで走らせて行うので、
hookがそのcommandを見る。

- Pull Requestがまだmergeされていなければ、承認のコメントとmergeのcommandを、
  headの40桁のSHAを入れて表示し、exit 1で止める（打たない）。
- mergeされていれば、次のcommandを順に表示する。1〜4は`&&`でつなぎ、落ちた所で止まる。
  途中で落ちたら、残りのcommandを手で続ける。
  1. Issueの作業リストの項目を1つチェックする（`gh issue edit --body-file`）
  2. Pull Request itemの`Target date`を実績日にする（`github_metadata.py apply`、`@closed`）
  3. 済んだことと、`--rest`で受け取った残りのコメント（`gh issue comment --body-file`）
  4. 上のcheckoutのff（未commitの変更が無く、baseのbranchにいるときだけ`--ff-only`。できなければ止め、exitを0にしない）
- 項目は「作業リスト」を含む見出しの節の中だけで照らす。行の読み方は`issue_checklist.py`と同じである。
- baseが`main`のPull Request（昇格を含む）では、Issueと項目を省ける。省けば1と3を出さない。
- 上のcheckoutは`develop`に置くので、baseが`develop`でなければ4を出さない。
"""

import argparse
import json
import re
import shlex
import subprocess
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from issue_checklist import _UNCHECKED_RE  # noqa: E402  行の読み方をissue_checklist.pyとそろえる

TIMEOUT = 60
REPO = "wachi-yoshitaka-11-dev/deskcat"
JST = timezone(timedelta(hours=9))
WORK_LIST_WORD = "作業リスト"
HEADING = re.compile(r"^(#{1,6})\s+(.*?)\s*$")  # 見出しの読み方はhookの受け入れ条件の節と同じ
LINE = re.compile(r"[^\r\n]*(?:\r\n|\r|\n)|[^\r\n]+$")
FENCE = re.compile(r"^[ \t>]*(`{3,}(?=[^`]*$)|~{3,})(.*)$")  # `のfenceはinfo stringに`を含まない（CommonMark）


class CleanupError(Exception):
    """続けられない。"""


def _run(command):
    try:
        result = subprocess.run(command, capture_output=True, text=True,
                                encoding="utf-8", errors="replace", timeout=TIMEOUT)
    except (subprocess.TimeoutExpired, OSError) as error:
        raise CleanupError(f"{' '.join(command)}: {type(error).__name__}: {error}") from error
    if result.returncode != 0:
        raise CleanupError(f"{' '.join(command)}: {result.stdout}{result.stderr}")
    return result.stdout


def _gh_json(arguments):
    try:
        return json.loads(_run(["gh", *arguments]))
    except ValueError as error:
        raise CleanupError(f"gh の応答を読めない: {error}") from error


def _work_list_lines(lines):
    """作業リストの節の中の未チェックの行を、(行の番号, 箱の終わりの位置)で返す。

    節は「作業リスト」を含む見出し（`##`〜`######`）から、次の同じかそれより上の階層の見出しまで。
    code fenceの中の見出しと行は読まない（bashのコメントの`#`を見出しと読まない）。
    """
    found, section_level, fence = [], None, None
    for index, line in enumerate(lines):
        mark = FENCE.match(line.rstrip("\r\n"))
        if mark and fence is None:
            fence = mark.group(1)
            continue
        if fence is not None:
            if mark and mark.group(1)[0] == fence[0] and len(mark.group(1)) >= len(fence) \
                    and not mark.group(2).strip():
                fence = None
            continue
        heading = HEADING.match(line.rstrip("\r\n"))
        if heading:
            level = len(heading.group(1))
            if section_level is not None and level <= section_level:
                section_level = None
            if section_level is None and level >= 2 and WORK_LIST_WORD in heading.group(2):
                section_level = level
            continue
        box = _UNCHECKED_RE.match(line) if section_level is not None else None
        if box:
            found.append((index, box.end()))
    return found


def check_item(body, item):
    """作業リストの項目`item`の未チェックの行を1つだけチェックした本文を返す。

    0行か2行以上なら止める。改行の種類と他の行は変えない。
    """
    lines = LINE.findall(body)
    name = re.compile(r"[ \t]+" + re.escape(item) + r"[.)．：:]?(?:[ \t]|\r?\n?$)")  # 2は2.1・2．1・2:1に当たらない
    hits = [(index, end) for index, end in _work_list_lines(lines) if name.match(lines[index], end)]
    if len(hits) != 1:
        raise CleanupError(f"作業リストの節に、未チェックの項目 {item} が {len(hits)} 行ある（1行のときだけ進める）")
    index, end = hits[0]
    lines[index] = lines[index][:end - 2] + "x" + lines[index][end - 1:]
    return "".join(lines)


def top_checkout():
    common = _run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"]).strip()
    return str(Path(common).parent)


def jst_date(timestamp):
    return datetime.fromisoformat(timestamp.replace("Z", "+00:00")).astimezone(JST).date().isoformat()


def merge_commands(pr):
    sha = pr["headRefOid"]
    method = "--squash" if pr["baseRefName"] == "develop" else "--merge"
    return "\n".join([
        "# 承認のコメントは、慎重に扱う path に触れる PR で、所有者の承認を得た後だけ",
        f"gh pr comment {pr['number']} --repo {REPO} --body {shlex.quote('承認 ' + sha)}",
        f"gh pr merge {pr['number']} --repo {REPO} {method} --subject={shlex.quote(pr['title'])}"
        f" --body-file 本文のfileのpath --match-head-commit {sha}",
    ])


def paths(out, number):
    """PRごとに別の名前にする。別のPRのjournalを読ませない。"""
    return {name: out / f"{name}-{number}{ext}" for name, ext in (
        ("plan", ".local.json"), ("journal", ".local.json"), ("issue-body", ".md"), ("comment", ".md"))}


def cleanup_commands(pr, issue, out, top):
    """`issue`が`None`ならIssueの本文とコメントを出さない。baseが`develop`でなければffを出さない。"""
    q, f = shlex.quote, {k: shlex.quote(str(v)) for k, v in paths(out, pr["number"]).items()}
    git = f"git -C {q(top)}"
    apply = f"python3 scripts/github_metadata.py apply --plan {f['plan']} --journal {f['journal']}"
    remote = " &&\n".join([apply] if issue is None else [
        f"gh issue edit {issue} --repo {REPO} --body-file {f['issue-body']}",
        apply,
        f"gh issue comment {issue} --repo {REPO} --body-file {f['comment']}",
    ])
    if pr["baseRefName"] != "develop":
        return remote
    return remote + " &&\n" + (
        f"{{ {git} diff --quiet HEAD -- && test \"$({git} branch --show-current)\" = {q(pr['baseRefName'])}"
        f" && {git} fetch origin {q(pr['baseRefName'])} && {git} merge --ff-only FETCH_HEAD"
        " || { echo 'ff を止めた。上の出力と、上の checkout の branch と未 commit の変更を見る'; false; }; }")


def _item(text):
    if not text.strip():
        raise argparse.ArgumentTypeError("項目が空")
    return text


def _positive_int(text):
    if not text.isdigit() or int(text) <= 0:
        raise argparse.ArgumentTypeError(f"番号ではない: {text}")
    return int(text)


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="merge の後の片付けの command を表示する（GitHubへ書き込まない）。",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="例：python3 scripts/merge_cleanup.py 1085 1078 3 --rest 残り無し --out scratchpadのpath")
    parser.add_argument("pr", type=_positive_int, help="Pull Requestの番号")
    parser.add_argument("issue", nargs="?", type=_positive_int, help="Issueの番号（baseがmainなら省ける）")
    parser.add_argument("item", nargs="?", type=_item, help="作業リストの項目（例：3、1b、2c-5。Issueと一緒に省ける）")
    parser.add_argument("--rest", help="Issueを渡すときは必須。このmergeの後もIssueにまだ残っていること"
                        "（CONTRIBUTINGの「IssueをcloseしないPull Request」）を作業者が書いて渡す。"
                        "字はそのまま「まだ残っていること：」の後ろに入る。残りが無ければ「残り無し」とだけ渡す")
    parser.add_argument("--out", required=True, type=Path, help="本文とplanを置くdir（scratchpad）")
    arguments = parser.parse_intermixed_args(argv)
    if (arguments.issue is None) != (arguments.item is None):
        parser.error("Issueと項目は2つそろえて渡すか、2つとも省く")
    if (arguments.issue is None) != (arguments.rest is None) or (arguments.rest is not None and not arguments.rest.strip()):
        parser.error("Issue を渡すときは --rest にまだ残っていること（無ければ「残り無し」）を渡す。Issue を省くときは --rest も省く")
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(errors="replace")

    try:
        pr = _gh_json(["pr", "view", str(arguments.pr), "--repo", REPO, "--json",
                       "number,state,mergedAt,mergeCommit,headRefOid,title,baseRefName"])
        if pr["state"] == "OPEN":
            print("まだ merge されていない。次は表示だけで、打たない：\n")
            print(merge_commands(pr))
            return 1
        if pr["state"] != "MERGED":
            raise CleanupError(f"PR #{pr['number']} は {pr['state']}（merge されていない）")
        if arguments.issue is None and pr["baseRefName"] != "main":
            raise CleanupError("base が main でない PR では、Issue と項目を渡す")
        if arguments.issue is not None:
            body = _gh_json(["issue", "view", str(arguments.issue), "--repo", REPO, "--json", "body"])["body"]
            new_body = check_item(body, arguments.item)
        top = top_checkout() if pr["baseRefName"] == "develop" else None
    except (CleanupError, KeyError, TypeError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 2

    out = arguments.out.resolve()  # 表示したcommandをrepoの根で走らせても同じfileを指す
    out.mkdir(parents=True, exist_ok=True)
    merged = f"{pr['mergeCommit']['oid']}、{jst_date(pr['mergedAt'])}"
    f = paths(out, pr["number"])
    if arguments.issue is not None:
        f["issue-body"].write_text(new_body, encoding="utf-8", newline="")
        rest = arguments.rest
        left = "残り無し。" if rest == "残り無し" else f"まだ残っていること：{rest}"
        f["comment"].write_text(
            f"作業リスト {arguments.item} は PR #{pr['number']} で {pr['baseRefName']} へ merge した（{merged}）。\n\n"
            f"{left}\n", encoding="utf-8")
    plan = {"repo": REPO, "kind": "pr", "number": pr["number"],
            "source": f"https://github.com/{REPO}/pull/{pr['number']}",
            "expected": {"Target date": "@closed"}}
    f["plan"].write_text(json.dumps(plan, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"PR #{pr['number']} は merge 済み（{merged}）。中身を確かめて、repo の根で次を順に走らせる：\n")
    print(cleanup_commands(pr, arguments.issue, out, top))
    return 0


if __name__ == "__main__":
    sys.exit(main())
