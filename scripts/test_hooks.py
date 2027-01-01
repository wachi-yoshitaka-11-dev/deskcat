#!/usr/bin/env python3
"""`hooks/`配下の回帰test。

hookを子processとして起動し、stdinへhookの入力JSONを渡して、**拒否したか通したか**と
診断文を検査する。基点の検査はfixture repositoryを作って実際に`git fetch`させる。

**主に見るのは、素通りしないことである。**guardが黙って通るようになると、
止めているはずの失敗（boardへのitem追加漏れ、mergeのmessageの指定漏れ、古い基点）が
また起きる。**そしてhookは失敗しても静かなため、壊れたことに気付けない。**
"""

import atexit
import contextlib
import fnmatch
import io
import itertools
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
import warnings
from pathlib import Path
from unittest import mock

SCRIPTS_ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPTS_ROOT / "lib"))

import publish_guards as guards  # noqa: E402

sys.path.insert(0, str(SCRIPTS_ROOT))


sys.path.insert(0, str(SCRIPTS_ROOT / "hooks"))

import command_line  # noqa: E402

GH_GUARD = str(SCRIPTS_ROOT / "hooks" / "gh_metadata_guard.py")
BASE_GUARD = str(SCRIPTS_ROOT / "hooks" / "branch_base_guard.py")
CODERABBIT_GATE = str(SCRIPTS_ROOT / "hooks" / "coderabbit_gate.py")
PUBLICATION_GUARD = str(SCRIPTS_ROOT / "hooks" / "publication_guard_hook.py")
REPO_ROOT_FOR_TEMPLATES = SCRIPTS_ROOT.parent
# `gh pr merge` を縛る head（hook は `--match-head-commit` を必須にする）。
# gh の shim は、fixture が head を指定しなければ、この値を head として答える。
PIN = "--match-head-commit " + subprocess.run(
    ["git", "-C", str(REPO_ROOT_FOR_TEMPLATES), "rev-parse", "HEAD"],
    capture_output=True, text=True, check=True,
).stdout.strip()
ISSUE_TEMPLATE_DIR = REPO_ROOT_FOR_TEMPLATES / ".github" / "ISSUE_TEMPLATE"
PR_TEMPLATE_PATH = REPO_ROOT_FOR_TEMPLATES / ".github" / "pull_request_template.md"

sys.path.insert(0, str(SCRIPTS_ROOT / "hooks"))

import gh_metadata_guard as guard  # noqa: E402
import coderabbit_gate  # noqa: E402
import git_hook_bypass_guard  # noqa: E402
import publication_guard_hook  # noqa: E402
import top_checkout_guard  # noqa: E402
import worktree_guard  # noqa: E402



# fixtureのcommitに使うidentity。実行者の設定に依存させない。
GIT_IDENTITY = (
    "-c", "user.name=test",
    "-c", "user.email=test@example.invalid",
    "-c", "commit.gpgsign=false",
)


def _template_sections(path):
    """正本templateから`## `見出しの並びを読む。hook側の抽出方法を複製しない。

    見出し名はhookの実装（`_section_headings`）と同じ正規表現で取る。
    testがhookのロジックと違う方法で見出しを数えると、hookが見ていないずれを
    testが見落とす。
    """
    text = Path(path).read_text(encoding="utf-8")
    return [heading.strip() for heading in re.findall(r"(?m)^## (.+)$", text)]


def _body_with_sections(headings):
    """指定した見出しだけを持つ本文を作る。中身は何でもよい。"""
    return "\n".join(f"## {heading}\nx\n" for heading in headings)


def _git(root, *arguments):
    result = subprocess.run(
        ["git", "-C", root, *GIT_IDENTITY, *arguments],
        capture_output=True, text=True, encoding="utf-8", errors="replace",
    )
    if result.returncode != 0:
        raise RuntimeError(
            f"git {' '.join(arguments)} failed: {result.stdout}{result.stderr}"
        )
    return result.stdout

# `gh`を差し替えるshim。`gh pr merge`の前にhookが呼ぶ`gh pr view`／`gh api`へ、
# 環境変数`DESKCAT_TEST_GH`のJSONから答える。**hookの解除手段ではなく、testの入力である。**
# 未設定なら対象fileを含まない1件のPull Requestとして答える。
GH_SHIM = f"""#!{sys.executable}
import json, os, sys, time
fixture = json.loads(os.environ.get("DESKCAT_TEST_GH") or "{{}}")
if fixture.get("log"):
    with open(fixture["log"], "a", encoding="utf-8") as log:
        log.write(json.dumps(sys.argv[1:]) + "\\n")
time.sleep(fixture.get("sleep", 0))
if fixture.get("cold_marker") and not os.path.exists(fixture["cold_marker"]):
    # 最初の1回だけ遅い（しばらく照会しない後の最初のgh）。
    open(fixture["cold_marker"], "w").close()
    time.sleep(fixture.get("cold_sleep", 0))
if fixture.get("fail"):
    sys.stderr.write("gh: boom")
    sys.exit(1)
args = sys.argv[1:]
here = "{PIN.split()[1]}"
repo = fixture.get("repo", "o/r")
if args[:2] == ["pr", "view"]:
    # base と head を指定しない fixture では、どちらも PIN の値にする。
    # merge-base と head が同じなので、レビューの記録の検査は
    # 範囲を要さずに通る。ただし本文の範囲の欄は、つなぐものが無くても要るので、
    # 本文を指定しない fixture では、空の範囲の欄だけを持つ本文にする。
    # 記録の検査そのものは ReviewCoverageMergeTests が見る。
    print(json.dumps({{"number": 7, "url": f"https://{{fixture.get('host', 'github.com')}}/{{repo}}/pull/7",
                      "baseRefOid": fixture.get("base", here),
                      "headRefOid": fixture.get("head", here),
                      "baseRefName": fixture.get("base_name"),
                      "body": fixture.get("body", "## 自己レビュー\\n<!-- review-ranges -->\\n"
                                                  "<!-- /review-ranges -->\\n")}}))
elif args[:2] == ["issue", "view"]:
    print(json.dumps(fixture["issue"]))
elif args[:2] == ["api", "graphql"]:
    print(json.dumps({{"data": {{"node": fixture["item"]}}}}))
elif args[0] == "api":
    path = [a for a in args[1:] if a.startswith("repos/")][0].replace(f"repos/{{repo}}/", "repos/o/r/", 1)
    if path.startswith("repos/o/r/pulls/7/files"):
        # 前の名前は、照会が求めたときだけ返す。
        before = fixture.get("before", []) if "previous_filename" in args[-1] else []
        print("\\n".join(fixture.get("files", ["README.md"]) + before))
    elif path.startswith("repos/o/r/issues/7/comments"):
        # 指定が無ければ、head の SHA を書いた承認のコメントが1件ある扱いにする。
        default = ["承認 " + fixture.get("head", here)]
        print(json.dumps([[{{"user": {{"type": kind}}, "author_association": "OWNER", "body": body}}
                           for kind, bodies in (("User", fixture.get("comments", default)),
                                                ("Bot", fixture.get("bot_comments", [])))
                           for body in bodies]]))
    elif path.startswith(("repos/o/r/issues/comments?since=", "repos/o/r/pulls/comments?since=",
                          "repos/o/r/pulls/7/reviews", "repos/o/r/pulls/7/comments")):
        kind = path.split("?")[0].removeprefix("repos/o/r/")
        print(json.dumps(fixture.get("pages", {{}}).get(kind, [fixture.get("other_comments", {{}}).get(kind, [])])))
    elif path.startswith("repos/o/r/pulls/7/commits"):
        print("\\n".join(fixture.get("commits", {{}}).keys()))
    elif "/check-runs" in path:
        time.sleep(fixture.get("sleep_commits", 0))
        sha = path.split("/commits/")[1].split("/")[0]
        # GitHub と同じく、`filter=all`が無ければ最新の1件だけを返す。fixture は新しい順に並べる。
        runs = fixture["commits"][sha].get("check_runs", [])
        print(json.dumps({{"check_runs": runs if "filter=all" in path else runs[:1]}}))
    elif "/statuses" in path:
        time.sleep(fixture.get("sleep_commits", 0))
        sha = path.split("/commits/")[1].split("/")[0]
        print(json.dumps(fixture["commits"][sha].get("statuses", [])))
    else:
        sys.exit(2)
else:
    sys.exit(2)
"""
_GH_SHIM_DIR = tempfile.mkdtemp(prefix="deskcat-gh-shim-")
atexit.register(shutil.rmtree, _GH_SHIM_DIR, ignore_errors=True)
Path(_GH_SHIM_DIR, "gh").write_text(GH_SHIM, encoding="utf-8")
Path(_GH_SHIM_DIR, "gh").chmod(0o755)


def _invoke(script, command, cwd=None, environment=None):
    """hookへcommandを渡し`(exit code, 解釈した出力)`を返す。

    出力が空のときは`None`を返す。**空は「通した」を意味する。**
    """
    payload = json.dumps({"tool_name": "Bash", "tool_input": {"command": command}})
    env = dict(os.environ)
    # 呼び出し側の環境に無効化用の変数が残っていても、testの前提を壊さない。
    env.pop("DESKCAT_SKIP_GH_GUARD", None)
    env.pop("DESKCAT_SKIP_BASE_GUARD", None)
    env.pop("DESKCAT_SKIP_WORKTREE_GUARD", None)
    env.pop("DESKCAT_TEST_GH", None)
    if script in (GH_GUARD, CODERABBIT_GATE):
        env["PATH"] = f"{_GH_SHIM_DIR}{os.pathsep}{env['PATH']}"
    if script == GH_GUARD and cwd is None:
        # `gh pr merge` の検査は、手元の git で base と head を照らす。
        # CI は test を repository の外（`runner.temp`）で走らせるので、repository の中で走らせる。
        cwd = str(REPO_ROOT_FOR_TEMPLATES)
    if environment:
        env.update(environment)
    result = subprocess.run(
        [sys.executable, script],
        input=payload, capture_output=True, text=True,
        encoding="utf-8", errors="replace", cwd=cwd, timeout=120, env=env,
    )
    text = result.stdout.strip()
    return result.returncode, (json.loads(text) if text else None)


def _reason(output):
    return output["hookSpecificOutput"]["permissionDecisionReason"]


class GhMetadataGuardTests(unittest.TestCase):
    """`gh`の必須metadataを見るhookのtest。"""

    def assertDenied(self, command, *, contains=None):
        code, output = _invoke(GH_GUARD, command)
        self.assertEqual(code, 0, command)
        self.assertIsNotNone(output, f"通してしまった: {command}")
        self.assertEqual(
            output["hookSpecificOutput"]["permissionDecision"], "deny", command
        )
        if contains:
            self.assertIn(contains, _reason(output))

    def assertAllowed(self, command):
        code, output = _invoke(GH_GUARD, command)
        self.assertEqual(code, 0, command)
        self.assertIsNone(output, f"止めてしまった: {command}")

    def assertMergeAsked(self, command):
        """拒否せず、merge の確認の画面だけを出す（`MergePromptTests`）。"""
        code, output = _invoke(GH_GUARD, command)
        self.assertEqual(code, 0, command)
        self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "ask", command)
        self.assertIn("Pull Request を merge する", _reason(output))

    def test_global_options_do_not_hide_the_subcommand(self):
        """**subcommandより前のglobal optionで検査が抜けない**。

        `args[:2]`で位置から読むと、`gh --repo o/r pr create`と
        `gh -R o/r pr merge`が**denyを素通りする。**`--project`の要求も
        mergeのmessageの要求も、**global optionを1語足すだけで抜ける。**
        """
        for command in (
            "gh --repo owner/repo pr create --title x --body y",
            "gh -R owner/repo pr create --title x --body y",
            "gh --repo owner/repo issue create --title x --body y",
        ):
            with self.subTest(command=command):
                self.assertDenied(command)

    def test_misplaced_repo_option_does_not_hide_the_subcommand(self):
        """**`-R` を値を続けて書くか、group と subcommand の間に置いても、検査が抜けない**。

        `args[:2]` では `gh -Ro/r pr merge` と `gh pr -R o/r merge` を見分けられず、
        create と merge の検査がすべて掛からない。gh の読み方に頼らず、止める側に倒す。
        """
        for command in (
            "gh -Ro/r pr merge 7",
            "gh pr -R o/r merge 7",
            "gh pr --repo o/r merge 7",
            "gh -Ro/r pr create --title t --body b",
            "gh pr -R o/r create --title t --body b",
            "gh -Ro/r issue create --title t",
            "gh issue -R o/r create --title t",
        ):
            with self.subTest(command=command):
                self.assertDenied(command, contains="読めない option")

    def test_create_aliases_are_checked_as_create(self):
        """**gh の別名 `new` でも create の検査が掛かる**。"""
        for command in (
            "gh pr new --title t --body b",
            "gh issue new --title t",
            "gh -R o/r pr new --title t --body b",
        ):
            with self.subTest(command=command):
                self.assertDenied(command, contains="--project")
        for command in ("gh pr -R o/r new --title t --body b", "gh -Ro/r issue new --title t"):
            with self.subTest(command=command):
                self.assertDenied(command, contains="読めない option")

    def test_misplaced_repo_option_is_denied_even_when_the_words_are_values(self):
        """後ろの2語は値の位置でも数える。読むだけの command も止まる（わざと広く止める）。"""
        for command in (
            "gh pr -R o/r list --search merge",
            "gh -Ro/r issue list --label close",
            "gh -h pr merge",
            "gh pr --help merge",
        ):
            with self.subTest(command=command):
                self.assertDenied(command, contains="読めない option")

    def test_misplaced_repo_option_on_other_subcommands_is_allowed(self):
        """検査する組が後ろに無ければ、止めない（`gh pr list` などの読むだけの command）。"""
        for command in (
            "gh -Ro/r pr list",
            "gh pr -R o/r list",
            "gh pr -R o/r view 7",
            "gh issue view 5 --comment create",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_global_options_do_not_hide_the_merge_subcommand(self):
        """merge側も同じである。"""
        self.assertDenied(
            'gh -R owner/repo pr merge 1 --squash --body "y"',
            contains="`--subject`が無い",
        )

    def test_create_without_project_is_denied(self):
        """`--project`が無いIssue／Pull Request作成を止める。"""
        for command in (
            "gh pr create --title t --body b",
            "gh issue create --title t",
        ):
            with self.subTest(command=command):
                self.assertDenied(command, contains="--project")

    def test_calls_on_a_later_line_are_denied(self):
        """複数行commandの2行目以降の`gh`を見る。"""
        for command in (
            "cat x\ngh pr merge 1 --squash",
            "git status\ngh pr create --title t --body b",
            "cd /tmp\n\n  gh issue create --title t",
        ):
            with self.subTest(command=command):
                self.assertDenied(command)

    def test_calls_written_in_a_heredoc_body_are_allowed(self):
        """heredocのbodyの`gh`呼び出しでは止めない。**bashは実行しない。**

        本文へ`gh pr merge`と書く操作は、このリポジトリでは日常である。
        """
        self.assertAllowed("cat > body.md <<'EOF'\ngh pr merge 1 --squash\nEOF\n")

    def test_create_with_project_is_allowed(self):
        """`--project value`と`--project=value`のどちらも通す。

        `gh pr create`側の`--base`は、この検査の前提を満たすために足しているだけである。
        **見ている対象は`--project`のままである。**
        """
        for command in (
            "gh pr create --title t --project deskcat --base develop",
            "gh pr create --title t --project=deskcat --base develop",
            "gh issue create --title t --project deskcat",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_short_project_option_is_accepted(self):
        """`--project`の短縮形`-p`を拾う。

        `gh issue create`と`gh pr create`はどちらも`-p, --project`を持つ。
        **長い形だけを見ると`-p deskcat`を誤って拒否する。**誤検知は、hookそのものを
        無効化される側の失敗である。
        """
        for command in (
            "gh pr create --title t -p deskcat --base develop",
            "gh issue create --title t -p deskcat",
            "gh pr create --title t -pdeskcat --base develop",
            "gh pr create --title t -p=deskcat --base develop",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_long_options_are_not_matched_by_the_short_form(self):
        """`-p`の連結判定を、`--p`で始まる長い option へ当てない。"""
        for command in (
            "gh pr create --title t --paginate",
            "gh pr create --title t --draft",
        ):
            with self.subTest(command=command):
                self.assertDenied(command)

    def test_pr_create_without_base_is_denied(self):
        """`--base`が無いPull Request作成を止める。

        **`gh`は省略時にrepositoryのdefault branchを使い、このrepositoryのdefaultは
        `main`である。**baseの書き忘れをここで止める。
        """
        for command in (
            "gh pr create --title t --project deskcat",
            "gh pr create --title t -p deskcat --draft",
        ):
            with self.subTest(command=command):
                self.assertDenied(command, contains="--base")

    def test_pr_create_with_base_is_allowed(self):
        """`--base value`／`--base=value`／短縮形`-B`のいずれも通す。

        **短縮形は大文字の`-B`である**（`gh help pr create`で確認した）。
        """
        for command in (
            "gh pr create --title t -p deskcat --base develop",
            "gh pr create --title t -p deskcat --base=develop",
            "gh pr create --title t -p deskcat -B develop",
            "gh pr create --title t -p deskcat -Bdevelop",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_issue_create_does_not_require_base(self):
        """`gh issue create`へ`--base`を要求しない。

        **`gh issue create`の option 一覧に`--base`は存在しない**
        （`gh help issue create`で確認した。出現0件）。要求すると、満たしようのない
        条件で起票が止まる。
        """
        self.assertAllowed("gh issue create --title t --project deskcat")

    def test_base_short_form_is_case_sensitive(self):
        """`-b`（`--body`）を`-B`（`--base`）と読まない。

        `gh pr create`は両方を持ち、意味が違う。**大小を区別しないと、本文を渡した
        だけのcommandがbase指定として通る。**
        """
        for command in (
            "gh pr create --title t -p deskcat -b 本文",
            "gh pr create --title t -p deskcat --body 本文",
        ):
            with self.subTest(command=command):
                self.assertDenied(command, contains="--base")

    def test_base_value_is_not_judged(self):
        """**`--base`の値の正しさを見ない。**存在するかだけを見る。

        `develop`と書くべきか`main`と書くべきかは、そのPull Requestの目的で決まり、
        字句からは読めない。昇格Pull Requestのbaseは`main`が正しい。
        """
        for command in (
            "gh pr create --title t -p deskcat --base main",
            "gh pr create --title t -p deskcat --base 実在しないbranch",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_help_requires_no_metadata(self):
        """helpの表示だけを求める呼び出しへ、`--project`も`--base`も要求しない。

        **何も作らない呼び出しである。**boardへのitem追加漏れは起きようがない。
        **ここを拒否すると、hookが要求しているoption名を`--help`で調べる手段そのものが
        塞がる。規則を守るために要る情報を、規則が隠すことになる。**
        """
        for command in (
            "gh pr create --help",
            "gh issue create --help",
            "gh pr create -h",
            "gh issue create -h",
            "gh pr create -p deskcat --help",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_help_needs_no_merge_message(self):
        """`gh pr merge --help`へsquash messageを要求しない。

        **helpの表示はmergeしない。**この検査でとりわけ効く。`--subject`と
        `--body-file`の明示をCONTRIBUTINGが要求しているので、**拒否すると、そのoption名を
        `--help`で確認できない。**
        """
        for command in (
            "gh pr merge --help",
            "gh pr merge -h",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_help_as_an_option_value_does_not_skip_the_merge_message_check(self):
        """値を取る option の直後の `--help`／`-h` は値であり、help と見なさない。

        `_is_help` が完全一致だけを見ると、`--body --help` で `_check_merge` が
        検査の前に return し、`--subject` が無くても通ってしまう。
        """
        for command, reason in (
            (f"gh pr merge 1 {PIN} --squash --body --help", "`--subject`が無い"),
            (f"gh pr merge 1 {PIN} --squash -b -h", "`--subject`が無い"),
            (f"gh pr merge 1 {PIN} --squash --body-file --help", "messageを確認できない"),
        ):
            with self.subTest(command=command):
                self.assertDenied(command, contains=reason)

    def test_help_as_an_option_value_does_not_skip_the_create_checks(self):
        """値を取る option の直後の `--help`／`-h` で、作成の検査（1・2・4）が抜けない。"""
        for command in (
            "gh issue create --title --help",
            "gh pr create --title -h",
            "gh issue create -t --help",
        ):
            with self.subTest(command=command):
                self.assertDenied(command, contains="--project")

    def test_help_is_matched_only_as_a_whole_word(self):
        """`-h`の連結判定をしない。`-help`や`-hello`をhelpと読まない。

        `_has_option`の連結判定を当てると、`-h`で始まる語がすべてhelpになる。
        **boolean flagに連結形は無い。**
        """
        for command in (
            "gh pr create --title t -hello",
            "gh issue create --title t -help",
        ):
            with self.subTest(command=command):
                self.assertDenied(command, contains="--project")
        self.assertDenied("gh pr merge 1 --squash -hello", contains="本文")

    def test_compound_command_is_inspected(self):
        """`cd x && gh pr create`を見落とさない。

        `if`条件で`Bash(gh *)`へ絞ると、この形が素通りする。絞らない理由である。
        """
        self.assertDenied("cd /tmp && gh pr create --title t")

    def test_absolute_path_invocation_is_inspected(self):
        """`/usr/local/bin/gh`のような絶対pathでの呼び出しも見る。"""
        self.assertDenied("/usr/local/bin/gh pr create --title t")

    def test_option_after_separator_is_not_credited(self):
        """区切りより後ろの語を、直前の`gh`の引数として数えない。"""
        self.assertAllowed("gh pr view 1 && echo --project")

    def test_merge_without_message_is_denied(self):
        """messageを渡さないmergeを止める。GitHubが合成したmessageでは経緯が残らない。"""
        self.assertDenied("gh pr merge 1 --squash", contains="afc86cf")

    def test_merge_with_unreadable_message_is_denied(self):
        """本文を読めない経路を「入っている」と扱わない。"""
        self.assertDenied("gh pr merge 1 --squash -F -", contains="stdin")
        self.assertDenied(
            "gh pr merge 1 --squash --body-file /nonexistent/body.txt",
            contains="読み出しに失敗",
        )

    def test_merge_message_without_trailers_is_allowed(self):
        """messageの中身は見ない。trailerが無くても、`--subject`と本文があれば`deny`しない。"""
        self.assertMergeAsked(f'gh pr merge 1 {PIN} --squash --subject s --body "本文だけ"')
        self.assertMergeAsked(f'gh pr merge 1 {PIN} --subject s --body "本文だけ"')
        self.assertMergeAsked(f'gh pr merge 1 {PIN} --rebase --subject s --body "本文だけ"')

    def test_merge_strategy_allows_main_promotion(self):
        """`--merge`（`main`昇格）も、`--subject`と本文があれば`deny`しない。"""
        self.assertMergeAsked(
            f'gh pr merge 383 {PIN} --merge --subject "s" --body "develop を main へ昇格する"'
        )
        self.assertMergeAsked(f'gh pr merge 383 {PIN} -m --subject s --body "本文"')

    def test_merge_strategy_still_requires_a_message(self):
        """**`--merge`でも、messageの指定そのものは省略できない。**

        省略するとGitHubが既定messageを合成する。
        """
        self.assertDenied(
            f"gh pr merge 383 {PIN} --merge", contains="messageを確認できない"
        )
        self.assertDenied(
            f"gh pr merge 383 {PIN} -m --subject s", contains="messageを確認できない"
        )

    def test_merge_strategy_requires_subject_not_just_body(self):
        """**`--merge`は`--body`だけでは足りない。`--subject`も要る。**

        `--body`／`--body-file`の有無だけを見ると、
        `gh pr merge N --merge --body "本文"`（`--subject`無し）が
        素通りする。`CONTRIBUTING.md`の
        `Merge方式`は`--subject`と`--body-file`の両方を明示すると定めている。

        **本文自体は読める形にする。**bodyが特定できない場合のdeny理由にも
        たまたま`--subject`という文字列が含まれるため、それだけでは
        「`--subject`欠如を専用に検出しているか」を確かめたことにならない。
        """
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.txt"
            body.write_text("develop を main へ昇格する", encoding="utf-8")
            self.assertDenied(
                f"gh pr merge 383 {PIN} --merge --body-file {body}",
                contains="`--subject`が無い",
            )
            self.assertDenied(
                f"gh pr merge 383 {PIN} -m --body-file {body}",
                contains="`--subject`が無い",
            )
            self.assertMergeAsked(
                f'gh pr merge 383 {PIN} --merge --subject "s" --body-file {body}'
            )
            self.assertMergeAsked(f"gh pr merge 383 {PIN} -m -t s -F {body}")

    def test_squash_strategy_requires_subject_too(self):
        """**`--squash`も`--subject`が無ければ拒否する。**

        strategyを問わず`--subject`を見る。
        """
        self.assertDenied(
            f'gh pr merge 1 {PIN} --squash --body '
            '"x\n\n本文"',
            contains="`--subject`が無い",
        )
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.txt"
            body.write_text(
                "x\n\n本文",
                encoding="utf-8",
            )
            # 短縮形（`-s`／`-t`）でも同じ判定になることを確かめる。
            self.assertDenied(
                f"gh pr merge 1 {PIN} -s --body-file {body}",
                contains="`--subject`が無い",
            )
            self.assertMergeAsked(f"gh pr merge 1 {PIN} -s -t s --body-file {body}")

    def test_subject_short_form_with_attached_value_is_denied(self):
        """**`-ts`（`-t`＋値の結合形）は、merge では止める**（判断：TL）。

        まとめた短い option は、gh の読み方次第で後ろの `--match-head-commit` を値として食い、
        hook の読みとずれうる。`-ts` は食わないはずだが、gh の読み方を当てにせず、わざと広く止める
        （`_pinned_head`。`--subject` の有無を見る `_check_merge` の後に走る）。
        `_check_merge` は `--subject` の有無を `_has_option` で見る。

        `gh`の`-t`はpflagの短縮string flagであり、`-ts`は`-t s`と同じ意味に
        なる。`_option_value`はこの結合形を読まないので、`-ts`を指定していても
        `--subject`が無いと誤判定する。**値は使わず有無だけを見るため、`_option_value`ではなく
        `_has_option`で判定する。**
        """
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.txt"
            body.write_text(
                "x\n\n本文",
                encoding="utf-8",
            )
            for mode in ("--squash", "--merge"):
                self.assertDenied(
                    f"gh pr merge 1 {PIN} {mode} -ts --body-file {body}",
                    contains="まとめて書いた短い option",
                )

    def test_unrelated_commands_are_allowed(self):
        """`gh`以外と、`gh`の他のsubcommandは通す。"""
        for command in ("git status", "ls -la", "gh pr view 1 --json state"):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_skip_environment_disables_the_guard(self):
        """逃げ道が効く。**効かない逃げ道は、hookごと無効化される。**"""
        code, output = _invoke(
            GH_GUARD, "gh pr create --title t",
            environment={"DESKCAT_SKIP_GH_GUARD": "1"},
        )
        self.assertEqual(code, 0)
        self.assertIsNone(output)

    def test_skip_environment_disables_the_body_section_check(self):
        """節検査も`DESKCAT_SKIP_GH_GUARD`で無効化される。

        通常なら節が欠けてdenyされる本文で確認する。
        """
        code, output = _invoke(
            GH_GUARD,
            'gh issue create --title t --project deskcat '
            '--label type:maintenance --body "## 背景\nx\n"',
            environment={"DESKCAT_SKIP_GH_GUARD": "1"},
        )
        self.assertEqual(code, 0)
        self.assertIsNone(output)

    def test_unreadable_input_blocks_and_broken_command_does_not(self):
        """読めない入力は exit 2 で止める。"""
        result = subprocess.run(
            [sys.executable, GH_GUARD], input="{ではないJSON",
            capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=60,
        )
        self.assertEqual(result.returncode, 2)
        self.assertIn("gh_metadata_guard", result.stderr)
        # 既定の文字コードが cp932 でも、UTF-8 の日本語の command を読んで検査する。
        payload = json.dumps({"tool_name": "Bash", "tool_input": {
            "command": 'gh pr merge 7 --squash --subject "日本語の件名 ✓"'}}, ensure_ascii=False)
        env = {k: v for k, v in os.environ.items() if not k.startswith("DESKCAT_")}
        env.update({"PYTHONIOENCODING": "cp932", "PYTHONUTF8": "0",
                    "PATH": f"{_GH_SHIM_DIR}{os.pathsep}{env['PATH']}"})
        result = subprocess.run(
            [sys.executable, GH_GUARD], input=payload.encode("utf-8"), capture_output=True,
            timeout=120, env=env, cwd=str(REPO_ROOT_FOR_TEMPLATES),
        )
        # 本文が無い merge なので、入力を読めていれば deny になる。
        self.assertEqual(result.returncode, 0)
        decision = json.loads(result.stdout.decode("utf-8"))
        self.assertEqual(decision["hookSpecificOutput"]["permissionDecision"], "deny")
        # gh の字があって shlex が読めない段は、止めて書き直させる。
        code, output = _invoke(GH_GUARD, 'gh pr create --title "閉じていない')
        self.assertEqual(code, 0)
        self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")

    # --- `gh api`の書き込みかもしれない呼び出しは ask にする ---

    def _decision(self, command, environment=None, script=GH_GUARD):
        code, output = _invoke(script, command, environment=environment)
        self.assertEqual(code, 0, command)
        return None if output is None else output["hookSpecificOutput"]["permissionDecision"]

    def test_api_write_asks(self):
        """**REST の書き込みと、GraphQL の mutation か本文を読めない形を ask にする。**"""
        for command in (
            "gh api -X PUT repos/o/r/pulls/7/merge",
            "gh api --method=PATCH repos/o/r/issues/7",
            "gh api repos/o/r/issues/7/comments -f body=x",
            "gh api repos/o/r/issues -F title=x",
            "gh api repos/o/r/issues --raw-field body=x",
            "gh api repos/o/r/issues --field=title=x",
            "gh api repos/o/r/issues --input body.json",
            "gh api -X GET repos/o/r/issues --input=-",
            # 宛先は見分けない。`mutation`の字と`@`の値は、method の判定より前に見る。
            "gh api repos/o/r/issues -f title=x -q graphql",
            "gh api -f query='query { x }' graphql",
            "gh api -X GET graphql -f query='mutation { x }'",
            "gh api -X GET /graphql -F query=@q.graphql",
            "gh api -X GET repos/o/r/issues -F body=@-",
            # `api`の直後の`graphql`でも、`mutation`の字か`@`の値があれば ask。
            "gh api graphql -f query='mutation { x }'",
            "gh api graphql -F query=@q.graphql",
            # `api`の直後でない`graphql`の読む query は、通す側に当たらず、field があるので ask。
            "gh api /graphql -f query='query { viewer { login } }'",
            "gh api graphql -f query='mutation { x }'",
            "gh api graphql -f query='query { x }' -f m='mutation { y }'",
            "gh api graphql -F query=@q.graphql",
            "gh api graphql -F query=@-",
            "gh api graphql --input q.json",
            # 読む query に`mutation`の字があっても ask になる（止める側）。
            "gh api graphql -f query='query { x(mutation: 1) }'",
        ):
            with self.subTest(command=command):
                self.assertEqual(self._decision(command), "ask")
                self.assertEqual(
                    self._decision(command, environment={"DESKCAT_SKIP_GH_GUARD": "1"}), "ask")

    def test_api_unreadable_calls_are_sent_back(self):
        """**読み切れない引数か、`gh api`1つだけでない command は、画面を出さずに書き直させる**。"""
        for command in (
            "gh api repos/o/r/issues/7 $M",
            "gh api repos/o/r/issues/7 -X \"$M\"",
            "gh api repos/o/r/issues/7 `echo -XPATCH`",
            "gh api -XPATCH repos/o/r/issues/7",
            "gh api -iXGET repos/o/r/issues -f title=x",
            # 値を取る option の値の位置の method は、method として信じない。
            "gh api repos/o/r/issues -t -XGET -f title=x",
            "gh api repos/o/r/issues -t -X GET -f title=x",
            "gh api repos/o/r/issues --jq --method=GET -f title=x",
            "gh api graphql -f query=\"mut\\\nation { x }\"",
            "gh api repos/o/r/issues -X GET \"--met\\\nhod=POST\"",
            "gh api graphql -f query='query($n: Int!) { x(n: $n) }' -F n=1",
            "gh api -X GET -X POST repos/o/r/issues",
            "gh -R o/r api -F a=b repos/o/r/issues",
            "gh api --method=GET graphql?x=1 -f query='mutation { x }'",
            # `api`が読めない option の陰にある。
            "gh --method POST api repos/o/r/issues",
            "gh -Ro/r api repos/o/r/issues",
            # 読むだけでも書き込みでも、後ろの別の command や redirect の語を取り違える。
            "gh api graphql -f query='query { x }'; date -u; echo x",
            "gh api rate_limit --jq .rate; ps -eo args | grep x",
            "gh api repos/o/r/issues/7 --jq '\"\\(.id)\"' > /tmp/x.txt; grep -nE x /tmp/x.txt",
            "gh api repos/o/r/issues/7 --jq .id 2>/dev/null; gh api graphql -f query='query { x }' 2>/dev/null",
            "gh api -X DELETE repos/o/r/issues/comments/7; date",
            # 引用の外の字と、値の中の字で読めない。
            "gh api -X POST repos/o/r/issues/7/labels -f labels[]=bug",
            "gh api -X DELETE repos/o/r/x?y=1",
            "gh api -X PATCH repos/o/r/issues/7 -f title='cost $5'",
            f"gh api graphql -f query={json.dumps(self.RESOLVE)}",
            "gh api -X PATCH repos/o/r/issues/7 \\\n -f title=x",
            "cat > /tmp/x.md <<'EOF'\nx\nEOF\ngh api -X 2>&1 | head -2",
        ):
            with self.subTest(command=command):
                code, output = _invoke(GH_GUARD, command)
                self.assertEqual(code, 0)
                self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
                self.assertEqual(_reason(output), guard.API_SPLIT_REASON)
                self.assertEqual(self._decision(command, environment={"DESKCAT_SKIP_GH_GUARD": "1"}), "ask")
        # 分けて打ち直せば、読むだけの物は通り、書き込みは確認の画面に出る。書き直しようの無い形も、画面のまま。
        for command, expected in (
            ("gh api graphql -f query='query { x }'", None),
            ("gh api rate_limit --jq .rate", None),
            ("gh api repos/o/r/issues/7 --jq '\"\\(.id)\"'", None),
            ("gh api -X DELETE repos/o/r/issues/comments/7", "ask"),
            ("gh api graphql -f query='mutation { minimizeComment(input: {}) { x } }'", "ask"),
            ("gh api -X PUT repos/o/r/pulls/7/merge", "ask"),
            ("gh api -X PATCH repos/o/r/issues/7 -H 'X: y' -f title=x", "ask"),
            ("gh api -X GET search/issues -f q=mutation", "ask"),
            # 文のとおりに書き直した形。
            ("gh api graphql -f query='query { x(n: 1) }'", None),
            ("gh api 'repos/o/r/issues?per_page=100' --jq '.[].id'", None),
            (f"{self.REPO_API}/issues/comments/12 -X PATCH -F body=@/tmp/b.md", None),
            ("gh api -X PATCH repos/o/r/issues/7 -f title=x", "ask"),
            ("gh api -X POST repos/o/r/issues/7/labels -f 'labels[]=bug'", "ask"),
            ("gh api -X DELETE 'repos/o/r/x?y=1'", "ask"),
            ("gh api -X PATCH repos/o/r/issues/7 -f state=closed -F title=@/tmp/t.md", "ask"),
            (f"gh api graphql -f query='{self.RESOLVE}'", None),
        ):
            with self.subTest(command=command):
                self.assertEqual(self._decision(command), expected)

    def test_api_write_reason_says_what_is_written(self):
        """**書き込みと分かる形は何に何を書き込むかを言い切り、ほかは読み解けなかったと書く**。"""
        for command, words in (
            ("gh api repos/o/r/issues/7 -X PATCH -f title=secretvalue -F body=@/tmp/b.md",
             ("`repos/o/r/issues/7`に、`PATCH`で書き込む", "送る物：`title`、`body`）")),
            ("gh api -X DELETE repos/o/r/issues/comments/7", ("に、`DELETE`で書き込む（送る物：なし）",)),
            ("gh api repos/o/r/issues -f title=x", ("`repos/o/r/issues`に、`POST`で書き込む",)),
            ("gh api repos/o/r/issues --input b.json", ("`POST`で書き込む（送る物：`--input`の中身）",)),
            ("gh api graphql -f query='mutation { closeIssue(input: {}) { x } }'",
             ("GraphQL の mutation で GitHub に書き込む（最初の操作は`closeIssue`。",)),
            ("gh api -X POST 'repos/o/r/dispatches?a=secretvalue'",
             ("`repos/o/r/dispatches`に、`POST`で書き込む（送る物：宛先の`?`の後ろ）",)),
        ):
            with self.subTest(command=command):
                reason = _reason(_invoke(GH_GUARD, command)[1])
                for word in words:
                    self.assertIn(word, reason)
                self.assertNotIn("読み解けなかったので止めた", reason)
                self.assertNotIn("secretvalue", reason)
        for command in (
            "gh api graphql -F query=@q.graphql",
            "gh api graphql -f query='query { x(mutation: 1) }'",
            "gh api /graphql -f query='query { x }'",
            "gh api -XPATCH repos/o/r/issues/7",
            "gh api repos/o/r/issues -t -X GET -f title=x",
            "gh api -X GET repos/o/r/issues -F body=@-",
            "gh api repos/o/r/issues/7 -X \"$M\"",
            "gh --method POST api repos/o/r/issues",
            # ほかの command があれば、別の option や2つ目の書き込みを取り違えるので言い切らない。
            "gh api repos/o/r/issues/7 -X PATCH -f title=x; gh api -X DELETE repos/o/r/git/refs/heads/y",
            "gh api repos/o/r/issues/7 --jq .body > \"$F\"; git commit -F \"$F\"",
            "gh api repos/o/r/pulls/7 -q .a& gh api repos/o/r/x -X DELETE",
            "gh api repos/o/r/issues/$N -X PATCH -f title=x",
            "gh api repos/o/r/issues/7 -X PATCH -f secretvalue",
            "gh api repos/o/r/issues/7 -X PATCH -f title=x --hostname example.com",
            "gh api graphql -f query='mutation #{ addStar\n{ deleteRef(input: {}) { x } }'",
            "gh api graphql -f query='mutation A { addStar } mutation B { deleteRef }' -f operationName=B",
            "gh api graphql -f query='mutation { addStar }' -f query='{ x }'",
            "gh api graphql -f query='mutation { addStar(input: {}) { x } }' --input /tmp/x.json",
            "gh api graphql -f query='mutation { addStar,:deleteRef(input: {}) { x } }'",
            "gh api graphql -f query='mutation @a(b: \"{ addStar(\") { deleteRef(input: {}) { x } }'",
            "gh api -X DELETE repos/o/r/git/refs/heads/graphql -f query='mutation { addStar(input: {}) { x } }'",
            "gh api https://example.com/graphql -f query='mutation { addStar(input: {}) { x } }'",
            "gh api https://secretvalue@example.com/x -X PATCH",
            "gh api repos/o/r/issues/7 -X POST -H 'X-HTTP-Method-Override: DELETE'",
            "gh api repos/o/r/issues/7 repos/o/r/issues/8 -X PATCH",
            "gh api repos/o/r/issues/7 -f title=x -X",
            "gh api repos/o/r/issues/7 -X PATCH -f title=x -f",
        ):
            with self.subTest(command=command):
                reason = _reason(_invoke(GH_GUARD, command, environment={"DESKCAT_SKIP_GH_GUARD": "1"})[1])
                self.assertNotIn("secretvalue", reason)
                self.assertIn("読み解けなかったので止めた", reason)
                self.assertNotIn("で書き込む", reason)

    def test_api_read_is_allowed(self):
        """書き込みでないと読める`gh api`は通す。"""
        for command in (
            "gh api repos/o/r/pulls/7",
            "gh api --paginate repos/o/r/pulls/7/files --jq '.[].filename'",
            "gh api repos/{owner}/{repo}/pulls -q '.[] | .number'",
            "gh api -X GET repos/o/r/issues -f state=open",
            "gh api repos/o/r/issues --method=GET -F per_page=100",
            "gh api -X GET graphql -f query='query { viewer { login } }'",
            "gh api graphql -f query='query { viewer { login } }'",
            "gh api graphql --paginate -f query='query { x }' -F n=3",
            "gh api -X GET repos/o/r/issues -f q=a@b",
            "gh api --help",
            "gh api repos/o/r/issues --jq '.[] | select(.title | test(\"\\\\d\"))'",
            "gh issue list --search api",
        ):
            with self.subTest(command=command):
                self.assertIsNone(self._decision(command))

    def test_mutations_with_a_silent_form_are_rewritten(self):
        """**確認の出ない同じ操作がある mutation は、書き直し方を返して止める**。書き直した形は通す。"""
        edit = 'updateProjectV2ItemFieldValue(input: {projectId: "P", itemId: "I", fieldId: "F"}) { x }'
        add = 'addProjectV2ItemById(input:{projectId:"P",contentId:"C"}){item{id}}'
        resolve = 'resolveReviewThread(input: {threadId: "PRRT_kwDOTg9Ros5xY"}) { thread { isResolved } }'
        merge, delete = 'mergePullRequest(input: {}) { x }', 'deleteIssue(input: {}) { x }'
        for body, word in (
            (edit, "gh project item-edit"), (add, "gh project item-add"), (f"a: {edit} b: {add}", "gh project item-edit"),
            (f"a: {resolve} b: {resolve}", "1つずつ"), (f"a:{resolve}\nb:{resolve}\nc:{resolve}", "1つずつ"),
        ):
            for command in (f"gh api graphql -f query='mutation {{ {body} }}'",
                            f"gh api graphql -F query='mutation($p: ID!) {{ {body} }}' -f p=x --jq .data",
                            f"git status; gh api graphql -f query='mutation {{ {body} }}' | cat"):
                with self.subTest(command=command):
                    code, output = _invoke(GH_GUARD, command)
                    self.assertEqual(code, 0)
                    self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
                    self.assertIn(word, _reason(output))
                    self.assertEqual(self._decision(command, environment={"DESKCAT_SKIP_GH_GUARD": "1"}), "ask")
        # ほかの操作が混ざれば、確認のまま。1つだけの解決で決めた形から外れた物も、確認のまま。
        for body in (merge, delete, f"a: {edit} b: {merge}", f"a: {merge} b: {add}", f"a: {resolve} b: {merge}",
                     f"a: {resolve} b: {resolve} c: {delete}", f"a: {edit} b: {resolve}", f"a: {resolve}",
                     'minimizeComment(input: {}) { x }', 'deleteProjectV2Item(input: {}) { x }',
                     # 数え落としうる書き方で混ざった操作と、`Status`を`Done`にする値。
                     f"a: {edit} b: mergePullRequest(,input: {{}}) {{ x }}", f"a: {edit} b: deleteIssue,(input,: {{}}) {{ x }}",
                     f"a: {edit} b: deleteIssue(#\ninput: {{}}) {{ x }}",
                     edit.replace('"F"', f'"F", value: {{singleSelectOptionId: "{guard.STATUS_DONE_OPTION_ID}"}}')):
            with self.subTest(body=body):
                self.assertEqual(self._decision(f"gh api graphql -f query='mutation {{ {body} }}'"), "ask")
        for command in (
            f"gh api graphql -f query='mutation {{ {edit} }}' -f o={guard.STATUS_DONE_OPTION_ID}",
            f"gh api graphql -f query='mutation {{ {edit} }}' -f query='mutation {{ {delete} }}'",
            # GraphQL でない書き込みの本文と、query でない欄に、同じ字がある。
            f"gh api repos/o/r/issues/7/comments -f body='mutation {{ {edit} }}'",
            f"gh api repos/o/r/issues/7/comments -f body='mutation {{ a: {resolve} b: {resolve} }}'",
            f"gh api graphql -f query='mutation {{ {delete} }}' -f x='mutation {{ {edit} }}'",
            # 読むだけの query の、探す字の中にある。
            "gh api graphql -f query='query { search(type: ISSUE, first: 1, query: "
            "\"mutation addProjectV2ItemById(input:\") { issueCount } }'",
            "gh api graphql -f query='{ search(type: ISSUE, first: 1, query: "
            "\"mutation a: resolveReviewThread(input: b: resolveReviewThread(input:\") { issueCount } }'",
            # 案内の option に無い値。
            "gh api graphql -f query='mutation { updateProjectV2ItemFieldValue(input: {itemId: \"I\", "
            "value: {iterationId: \"T\"}}) { x } }'",
            # 送る本文が`--input`にもある。
            f"gh api graphql -f query='mutation {{ {edit} }}' --input /tmp/q.json",
            f"gh api graphql --input=/tmp/q.json -f query='mutation {{ a: {resolve} b: {resolve} }}'",
        ):
            with self.subTest(command=command):
                self.assertEqual(self._decision(command), "ask")
        for text in ("a" * 100_000, "あ" * 100_000, "a" * 50_000 + " " * 50_000, "a(" + "," * 100_000, "a " * 50_000):
            with self.subTest(text=text[:3]):
                start = time.monotonic()
                self.assertIsNone(guard._api_rewrite_reason(["api", "graphql", "-f", f"query=mutation {{ {text} }}"]))
                self.assertLess(time.monotonic() - start, 5)
        for command in (
            f"gh api graphql -f query='mutation {{ {resolve} }}'",
            "gh project item-edit --id I --project-id P --field-id F --date 2026-12-26",
            "gh project item-add 5 --owner o --url https://github.com/o/r/issues/7",
        ):
            with self.subTest(command=command):
                self.assertIsNone(self._decision(command))
        self.assertIn("PRRT_kwDOTg9Ros", guard.API_RESOLVE_REASON)
        self.assertIn("「Merge前の確認」）は、画面が出なくても同じ", guard.API_RESOLVE_REASON)

    def test_done_by_graphql_says_the_criteria_are_not_checked(self):
        """**board の`Status`を`Done`にする GraphQL の画面には、受け入れ条件を見ていないと書く**。"""
        for value, option, said in (
            (f'"{guard.STATUS_DONE_OPTION_ID}"', "", True), ('"x"', f" -f o={guard.STATUS_DONE_OPTION_ID}", True),
            ('"47fc9ee4"', " -X POST", False),
        ):
            command = ("gh api graphql -f query='mutation { updateProjectV2ItemFieldValue(input: {itemId: \"I\", "
                       f"value: {{singleSelectOptionId: {value}}}}}) {{ x }} }}'{option}")
            with self.subTest(command=command):
                output = _invoke(GH_GUARD, command)[1]
                self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "ask" if said else "deny")
                self.assertEqual("受け入れ条件が済んでいるかは、この検査では見ていない" in _reason(output), said)

    def test_merge_field_reads_are_rewritten(self):
        """**読む field の名前だけに`merge`の字がある読み取りは、`gh pr view`へ書き直させる**。"""
        for command in (
            "gh api graphql -f query='{ x(number: 1) { headRefOid mergeStateStatus } }' --jq '.data.x.mergeStateStatus'",
            "gh api graphql -f query='{ x { mergeCommit { oid } mergedAt } }'",
            "gh api repos/o/r/pulls/7 --jq '{mergeable,mergeable_state}'",
            "gh api repos/o/r/pulls/7 --jq '{ title, mergeable, state: .mergeable_state }'",
            "gh api repos/o/r/pulls/7 --jq=.merged_at",
            "gh api repos/o/r/pulls/7 --jq '.data | \"\\(.a.mergeable) \\(.merged_at)\", .mergeable'",
            "gh api graphql --raw-field=query='{ x { mergeable } }'",
            "gh api repos/o/r/pulls/7 --jq '[.merge_commit_sha,.merged_at]|@tsv'",
            "gh -R o/r api repos/o/r/pulls/7 -q .merged_at",
            "git status; gh api repos/o/r/pulls/7 -q .merged_at",
            "gh api repos/o/r/pulls/7 --jq .title; gh api repos/o/r/pulls/7 -q .merged_at; echo merge",
            "gh api repos/o/r/pulls/7 -q .merged_at|cat",
        ):
            with self.subTest(command=command):
                code, output = _invoke(GH_GUARD, command)
                self.assertEqual(code, 0)
                self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
                self.assertIn("gh pr view <N> --json", _reason(output))
                self.assertIsNone(self._decision(command, environment={"DESKCAT_SKIP_GH_GUARD": "1"}))

    def test_other_merge_words_are_left_to_the_settings(self):
        """**`merge`の字がほかに残れば deny せず、設定の ask に任せる**。書き込みは8の ask のまま。"""
        for command, expected in (
            # merge する形
            ("gh api -X PUT repos/o/r/pulls/5/merge", "ask"),
            ("gh api repos/o/r/pulls/5/\"merge\" -X PUT", "ask"),
            ("gh api repos/o/r/merges -f base=a", "ask"),
            ("gh api graphql -f query='mutation { mergePullRequest(input: {}) { x } }'", "ask"),
            ("gh api graphql -f query='mutation { enablePullRequestAutoMerge(input: {}) { x } }'", "ask"),
            ("gh api graphql -f query='mutation { mergeBranch(input: {}) { x } }'", "ask"),
            ("gh api graphql -F query=@merge.graphql", "ask"),
            ("gh -R o/r api repos/o/r/pulls/5/merge -X PUT", "deny"),
            # 読む field の名前と混ざった形
            ("gh api -X PUT repos/o/r/pulls/5/merge --jq .merged", "ask"),
            ("gh api graphql -f query='mutation { mergePullRequest(input: {}) { mergeCommit { oid } } }'", "ask"),
            ("gh api graphql -f query='mutation { mergeBranch(input: {}) { mergeCommit { oid } } }'", "ask"),
            ("gh api graphql -f query='mutation { x { merged } }'", "ask"),
            ("gh api graphql -f query='{ x { mergePullRequest mergeStateStatus } }'", None),
            ("gh api repos/o/r/pulls/5/merge --jq .merged", None),
            ("gh api repos/o/r/pulls/5 --jq '\"merge=\\(.mergeable)\"'", None),
            ("gh api repos/o/r --jq '{allow_auto_merge,delete_branch_on_merge}'", None),
            # `merge`の字が無い（後ろの別の command にはある）
            ("gh api repos/o/r/pulls/5 --jq .title; gh pr view 5 --json mergedAt", None),
            ("gh api repos/o/r/pulls/5 --jq .title;gh pr view 5 --json mergedAt", None),
            ("gh api repos/o/r/pulls/5 --jq .title&& gh pr view 5 --json mergedAt", None),
            ("gh api repos/o/r/pulls/5 --jq .title| grep mergedAt", None),
            # 名前が、読む field の位置に無い
            ("gh api 'search/code?q=mergeStateStatus+repo:o/r'", None),
            ("gh api repos/o/r/issues/7/comments --jq '.[] | select(.body | test(\"mergeable\"))'", None),
            ("gh api repos/o/r/issues/7/comments --jq '.[] | select(.body | test(\"clean, mergeable\"))'", None),
            ("gh api repos/o/r/issues/7/comments --jq '\"\\(.a)\", (.b | test(\"x,mergeable .mergeable\"))'", None),
            ("gh api graphql -f query='{ search(query: \"\\\"mergeable\\\" in:title\") { issueCount } }'", None),
            ("gh api repos/o/r/pulls/7 --jq .title > merged_at.txt", None),
            ("gh api graphql -f query='{ search(query: \"mergeable\") { issueCount } }'", None),
            ("gh api -X GET search/code -f query=mergeable", None),
            # `merged`は値にもなる
            ("gh api repos/o/r/pulls/5 -q .merged", None),
            ("gh api 'repos/o/r/issues?labels=merged'", None),
            ("gh api graphql -f query='{ x(states: OPEN) { headRefOid } }'", None),
        ):
            with self.subTest(command=command):
                self.assertEqual(self._decision(command), expected)

    REPO_API = "gh api repos/" + guard.REPOSITORY
    RESOLVE = 'mutation{resolveReviewThread(input:{threadId:"PRRT_kwDOTg9Ros5xY"}){thread{isResolved}}}'

    def test_comment_rewrite_and_thread_reply_are_allowed(self):
        """**この repository のコメントの書き直しと、review thread への返信・解決だけは、確認なしで通す**。"""
        patch, post = f"{self.REPO_API}/issues/comments/12", f"{self.REPO_API}/pulls/7/comments/12/replies"
        for command in (
            f"{patch} -X PATCH -f body=x",
            f"{patch} --method PATCH --raw-field 'body=a; b & c > d | mutation @x\n# y'",
            f"{self.REPO_API}/pulls/comments/12 -X PATCH -F body=@/tmp/b.md",
            f"{patch} -X PATCH -F body=@/tmp/b.md --jq .updated_at",
            f"{post} -X POST -f body=x -q '.html_url'",
            f"{post} -X POST -f \"body=直した it's\"",
            f"{post} -X POST -f 'body=@someone 直した'",
            f"gh api -X POST --field body=@/tmp/b.md {post[7:]}\n",
            f"{post} -X POST -F body=@/tmp/b.md --jq '.html_url, .body'",
            f"{patch} -X PATCH -f body=x --jq .user.login",
            f"gh api graphql -f query='{self.RESOLVE}'",
            f"gh api graphql -f query='{self.RESOLVE}' --jq .data.resolveReviewThread.thread.isResolved",
            "gh api graphql -f query='mutation { resolveReviewThread(input: {threadId: \"PRRT_kwDOTg9Ros5x_-Y\"})"
            " { thread { id isResolved } } }'",
        ):
            with self.subTest(command=command):
                self.assertIsNone(self._decision(command))

    def test_other_forms_of_comment_writes_do_not_pass(self):
        """決めた形から1つでも外れれば、確認の画面か、書き直し。"""
        patch, post = f"{self.REPO_API}/issues/comments/12", f"{self.REPO_API}/pulls/7/comments/12/replies"
        for command in (
            # 宛先
            "gh api repos/o/r/issues/comments/12 -X PATCH -f body=x",
            f"gh api /{patch[7:]} -X PATCH -f body=x",
            f"gh api {patch[7:].upper()} -X PATCH -f body=x",
            f"gh api https://api.github.com/{patch[7:]} -X PATCH -f body=x",
            f"{patch}/reactions -X PATCH -f body=x",
            f"{patch}?x=1 -X PATCH -f body=x",
            f"{self.REPO_API}/issues/comments/12a -X PATCH -f body=x",
            f"{self.REPO_API}/issues/7 -X PATCH -f body=x",
            f"{self.REPO_API}/pulls/7 -X PATCH -f body=x",
            f"{self.REPO_API}/issues/7/comments -X POST -f body=x",
            f"{self.REPO_API}/pulls/7/comments -X POST -f body=x",
            # method
            f"{patch} -X DELETE",
            f"{patch} -X DELETE -f body=x",
            f"{patch} -X POST -f body=x",
            f"{patch} -X patch -f body=x",
            f"{patch} -X PATCH -X PATCH -f body=x",
            f"{patch} -XPATCH -f body=x",
            f"{patch} --method=PATCH -f body=x",
            f"{patch} -f body=x",
            f"{patch} -f body=x -X",
            f"{post} -f body=x",
            f"{post} -X PATCH -f body=x",
            # 引数
            f"{patch} -X PATCH",
            f"{patch} -X PATCH -f",
            f"{patch} -X PATCH -f title=x",
            f"{patch} -X PATCH -f bodyx=x",
            f"{patch} -X PATCH -f body=x -f body=y",
            f"{patch} -X PATCH -f body=x -f state=closed",
            f"{patch} -X PATCH -f body=x --jq '.id, length'",
            f"{patch} -X PATCH -f body=x --jq '.id,'",
            f"{patch} -X PATCH -f body=x --jq '.id | length'",
            f"{patch} -X PATCH -f body=x --jq length",
            f"{patch} -X PATCH -f body=x --jq '{{id}}'",
            f"{patch} -X PATCH -f body=x --jq '.id\n'",
            f"{patch} -X PATCH -f body=x --jq .",
            f"{patch} -X PATCH -f body=x --jq",
            f"{patch} -X PATCH -f body=x --jq=.id",
            f"{patch} -X PATCH -f body=x --jq .id -q .body",
            f"{patch} -X PATCH -f body=x -H 'X: y'",
            f"{patch} -X PATCH -f body=x --hostname example.com",
            f"{patch} -X PATCH -F body=x",
            f"{patch} -X PATCH -F body=@b.md",
            f"{patch} -X PATCH -F body=@-",
            f"{patch} -X PATCH -f body=@/tmp/b.md",
            f"{post} -X POST --raw-field body=@b.md",
            f"{patch} -X PATCH --input /tmp/b.json",
            # thread の解決
            f"gh api graphql -f query='{self.RESOLVE.replace('Tg9Ros', 'AAAAAA')}'",
            f"gh api graphql -f query='{self.RESOLVE.replace('resolve', 'unresolve')}'",
            f"gh api graphql -f query='{self.RESOLVE[:-1]} b:deleteIssue(input:{{issueId:\"x\"}}){{clientMutationId}}}}'",
            f"gh api graphql -f query='{self.RESOLVE} mutation b{{x}}'",
            f"gh api graphql -F query='{self.RESOLVE}'",
            f"gh api graphql -f query='{self.RESOLVE}' -f x=y",
            f"gh api graphql -X POST -f query='{self.RESOLVE}'",
            f"gh api graphql -f query='{self.RESOLVE}' --hostname example.com",
            f"gh api graphql -f query='{self.RESOLVE}'; reboot",
            f"{patch} -f query='{self.RESOLVE}'",
            # 前後に別の物がある
            f"GH_HOST=example.com {patch} -X PATCH -f body=x",
            f"env {patch} -X PATCH -f body=x",
            f"gh -R o/r {patch[3:]} -X PATCH -f body=x",
            f"{patch} -X PATCH -f body=x > /tmp/f",
            f"{patch} -X PATCH -f body=x>/tmp/f",
            f"{patch} -X PATCH -f body=x&reboot",
            f"{patch} -X PATCH -f body=x;reboot",
            f"{patch} -X PATCH -f body=x\nreboot",
            f"{patch} -X PATCH -f body=x | cat",
            f"{patch} -X PATCH -F body=@/tmp/b.md\r",
            f"{patch} -X PATCH -f body=x\u3000",
            f"{patch} -X PATCH -f body=x # y",
            f"{patch} -X PATCH -f body={{x,y}}",
            f"{patch} -X PATCH -f body=x && {post} -X POST -f body=x",
            f"for i in 1 2; do {patch} -X PATCH -f body=x; done",
        ):
            with self.subTest(command=command):
                output = _invoke(GH_GUARD, command)[1]
                if output["hookSpecificOutput"]["permissionDecision"] == "deny":
                    self.assertEqual(_reason(output), guard.API_SPLIT_REASON)
                self.assertEqual(self._decision(command, environment={"DESKCAT_SKIP_GH_GUARD": "1"}), "ask")

    def test_allowed_comment_writes_are_still_scanned(self):
        """確認なしの形にも、秘密の走査と CodeRabbit への依頼の検査は掛かる。"""
        patch = f"{self.REPO_API}/issues/comments/12 -X PATCH"
        token = "token" + ": " + "x" * 12
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "b.md"
            body.write_text(token, encoding="utf-8")
            for script, option, expected in (
                (PUBLICATION_GUARD, f"-f 'body={token}'", "deny"),
                (PUBLICATION_GUARD, f"-F body=@{body}", "deny"),
                (CODERABBIT_GATE, "-f 'body=@coderabbitai review'", "deny"),
                (CODERABBIT_GATE, "-f 'body=@coderabbitai full review'", "ask"),
            ):
                with self.subTest(option=option):
                    self.assertEqual(self._decision(f"{patch} {option}", script=script), expected)

    def test_api_ask_does_not_weaken_a_later_deny(self):
        """**`gh api`の ask を先に返さない。**同じ command の deny を ask へ弱めない。"""
        self.assertEqual(self._decision("gh api -X PUT repos/o/r/x && gh pr merge 7"), "deny")

    def test_api_asks_when_coderabbit_gate_cannot_be_read(self):
        """**coderabbit_gate が無いか壊れていれば、`gh api`を ask にする。**黙って通さない。

        読む`gh api`でも ask になる。`gh api`を含まない command は、coderabbit_gate を読まずに検査する。
        """
        for broken in (None, "これは python ではない(\n"):
            with self.subTest(broken=broken), tempfile.TemporaryDirectory() as root:
                scripts = Path(root) / "scripts"
                shutil.copytree(SCRIPTS_ROOT / "hooks", scripts / "hooks",
                                ignore=shutil.ignore_patterns("__pycache__"))
                shutil.copy(SCRIPTS_ROOT / "review_coverage.py", scripts / "review_coverage.py")
                gate = scripts / "hooks" / "coderabbit_gate.py"
                if broken is None:
                    gate.unlink()
                else:
                    gate.write_text(broken, encoding="utf-8")
                guard_copy = str(scripts / "hooks" / "gh_metadata_guard.py")
                self.assertEqual(
                    self._decision("gh api repos/o/r/pulls/7", script=guard_copy), "ask")
                self.assertIsNone(self._decision("gh pr view 7", script=guard_copy))

    # --- `--body`系の本文がtemplateの節を欠いていないかの検査 ---

    def test_body_option_absent_is_not_checked(self):
        """`--body`系が無い呼び出しは節検査の対象外である。

        対話prompt（またはeditor）経由はtemplateを経由しており、迂回にならない。
        `--template`も`type:*` labelも無いのに通ることが、検査が本文の有無で
        分岐していることを示す。
        """
        self.assertAllowed("gh issue create --title t --project deskcat")

    def test_issue_body_with_all_sections_is_allowed_via_template_name(self):
        """`--template`（表示名）で指定したtemplateの全節が揃った本文を通す。"""
        sections = _template_sections(ISSUE_TEMPLATE_DIR / "maintenance_task.md")
        body = _body_with_sections(sections)
        self.assertAllowed(
            "gh issue create --title t --project deskcat "
            f'--template 保守作業 --body "{body}"'
        )

    def test_issue_body_with_all_sections_is_allowed_via_type_label(self):
        """`--template`が無くても、`type:*` labelから一意にtemplateを決めて通す。"""
        sections = _template_sections(ISSUE_TEMPLATE_DIR / "maintenance_task.md")
        body = _body_with_sections(sections)
        self.assertAllowed(
            "gh issue create --title t --project deskcat "
            f'--label type:maintenance --body "{body}"'
        )

    def test_issue_body_missing_sections_is_denied(self):
        """節が欠けたIssue本文を止め、欠けている節名を名指しする。"""
        sections = _template_sections(ISSUE_TEMPLATE_DIR / "maintenance_task.md")
        body = _body_with_sections(sections[:2])  # 先頭2節だけにする
        self.assertDenied(
            "gh issue create --title t --project deskcat "
            f'--label type:maintenance --body "{body}"',
            contains=sections[-1],
        )

    def test_pr_body_with_all_sections_is_allowed(self):
        """`gh pr create`はtemplateが1つだけなので、`--template`無しでも判定できる。"""
        sections = _template_sections(PR_TEMPLATE_PATH)
        body = _body_with_sections(sections)
        self.assertAllowed(
            "gh pr create --title t --project deskcat --base develop "
            f'--body "{body}"'
        )

    def test_pr_body_missing_sections_is_denied(self):
        """節が欠けたPull Request本文を止める。"""
        sections = _template_sections(PR_TEMPLATE_PATH)
        body = _body_with_sections(sections[:1])
        self.assertDenied(
            "gh pr create --title t --project deskcat --base develop "
            f'--body "{body}"',
            contains=sections[-1],
        )

    def test_undeterminable_template_is_denied(self):
        """`--template`も対応する`type:*` labelも無いIssue本文は、素通りさせない。

        **fail-openを選ばない。**決められないなら安全側で止める。
        """
        self.assertDenied(
            'gh issue create --title t --project deskcat --body "## 背景\nx\n"',
            contains="決められない",
        )

    def test_ambiguous_type_labels_are_denied(self):
        """複数の`type:*` labelが異なるtemplateへ一致する場合も決められないとする。"""
        self.assertDenied(
            "gh issue create --title t --project deskcat "
            '--label type:bug --label type:maintenance --body "## 背景\nx\n"',
            contains="決められない",
        )

    def test_unknown_template_name_is_denied(self):
        """`--template`の値がどのtemplateの`name:`とも一致しない場合を通さない。"""
        self.assertDenied(
            "gh issue create --title t --project deskcat "
            '--template 存在しない名前 --body "## 背景\nx\n"',
            contains="--template",
        )

    def test_unreadable_create_body_is_denied(self):
        """`gh issue create`／`gh pr create`でも、本文を読めない経路を素通りさせない。

        `coderabbit_gate.py`と同じく、本文を読めなければfail-openにしない。
        """
        self.assertDenied(
            "gh issue create --title t --project deskcat -F -", contains="stdin"
        )
        self.assertDenied(
            "gh pr create --title t --project deskcat --base develop "
            "--body-file /nonexistent/body.txt",
            contains="読み出しに失敗",
        )

    def test_relative_body_file_asks_when_the_directory_changes(self):
        """作業 directory を移る語と相対 path の本文 file が同じ command にあれば、ask にする。"""
        template = ".github/pull_request_template.md"
        create = "gh pr create --title t --project deskcat --base develop "
        for command in (
            f"cd sub && {create}--body-file {template}",
            f"pushd sub; {create}--body-file={template}",
            f"c''d sub && {create}--body-file {template}",
            f"{create}-F {template} && cd sub",
            f"cd sub && gh pr new --title t --project deskcat --base develop -F {template}",
            f"cd sub && {create}-F {template} && gh pr view 7",
        ):
            with self.subTest(command=command):
                self.assertEqual(self._decision(command), "ask")
        for command in (
            f"{create}--body-file {template}",
            f"cd sub && {create}--body-file {REPO_ROOT_FOR_TEMPLATES / template}",
            f"cd sub && {create}",
            f"cd sub && gh pr create --body-file {template} --help",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)
        # 読んだ file が無いか節を欠けば deny のままで、文が直し方を言う。
        for path in ("no-such-file.md", "README.md"):
            self.assertDenied(f"cd sub && {create}-F {path}", contains="絶対 path で書く")
            self.assertNotIn("絶対 path で書く", _reason(_invoke(GH_GUARD, f"{create}-F {path}")[1]))
        # 後ろに deny があれば、deny を返す。
        self.assertDenied(f"cd sub && {create}-F {template} && gh pr create --title t", contains="--project")
        self.assertDenied(f"cd sub && {create}-F {template} && gh pr merge 7 --squash",
                          contains="messageを確認できない")

    def test_help_skips_body_check(self):
        """`--help`は`--body`が付いていても節検査をしない。何も作らないためである。"""
        self.assertAllowed(
            'gh issue create --title t --body "## 背景\nx\n" --help'
        )


class CodeRabbitReviewMergeGateTests(unittest.TestCase):
    """対象fileを含むPull Requestは、CodeRabbitのreviewが完走するまでmergeさせない。"""

    MERGE = f"gh pr merge 7 {PIN} --squash --subject s --body-file {{body}}"
    DONE = {"name": "CodeRabbit", "status": "completed", "conclusion": "success",
            "output": {"title": "Finished", "summary": "Result: Success - Review completed\n"
                       "CodeRabbit Review: [Open](https://app.coderabbit.ai/change-stack/o/r/pull/7?scope=x)"}}
    SKIPPED = {"name": "CodeRabbit", "status": "completed", "conclusion": "skipped",
               "output": {"title": "Review skipped", "summary": "Result: Skipped - Review skipped"}}
    LIMITED = {"name": "CodeRabbit", "status": "completed", "conclusion": "success",
               "output": {"title": "Review rate limited", "summary": "Rate limited"}}
    PENDING = {"name": "CodeRabbit", "status": "in_progress", "conclusion": None,
               "output": {"title": "Review in progress", "summary": ""}}
    @staticmethod
    def numbered(run, link):
        """check-runのsummaryのlinkを`link`にした写しを返す。空ならlinkを持たない。"""
        summary = run["output"]["summary"].split("\n")[0]
        return {**run, "output": {**run["output"], "summary": f"{summary}\n{link}"}}

    # CodeRabbit の検査だけが出す、確認できないときの理由の文（範囲の検査とは区別できる）。
    UNVERIFIABLE = "CodeRabbitのreviewを要する変更かを確認できなかった"

    def _run(self, fixture, command=None, environment=None):
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.txt"
            body.write_text(
                "本文\n",
                encoding="utf-8",
            )
            env = {"DESKCAT_TEST_GH": json.dumps(fixture)}
            env.update(environment or {})
            return _invoke(
                GH_GUARD, (command or self.MERGE).format(body=body), environment=env
            )

    def assertDenied(self, fixture, *contains, **kwargs):
        code, output = self._run(fixture, **kwargs)
        self.assertEqual(code, 0)
        self.assertIsNotNone(output, "通してしまった")
        self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
        for text in contains:
            self.assertIn(text, _reason(output))

    def assertAllowed(self, fixture, **kwargs):
        """拒否しないことを見る。merge の確認の画面（`MergePromptTests`）は出てよい。"""
        code, output = self._run(fixture, **kwargs)
        self.assertEqual(code, 0)
        if output is not None:
            self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "ask", output)
            self.assertIn("Pull Request を merge する", _reason(output))

    def _pr(self, files, **commits):
        return {"files": files, "commits": {
            sha: {"check_runs": runs} for sha, runs in commits.items()}}

    def test_changed_files_are_read_the_same_way_in_both_checks(self):
        fixture = {**self._pr(["docs/a.md"], a=[self.SKIPPED]), "before": ["AGENTS.md"]}
        self.assertDenied(fixture, "reviewが完走していない", "AGENTS.md")
        fixture["commits"]["a"]["check_runs"] = [self.DONE]
        self.assertAllowed(fixture)
        self.assertDenied({**fixture, "comments": []}, "承認のコメントが無い")
        self.assertAllowed({**self._pr(["docs/x AGENTS.md"], a=[self.SKIPPED]), "comments": []})

    def test_every_target_path_is_checked(self):
        """対象のどれか1つに当たればdenyし、理由に当たったfileと状態を出す。"""
        targets = [
            "firmware/esp32/src/main.rs",
            "crates/deskcat-core/src/protocol/mod.rs",
            "crates/deskcat-core/src/protocol/duplicate.rs",
            "crates/deskcat-core/src/safety/mod.rs",
            "crates/deskcat-core/Cargo.toml",
            "docs/protocol/esp32-pi-protocol.md",
            "docs/hardware/gpio-assignment.md",
            "docs/hardware/power-budget.md",
            "docs/hardware/servo-safety-limits.md",
            "docs/governance/hardware-safety-policy.md",
            ".github/workflows/pages.yml",
            "scripts/hooks/gh_metadata_guard.py",
            ".githooks/pre-commit",
            ".claude/settings.json",
            "AGENTS.md",
            "CLAUDE.md",
            "CONTRIBUTING.md",
            "hardware/kicad/deskcat.kicad_pcb",
            "hardware/kicad/deskcat.kicad_sch",
            "hardware/kicad/DeskCat.kicad_sym",
            "hardware/kicad/DeskCat.pretty/R_Vertical_P5.08.kicad_mod",
            "hardware/wiring/overview/deskcat-netlist.xml",
            "hardware/wiring/breadboard-rebuild/generate.py",
            "hardware/power-board/check_star_point.py",
            "hardware/kicad/deskcat.kicad_pro",
            "hardware/kicad/fp-lib-table",
            "hardware/kicad/sym-lib-table",
        ]
        for name in targets:
            with self.subTest(name=name):
                self.assertDenied(
                    self._pr(["README.md", name], a=[self.SKIPPED]),
                    f"`{name}`", "Review skipped",
                )

    def test_paths_before_the_move_are_still_checked(self):
        """移す前に切ったbranchが、古いpathのfileだけを変えたPull Requestも対象にする（#992）。"""
        old = [
            "hardware/deskcat.kicad_pcb",
            "hardware/deskcat.kicad_sch",
            "hardware/deskcat.kicad_pro",
            "hardware/DeskCat.kicad_sym",
            "hardware/DeskCat.pretty/R_Vertical_P5.08.kicad_mod",
            "hardware/fp-lib-table",
            "hardware/sym-lib-table",
            "hardware/universal-board/plan.md",
            "hardware/breadboard/layout.svg",
            "hardware/overview/deskcat-netlist.xml",
            "hardware/breadboard-rebuild/generate.py",
        ]
        for name in old:
            with self.subTest(name=name):
                self.assertDenied(self._pr([name], a=[self.SKIPPED]), f"`{name}`", "Review skipped")
                done = self._pr([name], a=[self.DONE])
                self.assertDenied({**done, "comments": []}, "承認のコメントが無い")
                self.assertAllowed(done)

    def test_files_outside_the_targets_are_allowed(self):
        """対象外は、CodeRabbitの状態によらず通す（広げない範囲）。"""
        outside = [
            "docs/hardware/bom.md", "docs/experiments/exp-1.md",
            "scripts/README.md", "scripts/test_hooks.py", "docs/CONTRIBUTING.md",
            "crates/deskcat-pi/src/lib.rs",
            "crates/deskcat-core/src/lib.rs", "crates/deskcat-core/src/sensor/env.rs",
            "firmware/esp32/Cargo.toml", "firmware/esp32/srcx/a.rs",
            "hardware/README.md", "hardware/measurement/test_adc_stream_rate.py",
            "hardware/wiring/bench-18/layout.svg",
        ]
        for name in outside:
            with self.subTest(name=name):
                self.assertAllowed(self._pr([name], a=[self.SKIPPED]))

    def test_not_completed_states_are_denied(self):
        """完走でない状態は、すべてdenyする。"""
        for label, run in (
            ("skipped", self.SKIPPED), ("rate limited", self.LIMITED),
            ("in progress", self.PENDING),
        ):
            with self.subTest(label=label):
                self.assertDenied(
                    self._pr(["firmware/esp32/src/a.rs"], a=[run]),
                    run["output"]["title"],
                )

    def test_no_coderabbit_record_is_denied(self):
        self.assertDenied(
            self._pr(["firmware/esp32/src/a.rs"], a=[]), "CodeRabbitの記録なし"
        )

    def test_completed_review_allows_the_merge(self):
        self.assertAllowed(self._pr(["firmware/esp32/src/a.rs"], a=[self.DONE]))

    def test_commit_added_after_the_review_is_allowed(self):
        """**review完走の後に対応commitを足し、headが`Review skipped`でも通す。**

        CONTRIBUTINGは対応commitで投げ直さないと定める。
        """
        self.assertAllowed(
            self._pr(["firmware/esp32/src/a.rs"], a=[self.SKIPPED],
                     b=[self.DONE], c=[self.SKIPPED])
        )

    def test_completed_review_is_matched_by_pull_request_number(self):
        """完走は、summaryの番号がこのPRの物だけを数える。"""
        target = ["firmware/esp32/src/a.rs"]
        for link in ("/o/r/pull/8?scope=x", "/o/r/pull/77", "/o/r/pull/70?scope=x"):
            with self.subTest(link=link):
                other = self.numbered(self.DONE, link)
                self.assertDenied(self._pr(target, a=[other]), "このPRのCodeRabbitの記録なし")
                self.assertDenied(self._pr(target, a=[other], b=[self.SKIPPED]), "完走していない", "Review skipped")
                self.assertAllowed(self._pr(target, a=[self.DONE, other], b=[self.SKIPPED]))
                self.assertAllowed(self._pr(target, a=[self.numbered(self.SKIPPED, link), self.DONE]))
                self.assertAllowed(self._pr(target, a=[other], b=[self.DONE], c=[self.SKIPPED]))
        self.assertDenied(self._pr(target, a=[self.numbered(self.DONE, "")], b=[self.SKIPPED]), "番号をsummaryから読めない")

    def test_legacy_commit_status_counts_as_completed(self):
        fixture = {"files": ["docs/protocol/esp32-pi-protocol.md"], "commits": {
            "a": {"statuses": [{"context": "CodeRabbit", "state": "success",
                                "description": "Review completed"}]}}}
        self.assertAllowed(fixture)

    def test_legacy_skipped_status_is_denied(self):
        fixture = {"files": ["docs/protocol/esp32-pi-protocol.md"], "commits": {
            "a": {"statuses": [{"context": "CodeRabbit", "state": "success",
                                "description": "Review skipped: automatic reviews are disabled"}]}}}
        self.assertDenied(fixture, "Review skipped")

    def test_promotion_is_checked_like_any_other(self):
        """base `main`の昇格（`--merge`）にも同じ検査を掛ける。"""
        command = f"gh pr merge 7 {PIN} --merge --subject s --body-file {{body}}"
        self.assertDenied(
            self._pr(["firmware/esp32/src/a.rs"], a=[self.SKIPPED]),
            "firmware/esp32/src/a.rs", command=command,
        )
        self.assertAllowed(
            self._pr(["firmware/esp32/src/a.rs"], a=[self.DONE]), command=command
        )

    def test_many_commits_are_checked(self):
        """昇格は100件を超えるcommitを持つ。完走が最古にあっても見つける。"""
        commits = {f"c{i:03d}": [self.SKIPPED] for i in range(120)}
        commits["c000"] = [self.DONE]
        self.assertAllowed(self._pr(["firmware/esp32/src/a.rs"], **commits))
        del commits["c000"]
        self.assertDenied(self._pr(["firmware/esp32/src/a.rs"], **commits), "Review skipped")

    def test_gh_failure_is_denied(self):
        # 「確認できないまま通さない」は範囲の検査も出す。CodeRabbit の検査だけが出す文で見る。
        self.assertDenied({"fail": True}, self.UNVERIFIABLE)

    def test_skip_environment_does_not_disable_this_check(self):
        """解除の手段を足さない。`DESKCAT_SKIP_GH_GUARD=1`でも止まる。"""
        self.assertDenied(
            self._pr(["firmware/esp32/src/a.rs"], a=[self.SKIPPED]),
            "Review skipped", environment={"DESKCAT_SKIP_GH_GUARD": "1"},
        )

    def test_help_is_not_checked(self):
        for command in (
            "gh pr merge --help",
            "gh pr merge -h",
            "gh pr merge 7 --help",
            "gh pr merge -R owner/repo 7 -h",
        ):
            with self.subTest(command=command):
                self.assertAllowed({"fail": True}, command=command)

    def test_help_as_an_option_value_is_checked(self):
        """値を取る option の直後の `--help`／`-h` で、merge の前の検査が抜けない。

        CodeRabbit の検査（gh が失敗する fixture で deny）まで届くことを見る。理由は、CodeRabbit の
        検査だけが出す文で見る。「確認できないまま通さない」は範囲の検査も出すので、CodeRabbit の
        検査だけが `_is_help(args)` に戻っても通ってしまう。
        """
        for value in ("--subject --help", "-t -h", "--body --help --subject s",
                      "-A -h --subject s", "-R --help --subject s"):
            command = f"gh pr merge 7 {PIN} --squash {value} --body-file {{body}}"
            with self.subTest(command=command):
                self.assertDenied({"fail": True}, self.UNVERIFIABLE, command=command)

    def test_help_after_another_option_is_checked(self):
        """一覧に無い option の直後の `--help` も help と見なさず、検査を掛ける側に倒す。

        `-st --help` は、gh が `-s -t --help` と読めば `--help` が件名になる。読み解かない。
        `_check_merge` が先に止めないよう件名と本文を付け、CodeRabbit の検査だけが出す文で見る。
        """
        for command in (
            f"gh pr merge 7 {PIN} -st --help --subject s --body-file {{body}}",
            f"gh pr merge 7 {PIN} --squash --help --subject s --body-file {{body}}",
            f"gh pr merge 7 {PIN} --subject -x -h --body-file {{body}}",
        ):
            with self.subTest(command=command):
                self.assertDenied({"fail": True}, self.UNVERIFIABLE, command=command)

    def test_help_as_an_option_value_does_not_skip_the_review_coverage_check(self):
        """レビューの記録の検査（`_check_review_coverage`）も、`--subject --help` で抜けない。

        CodeRabbit の検査を通る PR（対象の file に触れない）で、pin の無い merge が
        `_pinned_head` で止まることを見る。
        """
        self.assertDenied(
            self._pr(["README.md"], a=[self.SKIPPED]), "--match-head-commit",
            command="gh pr merge 7 --squash --subject --help --body-file {body}",
        )


class MergePromptTests(unittest.TestCase):
    """`gh pr merge`の確認の画面を省くのは、決めた形の`develop`への merge だけである。"""

    REPO = "wachi-yoshitaka-11-dev/deskcat"
    DEVELOP = {"repo": REPO, "base_name": "develop"}

    @classmethod
    def setUpClass(cls):
        cls._tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls._tmp.cleanup)
        body = Path(cls._tmp.name) / "body.txt"
        body.write_text("本文\n", encoding="utf-8")
        cls.BODY = str(body)
        cls.MERGE = f'gh pr merge 7 --squash --subject "#977: 題 (x)" --body-file {body} {PIN}'

    def _decision(self, command=None, fixture=None, environment=None):
        """（gh_metadata_guard、publication_guard_hook）の判定を返す。"""
        env = {"DESKCAT_TEST_GH": json.dumps(fixture or self.DEVELOP), **(environment or {})}
        decisions = []
        for script in (GH_GUARD, PUBLICATION_GUARD):
            code, output = _invoke(script, command or self.MERGE, environment=env)
            self.assertEqual(code, 0)
            decisions.append(output and output["hookSpecificOutput"]["permissionDecision"])
        return tuple(decisions)

    def test_plain_merge_into_develop_is_not_asked(self):
        for command in (self.MERGE, f"gh pr merge {PIN} --body-file {self.BODY} --subject s --squash 7",
                        f"{self.MERGE} --repo {self.REPO}", f"{self.MERGE} -R {self.REPO}",
                        self.MERGE.replace("--subject ", "--subject="),
                        self.MERGE.replace('--subject "#977: 題 (x)"', "--subject=--body-file=/x"),
                        "gh pr merge --help", "gh pr merge -h"):
            with self.subTest(command=command):
                self.assertEqual(self._decision(command), (None, None))

    def test_other_targets_are_asked(self):
        for change in ({"base_name": "main"}, {"base_name": None}, {"base_name": "release/x"}, {"repo": "o/r"},
                       {"host": "github.example.com"},
                       {"files": []}, {"files": [f"a{n}" for n in range(3000)]}):
            with self.subTest(change=str(change)[:40]):
                self.assertEqual(self._decision(fixture={**self.DEVELOP, **change})[0], "ask")

    def test_owner_approval_paths_are_asked(self):
        done = {"check_runs": [CodeRabbitReviewMergeGateTests.DONE]}
        for path in ("scripts/hooks/x.py", ".claude/skills/a/SKILL.md", ".github/workflows/ci.yml", "SECURITY.md",
                     "scripts/lib/x.py", "scripts/precommit_lint.py", "CONTRIBUTING.md"):
            with self.subTest(path=path):
                fixture = {**self.DEVELOP, "files": ["README.md", path], "commits": {"a": done}}
                self.assertEqual(self._decision(fixture=fixture)[0], "ask")

    def test_owner_approval_paths_match_contributing(self):
        """CONTRIBUTING が「版ごとに所有者が承認する」と書く path を、hook がすべて持つ。"""
        text = (REPO_ROOT_FOR_TEMPLATES / "CONTRIBUTING.md").read_text(encoding="utf-8")
        section = text.split("### 慎重に扱う path\n", 1)[1].split("\n### ", 1)[0]
        paths = []
        for name in ("CIのworkflow", "hook", "指示と規則"):
            paths += re.findall(r"`([^`]+)`", re.search(rf"^- {name}：(.*(?:\n  .*)*)", section, re.MULTILINE)[1])
        rule = re.search(r"^  - 慎重に扱う pathの.*版ごとに所有者が承認する。", text, re.MULTILINE)[0]
        paths += re.findall(r"`([^`]+)`", rule)
        self.assertGreater(len(paths), 12)
        for path in paths:
            with self.subTest(path=path):
                self.assertTrue(path in guard.OWNER_APPROVAL_FILES
                                or path.startswith(guard.OWNER_APPROVAL_PREFIXES))

    def test_other_shapes_are_asked(self):
        """形が1つでも外れれば、どちらかの hook が確認の画面を出す（拒否でもよい）。"""
        merge = self.MERGE
        for command in (
            merge.replace("--squash", "--merge"), merge.replace("--squash", "--rebase"),
            merge.replace("--squash", "-m"), merge.replace("--squash", "-r"), merge.replace("--squash", "-s"),
            merge.replace("--squash ", ""), merge + " --merge", merge + " --admin", merge + " --auto",
            merge + " --delete-branch", merge + " --repo o/r", merge + " --repo", merge + " --squash", merge + " 8",
            merge + f" --repo {self.REPO} -R {self.REPO}", merge + f" --repo {self.REPO} --admin",
            merge.replace("merge 7", "merge"), merge.replace("merge 7", "merge my-branch"),
            merge.replace(self.BODY, "README.md"), merge.replace(f"--body-file {self.BODY}", "--body x"),
            merge.replace(PIN, ""), merge.replace("gh pr", "gh -R o/r pr"),
            merge + "; true", "cd x && " + merge, merge + " | cat", merge + " > a.txt", merge + "\ntrue",
            merge.replace('--subject "#977: 題 (x)"', "--subject --body-file=/x"), merge + " --subject=a",
            merge.replace('--subject "#977: 題 (x)"', "--subject="),
            merge + " --help --help=false", merge.replace("merge 7", "merge 7 --help --help=false"),
            "gh pr merge --help --help=false 7 --squash --admin", "gh pr merge -h --help=false 7 --squash",
            "gh pr merge -h -h=false 7", "gh pr merge --help 7",
            "A=1 " + merge, merge + " &", merge + "\n" + merge, "x=$(" + merge + ")", merge + " $X",
        ):
            with self.subTest(command=command):
                self.assertTrue({"ask", "deny"} & set(self._decision(command)))

    def test_merge_in_places_the_checks_do_not_read_is_asked(self):
        """`invocations`が拾わない位置の merge も、確認の画面を出す。"""
        for command in (
            "timeout 5 gh pr merge 5 --squash", "nice -n 5 gh pr merge 5", "env -i gh pr merge 5",
            "xargs gh pr merge < a", "x=$(gh pr merge 5)", 'x="$(gh pr merge 5)"', "echo `gh pr merge 5`",
            "(gh pr merge 5)", "2>/dev/null gh pr merge 5", "timeout 5 /usr/bin/gh pr merge 5;true",
            'echo "$(echo "a #b")"; gh pr merge 7 --squash', "echo $'it\\'s #1'; gh pr merge 7 --squash",
            "echo $((1 << 2))\ngh pr merge 7 --squash\n2",
            'echo "it\'s $(gh pr merge 5 --squash) isn\'t"', 'x="$(gh pr \'merge\' 5)"',
            "timeout 60 gh pr --subject gh merge 7", "timeout 60 gh pr --subject '!' merge 7",
            "timeout 60 gh pr --subject git merge 7", "timeout 60 gh pr -R o/gh merge 7",
            "timeout 5 gh pr>/dev/null merge 5", "timeout 5 gh </dev/null pr merge 5",
            "A='' timeout 5 gh pr merge 5", 'A="$T" timeout 5 gh pr merge 5', "A=a,b timeout 5 gh pr merge 5",
            "A=1 " * 9 + "timeout 5 gh pr merge 5", "timeout 5 env A='1' gh pr merge 5",
            "echo 5 | xargs -I{} gh pr merge {} --squash", "echo 5 | xargs -I % gh pr merge % --squash",
            "case $x in\na) gh pr merge 5 ;;\nesac", "f(){ gh pr merge 5; }; f",
            'x="$(gh pr merge 5)"; cat <<< "$x"', 'x="a\n$(gh pr merge 5)"',
            "timeout 5 gh pr --subject 'a)b' merge 5", "timeout 5 gh --repo o\\)r pr merge 5",
            "cat <<< x; ((i=1)); echo ${v/ #/}; gh pr merge 5",
            'timeout 5 g""h pr merge 5', "timeout 5 gh pr mer'ge' 5",
        ):
            with self.subTest(command=command):
                self.assertIn(self._decision(command)[0], ("ask", "deny"))

    def test_skip_environment_is_asked(self):
        for value in ("1", "0", ""):
            with self.subTest(value=value):
                self.assertEqual(self._decision(environment={"DESKCAT_SKIP_GH_GUARD": value})[0], "ask")

    def test_commands_that_do_not_merge_are_not_asked(self):
        for command in ("gh pr view 5", "gh pr list --state merged", "git merge x", "gh pr checks 5; git merge x",
                        'git commit -m "gh pr merge の説明"', "grep -n 'gh pr merge' a.md",
                        "echo '(gh pr merge 5)'", "cat <<'EOF'\ngh pr merge 5\nEOF",
                        "for c in 'timeout 5 gh pr merge 5' 'a; gh pr merge 5'; do echo x; done",
                        "gh pr view 5 --json state; git merge x"):
            with self.subTest(command=command):
                self.assertIsNone(self._decision(command)[0])

    def test_merge_beside_a_heredoc_is_denied(self):
        heredoc = "cat > /tmp/b.md <<'EOF'\n本文\nEOF\n"
        for command in (f'{heredoc}out="$(gh pr merge 5 --squash)"', f"{heredoc}out=$(gh pr merge 5)",
                        f'out="$( gh  pr merge 5)"\n{heredoc}'):
            for environment in ({}, {"DESKCAT_SKIP_GH_GUARD": "1"}):
                with self.subTest(command=command, environment=environment):
                    self.assertEqual(self._decision(command, environment=environment)[0], "deny")
        for command in (f'{heredoc}out="$(gh pr view 5)"', f"{heredoc}git log"):
            with self.subTest(command=command):
                self.assertIsNone(self._decision(command)[0])

    def test_merge_reading_stays_linear(self):
        for text in ("gh pr " * 40000, "gh -a " * 40000, "nice " * 40000, " " * 200000, "gh;" * 60000,
                     "1" * 200000, "<" * 200000, "'" * 200000, "\\\n" * 100000, '"$(' * 60000, "$( gh " * 40000,
                     '\\"' * 100000 + "$(", '"' + "\\" * 100001):
            with self.subTest(text=text[:8]):
                start = time.monotonic()
                command_line._starts_with_merge(text)
                command_line._QUOTED.sub("", text)
                command_line.merge_beside_heredoc("<<" + text)
                self.assertLess(time.monotonic() - start, 2)

    def test_settings_keep_asking_without_the_hook(self):
        """hook が時間切れでも、`--merge`・`--rebase`（短い形も）・`--admin`・`--auto`の merge は設定の ask に当たる。"""
        settings = json.loads((REPO_ROOT_FOR_TEMPLATES / ".claude" / "settings.json").read_text(encoding="utf-8"))
        rules = [rule[len("Bash("):-1] for rule in settings["permissions"]["ask"]]

        def asked(command):
            return any(fnmatch.fnmatchcase(command, rule) for rule in rules)

        for flag in ("--merge", "--rebase", "-m", "-r", "--admin", "--auto"):
            for command in (f"gh pr merge 5 {flag} --subject s", f"gh pr merge 5 --subject s {flag}",
                            f"gh pr merge {flag} 5", f"gh -R o/r pr merge 5 {flag}", f"gh pr -R o/r merge 5 {flag}"):
                with self.subTest(command=command):
                    self.assertTrue(asked(command))
        self.assertFalse(asked(self.MERGE))


class GhHookRepositoryAndDeadlineTests(unittest.TestCase):
    """`-Rowner/repo`の読み取りと、検査ごとの期限と hook の実行全体の期限。

    検査ごとの期限（`CHECK_DEADLINE_SECONDS`）は、検査ごとに数え始める。`gh pr merge` では
    CodeRabbit の検査とレビューの記録の検査がそれぞれ持つ。それとは別に、hook の実行全体の期限
    （`HOOK_DEADLINE_SECONDS`）が `main()` の始めから数え、検査ごとの期限と gh の1回の上限を切る。
    1つの command に検査が並んでも、合計はここで切れる。
    """

    DONE = CodeRabbitReviewMergeGateTests.DONE
    TARGET = "firmware/esp32/src/a.rs"
    # 1回の hook の中の照会の回数。`gh pr merge` は CodeRabbit の確認とレビューの記録の検査が
    # それぞれ `pr view` を呼ぶ（CodeRabbit の確認が止めると、記録の検査は走らず1回になる）。
    # `gh issue close` は `issue view` を1回呼ぶ。
    VIEWS = {"pr": 2, "issue": 1}
    DRIVER = (
        "import sys; sys.path.insert(0, {hooks!r}); import gh_metadata_guard as g; "
        "{overrides}sys.exit(g.main())"
    )

    def _logged(self, command, fixture):
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / "gh.log"
            body = Path(directory) / "body.txt"
            body.write_text(
                "本文\n",
                encoding="utf-8",
            )
            _invoke(GH_GUARD, command.format(body=body), environment={
                "DESKCAT_TEST_GH": json.dumps({**fixture, "log": str(log)})})
            return [json.loads(line) for line in log.read_text().splitlines()]

    def _views(self, command, view):
        """照会の回数。まとめた短い option のある merge は、記録の検査が照会の前に止める。"""
        clustered = any(guard._is_short_cluster(arg) for arg in command.split())
        if view[0] == "pr" and clustered:
            return self.VIEWS["pr"] - 1
        return self.VIEWS[view[0]]

    def test_attached_repo_option_selects_the_repository(self):
        """`-Rowner/repo`でも、照会へ`-R owner/repo`を渡す。"""
        issue = {"issue": {"number": 9, "body": "## 受け入れ条件\n- [ ] a\n"}}
        pr = {"files": [self.TARGET], "commits": {"a": {"check_runs": [self.DONE]}}}
        for command, fixture, view in (
            ("gh issue close 9 -Rowner/target", issue, ["issue", "view"]),
            ("gh issue close 9 -R owner/target", issue, ["issue", "view"]),
            (f"gh pr merge 7 {PIN} --squash -Rowner/target --subject s --body-file {{body}}", pr, ["pr", "view"]),
            (f"gh pr merge 7 {PIN} --squash -R owner/target --subject s --body-file {{body}}", pr, ["pr", "view"]),
        ):
            with self.subTest(command=command):
                # merge の前は、CodeRabbit の確認とレビューの記録の検査が、それぞれ `pr view` を
                # 呼ぶ。どの照会も同じ repository を見ることを確かめる。
                # `-Rowner/target` の merge は、記録の検査が照会の前に止める（まとめた短い
                # option）ので、照会は CodeRabbit の確認の1回になる。
                calls = [c for c in self._logged(command, fixture) if c[:2] == view]
                self.assertEqual(len(calls), self._views(command, view), calls)
                for call in calls:
                    self.assertIn("-R", call)
                    self.assertEqual(call[call.index("-R") + 1], "owner/target")

    def test_attached_repo_text_in_a_value_position_is_not_a_repository(self):
        """`--comment -Rother/repo`の`-R...`は値であり、repositoryではない。"""
        issue = {"issue": {"number": 9, "body": "## 受け入れ条件\n- [ ] a\n"}}
        pr = {"files": [self.TARGET], "commits": {"a": {"check_runs": [self.DONE]}}}
        for command, fixture, view in (
            ("gh issue close 9 --comment -Rother/repo", issue, ["issue", "view"]),
            (f"gh pr merge 7 {PIN} --squash --subject -Rother/repo --body-file {{body}}", pr, ["pr", "view"]),
        ):
            with self.subTest(command=command):
                calls = [c for c in self._logged(command, fixture) if c[:2] == view]
                self.assertEqual(len(calls), self._views(command, view), calls)
                for call in calls:
                    self.assertNotIn("-R", call)

    def test_option_name_used_as_a_value_does_not_hide_a_real_repo_option(self):
        """`--comment -c`の`-c`は値。続く`-Rowner/target`は本物の`-R`である。"""
        issue = {"issue": {"number": 9, "body": "## 受け入れ条件\n- [ ] a\n"}}
        command = "gh issue close 9 --comment -c -Rowner/target"
        calls = [c for c in self._logged(command, issue) if c[:2] == ["issue", "view"]]
        self.assertEqual(len(calls), self.VIEWS["issue"], calls)
        self.assertEqual(calls[0][calls[0].index("-R") + 1], "owner/target")

    def test_short_options_of_one_subcommand_do_not_hide_the_repository_of_another(self):
        """`pr merge`の`-r`は`--rebase`（値なし）。`issue close`の`-r`（`--reason`）と混ぜない。"""
        pr = {"files": [self.TARGET], "commits": {"a": {"check_runs": [self.DONE]}}}
        command = f"gh pr merge 7 {PIN} -r -Rowner/target --subject s --body-file {{body}}"
        calls = [c for c in self._logged(command, pr) if c[:2] == ["pr", "view"]]
        self.assertEqual(len(calls), self._views(command, ["pr", "view"]), calls)
        for call in calls:
            self.assertEqual(call[call.index("-R") + 1], "owner/target")

    def _timed(self, fixture, deadline=None, timeout=10, hook_deadline=None, merges=1):
        """`deadline`が`None`なら、hookの本物の上限（定数）のまま実行する。

        `hook_deadline` は hook の実行全体の期限（`HOOK_DEADLINE_SECONDS`）を差し替える。
        `merges` は、1つの command に並べる `gh pr merge` の数である。
        """
        overrides = "" if deadline is None else (
            f"g.GH_TIMEOUT_SECONDS = {timeout}; g.CHECK_DEADLINE_SECONDS = {deadline}; ")
        if hook_deadline is not None:
            overrides += f"g.HOOK_DEADLINE_SECONDS = {hook_deadline}; "
        driver = self.DRIVER.format(
            hooks=str(SCRIPTS_ROOT / "hooks"), overrides=overrides)
        env = dict(os.environ, DESKCAT_TEST_GH=json.dumps(fixture))
        env["PATH"] = f"{_GH_SHIM_DIR}{os.pathsep}{env['PATH']}"
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.txt"
            body.write_text(
                "本文\n",
                encoding="utf-8",
            )
            command = " && ".join(
                [f"gh pr merge 7 {PIN} --squash --subject s --body-file {body}"] * merges)
            payload = json.dumps({"tool_name": "Bash", "tool_input": {"command": command}})
            start = time.monotonic()
            # `_invoke` と同じく repository の中で走らせる。CI は test を repository の外
            # （`runner.temp`）で走らせるので、そのままでは hook が base と head の commit を引けず、
            # merge の前のレビューの記録の検査が止める。
            result = subprocess.run([sys.executable, "-c", driver], input=payload,
                                    capture_output=True, text=True, env=env, timeout=60,
                                    cwd=str(REPO_ROOT_FOR_TEMPLATES))
        text = result.stdout.strip()
        return time.monotonic() - start, (json.loads(text) if text else None)

    def _fixture(self, **extra):
        return {"files": [self.TARGET], "commits": {"a": {"check_runs": [self.DONE]}}, **extra}

    def test_deadline_starts_before_the_first_lookup(self):
        """3回の事前照会が各1.2秒でも、検査の期限（3秒）を超えたらdenyする。"""
        elapsed, output = self._timed(self._fixture(sleep=1.2), deadline=3)
        self.assertIsNotNone(output, "期限を超えたのに通した")
        self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
        self.assertLess(elapsed, 5.5)

    def test_cold_first_lookup_over_ten_seconds_still_passes(self):
        """しばらく照会しない後の最初のghが11秒かかっても、確認が通れば通す。

        本物の定数で走らせる。実測した遅れは10.4〜10.7秒で、上限が10秒だと
        これだけで確認できないとしてdenyしてしまう。
        """
        with tempfile.TemporaryDirectory() as directory:
            fixture = self._fixture(
                cold_marker=str(Path(directory) / "cold"), cold_sleep=11, **MergePromptTests.DEVELOP)
            elapsed, output = self._timed(fixture)
        self.assertIsNone(output, f"最初の遅れだけで止めた: {output}")
        self.assertGreaterEqual(elapsed, 11)
        self.assertLess(elapsed, guard.CHECK_DEADLINE_SECONDS)

    # `gh pr merge` で期限を持つ検査の数（`_check_coderabbit_review` と `_check_review_coverage`）。
    MERGE_CHECKS_WITH_DEADLINE = 2
    # 期限の外で走る処理（python の起動、log の読み込み、期限を超えた最後の1回の後始末）に残す秒数。
    HOOK_MARGIN_SECONDS = 10

    def _hook_timeout(self):
        """`.claude/settings.json` に登録した、このhookの timeout（秒）。"""
        settings = json.loads(
            (REPO_ROOT_FOR_TEMPLATES / ".claude" / "settings.json").read_text(encoding="utf-8"))
        timeouts = [
            hook["timeout"]
            for group in settings["hooks"]["PreToolUse"]
            for hook in group["hooks"]
            if '"$W" pre gh_metadata_guard;' in hook.get("command", "")
        ]
        self.assertEqual(len(timeouts), 1, timeouts)
        return timeouts[0]

    def test_hook_limits_fit_inside_the_hook_timeout(self):
        """1回の上限は最初の遅れ（約10.7秒）を超える。検査ごとの期限の合計は、hookのtimeoutに収まる。"""
        self.assertGreater(guard.GH_TIMEOUT_SECONDS, 10.7)
        self.assertLessEqual(guard.GH_TIMEOUT_SECONDS, guard.CHECK_DEADLINE_SECONDS)
        self.assertLessEqual(
            guard.CHECK_DEADLINE_SECONDS * self.MERGE_CHECKS_WITH_DEADLINE
            + self.HOOK_MARGIN_SECONDS,
            self._hook_timeout())
        # 全体の期限は、検査ごとの期限の合計より後にあり、余裕を残して hook の timeout に収まる。
        self.assertLessEqual(guard.CHECK_DEADLINE_SECONDS * self.MERGE_CHECKS_WITH_DEADLINE,
                             guard.HOOK_DEADLINE_SECONDS)
        self.assertLessEqual(guard.HOOK_DEADLINE_SECONDS + self.HOOK_MARGIN_SECONDS,
                             self._hook_timeout())

    def test_hook_deadline_ends_several_merges_in_one_command(self):
        """`gh pr merge` が並ぶと、merge をまたいだ合計が全体の期限で切れる。

        gh を1回0.5秒にすると、merge 1つは約4秒で、全体の期限（8秒）の中で通る。3つ並べると
        約12秒かかり、どの検査も検査ごとの期限（10秒）の中に収まるが、全体の期限で deny になって
        終わる。全体の期限を merge ごとに作り直すと、3つとも通ってしまう。merge 1つの側に約4秒の
        余裕を取り、遅い runner で merge 1つが止まらないようにする。
        """
        fixture = self._fixture(sleep=0.5, **MergePromptTests.DEVELOP)
        elapsed, output = self._timed(fixture, deadline=10, timeout=10, hook_deadline=8, merges=1)
        self.assertIsNone(output, f"merge 1つで止めた: {output}")
        elapsed, output = self._timed(fixture, deadline=10, timeout=10, hook_deadline=8, merges=3)
        self.assertIsNotNone(output, "全体の期限を超えたのに通した")
        self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
        reason = output["hookSpecificOutput"]["permissionDecisionReason"]
        # 期限が gh の1回の呼び出しの中で尽きれば TimeoutExpired、CodeRabbit の並列の照会を
        # 待つ間に尽きれば concurrent.futures の TimeoutError になる。どちらでも止まればよい。
        self.assertRegex(reason, "TimeoutExpired|TimeoutError")
        # 同じ command の再実行ではなく、command を分けることを促す。
        self.assertIn("別々の command", reason)
        # 全体の期限（8秒）の後の余裕は、同じ class のほかの時間の test と同じ2.5秒にする。全体の期限が
        # 効かなければ、上の `assertIsNotNone` で落ちるので、余裕を広げても test は弱くならない。
        self.assertLess(elapsed, 10.5)

    def _late_reason(self, call):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            try:
                call()
            except SystemExit:
                pass
        return json.loads(out.getvalue())["hookSpecificOutput"]["permissionDecisionReason"]

    def test_late_hint_is_fixed_text(self):
        """期限切れの文は、検査ごとの期限を持つ検査と持たない検査の2通りで、字のとおりに決まる。

        何を書かないか（何が遅かったかの推測、範囲や PR を分ける手順）を言葉の一覧で確かめる
        のではなく、文そのものを固定する。文を変えるときは、意図した変更としてこの test も変える。
        """
        late = subprocess.TimeoutExpired(["gh"], 1)
        tail = ("1つの command に `gh pr merge`、`gh issue close`、`Done` にする"
                " `gh project item-edit` を並べたときは、全体の期限で切れる。別々の command に"
                "分けて実行する。1つだけでも起きるなら、時間を置いて再実行し、続けて起きるなら"
                "所有者に相談する（#822）。")
        self.assertEqual(
            guard._late_hint(late, check_deadline=True),
            f" 照会が期限の中で終わらなかった（検査の期限は{guard.CHECK_DEADLINE_SECONDS}秒、"
            f"hook の実行全体の期限は{guard.HOOK_DEADLINE_SECONDS}秒、"
            f"gh の1回の上限は{guard.GH_TIMEOUT_SECONDS}秒）。" + tail)
        self.assertEqual(
            guard._late_hint(late),
            f" 照会が期限の中で終わらなかった（hook の実行全体の期限は{guard.HOOK_DEADLINE_SECONDS}秒、"
            f"gh の1回の上限は{guard.GH_TIMEOUT_SECONDS}秒）。" + tail)
        # CodeRabbit の検査で並列の照会を待つ間に期限が尽きると、concurrent.futures の
        # TimeoutError になる。これも同じ文にする。
        self.assertEqual(guard._late_hint(guard.FuturesTimeout(), check_deadline=True),
                         guard._late_hint(late, check_deadline=True))
        self.assertEqual(guard._late_hint(ValueError("x"), check_deadline=True), "")

    def test_deny_reasons_carry_the_late_hint_of_their_check(self):
        """CodeRabbit の検査は検査ごとの期限を持つ文を、close と item-edit の検査は持たない文を使う。

        レビューの記録の検査の文は `test_review_coverage` が見る。
        """
        late = subprocess.TimeoutExpired(["gh"], 1)
        with mock.patch.object(guard, "_gh_json", side_effect=late):
            coderabbit = self._late_reason(lambda: guard._check_coderabbit_review(["7"], None))
        self.assertIn(guard._late_hint(late, check_deadline=True), coderabbit)
        close = self._late_reason(lambda: guard._unverifiable_close(late))
        self.assertIn(guard._late_hint(late), close)

    def test_hook_deadline_does_not_outlive_main(self):
        """`main()` が設定した全体の期限は、終わった後に残らない（同じ process の後の検査を縛らない）。"""
        saved = guard._hook_deadline
        try:
            guard._hook_deadline = None
            with mock.patch.object(guard.hook_input, "read_payload", return_value={}):
                guard.main()
            self.assertIsNone(guard._hook_deadline)
        finally:
            guard._hook_deadline = saved

    def test_one_call_is_cut_by_the_rest_of_the_hook_deadline(self):
        """全体の残りが短いときに始めた gh は、1回の上限ではなく、全体の残りで切れる。

        検査の期限を渡さない呼び出し（`gh issue close` と `gh project item-edit` の検査）も同じである。
        """
        seen = []

        def fake_run(command, **kwargs):
            seen.append(kwargs["timeout"])
            return subprocess.CompletedProcess(command, 0, "{}", "")

        saved = guard._hook_deadline
        try:
            with mock.patch.object(guard.subprocess, "run", side_effect=fake_run):
                guard._hook_deadline = time.monotonic() + 2
                guard._gh_json(["api", "x"])
                guard._gh_json(["api", "x"], time.monotonic() + 100)
                self.assertLessEqual(guard._check_deadline(), guard._hook_deadline)
                guard._hook_deadline = time.monotonic() - 1
                with self.assertRaises(subprocess.TimeoutExpired):
                    guard._gh_json(["api", "x"])
        finally:
            guard._hook_deadline = saved
        self.assertEqual(len(seen), 2, seen)
        for timeout in seen:
            self.assertLessEqual(timeout, 2)
            self.assertLess(timeout, guard.GH_TIMEOUT_SECONDS)

    def test_running_workers_end_by_the_deadline(self):
        """commit照会が期限を超えて走り続けても、processは期限の直後に終わる。"""
        elapsed, output = self._timed(self._fixture(sleep_commits=6), deadline=2)
        self.assertIsNotNone(output)
        self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
        self.assertLess(elapsed, 4.5)


class AcceptanceCriteriaCloseGateTests(unittest.TestCase):
    """受け入れ条件に未チェックが残るIssueをcloseさせない。"""

    CLOSE = "gh issue close 9"
    # close と item-edit の検査だけが出す文（`_unverifiable_close`）。「確認できないまま通さない」は
    # merge の前の検査も出すので、そちらで見ない。
    UNVERIFIABLE = "受け入れ条件を満たしているかを確認できなかった"
    DONE_EDIT = ("gh project item-edit --id PVTI_x --project-id P --field-id F"
                 " --single-select-option-id 98236657")
    OPEN_BODY = "## 背景\nb\n\n## 受け入れ条件\n\n- [x] 済み\n- [ ] 残り1\n- [ ]\n\n## 検証\n- [ ] 範囲外\n"
    DONE_BODY = "## 受け入れ条件\n\n- [x] 済み\n- [X] これも\n\n## 検証\n- [ ] 範囲外\n"

    def _run(self, fixture, command, environment=None):
        return _invoke(
            GH_GUARD, command,
            environment={"DESKCAT_TEST_GH": json.dumps(fixture), **(environment or {})},
        )

    def assertDenied(self, fixture, command, *contains, **kwargs):
        code, output = self._run(fixture, command, **kwargs)
        self.assertEqual(code, 0)
        self.assertIsNotNone(output, "通してしまった")
        self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
        for text in contains:
            self.assertIn(text, _reason(output))

    def assertAllowed(self, fixture, command):
        code, output = self._run(fixture, command)
        self.assertEqual(code, 0)
        self.assertIsNone(output, f"止めてしまった: {output}")

    def _issue(self, body, number=9):
        return {"issue": {"number": number, "body": body}}

    def _item(self, typename="Issue", body="", state="OPEN", number=9):
        content = {"__typename": typename}
        if typename == "Issue":
            content.update(number=number, body=body, state=state)
        return {"item": {"content": content}}

    def test_close_with_unchecked_items_is_denied_and_lists_them(self):
        self.assertDenied(
            self._issue(self.OPEN_BODY), self.CLOSE,
            "#9", "2件", "`残り1`", "`（空の項目）`",
        )

    def test_unchecked_items_outside_the_section_are_not_counted(self):
        code, output = self._run(self._issue(self.OPEN_BODY), self.CLOSE)
        self.assertNotIn("範囲外", _reason(output))

    def test_close_with_all_checked_is_allowed(self):
        self.assertAllowed(self._issue(self.DONE_BODY), self.CLOSE)

    def test_misplaced_repo_option_does_not_hide_close_or_done(self):
        """**`-R` の置き方で close と `Done` の検査が抜けない**。

        受け入れ条件が未チェックの Issue で、下の形の close と `Done` を止める。
        """
        issue, item = self._issue(self.OPEN_BODY), self._item(body=self.OPEN_BODY)
        for fixture, command in (
            (issue, "gh -Ro/r issue close 9"),
            (issue, "gh issue -R o/r close 9"),
            (item, "gh -Ro/r " + self.DONE_EDIT[3:]),
            (item, "gh project --format json " + self.DONE_EDIT[11:]),
        ):
            with self.subTest(command=command):
                self.assertDenied(fixture, command, "読めない option")

    def test_issue_without_the_section_is_denied(self):
        self.assertDenied(
            self._issue("## 背景\n- [x] a\n"), self.CLOSE, "受け入れ条件`の節が無く",
        )

    def test_section_ends_at_the_next_level2_heading_only(self):
        body = "## 受け入れ条件\n- [x] a\n### 補足\n- [ ] 下位見出しの中\n## 検証\n"
        self.assertDenied(self._issue(body), self.CLOSE, "下位見出しの中")

    def test_heading_variants_start_the_section(self):
        """実例: `## この Issue の受け入れ条件・成果物`、`### 測定可能な受け入れ条件`。"""
        for heading in ("## この Issue の受け入れ条件・成果物", "### 測定可能な受け入れ条件"):
            body = f"## 背景\n- [ ] 範囲外\n\n{heading}\n- [x] 済み\n- [ ] 残り\n"
            with self.subTest(heading=heading):
                self.assertDenied(self._issue(body), self.CLOSE, "`残り`")
                self.assertAllowed(
                    self._issue(body.replace("- [ ] 残り", "- [x] 残り")), self.CLOSE
                )

    def test_level3_section_ends_at_a_level2_heading(self):
        body = "### 測定可能な受け入れ条件\n- [x] a\n## 検証\n- [ ] 範囲外\n"
        self.assertAllowed(self._issue(body), self.CLOSE)

    def test_not_planned_with_a_comment_is_allowed(self):
        for command in (
            "gh issue close 9 --reason 'not planned' --comment 方針",
            "gh issue close 9 -r 'not planned' -c 方針",
        ):
            with self.subTest(command=command):
                self.assertAllowed(self._issue(self.OPEN_BODY), command)

    def test_not_planned_without_a_comment_is_denied(self):
        for command in (
            "gh issue close 9 --reason 'not planned'",
            "gh issue close 9 -r 'not planned' -c ''",
            "gh issue close 9 --reason completed -c 方針",
            "gh issue close 9 -c 方針",
        ):
            with self.subTest(command=command):
                self.assertDenied(self._issue(self.OPEN_BODY), command, "未チェック")

    def test_done_is_not_exempted_by_not_planned(self):
        self.assertDenied(self._item(body=self.OPEN_BODY), self.DONE_EDIT, "未チェック")

    def test_options_and_repo_do_not_hide_the_issue(self):
        for command in (
            "gh issue close 9 --reason completed -c done",
            "gh --repo o/r issue close 9",
            "gh issue close -R o/r https://github.com/o/r/issues/9",
        ):
            with self.subTest(command=command):
                self.assertDenied(self._issue(self.OPEN_BODY), command, "未チェック")

    def test_done_on_an_issue_item_with_unchecked_items_is_denied(self):
        self.assertDenied(
            self._item(body=self.OPEN_BODY), self.DONE_EDIT, "#9", "`残り1`",
        )

    def test_done_on_an_issue_item_with_all_checked_is_allowed(self):
        self.assertAllowed(self._item(body=self.DONE_BODY), self.DONE_EDIT)

    def test_done_on_an_issue_item_without_the_section_is_denied(self):
        self.assertDenied(self._item(body="本文"), self.DONE_EDIT, "節が無く")

    def test_done_on_a_pull_request_item_is_allowed(self):
        self.assertAllowed(self._item("PullRequest"), self.DONE_EDIT)

    def test_done_on_a_draft_issue_item_is_allowed(self):
        self.assertAllowed(self._item("DraftIssue"), self.DONE_EDIT)

    def test_done_on_an_already_closed_issue_is_allowed(self):
        """`Done`が閉じるものが無い。boardの同期を止めない。"""
        self.assertAllowed(self._item(body=self.OPEN_BODY, state="CLOSED"), self.DONE_EDIT)

    def test_other_status_changes_are_allowed(self):
        """`Done`以外のStatusと、Status以外のfieldは、gh失敗でも見ない。"""
        for command in (
            "gh project item-edit --id I --project-id P --field-id F"
            " --single-select-option-id 47fc9ee4",
            "gh project item-edit --id I --project-id P --field-id F --date 2026-11-02",
        ):
            with self.subTest(command=command):
                self.assertAllowed({"fail": True}, command)

    def test_gh_failure_is_denied(self):
        for command in (self.CLOSE, self.DONE_EDIT):
            with self.subTest(command=command):
                self.assertDenied({"fail": True}, command, self.UNVERIFIABLE)

    def test_unreadable_responses_are_denied(self):
        self.assertDenied({"issue": {"number": 9}}, self.CLOSE, self.UNVERIFIABLE)
        self.assertDenied({"item": None}, self.DONE_EDIT, self.UNVERIFIABLE)
        self.assertDenied(
            {"item": {"content": None}}, self.DONE_EDIT, self.UNVERIFIABLE
        )

    def test_unexpected_error_in_the_close_checks_blocks(self):
        """予想しない例外（本文が文字列でなく AttributeError）でも、exit 2 で止める。

        exit 1 で終わると、Claude Code は tool を止めず、受け入れ条件を確かめないまま閉じてしまう。
        """
        for command, fixture in (
            (self.CLOSE, {"issue": {"number": 9, "body": ["x"]}}),
            (self.DONE_EDIT, self._item(body=["x"])),
        ):
            with self.subTest(command=command):
                code, output = self._run(fixture, command)
                self.assertEqual(code, 2)
                self.assertIsNone(output)

    def test_close_after_a_semicolon_is_checked(self):
        """`cd x; gh issue close` の形でも close の検査が掛かる。"""
        self.assertDenied(
            self._issue(self.OPEN_BODY), "cd /x; " + self.CLOSE, "#9", "2件"
        )

    def test_unexpected_error_in_the_create_checks_blocks(self):
        """create の検査の予想しない例外でも、exit 2 で止める。

        UTF-8 でない `--body-file` は `UnicodeDecodeError` になる。exit 1 で終わると通ってしまう。
        """
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory, "body.md")
            body.write_bytes(b"\xff\xfe")
            command = f"gh pr create --project deskcat --base develop --title x --body-file {body}"
            code, output = self._run({}, command)
        self.assertEqual(code, 2)
        self.assertIsNone(output)

    def test_missing_selector_or_item_id_is_denied(self):
        self.assertDenied(self._issue(self.DONE_BODY), "gh issue close", "確認できない")
        self.assertDenied(
            self._item(body=self.DONE_BODY),
            "gh project item-edit --project-id P --single-select-option-id 98236657",
            "確認できない",
        )

    def test_skip_environment_does_not_disable_this_check(self):
        for command, fixture in (
            (self.CLOSE, self._issue(self.OPEN_BODY)),
            (self.DONE_EDIT, self._item(body=self.OPEN_BODY)),
        ):
            with self.subTest(command=command):
                self.assertDenied(
                    fixture, command, "未チェック",
                    environment={"DESKCAT_SKIP_GH_GUARD": "1"},
                )

    def test_help_is_not_checked(self):
        for command in (
            "gh issue close --help",
            "gh issue close -h",
            "gh issue close 9 --help",
            self.DONE_EDIT + " --help",
            "gh project item-edit -h",
        ):
            with self.subTest(command=command):
                self.assertAllowed({"fail": True}, command)

    def test_help_as_an_option_value_is_checked(self):
        """値を取る option の直後の `--help`／`-h` で、close と item-edit の検査が抜けない。"""
        for command in (
            "gh issue close 9 --comment --help",
            "gh issue close 9 -c -h",
            self.DONE_EDIT + " --text --help",
            "gh project item-edit --id --help --project-id P --field-id F"
            " --single-select-option-id 98236657",
        ):
            with self.subTest(command=command):
                self.assertDenied({"fail": True}, command, self.UNVERIFIABLE)


class BranchBaseGuardTests(unittest.TestCase):
    """branchの基点を見るhookのtest。fixture repositoryへ実際にfetchさせる。"""

    def setUp(self):
        self.directory = tempfile.mkdtemp()
        self.addCleanup(guards.remove_tree, Path(self.directory))
        root = self.directory
        _git(root, "init", "--quiet", ".")
        (Path(root) / "note.md").write_text("最初\n", encoding="utf-8")
        _git(root, "add", "note.md")
        _git(root, "commit", "--quiet", "-m", "first")
        self.old = _git(root, "rev-parse", "HEAD").strip()
        (Path(root) / "note.md").write_text("最初\n進んだ\n", encoding="utf-8")
        _git(root, "commit", "--quiet", "-am", "second")
        # 自分自身をoriginにする。networkへ出ずに`git fetch origin`を成立させる。
        _git(root, "branch", "--force", "trunk", "HEAD")
        _git(root, "remote", "add", "origin", root)
        _git(
            root, "config", "remote.origin.fetch",
            "+refs/heads/trunk:refs/remotes/origin/develop",
        )
        _git(root, "fetch", "--quiet", "origin")

    def _at_old_base(self):
        _git(self.directory, "checkout", "--quiet", "-B", "work", self.old)

    def _at_trunk(self):
        _git(self.directory, "checkout", "--quiet", "-B", "work", "trunk")

    def assertDenied(self, command):
        code, output = _invoke(BASE_GUARD, command, cwd=self.directory)
        self.assertEqual(code, 0, command)
        self.assertIsNotNone(output, f"通してしまった: {command}")
        self.assertIn("遅れている", _reason(output))

    def assertAllowed(self, command):
        code, output = _invoke(BASE_GUARD, command, cwd=self.directory)
        self.assertEqual(code, 0, command)
        self.assertIsNone(output, f"止めてしまった: {command}")

    def test_stale_base_is_denied(self):
        """遅れた基点からのbranch作成を止める。`switch -c`と絶対pathも同じに扱う。"""
        self._at_old_base()
        for command in (
            "git checkout -b chore/1-x",
            "git switch -c chore/1-x",
            "git switch --create chore/1-x",
            "/usr/bin/git checkout -b chore/1-x",
        ):
            with self.subTest(command=command):
                self.assertDenied(command)

    def test_separator_does_not_look_like_a_start_point(self):
        """`git checkout -b x && echo done`の`echo`を基点と読まない。

        基点を明示したものと誤って読むと、検査を飛ばしてしまう。
        """
        self._at_old_base()
        self.assertDenied("git checkout -b chore/1-x && echo done")

    def test_creation_on_a_later_line_is_denied(self):
        """複数行commandの2行目のbranch作成を止める。"""
        self._at_old_base()
        for command in (
            "git fetch origin\ngit checkout -b chore/1-x",
            "git status\ngit switch -c chore/1-x",
            "cat note.md\n\n  git checkout -b chore/1-x",
        ):
            with self.subTest(command=command):
                self.assertDenied(command)

    def test_creation_written_in_a_heredoc_body_is_allowed(self):
        """heredocのbodyの`git checkout -b`では止めない。**実行されない。**"""
        self._at_old_base()
        self.assertAllowed(
            "cat > note.md <<'EOF'\ngit checkout -b chore/1-x\nEOF\n"
        )

    def test_global_options_do_not_hide_the_creation(self):
        """**global optionでbranch作成の検査が抜けない**。

        `args[:2]`で位置から読むと、`git -C . checkout -b`と
        `git --no-pager checkout -b`が検査を素通りする。
        """
        self._at_old_base()
        for command in (
            "git -C . checkout -b chore/1-x",
            "git --no-pager checkout -b chore/1-x",
            "git -c user.name=x switch -c chore/1-x",
        ):
            with self.subTest(command=command):
                self.assertDenied(command)

    def test_current_base_is_allowed(self):
        """基点が`origin/develop`と一致していれば通す。"""
        self._at_trunk()
        self.assertAllowed("git checkout -b chore/1-x")

    def test_explicit_start_point_is_respected(self):
        """基点を明示しているなら、作成者が選んだものとして通す。"""
        self._at_old_base()
        self.assertAllowed("git checkout -b chore/1-x origin/develop")

    def test_hotfix_branch_is_out_of_scope(self):
        """`hotfix/`は`main`から作るのが正しい。"""
        self._at_old_base()
        self.assertAllowed("git checkout -b hotfix/1-x")

    def test_unrelated_git_commands_are_allowed(self):
        """branchを作らない操作は見ない。`git branch`もcheckoutを伴わない。"""
        self._at_old_base()
        for command in ("git status", "git branch chore/1-x", "git checkout trunk"):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_skip_environment_disables_the_guard(self):
        """逃げ道が効く。"""
        self._at_old_base()
        code, output = _invoke(
            BASE_GUARD, "git checkout -b chore/1-x", cwd=self.directory,
            environment={"DESKCAT_SKIP_BASE_GUARD": "1"},
        )
        self.assertEqual(code, 0)
        self.assertIsNone(output)


TOP_CHECKOUT_GUARD = str(SCRIPTS_ROOT / "hooks" / "top_checkout_guard.py")


class TopCheckoutGuardTests(unittest.TestCase):
    """hook を走らせる上の checkout が `origin/develop` と違うときに gh の書き込みを止める hook の test。

    hook は自分の file の置き場所（`__file__`）で照らす checkout を決める。fixture repository へ
    `scripts/` を複製し、**複製した hook を起動する。**cwd は別の linked worktree に置き、作業している
    worktree の HEAD と取り違えないことも同時に確かめる。
    """

    def setUp(self):
        self.directory = tempfile.mkdtemp()
        self.addCleanup(guards.remove_tree, Path(self.directory))
        self.top = str(Path(self.directory) / "top")
        root = self.top
        os.mkdir(root)
        _git(root, "init", "--quiet", ".")
        (Path(root) / "note.md").write_text("最初\n", encoding="utf-8")
        _git(root, "add", "note.md")
        _git(root, "commit", "--quiet", "-m", "first")
        self.old = _git(root, "rev-parse", "HEAD").strip()
        (Path(root) / "note.md").write_text("最初\n進んだ\n", encoding="utf-8")
        _git(root, "commit", "--quiet", "-am", "second")
        _git(root, "branch", "--force", "trunk", "HEAD")
        _git(root, "remote", "add", "origin", root)
        _git(root, "config", "remote.origin.fetch", "+refs/heads/trunk:refs/remotes/origin/develop")
        _git(root, "fetch", "--quiet", "origin")
        # hook は追跡の外の file として置く。HEAD を動かしても消えない。
        shutil.copytree(SCRIPTS_ROOT, Path(root) / "scripts",
                        ignore=shutil.ignore_patterns("__pycache__"))
        (Path(root) / ".git" / "info" / "exclude").write_text("scripts/\n", encoding="utf-8")
        self.hook = str(Path(root) / "scripts" / "hooks" / "top_checkout_guard.py")
        # 作業している worktree。HEAD は trunk と違う branch にする。
        self.work = str(Path(self.directory) / "work")
        _git(root, "worktree", "add", "--quiet", "-b", "feature", self.work, self.old)

    def _top_at(self, start):
        _git(self.top, "checkout", "--quiet", "-B", "develop", start)

    def _run(self, command, hook=None):
        code, output = _invoke(hook or self.hook, command, cwd=self.work)
        self.assertEqual(code, 0, command)
        return output

    def assertDecision(self, command, decision, hook=None):
        output = self._run(command, hook)
        self.assertIsNotNone(output, f"通してしまった: {command}")
        self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], decision, command)
        return _reason(output)

    def assertAllowed(self, command, hook=None):
        self.assertIsNone(self._run(command, hook), f"止めてしまった: {command}")

    WRITES = (
        "gh pr merge 5 --squash",
        "gh issue comment 5 --body x",
        "gh pr comment 5 --body x",
        "gh pr review 5 --approve",
        "gh issue edit 5 --title x",
        "gh pr edit 5 --body x",
        "gh issue create --title x --body y",
        "gh pr new --title x --body y",
        "gh issue close 5",
        "gh project item-edit --id x",
        "gh -R owner/repo pr merge 5",
        "cd x && gh pr merge 5",
        "git status\ngh issue comment 5 --body x",
        "gh --hostname github.com pr merge 5",
        # `gh` の綴りが command の文字列に無くても、bash は gh として実行する。
        '"g"h pr merge 5',
        'g""h issue comment 5 --body x',
    )

    def test_stale_checkout_denies_writes(self):
        """上の checkout が `origin/develop` より遅れていれば、書き込みを止め、進めるよう知らせる。"""
        self._top_at(self.old)
        for command in self.WRITES:
            with self.subTest(command=command):
                reason = self.assertDecision(command, "deny")
                self.assertIn("merge --ff-only origin/develop", reason)
                self.assertIn(self.old[:12], reason)

    def test_stale_checkout_asks_for_other_gh_calls(self):
        """書き込みと見分けていない gh の呼び出しは ask にする。読みと書きをこの hook で区別しない。"""
        self._top_at(self.old)
        for command in (
            "gh pr view 5",
            "gh api repos/o/r/issues/5",
            "gh api -X PATCH repos/o/r/issues/5 -f state=closed",
            "gh label create x",
        ):
            with self.subTest(command=command):
                self.assertDecision(command, "ask")

    def test_same_checkout_allows_gh(self):
        """上の checkout の HEAD が `origin/develop` と同じなら、書き込みも止めない。

        cwd の worktree は `origin/develop` と違う branch にあり、そちらは照らさない。
        """
        self._top_at("trunk")
        for command in self.WRITES + ("gh pr view 5",):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_detached_head_at_trunk_is_allowed(self):
        """branch の名前は見ず、SHA だけを比べる。"""
        _git(self.top, "checkout", "--quiet", "--detach", "trunk")
        self.assertAllowed("gh pr merge 5")

    def test_other_branch_and_ahead_are_denied(self):
        """意図して別の branch にある場合も、`origin/develop` より進んでいる場合も止める。

        fast-forward ではそろわない（進んでいる）か、別の branch を動かしてしまう（別の branch・
        detached）ので、`merge --ff-only` を示さず、PM に知らせるよう書く。
        """
        cases = (
            ("別の branch の祖先", lambda: _git(self.top, "checkout", "--quiet", "-B", "main", self.old)),
            ("detached HEAD", lambda: _git(self.top, "checkout", "--quiet", "--detach", self.old)),
            ("develop で進んでいる", self._top_ahead),
        )
        for name, arrange in cases:
            with self.subTest(case=name):
                arrange()
                reason = self.assertDecision("gh pr merge 5", "deny")
                self.assertNotIn("merge --ff-only", reason)
                self.assertIn("PM に知らせる", reason)

    def _top_ahead(self):
        self._top_at("trunk")
        (Path(self.top) / "note.md").write_text("先へ\n", encoding="utf-8")
        _git(self.top, "commit", "--quiet", "-am", "ahead")

    def test_unexpected_error_blocks(self):
        """書き込みの組を借りる module が壊れていても、exit 1 で通さず exit 2 で止める。"""
        self._top_at(self.old)
        (Path(self.top) / "scripts" / "hooks" / "gh_metadata_guard.py").write_text(
            "raise ImportError('壊れた')\n", encoding="utf-8")
        code, output = _invoke(self.hook, "gh pr merge 5", cwd=self.work)
        self.assertEqual(code, 2)
        self.assertIsNone(output)

    def test_without_gh_nothing_is_checked(self):
        """gh の呼び出しが無ければ、遅れていても止めない。heredoc の body の gh も呼び出しではない。

        guard が走れたときの話である。guard が無いか走れないときは、起動の行がすべての Bash に ask を返す。
        """
        self._top_at(self.old)
        for command in (
            "git status",
            f"git -C {self.top} merge --ff-only origin/develop",
            "echo gh pr merge 5",
            "cat > note.md <<'EOF'\ngh pr merge 5\nEOF\n",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_missing_trunk_asks(self):
        """`origin/develop` を照らせないときは、書き込みも読みも ask にする。fetch はしない。"""
        self._top_at("trunk")
        _git(self.top, "update-ref", "-d", "refs/remotes/origin/develop")
        for command in ("gh pr merge 5", "gh pr view 5"):
            with self.subTest(command=command):
                reason = self.assertDecision(command, "ask")
                self.assertIn("照らせない", reason)
                self.assertIn("ref が無い", reason)
        self.assertEqual(
            _git(self.top, "for-each-ref", "refs/remotes/origin/develop").strip(), "",
            "hook が fetch した",
        )

    def test_inherited_git_location_variables_are_ignored(self):
        """読み先を変える環境変数が別の repository を指していても、上の checkout の HEAD で決める。

        別の repository は HEAD と `origin/develop` が同じにしてある。変数が効くと、遅れた上の checkout を
        「同じ」と読んで通してしまう。
        """
        other = str(Path(self.directory) / "other")
        os.mkdir(other)
        _git(other, "init", "--quiet", ".")
        (Path(other) / "a.md").write_text("a\n", encoding="utf-8")
        _git(other, "add", "a.md")
        _git(other, "commit", "--quiet", "-m", "other")
        _git(other, "update-ref", "refs/remotes/origin/develop", "HEAD")
        self._top_at(self.old)
        git_dir = str(Path(other) / ".git")
        for environment in (
            {"GIT_DIR": git_dir},
            {"GIT_DIR": git_dir, "GIT_WORK_TREE": other},
            {"GIT_COMMON_DIR": git_dir},
            {"GIT_DIR": git_dir, "GIT_INDEX_FILE": str(Path(git_dir) / "index"),
             "GIT_OBJECT_DIRECTORY": str(Path(git_dir) / "objects")},
        ):
            with self.subTest(environment=sorted(environment)):
                code, output = _invoke(self.hook, "gh pr merge 5", cwd=self.work, environment=environment)
                self.assertEqual(code, 0)
                self.assertIsNotNone(output, "別の repository を読んで通してしまった")
                self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
                self.assertIn(self.old[:12], _reason(output))

    def test_hook_in_linked_worktree_is_not_checked(self):
        """hook が linked worktree の版で走るときは照らさない。worktree の HEAD は作業の branch である。

        同じ command の git の fetch は、照らさなくても deny にする（docstring の5）。
        """
        self._top_at("trunk")
        shutil.copytree(Path(self.top) / "scripts", Path(self.work) / "scripts",
                        ignore=shutil.ignore_patterns("__pycache__"))
        hook = str(Path(self.work) / "scripts" / "hooks" / "top_checkout_guard.py")
        self.assertAllowed("gh pr merge 5", hook=hook)

    def test_registered_in_settings(self):
        """`.claude/settings.json` の Bash の PreToolUse に登録してある。"""
        self.assertTrue(self._launch_line())

    def _launch_line(self, script="top_checkout_guard.py"):
        settings = json.loads(
            (REPO_ROOT_FOR_TEMPLATES / ".claude" / "settings.json").read_text(encoding="utf-8"))
        commands = [hook["command"] for entry in settings["hooks"]["PreToolUse"]
                    if entry["matcher"] == "Bash" for hook in entry["hooks"]
                    if f"scripts/hooks/{script}" in hook["command"]]
        self.assertEqual(len(commands), 1)
        return commands[0]

    def _launch(self, project_dir, cwd, command="gh pr view 5", script="top_checkout_guard.py",
                path=None):
        """settings の起動の行を bash で走らせ、`(exit code, 標準出力)` を返す。"""
        env = {key: value for key, value in os.environ.items()
               if key != "CLAUDE_PROJECT_DIR" and not key.startswith("GIT_")}
        if project_dir is not None:
            env["CLAUDE_PROJECT_DIR"] = project_dir
        if path is not None:
            env["PATH"] = path
        env["GIT_CEILING_DIRECTORIES"] = self.directory
        result = subprocess.run(
            [shutil.which("bash"), "-c", self._launch_line(script)], cwd=cwd, env=env,
            input=json.dumps({"tool_name": "Bash", "tool_input": {"command": command}}),
            capture_output=True, text=True, encoding="utf-8", timeout=60,
        )
        return result.returncode, result.stdout.strip()

    def _without_python(self):
        """git だけを置いた PATH。python3 が無い端末を作る。"""
        bin_dir = Path(self.directory) / "gitonly"
        bin_dir.mkdir(exist_ok=True)
        if not (bin_dir / "git").exists():
            (bin_dir / "git").symlink_to(shutil.which("git"))
        return str(bin_dir)

    def test_launch_line_runs_guard_when_present(self):
        """上の checkout に guard があれば、その判定をそのまま返す。"""
        self._top_at("trunk")
        self.assertEqual(self._launch(self.top, self.work), (0, ""))
        self._top_at(self.old)
        code, output = self._launch(self.top, self.work, "gh pr merge 5")
        self.assertEqual(code, 0)
        self.assertEqual(json.loads(output)["hookSpecificOutput"]["permissionDecision"], "deny")

    LAUNCH_COMMANDS = ("gh pr merge 5", "git status", "git -C top merge --ff-only origin/develop",
                       '"g"h pr merge 5')

    def assertLaunchAsks(self, result):
        code, output = result
        self.assertEqual(code, 0)
        decision = json.loads(output)["hookSpecificOutput"]
        self.assertEqual(decision["permissionDecision"], "ask")
        self.assertIn("top_checkout_guard.py", decision["permissionDecisionReason"])
        self.assertIn("origin/develop にそろえて", decision["permissionDecisionReason"])
        self.assertIn("PM に知らせる", decision["permissionDecisionReason"])
        self.assertNotIn("merge --ff-only", decision["permissionDecisionReason"])

    def test_launch_line_asks_when_guard_unavailable(self):
        """guard が無い、`$R` が空、python3 が無いときは、command を読まずに ask を返す。

        guard が入る前の branch に切り替えた上の checkout、`$CLAUDE_PROJECT_DIR` が無く git も失敗する
        （作業ツリーの外の cwd）場合、python3 の無い PATH。gh の有無で分けない。
        """
        bare = str(Path(self.directory) / "bare")
        os.mkdir(bare)
        self._top_at("trunk")
        for name, project_dir, cwd, path in (
            ("guard の無い上の checkout", bare, bare, None),
            ("git が失敗する", None, bare, None),
            ("python3 が無い", self.top, self.work, self._without_python()),
        ):
            for command in self.LAUNCH_COMMANDS:
                with self.subTest(case=name, command=command):
                    self.assertLaunchAsks(self._launch(project_dir, cwd, command, path=path))

    def test_publication_line_blocks_first(self):
        """`$R` が空のときと python3 が無いときは、publication guard の起動の行が exit 2 で止める。

        top_checkout_guard の起動の行の ask より、こちらの exit 2 が効く。
        """
        bare = str(Path(self.directory) / "bare")
        os.mkdir(bare)
        for name, project_dir, cwd, path in (
            ("git が失敗する", None, bare, None),
            ("python3 が無い", self.top, self.work, self._without_python()),
        ):
            with self.subTest(case=name):
                self.assertEqual(
                    self._launch(project_dir, cwd, script="publication_guard_hook.py", path=path)[0], 2)

    def test_launch_line_asks_when_guard_fails(self):
        """guard が 0 と 2 以外で終わったら、標準出力を捨てて ask を返す。"""
        self._top_at("trunk")
        for body in ("raise SystemExit(1)\n", "print('{}')\nraise SystemExit(1)\n"):
            Path(self.hook).write_text(body, encoding="utf-8")
            for command in self.LAUNCH_COMMANDS:
                with self.subTest(body=body, command=command):
                    self.assertLaunchAsks(self._launch(self.top, self.work, command))

    def test_launch_line_keeps_guard_block(self):
        """guard が自分で exit 2 を返したら、gh の語が無い command でも exit 2 のまま返す。"""
        self._top_at("trunk")
        Path(self.hook).write_text("raise SystemExit(2)\n", encoding="utf-8")
        for command in self.LAUNCH_COMMANDS:
            with self.subTest(command=command):
                self.assertEqual(self._launch(self.top, self.work, command)[0], 2)

    def test_non_gh_command_returns_before_git(self):
        """gh を含まない command は、git を呼ぶ前に 0 で抜ける。

        git が失敗しても、すべての Bash が止まる経路は無い。起動の行が ask を返す故障の場合は除く
        （dontAsk では Bash がすべて止まる）。gh を含む command は、同じ状態で照らせないとして ask になる
        （git が実際に失敗していることの確かめ）。
        """
        self._top_at(self.old)
        fake = Path(self.directory) / "fakebin"
        fake.mkdir()
        (fake / "git").write_text("#!/bin/sh\nexit 128\n", encoding="utf-8")
        (fake / "git").chmod(0o755)
        environment = {"PATH": f"{fake}{os.pathsep}{os.environ['PATH']}"}
        for command in ("git status", "ls"):
            with self.subTest(command=command):
                self.assertEqual(
                    _invoke(self.hook, command, cwd=self.work, environment=environment), (0, None))
        code, output = _invoke(self.hook, "gh pr view 5", cwd=self.work, environment=environment)
        self.assertEqual(code, 0)
        self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "ask")
        self.assertIn("照らせない", _reason(output))

    def test_fetch_in_same_command_is_denied(self):
        """同じ command の中に git の fetch と gh があれば、HEAD が同じでも deny にし、分けさせる。

        hook は fetch の前の ref で照らす。git の option は読み解かず、git の呼び出しの引数の語だけを見る。
        """
        self._top_at("trunk")
        for command in (
            "git fetch origin && gh issue edit 5 --title x",
            "git -C x pull --ff-only; gh pr merge 5",
            "git remote update\ngh pr view 5",
            "git push origin develop && gh pr merge 5",
        ):
            with self.subTest(command=command):
                self.assertIn("fetch と gh を別の Bash", self.assertDecision(command, "deny"))
        for command in ("git status && gh pr view 5", "git fetch origin", "echo fetch; gh pr view 5"):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_remedy_on_git_failure_does_not_guess_state(self):
        """そろえ方を決める途中で git が失敗したら、detached HEAD などと推して書かない。"""
        class FailingGit:
            def run(self, *args, check=True):
                raise top_checkout_guard.GitError("git symbolic-ref: 終了コード 128（壊れた）")

        reason = top_checkout_guard._remedy("a" * 40, "b" * 40, FailingGit())
        self.assertNotIn("detached", reason)
        self.assertNotIn("merge --ff-only", reason)
        self.assertIn("そろえ方を決められなかった", reason)
        self.assertIn("終了コード 128", reason)
        self.assertIn("PM に知らせる", reason)

    def test_remedy_quotes_checkout_path(self):
        """理由の文が示す `merge --ff-only` の path を引用する。空白を含む path でも別の dir を指さない。"""
        class BehindGit:
            def run(self, *args, check=True):
                return "develop" if args[0] == "symbolic-ref" else ""

        with mock.patch.object(top_checkout_guard, "CHECKOUT_ROOT", Path("/tmp/a b")):
            reason = top_checkout_guard._remedy("a" * 40, "b" * 40, BehindGit())
        self.assertIn("`git -C '/tmp/a b' merge --ff-only origin/develop`", reason)


WORKTREE_GUARD = str(SCRIPTS_ROOT / "hooks" / "worktree_guard.py")


class WorktreeGuardTests(unittest.TestCase):
    """未commitの変更を失うgit操作を見るhookのtest。

    **fixture repositoryを実際に汚してから判定させる。**このhookは字句だけでは
    決まらず、`git status`の結果で向きが変わる。**汚れていないtreeで止めないことも、
    汚れたtreeで止めることと同じだけ見る必要がある**（止めすぎるhookは無効化される）。
    """

    def setUp(self):
        self.directory = tempfile.mkdtemp()
        self.addCleanup(guards.remove_tree, Path(self.directory))
        root = Path(self.directory)
        _git(self.directory, "init", "--quiet", ".")
        (root / "note.md").write_text("最初\n", encoding="utf-8")
        (root / "pages").mkdir()
        (root / "pages" / "assets-manifest.json").write_text("{}\n", encoding="utf-8")
        _git(self.directory, "add", "note.md", "pages/assets-manifest.json")
        _git(self.directory, "commit", "--quiet", "-m", "first")
        _git(self.directory, "branch", "pages")

    def _dirty_note(self):
        (Path(self.directory) / "note.md").write_text("書き換えた\n", encoding="utf-8")

    def _dirty_manifest(self):
        (Path(self.directory) / "pages" / "assets-manifest.json").write_text(
            '{"Assets": []}\n', encoding="utf-8"
        )

    def assertAsked(self, command, *, cwd=None, contains=None):
        code, output = _invoke(WORKTREE_GUARD, command, cwd=cwd or self.directory)
        self.assertEqual(code, 0, command)
        self.assertIsNotNone(output, f"通してしまった: {command}")
        self.assertEqual(
            output["hookSpecificOutput"]["permissionDecision"], "ask", command
        )
        if contains:
            self.assertIn(contains, _reason(output))

    def assertAllowed(self, command, *, cwd=None):
        code, output = _invoke(WORKTREE_GUARD, command, cwd=cwd or self.directory)
        self.assertEqual(code, 0, command)
        self.assertIsNone(output, f"止めてしまった: {command}")

    def test_reset_hard_with_a_dirty_tree_is_asked(self):
        """`git reset --hard`は作業tree全体を捨てる。"""
        self._dirty_note()
        for command in (
            "git reset --hard",
            "git reset --hard HEAD",
            "git reset --har",
            "/usr/bin/git reset --hard",
            "git -C . reset --hard",
        ):
            with self.subTest(command=command):
                self.assertAsked(command)

    def test_global_options_do_not_hide_the_subcommand(self):
        """**subcommandの前のglobal optionで素通りしない**。

        `command_line.skip_global_options`が`-C`しか知らないと、
        `git --no-pager reset --hard`と`git -c key=value reset --hard`は
        `remaining[0]`がoptionになり、**検査ごと素通りする。**
        """
        self._dirty_note()
        for command in (
            "git --no-pager reset --hard",
            "git -c user.name=x reset --hard",
            "git -c user.name=x -c user.email=y@z reset --hard",
            "git --literal-pathspecs clean -fd",
            "git --no-pager checkout -- note.md",
        ):
            with self.subTest(command=command):
                self.assertAsked(command)

    def test_a_dirty_tree_in_another_repository_is_seen(self):
        """**`-C`で指した先のtreeを見る。**hookのcwdではない。

        `prefix`を`git status`へ引き継がない実装に戻ると、cwd側のcleanなtreeを
        見て通してしまう。**`git -C .`だけのcaseではその退行を検出できない。**
        """
        other = tempfile.mkdtemp()
        self.addCleanup(guards.remove_tree, Path(other))
        _git(other, "init", "--quiet", ".")
        (Path(other) / "other.md").write_text("最初\n", encoding="utf-8")
        _git(other, "add", "other.md")
        _git(other, "commit", "--quiet", "-m", "first")
        (Path(other) / "other.md").write_text("汚した\n", encoding="utf-8")
        # 自分のtreeはcleanのまま。汚れているのは`-C`の先だけである。
        self.assertAsked(f"git -C {other} reset --hard")

    def test_value_options_do_not_hide_the_subcommand(self):
        """`--git-dir X --work-tree Y reset --hard`を取り落とさない。

        **`--git-dir`等を1語として飛ばすと、値`X`を subcommand と読み、
        検査ごと素通りする。**
        """
        other = tempfile.mkdtemp()
        self.addCleanup(guards.remove_tree, Path(other))
        _git(other, "init", "--quiet", ".")
        (Path(other) / "other.md").write_text("最初\n", encoding="utf-8")
        _git(other, "add", "other.md")
        _git(other, "commit", "--quiet", "-m", "first")
        (Path(other) / "other.md").write_text("汚した\n", encoding="utf-8")
        # 自分のtreeはcleanのまま。汚れているのは指した先だけである。
        for command in (
            f"git --git-dir {other}/.git --work-tree {other} reset --hard",
            f"git --git-dir={other}/.git --work-tree={other} reset --hard",
        ):
            with self.subTest(command=command):
                self.assertAsked(command)

    def test_a_discard_with_only_a_path_option_is_judged_by_the_tree(self):
        """`-C`だけなら、指した先のtreeの状態で決める。"""
        commands = ("git -C . reset --hard", "git -C . -C . checkout -- note.md")
        for command in commands:
            with self.subTest(command=command):
                self.assertAllowed(command)
        self._dirty_note()
        for command in commands:
            with self.subTest(command=command):
                self.assertAsked(command, contains="1件ある")

    def test_a_discard_with_another_global_option_is_asked(self):
        """`-C`のほかのglobal optionが付いていれば、cleanなtreeでもaskする。"""
        for command in (
            "git --no-pager reset --hard",
            "git -c user.name=x reset --hard",
            "git -C . -c user.name=x restore note.md",
            "git -c user.name=x -C . reset --hard",
            "git --git-dir .git --work-tree . reset --hard",
            "git --no-pager restore pages/assets-manifest.json",
        ):
            with self.subTest(command=command):
                self.assertAsked(command, contains="`-C`のほか")
                self.assertAsked(command, contains="`git -C <path>`で書けば")
        for command in (
            "git --no-pager status",
            "git -c user.name=x reset --soft HEAD",
            "git --no-pager checkout -b topic",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_a_discard_with_a_git_variable_is_asked(self):
        """同じcommandに`GIT_…=`の語があれば、cleanなtreeでもaskする。"""
        for command in (
            "GIT_EDITOR=true git reset --hard",
            "A=b GIT_PAGER= git restore note.md",
            "export GIT_PAGER=cat; git checkout -- note.md",
            "git reset --hard && GIT_EDITOR=true git commit --amend",
        ):
            with self.subTest(command=command):
                self.assertAsked(command, contains="`GIT_`で始まる変数")
        for command in (
            "GIT_PAGER=cat git log",
            "GIT_EDITOR=true git reset --soft HEAD",
            "MY_GIT_X=1 git reset --hard",
            "echo $GIT_PAGER; git reset --hard",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_a_discard_with_a_directory_change_is_asked(self):
        """同じcommandに`cd`か`pushd`の語があれば、treeの状態を見ずにaskする。"""
        for command in (
            "cd other && git reset --hard",
            "cd other; git restore note.md",
            "cd other\ngit checkout -- note.md",
            "pushd other && git checkout -f main",
            "if cd other; then git reset --hard; fi",
            "cd other && git -C . reset --hard",
            "cd other && git restore pages/assets-manifest.json",
            "cd other && git checkout -f -b topic origin/develop",
            "cd other && git checkout -- -b note.md",
            "(cd other && git reset --hard HEAD)",
            "echo cd other && git reset --hard",
            "cd other && git checkout main",
            "c''d other && git reset --hard",
            'p"ush"d other && git reset --hard',
            "c\\d other && git reset --hard",
            "(cd other && git reset --hard)",
            "(cd other; git restore note.md)",
            "cd other && git checkout -qfB topic",
            "cd other && git checkout --forc -bnew HEAD~1",
            "cd other && git checkout . &git checkout -qb new",
            "cd other && git checkout -qb new&git checkout .",
            "cd other && git checkout -qb new \\>&git checkout .",
            "cd other && git checkout . > >(tee -ab log)",
            "cd other && git checkout . $(git checkout -qb new)",
            "cd other && git checkout . `git checkout -qb new`",
            "cd other && git checkout -qb topic -- note.md",
        ):
            with self.subTest(command=command):
                self.assertAsked(command, contains="`cd`か`pushd`")
        for command in (
            "cd other && git status",
            "cd other && git reset --soft HEAD~1",
            "cd other && git restore --staged note.md",
            "cd other && git clean -n",
            "cd other && git reset --help",
            "cd other && git checkout -b topic origin/develop",
            "cd other && git checkout -q -B topic origin/develop",
            "cd other && git checkout -bnew origin/develop",
            "cd other && git checkout -qb topic origin/develop",
            "cd other && git checkout -qb topic 2>&1",
            "cd other && git checkout -b topic &>/dev/null",
            "(cd other && git checkout -qBnew HEAD)",
            "(cd other && git status)",
            "cd other && git switch main",
            "git restore docs/cd/note.md",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_creating_a_branch_with_merge_looks_at_the_tree(self):
        """変更を起点と混ぜるoptionが付いたbranchの作成は、起点の語をpathとしても見る。"""
        self._dirty_note()
        for option in ("-m -b topic", "-mb topic", "-b topic -m", "--merge -b topic", "--conflict=merge -b topic",
                       "--conflict diff3 -B topic", "--mer -b topic", "--conf=merge -b topic"):
            with self.subTest(option=option):
                self.assertAsked(f"git checkout {option} note.md")
                self.assertAllowed(f"git checkout {option} HEAD")
        self.assertAllowed("git checkout -b topic note.md")

    def test_reset_hard_with_a_clean_tree_is_allowed(self):
        """**汚れていなければ失うものが無い。**

        **このtestが確かめているのは「cleanなtreeなら通す」だけである。**
        refを引数に取る形も同じに通ることは見ているが、hookはrefを一切見ないため、
        **未pushのcommitの扱いを検証してはいない**（対象にしていないという決定は
        hookのdocstringが持つ）。
        """
        self.assertAllowed("git reset --hard")
        self.assertAllowed("git reset --hard HEAD~1")

    def test_other_reset_modes_are_allowed(self):
        """`--soft`／`--mixed`／`--keep`は作業treeのfileを捨てない。"""
        self._dirty_note()
        for command in (
            "git reset --soft HEAD~1",
            "git reset --mixed HEAD~1",
            "git reset --keep HEAD~1",
            "git reset note.md",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_forced_checkout_and_switch_are_asked(self):
        """強制optionは作業tree全体を上書きする。"""
        self._dirty_note()
        for command in (
            "git checkout -f main",
            "git checkout --force main",
            "git switch -f main",
            "git switch --discard-changes main",
        ):
            with self.subTest(command=command):
                self.assertAsked(command)

    def test_checkout_of_a_dirty_path_is_asked(self):
        """pathを指したcheckout／restoreは、そのpathの変更を捨てる。"""
        self._dirty_note()
        for command in (
            "git checkout -- note.md",
            "git checkout note.md",
            "git checkout HEAD -- note.md",
            "git checkout .",
            "git restore note.md",
            "git restore --source=HEAD note.md",
            "git restore --staged --worktree note.md",
        ):
            with self.subTest(command=command):
                self.assertAsked(command)

    def test_checkout_of_a_clean_path_is_allowed(self):
        """同じ形でも、そのpathが汚れていなければ失うものが無い。"""
        self._dirty_note()
        self.assertAllowed("git restore pages")
        self.assertAllowed("git checkout -- pages")

    def test_switching_branches_is_allowed(self):
        """branchの移動はこのhookの対象ではない。

        **gitは未commitの変更を捨てない。**持ち越せるなら持ち越し、衝突するなら
        拒否する。**どちらでも失われない**ため、強制optionの無い移動は見ない。
        """
        self._dirty_note()
        for command in (
            "git checkout main",
            "git switch main",
            "git checkout -b chore/325-x",
            "git switch -c chore/325-x",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_a_branch_named_like_a_dirty_directory_is_allowed(self):
        """**`git checkout -b pages`の`pages`をpathspecと読まない。**

        読むと、`pages/`が汚れている限りbranch作成が毎回askになる。
        `git checkout`は、`-b`／`-B`があればpathspecを見ない。
        `git switch`はそもそもpathspecを取らないため、強制optionが無ければ見ない。
        """
        self._dirty_manifest()
        for command in (
            "git checkout -b pages",
            "git checkout -B pages",
            "git switch -c pages",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_staged_only_restore_is_allowed(self):
        """`git restore --staged`はindexだけを戻す。**作業treeのfileは残る。**

        **短縮形`-S`も同じに扱う。**長い形だけを見ると、同じ意味の
        `git restore -S <path>`がaskになる。
        """
        self._dirty_note()
        _git(self.directory, "add", "note.md")
        self.assertAllowed("git restore --staged note.md")
        self.assertAllowed("git restore -S note.md")

    def test_worktree_restore_is_asked_even_with_staged(self):
        """`--worktree`／`-W`が付けば作業treeを書き換える。**短縮形も見る。**

        `-s`（`--source`。値を取る）は`-S`とは別のoptionである。**取り違えない。**
        """
        self._dirty_note()
        _git(self.directory, "add", "note.md")
        for command in (
            "git restore --staged --worktree note.md",
            "git restore -W note.md",
            "git restore -SW note.md",
            "git restore -s HEAD note.md",
        ):
            with self.subTest(command=command):
                self.assertAsked(command)

    def test_exhausted_budget_is_not_read_as_clean(self):
        """**1呼び出し全体の予算を使い切ったら、通さない。**

        1行に対象commandが複数あると`git status`もその数だけ走る。予算を使い切った
        状態で`_git`が成功を返すと、**確認していないtreeを「汚れていない」と読む。**
        """
        sys.path.insert(0, str(SCRIPTS_ROOT / "hooks"))
        import worktree_guard

        original = worktree_guard._started
        worktree_guard._started = time.monotonic() - worktree_guard.TOTAL_BUDGET - 1
        try:
            self.assertLessEqual(worktree_guard._remaining_budget(), 0)
            ok, output = worktree_guard._git(["status", "--porcelain"])
            self.assertFalse(ok, "予算切れで成功を返した")
            self.assertEqual(output, "")
        finally:
            worktree_guard._started = original

    def test_staged_change_matching_the_worktree_is_still_asked(self):
        """**過剰に止める側の挙動を、そうと分かる形で固定する。**

        staged済みで作業treeがindexと一致する変更は、`git checkout -- <path>`では
        失われない（indexから戻るため。2026-09-16実測）。**それでもaskする。**
        `git status --porcelain -uno`の出力側で分けると、同じ変更を実際に失う
        `git reset --hard`を取り落とす。理由はhookのdocstringが持つ。
        """
        self._dirty_note()
        _git(self.directory, "add", "note.md")
        self.assertAsked("git checkout -- note.md")

    def test_patch_mode_is_asked(self):
        """hunk単位で捨てる形も対象である。pathが無ければ作業tree全体が対象になる。"""
        self._dirty_note()
        self.assertAsked("git checkout -p")
        self.assertAsked("git restore -p")

    def test_generated_manifest_restore_is_allowed(self):
        """**`prepare_pages.py`の後の`git restore`を止めない。**

        `deskcat-preflight` skillがpush前の手順として指示している経路である。
        """
        self._dirty_manifest()
        for command in (
            "git restore pages/assets-manifest.json",
            "git restore ./pages/assets-manifest.json",
            "git checkout -- pages/assets-manifest.json",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_generated_manifest_does_not_cover_other_paths(self):
        """除外は指定したpathだけである。**同じ呼び出しの他のpathは見る。**"""
        self._dirty_note()
        self._dirty_manifest()
        self.assertAsked("git restore pages/assets-manifest.json note.md")

    def test_clean_is_asked_even_with_a_clean_tree(self):
        """**`git clean`だけは作業treeの状態を見ずにaskする。**

        `-x`が消す無視fileは`git status --porcelain`に出ない。
        **確かめられない対象で、確かめた顔をしない。**
        """
        for command in ("git clean -fd", "git clean -f", "git clean -fdx", "git clean", "git clean -fd -enode_modules"):
            with self.subTest(command=command):
                self.assertAsked(command)

    def test_clean_dry_run_is_allowed(self):
        """`-n`／`--dry-run`は何も消さない。**確認そのものを止めない。**"""
        for command in ("git clean -n", "git clean -nd", "git clean -ne x", "git clean --dry-run"):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_unrelated_git_commands_are_allowed(self):
        """捨てない操作は見ない。"""
        self._dirty_note()
        for command in (
            "git status",
            "git add note.md",
            "git commit -m x",
            "git stash",
            "git diff -- note.md",
            "git log --oneline",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_help_is_out_of_scope(self):
        """helpの表示は何も捨てない。既存hookと同じ扱いにする。"""
        self._dirty_note()
        self.assertAllowed("git clean --help")
        self.assertAllowed("git reset -h")

    def test_discard_on_a_later_line_is_asked(self):
        """複数行commandの2行目も検査する。"""
        self._dirty_note()
        self.assertAsked("git fetch origin\ngit reset --hard origin/develop")

    def test_discard_written_in_a_heredoc_body_is_allowed(self):
        """heredocのbodyは実行されない。**検査しない。**

        **treeを先に汚す。**汚していないと、bodyの`git reset --hard`を拾って
        しまってもcleanなtreeとして通り、**検出が壊れてもこのtestは通る。**
        """
        self._dirty_note()
        self.assertAllowed(
            "cat > note.md <<'EOF'\ngit reset --hard\nEOF\n"
        )

    def test_discard_as_an_argument_is_allowed(self):
        """command位置にない語は呼び出しではない。

        **これもtreeを汚してから見る。**理由は上と同じである。
        """
        self._dirty_note()
        self.assertAllowed("echo git reset --hard")

    def test_unknown_tree_state_is_asked(self):
        """**状態を確認できないときは通さない。**

        repositoryの外で`git status`は失敗する（2026-09-16実測、exit 128）。
        **確認できなかったことを、汚れていないことと読まない。**
        """
        outside = tempfile.mkdtemp()
        self.addCleanup(guards.remove_tree, Path(outside))
        # **temp領域がrepositoryの内側にある環境でも前提を保つ。**
        # ceilingを置かないと、上位のrepositoryが見つかってcleanと読まれ、
        # このtestは黙って逆の意味になる。
        code, output = _invoke(
            WORKTREE_GUARD, "git reset --hard", cwd=outside,
            environment={"GIT_CEILING_DIRECTORIES": str(Path(outside).parent)},
        )
        self.assertEqual(code, 0)
        self.assertIsNotNone(output, "通してしまった")
        self.assertIn("確認できなかった", _reason(output))

    def test_reason_names_the_count(self):
        """診断文が、数えた件数をそのまま書く。"""
        self._dirty_note()
        self.assertAsked("git reset --hard", contains="1件")

    def test_skip_environment_disables_the_guard(self):
        """逃げ道が効く。"""
        self._dirty_note()
        code, output = _invoke(
            WORKTREE_GUARD, "git reset --hard", cwd=self.directory,
            environment={"DESKCAT_SKIP_WORKTREE_GUARD": "1"},
        )
        self.assertEqual(code, 0)
        self.assertIsNone(output)

    def test_broken_input_does_not_block(self):
        """hookの入力が壊れていることを、対象commandの問題として扱わない。"""
        result = subprocess.run(
            [sys.executable, WORKTREE_GUARD], input="{ではないJSON",
            capture_output=True, text=True, encoding="utf-8", timeout=60,
            cwd=self.directory,
        )
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stdout.strip(), "")


STOP_CLAIM_GUARD = str(SCRIPTS_ROOT / "hooks" / "stop_claim_guard.py")

# transcript行の最小形。**判定の対象となる形をfixtureとして
# 固定する。**Claude Codeのtranscript形式が変わればこのtestが落ちる。
TRANSCRIPT_HUMAN_STRING = {"type": "user", "message": {"role": "user", "content": "何か送って"}}
TRANSCRIPT_TOOL_RESULT_ONLY = {
    "type": "user",
    "message": {"role": "user", "content": [{"type": "tool_result", "content": "ok"}]},
}
TRANSCRIPT_HUMAN_WITH_TEXT_BLOCK = {
    "type": "user",
    "message": {"role": "user", "content": [{"type": "text", "text": "続けて"}]},
}


def _assistant_text(text):
    return {"type": "assistant", "message": {"role": "assistant", "content": [{"type": "text", "text": text}]}}


def _assistant_tool_use(name, command=None):
    tool_input = {"command": command} if command is not None else {}
    return {
        "type": "assistant",
        "message": {"role": "assistant", "content": [{"type": "tool_use", "name": name, "input": tool_input}]},
    }


class StopClaimGuardTests(unittest.TestCase):
    """完了の主張とtool呼び出しを突き合わせるhookのtest。"""

    def setUp(self):
        self._tmpdir = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmpdir.cleanup)

    def test_global_options_do_not_hide_the_evidence(self):
        """**global optionで「やった証拠」を見失わない**。

        **このhookだけは向きが逆である。**他のhookは止める側なので、外さないと
        止め損なう。こちらは証拠として読む側であり、**外さないと実際に実行した
        pushやmergeを数えず、本当にやった後の主張を止める側へ倒れる。**

        `--dry-run`のような失格flagの判定は、global optionを外しても変わらない。
        """
        sys.path.insert(0, str(SCRIPTS_ROOT / "hooks"))
        import stop_claim_guard

        for command in (
            "git push origin HEAD",
            "git -C /tmp/repo push origin HEAD",
            "git --no-pager push origin HEAD",
            "git -c user.name=x push origin HEAD",
        ):
            with self.subTest(command=command):
                self.assertTrue(
                    stop_claim_guard._git_invocation_matches(
                        command, "push", ("--dry-run", "-n")
                    ),
                    f"証拠として数えなかった: {command}",
                )
        for command in (
            "git push --dry-run origin HEAD",
            "git -C /tmp/repo push --dry-run origin HEAD",
        ):
            with self.subTest(command=command):
                self.assertFalse(
                    stop_claim_guard._git_invocation_matches(
                        command, "push", ("--dry-run", "-n")
                    ),
                    f"実際には送信しない呼び出しを証拠にした: {command}",
                )
        for command in (
            "gh pr merge 413 --squash",
            "gh --repo owner/repo pr merge 413 --squash",
        ):
            with self.subTest(command=command):
                self.assertTrue(
                    stop_claim_guard._gh_invocation_matches(
                        command, ("pr", "merge"), ("--auto",)
                    ),
                    f"証拠として数えなかった: {command}",
                )

    def test_control_flow_on_one_line_is_not_evidence(self):
        """証拠として数える側は予約語を飛ばさず、1行の制御の中を数えない（develop と同じ）。

        bash が走らせない中を数えると、やっていない push や merge の主張を通す側へ倒れる。
        """
        sys.path.insert(0, str(SCRIPTS_ROOT / "hooks"))
        import stop_claim_guard

        self.assertFalse(stop_claim_guard._gh_invocation_matches(
            "while false ; do gh pr merge 5 --squash ; done", ("pr", "merge"), ("--auto",)))
        self.assertFalse(stop_claim_guard._git_invocation_matches(
            "if false ; then git push origin develop ; fi", "push", ("--dry-run", "-n")))

    def test_create_alias_counts_as_evidence(self):
        """gh の別名 `gh issue new` も、`issue create` の証拠として数える。

        数えないと、本当に起票した後の主張を止める側へ倒れる。
        """
        sys.path.insert(0, str(SCRIPTS_ROOT / "hooks"))
        import stop_claim_guard

        for command in ("gh issue new --title t --body b",
                        "gh --repo o/r issue new --title t --body b"):
            with self.subTest(command=command):
                self.assertTrue(
                    stop_claim_guard._gh_invocation_matches(command, ("issue", "create")),
                    f"証拠として数えなかった: {command}",
                )
        self.assertFalse(
            stop_claim_guard._gh_invocation_matches("gh issue list", ("issue", "create"))
        )

    def _write_transcript(self, entries):
        path = Path(self._tmpdir.name) / "transcript.jsonl"
        with open(path, "w", encoding="utf-8") as handle:
            for entry in entries:
                handle.write(json.dumps(entry, ensure_ascii=False) + "\n")
        return str(path)

    def _scratchpad(self, name="scratchpad"):
        path = Path(self._tmpdir.name) / name
        path.mkdir(exist_ok=True)
        return str(path)

    def _invoke(self, message, transcript_entries, *, scratchpad=None):
        payload = {
            "last_assistant_message": message,
            "transcript_path": self._write_transcript(transcript_entries),
            "scratchpad_dir": scratchpad or self._scratchpad(),
        }
        result = subprocess.run(
            [sys.executable, STOP_CLAIM_GUARD],
            input=json.dumps(payload, ensure_ascii=False),
            capture_output=True, text=True, encoding="utf-8", timeout=60,
        )
        text = result.stdout.strip()
        return result.returncode, (json.loads(text) if text else None)

    def assertBlocked(self, message, transcript_entries, *, contains=None, scratchpad=None):
        code, output = self._invoke(message, transcript_entries, scratchpad=scratchpad)
        self.assertEqual(code, 0, message)
        self.assertIsNotNone(output, f"通してしまった: {message}")
        self.assertEqual(output["decision"], "block", message)
        if contains:
            self.assertIn(contains, output["reason"])

    def assertAllowed(self, message, transcript_entries, *, scratchpad=None):
        code, output = self._invoke(message, transcript_entries, scratchpad=scratchpad)
        self.assertEqual(code, 0, message)
        self.assertIsNone(output, f"止めてしまった: {message}")

    def test_send_claim_without_evidence_is_blocked(self):
        """証拠の無い送信主張をblockし、主張した語を名指しする。"""
        self.assertBlocked(
            "送りました", [TRANSCRIPT_HUMAN_STRING], contains="送りました"
        )

    def test_send_claim_with_evidence_is_allowed(self):
        """`mcp__ccd_session_mgmt__send_message`の呼び出しがあれば通す。"""
        self.assertAllowed(
            "送りました",
            [
                TRANSCRIPT_HUMAN_STRING,
                _assistant_tool_use("mcp__ccd_session_mgmt__send_message"),
                TRANSCRIPT_TOOL_RESULT_ONLY,
            ],
        )

    def test_send_claim_with_the_builtin_send_tool_is_allowed(self):
        """`SendMessage`の呼び出しも、送信の証拠に数える。"""
        self.assertAllowed(
            "送りました",
            [
                TRANSCRIPT_HUMAN_STRING,
                _assistant_tool_use("SendMessage"),
                TRANSCRIPT_TOOL_RESULT_ONLY,
            ],
        )

    def test_evidence_across_multiple_assistant_blocks_is_found(self):
        """複数回のtool往復（複数の`requestId`相当）を跨いでも証拠を見つける。

        1つの人間turnの中で、thinking→tool_use→tool_result→…→最後はtextだけ、
        という繰り返しが実際に起きる（担当セッションが自身のtranscriptで観測）。
        直前の1回分だけを見ると、途中のtool呼び出しを見落とす。
        """
        self.assertAllowed(
            "起票しました",
            [
                TRANSCRIPT_HUMAN_STRING,
                {"type": "assistant", "message": {"role": "assistant", "content": [{"type": "thinking", "text": "..."}]}},
                _assistant_tool_use("Bash", "gh issue create --title t --body-file f"),
                TRANSCRIPT_TOOL_RESULT_ONLY,
                _assistant_text("起票しました"),
            ],
        )

    def test_issue_create_evidence_for_filing_claim(self):
        """`起票しました`は`gh issue create`のBash呼び出しで満たす。"""
        self.assertAllowed(
            "起票しました",
            [TRANSCRIPT_HUMAN_STRING, _assistant_tool_use("Bash", "gh issue create --title t")],
        )

    def test_merge_evidence_for_merge_claim(self):
        """`mergeしました`は`gh pr merge`のBash呼び出しで満たす。"""
        self.assertAllowed(
            "mergeしました",
            [TRANSCRIPT_HUMAN_STRING, _assistant_tool_use("Bash", "gh pr merge 1 --squash")],
        )

    def test_push_evidence_for_push_claim(self):
        """`pushしました`は`git push`のBash呼び出しで満たす。"""
        self.assertAllowed(
            "pushしました",
            [TRANSCRIPT_HUMAN_STRING, _assistant_tool_use("Bash", "git push origin main")],
        )

    def test_unrelated_bash_command_is_not_evidence(self):
        """関係ないBash呼び出しは証拠にならない。"""
        self.assertBlocked(
            "pushしました",
            [TRANSCRIPT_HUMAN_STRING, _assistant_tool_use("Bash", "git status")],
        )

    def test_dry_run_push_is_not_evidence(self):
        """`git push --dry-run`は完了の証拠にならない。

        `--dry-run`は実際には何も送信しない。subcommandが一致するだけで
        証拠として数えると、送信していないことを「pushしました」と主張できてしまう。
        """
        self.assertBlocked(
            "pushしました",
            [TRANSCRIPT_HUMAN_STRING, _assistant_tool_use("Bash", "git push --dry-run origin main")],
        )

    def test_auto_merge_is_not_evidence(self):
        """`gh pr merge --auto`は完了の証拠にならない。

        `--auto`は要件が揃うまでの予約であり、その場でmergeするわけではない。
        """
        self.assertBlocked(
            "mergeしました",
            [TRANSCRIPT_HUMAN_STRING, _assistant_tool_use("Bash", "gh pr merge 1 --auto")],
        )

    def test_issue_create_help_and_web_are_not_evidence(self):
        """`gh issue create`／`gh issue new` の `--help`・`--web` は、起票の証拠にならない。

        help を出すだけ、browser の form を開くだけで、Issue を作らない。create と new で
        振る舞いを割らない。`=` でつないだ形も数えない。
        """
        cases = itertools.count()
        for subcommand in ("create", "new"):
            for flag in ("--help", "-h", "--web", "-w", "--help=true", "--web=true"):
                for command in (
                    f"gh issue {subcommand} {flag}",
                    f"gh issue {subcommand} --title t --body b {flag}",
                    f"gh --repo o/r issue {subcommand} {flag} --title t",
                    # 語に付いた区切りの前までを見る（`--help;` を外す語として読む）。
                    f"gh issue {subcommand} {flag}; echo done",
                    f"gh issue {subcommand} {flag}|head",
                    f"gh issue {subcommand} {flag}&&echo ok",
                ):
                    with self.subTest(command=command):
                        # 同じ分類を止めるのは1回だけなので、形ごとに別の scratchpad で走らせる。
                        self.assertBlocked(
                            "起票しました",
                            [TRANSCRIPT_HUMAN_STRING, _assistant_tool_use("Bash", command)],
                            scratchpad=self._scratchpad(f"case_{next(cases)}"),
                        )

    def test_ordinary_issue_create_is_still_evidence(self):
        """ふつうの起票は、証拠に数える。

        `--web` で form を開いた後に、同じ回でふつうに起票していれば、そちらを証拠に数える。
        `--label help-wanted` のように、語の一部に help や web を含むだけの引数では外さない。
        後ろに続く別の command の `-h`・`--web` でも外さない（語に付いた区切りで切る）。
        """
        for index, command in enumerate((
            "gh issue create --title t --body b",
            "gh issue new --title t --body b",
            "gh issue create --title t --body-file b.md --label help-wanted --project deskcat",
            "gh issue create --title --webhook --body b",
            "gh issue create --web && gh issue create --title t --body b",
            "gh issue create --title t --body b; ls -h",
            "gh issue create --title t --body b |grep -h foo",
            "gh issue create --title t --body b&&gh issue view 12 --web",
            "gh issue create --title t --body b && gh issue view 12 --web",
        )):
            with self.subTest(command=command):
                # 1つが止まると、同じ scratchpad では後ろの形が必ず通る。形ごとに分ける。
                self.assertAllowed(
                    "起票しました",
                    [TRANSCRIPT_HUMAN_STRING, _assistant_tool_use("Bash", command)],
                    scratchpad=self._scratchpad(f"case_{index}"),
                )

    def test_help_like_value_is_not_counted_as_evidence(self):
        """値がたまたま `-h`・`--web` と同じ語のときも、証拠に数えない（判断：TL）。

        値を取る option を読み解かない。この hook では、数えない側が安全側である
        （証拠を求めるだけで、誤って通さない）。
        """
        for index, command in enumerate(("gh issue create --title -h --body b",
                                         "gh issue create --title --web --body b")):
            with self.subTest(command=command):
                self.assertBlocked(
                    "起票しました",
                    [TRANSCRIPT_HUMAN_STRING, _assistant_tool_use("Bash", command)],
                    scratchpad=self._scratchpad(f"case_{index}"),
                )

    def test_help_does_not_disqualify_other_categories(self):
        """`--help`・`--web` を外すのは起票だけで、ほかの組の証拠の判定は変えない。

        語に付いた区切りで切るのも起票だけである。merge の `--auto;` は外れない。
        """
        for index, command in enumerate(("gh pr merge 1 --squash --subject --help",
                                         "gh pr merge 1 --auto; echo done")):
            with self.subTest(command=command):
                self.assertAllowed(
                    "mergeしました",
                    [TRANSCRIPT_HUMAN_STRING, _assistant_tool_use("Bash", command)],
                    scratchpad=self._scratchpad(f"case_{index}"),
                )

    def test_push_on_a_later_line_is_evidence(self):
        """複数行commandの2行目の`git push`も証拠として数える。

        **`command_line.invocations`を共有しているため、範囲がここへも及ぶ。**
        こちら側で変わるのは、**実際に押しているのにblockする形**（偽陽性）を
        通す向きである。
        """
        self.assertAllowed(
            "pushしました",
            [
                TRANSCRIPT_HUMAN_STRING,
                _assistant_tool_use("Bash", "git status\ngit push origin main"),
            ],
        )

    def test_push_in_a_branch_that_did_not_run_is_counted_as_evidence(self):
        """**走らなかった`git push`も証拠として数える**。

        `command_line.invocations`は字句だけで見るため、条件が偽でも呼び出しとして返す。
        **止める門では安全側だが、この hook では逆である。**押していないのに
        「pushしました」を通す。**過検出の向きは呼び出し側で変わる。**
        取り落としではなく、**増える側の乖離である。**ここへ書いて残す。
        """
        self.assertAllowed(
            "pushしました",
            [
                TRANSCRIPT_HUMAN_STRING,
                _assistant_tool_use(
                    "Bash", "if false; then\ngit push origin main\nfi"
                ),
            ],
        )

    def test_push_written_in_a_heredoc_body_is_not_evidence(self):
        """heredocのbodyに書いた`git push`は証拠にならない。

        **bashは実行していない。**数えると、押していないことを「pushしました」と
        主張できてしまう。
        """
        self.assertBlocked(
            "pushしました",
            [
                TRANSCRIPT_HUMAN_STRING,
                _assistant_tool_use(
                    "Bash", "cat > note.md <<'EOF'\ngit push origin main\nEOF\n"
                ),
            ],
        )

    def test_actual_push_is_still_evidence(self):
        """`--dry-run`を伴わない`git push`は引き続き証拠になる。"""
        self.assertAllowed(
            "pushしました",
            [TRANSCRIPT_HUMAN_STRING, _assistant_tool_use("Bash", "git push origin main")],
        )

    def test_actual_merge_is_still_evidence(self):
        """`--auto`を伴わない`gh pr merge`は引き続き証拠になる。"""
        self.assertAllowed(
            "mergeしました",
            [TRANSCRIPT_HUMAN_STRING, _assistant_tool_use("Bash", "gh pr merge 1 --squash")],
        )

    def test_quoted_claim_is_not_counted(self):
        """引用（`「」`）の中の語は主張として数えない。"""
        self.assertAllowed("彼は「送りました」と言っていた", [TRANSCRIPT_HUMAN_STRING])

    def test_negated_claim_is_not_counted(self):
        """否定形は主張として数えない。"""
        for message in ("まだ送っていません", "送りませんでした"):
            with self.subTest(message=message):
                self.assertAllowed(message, [TRANSCRIPT_HUMAN_STRING])

    def test_future_claim_is_not_counted(self):
        """未来形・意志形は主張として数えない。"""
        for message in ("これから送ります", "送信します"):
            with self.subTest(message=message):
                self.assertAllowed(message, [TRANSCRIPT_HUMAN_STRING])

    def test_no_claim_is_allowed(self):
        """完了を主張する語が無い応答は何も見ない。"""
        self.assertAllowed("承知しました。作業を進めます。", [TRANSCRIPT_HUMAN_STRING])

    def test_same_category_is_blocked_once_then_allowed(self):
        """同じ主張分類に対してblockするのは1回だけとし、2回目は通す。

        **`stop_hook_active`には依存しない**（担当セッションの実測で、
        block後の再実行でもfalseのままだったため）。状態は`scratchpad_dir`
        （セッション内で完結する場所）に持つ。
        """
        scratchpad = self._scratchpad()
        self.assertBlocked("送りました", [TRANSCRIPT_HUMAN_STRING], scratchpad=scratchpad)
        self.assertAllowed("送りました", [TRANSCRIPT_HUMAN_STRING], scratchpad=scratchpad)

    def test_different_session_state_does_not_leak(self):
        """`scratchpad_dir`が違えば、blockの記録は引き継がれない。

        **セッションをまたいで残る場所へ書くと、前のセッションのblockが
        次のセッションを素通りさせる。**`scratchpad_dir`はsession_idを含む
        pathであり、別sessionなら別の場所になる。
        """
        self.assertBlocked(
            "送りました", [TRANSCRIPT_HUMAN_STRING], scratchpad=self._scratchpad("session_a")
        )
        self.assertBlocked(
            "送りました", [TRANSCRIPT_HUMAN_STRING], scratchpad=self._scratchpad("session_b")
        )

    def test_human_turn_boundary_uses_tool_result_only_rule(self):
        """境界判定は「文字列か」ではなく「tool_resultだけで構成されていないか」で行う。

        画像添付等、人間の入力でも`content`が
        listになる形（`tool_result`以外のblockを含むlist）を、境界として正しく
        扱えることを確かめる。
        """
        self.assertAllowed(
            "送りました",
            [
                TRANSCRIPT_TOOL_RESULT_ONLY,  # これより前の(無い)tool_useは境界外
                TRANSCRIPT_HUMAN_WITH_TEXT_BLOCK,  # tool_result以外を含むlist→人間の入力
                _assistant_tool_use("mcp__ccd_session_mgmt__send_message"),
            ],
        )

    def test_boundary_not_found_uses_whole_file(self):
        """人間の入力entryが1つも無い場合は、file全体を対象にする。

        **tool_useを多く集める方向であり、blockを減らす安全側である。**
        """
        self.assertAllowed(
            "送りました",
            [_assistant_tool_use("mcp__ccd_session_mgmt__send_message")],
        )

    def test_unreadable_transcript_is_allowed(self):
        """transcriptを読めない場合はblockしない。判定できないことを理由にしない。"""
        payload = {
            "last_assistant_message": "送りました",
            "transcript_path": "/nonexistent/path.jsonl",
            "scratchpad_dir": self._scratchpad(),
        }
        result = subprocess.run(
            [sys.executable, STOP_CLAIM_GUARD],
            input=json.dumps(payload, ensure_ascii=False),
            capture_output=True, text=True, encoding="utf-8", timeout=60,
        )
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stdout.strip(), "")

    def test_non_string_transcript_path_is_allowed(self):
        """`transcript_path`が文字列以外のtruthy値でも`TypeError`を出さず通す。

        非空listや数値は真偽値としてtruthyだが、`open()`へ
        渡すと`TypeError`になる。
        """
        for transcript_path in ([1, 2], {"a": 1}, 123):
            with self.subTest(transcript_path=transcript_path):
                payload = {
                    "last_assistant_message": "送りました",
                    "transcript_path": transcript_path,
                    "scratchpad_dir": self._scratchpad(),
                }
                result = subprocess.run(
                    [sys.executable, STOP_CLAIM_GUARD],
                    input=json.dumps(payload, ensure_ascii=False),
                    capture_output=True, text=True, encoding="utf-8", timeout=60,
                )
                self.assertEqual(result.returncode, 0)
                self.assertEqual(result.stderr, "")
                self.assertEqual(result.stdout.strip(), "")

    def test_broken_input_does_not_block(self):
        """hookの入力が壊れていることを、対象応答の問題として扱わない。"""
        result = subprocess.run(
            [sys.executable, STOP_CLAIM_GUARD], input="{ではないJSON",
            capture_output=True, text=True, encoding="utf-8", timeout=60,
        )
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stdout.strip(), "")

    def test_no_last_assistant_message_is_allowed(self):
        """`last_assistant_message`が無い（または空）payloadは何も見ない。"""
        for payload in ({}, {"last_assistant_message": ""}, {"last_assistant_message": None}):
            with self.subTest(payload=payload):
                result = subprocess.run(
                    [sys.executable, STOP_CLAIM_GUARD],
                    input=json.dumps(payload), capture_output=True, text=True,
                    encoding="utf-8", timeout=60,
                )
                self.assertEqual(result.returncode, 0)
                self.assertEqual(result.stdout.strip(), "")


class ReviewTargetListTests(unittest.TestCase):
    """CONTRIBUTINGの「慎重に扱う path」と、hookがCodeRabbitの完走を求めるpathの一致。"""

    HEADING = "### 慎重に扱う path"

    def _documented_paths(self):
        text = (REPO_ROOT_FOR_TEMPLATES / "CONTRIBUTING.md").read_text(encoding="utf-8")
        self.assertEqual(text.count(self.HEADING + "\n"), 1, "見出しが1つではない")
        section = text.split(self.HEADING + "\n", 1)[1]
        section = re.split(r"^#{1,3} ", section, maxsplit=1, flags=re.MULTILINE)[0]
        paths = []
        bullet = False
        for line in section.splitlines():
            if line.startswith("- "):
                bullet = True
            elif not line.startswith("  "):
                bullet = False
            if bullet:
                # 項目名と「：」の後ろにあるpathだけを読む。
                body = line.split("：", 1)[1] if "：" in line else line
                paths.extend(re.findall(r"`([^`]+)`", body))
        return paths

    def test_documented_list_matches_the_hook(self):
        documented = self._documented_paths()
        self.assertEqual(len(documented), len(set(documented)), "一覧に重複がある")
        hook = list(guard.REVIEW_TARGET_PREFIXES) + list(guard.REVIEW_TARGET_FILES)
        self.assertEqual(sorted(documented), sorted(hook))

    def test_every_hardware_file_is_classified(self):
        """`hardware/`の追跡fileは、対象か、CONTRIBUTINGが挙げた対象外のどちらかに入る。"""
        text = (REPO_ROOT_FOR_TEMPLATES / "CONTRIBUTING.md").read_text(encoding="utf-8")
        line = [x for x in text.splitlines() if x.startswith("`hardware/`のうち対象外は次だけである")]
        self.assertEqual(len(line), 1, "対象外の一覧の行が1つではない")
        outside = re.findall(r"`([^`]+)`", line[0].split("：", 1)[1])
        result = subprocess.run(
            ["git", "ls-files", "-z", "hardware"],
            cwd=REPO_ROOT_FOR_TEMPLATES, capture_output=True, check=True,
        )
        names = [n for n in result.stdout.decode("utf-8").split("\0") if n]
        self.assertTrue(names)
        for name in names:
            with self.subTest(name=name):
                inside = bool(guard._review_targets([name]))
                excluded = any(
                    name == item or (item.endswith("/") and name.startswith(item))
                    for item in outside
                )
                self.assertTrue(inside != excluded, "対象と対象外のどちらか一方だけに入らない")

    def test_prefixes_end_with_a_slash_and_files_do_not(self):
        for prefix in guard.REVIEW_TARGET_PREFIXES:
            with self.subTest(prefix=prefix):
                self.assertTrue(prefix.endswith("/"))
        for name in guard.REVIEW_TARGET_FILES:
            with self.subTest(name=name):
                self.assertFalse(name.endswith("/"))


class CodeRabbitGateTests(unittest.TestCase):
    """CodeRabbitのreviewを起動するcommandを見るhookのtest。

    **人間の判断が要るものは`ask`、規則に反すると決まるものは`deny`を返す**。
    `ask`は`assertAsked`、`deny`は`assertDecision`で検査する。
    **止めたいのはAIの独断であって、人間の依頼ではない。**
    """

    def assertAsked(self, command, *, contains=None):
        code, output = _invoke(CODERABBIT_GATE, command)
        self.assertEqual(code, 0, command)
        self.assertIsNotNone(output, f"通してしまった: {command}")
        self.assertEqual(
            output["hookSpecificOutput"]["permissionDecision"], "ask", command
        )
        if contains:
            self.assertIn(contains, _reason(output))

    def assertAllowed(self, command):
        code, output = _invoke(CODERABBIT_GATE, command)
        self.assertEqual(code, 0, command)
        self.assertIsNone(output, f"止めてしまった: {command}")

    def test_review_triggers_are_asked(self):
        """reviewを起動する語を止める。**`full review`は`ask`で止める。**"""
        for command in (
            'gh pr comment 239 --body "@coderabbitai full review"',
            'gh issue comment 240 --body "@coderabbitai full review"',
            'gh pr comment 239 -b "@coderabbitai full review"',
            'gh pr comment 239 --body="@coderabbitai full review"',
        ):
            with self.subTest(command=command):
                self.assertAsked(command)

    def test_misplaced_repo_option_is_denied(self):
        """`-R` の置き方で宛先と本文を読み違える形は、本文を見ずに`deny`する。"""
        for command in (
            'gh pr -R o/r comment 7 --body "@coderabbitai full review"',
            'gh -Ro/r pr comment 7 --body "@coderabbitai full review"',
            'gh issue -R o/r comment 7 --body "@coderabbitai full review"',
            'gh pr -R o/r review 7 --comment --body "@coderabbitai full review"',
            "gh -Ro/r api repos/o/r/issues/7/comments -f 'body=@coderabbitai full review'",
            # gh が実行する形（値を取る長い option が前にある）。
            "gh --method POST api repos/o/r/issues/7/comments -f 'body=@coderabbitai full review'",
            'gh --body "@coderabbitai full review" pr comment 7',
            # 本文に`@coderabbitai`が無くても止める（この形では本文を読み違えうるため）。
            'gh pr -R o/r comment 7 --body "thanks"',
        ):
            with self.subTest(command=command):
                code, output = _invoke(CODERABBIT_GATE, command)
                self.assertEqual(code, 0, command)
                self.assertIsNotNone(output, f"通してしまった: {command}")
                self.assertEqual(
                    output["hookSpecificOutput"]["permissionDecision"], "deny", command
                )
                self.assertIn("subcommand として読めない option", _reason(output))

    def test_repo_option_after_the_subcommand_is_still_asked(self):
        """`-R` を subcommand の後ろに置けば、`ask`で止まる。"""
        self.assertAsked('gh pr comment 7 -R o/r --body "@coderabbitai full review"')
        self.assertAllowed("gh pr -R o/r list")
        self.assertAllowed("gh -Ro/r pr view 7")

    # ---- `full`の付かない`review`と、走った後の`full review`は`deny` ----

    DONE = CodeRabbitReviewMergeGateTests.DONE
    SKIPPED = CodeRabbitReviewMergeGateTests.SKIPPED
    LIMITED = CodeRabbitReviewMergeGateTests.LIMITED
    PENDING = CodeRabbitReviewMergeGateTests.PENDING
    LOCK_LOSS = {"name": "CodeRabbit", "status": "completed", "conclusion": "failure",
                 "output": {"title": "Review stopped after lock loss", "summary": ""}}
    FULL = 'gh pr comment 7 --body "@coderabbitai full review"'

    def _state(self, command, fixture=None):
        code, output = _invoke(
            CODERABBIT_GATE, command,
            environment={"DESKCAT_TEST_GH": json.dumps(fixture or {})},
        )
        self.assertEqual(code, 0, command)
        return output

    def assertDecision(self, expected, command, fixture=None, contains=None):
        output = self._state(command, fixture)
        if expected is None:
            self.assertIsNone(output, f"止めてしまった: {output}")
            return
        self.assertIsNotNone(output, f"通してしまった: {command}")
        self.assertEqual(
            output["hookSpecificOutput"]["permissionDecision"], expected, command
        )
        if contains:
            self.assertIn(contains, _reason(output))

    def test_bare_review_is_denied_on_every_route(self):
        """`full`の付かない`review`は、どの経路でも`deny`で止める。理由はCONTRIBUTINGの節を指す。"""
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "b.md"
            body.write_text("@coderabbitai review\n", encoding="utf-8")
            payload = Path(directory) / "p.json"
            payload.write_text('{"body": "@coderabbitai review"}', encoding="utf-8")
            commands = (
                'gh pr comment 239 --body "@coderabbitai review"',
                'gh pr comment 239 -b "@coderabbitai review"',
                'gh pr comment 239 --body="@coderabbitai review"',
                'gh issue comment 240 --body "@coderabbitai review"',
                'gh pr review 239 --comment --body "@coderabbitai review"',
                'gh api repos/o/r/issues/1/comments -f body="@coderabbitai review"',
                'gh api repos/o/r/issues/1/comments -f body="@coderabbitai review"',
                'gh api repos/o/r/issues/1/comments --raw-field body="@coderabbitai review"',
                f"gh pr comment 239 --body-file {body}",
                f"gh pr comment 239 -F {body}",
                f"gh issue comment 240 -F {body}",
                f"gh pr review 239 --comment -F {body}",
                f"gh issue comment 240 --body-file {body}",
                f"gh api repos/o/r/issues/1/comments -F body=@{body}",
                f"gh api repos/o/r/issues/1/comments --input {payload}",
                'gh --repo o/r pr comment 239 --body "@coderabbitai review"',
                'cd /tmp && gh pr comment 239 --body "@CodeRabbitAI  REVIEW"',
                'gh pr comment 239 --body "@coderabbitai rate limit and then review"',
                'gh pr comment 239 --body "@coderabbitai full review\n@coderabbitai review"',
            )
            for command in commands:
                with self.subTest(command=command):
                    self.assertDecision(
                        "deny", command, contains="手動で依頼する前に状態を確認する"
                    )

    def test_full_review_with_a_bare_review_in_the_same_line_is_denied(self):
        self.assertDecision(
            "deny", 'gh pr comment 7 --body "@coderabbitai full review and review"'
        )

    def test_full_review_after_a_completed_review_is_denied(self):
        """どれかのcommitで完走していれば、headが`Review skipped`でも`deny`。"""
        fixture = {"commits": {"a": {"check_runs": [self.DONE]},
                               "b": {"check_runs": [self.SKIPPED]}}}
        for command in (
            self.FULL,
            'gh issue comment 7 --body "@coderabbitai full review"',
            'gh pr review 7 --comment --body "@coderabbitai full review"',
            'gh api repos/o/r/issues/7/comments -f body="@coderabbitai full review"',
            'gh api /repos/o/r/issues/7/comments -f body="@coderabbitai full review"',
            'gh api https://api.github.com/repos/o/r/issues/7/comments -f body="@coderabbitai full review"',
            'gh api repos/o/r/pulls/7/comments -f body="@coderabbitai full review"',
            'gh --repo o/r pr comment 7 --body "@coderabbitai full review"',
        ):
            with self.subTest(command=command):
                self.assertDecision("deny", command, fixture, contains="投げ直さない")

    def test_reviews_are_matched_by_pull_request_number(self):
        """完走・進行中・枠切れは、summaryの番号がこのPRの物だけを数える。番号を読めない完走は人へ確認する。"""
        numbered = CodeRabbitReviewMergeGateTests.numbered
        for run in (self.DONE, self.PENDING, self.LIMITED):
            other, own = numbered(run, "/o/r/pull/77?scope=x"), numbered(run, "/o/r/pull/7?scope=x")
            with self.subTest(title=run["output"]["title"]):
                output = self._state(self.FIRST, self._first(commits={
                    "a": {"check_runs": [other]}, "b": {"check_runs": [self.SKIPPED]}}))["hookSpecificOutput"]
                self.assertNotIn("permissionDecision", output)
                self.assertDecision("ask" if run is self.LIMITED else "deny", self.FIRST, self._first((other, own)))
        # 同じcommitでは、完走の全部と、最新の1件を数える。
        later = numbered(self.SKIPPED, "/o/r/pull/77?scope=x")
        for expected, runs in (("deny", (later, self.DONE)), ("deny", (later, self.PENDING)), ("deny", (self.SKIPPED, self.DONE)),
                               ("ask", (self.LIMITED, self.PENDING)), ("deny", (self.PENDING, self.LIMITED)),
                               ("deny", ({**self.SKIPPED, "id": 1}, {**self.PENDING, "id": 2}))):
            self.assertDecision(expected, self.FIRST, self._first(runs))
        self.assertNotIn("permissionDecision",
                         self._state(self.FIRST, self._first((self.SKIPPED, self.LIMITED)))["hookSpecificOutput"])
        for runs in ((numbered(self.DONE, ""),), (numbered(self.DONE, ""), self.LIMITED, self.SKIPPED)):
            self.assertDecision("ask", self.FIRST, self._first(runs), contains="番号を読めない完走")
        self.assertDecision("deny", self.FIRST, self._first((numbered(self.DONE, ""), self.DONE)))

    def test_full_review_while_a_review_is_in_progress_is_denied(self):
        fixture = {"commits": {"a": {"check_runs": [self.PENDING]}}}
        self.assertDecision("deny", self.FULL, fixture)

    def test_a_legacy_commit_status_counts_as_completed(self):
        fixture = {"commits": {"a": {"check_runs": [], "statuses": [
            {"context": "CodeRabbit", "state": "success",
             "description": "Review completed"}]}}}
        self.assertDecision("deny", self.FULL, fixture)

    def test_full_review_after_rate_limit_or_lock_loss_is_asked_not_denied(self):
        """例外。走っていない原因が枠切れ・lock lossなら`ask`。"""
        for run in (self.LIMITED, self.LOCK_LOSS):
            with self.subTest(title=run["output"]["title"]):
                self.assertDecision(
                    "ask", self.FULL, {"commits": {"a": {"check_runs": [run]}}}
                )

    def test_full_review_on_a_pr_never_reviewed_is_asked(self):
        """決めた形でない初回の`full review`は`ask`。"""
        for fixture in (
            {"commits": {"a": {"check_runs": [self.SKIPPED]}}},
            {"commits": {"a": {"check_runs": []}}},
            {"commits": {}},
        ):
            with self.subTest(fixture=fixture):
                self.assertDecision("ask", self.FULL, fixture)

    REPO = coderabbit_gate.guard.REPOSITORY
    FIRST = f"gh pr comment 7 --repo {REPO} --body '@coderabbitai full review'"

    def _first(self, runs=(SKIPPED,), **changes):
        return {"repo": self.REPO, "files": ["AGENTS.md"], "commits": {"a": {"check_runs": list(runs)}},
                "comments": ["直した"], "bot_comments": ["`@coderabbitai full review` で依頼できる"],
                "other_comments": {"issues/comments": [
                    {"user": {"type": "User"}, "body": "済み", "created_at": "a", "updated_at": "b"},
                    {"user": {"type": "Bot"}, "body": "@coderabbitai full review"}]}, **changes}

    def test_first_full_review_passes_and_tells_how_to_confirm(self):
        """慎重に扱うpathに触れるPRへの、初めての`full review`は通し、受け付けの確かめ方を伝える。"""
        body = " --body '@coderabbitai full review'"
        for command in (self.FIRST, f"gh pr comment 7{body}", f"gh pr comment 7{body} --repo {self.REPO}"):
            for runs in ((self.SKIPPED,), ()):
                with self.subTest(command=command, runs=runs):
                    output = self._state(command, self._first(runs))["hookSpecificOutput"]
                    self.assertNotIn("permissionDecision", output)
                    self.assertIn(f"gh pr checks 7 --repo {self.REPO}`", output["additionalContext"])
                    self.assertIn("番号がこのPR", output["additionalContext"])
                    self.assertIn("check_name=CodeRabbit&filter=all'`", output["additionalContext"])

    def test_first_full_review_passes_when_this_pr_only_mentions_coderabbit(self):
        """依頼でない投稿と、本文の無い review があっても、初めての依頼として通す。"""
        fixture = self._first(comments=["@coderabbitai resolve"], other_comments={
            "pulls/7/reviews": [{"user": None, "body": None}, {"user": {"type": "User"}, "body": ""}]})
        self.assertNotIn("permissionDecision", self._state(self.FIRST, fixture)["hookSpecificOutput"])

    def test_first_full_review_reads_changed_files_like_the_merge_checks(self):
        fixture = self._first(files=["docs/a.md"], before=["AGENTS.md"])
        self.assertNotIn("permissionDecision", self._state(self.FIRST, fixture)["hookSpecificOutput"])

    def test_other_full_review_requests_still_ask(self):
        """初めての依頼と確かめられないか、決めた形でなければ`ask`のまま。"""
        unknown = {**self.SKIPPED, "output": {"title": "Something new", "summary": ""}}
        for name, fixture in (
            ("慎重に扱うpathに触れない", self._first(files=["README.md"])),
            ("ほかのrepository", self._first(repo="o/r")),
            ("枠切れ", self._first((self.LIMITED,))),
            ("枠切れとskip", self._first((self.LIMITED, self.SKIPPED))),
            ("知らない文言", self._first((unknown,))),
            ("commitを読めない", self._first(commits={})),
            ("依頼のコメントがある", self._first(comments=["@coderabbitai full review"])),
            ("コメントを読めない", self._first(comments=None)),
            ("本文に非公開がある", self._first(body="## 指摘の重さ\n\n- 非公開\n")),
            ("pathの一部だけが当たるfile名", self._first(files=["docs/x AGENTS.md"])),
            *((f"依頼が{kind}にある", self._first(other_comments={kind: [
                {"user": {"type": "User"}, "body": "@coderabbitai full review"}]}))
              for kind in ("issues/comments", "pulls/comments", "pulls/7/reviews", "pulls/7/comments")),
            *((f"直近の投稿が{kind}にある", self._first(other_comments={kind: [
                {"user": {"type": "User"}, "body": "@CodeRabbitAI resolve"}]}))
              for kind in ("issues/comments", "pulls/comments")),
            *((f"答えの形が違う {pages}", self._first(pages={"pulls/7/reviews": pages}))
              for pages in ([], {}, [{}], [[{}]], "", None)),
            ("書き直したコメントがある", self._first(other_comments={"pulls/7/comments": [
                {"user": {"type": "User"}, "body": "済み", "created_at": "a", "updated_at": "b"}]})),
            ("照会の失敗", self._first(fail=True)),
        ):
            with self.subTest(name=name):
                self.assertDecision("ask", self.FIRST, fixture)
        for command in (
            self.FIRST.replace("full review'", "full review please'"),
            self.FIRST.replace("--body '", "--body '直した\n"),
            self.FIRST.replace("gh pr", "gh issue"),
            self.FIRST.replace("comment 7", "comment"),
            self.FIRST.replace("comment 7", f"comment https://github.com/{self.REPO}/pull/7"),
            self.FIRST + " --edit-last",
            self.FIRST + "; " + self.FIRST,
            self.FIRST + " > /tmp/f",
            "GH_HOST=example.com " + self.FIRST,
            f"for i in 1 2; do {self.FIRST}; done",
            f"gh api repos/{self.REPO}/issues/7/comments -X POST -f 'body=@coderabbitai full review'",
        ):
            with self.subTest(command=command):
                self.assertDecision("ask", command, self._first())
        for runs in ((self.DONE,), (self.PENDING,)):
            self.assertDecision("deny", self.FIRST, self._first(runs))

    def test_full_review_is_asked_when_the_state_cannot_be_determined(self):
        """判定できないときは素通りさせず`ask`。`deny`でもない。"""
        completed = {"commits": {"a": {"check_runs": [self.DONE]}}}
        self.assertDecision(
            "ask", self.FULL, {**completed, "fail": True}, contains="判定できない"
        )
        # 宛先を読めない`gh api`（graphql）。
        self.assertDecision(
            "ask",
            'gh api graphql -f query="mutation { x }" -f body="@coderabbitai full review"',
            completed, contains="判定できない",
        )
        # 本文を読めない経路は`ask`。
        self.assertDecision("ask", "gh pr comment 7 --body-file -", completed)

    def test_text_without_review_still_passes_with_a_completed_review(self):
        completed = {"commits": {"a": {"check_runs": [self.DONE]}}}
        for command in (
            'gh pr comment 7 --body "@coderabbitai rate limit"',
            'gh pr comment 7 --body "@coderabbitai resolve"',
            'gh pr comment 7 --body "reviewで出た指摘を反映しました"',
        ):
            with self.subTest(command=command):
                self.assertDecision(None, command, completed)

    def test_short_body_file_option_is_read_on_comment_commands(self):
        """`gh pr comment -F -`（stdin）は読めない本文として`ask`にする。"""
        self.assertDecision("ask", "gh pr comment 7 -F -", contains="読めない")

    def test_a_later_deny_wins_over_an_earlier_ask_in_one_command(self):
        """同じcommandの先の呼び出しが`ask`でも、後ろの`deny`は`ask`に下がらない。"""
        first = 'gh pr comment 7 --body "@coderabbitai full review"'
        for second in (
            'gh pr comment 7 --body "@coderabbitai review"',
        ):
            self.assertDecision("deny", f"{first} && {second}", {})
        self.assertDecision(
            "deny", 'gh pr comment 7 --body-file - && gh pr comment 8 --body "@coderabbitai review"', {}
        )
        # `deny`が無ければ`ask`のまま。
        self.assertDecision("ask", f"{first} && gh pr comment 7 --body ok", {})

    def test_several_full_reviews_share_one_deadline(self):
        """`full review`が複数あっても、照会の合計がhookの30秒を超えない（期限は1つ）。"""
        import time as _time
        first = 'gh pr comment 7 --body "@coderabbitai full review"'
        command = f"{first} && {first} && {first}"
        started = _time.monotonic()
        # 各`gh`が遅く、期限を超える。呼び出しごとに期限を持つと30秒を超える。
        output = self._state(command, {"sleep": 8, "commits": {}})
        self.assertLess(_time.monotonic() - started, 30)
        self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "ask")

    def test_an_unreadable_body_does_not_downgrade_a_deny(self):
        """読めない経路を足しても、走った後の`full review`は`deny`のまま。"""
        completed = {"commits": {"a": {"check_runs": [self.DONE]}}}
        self.assertDecision(
            "deny",
            'gh api repos/o/r/issues/7/comments -f body="@coderabbitai full review"'
            " --input -",
            completed,
        )

    def test_only_the_latest_status_counts_as_in_progress(self):
        """statusの履歴に残る古い`pending`で、枠切れ後の再依頼を`deny`にしない。"""
        statuses = [
            {"context": "CodeRabbit", "state": "success",
             "description": "Review rate limited"},
            {"context": "CodeRabbit", "state": "pending",
             "description": "Review in progress"},
        ]
        self.assertDecision(
            "ask", self.FULL, {"commits": {"a": {"check_runs": [], "statuses": statuses}}}
        )
        self.assertDecision(
            "deny", self.FULL,
            {"commits": {"a": {"check_runs": [], "statuses": statuses[::-1]}}},
        )

    def test_gh_failure_is_not_a_pass_even_for_a_completed_review(self):
        """`gh`の失敗を「走っていない」と読まない（`ask`であって素通りではない）。"""
        self.assertDecision("ask", self.FULL, {"fail": True})

    def test_global_options_do_not_hide_the_subcommand(self):
        """**global optionで検査が抜けない**。`args[:2]`で位置から読む
        と、`gh --repo o/r pr comment`が素通りする。"""
        for command in (
            'gh --repo owner/repo pr comment 239 --body "@coderabbitai full review"',
            'gh -R owner/repo issue comment 240 --body "@coderabbitai full review"',
        ):
            with self.subTest(command=command):
                self.assertAsked(command)

    def test_trigger_on_a_later_line_is_asked(self):
        """複数行commandの2行目のreview依頼も止める。

        **`command_line.invocations`を他のhookと共有している。**改行対応で
        このhookの範囲も広がる。**広がる向きは、2行目以降の依頼を
        `ask`へ入れる側である。**
        """
        self.assertAsked('cat x\ngh pr comment 239 --body "@coderabbitai full review"')

    def test_trigger_written_in_a_heredoc_body_is_allowed(self):
        """heredocのbodyに書いた依頼文では止めない。**bashは投稿しない。**"""
        self.assertAllowed(
            "cat > note.md <<'EOF'\n"
            'gh pr comment 239 --body "@coderabbitai full review"\n'
            "EOF\n"
        )

    def test_trigger_inside_a_quoted_heredoc_substitution_is_asked(self):
        """`--body "$(cat <<'EOF' … EOF)"`の本文も見る。

        **引用の中へ入ったheredocのbodyは落とさない。**引用ごと1語として残るため、
        本文の語を見るこの判定はそこでも効く。**この形はこのリポジトリの常用形であり、
        落とすと外向きの操作を止める門が抜ける。**
        """
        self.assertAsked(
            'gh pr comment 239 --body "$(cat <<\'EOF\'\n'
            '@coderabbitai full review\n'
            'EOF\n'
            ')"'
        )

    def test_line_continuation_inside_the_body_is_still_missed(self):
        """**引用の中の`\\`改行は素通りする。**

        bashは`\\`と改行を消して1行へ繋ぐため、**この形は依頼として投稿される。**
        `segments`は引用の中を素通しし、`_review_kinds`は行ごとに見るため、
        `@coderabbitai`と`review`が別の行になる（2026-09-14に実測）。
        `command_line.segments`のdocstringに書いた形であり、
        **直したらこのtestが落ちる。**そのときはdocstringも直す。
        """
        self.assertAllowed('gh pr comment 239 --body "@coderabbitai \\\nfull review"')

    def test_body_piped_from_a_heredoc_is_still_asked(self):
        """`--body-file -`へheredocで流す形でも止める。

        **bodyを落とすとhookから本文が読めなくなるが、素通りはしない。**
        `--body-file -`はstdinであり、このhookは読めない本文をaskへ倒す
        （`_read_body`／`_check`の`unreadable`。2026-09-14に実測）。
        **「bashが実行しないから落としてよい」は、本文を読む判定には直接効かない。**
        ここが素通りに変わらないことを固定する。
        """
        self.assertAsked(
            "gh pr comment 239 --body-file - <<'EOF'\n"
            "@coderabbitai full review\n"
            "EOF\n"
        )

    def test_passthrough_words_are_allowed(self):
        """枠を消費しない語は通す。**残数確認とthreadの後始末を塞がない。**"""
        for command in (
            'gh pr comment 239 --body "@coderabbitai rate limit"',
            'gh pr comment 239 --body "@coderabbitai resolve"',
            'gh pr comment 239 --body "@coderabbitai help"',
            'gh pr comment 239 --body "@coderabbitai configuration"',
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_spelling_variants_are_asked(self):
        """表記の揺れで抜けない。**語の並びを列挙すると、`full-review`を通してしまう。**"""
        for command in (
            'gh pr comment 239 --body "@coderabbitai full-review"',
            'gh pr comment 239 --body "@CodeRabbitAI FULL REVIEW"',
            'gh pr comment 239 --body "  @coderabbitai   full review  "',
        ):
            with self.subTest(command=command):
                self.assertAsked(command)

    def test_passthrough_word_does_not_grant_immunity(self):
        """`rate limit`で始めて後ろに`review`を置く形を止める。

        **免除listを先に見ると、これを通してしまう。**
        """
        self.assertAsked(
            'gh pr comment 239 --body "@coderabbitai rate limit and then full review"'
        )

    def test_review_on_another_line_is_allowed(self):
        """mentionと同じ行に`review`が無ければ通す。

        指摘への返信は別の行で`review`に触れる。**行単位で見る理由である。**
        """
        self.assertAllowed(
            'gh pr comment 239 --body "確認しました\nreviewで出た指摘を反映\n@coderabbitai resolve"'
        )

    def test_mention_without_command_is_allowed(self):
        """`@coderabbitai`だけではreviewが始まらない。止めない。"""
        self.assertAllowed('gh pr comment 239 --body "@coderabbitai"')

    def test_mention_elsewhere_in_body_is_allowed(self):
        """`@coderabbitai`の無い本文の`review`で止めない。

        指摘への返信は「reviewで出た指摘を反映した」のような文を含む。
        **返信を塞ぐと、threadの後始末ができなくなる。**
        """
        for command in (
            'gh pr comment 239 --body "reviewで出た指摘を反映しました"',
            'gh pr comment 239 --body "full review の結果を記録します"',
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_compound_command_is_inspected(self):
        """`cd x && gh pr comment ...`の形を素通りさせない。

        `if`条件で`Bash(gh *)`へ絞るとこの形が抜ける。絞らない理由である。
        """
        self.assertAsked(
            'cd /tmp && gh pr comment 239 --body "@coderabbitai full review"'
        )

    def test_quoted_command_is_not_inspected(self):
        """`echo`の引数として書かれた形は実行ではない。止めない。"""
        self.assertAllowed(
            'echo gh pr comment 239 --body "@coderabbitai full review"'
        )

    def test_api_field_is_inspected(self):
        """`gh api`の`-f body=...`でも止める。**commentはこの経路でも投げられる。**"""
        self.assertAsked(
            'gh api repos/o/r/issues/1/comments -f body="@coderabbitai full review"'
        )

    def test_body_file_is_read(self):
        """`--body-file`の中身を読んで判定する。"""
        with tempfile.TemporaryDirectory() as work:
            path = Path(work) / "body.md"
            path.write_text("@coderabbitai full review\n", encoding="utf-8")
            self.assertAsked(f'gh pr comment 239 --body-file {path}')

    def test_an_unreadable_body_is_asked_not_allowed(self):
        """本文を読めない呼び出しを素通りさせない。**askする。**

        **`-F body=@-`は意図して選べる経路であり、素通りさせると、外したい側が自分で選べる穴になる。**
        **判定は`deny`ではなく`ask`である。**誤検知の代償は人への確認1回で、
        見逃しの代償はこのhookが在る理由そのものである。
        """
        for command in (
            "gh pr comment 1 --body-file /nonexistent/body.md",
            "gh api repos/o/r/issues/1/comments --input /nonexistent/body.json",
            "gh api -X POST repos/o/r/issues/1/comments -F body=@/nonexistent/b.txt",
            "gh pr comment 1 --body-file -",
            "gh api -X POST repos/o/r/issues/1/comments -F body=@-",
        ):
            with self.subTest(command=command):
                self.assertAsked(command, contains="読めない")

    def test_a_readable_body_without_review_is_still_allowed(self):
        """**読めた本文にreviewが無ければ素通りする。**askを一律にはしない。"""
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "b.md"
            body.write_text("@coderabbitai rate limit", encoding="utf-8")
            self.assertAllowed(f"gh pr comment 1 --body-file {body}")
            payload = Path(directory) / "b.json"
            payload.write_text('{"body": "@coderabbitai rate limit"}', encoding="utf-8")
            self.assertAllowed(
                f"gh api repos/o/r/issues/1/comments --input {payload}"
            )

    def test_unrelated_commands_are_allowed(self):
        """CodeRabbitに関係しない`gh`と読み取りを通す。"""
        for command in (
            "gh pr view 239 --json body",
            'gh pr comment 239 --body "通常のコメント"',
            "gh pr merge 239 --squash --subject s --body-file /tmp/x",
            "git status",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_broken_input_does_not_block(self):
        """hookの入力が壊れていても止めない。"""
        result = subprocess.run(
            [sys.executable, CODERABBIT_GATE],
            input="{ not json", capture_output=True, text=True,
            encoding="utf-8", errors="replace", timeout=60,
        )
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stdout.strip(), "")
        # **握りつぶさない。**素通りの動作は変えずに、理由をstderrへ残す。
        self.assertIn("coderabbit_gate:", result.stderr)

    def test_invalid_utf8_input_is_recorded(self):
        """不正なUTF-8の入力も分類して記録する。**素通りの動作は変えない。**"""
        result = subprocess.run(
            [sys.executable, CODERABBIT_GATE],
            input=b"\xff\xfe not utf-8", capture_output=True, timeout=60,
        )
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stdout.decode("utf-8", "replace").strip(), "")
        self.assertIn("coderabbit_gate:", result.stderr.decode("utf-8", "replace"))

    def test_non_mapping_input_does_not_raise(self):
        """妥当なJSONでもmappingでない入力で落ちない。

        `payload.get`／`tool_input.get`は`AttributeError`を出す。
        **hookが例外で落ちると、止めているはずの判定が走らない。**
        """
        for payload in ("[]", '"text"', "null", '{"tool_input": ["x"]}',
                        '{"tool_input": "x"}'):
            with self.subTest(payload=payload):
                result = subprocess.run(
                    [sys.executable, CODERABBIT_GATE],
                    input=payload, capture_output=True, text=True,
                    encoding="utf-8", errors="replace", timeout=60,
                )
                self.assertEqual(result.returncode, 0, payload)
                self.assertEqual(result.stdout.strip(), "", payload)

    def test_read_only_api_method_is_allowed(self):
        """読み取りと明示した`gh api`は見ない。**commentを投げられない。**

        `-f`を付けると`gh`は既定でPOSTになるが、`-X GET`を明示すると読み取りである。
        """
        for command in (
            'gh api -X GET repos/o/r/issues -f body="@coderabbitai full review"',
            'gh api --method HEAD repos/o/r -f body="@coderabbitai full review"',
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_write_api_method_is_still_inspected(self):
        """書き込みのmethodと、method未指定は引き続き見る。"""
        for command in (
            'gh api -X POST repos/o/r/issues/1/comments -f body="@coderabbitai full review"',
            'gh api repos/o/r/issues/1/comments -f body="@coderabbitai full review"',
            'gh api graphql -f query="mutation { x(body: \\"@coderabbitai full review\\") }"',
        ):
            with self.subTest(command=command):
                self.assertAsked(command)

    def test_later_write_method_is_not_masked_by_an_earlier_read(self):
        """`-X GET -X POST`を読み取り扱いにしない。**`gh`は最後の`-X`を使う。**

        `any()`で見ると先頭の`get`が後ろの`post`を隠し、**承認を経ずに素通りする**
        （2026-08-28に実測）。
        """
        self.assertAsked(
            "gh api -X GET -X POST repos/o/r/issues/1/comments"
            ' -f body="@coderabbitai full review"'
        )

    def test_read_method_declared_last_is_asked(self):
        """`-X`が2つ以上あれば、最後が読み取りでも`ask`にする（判断：TL）。

        `-X POST -X GET`で`gh`が投げるのはGETであり、止めすぎの側である。
        **どれが効くかの読み方に頼らない。**つなげた`-XPOST`を読み落とすと、
        `-X GET -XPOST`が読み取り扱いで素通りする。
        """
        self.assertAsked(
            "gh api -X POST -X GET repos/o/r/issues/1/comments"
            ' -f body="@coderabbitai full review"'
        )

    def test_input_file_is_read(self):
        """`gh api --input <file>`の本文を読む。

        **値がpathであって本文ではないため、`BODY_OPTIONS`では拾えない。**
        見ないと、`--input`へ本文を置けば素通りする（2026-08-28に実測）。
        """
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.json"
            body.write_text(
                '{"body": "@coderabbitai full review"}', encoding="utf-8"
            )
            self.assertAsked(
                f"gh api repos/o/r/issues/1/comments --input {body}"
            )
            harmless = Path(directory) / "ok.json"
            harmless.write_text(
                '{"body": "@coderabbitai rate limit"}', encoding="utf-8"
            )
            self.assertAllowed(
                f"gh api repos/o/r/issues/1/comments --input {harmless}"
            )

    def test_input_file_is_parsed_as_json(self):
        """`--input`のfileをJSONとして解き、本文の改行で行を分けてから分類する。

        **JSONのまま分類すると、改行が`\\n`の2文字になり全体が1行になる。**
        mentionの行に無関係な文の`review`が入り、正当な`full review`の初回が`bare`で`deny`される。
        """
        text = (
            "@coderabbitai full review\n\n"
            "Fixes for the points raised in the previous review."
        )
        raw = json.dumps({"body": text})
        self.assertNotIn("\n", raw)
        self.assertEqual(coderabbit_gate._review_kinds(raw), {"full", "bare"})
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.json"
            body.write_text(raw, encoding="utf-8")
            texts, unreadable = coderabbit_gate._texts(
                ["repos/o/r/issues/1/comments", "--input", str(body)], is_api=True
            )
            self.assertEqual(unreadable, [])
            kinds = set()
            for found in texts:
                kinds |= coderabbit_gate._review_kinds(found)
            self.assertEqual(kinds, {"full"})
            self.assertAsked(f"gh api repos/o/r/issues/1/comments --input {body}")

    def test_input_file_strings_outside_body_are_read(self):
        """top levelの`body`が無い形（GraphQLの`query`・`variables`、PRのreviewの`comments[].body`）も見る。

        **`body`が無いことを理由に`ask`へ下げない。**下げると、規則に反する依頼の`deny`が`ask`になる。
        同じkeyが2回あるJSONは、`json.loads`の既定では後の値だけが残る。**全部の値を見る。**
        """
        cases = (
            ("graphql.json", json.dumps({
                "query": "mutation($b: String!) { addComment(input: {subjectId: \"x\", body: $b}) { clientMutationId } }",
                "variables": {"b": "@coderabbitai review"},
            }), "gh api graphql --input {}"),
            ("review.json", json.dumps({
                "event": "COMMENT",
                "comments": [{"path": "a.py", "line": 1, "body": "@coderabbitai review"}],
            }), "gh api repos/o/r/pulls/1/reviews --input {}"),
            ("duplicate.json", '{"body": "@coderabbitai review", "body": "ok"}',
             "gh api repos/o/r/issues/1/comments --input {}"),
        )
        with tempfile.TemporaryDirectory() as directory:
            for name, content, command in cases:
                with self.subTest(name=name):
                    path = Path(directory) / name
                    path.write_text(content, encoding="utf-8")
                    self.assertDecision(
                        "deny", command.format(path),
                        contains="手動で依頼する前に状態を確認する",
                    )

    def test_only_real_line_breaks_split_lines(self):
        """行は`\\r\\n`・`\\r`・`\\n`だけで分ける。

        **`splitlines()`はU+2028などでも切る。**`splitlines()`で分けると、mentionと`review`の間に置いた字で別の行になり、素通りする。
        """
        for separator in (" ", " ", "\x0b", "\x0c", "\x1c", "\x1d", "\x1e", "\x85"):
            with self.subTest(separator=repr(separator)):
                self.assertEqual(
                    coderabbit_gate._review_kinds(f"@coderabbitai{separator}review"), {"bare"}
                )
        for separator in ("\r\n", "\r", "\n"):
            with self.subTest(separator=repr(separator)):
                self.assertEqual(
                    coderabbit_gate._review_kinds(f"@coderabbitai{separator}review"), set()
                )
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "body.json"
            path.write_text(json.dumps({"body": "@coderabbitai full review"}), encoding="utf-8")
            self.assertAsked(f"gh api repos/o/r/issues/1/comments --input {path}")

    def test_input_file_that_cannot_be_judged_asks(self):
        """解けないJSON（入れ子が深すぎるものを含む）と、文字列が1つも無いJSONは`ask`。

        `json.loads`が`RecursionError`を出すほど深いJSONも`ask`にする。
        """
        deep = '{"body": "@coderabbitai review", "x": ' + "[" * 100000 + "]" * 100000 + "}"
        with tempfile.TemporaryDirectory() as directory:
            for name, content in (
                ("broken.json", '{"body": "@coderabbitai full review"'),
                ("plain.txt", "@coderabbitai rate limit"),
                ("deep.json", deep),
                ("numbers.json", '{"body": 1, "n": [2, null, true]}'),
                ("empty.json", "[]"),
            ):
                with self.subTest(name=name):
                    path = Path(directory) / name
                    path.write_text(content, encoding="utf-8")
                    self.assertAsked(
                        f"gh api repos/o/r/issues/1/comments --input {path}",
                        contains="読めない",
                    )

    def test_deeply_nested_input_file_is_still_read(self):
        """`json.loads`が解ける深さの入れ子は、辿って分類する。**再帰で辿るとhookが落ちる**（3000段で再現した）。"""
        deep = '{"body": "@coderabbitai review", "x": ' + "[" * 3000 + "]" * 3000 + "}"
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "deep.json"
            path.write_text(deep, encoding="utf-8")
            self.assertDecision(
                "deny", f"gh api repos/o/r/issues/1/comments --input {path}",
                contains="手動で依頼する前に状態を確認する",
            )

    def test_body_file_that_is_not_utf8_asks(self):
        """UTF-8でない本文のfileは`ask`。**`UnicodeDecodeError`は`OSError`ではないので、`OSError`だけを受けるとhookが落ちる。**"""
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "b.bin"
            path.write_bytes(b"@coderabbitai review \xff\xfe")
            for command in (
                f"gh pr comment 1 --body-file {path}",
                f"gh api repos/o/r/issues/1/comments --input {path}",
                f"gh api -X POST repos/o/r/issues/1/comments -F body=@{path}",
            ):
                with self.subTest(command=command):
                    self.assertAsked(command, contains="読めない")

    def test_field_value_from_a_file_is_read(self):
        """`-F key=@<path>`の値をfileから読む。

        **`key=@path`という文字列のままでは`@coderabbitai`を含まないため素通りする**
        （2026-08-28に実測）。
        """
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.txt"
            body.write_text("@coderabbitai full review", encoding="utf-8")
            for option in ("-F", "--field"):
                with self.subTest(option=option):
                    self.assertAsked(
                        f"gh api -X POST repos/o/r/issues/1/comments"
                        f" {option} body=@{body}"
                    )

    def test_raw_field_does_not_expand_at_sign(self):
        """`-f`／`--raw-field`の`@`をfileとして読まない。

        **`gh`は`-f`の値を文字列のまま送る**（`gh api --help`で確認した）。
        fileとして読むと、**実際には送られない内容でaskを出す**ことになる。
        """
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.txt"
            body.write_text("@coderabbitai full review", encoding="utf-8")
            for option in ("-f", "--raw-field"):
                with self.subTest(option=option):
                    self.assertAllowed(
                        f"gh api -X POST repos/o/r/issues/1/comments"
                        f" {option} body=@{body}"
                    )

    def test_body_source_is_named_on_stderr(self):
        """読めなかった経路の名前を記録へ残す。

        **読める経路は3つある。**どれが読めなかったかを書かないと、記録から
        経路を辿れない。
        """
        for command, name in (
            (
                "gh api repos/o/r/issues/1/comments"
                " --input /nonexistent/b.json",
                "--input",
            ),
            (
                "gh api -X POST repos/o/r/issues/1/comments"
                " -F body=@/nonexistent/b.txt",
                "-F",
            ),
        ):
            with self.subTest(name=name):
                payload = json.dumps(
                    {"tool_name": "Bash", "tool_input": {"command": command}}
                )
                result = subprocess.run(
                    [sys.executable, CODERABBIT_GATE], input=payload,
                    capture_output=True, text=True,
                    encoding="utf-8", timeout=60,
                )
                # **askで止めたうえで**、経路の名前を記録へ残す。
                decision = json.loads(result.stdout.strip())
                self.assertEqual(
                    decision["hookSpecificOutput"]["permissionDecision"], "ask"
                )
                self.assertIn(name, result.stderr)

    def test_an_unreadable_body_is_recorded_on_stderr(self):
        """読めない`--body-file`をaskで止めつつ、**理由をstderrへも残す。**

        AGENTS.mdの「エラーを握りつぶさず、分類、ログ、カウンタを用意する」に従う。
        **askの診断文と、stderrの記録の両方に残す。**前者は人が読み、後者は後から辿る。
        """
        payload = json.dumps({
            "tool_name": "Bash",
            "tool_input": {"command": "gh pr comment 1 --body-file /nonexistent/x.md"},
        })
        result = subprocess.run(
            [sys.executable, CODERABBIT_GATE],
            input=payload, capture_output=True, text=True,
            encoding="utf-8", errors="replace", timeout=60,
        )
        self.assertEqual(result.returncode, 0)
        decision = json.loads(result.stdout.strip())
        self.assertEqual(
            decision["hookSpecificOutput"]["permissionDecision"], "ask"
        )
        self.assertIn("--body-file", _reason(decision))
        self.assertIn("coderabbit_gate:", result.stderr)
        self.assertIn("--body-file", result.stderr)

    def test_no_bypass_environment_variable(self):
        """**環境変数で無効化できないことを確認する。**

        このhookは`DESKCAT_SKIP_*`を意図して持たない。
        **AIが自分で外せる抑制は抑制ではない。**
        """
        command = 'gh pr comment 239 --body "@coderabbitai full review"'
        for name in (
            "DESKCAT_SKIP_GH_GUARD",
            "DESKCAT_SKIP_CODERABBIT_GATE",
        ):
            with self.subTest(name=name):
                code, output = _invoke(CODERABBIT_GATE, command, environment={name: "1"})
                self.assertEqual(code, 0)
                self.assertIsNotNone(output, f"{name}で素通りした")
                self.assertEqual(
                    output["hookSpecificOutput"]["permissionDecision"], "ask"
                )


class CodeRabbitGateBackslashTests(unittest.TestCase):
    """`gh api`の本文の値にbackslashが1つでもあれば、語の有無によらず`ask`にする（判断：TL）。

    GraphQLの`query`の文字列リテラルのescapeで、今の判定をすり抜ける形を止める。
    `coderabbit`の語そのものをescapeで書く形も含む。
    **読み解かない。**ほかの判定は変えず、それで通るものだけを`ask`に上げる。
    見るのは本文の値だけである（`-f`／`-F`の値、`-F key=@<path>`のfileの中身、`--input`のJSONを解いた文字列）。
    `--jq`などの本文でない値と宛先のpathは見ない。
    """

    B = "\\"  # GraphQLのリテラルの中のbackslash

    @classmethod
    def _query(cls, literal):
        return (
            'mutation { addComment(input: {subjectId: "PR_x", body: "%s"}) '
            "{ clientMutationId } }" % literal
        )

    def _decision(self, command):
        code, output = _invoke(CODERABBIT_GATE, command)
        self.assertEqual(code, 0, command)
        return None if output is None else output["hookSpecificOutput"]["permissionDecision"]

    def test_escaped_bodies_are_not_passed(self):
        """escapeを含む本文と、読み方を誤りやすい書き方。どれも素通りしない。"""
        B = self.B
        a = self._query("@coderabbitai " + B + "u0072eview")
        for name, command, expected in (
            ("A（実際はbare）", "gh api graphql -f " + shlex.quote("query=" + a), "ask"),
            ("B（実際はfull）", "gh api graphql -f " + shlex.quote(
                "query=" + self._query("@coderabbitai full" + B + "u0020review")), "ask"),
            # 残る形：escapeを含む正当な`full review`は、生の文の`review`で`deny`になる。
            ("C（実際はfull）", "gh api graphql -f " + shlex.quote(
                "query=" + self._query("@coderabbitai " + B + "u0066ull review")), "deny"),
            ("D（実際はbare）", "gh api graphql -f " + shlex.quote(
                "query=" + self._query("@coderabbitai " + B + "u0072eview" + B + "n full review")), "ask"),
            # 残る形：`review`の無い本文を、生の文で`bare`と読む（止めすぎの側）。
            ("E（実際はreviewなし）", "gh api graphql -f " + shlex.quote(
                "query=" + self._query("@coderabbitai full" + B + "n review")), "deny"),
            ("F（escapeなし）", "gh api graphql -f " + shlex.quote(
                "query=" + self._query("@coderabbitai full review")), "ask"),
            ("block string", "gh api graphql -f " + shlex.quote(
                'query=mutation { a(body: """@coderabbitai ' + B + 'u0072eview""") }'), "ask"),
            ("まとめたoption", "gh api -iX POST graphql -f " + shlex.quote("query=" + a), "ask"),
            ("宛先のquery string", "gh api 'graphql?x=1' -f " + shlex.quote("query=" + a), "ask"),
            ("RESTのquery=", "gh api repos/o/r/issues/1/comments -f "
             + shlex.quote('query=@coderabbitai "full review"'), "ask"),
            ("大文字", "gh api graphql -f " + shlex.quote(
                "query=" + self._query("@CodeRabbitAI " + B + "u0072eview")), "ask"),
        ):
            with self.subTest(case=name):
                self.assertEqual(self._decision(command), expected, command)

    def test_file_bodies_are_read(self):
        """`--input`（JSONを解いた文字列）と`-F key=@<path>`で読むfileの中身も見る。"""
        a = self._query("@coderabbitai " + self.B + "u0072eview")
        with tempfile.TemporaryDirectory() as directory:
            payload = Path(directory) / "a.json"
            payload.write_text(json.dumps({"query": a}), encoding="utf-8")
            raw = Path(directory) / "a.graphql"
            raw.write_text(a, encoding="utf-8")
            for command in (
                f"gh api graphql --input {payload}",
                f"gh api graphql -F query=@{raw}",
                f"gh api graphql --field=query=@{raw}",
            ):
                with self.subTest(command=command):
                    self.assertEqual(self._decision(command), "ask")

    def test_word_without_backslash_is_judged_as_before(self):
        """語はあるがbackslashが無い`gh api`は、本文の語で判定する（`rate limit`は素通り）。"""
        with tempfile.TemporaryDirectory() as directory:
            payload = Path(directory) / "r.json"
            payload.write_text('{"body": "@coderabbitai rate limit"}', encoding="utf-8")
            for command in (
                "gh api repos/o/r/issues/1/comments -f 'body=@coderabbitai rate limit'",
                f"gh api repos/o/r/issues/1/comments --input {payload}",
                "gh api graphql -f " + shlex.quote(
                    "query=" + self._query("@coderabbitai rate limit")),
            ):
                with self.subTest(command=command):
                    self.assertIsNone(self._decision(command))
        # 同じ`rate limit`でも、backslashがあれば`ask`（escapeの中身を判定しきれないため）。
        self.assertEqual(self._decision(
            "gh api graphql -f " + shlex.quote(
                "query=" + self._query("@coderabbitai rate limit" + self.B + "n"))
        ), "ask")

    def test_backslash_outside_the_body_is_not_read(self):
        """本文でない値（`--jq`）のbackslashと、`--input`のJSONのescapeでは`ask`にしない（TLの判断）。

        CodeRabbitの状態を読むだけの呼び出しと、複数行の本文の`--input`は通る。
        GraphQLの`query`の`\\u0072`は、JSONを解いた後も残るので`ask`になる。
        """
        for command in (
            "gh api \"repos/o/r/commits/abc/check-runs\" --jq "
            + shlex.quote('.check_runs[]|select(.app.slug=="coderabbitai")|"' + self.B
                          + '(.status) ' + self.B + '(.conclusion)"'),
            "gh api --paginate repos/o/r/issues/1/comments --jq "
            + shlex.quote('.[]|select(.user.login=="coderabbitai[bot]")|"' + self.B + '(.created_at)"'),
        ):
            with self.subTest(command=command):
                self.assertIn(self.B, command)
                self.assertIsNone(self._decision(command))
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "b.json"
            body.write_text(
                json.dumps({"body": "CodeRabbit のreview枠\n二行目"}), encoding="utf-8"
            )
            self.assertIn(self.B, body.read_text(encoding="utf-8"))
            self.assertIsNone(self._decision(
                f"gh api -X PATCH repos/o/r/issues/947 --input {body}"
            ))
            query = Path(directory) / "q.json"
            query.write_text(
                json.dumps({"query": self._query("@coderabbitai " + self.B + "u0072eview")}),
                encoding="utf-8",
            )
            self.assertEqual(self._decision(f"gh api graphql --input {query}"), "ask")

    def test_escaped_word_is_not_passed(self):
        """語そのものをescapeで書く形は、`-f`でも`--input`でも`ask`になる。"""
        B = self.B
        query = self._query("@" + B + "u0063oderabbitai " + B + "u0072eview")
        self.assertNotIn("coderabbit", query.lower())
        self.assertEqual(self._decision(
            "gh api graphql -f " + shlex.quote("query=" + query)), "ask")
        with tempfile.TemporaryDirectory() as directory:
            payload = Path(directory) / "w.json"
            payload.write_text(json.dumps({"query": query}), encoding="utf-8")
            self.assertEqual(self._decision(f"gh api graphql --input {payload}"), "ask")

    def test_backslash_without_the_word_is_asked(self):
        """語の無い本文でも、backslashがあれば`ask`になる（意図どおり。判断：TL）。"""
        B = self.B
        for command in (
            "gh api graphql -f " + shlex.quote("query=" + self._query("hello " + B + "u0072eview")),
            "gh api repos/o/r/issues/1/comments -f " + shlex.quote("body=C:" + B + "path"),
        ):
            with self.subTest(command=command):
                self.assertEqual(self._decision(command), "ask")

    def test_api_without_backslash_is_allowed(self):
        """backslashも`coderabbit`の語も無い`gh api`は通る。"""
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "n.json"
            body.write_text(json.dumps({"body": "日本語の本文\n二行目"}), encoding="utf-8")
            self.assertIsNone(self._decision(f"gh api -X PATCH repos/o/r/issues/1 --input {body}"))
        for command in (
            "gh api graphql -f " + shlex.quote("query=" + self._query("hello review")),
            "gh api repos/o/r/issues/1/comments -f 'body=thanks'",
            "gh api -X POST repos/o/r/issues/1/labels -f 'labels[]=bug'",
        ):
            with self.subTest(command=command):
                self.assertIsNone(self._decision(command))

    def test_read_only_api_is_still_allowed(self):
        """読み取りと明示した`gh api`は、`coderabbit`の語があっても見ない。"""
        self.assertIsNone(self._decision(
            "gh api -X GET repos/o/r/commits/abc/check-runs -f 'check_name=CodeRabbit'"
        ))


class CodeRabbitGateUnreadableFormsTests(unittest.TestCase):
    """hookが読み切れない形は、読み解かずに少なくとも`ask`にする（判断：TL）。

    `$'...'`の形は、backslashの`ask`でも止まる。
    """

    REVIEW = "@coderabbitai review"
    FULL = "@coderabbitai full review"

    def _decision(self, command, cwd=None):
        code, output = _invoke(CODERABBIT_GATE, command, cwd=cwd)
        self.assertEqual(code, 0, command)
        return None if output is None else output["hookSpecificOutput"]["permissionDecision"]

    def assertAtLeastAsk(self, command, cwd=None):
        self.assertIn(self._decision(command, cwd), ("ask", "deny"), command)

    def test_issue_body_six_forms(self):
        """次の1〜6の形は、少なくとも`ask`になる。"""
        mutation = (
            'query=mutation { addComment(input: {subjectId: "PR_x", body: "%s"}) '
            "{ clientMutationId } }" % self.REVIEW
        )
        for name, command in (
            ("1 -fbody=", "gh api repos/o/r/issues/5/comments -fbody=" + shlex.quote(self.REVIEW)),
            ("1 -fquery=", "gh api graphql -f" + shlex.quote(mutation)),
            ("1 -if", "gh api graphql -if " + shlex.quote(mutation)),
            ("2 $'...'", "gh api repos/o/r/issues/5/comments -f $'body=@coderabbitai \\x72eview'"),
            ("3 -X GET の mutation", "gh api -X GET graphql -f " + shlex.quote(mutation)),
            ("4 変数", "BS='\\'; gh api graphql -f \"query=@coderabbitai ${BS}u0072eview\""),
            ("4 コマンド置換", 'gh api graphql -f query="$(cat q.graphql)"'),
            ("5 値が -f", "gh api repos/o/r/issues/5/comments --template -f -f "
             + shlex.quote("body=" + self.REVIEW)),
            ("6 -X GET -XPOST", "gh api -X GET -XPOST repos/o/r/issues/5/comments -f "
             + shlex.quote("body=" + self.REVIEW)),
        ):
            with self.subTest(case=name):
                self.assertAtLeastAsk(command)

    def test_item1_four_forms(self):
        """次の形は`ask`になる。"""
        for name, command in (
            ("alias set", "gh alias set rv " + shlex.quote(
                'pr comment 5 --body "%s"' % self.REVIEW)),
            ("alias import", "gh alias import aliases.yml"),
            ("curl と gh auth token", 'curl -X POST -H "Authorization: token $(gh auth token)" '
             "https://api.github.com/repos/o/r/issues/5/comments -d "
             + shlex.quote(json.dumps({"body": self.REVIEW}))),
            ("curl と -d @file", 'curl -X POST -H "Authorization: token $T" '
             "https://api.github.com/repos/o/r/issues/5/comments -d @in.json"),
            ("wget", "wget --post-file=in.json https://api.github.com/repos/o/r/issues/5/comments"),
            ("{branch}", "gh api repos/o/r/issues/5/comments -F 'body=full review {branch}'"),
        ):
            with self.subTest(case=name):
                self.assertEqual(self._decision(command), "ask", command)

    def test_self_review_round1_forms(self):
        """aliasの前後のoption、`{owner}`・`{repo}`、tokenの別の出し方も通さない。"""
        for name, command, expected in (
            ("alias の後の option", "gh alias --help=false set rv 'pr view 5'", "deny"),
            ("alias の前の option", "gh --flag alias set rv 'pr view 5'", "deny"),
            ("{repo}", "gh api repos/x/y/issues/5/comments -F 'body=hi @coderabbitai {repo}'", "ask"),
            ("{owner}", "gh api repos/x/y/issues/5/comments -F 'body={owner}'", "ask"),
            ("auth の引用", 'gh auth "token"', "ask"),
            ("auth status -t", "gh auth status -t", "ask"),
            ("auth status --show-token", "gh auth status --show-token", "ask"),
            ("auth status -at", "gh auth status -at", "ask"),
            ("status の前の option", "gh auth --help=false status --show-token", "ask"),
            ("置換の中の status -t", 'python3 x.py "$(gh auth status --show-token 2>&1)"', "ask"),
        ):
            with self.subTest(case=name):
                self.assertEqual(self._decision(command), expected, command)
        # tokenを出さない`gh auth status`は通る。
        for command in ("gh auth status", "gh auth status -a", "gh auth status -h github.com",
                        "gh auth status --json hosts --template '-total: {{len .hosts}}'"):
            self.assertIsNone(self._decision(command))

    def test_cd_and_relative_input(self):
        """`cd`の先の相対pathの`--input`を、hookの作業dirの無害なfileで読み違えない。"""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "sub").mkdir()
            (root / "in.json").write_text(json.dumps({"body": "hello"}), encoding="utf-8")
            (root / "sub" / "in.json").write_text(json.dumps({"body": self.FULL}), encoding="utf-8")
            # `cd`が無ければ、作業dirのfileを読んで通す。
            self.assertIsNone(self._decision(
                "gh api repos/o/r/issues/5/comments --input in.json", cwd=directory))
            for command in (
                "cd sub && gh api repos/o/r/issues/5/comments --input in.json",
                "pushd sub; gh api repos/o/r/issues/5/comments --input=in.json",
            ):
                with self.subTest(command=command):
                    self.assertEqual(self._decision(command, cwd=directory), "ask")
            # 絶対pathなら、`cd`があっても読める。
            self.assertIsNone(self._decision(
                f"cd sub && gh api repos/o/r/issues/5/comments --input {root / 'in.json'}",
                cwd=directory))

    def test_literal_bare_review_is_still_denied(self):
        """読み切れない印があっても、literalに読めた`full`の無い`review`は`deny`のまま（下げない）。"""
        for command in (
            "gh api repos/o/r/issues/5/comments -f " + shlex.quote("body=" + self.REVIEW) + ' -H "X: $V"',
            "gh api -X GET -XPOST repos/o/r/issues/5/comments -f " + shlex.quote("body=" + self.REVIEW),
            "gh alias set rv x && gh pr comment 5 --body " + shlex.quote(self.REVIEW),
            "curl https://api.github.com/x && gh pr comment 5 --body " + shlex.quote(self.REVIEW),
        ):
            with self.subTest(command=command):
                self.assertEqual(self._decision(command), "deny")

    def test_usual_forms_are_not_asked(self):
        """普段の書き方は`ask`にならない（止めすぎの側の確かめ）。"""
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.md"
            body.write_text("thanks", encoding="utf-8")
            payload = Path(directory) / "body.json"
            payload.write_text(json.dumps({"body": "thanks"}), encoding="utf-8")
            # `$`で止めたときの文が勧める、ページ送りの書き方。metadataのhookの確認も出ない。
            page = "gh api graphql -f 'query={viewer{issues(first:9,after:\"abc\"){nodes{id}}}}'"
            self.assertEqual(_invoke(GH_GUARD, page), (0, None))
            for command in (
                page,
                f"gh pr comment 5 --body-file {body}",
                f"gh issue comment 5 --body-file {body}",
                f"cd {directory} && gh pr comment 5 --body-file {body}",
                f"gh api -X PATCH repos/o/r/issues/1 --input {payload}",
                "gh pr view 5 --json title,body",
                "gh issue view 963 --comments",
                "gh api repos/o/r/pulls/5/commits --paginate --jq '.[].sha'",
                "gh api -H 'Accept: application/vnd.github+json' repos/o/r/pulls/5",
                "gh api -X GET repos/o/r/commits/abc/check-runs -f 'check_name=CodeRabbit'",
                "gh api repos/{owner}/{repo}/pulls/5",
                "cd sub && gh api repos/o/r/pulls/5",
                "gh alias list",
                "curl -s https://example.com/",
            ):
                with self.subTest(command=command):
                    self.assertIsNone(self._decision(command))

    def test_any_expansion_in_api_is_denied_even_when_reading(self):
        """`gh api`の引数に`$`かバッククォートがあれば、読むだけの呼び出しでも`deny`にし、書き直させる。

        読むだけの変数を許す線（書き込みになりうる呼び出しだけで見る、素の変数だけを許す）は、
        新しい素通りを生む。`shlex`は`$'raw-field'`を
        `$raw-field`にするので、素の変数と見分けられない。**読むだけの呼び出しは、宛先と値を
        literalで書けば通る。**
        """
        inner = "gh api repos/o/r/issues/5/comments -f body=x --jq .id"
        for command in (
            # 止めすぎの側（意図どおり）：読むだけの変数。
            "gh api repos/$R/commits/$SHA/check-runs",
            "gh api -X GET repos/$R/pulls/5",
            'gh api "repos/o/r/pulls/$N/commits" --jq ".[].sha"',
            # 書き込みの変数。
            'gh api repos/o/r/issues/5/comments -f "body=$X"',
            'gh api repos/$R/issues/5/comments -F "body=@$F"',
            "gh api graphql -f 'query=query($o:String!){repository(owner:$o,name:\"r\"){id}}' -F o=x",
            # 置換・バッククォートの中の書き込み、固定の綴りで作るoption。
            f'gh api "repos/o/r/pulls/$({inner})"',
            f'gh api repos/o/r/pulls/5 --jq "$({inner})"',
            f'gh api "repos/o/r/pulls/`{inner}`"',
            f'gh api -X GET "repos/o/r/pulls/$({inner})"',
            "gh api repos/o/r/issues/5/comments $'-f' 'body=hello'",
            "gh api repos/o/r/issues/5/comments $\"-f\" 'body=hello'",
            "gh api repos/o/r/issues/5/comments${IFS}-f${IFS}body=hello",
            "gh api repos/o/r/issues/5/comments $'-X' $'POST'",
            # 中身が英字で始まる`$'…'`・`$"…"`、括弧の無い`$IFS`、optionを入れた変数。
            "gh api repos/o/r/issues/5/comments --$'raw-field' 'body=hello'",
            "gh api repos/o/r/issues/5/comments --$\"raw-field\" 'body=hello'",
            "gh api $\"graphql\" --$'raw-field' 'query={viewer{login}}'",
            "gh api repos/o/r/issues/5/comments$IFS-f$IFS'body=hello'",
            "X=-f; gh api repos/o/r/issues/5/comments $X 'body=hello'",
            # `full review`の依頼と、読み切れないほかの印が重なっても、書き直しを先にする。
            "gh api repos/o/r/issues/5/comments -f " + shlex.quote("body=" + self.FULL) + ' -H "X: $V"',
            "gh api -XPOST repos/$R/issues/5/comments -F 'body={owner}'",
            # 先の呼び出しが`ask`でも、`deny`を返す。
            "gh auth token ; gh api repos/$R/pulls/5",
            # `;`が前の語に付くと後ろのcommandの`$`も、一重引用の中の字も当たる。文が直し方を言う。
            "gh api repos/o/r/pulls/5 --jq .state; echo \"exit $?\"",
            "gh api repos/o/r/pulls/5/comments/9/replies -f body='use `foo` here'",
        ):
            with self.subTest(command=command):
                code, output = _invoke(CODERABBIT_GATE, command)
                self.assertEqual(code, 0)
                self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
                for remedy in ("`gh api`だけの呼び出しに分け", "値をそのまま書いて打ち直す", "`--input`で渡す",
                               "直に書いて1ページずつ呼ぶ", "秘密の値は書かず"):
                    self.assertIn(remedy, _reason(output))


class GhSpellingEarlyExitTests(unittest.TestCase):
    """3つの hook は、`gh` の綴りで先に抜けない。

    検査するのは `command_line.invocations` が拾った gh の呼び出しだけである。command の位置の語に
    `$` か backtick がある段と、`shlex` が語に分けられない段は、gh か、git と見張る操作の字があれば
    止めて書き直させ、無ければ通す。
    """

    HOOKS = (GH_GUARD, PUBLICATION_GUARD, CODERABBIT_GATE)
    # 読めない段を止める側に置くために足す、見張る操作の git。
    WATCHED = "\ngit push origin x"

    def _decision(self, script, command):
        code, output = _invoke(script, command)
        self.assertEqual(code, 0, command)
        return None if output is None else output["hookSpecificOutput"]["permissionDecision"]

    def test_quoted_spelling_is_checked(self):
        """引用符と `\\` で綴りを崩した gh も、各 hook の検査を受ける。"""
        for script, command in (
            (GH_GUARD, '"g"h pr merge 5'),
            (GH_GUARD, 'g""h issue create --title x --body y'),
            (GH_GUARD, "\\gh pr merge 5"),
            (CODERABBIT_GATE, '"g"h pr comment 5 --body "@coderabbitai review"'),
            (CODERABBIT_GATE, "g''h pr comment 5 --body '@coderabbitai review'"),
        ):
            with self.subTest(script=script, command=command):
                self.assertEqual(self._decision(script, command), "deny")

    def test_unreadable_command_word_is_denied(self):
        """command の位置の語が展開で決まる段と、語に分けられない段は、3つとも止めて書き直させる。"""
        for command in (
            "G=git; $G reset --hard",
            "$(echo git) clean -fd",
            "${CLI:-gh} pr merge 5",
            "${CLI-gh} pr merge 5",
            "${CLI[0]:-gh} pr merge 5",
            "${@:-git} push --no-verify",
            "$SHELL -c $'cd /x\\ngh pr merge 5'",
            "$SHELL -c $'cd /x\\x20git\\tpush --no-verify'",
            "$GH_BIN pr merge 5",
            '"$D"gh pr merge 5',
            "echo a\\\\\ngh pr merge 5 --subject $'it\\'s'",
            "${CLI:-git} push --no-verify",
            '"${GIT_BIN}" reset --hard',
            '"$X" y; git commit -m x',
            "$X -c core.hooksPath=/x merge y; git log",
            "$X https://api.github.com/x",
            "$(echo gh) pr merge 5",
            "`echo gh` pr merge 5",
            '"$GH" pr merge 5',
            "${GH} pr merge 5",
            "cd x && $GH pr merge 5",
            # `=` を含んでも、名前の形でない語は代入ではなく command の位置の語である。
            "${GH:=gh} pr merge 5",
            "$(GH=gh; echo $GH) pr merge 5",
            # bash は gh pr merge 5 を実行するが、shlex は `$'…'` の中の `\\'` を読めない。
            "gh pr merge 5 --subject $'it\\'s'",
        ):
            for script in self.HOOKS:
                with self.subTest(script=script, command=command):
                    code, output = _invoke(script, command)
                    self.assertEqual(code, 0)
                    self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
                    self.assertIn("展開をやめて字のまま書いて", _reason(output))
                    self.assertIn("script や別の file に移して通さない", _reason(output))

    def test_unreadable_commands_without_gh_or_watched_git_pass(self):
        """gh・GitHub の API の字が無く、git の見張る操作の字も無ければ、読めなくても通す。"""
        for command in (
            '"$X" y',
            "$S/check.sh 5",
            "t=$(( $(date +%s) - 5 )); sleep $t",
            "for f in $(git diff --name-only a b); do echo $(($(git show a:$f | wc -m) - 1)); done",
            "G=git; $G status",
            "echo 'x",
            "$X --hard; reset",
        ):
            for script in self.HOOKS:
                with self.subTest(script=script, command=command):
                    self.assertIsNone(self._decision(script, command))

    def test_checked_git_words_cover_the_git_hooks(self):
        import branch_base_guard
        import git_hook_bypass_guard
        import worktree_guard
        words = {*git_hook_bypass_guard.CHECKED_SUBCOMMANDS, *worktree_guard.CHECKED_SUBCOMMANDS,
                 *(verb for verb, _ in branch_base_guard.CREATE_FORMS), git_hook_bypass_guard.HOOKS_PATH_KEY}
        for word in words:
            with self.subTest(word=word):
                self.assertIsNotNone(command_line.CHECKED_GIT_WORD.fullmatch(word))

    def test_arguments_of_reading_substitution_are_not_denied(self):
        """代入の置換で読むだけの command に渡した引数は、command の位置の語と読まない。"""
        for command in (
            'n=$(basename "$f")',
            'n=$(basename "$f" .py); echo "$n"',
            'for f in a b; do n=$(basename $f); echo "$n"; done',
            'C=$(cat "$S/x")\necho "$C"',
            'n=$(cat "$f"); n=$(cat "$g")',
            'n=$(cat "$f"); mn=$(cat "$g")',
            'x=$(echo "$y") && echo "$x"',
            'n=$(basename "${f}"); echo "$n"',
            "n=$(cat ${d}/x_$f.md)",
        ):
            for script in self.HOOKS:
                with self.subTest(script=script, command=command):
                    self.assertIsNone(self._decision(script, command + self.WATCHED))

    def test_other_expansions_near_a_substitution_are_not_passed(self):
        """上の形から1つでも外れれば、読めない段のままにする。"""
        for command in (
            'n=$(basename "$f") gh pr merge 5',
            'n=$(basename "$f") "$X" y',
            'n=$(basename "$f"); "$X" y',
            'n=$(basename "$f" $(gh pr merge 5))',
            'n=$(basename "$f" `gh pr merge 5`)',
            'n=$(cat "$f" & gh pr merge 5)',
            'n=$(cat "$f"; gh pr merge 5)',
            'n=$(cat "$f")& gh pr merge 5',
            'n=$(cat "$f" <(gh pr merge 5))',
            'n=$(echo "$f" | sh)',
            'n=$(xargs "$X" y)',
            'n=$(eval "$X")',
            "n='$(cat' \"$X\" y '5)'",
            "n=$(cat \"$f\"); n='$(cat' \"$X\" y '5)'",
            "mn=$(cat \"$f\"); n='$(cat' \"$X\" y '5)'",
            "echo 'a n=$(cat b'; n='$(cat' \"$X\" y '5)'",
            "echo 'a\\\nn=$(cat b'; n='$(cat' \"$X\" y '5)'",
            'n=$(cat "$f");x=$("$X" y)',
            'n=$(cat "$f")&&x=$(timeout 5 "$X" y)',
            'n=$(cat "$f"); x=`$X y`',
            'n=$(basename "$f"); gh pr view 5',
            'n=$(cat "$f"); r=$(curl -d a https://api.github.com/x)',
            'n=$(basename "$f"); cat <("g"h pr view 5)',
            'n=$(echo "${P@P}")',
            "n=$(echo ${P@P})",
            "n=$(echo $[x])",
            'n=$(echo "$[x]")',
            'n=$(basename "${f%.md}")',
            'n=$(basename "$1")',
            'n=$(printf "$x")',
        ):
            for script in self.HOOKS:
                with self.subTest(script=script, command=command):
                    self.assertIsNotNone(self._decision(script, command + self.WATCHED))
        # 後ろの gh の検査は変わらない。
        self.assertEqual(self._decision(GH_GUARD, 'n=$(cat "$f"); gh pr merge 5'), "deny")

    def test_reading_assignment_is_read_as_true(self):
        """読むだけの代入の前後の判定は、代入を `true` と書いたときと同じになる。"""
        for before, after in itertools.product(("", "cd a;", "cd a && ", "if ", "A=1 ", "`x` | "), (
            "", "; y", ";y=$X", '; "$X"', ';"$X"', '|"$X"', ' || $X y', ';x=$("$X" y)',
            '&&x=$(timeout 5 "$X" y)', "; x=`$X y`", '\n"$X" y',
        )):
            with self.subTest(before=before, after=after):
                self.assertEqual(
                    command_line.unreadable_command_reason(before + 'n=$(cat "$f" "a b")' + after + self.WATCHED),
                    command_line.unreadable_command_reason(before + "true" + after + self.WATCHED),
                )

    def test_expansion_before_command_keeps_invocations(self):
        """`${X:=} git push` の git は、ほかの hook が使う `invocations` から消えない（止める理由にもなる）。"""
        command = "${REVIEW_EMPTY:=} git push origin x"
        self.assertEqual(command_line.invocations(command, "git"), [["push", "origin", "x"]])
        self.assertIsNotNone(command_line.unreadable_command_reason(command))

    def test_unreadable_segment_is_denied_before_asking(self):
        """coderabbit_gate は、同じ command の gh の呼び出しを人に聞くより先に、読めない段を書き直させる。"""
        self.assertEqual(self._decision(CODERABBIT_GATE, 'gh alias set x "pr view"; $X'), "deny")
        self.assertEqual(self._decision(CODERABBIT_GATE, 'gh alias set x "pr view"'), "ask")

    def test_ordinary_commands_pass(self):
        """gh を呼ばない普通の command は、今のとおり通る。"""
        for command in (
            "ghost",
            "github",
            "git log -- gh/x",
            'git commit -m "gh x"',
            "ls",
            "echo $HOME",
            "X=$(date) ls",
            "a[0]=$(date) ls",
            "cat <<'EOF'\ndon't\nEOF",
        ):
            for script in self.HOOKS:
                with self.subTest(script=script, command=command):
                    self.assertIsNone(self._decision(script, command))


class ReservedWordTests(unittest.TestCase):
    """止める側は、予約語の後ろの語を command の位置として読む。"""

    FORMS = (
        "if gh pr merge 5; then :; fi",
        "if ! gh pr merge 5; then :; fi",
        "while gh pr merge 5; do :; done",
        "until gh pr merge 5; do :; done",
        "for n in 5; do gh pr merge $n; done",
        "if x; then gh pr merge 5; fi",
        "if x; then :; elif gh pr merge 5; then :; fi",
        "if x; then :; else gh pr merge 5; fi",
        "! time gh pr merge 5",
        "time -p gh pr merge 5",
        "coproc gh pr merge 5",
        "{ gh pr merge 5; }",
    )

    def test_invocations_read_the_word_after_reserved_words(self):
        for command in self.FORMS:
            with self.subTest(command=command):
                self.assertIn(["pr", "merge", "5"] if "$n" not in command else ["pr", "merge", "$n"],
                              command_line.invocations(command, "gh"))

    def test_merge_after_reserved_word_is_checked(self):
        """command の位置の gh と同じ検査（message の明示）が掛かる。"""
        for command in self.FORMS:
            with self.subTest(command=command):
                code, output = _invoke(GH_GUARD, command)
                self.assertEqual(code, 0)
                self.assertIsNotNone(output, f"通してしまった: {command}")
                self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
                self.assertIn("--subject", _reason(output))

    def test_publication_and_review_request_in_a_loop_are_checked(self):
        """publication_guard と coderabbit_gate も、ループの do の後ろの gh を検査する。"""
        for script, command in (
            (PUBLICATION_GUARD, "for n in 5; do gh pr --body x comment $n; done"),
            (CODERABBIT_GATE, 'for n in 5; do gh pr comment $n --body "@coderabbitai review"; done'),
        ):
            with self.subTest(script=script):
                code, output = _invoke(script, command)
                self.assertEqual(code, 0)
                self.assertIsNotNone(output, f"通してしまった: {script}")
                self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")

    def test_git_after_reserved_word_is_checked(self):
        """git の hook も同じ位置の git を見る。"""
        code, output = _invoke(GIT_HOOK_BYPASS_GUARD, "if git commit --no-verify -m x; then :; fi")
        self.assertEqual(code, 0)
        self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")

    def test_calls_after_reserved_words_come_after_the_other_calls(self):
        """予約語の後ろで見つけた呼び出しは、ほかの呼び出しの後ろに置く。

        最初の作成で決める branch_base_guard の判断を変えない。
        """
        command = "if git checkout -b hotfix/a; then :; fi; true;git checkout -b feature"
        self.assertEqual(
            command_line.invocations(command, "git"),
            [["checkout", "-b", "feature"], ["checkout", "-b", "hotfix/a"]],
        )

    def test_one_line_if_reads_arguments_without_the_glued_separator(self):
        """1行の if の gh は、区切りを分けた形の引数で検査する（`README.md;`と読まない）。

        判定は command の位置に書いた同じ呼び出しと同じになる。
        """
        call = "gh pr merge 5 --squash --subject s --body-file README.md"
        self.assertEqual(
            command_line.invocations(f"if {call}; then echo ok; fi", "gh"),
            [["pr", "merge", "5", "--squash", "--subject", "s", "--body-file", "README.md"]],
        )
        self.assertEqual(_invoke(GH_GUARD, f"if {call}; then echo ok; fi"), _invoke(GH_GUARD, call))

    def test_expanding_prefix_redirect_is_denied(self):
        """前置した redirect は飛ばさない。展開のある redirect の語は決められない側（deny）に残る。"""
        for command in (">$(gh pr merge 1 --admin) true",):
            with self.subTest(command=command):
                self.assertIsNotNone(command_line.unreadable_command_reason(command))
                for script in (GH_GUARD, PUBLICATION_GUARD, CODERABBIT_GATE):
                    code, output = _invoke(script, command)
                    self.assertEqual(code, 0)
                    self.assertIsNotNone(output, f"通してしまった: {script}")
                    self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")

    def test_words_outside_command_position_stay_arguments(self):
        """引数の中の予約語・gh、前置した redirect の後ろ、command を取る command の引数の後ろは、呼び出しとして拾わない。

        gh を起動しうる merge には、gh_metadata_guard だけが確認の画面を出す（`merge_in_unread_place`）。
        """
        asked = ("echo if gh pr merge 5", "2>/dev/null gh pr merge 5", "env -i gh pr merge 5", "timeout 5 gh pr merge 5",
                 "<(echo) gh pr merge 5", '"2>/dev/null" gh pr merge 5')
        for command in (
            "echo if gh pr merge 5",
            "grep -n gh scripts/hooks/*.py",
            "grep -n -e gh -e api file",
            "> gh pr merge 5",
            "2>/dev/null gh pr merge 5",
            "<(echo) gh pr merge 5",
            '"2>/dev/null" gh pr merge 5',
            "env -i gh pr merge 5",
            "timeout 5 gh pr merge 5",
        ):
            with self.subTest(command=command):
                self.assertEqual(command_line.invocations(command, "gh"), [])
                for script in (PUBLICATION_GUARD, CODERABBIT_GATE):
                    self.assertEqual(_invoke(script, command), (0, None))
                code, output = _invoke(GH_GUARD, command)
                self.assertEqual(code, 0)
                self.assertEqual(output and output["hookSpecificOutput"]["permissionDecision"],
                                 "ask" if command in asked else None)


class RepeatedRepoAndDoubtfulSeparatorTests(unittest.TestCase):
    """repository の指定が2つ以上あれば止め、引数か区切りかを決められない語も止める。"""

    def _decision(self, script, command):
        code, output = _invoke(script, command)
        self.assertEqual(code, 0)
        return (output["hookSpecificOutput"]["permissionDecision"], _reason(output)) if output else (None, "")

    def test_two_repositories_are_denied(self):
        merge = "pr merge 5 --squash --subject s --body b"
        for script, command in (
            (GH_GUARD, f"gh --repo a/b -R c/d {merge}"),
            (GH_GUARD, f"gh -R a/b --repo= {merge}"),
            (GH_GUARD, f"gh --repo a/b {merge} -R c/d"),
            (GH_GUARD, f"gh {merge} -Ra/b --repo=c/d"),
            (GH_GUARD, "gh issue close 5 --repo a/b -R c/d"),
            (CODERABBIT_GATE, "gh pr comment 5 --repo a/b -R c/d --body x"),
        ):
            with self.subTest(command=command):
                decision, reason = self._decision(script, command)
                self.assertEqual(decision, "deny")
                self.assertIn("どの repository", reason)

    def test_one_repository_is_not_repeated(self):
        heads = (("pr", "merge"), ("issue", "close"), ("pr", "comment"))
        for command in ("gh pr merge 5", "gh -R a/b pr merge 5", "gh pr merge 5 -Ra/b",
                        "gh pr comment 5 --repo=a/b --body '--repo と -R の話'",
                        "gh issue close 5 --repo a/b; gh issue close 6 --repo a/b",
                        "gh issue close 5 --repo a/b;gh issue close 6 --repo a/b",
                        "gh issue close 5 --repo a/b&& ls -R",
                        "gh issue close 5 --repo a/b\ngh issue close 6 --repo a/b"):
            with self.subTest(command=command):
                self.assertIsNone(command_line.gh_repeated_repo_reason(command, heads))

    def test_reading_commands_may_name_two_repositories(self):
        """`gh search` は repository を繰り返せる。"""
        command = "gh search issues x --repo a/b --repo c/d"
        for script in (GH_GUARD, CODERABBIT_GATE):
            self.assertIsNone(_invoke(script, command)[1])

    def test_repository_variable_is_denied(self):
        merge = "gh pr merge 5 --squash --subject s --body b"
        for command in ("GH_REPO=c/d gh issue close 5", "export GH_REPO=c/d; gh issue close 5",
                        "export GH_REPO=c/d\ngh issue close 5", "env GH_REPO='c/d' gh issue close 5",
                        "GH_REPO=c/d gh pr -R a/b merge 5", f"GH_REPO=c/d {merge}", f"export GH_REPO=c/d; {merge}"):
            with self.subTest(command=command):
                decision, reason = self._decision(GH_GUARD, command)
                self.assertEqual(decision, "deny")
                self.assertIn("`GH_REPO`をやめ", reason)
        heads = (("pr", "merge"), ("issue", "close"))
        for command in ("GH_REPO=c/d gh issue close 5", "GH_REPO+=c/d gh issue close 5",
                        "for GH_REPO in a/b c/d; do export GH_REPO; gh issue close 5; done", "printf -v GH_REPO c/d; gh issue close 5",
                        "read GH_REPO < f; gh issue close 5", "(GH_REPO=c/d gh issue close 5)", "export 'GH_REPO=c/d'; gh issue close 5",
                        "GH_REPO=c/d gh issue close 5 --comment GH_REPO", "read -t GH_REPO; gh issue close 5 --comment x"):
            with self.subTest(command=command):
                self.assertIn("GH_REPO", command_line.gh_repo_variable_reason(command, heads))
        for command in ("GH_REPO=c/d gh issue view 5", "export GH_REPO=c/d; gh pr list", "echo $GH_REPO ${GH_REPO}; gh issue close 5",
                        "MY_GH_REPO=c/d; gh issue close 5", "GH_REPO=c/d gh issue list --label close",
                        "gh pr merge 5 --squash --subject 'GH_REPO を止める' --body b",
                        "gh pr merge 5 --squash --subject 'docs for GH_REPO' --body 'export GH_REPO=c/d の話'",
                        "gh issue close 5 --reason 'not planned' --comment GH_REPO", "gh issue close 5 --comment 'GH_REPO=c/d の説明'",
                        "gh issue close 5 --comment='GH_REPO=c/d の説明'", "gh pr merge 5 --squash --subject 'GH_REPO= の話' -b GH_REPO"):
            with self.subTest(command=command):
                self.assertIsNone(command_line.gh_repo_variable_reason(command, heads))

    def test_a_program_in_braces_is_denied(self):
        for script in (GH_GUARD, PUBLICATION_GUARD, CODERABBIT_GATE):
            with self.subTest(script=Path(script).name):
                output = _invoke(script, "{gh,pr} merge 5")[1]
                self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
                self.assertIn("ので止める", _reason(output))
        for command in ("gh pr list --json number --jq '.[] | {gh, pr}'", "echo '{gh,pr} x'; gh pr list", "cp a{,b} && gh pr list"):
            with self.subTest(command=command):
                self.assertIsNone(command_line.unreadable_command_reason(command))

    def test_a_plain_command_is_required_when_the_counts_differ(self):
        """hook の読めた呼び出しと数が合わない command は、確認の画面を出さずに止める。"""
        for script, command in (
                (GIT_HOOK_BYPASS_GUARD, "timeout 9 git push --no-veri origin a"), (GIT_HOOK_BYPASS_GUARD, "timeout 9 git push --no-verif"),
                (PUBLICATION_GUARD, f'x="$({" " * 250}gh pr create --title t --body-file /tmp/a.md)"'),
                (PUBLICATION_GUARD, f'x="$({" " * 250}gh pr view 5 | tail -1) $(gh pr create --title "a b" --body-file /tmp/a.md)"'),
                (GIT_HOOK_BYPASS_GUARD, 'echo --no-"veri"; timeout 9 git push --no-verify'),
                (GIT_HOOK_BYPASS_GUARD, "timeout 9 git push --no-verify"), (GIT_HOOK_BYPASS_GUARD, "git commit -m $(a | b) --no-verify"),
                (WORKTREE_GUARD, "timeout 9 git reset -q --hard"), (WORKTREE_GUARD, "git -C $(a | b) reset --hard"),
                (WORKTREE_GUARD, "timeout 9 git restore a.txt"), (WORKTREE_GUARD, "x=$(git checkout -- a.txt)"),
                (PUBLICATION_GUARD, "timeout 9 gh issue comment 5 --body-file /tmp/a.md"),
                (PUBLICATION_GUARD, "gh pr edit 5 --add-label ${x:-a | b} --body-file /tmp/a.md"),
                (PUBLICATION_GUARD, "timeout 9 gh pr comment 5 -F /tmp/a.md"),
                (PUBLICATION_GUARD, "timeout 9 gh api x \\\n --input /tmp/a.json"),
                (PUBLICATION_GUARD, "timeout 9 gh api x -F body=@/tmp/a.md"), (PUBLICATION_GUARD, "x=$(gh issue create --title t -F /tmp/a.md)"),
                (PUBLICATION_GUARD, 'x="$(gh pr create --title t --body-file /tmp/a.md)"'),
                (PUBLICATION_GUARD, 'x="$(gh pr create --title "a b" --body-file /tmp/a.md)"'),
                (PUBLICATION_GUARD, 'x="$(gh pr create --title "fix(a): b" --body-file /tmp/a.md)"'),
                (PUBLICATION_GUARD, "x=$(gh pr create --title t --body-file /tmp/a.md | tail -1)"),
                (WORKTREE_GUARD, "echo 'git reset --hard' ; timeout 9 git reset --hard"),
                (GH_GUARD, "timeout 9 gh issue close 5"),
                (GH_GUARD, "timeout 9 gh project item-edit --id a --single-select-option-id 98236657")):
            with self.subTest(script=Path(script).name, command=command):
                output = _invoke(script, command)[1]
                self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
                self.assertIn("単独の command に", _reason(output))

    def test_long_quoted_text_is_read_in_time(self):
        for unit in ("$(", "$(a ", "$( gh"):
            with self.subTest(unit=unit):
                started = time.monotonic()
                publication_guard_hook._quoted_post_reason('"' + unit * (80000 // len(unit)) + '"')
                self.assertLess(time.monotonic() - started, 1)
        for unit in ("gh api ", "gh pr create ", "gh --body ", "gh api x -F " + "=" * 79988):
            with self.subTest(unit=unit):
                started = time.monotonic()
                publication_guard_hook._SENT_FILE.findall(unit * (80000 // len(unit)))
                self.assertLess(time.monotonic() - started, 1)

    def test_plain_commands_match_the_counts(self):
        """単独で書いた command と、文の中の字は止めない。"""
        for command in ("git commit --no-verify", "cd x && git push --no-verify", "git reset --hard", "(cd x && git reset --hard)",
                        "git reset --hard && git clean -fd", "git -C '/a b' restore 'c d'", "if git restore a; then echo b; fi",
                        "git checkout -- a", "git checkout .", "timeout 9 git restore --staged a", "timeout 9 git clean -n", "timeout 9 git status",
                        "echo 'git reset --hard' > a.txt", "cat > a.md <<'EOF'\ngit reset --hard\nEOF\ngit status",
                        "git log --grep 'reset --hard'", "echo git reset --hard; echo git push --no-verify", "printf git restore a", "timeout 9 git push origin a",
                        "timeout 9 git restore  --staged a", "timeout 9 git clean \\\n  -n", "git log -3; grep -n -- --no-verify a.py",
                        "git status; python3 a.py reset --hard"):
            for pattern in (git_hook_bypass_guard._NO_VERIFY, worktree_guard._DISCARD):
                with self.subTest(command=command, pattern=pattern.pattern[:20]):
                    self.assertIsNone(command_line.plain_command_reason(command, "git", pattern))
        for command in ("gh pr edit 5 --body-file /tmp/a.md", "gh pr edit 5 --body-file='/a b/c.md' 2>&1 | tail -1",
                        "for n in 5 6; do gh issue comment $n --body-file \\\n '/a b.md'; done", "gh issue close 5; gh issue close 6",
                        "echo \"gh pr edit 5 --body-file $S/a.md\" > pc.txt", "gh pr create --help | grep -- --body-file",
                        "gh issue comment 5 --body '`gh issue close 5` を --body-file x で'", "timeout 9 gh issue view 5",
                        "gh -R a/b issue close 5", "gh project field-list 5 | grep 98236657",
                        "python3 x.py --body-file a.md; gh pr view 5", "awk -F , a.csv; gh pr view 5", "gh pr view 5\ngit merge a -F /tmp/m.txt",
                        "gh pr view 5\ngrep -n review -F a.md", "timeout 9 gh pr view 5 --json body",
                        "timeout 9 gh issue comment 5 --body 'a b'", "timeout 9 gh api graphql -F n=5 -f query='{a}'", "gh api x --jq '.a|.b' -f a=b | head -1", "x=$(gh pr view 5 --json title); gh pr edit 5 -t a"):
            for pattern in (publication_guard_hook._BODY_FILE, publication_guard_hook._SENT_FILE, guard._CLOSE_OR_DONE):
                with self.subTest(command=command, pattern=pattern.pattern[:20]):
                    self.assertIsNone(command_line.plain_command_reason(command, "gh", pattern))
        for command in ("echo \"gh pr edit 5 --body-file $S/a.md\" > pc.txt", 'x="$(gh pr view 5)"; gh pr edit 5 --body-file /tmp/a.md',
                        "echo 'a `gh pr edit 5 --body-file x`'", 'x="$(gh pr view 5) a"; gh pr edit 5 --body-file /tmp/a.md',
                        "git commit -m \"$(cat <<'EOF'\n`gh pr edit 5 --body-file x` の話\nEOF\n)\""):
            with self.subTest(command=command):
                self.assertIsNone(publication_guard_hook._quoted_post_reason(command))

    def test_doubtful_separators_are_denied(self):
        for word in ("!", "{", "}", "'!'", "'|'", '"&&"', "';'", "'('", r"\;", r"\|", '""\\&'):
            for script in (GH_GUARD, CODERABBIT_GATE, PUBLICATION_GUARD):
                with self.subTest(word=word, script=script):
                    decision, reason = self._decision(script, f"gh pr view 5 {word} --json title")
                    self.assertEqual(decision, "deny")
                    self.assertIn("引数がどこまでか", reason)

    def test_doubtful_separators_are_denied_in_the_git_hooks(self):
        """それぞれの hook が見る subcommand と、subcommand の前で切れた形だけを止める。"""
        for script, forms in (
            (GIT_HOOK_BYPASS_GUARD, ("commit -m {}", "push origin {}", "config user.name {}", "-c {} commit")),
            (WORKTREE_GUARD, ("reset {}", "clean -n {}", "switch {}", "checkout {} -b x", "restore {}")),
        ):
            for form in forms:
                for word in ("!", "{", "}", "'|'", r"\;"):
                    command = "git " + form.format(word)
                    with self.subTest(command=command, script=script):
                        decision, reason = self._decision(script, command)
                        self.assertEqual(decision, "deny")
                        self.assertIn("git の引数の位置", reason)

    def test_doubtful_separator_is_denied_before_asking_about_a_discard(self):
        """捨てる操作でも、引数を字句で決められなければ、人に聞くより先に書き直させる。"""
        with tempfile.TemporaryDirectory() as directory:
            _git(directory, "init", "--quiet", ".")
            with open(os.path.join(directory, "dirty.txt"), "w", encoding="utf-8") as handle:
                handle.write("x")
            for command, expected in (("git clean -fd", "ask"), ("git clean -fd '|' x", "deny"),
                                      ("git reset --hard {", "deny")):
                with self.subTest(command=command):
                    _, output = _invoke(WORKTREE_GUARD, command, cwd=directory)
                    self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], expected)

    def test_plain_git_calls_are_not_denied(self):
        for command in ("git grep -n -e '&&' -- scripts", "git log --grep '|'", "{ git commit -m x; }",
                        "! git push origin x", "git commit -m 'a | b ; c'", "git commit -m x || { echo y; exit 1; }",
                        "git switch x && git push", "(git commit -m x)", "if ! git push; then echo x; fi",
                        "git commit -m x; echo '|'"):
            for script in (GIT_HOOK_BYPASS_GUARD, WORKTREE_GUARD):
                with self.subTest(command=command, script=script):
                    self.assertIsNone(_invoke(script, command)[1])

    def test_plain_separators_are_not_denied(self):
        for command in (
            "{ gh pr view 5; }", "{ gh pr view 5 ; } 2>&1", "( gh pr view 5 )", "! gh pr view 5",
            "if ! gh pr view 5; then echo x; fi", "gh pr view 5 || { echo x; exit 1; }",
            "gh pr view 5 | jq '{' ", "gh pr view 5 & wait", "gh pr view 5 && ! false",
            "gh pr view 5 --jq '{a: .b} | !c'", 'gh pr view 5 --jq "a ; b"', "gh pr view 5 '' --json title",
            "find . -name '!' -exec ls {} \\;", "find . \\( -name a \\) ; gh pr view 5",
            "f() { gh pr view 5; }", "while ! gh pr view 5; do sleep 1; done", "gh pr view 5 # } !",
            "{\ngh pr view 5\n}",
        ):
            with self.subTest(command=command):
                self.assertIsNone(command_line.unreadable_command_reason(command))


class GlobalOptionTests(unittest.TestCase):
    """`command_line`のglobal optionの読み飛ばし。"""

    def test_value_options_consume_their_value(self):
        for option in ("--git-dir", "--work-tree", "--namespace", "--config-env", "--super-prefix"):
            with self.subTest(option=option):
                self.assertEqual(
                    command_line.skip_global_options([option, "X", "push", "origin"], "git"),
                    ["push", "origin"],
                )
                self.assertEqual(
                    command_line.global_option_value([option, "X", "push"], "git", option),
                    "X",
                )
                self.assertEqual(
                    command_line.skip_global_options([f"{option}=X", "push"], "git"),
                    ["push"],
                )
                self.assertEqual(
                    command_line.global_option_value([f"{option}=X", "push"], "git", option),
                    "X",
                )

    def test_repeated_directory_option_joins_paths(self):
        """gitの`-C`は前の`-C`からの相対で解決する。絶対pathはそこから始め直す。"""
        value = command_line.global_option_value
        self.assertEqual(value(["-C", "a", "-C", "b", "push"], "git", "-C"), os.path.join("a", "b"))
        self.assertEqual(value(["-C", "a", "-C", "/abs", "push"], "git", "-C"), "/abs")
        self.assertEqual(value(["-C", "a", "-C", "", "push"], "git", "-C"), "a")
        self.assertEqual(value(["-C", "a", "push"], "git", "-C"), "a")

    def test_other_options_keep_the_last_value(self):
        self.assertEqual(
            command_line.global_option_value(["--repo", "a/x", "--repo", "b/y", "pr"], "gh", "--repo"),
            "b/y",
        )


class GhMisplacedOptionTests(unittest.TestCase):
    """`command_line.gh_misplaced_option_hides` と別名の表。"""

    PAIRS = (("pr", "comment"), ("pr", "create"), ("api",))

    def test_hidden_pairs_and_single_word_commands_are_found(self):
        hides = command_line.gh_misplaced_option_hides
        for args, expected in (
            (["pr", "-R", "o/r", "comment", "5"], ("pr", "comment")),
            (["-Ro/r", "pr", "comment", "5"], ("pr", "comment")),
            (["-Ro/r", "api", "repos/o/r/issues"], ("api",)),
            # 照らす組の別名も、自動で足して探す。
            (["pr", "-R", "o/r", "new"], ("pr", "new")),
        ):
            with self.subTest(args=args):
                self.assertEqual(hides(args, self.PAIRS), expected)
        for args in (
            ["pr", "comment", "5", "-R", "o/r"],
            ["api", "repos/o/r/issues"],
            ["pr", "new", "--title", "t"],
            ["pr", "-R", "o/r", "list"],
            ["-Ro/r", "issue", "view", "5"],
            [],
        ):
            with self.subTest(args=args):
                self.assertIsNone(hides(args, self.PAIRS))

    def test_gh_stops_at_unknown_long_options(self):
        """gh では知らない `--` 始まりを飛ばさず、隠れた組として止める。

        gh は `gh --method GET api …` を実行する（2026-12-01 に実測）。1語として飛ばすと、
        値の `POST` を先頭の語と読み、隠れた `api` を見つけない。git は飛ばす。
        """
        skip = command_line.skip_global_options
        self.assertEqual(skip(["--method", "POST", "api", "x"], "gh")[0], "--method")
        self.assertEqual(skip(["--repo", "o/r", "pr", "list"], "gh"), ["pr", "list"])
        self.assertEqual(skip(["--repo=o/r", "pr", "list"], "gh"), ["pr", "list"])
        self.assertEqual(skip(["--no-pager", "log"], "git"), ["log"])
        self.assertEqual(
            command_line.gh_misplaced_option_hides(
                skip(["--method", "POST", "api", "x"], "gh"), self.PAIRS
            ),
            ("api",),
        )
        for command in ("gh --subject foo pr merge 5", "gh --body x issue create --title t"):
            with self.subTest(command=command):
                code, output = _invoke(GH_GUARD, command)
                self.assertEqual(code, 0, command)
                self.assertIsNotNone(output, f"通してしまった: {command}")
                self.assertEqual(
                    output["hookSpecificOutput"]["permissionDecision"], "deny", command
                )

    def test_version_help_and_options_after_the_subcommand_still_pass(self):
        """`gh --version`、`gh --help`、subcommand の後ろの option は通す。"""
        hooks = (GH_GUARD, CODERABBIT_GATE, PUBLICATION_GUARD)
        for command in ("gh --version", "gh --help"):
            for hook in hooks:
                with self.subTest(command=command, hook=hook):
                    code, output = _invoke(hook, command)
                    self.assertEqual(code, 0, command)
                    self.assertIsNone(output, f"止めてしまった: {command}")
        # 後ろの option は隠れた組にならず、merge の本来の検査に進む（ここでは本文が
        # 無いので、その理由で止まる。読めない option としては止めない）。
        args = command_line.skip_global_options(["pr", "merge", "5", "--subject", "foo"], "gh")
        self.assertIsNone(command_line.gh_misplaced_option_hides(args, (("pr", "merge"),)))
        code, output = _invoke(GH_GUARD, "gh pr merge 5 --subject foo")
        self.assertEqual(code, 0)
        self.assertIsNotNone(output)
        self.assertNotIn("subcommand として読めない option", _reason(output))
        self.assertIn("`gh pr merge`", _reason(output))

    def test_repo_option_joined_with_equals_reaches_the_merge_checks(self):
        """`--repo=o/r` と `--repo=`（値が空）は、読めない語として止めず、merge の本来の検査に進む。

        gh 2.106.0 は `gh --repo= pr list` を実行し、今の repository として読んだ（2026-12-01 に実測）。
        hook も値の空な `--repo` として読むので、gh と読み方が揃っている。
        """
        for command in ("gh --repo=o/r pr merge 5", "gh --repo= pr merge 5"):
            with self.subTest(command=command):
                self.assertEqual(
                    command_line.skip_global_options(command.split()[1:], "gh"),
                    ["pr", "merge", "5"],
                )
                code, output = _invoke(GH_GUARD, command)
                self.assertEqual(code, 0, command)
                self.assertIsNotNone(output, f"通してしまった: {command}")
                self.assertNotIn("subcommand として読めない option", _reason(output))
                self.assertIn("`gh pr merge`", _reason(output))

    def test_reason_does_not_copy_the_command_words(self):
        """理由の文に command の語（本文の値になりうる）を書き写さない。"""
        reason = command_line.gh_misplaced_option_reason(("pr", "comment"))
        self.assertIn("`gh pr comment`", reason)
        self.assertNotIn("[", reason)
        for hook, command in (
            (CODERABBIT_GATE, "gh --body SENTINEL874 pr comment 5"),
            (CODERABBIT_GATE, "gh pr --body SENTINEL874 comment 5"),
            (GH_GUARD, "gh --body SENTINEL874 pr merge 5"),
            (PUBLICATION_GUARD, "gh pr --body SENTINEL874 comment 5"),
        ):
            with self.subTest(hook=hook, command=command):
                code, output = _invoke(hook, command)
                self.assertEqual(code, 0, command)
                self.assertIsNotNone(output, f"通してしまった: {command}")
                self.assertNotIn("SENTINEL874", _reason(output))

    def test_empty_argument_does_not_hide_the_subcommand(self):
        """空の引数で組が隠れない。

        gh は `gh pr "" view` を実行する（空の語を「今の branch の PR」として読む）。
        """
        for hook, command in (
            (GH_GUARD, 'gh pr "" merge --squash'),
            (GH_GUARD, 'gh "" pr merge 5'),
            (CODERABBIT_GATE, 'gh pr "" comment 7 --body "@coderabbitai full review"'),
            (PUBLICATION_GUARD, 'gh pr "" comment 5 --body "safe"'),
            # `shlex` は `$''` を `$` の1語にするが、bash は空の引数にして gh に渡す。
            (GH_GUARD, "gh pr $'' merge 5 --squash"),
            (PUBLICATION_GUARD, "gh pr $'' comment 5 --body safe"),
            (CODERABBIT_GATE, 'gh pr $"" comment 7 --body "@coderabbitai full review"'),
            (GH_GUARD, "gh $'' pr merge 5"),
        ):
            with self.subTest(hook=hook, command=command):
                code, output = _invoke(hook, command)
                self.assertEqual(code, 0, command)
                self.assertIsNotNone(output, f"通してしまった: {command}")
                self.assertEqual(
                    output["hookSpecificOutput"]["permissionDecision"], "deny", command
                )
        # 照らす組でなければ、空の引数があっても通す。
        for command in ('gh pr "" view 5', 'gh issue "" list'):
            for hook in (GH_GUARD, CODERABBIT_GATE, PUBLICATION_GUARD):
                with self.subTest(hook=hook, command=command):
                    code, output = _invoke(hook, command)
                    self.assertEqual(code, 0, command)
                    self.assertIsNone(output, f"止めてしまった: {command}")

    def test_shell_quoting_in_the_subcommand_position_is_denied(self):
        """subcommand の位置の、shell が別の語に展開しうる語は、その場で止める。

        bash は `$'merge'`・`{merge,}`・`comment$''` を `merge`／`comment` に展開して gh に渡す。
        `shlex` の語には組の語が残らず、後ろを探しても見つからない。そのため、その場で止める。
        """
        for hook, command in (
            (GH_GUARD, "gh pr $'merge' 5 --squash"),
            (GH_GUARD, "gh pr {merge,} 5"),
            (GH_GUARD, "gh $'pr' merge 5"),
            (GH_GUARD, 'gh pr ${X:-merge} 5'),
            (PUBLICATION_GUARD, "gh pr comment$'' 5 --body safe"),
            (CODERABBIT_GATE, "gh pr $'comment' 7 --body '@coderabbitai full review'"),
            (PUBLICATION_GUARD, "gh $'api' repos/o/r/issues/5/comments -f body=x"),
        ):
            with self.subTest(hook=hook, command=command):
                code, output = _invoke(hook, command)
                self.assertEqual(code, 0, command)
                self.assertIsNotNone(output, f"通してしまった: {command}")
                self.assertEqual(
                    output["hookSpecificOutput"]["permissionDecision"], "deny", command
                )
        # 照らさない group の後ろや、組の後ろの語には掛けない。
        for command in ("gh repo $'view'", "gh pr list --search $'x'", "gh --version"):
            for hook in (GH_GUARD, CODERABBIT_GATE, PUBLICATION_GUARD):
                with self.subTest(hook=hook, command=command):
                    code, output = _invoke(hook, command)
                    self.assertEqual(code, 0, command)
                    self.assertIsNone(output, f"止めてしまった: {command}")

    def test_words_after_the_pair_are_not_checked_for_shape(self):
        """照らす組の後ろの語には、subcommand の形の検査を掛けない。"""
        hides = command_line.gh_misplaced_option_hides
        for args in (
            ["pr", "merge", "5", "--subject", "x y", "$", ""],
            ["pr", "comment", "5", "--body", "Hello, World!"],
            ["api", "repos/o/r/issues/5/comments", "-f", "body=$''"],
        ):
            with self.subTest(args=args):
                self.assertIsNone(hides(args, (("pr", "merge"), ("pr", "comment"), ("api",))))

    def test_guarded_names_have_the_subcommand_shape(self):
        """hook が照らす組の名前は、どれも `SUBCOMMAND_WORD` の形をしている。

        形をしていない名前を照らすと、`_hides_subcommand` がその名前を隠す語と見なし、
        正しく書いた command まで止める。
        """
        import coderabbit_gate
        import gh_metadata_guard
        import publication_guard_hook

        pairs = (
            list(gh_metadata_guard.GUARDED_SUBCOMMANDS)
            + list(coderabbit_gate.COMMENT_SUBCOMMANDS)
            + [coderabbit_gate.API_SUBCOMMAND]
            + list(publication_guard_hook.POST_COMMANDS)
            + list(command_line.GH_SUBCOMMAND_ALIASES)
        )
        for word in {word for pair in pairs for word in pair}:
            with self.subTest(word=word):
                self.assertIsNotNone(command_line.SUBCOMMAND_WORD.fullmatch(word))

    def test_aliases_resolve_to_the_original_pair(self):
        head = command_line.gh_command_head
        self.assertEqual(head(["pr", "new", "--title", "t"]), ("pr", "create"))
        self.assertEqual(head(["issue", "new"]), ("issue", "create"))
        self.assertEqual(head(["pr", "merge", "5"]), ("pr", "merge"))

    def test_git_rejects_attached_global_values(self):
        """git には同じ抜けが無い、という判断の前提を固定する。

        git は値を続けた `-C<path>`／`-c<key=value>` を `unknown option` で拒む
        （git 2.43.0 で実測）。group と subcommand の間という位置も無い。**この test が
        落ちたら、git の版でこの前提が崩れている。**git 側の hook を調べ直す。
        """
        for option in ("-C/tmp", "-ccore.pager=cat"):
            with self.subTest(option=option):
                # stderr の英語の文を見るので、git の訳を止める。
                result = subprocess.run(
                    ["git", option, "rev-parse", "--is-inside-work-tree"],
                    capture_output=True, text=True, check=False,
                    env={**os.environ, "LC_ALL": "C"},
                )
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("unknown option", result.stderr)


class CommandFromTests(unittest.TestCase):
    """`command_line.command_from`のtest。**hookが共有する入口である。**

    妥当なJSONでもmappingでない入力で、`AttributeError`を出さないことを見る。
    **hookが例外で落ちると、止めているはずの判定が走らない。**
    """

    def test_valid_payload_returns_command(self):
        self.assertEqual(
            command_line.command_from({"tool_input": {"command": "gh pr create"}}),
            "gh pr create",
        )

    def test_non_mapping_payload_returns_none(self):
        """mappingでないpayloadで例外を出さない。"""
        for payload in ([], "text", None, 0, 1.5, True, ("a",)):
            with self.subTest(payload=payload):
                self.assertIsNone(command_line.command_from(payload))

    def test_non_mapping_tool_input_returns_none(self):
        """`tool_input`がmappingでない入力で例外を出さない。"""
        for value in (["x"], "x", 0, True):
            with self.subTest(value=value):
                self.assertIsNone(command_line.command_from({"tool_input": value}))

    def test_missing_pieces_return_none(self):
        for payload in ({}, {"tool_input": None}, {"tool_input": {}},
                        {"tool_input": {"command": None}},
                        {"tool_input": {"command": 1}},
                        {"tool_input": {"command": ["gh"]}}):
            with self.subTest(payload=payload):
                self.assertIsNone(command_line.command_from(payload))


class CommandLineSegmentsTests(unittest.TestCase):
    """`command_line.segments`のtest。**改行もcommandの区切りである。**

    `branch_base_guard`と`gh_metadata_guard`は
    `invocations`で呼び出しを探す。**2行目が見えないと、止める門が通常の書き方で
    反応しない。**

    **実測の条件（bash／python3／gitの版）は`hooks/command_line.py`のdocstringが持つ。**
    """

    def test_the_walk_without_segments_missed_the_second_line(self):
        """`segments`を通さない走査では2行目が消える。

        `_invocations_in`は改行を含まない1 commandを歩く内部関数である。

        **固定するのは、下の7形で`push`から始まる並びが返らないことだけである。**
        **「空が返る」ではない。**1行目が`git`なら1件返り、2行目以降はその引数として
        飲み込まれる（`git fetch origin`改行`git push origin develop`は
        `[['fetch', 'origin', 'git', 'push', 'origin', 'develop']]`になる）。

        **複数行commandが必ずこうなる、という主張ではない。**行末へ区切り語を置いた
        `cat x &&`改行`git push origin develop`は、**`segments`を通さない走査でも拾えていた**
        （2026-09-14に実測）。

        """
        for command in (
            "cat x\ngit push origin develop",
            "cat x\r\ngit push origin develop",
            "cat x\n\n  git push origin develop",
            "git fetch origin\ngit push origin develop",
            "git add -A\ngit commit -m x\ngit push origin develop",
            "git status\ngit push origin HEAD:develop",
            "git status\ngit add -A\ngit commit -m x\ngit push origin develop",
        ):
            with self.subTest(command=command):
                def pushes(calls):
                    return [call for call in calls if call and call[0] == "push"]

                self.assertEqual(
                    pushes(command_line._invocations_in(command, "git")), [],
                    "旧走査がpushを拾ってしまう",
                )
                self.assertNotEqual(
                    pushes(command_line.invocations(command, "git")), [],
                    "新走査がpushを拾えていない",
                )

    def test_the_walk_without_segments_broke_the_line_continuation(self):
        r"""行継続では、`segments`を通さない走査は改行1文字を語として返す。

        `git push \`改行`origin develop`の第1引数が改行1文字になるため、
        **この走査で引数を読むと、`origin`を読めない。**
        """
        command = "git push \\\n  origin develop"
        self.assertEqual(
            command_line._invocations_in(command, "git"),
            [["push", "\n", "origin", "develop"]],
        )
        self.assertEqual(
            command_line.invocations(command, "git"), [["push", "origin", "develop"]]
        )

    def test_the_walk_without_segments_counted_a_comment_as_a_refspec(self):
        """コメントを落とさない走査では、`# develop`の`develop`が引数に残る。

        この走査で引数を読むと、これを引数として数える。`invocations`はコメントを落とす。
        """
        command = "git push origin main # develop"
        self.assertEqual(
            command_line._invocations_in(command, "git"),
            [["push", "origin", "main", "#", "develop"]],
        )
        self.assertEqual(
            command_line.invocations(command, "git"), [["push", "origin", "main"]]
        )

    def test_heredoc_delimiter_of_an_arithmetic_shift(self):
        """算術の`<<`から読むdelimiterが何になるかを固定する。

        **機構まで固定する。**結果だけを見るtestは、delimiterが`2`でも`2))`でも通る。
        `)`は`DELIMITER_END`に入っているため`2`で切れる。
        """
        self.assertEqual(
            command_line._heredoc_delimiter("echo $((1 << 2))", len("echo $((1 <<")),
            ("2", len("echo $((1 << 2")),
        )
        self.assertEqual(
            command_line._heredoc_delimiter("(( i <<= 1 ))", len("(( i <<")),
            ("=", len("(( i <<=")),
        )

    def test_hash_after_a_brace_or_an_escaped_space_is_not_a_comment(self):
        r"""`${#x}`と`a\ #b`と`$(date)#x`の`#`をコメントと読まない。**bashも読まない。**

        `{`／`}`／`!`／`)`は語の区切りとして数えない。**数えると行末までを捨て、
        `git push`を取り落とす**（門が黙る側である）。`)`だけは形で意味が変わり
        （`(echo hi)#x`ではコメントになる）、**字句では区別できないため入れていない。**
        """
        for command in (
            "test ${#x} -gt 0 && git push origin develop",
            "echo ${x}#1 && git push origin develop",
            "echo a\\ #b && git push origin develop",
            "echo $(date)#x ; git push origin develop",
        ):
            with self.subTest(command=command):
                self.assertEqual(
                    command_line.invocations(command, "git"),
                    [["push", "origin", "develop"]],
                )

    def test_empty_heredoc_delimiter_is_not_treated_as_a_heredoc(self):
        """`<<''`はheredocとして扱わない。**bashは空行またはEOFまでをbodyとして読む。**

        この形には空行が無いため、bashはendまでbodyとして読み、`git`を実行しない
        （2026-09-14に実測。`here-document delimited by end-of-file`の警告が出る）。
        こちらはbodyを落とさず検査するため、**過検出の側である。**
        乖離そのものは`DIVERGENT_CASES`が持つ。
        """
        self.assertEqual(
            command_line.invocations("cat <<''\ngit push origin develop", "git"),
            [["push", "origin", "develop"]],
        )

    def test_partially_terminated_heredocs_keep_everything(self):
        """`cat <<A <<B`でAだけ終端している場合、Aのbodyごと検査する。

        **途中まで捨てると、どこまで捨てたかで判定が変わる。**
        1つでも終端行が無ければ1文字も捨てない（`_skip_heredoc_bodies`）。
        """
        self.assertEqual(
            command_line.invocations("cat <<A <<B\nx\nA\ngit push origin develop", "git"),
            [["push", "origin", "develop"]],
        )

    def test_control_flow_body_is_detected_even_if_bash_would_skip_it(self):
        """条件分岐の中の行も呼び出しとして返す。**実行されるかは判定しない。**

        `cat x && git push`の短絡と同じ扱いであり、**過検出の側である。**
        止める門としては安全側に出るため、合わせない。
        """
        for command in (
            "if false; then\ngit push origin develop\nfi",
            "for i in 1 2; do\ngit push origin develop\ndone",
        ):
            with self.subTest(command=command):
                self.assertEqual(
                    command_line.invocations(command, "git"),
                    [["push", "origin", "develop"]],
                )

    def test_control_flow_written_on_one_line_is_detected(self):
        """1行で書いた条件分岐の中も拾う。予約語（`then`など）の後ろをcommand位置として読む。"""
        for command in (
            "if false; then git push origin develop; fi",
            "if false ; then git push origin develop ; fi",
        ):
            with self.subTest(command=command):
                self.assertEqual(command_line.invocations(command, "git"), [["push", "origin", "develop"]])

    def test_separator_without_a_leading_space_is_caught(self):
        """`;`／`&&`／`||`／`|`の前後に空白が無い形も拾う（`x;`を1語と読むと素通りする）。"""
        for command in (
            "cat x; git push origin develop",
            "cat x;git push origin develop",
            "cat x&&git push origin develop",
            "cat x|git push origin develop",
            "(cd x)&&git push origin develop",
            "(cd x);git push origin develop",
            "a||git push origin develop",
            "echo $((1+2));git push origin develop",
            "v=${x%(*};git push origin develop",
        ):
            with self.subTest(command=command):
                self.assertEqual(
                    command_line.invocations(command, "git"), [["push", "origin", "develop"]]
                )

    def test_separator_without_a_leading_space_is_not_added_for_evidence(self):
        """`glued_separators=False`では、空白だけで分ける（`stop_claim_guard.py`が使う）。"""
        self.assertEqual(
            command_line.invocations("cat x;git push origin develop", "git", glued_separators=False),
            [],
        )

    def test_glued_paren_and_background_are_still_missed(self):
        """**`(`／`)`／`&`の前後に空白が無い形は素通りする。**前後に空白が無くても区切りとして読むのは、`;`／`&&`／`||`／`|`だけである。

        `command_line`のdocstringに書いた形である。**直したらこのtestが落ちる。**
        """
        for command in (
            "(git push origin develop)",
            "cd x;(git push origin develop)",
            "a &&(git push origin develop)",
            "cat x|&git push origin develop",
            "echo \\>&git push origin develop",
            "echo \\>|git push origin develop",
        ):
            with self.subTest(command=command):
                self.assertEqual(command_line.invocations(command, "git"), [])

    def test_added_calls_come_after_every_line_of_the_plain_calls(self):
        """前の行から足した呼び出しが、後ろの行の前の呼び出しより先に来ない。

        `branch_base_guard.py`は最初に見つかった branch の作成で決める。1行目から足した
        `hotfix/`が先に来ると、2行目の`feature/tmp`の基点の検査を飛ばしてしまう。
        """
        command = "echo ok;git checkout -b hotfix/tmp\ngit checkout -b feature/tmp"
        self.assertEqual(
            command_line.invocations(command, "git"),
            [["checkout", "-b", "feature/tmp"], ["checkout", "-b", "hotfix/tmp"]],
        )

    def test_calls_split_by_a_glued_separator_are_added(self):
        """区切りの記号で切れた呼び出しを足す。

        切れ端と見て落とすと、`gh issue close 12 -c done;gh issue close 1`の`#1`と、
        `gh pr merge 12 --squash;gh pr merge 1`のPR #1が検査されずに通る。
        """
        cases = {
            ("gh issue close 12 -c done;gh issue close 1", "gh"): [
                ["issue", "close", "12", "-c", "done;gh", "issue", "close", "1"],
                ["issue", "close", "12", "-c", "done"], ["issue", "close", "1"]],
            ("gh pr merge 12 --squash;gh pr merge 1", "gh"): [
                ["pr", "merge", "12", "--squash;gh", "pr", "merge", "1"],
                ["pr", "merge", "12", "--squash"], ["pr", "merge", "1"]],
            ("git reset --hard;echo x", "git"): [["reset", "--hard;echo", "x"], ["reset", "--hard"]],
            ("gh issue close 12;echo done", "gh"):
                [["issue", "close", "12;echo", "done"], ["issue", "close", "12"]],
            # 切れ目より後ろの置換は、区切りを無視する理由にならない。
            ("git reset --hard; echo ${PWD}", "git"):
                [["reset", "--hard;", "echo", "${PWD}"], ["reset", "--hard"]],
            ('git reset --hard;echo "done $(date)"', "git"):
                [["reset", "--hard;echo", "done $(date)"], ["reset", "--hard"]],
            ("gh issue close 12 -c $(date);gh issue close 1", "gh"):
                [["issue", "close", "12", "-c", "$(date);gh", "issue", "close", "1"],
                 ["issue", "close", "12", "-c", "$(date)"], ["issue", "close", "1"]],
        }
        for (command, program), expected in cases.items():
            with self.subTest(command=command):
                self.assertEqual(command_line.invocations(command, program), expected)

    def test_a_call_cut_inside_a_substitution_is_still_added(self):
        """**置換の中の`|`／`;`で切れた呼び出しも足す。止めすぎになる。**

        `command_line.invocations`のdocstringに書いた形である。前の分け方の呼び出しは先頭に
        そのまま残り、切れた呼び出しが後ろに足される。**直したらこのtestが落ちる。**
        """
        cases = {
            ("gh pr create --body-file f $(cat x|tr a b) --project p", "gh"): [
                ["pr", "create", "--body-file", "f", "$(cat", "x|tr", "a", "b)", "--project", "p"],
                ["pr", "create", "--body-file", "f", "$(cat", "x"]],
            ("git reset `git rev-parse HEAD|head -1` --hard", "git"): [
                ["reset", "`git", "rev-parse", "HEAD|head", "-1`", "--hard"],
                ["reset", "`git", "rev-parse", "HEAD"]],
        }
        for (command, program), expected in cases.items():
            with self.subTest(command=command):
                self.assertEqual(command_line.invocations(command, program), expected)

    def test_command_substitution_on_one_line_is_still_missed(self):
        """**1行に収めた`$(...)`と`eval`の内側は今も素通りする。**

        `command_line`のdocstringに書いた形である。置換の中の`(`／`)`で
        語を切ると、閉じの`)`が区切りになり後ろの引数が落ちるので切らない。
        **改行を挟んだ`$( )`の中の行は、行として拾う。**その差を並べて固定する。
        **直したらこのtestが落ちる。**そのときはdocstringも直す。
        """
        for command in (
            "echo $(git push origin develop)",
            'echo "$(git push origin develop)"',
            "eval 'git push origin develop'",
        ):
            with self.subTest(command=command):
                self.assertEqual(command_line.invocations(command, "git"), [])
        self.assertEqual(
            command_line.invocations("MSG=$(\ngit push origin develop\n)", "git"),
            [["push", "origin", "develop"]],
        )

    def test_word_initial_comment_is_dropped(self):
        """語頭の`#`から行末までを落とす。**bashと同じ扱いである。**"""
        self.assertEqual(
            command_line.invocations("git push origin main # develop", "git"),
            [["push", "origin", "main"]],
        )
        self.assertEqual(
            command_line.invocations("# git push origin develop\ngit status", "git"),
            [["status"]],
        )

    def test_hash_inside_a_word_or_quotes_is_kept(self):
        """語の中と引用の中の`#`は落とさない。**bashも落とさない。**"""
        self.assertEqual(
            command_line.invocations("git log --format=%h#x", "git"),
            [["log", "--format=%h#x"]],
        )
        self.assertEqual(
            command_line.invocations("git commit -m 'fix #389'", "git"),
            [["commit", "-m", "fix #389"]],
        )

    def test_arithmetic_shift_is_not_read_as_a_heredoc_that_eats_the_rest(self):
        """`$((1 << 2))`の`<<`でheredocと読み違えても、残りの行を捨てない。

        delimiterは`2`になり（`)`は`DELIMITER_END`にある）、終端行は現れない。
        **捨てると後続の`git push`が門から消える。**`_skip_heredoc_bodies`は
        終端行が無ければ1文字も捨てない。**delimiterの値そのものは
        `test_heredoc_delimiter_of_an_arithmetic_shift`が固定する。**
        """
        for command in (
            "echo $((1 << 2))\ngit push origin develop",
            "(( i <<= 1 ))\ngit push origin develop",
        ):
            with self.subTest(command=command):
                self.assertEqual(
                    command_line.invocations(command, "git"),
                    [["push", "origin", "develop"]],
                )

    def test_heredoc_without_a_terminator_does_not_hide_the_rest(self):
        """終端行の無いheredocでは、残りを検査する側へ倒す。

        **bashはEOFまでbodyとして読むため、bashは`git push`を実行しない。**
        それでも検査するのは、`<<`を読み違えた場合に門が黙るのを避けるためである
        （`_skip_heredoc_bodies`のdocstring）。**bashと一致しない側の判断であり、
        `BASH_CASES`へは入れていない。**
        """
        self.assertEqual(
            command_line.invocations("cat <<EOF\ngit push origin develop", "git"),
            [["push", "origin", "develop"]],
        )

    def test_newline_separates_commands(self):
        """改行、CRLF、空行＋字下げのいずれでも2行目を呼び出しとして見る。

        `segments`を通さない走査（`_invocations_in`）が4形とも
        `push`から始まる並びを返さないことは、
        `test_the_walk_without_segments_missed_the_second_line`が固定している。
        """
        for command in (
            "cat x\ngit push origin develop",
            "cat x\r\ngit push origin develop",
            "cat x\n\n  git push origin develop",
            "git status\ngit add -A\ngit commit -m x\ngit push origin develop",
        ):
            with self.subTest(command=command):
                self.assertEqual(
                    command_line.invocations(command, "git")[-1],
                    ["push", "origin", "develop"],
                )

    def test_existing_separators_still_split(self):
        """`;`／`&&`／`&`／`|`／`!`／`{`で区切る形を落とさない。"""
        for separator in (";", "&&", "&", "|", "!", "{"):
            command = f"cat x {separator} git push origin develop"
            with self.subTest(separator=separator):
                self.assertEqual(
                    command_line.invocations(command, "git"),
                    [["push", "origin", "develop"]],
                )

    def test_quoted_newline_does_not_split(self):
        """引用の中の改行では切らない。**素朴に改行で切ると引用符が途中で切れる。**

        切れた側は`tokenize`が失敗して空になり、**同じcommandのpushを取り落とす。**
        """
        command = 'git commit -m "題\n\n本文" && git push origin develop'
        self.assertEqual(
            command_line.invocations(command, "git"),
            [["commit", "-m", "題\n\n本文"], ["push", "origin", "develop"]],
        )

    def test_heredoc_body_is_not_a_command(self):
        """heredocのbodyを呼び出しとして数えない。**bashは実行しない。**

        `<<EOF`／`<<'EOF'`／`<<"EOF"`／`<< EOF`／`<<-EOF`のいずれの書き方でも落とす。
        """
        for command in (
            "cat > doc.md <<'EOF'\ngit push origin develop\nEOF\n",
            'cat > doc.md <<"EOF"\ngit push origin develop\nEOF\n',
            "cat > doc.md <<EOF\ngit push origin develop\nEOF\n",
            "cat > doc.md << 'EOF'\ngit push origin develop\nEOF\n",
            "cat > doc.md <<-EOF\n\tgit push origin develop\n\tEOF\n",
        ):
            with self.subTest(command=command):
                self.assertEqual(command_line.invocations(command, "git"), [])

    def test_command_after_a_heredoc_body_is_inspected(self):
        """bodyの後ろのcommandは見る。**bodyの引用符で検査が止まらない。**

        bodyを落とさずに`tokenize`へ渡すと、body の`'`1つで`shlex`が失敗し、
        **後ろの`git push`まで検査できない。**
        """
        command = (
            "cat > doc.md <<'EOF'\n"
            "それはできない。don't\n"
            "EOF\n"
            "git push origin develop"
        )
        self.assertEqual(
            command_line.invocations(command, "git"),
            [["push", "origin", "develop"]],
        )

    def test_two_heredocs_on_one_line_are_both_skipped(self):
        """1行に2つ開いたheredocのbodyを、開いた順に読み飛ばす。"""
        command = (
            "cat <<A <<B\n"
            "git push origin develop\n"
            "A\n"
            "gh pr merge 1\n"
            "B\n"
            "git push origin develop"
        )
        self.assertEqual(
            command_line.invocations(command, "git"),
            [["push", "origin", "develop"]],
        )
        self.assertEqual(command_line.invocations(command, "gh"), [])

    def test_carriage_return_is_not_a_separator(self):
        r"""`\r`は区切りにしない。**bashも語の一部として扱う。**

        `shlex`が`\r`を空白として落とすため、`develop\r`は`develop`として読む。
        bashへ渡せば`fatal: invalid refspec`で落ちる形であり（2026-09-12に実測）、
        **こちらはbashより厳しい側へ出る。**取り落としではないため合わせない。
        """
        self.assertEqual(
            command_line.segments("git push origin develop\r"),
            ["git push origin develop\r"],
        )
        self.assertEqual(
            command_line.invocations("git push origin develop\r", "git"),
            [["push", "origin", "develop"]],
        )

    def test_crlf_heredoc_body_is_skipped(self):
        r"""CRLFのfileでも、delimiterと終端行がどちらも`EOF\r`になり body を落とす。

        **走るcommandの並びはbashと同じである。**bashもbodyの`git push`を実行せず、
        `git tag`だけを実行する。**これは`DIVERGENT_CASES`の同じ形が、
        bashを起動して毎回測っている**（`test_known_divergences_from_bash_are_measured`）。
        **引数は一致しない。**bashは`v1\r`を渡すが、`shlex`が`\r`を落とすため`v1`として読む。
        **そのため`BASH_CASES`へは入れていない。**
        """
        command = "cat > d.md <<EOF\r\ngit push origin develop\r\nEOF\r\ngit tag v1\r\n"
        self.assertEqual(command_line.invocations(command, "git"), [["tag", "v1"]])

    def test_herestring_has_no_body(self):
        """`<<<`はherestringであり、bodyを持たない。次の行は普通のcommandである。"""
        self.assertEqual(
            command_line.invocations("grep x <<<'text'\ngit push origin develop", "git"),
            [["push", "origin", "develop"]],
        )

    def test_line_continuation_joins_the_command(self):
        r"""`\`改行はbashと同じく消す。**残すと引数の位置がずれる。**

        `shlex`は`\`改行を改行1文字の語として返すため、`git push \`改行`origin develop`の
        `origin`が第1引数でなくなる（2026-09-12に実測）。
        """
        for command in (
            "git push \\\n  origin develop",
            "git \\\n  push origin develop",
        ):
            with self.subTest(command=command):
                self.assertEqual(
                    command_line.invocations(command, "git"),
                    [["push", "origin", "develop"]],
                )

    def test_unterminated_quote_is_still_not_inspected(self):
        """引用符が閉じていないcommandから、`invocations`は呼び出しを返さない。

        引用の中で切らないため、後ろの行も引用の中として読む。`tokenize`が失敗し、
        `invocations`は空を返す。gh か、見張る操作の git の字があれば、止める理由になる。
        """
        self.assertIsNotNone(
            command_line.unreadable_command_reason("echo 'x\ngit push origin develop")
        )
        self.assertEqual(
            command_line.invocations("echo 'x\ngit push origin develop", "git"), []
        )

    def test_separator_attached_to_the_previous_word_still_splits(self):
        """`;`などが前の語に付いていても区切る。

        `shlex.split`で分けると、`cd x; gh issue close 12`の`x;`が1語になり、
        後ろの`gh`を拾わず、closeの検査が掛からずに通る。引用の中の`;`は区切らない。
        """
        for command in ("cd /x; gh issue close 12", "true;gh issue close 12",
                        "cd /x&&gh issue close 12", "a||gh issue close 12",
                        "cat x|gh issue close 12"):
            with self.subTest(command=command):
                self.assertEqual(
                    command_line.invocations(command, "gh"), [["issue", "close", "12"]]
                )
        self.assertEqual(
            command_line.invocations("gh pr create --body 'a;b' --title x#y", "gh"),
            [["pr", "create", "--body", "a;b", "--title", "x#y"]],
        )

    def test_substitution_keeps_the_following_arguments(self):
        """置換の後ろの引数を、呼び出しの引数に残す。

        置換の中の`)`で語を切ると、`--hard`や`--body`が検査から落ちる。**前の分け方の呼び出しは
        先頭に必ず残る**ので、先頭を見る（足した呼び出しは後ろに並ぶ）。
        """
        cases = {
            "git reset $(git rev-parse HEAD) --hard": ["reset", "$(git", "rev-parse", "HEAD)", "--hard"],
            "git reset HEAD~$((n-1)) --hard": ["reset", "HEAD~$((n-1))", "--hard"],
            "git reset ${R%;*} --hard": ["reset", "${R%;*}", "--hard"],
            "git push $(echo origin) develop --dry-run":
                ["push", "$(echo", "origin)", "develop", "--dry-run"],
        }
        for command, arguments in cases.items():
            with self.subTest(command=command):
                self.assertEqual(command_line.invocations(command, "git")[0], arguments)
        self.assertEqual(
            command_line.invocations("diff <(git show a) b;git push origin develop", "git"),
            [["push", "origin", "develop"]],
        )

    def test_noclobber_redirect_is_not_a_pipe(self):
        """`>|`はredirectのまま1語にする。"""
        self.assertEqual(
            command_line.invocations("gh issue close 12 >|log", "gh"),
            [["issue", "close", "12", ">|log"]],
        )

    def test_redirect_stays_one_word(self):
        """redirectは1語のままにする。

        `2>/dev/null`を`2`、`>`、`/dev/null`に分けると、`gh issue close 2>/dev/null 12`の
        対象を#2と読み、`git checkout main 2>/dev/null`の`2`と`/dev/null`をpathspecと読む。
        """
        cases = {
            "gh issue close 2>/dev/null 12": [["issue", "close", "2>/dev/null", "12"]],
            "git checkout main 2>/dev/null": [["checkout", "main", "2>/dev/null"]],
            "git log 2>&1|cat": [["log", "2>&1|cat"], ["log", "2>&1"]],
            "git log &>out;git status": [["log", "&>out;git", "status"], ["log", "&>out"], ["status"]],
        }
        for command, expected in cases.items():
            with self.subTest(command=command):
                program = "gh" if command.startswith("gh") else "git"
                self.assertEqual(command_line.invocations(command, program), expected)

    def test_tokenize_still_treats_newline_as_whitespace(self):
        """**`tokenize`は改行を語として返さない。**語の切り方をhookが共有している。

        改行を語として返すようにすると、それらの判定まで動く。
        **改行の区切りは`segments`側で持つ。**
        """
        self.assertEqual(
            command_line.tokenize("cat x\ngit push"), ["cat", "x", "git", "push"]
        )

    # `git`の呼び出しを記録するだけのshim。**PATHの先頭へ置いて本物を隠す。**
    # shebangは`sys.executable`で書く。**`python3`がPATHに無い環境でも記録が空にならない。**
    GIT_SHIM = (
        f"#!{sys.executable}\n"
        "import json, os, sys\n"
        "open(os.environ['GIT_SHIM_LOG'], 'a', encoding='utf-8')"
        ".write(json.dumps(sys.argv[1:]) + '\\n')\n"
    )

    # bashが実際に起動する`git`と突き合わせる形。改行（LF／CRLF／空行と字下げ）、
    # 既存の区切り、heredoc（`<<`／`<<-`／終端後の続き／2つ同時）、行継続、
    # コメント、算術の`<<`を含む。**この表は等値で突き合わせるため、
    # bashと一致しない形は入れない。**それらは`DIVERGENT_CASES`が持つ
    # （**数はそちらが正本である。ここへ書き写さない。**理由は各testが持つ）。
    BASH_CASES = (
        "cat x\ngit push origin develop",
        "cat x\r\ngit push origin develop",
        "cat x\n\n  git push origin develop",
        "git status\ngit add -A\ngit commit -m x\ngit push origin develop",
        "cat x ; git push origin develop",
        "cat x && git push origin develop",
        "cat x | git push origin develop",
        "git push \\\n  origin develop",
        "git \\\n  push origin develop",
        'git commit -m "題\n\n本文" && git push origin develop',
        "cat > doc.md <<'EOF'\ngit push origin develop\nEOF\ngit status",
        "cat > doc.md <<-EOF\n\tgit push origin develop\n\tEOF\ngit status",
        "echo $((1 << 2))\ngit push origin develop",
        "git push origin main # develop",
        # **`gh`は使わない。**本物の`gh`は内部で`git`を起動するため、shimがそれを拾う。
        "echo x # git push origin develop",
        # 変数を空にすると`&&`が短絡し、bashは`git`を起動しない。**値を入れて測る。**
        "x=abc\ntest ${#x} -gt 0 && git push origin develop",
        "echo ${x}#1\ngit status",
        "echo a\\ #b && git push origin develop",
        "echo $(date)#x ; git push origin develop",
        "MSG=$(\ngit push origin develop\n)",
        "cat > doc.md <<'EOF'\nそれはできない。don't\nEOF\ngit push origin develop",
        "cat <<A <<B\ngit push origin develop\nA\ngit tag v1\nB\ngit push origin develop",
        "grep x <<<'text'\ngit push origin develop",
        "# git push origin develop\ngit status",
        "echo 'git push origin develop'\ngit status",
        "env FOO=1 git push origin develop\ngit status",
        "cd .\ngit push origin develop",
        "{ git push origin develop ; }\ngit status",
    )

    def test_invocations_match_what_bash_executes(self):
        """**bashが実際に起動した`git`と、`invocations`が返す並びを突き合わせる。**

        guardとbashでcommandの区切りが違うと、並びがずれる。
        **ずれを直接測る。**`git`を記録するだけのshimでPATHの先頭を差し替え、
        `bash -c`で実行して、記録された引数の並びと比較する。

        **本物の`git`は走らない。**shimが同じ名前で先に見つかる。実行するdirectoryも
        tempdirであり、`cat > doc.md`はそこへ書く。
        """
        bash = shutil.which("bash")
        if bash is None:
            self.skipTest("bashが無い")
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            shim = root / "git"
            shim.write_text(self.GIT_SHIM, encoding="utf-8")
            shim.chmod(0o755)
            (root / "x").write_text("x\n", encoding="utf-8")
            log = root / "log.jsonl"
            environment = dict(os.environ)
            environment["PATH"] = f"{root}{os.pathsep}{environment['PATH']}"
            environment["GIT_SHIM_LOG"] = str(log)
            for command in self.BASH_CASES:
                with self.subTest(command=command):
                    log.write_text("", encoding="utf-8")
                    subprocess.run(
                        [bash, "-c", command], cwd=str(root), env=environment,
                        capture_output=True, text=True, encoding="utf-8", timeout=60,
                    )
                    executed = [
                        json.loads(line)
                        for line in log.read_text(encoding="utf-8").splitlines()
                        if line.strip()
                    ]
                    self.assertEqual(
                        command_line.invocations(command, "git"), executed,
                        f"bashが実行したものと一致しない: {command!r}",
                    )

    # bashと一致しない形。**ずれていることを測る。**`BASH_CASES`の等値検査へは入れられない。
    DIVERGENT_CASES = (
        # `shlex`が`\r`を空白として落とすため、引数末尾の`\r`が消える。
        ("git push origin develop\r",
         [["push", "origin", "develop\r"]], [["push", "origin", "develop"]]),
        # 同じ理由。bodyの読み飛ばし自体はbashと同じ結果になる。
        ("cat > d.md <<EOF\r\ngit push origin develop\r\nEOF\r\ngit tag v1\r\n",
         [["tag", "v1\r"]], [["tag", "v1"]]),
        # 終端行の無いheredoc。bashはEOFまでbodyとして読み、`git`を実行しない。
        ("cat <<EOF\ngit push origin develop",
         [], [["push", "origin", "develop"]]),
        # `)`を語の区切りに数えないため、`#`をコメントと読まない。bashは読む。
        # **`)`は形で意味が変わり、字句では区別できない**（`WORD_BREAKS`のコメント）。
        ("(echo hi)#x ; git push origin develop",
         [], [["push", "origin", "develop"]]),
        # 多重度の乖離。**bashは2回起動するが、返すのは1件である。**
        ("for i in 1 2; do\ngit push origin develop\ndone",
         [["push", "origin", "develop"], ["push", "origin", "develop"]],
         [["push", "origin", "develop"]]),
        # 空delimiter。bashは空行かEOFまでbodyとして読み、`git`を実行しない。
        ("cat <<''\ngit push origin develop",
         [], [["push", "origin", "develop"]]),
        # 部分終端。Bのbodyがそのままendまで伸び、bashは`git`を実行しない。
        ("cat <<A <<B\nx\nA\ngit push origin develop",
         [], [["push", "origin", "develop"]]),
        # **門が黙る側。**算術の`<<`をheredocと読み違え、後から現れた`2`を終端行と見て
        # bodyごと落とす。**bashはpushを実行する。**
        ("echo $((1 << 2))\ngit push origin develop\n2\n",
         [["push", "origin", "develop"]], []),
        # **門が黙る側。**bodyを実行する側へ流す形。落としてよいのは、受け取る側が
        # bodyをcommandとして実行しない場合だけである。
        ("bash <<'EOF'\ncd . ; git push origin develop\nEOF\n",
         [["push", "origin", "develop"]], []),
        # 条件分岐。bashは走らせないが、字句だけで見るこちらは1件返す。
        ("if false; then\ngit push origin develop\nfi",
         [], [["push", "origin", "develop"]]),
        # 1行の条件分岐も同じ。予約語の後ろをcommand位置として読む。
        ("if false; then git push origin develop; fi",
         [], [["push", "origin", "develop"]]),
    )

    def test_known_divergences_from_bash_are_measured(self):
        """**bashと一致しない形を、ずれたまま固定する。**

        `BASH_CASES`は等値で突き合わせるため、これらは入れられない。
        **入れずに黙っていると、ずれが記録から消える。**各形の判断の理由は
        `hooks/command_line.py`のdocstringと、対応する個別のtestが持つ。

        **`BASH_CASES`と同じ仕組みで、一致しないことの方を測る。**引数の中身だけがずれる形も、
        起動の有無や回数がずれる形も入れてある。

        **ここに在るのは乖離の全件ではない。**引用の中の`\\`改行は
        `CodeRabbitGateTests.test_line_continuation_inside_the_body_is_still_missed`が固定しており、
        **bashと突き合わせる形では測っていない。**
        """
        bash = shutil.which("bash")
        if bash is None:
            self.skipTest("bashが無い")
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            shim = root / "git"
            shim.write_text(self.GIT_SHIM, encoding="utf-8")
            shim.chmod(0o755)
            log = root / "log.jsonl"
            environment = dict(os.environ)
            environment["PATH"] = f"{root}{os.pathsep}{environment['PATH']}"
            environment["GIT_SHIM_LOG"] = str(log)
            for command, by_bash, by_parse in self.DIVERGENT_CASES:
                with self.subTest(command=command):
                    log.write_text("", encoding="utf-8")
                    subprocess.run(
                        [bash, "-c", command], cwd=str(root), env=environment,
                        capture_output=True, text=True, encoding="utf-8", timeout=60,
                    )
                    executed = [
                        json.loads(line)
                        for line in log.read_text(encoding="utf-8").splitlines()
                        if line.strip()
                    ]
                    self.assertEqual(executed, by_bash, "bash側の観測が変わった")
                    self.assertEqual(
                        command_line.invocations(command, "git"), by_parse,
                        "こちら側の読みが変わった",
                    )

    def test_blank_and_empty_commands_have_no_segments(self):
        """空と空白だけのcommandは区切りを持たない。**空を1つのcommandと数えない。**"""
        for command in ("", "   ", "\n", "\n\n  \n"):
            with self.subTest(command=command):
                self.assertEqual(command_line.segments(command), [])


GIT_HOOK_BYPASS_GUARD = str(SCRIPTS_ROOT / "hooks" / "git_hook_bypass_guard.py")


class GitHookBypassGuardTests(unittest.TestCase):
    """git の hook を飛ばす操作を止める hook の test。

    **止めない形も、止める形と同じだけ見る。**`.githooks` を指す形と、push の `-n`（dry run）を
    止めると、勧めている書き方まで使えなくなる。
    """

    def assertDenied(self, command, contains=None):
        code, output = _invoke(GIT_HOOK_BYPASS_GUARD, command)
        self.assertEqual(code, 0, command)
        self.assertIsNotNone(output, f"通してしまった: {command}")
        self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny", command)
        if contains:
            self.assertIn(contains, _reason(output))

    def assertAllowed(self, command):
        code, output = _invoke(GIT_HOOK_BYPASS_GUARD, command)
        self.assertEqual(code, 0, command)
        self.assertIsNone(output, f"止めてしまった: {command}")

    def test_commit_without_verification_is_denied(self):
        for command in (
            "git commit --no-verify -m x",
            "git commit --no-veri -m x",
            "git commit -n -m x",
            "git commit -nm x",
            "git commit -anm x",
            "git -C /x commit --no-verify -m x",
            # 値を次の語で取る global option の後ろの subcommand も読む。
            "git --attr-source HEAD commit --no-verify -m x",
            "git --shallow-file x commit --no-verify -m x",
            # `=` でつないだ形も止める。
            "git --attr-source=HEAD commit --no-verify -m x",
            "cd /x && git commit -n -m x",
            "cd /x;git commit -n -m x",
            "git commit -m -- -n",
            "git commit -m -- -na",
            "git commit -m -- --no-veri",
            "git commit --message -- -na",
            "git commit -nmfix1",
            "git commit -nm日本語",
            "git commit -nF-",
            "git commit -anm\"x y\"",
            # 止めすぎ（module の docstring の1）。語の位置を見ない。
            "git commit -m -n",
            "git commit -F msg.txt -- -n",
            "git commit -m \"-n flag\"",
        ):
            with self.subTest(command=command):
                self.assertDenied(command, "--no-verify")

    def test_push_without_verification_is_denied(self):
        for command in ("git push --no-verify", "git push --no-verify origin develop",
                        "git -c credential.helper= push --no-verify",
                        "git --shallow-file x push --no-verify"):
            with self.subTest(command=command):
                self.assertDenied(command, "git push --no-verify")

    def test_hooks_path_change_is_denied(self):
        for command in (
            "git -c core.hooksPath=/dev/null commit -m x",
            "git -c core.hookspath= commit -m x",
            "git -c CORE.HOOKSPATH=./.githooks commit -m x",
            "git -c core.hooksPath commit -m x",
            "git --config-env core.hooksPath=H commit -m x",
            "git --config-env=core.hooksPath=H commit -m x",
        ):
            with self.subTest(command=command):
                self.assertDenied(command, "hook の場所を変えている")

    def test_hooks_path_through_the_environment_is_not_checked(self):
        """環境変数の形は止めない（module の docstring に書いた限界）。"""
        for command in (
            "GIT_CONFIG_PARAMETERS=\"'core.hooksPath'='/dev/null'\" git commit -m x",
            "GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=/dev/null git commit -m x",
            "export GIT_CONFIG_KEY_0=core.hooksPath",
            "cd /x;GIT_CONFIG_PARAMETERS=\"'core.hooksPath'='/dev/null'\" git commit -m x",
            "env GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=x git commit -m x",
            "sudo GIT_CONFIG_PARAMETERS=\"'core.hooksPath'='/dev/null'\" git commit -m x",
            "declare -x GIT_CONFIG_KEY_0=core.hooksPath",
            "if true; then export GIT_CONFIG_KEY_0=core.hooksPath; fi",
            "echo GIT_CONFIG_KEY_0=core.hooksPath",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_config_write_of_hooks_path_is_denied(self):
        for command in (
            "git config core.hooksPath /dev/null",
            "git config --local core.hooksPath .githooks",
            "git config --unset core.hooksPath",
            "git config unset core.hooksPath",
            "git config set core.hooksPath x",
            "git config core.hooksPath get",
            "git config core.hooksPath /dev/null --local",
            "git config --unset-al core.hooksPath",
            "git config -- core.hooksPath -x",
            "git config --comment get core.hooksPath /dev/null",
            "git config --file list core.hooksPath x",
            # 止めすぎ（module の docstring の4）。`config` の直後が読む形でない読み出しも止める。
            "git config core.hooksPath",
            "git config --show-origin core.hooksPath",
            "git config --show-origin --get core.hooksPath",
            "git config --local --get core.hooksPath",
        ):
            with self.subTest(command=command):
                self.assertDenied(command, "core.hooksPath")

    def test_commands_that_keep_the_hooks_pass(self):
        for command in (
            "git commit -m x",
            "git commit -am x",
            "git commit -m 'no -n here'",
            "git -c core.hooksPath=.githooks commit -m x",
            "git --attr-source HEAD commit -m x",
            "git push",
            "git push -n origin develop",
            "git push --dry-run",
            "git config --get core.hooksPath",
            "git config get core.hooksPath",
            "git config --list",
            "git config user.name x",
            "git log -n 3",
            "echo git commit --no-verify",
            "GIT_CONFIG_NOSYSTEM=1 git status",
            "git commit -uno -m x",
            "git commit -m\"Add main\"",
            "git commit -C HEAD --amend",
            "git config --get core.hooksPath .githooks",
        ):
            with self.subTest(command=command):
                self.assertAllowed(command)

    def test_unreadable_input_blocks(self):
        result = subprocess.run(
            [sys.executable, GIT_HOOK_BYPASS_GUARD], input=b"\xff\xfe", capture_output=True, timeout=60,
        )
        self.assertEqual(result.returncode, 2)
        self.assertIn("git_hook_bypass_guard", result.stderr.decode("utf-8"))


class HookPayloadShapeTests(unittest.TestCase):
    """**hookが、mappingでない入力で落ちないことを確かめる**。

    **後から足したhookもこの一覧へ入れる。**
    """

    HOOKS = (GH_GUARD, BASE_GUARD, CODERABBIT_GATE, WORKTREE_GUARD, GIT_HOOK_BYPASS_GUARD,
             TOP_CHECKOUT_GUARD)

    MALFORMED = (
        "[]",
        '"text"',
        "null",
        "0",
        '{"tool_input": ["x"]}',
        '{"tool_input": "x"}',
        '{"tool_input": {"command": 1}}',
        "{}",
    )

    def test_no_hook_raises_on_malformed_payload(self):
        """例外を出さず、素通りする。**return code 0かつstdoutが空である。**"""
        for script in self.HOOKS:
            for payload in self.MALFORMED:
                with self.subTest(script=Path(script).name, payload=payload):
                    result = subprocess.run(
                        [sys.executable, script],
                        input=payload, capture_output=True, text=True,
                        encoding="utf-8", errors="replace", timeout=120,
                        env={**os.environ,
                             "DESKCAT_SKIP_GH_GUARD": "",
                             "DESKCAT_SKIP_BASE_GUARD": "",
                             "DESKCAT_SKIP_WORKTREE_GUARD": ""},
                    )
                    self.assertEqual(result.returncode, 0,
                                     f"{Path(script).name} が落ちた: {result.stderr[:300]}")
                    self.assertNotIn("Traceback", result.stderr,
                                     f"{Path(script).name} が例外を出した")
                    self.assertEqual(result.stdout.strip(), "",
                                     f"{Path(script).name} が止めてしまった")


class SourceCompileWarningTests(unittest.TestCase):
    """**hooksに限らず、`git ls-files`の全`.py`を対象にする。**"""

    def test_no_python_source_warns_on_compile(self):
        """compileで警告を出す`.py`を置かない。

        **新しいPythonでは、invalid escape sequenceがSyntaxWarningとしてstderrへ出る。**
        hookの子processのstderrが空であることを確かめるtestがそれで落ち、
        push前の検査を通せなくなる。**CIでは出ない。**このfileが先に`command_line`を
        importして`.pyc`を作るため、子processはsourceをcompileし直さない。
        `PYTHONDONTWRITEBYTECODE=1`の端末でだけ表に出る。
        """
        result = subprocess.run(
            ["git", "ls-files", "-z", "*.py"],
            cwd=REPO_ROOT_FOR_TEMPLATES, capture_output=True, check=True,
        )
        paths = [p for p in result.stdout.decode("utf-8").split("\0") if p]
        self.assertTrue(paths, "git ls-filesが.pyを1本も返さない")
        found = []
        for path in paths:
            source = (REPO_ROOT_FOR_TEMPLATES / path).read_text(encoding="utf-8")
            with warnings.catch_warnings(record=True) as caught:
                warnings.simplefilter("always")
                compile(source, path, "exec")
            found += [f"{path}:{w.lineno}: {w.message}" for w in caught
                      if issubclass(w.category, (SyntaxWarning, DeprecationWarning))]
        self.assertEqual(found, [])



class LaunchLineFailClosedTests(unittest.TestCase):
    """hook が走れなかったとき、起動の行が黙って通さない。

    Claude Code は hook の 0 と 2 以外の終わり方を「止めない誤り」として扱い、tool をそのまま走らせる。
    publication guard（exit 2）と top_checkout_guard（ask）を除く8行は、
    `scripts/hooks/run_hook.sh` を通して起動する。run_hook.sh は hook の 0・2 と、記録の側の hook が
    意図して返す 3（`hook_input.NOTICE`）をそのまま返す。それ以外は PreToolUse で ask、PostToolUse で
    exit 2 に倒す。Stop は止めずに exit 1 と理由を返す（stop_claim_guard は判定できなければ通す方針）。
    """

    WRAPPED = (
        ("pre", "gh_metadata_guard"), ("pre", "coderabbit_gate"), ("pre", "branch_base_guard"),
        ("pre", "worktree_guard"), ("pre", "git_hook_bypass_guard"), ("pre", "review_record"),
        ("post", "review_record"), ("stop", "stop_claim_guard"),
    )
    EVENTS = {"pre": "PreToolUse", "post": "PostToolUse", "stop": "Stop"}
    # run_hook.sh を通さない2行。どちらも自分の起動の行で止める側に倒す。
    OWN_LINES = ("publication_guard_hook.py", "top_checkout_guard.py")

    def setUp(self):
        self.directory = tempfile.mkdtemp(prefix="deskcat-launch-")
        self.addCleanup(shutil.rmtree, self.directory, ignore_errors=True)
        self.project = str(Path(self.directory) / "project")
        shutil.copytree(SCRIPTS_ROOT, Path(self.project) / "scripts",
                        ignore=shutil.ignore_patterns("__pycache__"))
        self.hooks = Path(self.project) / "scripts" / "hooks"
        self.work = str(Path(self.directory) / "work")
        os.mkdir(self.work)
        _git(self.work, "init", "-q")

    def _settings(self):
        return json.loads(
            (REPO_ROOT_FOR_TEMPLATES / ".claude" / "settings.json").read_text(encoding="utf-8"))

    def _line(self, event, name):
        commands = [hook["command"] for entry in self._settings()["hooks"][self.EVENTS[event]]
                    for hook in entry["hooks"] if f'"$W" {event} {name};' in hook["command"]]
        self.assertEqual(len(commands), 1, (event, name))
        return commands[0]

    def _payload(self, event, command="git status", stop_active=False):
        if event == "stop":
            return json.dumps({"hook_event_name": "Stop", "session_id": "t",
                               "transcript_path": str(Path(self.directory) / "none.jsonl"),
                               "stop_hook_active": stop_active})
        if event == "post":
            return json.dumps({"hook_event_name": "PostToolUse", "session_id": "t",
                               "tool_name": "Skill", "tool_input": {"skill": "simplify"},
                               "tool_response": {}})
        return json.dumps({"hook_event_name": "PreToolUse", "session_id": "t",
                           "tool_name": "Bash", "tool_input": {"command": command}})

    def _environment(self, project, path=None):
        env = {key: value for key, value in os.environ.items()
               if key != "CLAUDE_PROJECT_DIR" and not key.startswith(("GIT_", "DESKCAT_"))}
        env["PATH"] = path or f"{_GH_SHIM_DIR}{os.pathsep}{os.environ['PATH']}"
        env["GIT_CEILING_DIRECTORIES"] = self.directory
        if project is not None:
            env["CLAUDE_PROJECT_DIR"] = project
        return env

    def _run(self, event, name, payload=None, project="", cwd=None, path=None):
        """起動の行を bash で走らせ、`(exit code, 標準出力, 標準エラー)` を返す。"""
        payload = self._payload(event) if payload is None else payload
        result = subprocess.run(
            [shutil.which("bash"), "-c", self._line(event, name)],
            cwd=cwd or self.work, input=payload.encode("utf-8"), capture_output=True, timeout=120,
            env=self._environment(self.project if project == "" else project, path),
        )
        return (result.returncode, result.stdout.decode("utf-8"),
                result.stderr.decode("utf-8", "replace"))

    def _direct(self, event, name, payload):
        result = subprocess.run(
            [sys.executable, str(self.hooks / f"{name}.py")], cwd=self.work,
            input=payload.encode("utf-8"), capture_output=True, timeout=120,
            env=self._environment(self.project),
        )
        return result.returncode, result.stdout.decode("utf-8")

    def assertFailsClosed(self, event, name, result):
        code, out, err = result
        if event == "pre":
            self.assertEqual(code, 0, err)
            decision = json.loads(out)["hookSpecificOutput"]
            self.assertEqual(decision["permissionDecision"], "ask")
            self.assertIn(f"{name}.py", decision["permissionDecisionReason"])
            self.assertIn("確かめを行っていない" if "run_hook" in decision["permissionDecisionReason"]
                          else "確かめていない", decision["permissionDecisionReason"])
        else:
            self.assertEqual(code, 1 if event == "stop" else 2, err)
            self.assertEqual(out, "")
            self.assertIn(f"{name}.py", err)

    def _replace(self, name, body):
        """hook の本体を差し替え、test の終わりに戻す。body が None なら消す。"""
        path = self.hooks / f"{name}.py"
        original = path.read_bytes()
        self.addCleanup(path.write_bytes, original)
        if body is None:
            path.unlink()
        else:
            path.write_text(body, encoding="utf-8")

    def test_every_launch_line_fails_closed(self):
        """settings の hook の起動の行は、run_hook.sh を通すか、自分の行で止める側に倒す2行だけである。"""
        wrapped = []
        for event, entries in self._settings()["hooks"].items():
            for entry in entries:
                for hook in entry["hooks"]:
                    command = hook["command"]
                    if any(f"scripts/hooks/{own}" in command for own in self.OWN_LINES):
                        continue
                    self.assertIn('exec sh "$W" ', command)
                    self.assertNotIn("exec python3", command)
                    self.assertNotIn("|| exit 0", command)
                    short = {value: key for key, value in self.EVENTS.items()}[event]
                    wrapped += [pair for pair in self.WRAPPED if f'"$W" {pair[0]} {pair[1]};' in command
                                and pair[0] == short]
        self.assertEqual(sorted(wrapped), sorted(self.WRAPPED))

    BROKEN_BODIES = (
        ("import に失敗", "import deskcat_missing_module_977\n"),
        ("例外で落ちる", "raise RuntimeError('boom')\n"),
        ("何も出さずに exit 1", "import sys\nsys.exit(1)\n"),
        ("出力の後に exit 1", "print('{}')\nraise SystemExit(1)\n"),
        ("exit 4", "raise SystemExit(4)\n"),
        ("exit 3（NOTICE を返さない hook の故障の形）", "raise SystemExit(3)\n"),
        ("signal で落ちる", "import os, signal\nos.kill(os.getpid(), signal.SIGKILL)\n"),
    )

    def test_broken_hook_fails_closed(self):
        """hook が無い・import に失敗・例外・0 と 2 以外の終わり方で、止める側に倒す。"""
        for event, name in self.WRAPPED:
            for label, body in (("hook が無い", None),) + self.BROKEN_BODIES:
                if name == "review_record" and label.startswith("exit 3"):
                    continue
                with self.subTest(event=event, hook=name, case=label):
                    with contextlib.ExitStack() as stack:
                        path = self.hooks / f"{name}.py"
                        original = path.read_bytes()
                        stack.callback(path.write_bytes, original)
                        if body is None:
                            path.unlink()
                        else:
                            path.write_text(body, encoding="utf-8")
                        self.assertFailsClosed(event, name, self._run(event, name))

    def test_missing_shared_module_fails_closed(self):
        """実際の hook で、共通の module が無いときに黙って通らない。"""
        cases = (("command_line", [pair for pair in self.WRAPPED if pair[1] != "review_record"]),
                 ("hook_input", [pair for pair in self.WRAPPED if pair[1] == "review_record"]))
        for module, pairs in cases:
            path = self.hooks / f"{module}.py"
            original = path.read_bytes()
            path.unlink()
            try:
                for event, name in pairs:
                    with self.subTest(module=module, event=event, hook=name):
                        self.assertFailsClosed(
                            event, name, self._run(event, name, self._payload(event, "gh pr merge 5")))
            finally:
                path.write_bytes(original)

    def test_launcher_unavailable_fails_closed(self):
        """run_hook.sh が無い、`$R` が空、python3 が無いときも、止める側に倒す。"""
        outside = str(Path(self.directory) / "outside")
        os.mkdir(outside)
        bin_dir = Path(self.directory) / "nopython"
        bin_dir.mkdir()
        for tool in ("git", "sh"):
            (bin_dir / tool).symlink_to(shutil.which(tool))
        launcher = self.hooks / "run_hook.sh"
        for event, name in self.WRAPPED:
            with self.subTest(event=event, hook=name, case="R が空"):
                self.assertFailsClosed(event, name, self._run(event, name, project=None, cwd=outside))
            with self.subTest(event=event, hook=name, case="python3 が無い"):
                self.assertFailsClosed(event, name, self._run(event, name, path=str(bin_dir)))
        original = launcher.read_bytes()
        launcher.unlink()
        try:
            for event, name in self.WRAPPED:
                with self.subTest(event=event, hook=name, case="run_hook.sh が無い"):
                    result = self._run(event, name)
                    self.assertFailsClosed(event, name, result)
                    self.assertIn("run_hook.sh", result[1] + result[2])
        finally:
            launcher.write_bytes(original)

    def test_launcher_is_checked_out_with_lf(self):
        """run_hook.sh は改行を LF で checkout する。CRLF では sh が読めず exit 2 で終わり、Stop が止まり続ける。"""
        result = subprocess.run(
            ["git", "check-attr", "eol", "--", "scripts/hooks/run_hook.sh"],
            cwd=REPO_ROOT_FOR_TEMPLATES, capture_output=True, text=True, check=True)
        self.assertEqual(result.stdout.strip(), "scripts/hooks/run_hook.sh: eol: lf")

    def test_launcher_unrunnable_fails_closed(self):
        """sh が PATH に無い、run_hook.sh が読めない、のどちらでも、起動の行の中で止める側に倒す。

        exec が失敗すると 127、読めない script を bash の sh で開くと 126 で終わり、止めない誤りになる。
        """
        no_sh = Path(self.directory) / "nosh"
        no_sh.mkdir()
        for tool in ("git", "python3"):
            (no_sh / tool).symlink_to(shutil.which(tool))
        for event, name in self.WRAPPED:
            with self.subTest(event=event, hook=name, case="sh が無い"):
                result = self._run(event, name, path=str(no_sh))
                self.assertFailsClosed(event, name, result)
                self.assertIn("sh が無い", result[1] + result[2])
        if os.geteuid() == 0:
            self.skipTest("root は読む権限の無い file も読めるので、読めない形を作れない")
        launcher = self.hooks / "run_hook.sh"
        launcher.chmod(0)
        try:
            for event, name in self.WRAPPED:
                with self.subTest(event=event, hook=name, case="run_hook.sh が読めない"):
                    result = self._run(event, name)
                    self.assertFailsClosed(event, name, result)
                    self.assertIn("読めない", result[1] + result[2])
        finally:
            launcher.chmod(0o644)

    def test_stop_never_blocks(self):
        """Stop は、hook が壊れても止めない（exit 1 と理由）。stop_hook_active で分けない。止まり続けない。"""
        launcher = self.hooks / "run_hook.sh"
        for active in (False, True):
            payload = self._payload("stop", stop_active=active)
            with self.subTest(case="壊れた hook", stop_hook_active=active):
                self._replace("stop_claim_guard", "raise SystemExit(1)\n")
                code, out, err = self._run("stop", "stop_claim_guard", payload)
                self.assertEqual((code, out), (1, ""))
                self.assertIn("stop_claim_guard.py", err)
            with self.subTest(case="run_hook.sh が無い", stop_hook_active=active):
                original = launcher.read_bytes()
                launcher.unlink()
                try:
                    code, out, err = self._run("stop", "stop_claim_guard", payload)
                finally:
                    launcher.write_bytes(original)
                self.assertEqual((code, out), (1, ""))
                self.assertIn("run_hook.sh", err)

    def test_notice_passes_only_for_review_record(self):
        """NOTICE（3）は、意図して返す review_record だけ 3 のまま標準エラーとともに返す。

        ほかの hook は NOTICE を返さないので、3 は故障として止める側に倒す（Windows では abort が 3 で終わる）。
        """
        body = ("import sys\nimport hook_input\nsys.stderr.write('記録しない理由\\n')\n"
                "sys.exit(hook_input.NOTICE)\n")
        for event, name in self.WRAPPED:
            with self.subTest(event=event, hook=name):
                self._replace(name, body)
                result = self._run(event, name)
                if name == "review_record":
                    self.assertEqual(result, (3, "", "記録しない理由\n"))
                else:
                    self.assertFailsClosed(event, name, result)

    def test_review_record_notice_is_not_asked(self):
        """実際の review_record が範囲を使えない Skill で返す NOTICE は、ask にならず 3 のまま通る。"""
        payload = json.dumps({"hook_event_name": "PreToolUse", "tool_name": "Skill",
                              "cwd": self.work, "tool_use_id": "t", "agent_id": "a",
                              "session_id": "s",
                              "tool_input": {"skill": "code-review", "args": "high --max-findings all"}})
        code, out, err = self._run("pre", "review_record", payload)
        self.assertEqual((code, out), (3, ""))
        self.assertIn("記録しない", err)

    def test_hook_decision_passes_unchanged(self):
        """hook の 0 と 2 は、標準出力・標準エラーを変えずにそのまま返す。"""
        deny = json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse",
                                                  "permissionDecision": "deny",
                                                  "permissionDecisionReason": "止める \"理由\" \\ 改行\nも"}},
                          ensure_ascii=False)
        ask = deny.replace('"deny"', '"ask"')
        for event, name in self.WRAPPED:
            for label, body, expected in (
                ("deny の JSON", f"print({deny!r})\n", (0, deny + "\n", "")),
                ("ask の JSON", f"print({ask!r})\n", (0, ask + "\n", "")),
                ("何も出さずに通す", "pass\n", (0, "", "")),
                ("exit 2", "import sys\nsys.stderr.write('止める理由\\n')\nsys.exit(2)\n",
                 (2, "", "止める理由\n")),
            ):
                with self.subTest(event=event, hook=name, case=label):
                    self._replace(name, body)
                    self.assertEqual(self._run(event, name), expected)

    def test_stdin_reaches_hook_unchanged(self):
        """hook の入力は、末尾の改行の有無を含めて、そのまま hook へ渡る。"""
        sink = Path(self.directory) / "stdin"
        body = (f"import sys\nopen({str(sink)!r}, 'wb').write(sys.stdin.buffer.read())\n")
        for event, name in self.WRAPPED:
            for payload in (self._payload(event), self._payload(event) + "\n",
                            '{"a": "x\\ny"}\n\n', "改行の無い  末尾  "):
                with self.subTest(event=event, hook=name, payload=payload):
                    self._replace(name, body)
                    self.assertEqual(self._run(event, name, payload)[0], 0)
                    self.assertEqual(sink.read_bytes(), payload.encode("utf-8"))

    REAL_COMMANDS = ("git status", "ls", "gh issue view 5", "gh pr view 5 --json title",
                     "git commit --no-verify -m x", "git reset --hard", "gh pr merge 5")

    def test_real_hooks_decide_the_same(self):
        """hookの判定（exit code と標準出力）を、起動の行が書き換えない。ふだんの git・gh は ask なしで通る。"""
        decided = 0
        for event, name in self.WRAPPED:
            commands = self.REAL_COMMANDS if event == "pre" else ("",)
            for command in commands:
                payload = self._payload(event, command)
                with self.subTest(event=event, hook=name, command=command):
                    direct = self._direct(event, name, payload)
                    code, out, _ = self._run(event, name, payload)
                    self.assertEqual((code, out.strip()), (direct[0], direct[1].strip()))
                    decided += bool(out.strip()) or code == 2
                    if command in ("git status", "ls", "gh issue view 5", "gh pr view 5 --json title", ""):
                        self.assertIn(code, (0, 2) if event == "stop" else (0,))
                        self.assertNotIn('"ask"', out)
        self.assertGreater(decided, 0, "止める判定が1つも出ない（比べる意味が無い）")


if __name__ == "__main__":
    unittest.main(verbosity=2)
