#!/usr/bin/env python3
"""merge の後の片付けの command を、1つの block にして表示する（[#1078](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/1078)）。

**GitHubへ書き込まない。**`gh`で読み、書き込みの本文とplanを`--out`のdirに置き、
走らせるcommandを表示するだけである。書き込みは表示した`gh`をBashで走らせて行うので、
hookがそのcommandを見る。

- Pull Requestがまだmergeされていなければ、承認のコメントとmergeのcommandを、
  headの40桁のSHAを入れて表示し、exit 1で止める（打たない）。
- mergeされていれば、次を1つの`&&`の鎖で表示する。失敗した所で止まり、exitは0でない。
  fileの名前はPRの番号ごとに分ける。途中で落ちたら、同じblockを走らせ直せば続きから進む
  （コメントより前の手順は、2回目には何も変えない）。
  1. Issueの作業リストの項目を1つチェックする（`gh issue edit --body-file`）。直前に本文を読み、
     読んだときの本文なら書き、チェック済みの本文なら飛ばし、どちらでもなければ止める
  2. Pull Request itemの`Target date`を実績日にする（`github_metadata.py apply`、`@closed`）
  3. 上のcheckoutのff（未commitの変更が無く、baseのbranchにいるときだけ。できなければ止めて知らせる）
  4. 済んだことのコメント（`gh issue comment --body-file`）
"""

import argparse
import json
import re
import shlex
import subprocess
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path

TIMEOUT = 60
REPO = "wachi-yoshitaka-11-dev/deskcat"
JST = timezone(timedelta(hours=9))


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


def check_item(body, item):
    """作業リストの項目`item`の未チェックの行を1つだけチェックした本文を返す。

    0行か2行以上なら止める。改行の種類と他の行は変えない。
    """
    pattern = re.compile(r"^([ \t]*[-*+][ \t]+)\[ \]([ \t]+" + re.escape(item) + r"(?:[.)．：:]|[ \t]|\r?$))",
                         re.MULTILINE)
    found = pattern.findall(body)
    if len(found) != 1:
        raise CleanupError(f"未チェックの作業リストの項目 {item} が {len(found)} 行ある（1行のときだけ進める）")
    return pattern.sub(r"\1[x]\2", body, count=1)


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
        f"gh pr comment {pr['number']} --body {shlex.quote('承認 ' + sha)}",
        f"gh pr merge {pr['number']} {method} --subject={shlex.quote(pr['title'])}"
        f" --body-file <本文のfile> --match-head-commit {sha}",
    ])


def paths(out, number):
    """PRごとに別の名前にする。別のPRのjournalを読ませない。"""
    return {name: out / f"{name}-{number}{ext}" for name, ext in (
        ("plan", ".local.json"), ("journal", ".local.json"), ("orig-body", ".txt"), ("now-body", ".txt"),
        ("done-body", ".txt"),
        ("issue-body", ".md"), ("comment", ".md"))}


def cleanup_commands(pr, issue, out, top):
    """1つの`&&`の鎖にする。どこかで失敗すれば後ろは走らず、exitは0でない。"""
    q, f = shlex.quote, {k: shlex.quote(str(v)) for k, v in paths(out, pr["number"]).items()}
    ff = (f"{{ git -C {q(top)} diff --quiet HEAD --"
          f" && test \"$(git -C {q(top)} branch --show-current)\" = {q(pr['baseRefName'])}"
          f" && git -C {q(top)} fetch origin {q(pr['baseRefName'])}"
          f" && git -C {q(top)} merge --ff-only FETCH_HEAD"
          f" || {{ echo 'ff を止めた：上の checkout に未 commit の変更があるか、branch が違うか、ff できない'; false; }}; }}")
    changed = "{ echo 'Issue の本文が読んだ後に変わった。走らせ直す'; false; }"
    edit = f"gh issue edit {issue} --repo {REPO} --body-file {f['issue-body']}"
    return " &&\n".join([
        f"gh issue view {issue} --repo {REPO} --json body --jq .body > {f['now-body']}",
        f"{{ cmp -s {f['now-body']} {f['done-body']} || {{ {{ cmp -s {f['now-body']} {f['orig-body']} || {changed}; }} && {edit}; }}; }}",
        f"python3 scripts/github_metadata.py apply --plan {f['plan']} --journal {f['journal']}",
        ff,
        f"gh issue comment {issue} --repo {REPO} --body-file {f['comment']}",
    ])


def _positive_int(text):
    if not text.isdigit() or int(text) <= 0:
        raise argparse.ArgumentTypeError(f"番号ではない: {text}")
    return int(text)


def main(argv=None):
    parser = argparse.ArgumentParser(description="merge の後の片付けの command を表示する（GitHubへ書き込まない）。")
    parser.add_argument("pr", type=_positive_int, help="Pull Requestの番号")
    parser.add_argument("issue", type=_positive_int, help="Issueの番号")
    parser.add_argument("item", help="作業リストの項目（例：3、1b、2c-5）")
    parser.add_argument("--out", required=True, type=Path, help="本文とplanを置くdir（scratchpad）")
    arguments = parser.parse_args(argv)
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
        body = _gh_json(["issue", "view", str(arguments.issue), "--repo", REPO, "--json", "body"])["body"]
        new_body = check_item(body, arguments.item)
        top = top_checkout()
    except (CleanupError, KeyError, TypeError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 2

    out = arguments.out
    out.mkdir(parents=True, exist_ok=True)
    merged = f"{pr['mergeCommit']['oid']}、{jst_date(pr['mergedAt'])}"
    f = paths(out, pr["number"])
    # `gh --jq .body`は終わりに改行を1つ足すので、比べる側にも足す。
    f["orig-body"].write_text(body + "\n", encoding="utf-8", newline="")
    f["issue-body"].write_text(new_body, encoding="utf-8", newline="")
    f["done-body"].write_text(new_body + "\n", encoding="utf-8", newline="")
    f["comment"].write_text(
        f"作業リスト {arguments.item} は PR #{pr['number']} で {pr['baseRefName']} へ merge した（{merged}）。\n",
        encoding="utf-8")
    plan = {"repo": REPO, "kind": "pr", "number": pr["number"],
            "source": f"https://github.com/{REPO}/pull/{pr['number']}",
            "expected": {"Target date": "@closed"}}
    f["plan"].write_text(json.dumps(plan, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"PR #{pr['number']} は merge 済み（{merged}）。中身を確かめて、次を1回で走らせる：\n")
    print(cleanup_commands(pr, arguments.issue, out, top))
    return 0


if __name__ == "__main__":
    sys.exit(main())
