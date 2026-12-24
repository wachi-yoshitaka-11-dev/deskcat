#!/usr/bin/env python3
"""merge の後の片付けの command を順に表示する（[#1078](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/1078)）。

**GitHubへ書き込まない。**`gh`で読み、書き込みの本文とplanを`--out`のdirに置き、
走らせるcommandを表示するだけである。書き込みは表示した`gh`をBashで走らせて行うので、
hookがそのcommandを見る。

- Pull Requestがまだmergeされていなければ、承認のコメントとmergeのcommandを、
  headの40桁のSHAを入れて表示し、exit 1で止める（打たない）。
- mergeされていれば、次のcommandを順に表示する。1〜3は`&&`でつなぎ、落ちた所で止まる。
  4は、fetchと`gh`を同じcommandに置かないように、別のcommandとして出す（#977）。
  途中で落ちたら、残りのcommandを手で続ける。
  1. Issueの作業リストの、PRが埋める項目をすべてチェックし、行の末に`（PR #N、mergeのSHAの8桁）`を足す（`gh issue edit --body-file`）
  2. Pull Request itemの`Target date`を実績日にする（`github_metadata.py apply`、`@closed`）
  3. 済んだことと、`--rest`で受け取った残りのコメント（`gh issue comment --body-file`）
  4. 上のcheckoutのff（未commitの変更が無く、baseのbranchにいるときだけ`--ff-only`。できなければ止め、exitを0にしない）
- 埋める項目は、PRの本文の「作業リストの項目」の節の行で読む。節の空でない行は、どれも次の形と全体で一致しなければならない：
  `- #N の作業リスト ID`（`- `・`* `は省ける）。後ろに付けてよいのは、`#`と括弧を含まない閉じた`（…）`1つと`。`だけ。
  IDは半角の英数字で、`-`・`.`の後には漢字も置ける。形の外として許すのは、空の行（閉じたHTMLのコメントだけの行を含む）と、
  `Issueなし：`で始まる行だけである。ほかの行（説明の文、別のrepoの名指し、全角の数字、code fence）があれば、何も書かずに止める。
  同じ形で別のIssueを指す行は、引いているだけとして最後に並べ、チェックしない。
  名指しが無いとき、名指した行が未チェックで1行だけ無いとき、節の中のcode fenceの中の`<!--`・`-->`と、節の中で閉じていない`<!--`でも止める。
  節の外のコメントとcode fenceは、fenceの中の見出しを読まないことのほかは見ない。
- 項目は「作業リスト」を含む見出しの節の中だけで照らす。行の読み方は`issue_checklist.py`と同じである。
- baseが`main`のPull Request（昇格を含む）では、Issueを省ける。省けば1と3を出さない。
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


def check_items(body, items, mark=""):
    """作業リストの項目`items`の未チェックの行をそれぞれ1つずつチェックし、行の末に`mark`を足した本文を返す。

    どれかが0行か2行以上なら、全部を挙げて止める（何もチェックしない）。改行の種類と他の行は変えない。
    """
    lines, found, errors = LINE.findall(body), _work_list_lines(LINE.findall(body)), []
    hits = []
    for item in items:
        name = re.compile(r"[ \t]+" + re.escape(item) + r"[.)．：:]?(?:[ \t]|\r?\n?$)")  # 2は2.1・2．1・2:1に当たらない
        rows = [(index, end) for index, end in found if name.match(lines[index], end)]
        if len(rows) != 1:
            errors.append(f"{item}（{len(rows)} 行）")
        hits.extend(rows[:1])
    if errors:
        raise CleanupError("作業リストの節で、未チェックの行が1行でない項目：" + "、".join(errors) + "（どれも1行のときだけ進める）")
    for index, end in hits:
        line = lines[index]
        text = line.rstrip("\r\n")
        rest = text[end - 1:].rstrip() + mark if mark else text[end - 1:]
        lines[index] = text[:end - 2] + "x" + rest + line[len(text):]
    return "".join(lines)


ITEM_LINE = re.compile(r"(?:[-*][ \t]+)?#([0-9]+)[ \t]*の[ \t]*作業リスト[ \t]*"
                       r"([0-9A-Za-z]+(?:[-.][0-9A-Za-z\u4e00-\u9fff]+)*)(?:[ \t]*（[^（）()#\r\n]*）)?。?[ \t]*")
LINE_FORM = ("行の形：「- #N の作業リスト ID」。後ろに付けてよいのは、# と括弧を含まない閉じた（…）1つと「。」だけ。"
             "説明は節の外に書く。例：「- #1060 の作業リスト 8b-2b（message.rs を除く）」を1行に1つ")
SECTION_WORD = "作業リストの項目"


def _fence_step(line, fence):
    """fenceの外ならfenceを開く字（無ければNone）、中なら閉じた後の状態を返す。返り値の2つ目はfenceの行か。"""
    mark = FENCE.match(line)
    if fence is None:
        return (mark.group(1), True) if mark else (None, False)
    closes = mark and mark.group(1)[0] == fence[0] and len(mark.group(1)) >= len(fence) and not mark.group(2).strip()
    return (None if closes else fence), True


def _pr_item_section(body):
    """PRの本文の「作業リストの項目」の節の行を、閉じたHTMLのコメントを除いて返す。見出しは除く。節が無ければNone。

    節の外は、code fenceの中の見出しを読まないことだけを見る。節の中では、code fenceの行をNoneにし、
    fenceの中の`<!--`・`-->`と、閉じていない`<!--`は、読み切れないので止める。
    """
    kept, level, fence, comment = [], None, None, False
    for number, line in enumerate(body.splitlines(), 1):
        if level is None:
            fence, fenced = _fence_step(line, fence)
            heading = None if fenced or fence is not None else HEADING.match(line)
            if heading and SECTION_WORD in heading.group(2):
                level = len(heading.group(1))
            continue
        if comment:
            if "-->" not in line:
                kept.append("")  # 閉じたコメントの中の行
                continue
            line, comment = line.split("-->", 1)[1], False
        else:
            opened = fence is None
            fence, fenced = _fence_step(line, fence)
            if fenced:
                if "<!--" in line or "-->" in line:
                    raise CleanupError(f"PR の本文の {number} 行目：code fence の中に <!-- か --> がある（読み切れない）")
                kept.append(None)  # fenceの行は読まない。Noneで印を付ける
                continue
            heading = HEADING.match(line) if opened else None
            if heading and len(heading.group(1)) <= level:
                break
        line = re.sub(r"<!--.*?-->", "", line)
        if "<!--" in line:
            line, comment = line.split("<!--", 1)[0], True
        if not HEADING.match(line):
            kept.append(line)
    if comment:
        raise CleanupError("「作業リストの項目」の節に、閉じていない <!-- がある（読み切れない）")
    return None if level is None else kept


def named_items(pr_body, issue):
    """PRの本文が埋めるIssue`issue`の項目と、別のIssueを引いているだけの行を(項目, [(Issue, 行)])で返す。

    節の空でない行が1つでも形に合わなければ止める。別のIssueの行も同じ形を求め、チェックしない。
    """
    lines = _pr_item_section(pr_body)
    if lines is None:
        raise CleanupError(f"PR の本文に「{SECTION_WORD}」の節が無い。{LINE_FORM}")
    fills, cited, errors = [], [], []
    for line in lines:
        if line is None:
            errors.append("節の中の code fence")
            continue
        text = line.strip()
        if not text or text.startswith("Issueなし："):
            continue
        item = ITEM_LINE.fullmatch(text)
        if item is None:
            errors.append(f"「{text[:40]}」")
        elif int(item.group(1)) != issue:
            cited.append((int(item.group(1)), text))
        elif item.group(2) not in fills:
            fills.append(item.group(2))
    if errors:
        raise CleanupError("「作業リストの項目」の節に、形に合わない行がある：" + "、".join(errors) + f"。{LINE_FORM}")
    if not fills:
        raise CleanupError(f"「作業リストの項目」の節に、#{issue} の作業リストの名指しが無い。{LINE_FORM}")
    return fills, cited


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


def paths(out, number, issue):
    """PRごと、本文とコメントはIssueごとにも、別の名前にする。別のPRのjournalを読ませない。"""
    return {name: out / f"{name}-{number}{ext}" for name, ext in (
        ("plan", ".local.json"), ("journal", ".local.json"), ("issue-body", f"-{issue}.md"), ("comment", f"-{issue}.md"))}


def cleanup_commands(pr, issue, out, top):
    """`issue`が`None`ならIssueの本文とコメントを出さない。baseが`develop`でなければffを出さない。"""
    q, f = shlex.quote, {k: shlex.quote(str(v)) for k, v in paths(out, pr["number"], issue).items()}
    git = f"git -C {q(top)}"
    apply = f"python3 scripts/github_metadata.py apply --plan {f['plan']} --journal {f['journal']}"
    remote = " &&\n".join([apply] if issue is None else [
        f"gh issue edit {issue} --repo {REPO} --body-file {f['issue-body']}",
        apply,
        f"gh issue comment {issue} --repo {REPO} --body-file {f['comment']}",
    ])
    if pr["baseRefName"] != "develop":
        return remote
    return remote + "\n\n上が通ったら、別の Bash の呼び出しで走らせる：\n\n" + (
        f"{{ {git} diff --quiet HEAD -- && test \"$({git} branch --show-current)\" = {q(pr['baseRefName'])}"
        f" && {git} fetch origin {q(pr['baseRefName'])} && {git} merge --ff-only FETCH_HEAD"
        " || { echo 'ff を止めた。上の出力と、上の checkout の branch と未 commit の変更を見る'; false; }; }")


def _positive_int(text):
    if not text.isdigit() or int(text) <= 0:
        raise argparse.ArgumentTypeError(f"番号ではない: {text}")
    return int(text)


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="merge の後の片付けの command を表示する（GitHubへ書き込まない）。",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="例：python3 scripts/merge_cleanup.py 1085 1078 --rest 残り無し --out scratchpadのpath\n"
               "項目は渡さない。PR の本文の「作業リストの項目」から読む。")
    parser.add_argument("pr", type=_positive_int, help="Pull Requestの番号")
    parser.add_argument("issue", nargs="?", type=_positive_int, help="Issueの番号（baseがmainなら省ける）")
    parser.add_argument("--rest", help="Issueを渡すときは必須。このmergeの後もIssueにまだ残っていること"
                        "（CONTRIBUTINGの「IssueをcloseしないPull Request」）を作業者が書いて渡す。"
                        "字はそのまま「まだ残っていること：」の後ろに入る。残りが無ければ「残り無し」とだけ渡す")
    parser.add_argument("--out", required=True, type=Path, help="本文とplanを置くdir（scratchpad）")
    arguments = parser.parse_intermixed_args(argv)
    if (arguments.issue is None) != (arguments.rest is None) or (arguments.rest is not None and not arguments.rest.strip()):
        parser.error("Issue を渡すときは --rest にまだ残っていること（無ければ「残り無し」）を渡す。Issue を省くときは --rest も省く")
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(errors="replace")

    try:
        pr = _gh_json(["pr", "view", str(arguments.pr), "--repo", REPO, "--json",
                       "number,state,mergedAt,mergeCommit,headRefOid,title,baseRefName,body"])
        if pr["state"] == "OPEN":
            print("まだ merge されていない。次は表示だけで、打たない：\n")
            print(merge_commands(pr))
            return 1
        if pr["state"] != "MERGED":
            raise CleanupError(f"PR #{pr['number']} は {pr['state']}（merge されていない）")
        if arguments.issue is None and pr["baseRefName"] != "main":
            raise CleanupError("base が main でない PR では、Issue を渡す")
        if arguments.issue is not None:
            body = _gh_json(["issue", "view", str(arguments.issue), "--repo", REPO, "--json", "body"])["body"]
            items, cited = named_items(pr["body"], arguments.issue)
            new_body = check_items(body, items, f"（PR #{pr['number']}、{pr['mergeCommit']['oid'][:8]}）")
        top = top_checkout() if pr["baseRefName"] == "develop" else None
    except (CleanupError, KeyError, TypeError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 2

    out = arguments.out.resolve()  # 表示したcommandをrepoの根で走らせても同じfileを指す
    out.mkdir(parents=True, exist_ok=True)
    merged = f"{pr['mergeCommit']['oid']}、{jst_date(pr['mergedAt'])}"
    f = paths(out, pr["number"], arguments.issue)
    if arguments.issue is not None:
        f["issue-body"].write_text(new_body, encoding="utf-8", newline="")
        rest = arguments.rest
        left = "残り無し。" if rest == "残り無し" else f"まだ残っていること：{rest}"
        f["comment"].write_text(
            f"作業リスト {'、'.join(items)} は PR #{pr['number']} で {pr['baseRefName']} へ merge した（{merged}）。\n\n"
            f"{left}\n", encoding="utf-8")
    plan = {"repo": REPO, "kind": "pr", "number": pr["number"],
            "source": f"https://github.com/{REPO}/pull/{pr['number']}",
            "expected": {"Target date": "@closed"}}
    f["plan"].write_text(json.dumps(plan, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    if arguments.issue is not None:
        print(f"#{arguments.issue} の作業リストでチェックする項目：{'、'.join(items)}")
    print(f"PR #{pr['number']} は merge 済み（{merged}）。中身を確かめて、repo の根で次を順に走らせる：\n")
    print(cleanup_commands(pr, arguments.issue, out, top))
    if arguments.issue is not None:
        print("\n引いているだけの行（チェックしない。その Issue の片付けは、Issue ごとに走らせる）："
              + ("".join(f"\n#{number}：{text}" for number, text in cited) if cited else "無し"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
