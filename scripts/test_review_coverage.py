#!/usr/bin/env python3
"""`scripts/review_coverage.py` と、それを使う hook の test。"""

import contextlib
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

SCRIPTS_ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPTS_ROOT))

import review_coverage as rc  # noqa: E402
sys.path.insert(0, str(SCRIPTS_ROOT / "hooks"))
import review_record as record  # noqa: E402
from test_hooks import GIT_IDENTITY, _reason, guard  # noqa: E402

RECORD_HOOK = str(SCRIPTS_ROOT / "hooks" / "review_record.py")

# レビューが行われたときの報告の形（指摘の一覧の JSON の囲み）。
REPORT = '```json\n[{"file": "a.py", "summary": "x"}]\n```'


def _linear(*names):
    """名前の列を1本の履歴とみなす ancestor 関数を返す。"""
    order = {name: index for index, name in enumerate(names)}
    return lambda a, b: a in order and b in order and order[a] <= order[b]


class ParseArgRangeTests(unittest.TestCase):
    def test_single_range_is_taken(self):
        self.assertEqual(rc.parse_arg_range("high abc~1..def --max-findings all"),
                         ("abc~1", "def"))
        self.assertEqual(rc.parse_arg_range("origin/develop..HEAD"),
                         ("origin/develop", "HEAD"))

    def test_no_range_or_several_or_three_dots_is_rejected(self):
        for args in ("high --max-findings all", "a..b c..d", "high a...b", "", None,
                     "a..", "..b", "a....b"):
            with self.subTest(args=args):
                self.assertIsNone(rc.parse_arg_range(args))


class UncoveredTests(unittest.TestCase):
    ANCESTOR = staticmethod(_linear("m", "c1", "c2", "c3", "h"))

    def test_contiguous_ranges_reach_head(self):
        ranges = [("m", "c2"), ("c2", "h")]
        self.assertIsNone(rc.uncovered("m", "h", ranges, self.ANCESTOR))

    def test_order_and_overlap_do_not_matter(self):
        ranges = [("c1", "h"), ("m", "c2")]
        self.assertIsNone(rc.uncovered("m", "h", ranges, self.ANCESTOR))

    def test_gap_reports_where_it_stopped(self):
        ranges = [("m", "c1"), ("c2", "h")]
        self.assertEqual(rc.uncovered("m", "h", ranges, self.ANCESTOR), "c1")

    def test_no_ranges_stop_at_the_start(self):
        self.assertEqual(rc.uncovered("m", "h", [], self.ANCESTOR), "m")
        self.assertIsNone(rc.uncovered("h", "h", [], self.ANCESTOR))

    def test_a_dead_end_does_not_hide_another_path(self):
        # m から b1 と b2 に分かれ、b2 だけが h へつながる（merge commit のある履歴）。
        edges = {("m", "b1"), ("m", "b2"), ("b2", "h"), ("m", "h"), ("b1", "h")}

        def ancestor(a, b):
            return a == b or (a, b) in edges

        ranges = [("m", "b1"), ("m", "b2"), ("b2", "h")]
        self.assertIsNone(rc.uncovered("m", "h", ranges, ancestor))

    def test_range_off_the_head_path_is_not_used(self):
        # x は head の祖先でない（rebase の前の commit など）。
        ancestor = _linear("m", "c1", "h")
        self.assertEqual(rc.uncovered("m", "h", [("m", "x"), ("x", "h")], ancestor), "m")


class CompletedRangesTests(unittest.TestCase):
    A, B, C = "a" * 40, "b" * 40, "c" * 40

    def test_pairs_by_tool_use_id_and_needs_success_and_report(self):
        records = [
            {"event": "started", "tool_use_id": "t1", "from": self.A, "to": self.B},
            {"event": "completed", "tool_use_id": "t1", "success": True, "report": True},
            {"event": "started", "tool_use_id": "t2", "from": self.B, "to": self.C},
            {"event": "completed", "tool_use_id": "t2", "success": False, "report": True},
            {"event": "started", "tool_use_id": "t3", "from": self.B, "to": self.C},
            {"event": "completed", "tool_use_id": "zz", "success": True, "report": True},
            {"event": "started", "tool_use_id": "t4", "from": "short", "to": self.C},
            {"event": "completed", "tool_use_id": "t4", "success": True, "report": True},
            # 印の無い記録（印を付ける前の記録）と、報告の形でなかった記録は数えない。
            {"event": "started", "tool_use_id": "t5", "from": self.B, "to": self.C},
            {"event": "completed", "tool_use_id": "t5", "success": True},
            {"event": "started", "tool_use_id": "t6", "from": self.B, "to": self.C},
            {"event": "completed", "tool_use_id": "t6", "success": True, "report": False},
        ]
        self.assertEqual(rc.completed_ranges(records), [(self.A, self.B)])


class FindingsReportTests(unittest.TestCase):
    """完了と数える報告の形（`is_findings_report`）。"""

    def test_reports_with_one_fence_of_objects_count(self):
        for result in (
            REPORT,
            "```json\n[]\n```",
            '前置き\n```json\n[{"file": "a.py"}, {"file": "b.py"}]\n```\n後書き',
        ):
            with self.subTest(result=result):
                self.assertTrue(rc.is_findings_report(result))

    def test_other_results_do_not_count(self):
        for result in (
            # 2026-11-28 に、利用の上限で止まった fork が返した実際の文。
            "You've hit your 5-hour limit · resets 6:50pm (Asia/Tokyo)",
            '[{"file": "a.py"}]',
            REPORT + "\n" + REPORT,
            "```json\n{\"file\": \"a.py\"}\n```",
            "```json\n[1, 2]\n```",
            "```json\n[not json]\n```",
            "",
            None,
        ):
            with self.subTest(result=result):
                self.assertFalse(rc.is_findings_report(result))


def _self_review(field, before="", after=""):
    """「自己レビュー」の節に、範囲の欄（印で囲んだ `field`）と、その前後の文を置いた本文。"""
    return (f"## 自己レビュー\n{before}\n{rc.BODY_FIELD_START}\n{field}\n"
            f"{rc.BODY_FIELD_END}\n{after}\n")


class BodyRangesTests(unittest.TestCase):
    def test_only_the_field_in_the_self_review_section_is_read(self):
        body = (
            "## 結果\n`aaaaaaa..bbbbbbb`\n"
            + _self_review(
                "範囲は `1111111..2222222`、`2222222..3333333` で、`4444444...5555555` は読まない。",
                before="- [x] チェックの行 `8888888..9999999`",
                after="指摘の対応：`ccccccc..ddddddd` を直した。",
            )
            + "## Review thread\n`6666666..7777777`\n"
        )
        self.assertEqual(rc.body_ranges(body),
                         [("1111111", "2222222"), ("2222222", "3333333")])

    def test_markers_may_have_surrounding_whitespace(self):
        body = (f"## 自己レビュー\n  {rc.BODY_FIELD_START}\t\n`1111111..2222222`\n"
                f" {rc.BODY_FIELD_END} \n")
        self.assertEqual(rc.body_ranges(body), [("1111111", "2222222")])

    def test_broken_field_reads_no_range(self):
        # 欄が無い、形が崩れた本文では、範囲が無いものとして止める（緩めない）。
        start, end, rng = rc.BODY_FIELD_START, rc.BODY_FIELD_END, "`1111111..2222222`"
        cases = {
            "欄が無い": f"## 自己レビュー\n{rng}\n",
            "終わりが無い": f"## 自己レビュー\n{start}\n{rng}\n",
            "始まりが無い": f"## 自己レビュー\n{rng}\n{end}\n",
            "終わりが先": f"## 自己レビュー\n{end}\n{rng}\n{start}\n",
            "始まりが2つ": f"## 自己レビュー\n{start}\n{rng}\n{start}\n{rng}\n{end}\n",
            "終わりが2つ": f"## 自己レビュー\n{start}\n{rng}\n{end}\n{rng}\n{end}\n",
            "印の行に他の字": f"## 自己レビュー\n{start} 範囲\n{rng}\n{end}\n",
            "節の外の欄": f"## 結果\n{start}\n{rng}\n{end}\n## 自己レビュー\n",
            "本文が無い": None,
        }
        for name, body in cases.items():
            with self.subTest(name):
                self.assertEqual(rc.body_ranges(body), [])


class BodySectionTests(unittest.TestCase):
    """「自己レビュー」の節の切り出し。"""

    RNG = "`1111111..2222222`"

    def test_headings_inside_a_code_fence_do_not_close_the_section(self):
        for fence in ("```", "~~~", "````", "  ```"):
            with self.subTest(fence=fence):
                body = _self_review(f"{self.RNG}\n{fence}text\n## 結果\n# 題\n{fence.strip()}")
                self.assertEqual(rc.body_ranges(body), [("1111111", "2222222")])

    def test_a_fenced_self_review_heading_does_not_open_the_section(self):
        example = _self_review("`aaaaaaa..bbbbbbb`")
        body = (f"## 結果\n```markdown\n{example}```\n"
                + _self_review(self.RNG) + "## Review thread\n")
        self.assertEqual(rc.body_ranges(body), [("1111111", "2222222")])

    def test_two_self_review_headings_read_no_range(self):
        # 始まりの印と終わりの印が別の節にあっても、その間を欄として読まない。
        start, end = rc.BODY_FIELD_START, rc.BODY_FIELD_END
        cases = {
            "印が別の節": f"## 自己レビュー\n{start}\n{self.RNG}\n## 自己レビュー\n{end}\n",
            "どちらの節も整う": _self_review(self.RNG) + _self_review("`3333333..4444444`"),
        }
        for name, body in cases.items():
            with self.subTest(name):
                self.assertEqual(rc.body_section(body), "")
                self.assertEqual(rc.body_ranges(body), [])

    def test_a_level_one_heading_closes_the_section(self):
        body = (f"## 自己レビュー\n{rc.BODY_FIELD_START}\n{self.RNG}\n"
                f"# 付録\n`3333333..4444444`\n{rc.BODY_FIELD_END}\n")
        self.assertEqual(rc.body_ranges(body), [])
        self.assertEqual(rc.body_section("# 自己レビュー\n" + self.RNG), "")

    def test_lower_headings_and_quotes_do_not_close_the_section(self):
        body = _self_review(f"### 内訳\n{self.RNG}\n> ## 結果")
        self.assertEqual(rc.body_ranges(body), [("1111111", "2222222")])

    def test_an_unclosed_fence_reads_no_range(self):
        cases = {
            "閉じが無い": _self_review(f"{self.RNG}\n```\n"),
            "閉じが短い": _self_review(f"{self.RNG}\n````\n```"),
            "閉じの字が違う": _self_review(f"{self.RNG}\n```\n~~~"),
            "閉じの後ろに字": _self_review(f"{self.RNG}\n```\n``` x"),
            "ほかの節で閉じない": "## 結果\n```\n" + _self_review(self.RNG),
        }
        for name, body in cases.items():
            with self.subTest(name):
                self.assertEqual(rc.body_section(body), "")
                self.assertEqual(rc.body_ranges(body), [])


class _Repo:
    """3 commit の履歴を持つ一時の repository。"""

    def __init__(self, directory):
        self.root = directory
        self._git("init", "-q", "-b", "main")
        # 開発者の global・system の `core.hooksPath` の hook を fixture の commit で動かさない。
        # repository の config に空の dir を指せば、ほかの worktree（`git worktree add`）の commit にも効く。
        hooks = Path(directory, ".git", "no-hooks")
        hooks.mkdir()
        self._git("config", "core.hooksPath", str(hooks))
        self.shas = []
        for index in range(3):
            Path(directory, "f.txt").write_text(str(index), encoding="utf-8")
            self._git("add", "f.txt")
            self._git("commit", "-q", "-m", f"c{index}")
            self.shas.append(self._git("rev-parse", "HEAD").strip())

    def _git(self, *arguments):
        result = subprocess.run(
            ["git", "-C", self.root, *GIT_IDENTITY, *arguments],
            capture_output=True, text=True, encoding="utf-8", check=True,
        )
        return result.stdout

    @property
    def log(self):
        return Path(self.root, ".git", rc.LOG_NAME)


# セッションの起動の仕方を表す env。test を走らせるセッションの値を hook に渡さない。
# ターミナルのセッションで走らせると、渡した値で記録の hook が止めてしまう。
SESSION_ENV = ("CLAUDE_CODE_ENTRYPOINT", "CLAUDE_CODE_DISABLE_BACKGROUND_TASKS")


def _hook(payload, cwd, raw=None, session_env=None):
    """記録の hook を、Claude Code と同じく UTF-8 の byte で入力して走らせる。

    既定の文字コードを cp932 にする（Windows の既定）。前に `PYTHONIOENCODING=utf-8` で走らせて
    いたため、hook が cp932 で読んで ASCII でない本文を落とすことを隠していた（2026-11-28）。
    `session_env` は、hook に見せる `SESSION_ENV` の値である（既定は、どれも無し）。
    """
    data = raw if raw is not None else json.dumps(payload, ensure_ascii=False).encode("utf-8")
    env = {key: value for key, value in os.environ.items() if key not in SESSION_ENV}
    env.update(session_env or {}, PYTHONIOENCODING="cp932", PYTHONUTF8="0")
    result = subprocess.run(
        [sys.executable, RECORD_HOOK], input=data, capture_output=True, cwd=cwd, timeout=60,
        env=env,
    )
    text = result.stdout.decode("utf-8").strip()
    _hook.stderr = result.stderr
    return result.returncode, (json.loads(text) if text else None)


class ReviewRecordHookTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.repo = _Repo(self._tmp.name)

    def tearDown(self):
        self._tmp.cleanup()

    def _skill(self, event, args, agent=True, tool_use_id="t1", response=None, session_env=None,
               skill="code-review", session="s1", cwd=None):
        payload = {"hook_event_name": event, "tool_name": "Skill", "cwd": cwd or self.repo.root,
                   "tool_use_id": tool_use_id, "session_id": session,
                   "tool_input": {"skill": skill, "args": args}}
        if agent:
            payload["agent_id"] = "agent-1"
        if response is not None:
            payload["tool_response"] = response
        return _hook(payload, self.repo.root, session_env=session_env)

    # 2026-11-29 に、ターミナルの対話のセッションで fork の中の Skill が返した結果の全文。
    LAUNCHED = ('Skill "code-review" launched (forked execution, running in the background).\n\n'
                "Running in the background as @code-review")

    def test_background_session_is_denied_before_the_review(self):
        """ターミナル（`cli`）で background を止めていないセッションでは、前の hook で止める。

        止めないと、Skill の結果が起動の知らせ（`LAUNCHED`）になり、記録に数えられないまま
        merge の前の検査で初めて気付く。範囲が正しくても止め、何も記録しない。
        """
        first = self.repo.shas[0]
        for value in (None, "0", "true"):
            session_env = {"CLAUDE_CODE_ENTRYPOINT": "cli"}
            if value is not None:
                session_env["CLAUDE_CODE_DISABLE_BACKGROUND_TASKS"] = value
            with self.subTest(value=value):
                code, output = self._skill("PreToolUse", f"{first}..HEAD", session_env=session_env)
                self.assertEqual(code, 0)
                self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
                reason = output["hookSpecificOutput"]["permissionDecisionReason"]
                self.assertIn("CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1", reason)
                self.assertIn("#828", reason)
        self.assertFalse(self.repo.log.exists())
        # 止めなかった場合に何が起きるか：起動の知らせは報告の形でないので数えない。
        self.assertFalse(rc.is_findings_report(self.LAUNCHED))

    def test_sessions_that_wait_are_recorded(self):
        """background を止めた `cli`、desktop、entrypoint の無い環境（CI など）は止めずに記録する。"""
        first, _, last = self.repo.shas
        for index, session_env in enumerate((
            {"CLAUDE_CODE_ENTRYPOINT": "cli", "CLAUDE_CODE_DISABLE_BACKGROUND_TASKS": "1"},
            {"CLAUDE_CODE_ENTRYPOINT": "claude-desktop"},
            {},
        )):
            key = f"w{index}"
            with self.subTest(session_env=session_env):
                code, output = self._skill("PreToolUse", f"{first}..HEAD", tool_use_id=key,
                                           session_env=session_env)
                self.assertEqual((code, output), (0, None))
                self._skill("PostToolUse", "x", tool_use_id=key, session_env=session_env,
                            response={"success": True, "status": "forked", "result": REPORT})
        self.assertEqual(rc.completed_ranges(rc.read_log(self.repo.log)), [(first, last)] * 3)

    def test_background_session_denies_any_range_before_git(self):
        """記録と同じ規則で範囲を取れる実行は、commit に直せない範囲でも、git を呼ぶ前に止める。

        commit に直せるかは git が要るので見ない。git の repository の外（log の場所が無い）でも
        止める。git を呼ばずに見るためである。
        """
        session_env = {"CLAUDE_CODE_ENTRYPOINT": "cli"}
        for args in ("nope..HEAD", "HEAD..HEAD~2", "HEAD..HEAD", "high origin/develop..HEAD"):
            with self.subTest(args=args):
                code, output = self._skill("PreToolUse", args, session_env=session_env)
                self.assertEqual(code, 0)
                self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
        with tempfile.TemporaryDirectory() as outside:
            payload = {"hook_event_name": "PreToolUse", "tool_name": "Skill", "cwd": outside,
                       "tool_use_id": "o", "agent_id": "a",
                       "tool_input": {"skill": "code-review", "args": "a..b"}}
            _, output = _hook(payload, outside, session_env=session_env)
            self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")
        self.assertFalse(self.repo.log.exists())

    @unittest.skipIf(os.name == "nt", "偽の git を `#!/bin/sh` の script で置くため、POSIX でだけ走らせる")
    def test_background_session_denies_without_calling_git(self):
        """範囲の字句があれば、git を一度も呼ばずに止める。

        前に判定を git の呼び出し（log の場所、SHA への直し、祖先の確かめ）の後へ置いたとき、
        git が遅いと hook が時間切れになり、止め損ねる形になった。PATH に、呼ばれたら印を
        残して失敗する git だけを置いて走らせ、deny が出て、印が残らないことを見る。
        """
        with tempfile.TemporaryDirectory() as shim:
            marker = Path(shim, "git-was-called")
            git = Path(shim, "git")
            # 印は shell の組み込み（`:` と `>`）で作る。PATH をこの dir だけにするので、`touch`
            # のような外の command は見つからず、印が決して作られない（それでは test が常に通る）。
            git.write_text(f"#!/bin/sh\n: > '{marker}'\nexit 1\n", encoding="utf-8")
            git.chmod(0o755)
            # 陽性の対照：`cli` でない session では git を呼ぶので、印が残る。残らなければ、
            # 偽の git が呼ばれても印ができない形であり、下の「印が残らない」は何も示さない。
            control = {"hook_event_name": "PreToolUse", "tool_name": "Skill", "cwd": self.repo.root,
                       "tool_use_id": "c", "agent_id": "a",
                       "tool_input": {"skill": "code-review", "args": f"{self.repo.shas[0]}..HEAD"}}
            _hook(control, self.repo.root, session_env={"PATH": shim})
            self.assertTrue(marker.exists(), "偽の git が呼ばれても印が残らない")
            marker.unlink()
            payload = {"hook_event_name": "PreToolUse", "tool_name": "Skill", "cwd": self.repo.root,
                       "tool_use_id": "g", "agent_id": "a",
                       "tool_input": {"skill": "code-review", "args": f"{self.repo.shas[0]}..HEAD"}}
            _, output = _hook(payload, self.repo.root,
                              session_env={"CLAUDE_CODE_ENTRYPOINT": "cli", "PATH": shim})
            self.assertFalse(marker.exists(), "deny の前に git を呼んだ")
            self.assertIsNotNone(output, "deny が出なかった")
            self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")

    def test_background_session_does_not_stop_runs_without_a_range(self):
        """記録の規則で範囲を取れない実行は、`cli` でも止めない。もともと記録に数えない。

        PR 番号での実行、範囲の無い引数、`...`（3点）、先頭が `..` の path。PR へ指摘を投稿する
        だけの実行は、background でも結果を返せる。
        """
        session_env = {"CLAUDE_CODE_ENTRYPOINT": "cli"}
        for args in ("high --max-findings all --comment 834", "high --max-findings all",
                     "high HEAD~2...HEAD", "high ../deskcat-other/scripts/foo.py"):
            with self.subTest(args=args):
                code, output = self._skill("PreToolUse", args, session_env=session_env)
                self.assertIsNone(output, f"止めてしまった: {output}")
                self.assertEqual(code, record.hook_input.NOTICE)
                self.assertIn("記録しない", _hook.stderr.decode("utf-8"))
        self.assertFalse(self.repo.log.exists())

    def test_background_session_does_not_stop_other_calls(self):
        """止めるのは subagent の中の `code-review` の前の hook だけである。

        main の文脈の実行、ほかの skill、後の hook は、`cli` でも止めない（記録の規則は今までどおり）。
        """
        session_env = {"CLAUDE_CODE_ENTRYPOINT": "cli"}
        first = self.repo.shas[0]
        for name, call in (
            ("main の文脈", lambda: self._skill("PreToolUse", f"{first}..HEAD", agent=False,
                                               session_env=session_env)),
            ("ほかの skill", lambda: self._skill("PreToolUse", f"{first}..HEAD", skill="simplify",
                                                session_env=session_env)),
            ("後の hook", lambda: self._skill("PostToolUse", "x", session_env=session_env,
                                             response={"success": True, "result": self.LAUNCHED})),
        ):
            with self.subTest(call=name):
                self.assertEqual(call(), (0, None))

    def test_fork_run_is_recorded_with_full_shas(self):
        first, _, last = self.repo.shas
        self._skill("PreToolUse", f"high {first[:7]}..HEAD --max-findings all")
        self._skill("PostToolUse", "x", response={"success": True, "status": "forked",
                                                  "result": REPORT})
        records = rc.read_log(self.repo.log)
        self.assertEqual(rc.completed_ranges(records), [(first, last)])

    def test_record_after_a_cut_fragment_still_counts(self):
        # 前の書き込みが途中で切れて、改行の無い断片が残っていても、次の記録は壊れない。
        first, _, last = self.repo.shas
        self.repo.log.parent.mkdir(parents=True, exist_ok=True)
        self.repo.log.write_bytes(b'{"event": "started", "tool_use_id": "cut"')
        self._skill("PreToolUse", f"{first[:7]}..HEAD")
        self._skill("PostToolUse", "x", response={"success": True, "result": REPORT})
        self.assertEqual(rc.completed_ranges(rc.read_log(self.repo.log)), [(first, last)])

    def test_log_cut_inside_a_multibyte_character_is_still_read(self):
        first, _, last = self.repo.shas
        self.repo.log.parent.mkdir(parents=True, exist_ok=True)
        self.repo.log.write_bytes('{"args": "指摘'.encode("utf-8")[:-1])
        self._skill("PreToolUse", f"{first[:7]}..HEAD")
        self._skill("PostToolUse", "x", response={"success": True, "result": REPORT})
        self.assertEqual(rc.completed_ranges(rc.read_log(self.repo.log)), [(first, last)])

    def test_report_with_non_ascii_text_is_recorded(self):
        # 2026-11-28 に完了の記録を落とした形：cp932 で読めない文字を含む報告の本文。
        first, _, last = self.repo.shas
        self._skill("PreToolUse", f"{first[:7]}..HEAD")
        self._skill("PostToolUse", "x", response={
            "success": True,
            "result": '```json\n[{"summary": "指摘は0件 ✓   — \U0001f600 ①"}]\n```'})
        self.assertEqual(rc.completed_ranges(rc.read_log(self.repo.log)), [(first, last)])

    def test_unreadable_input_is_reported_with_notice(self):
        code, output = _hook(None, self.repo.root, raw=b"\xff\xfe not json")
        self.assertEqual(code, record.hook_input.NOTICE)
        self.assertIsNone(output)
        # 既定の文字コードが cp932 でも、stderr は UTF-8 で書く。
        self.assertIn("記録しなかった", _hook.stderr.decode("utf-8"))
        self.assertFalse(self.repo.log.exists())

    def test_run_without_a_report_is_not_counted(self):
        first = self.repo.shas[0]
        for index, response in enumerate((
            {"success": True, "status": "forked"},
            {"success": True, "result": "  "},
            {"success": False, "result": REPORT},
            # 2026-11-28 に、利用の上限で止まった fork の結果。`success` は真で届いた。
            {"success": True, "status": "forked", "agentId": "a",
             "result": "You've hit your 5-hour limit · resets 6:50pm (Asia/Tokyo)"},
        )):
            key = f"t{index}"
            self._skill("PreToolUse", f"{first}..HEAD", tool_use_id=key)
            self._skill("PostToolUse", "x", tool_use_id=key, response=response)
        self.assertEqual(rc.completed_ranges(rc.read_log(self.repo.log)), [])

    def test_main_context_run_is_not_recorded(self):
        self._skill("PreToolUse", "high HEAD~2..HEAD", agent=False)
        self._skill("PostToolUse", "x", agent=False, response={"success": True})
        self.assertFalse(self.repo.log.exists())

    def test_bad_ranges_are_not_recorded_but_not_blocked(self):
        for args in ("high --max-findings all", "HEAD..HEAD~2", "nope..HEAD", "HEAD..HEAD",
                     "HEAD~2...HEAD", ["HEAD~2..HEAD"]):
            with self.subTest(args=args):
                code, output = self._skill("PreToolUse", args)
                # 止めない（deny を出さない）が、黙らない（NOTICE の exit と stderr の理由）。
                self.assertEqual(code, record.hook_input.NOTICE)
                self.assertIsNone(output)
                self.assertIn("記録しない", _hook.stderr.decode("utf-8"))
        self.assertFalse(self.repo.log.exists())

    def test_other_skills_are_ignored(self):
        payload = {"hook_event_name": "PreToolUse", "tool_name": "Skill",
                   "cwd": self.repo.root, "tool_use_id": "t", "agent_id": "a",
                   "tool_input": {"skill": "simplify", "args": "HEAD~1..HEAD"}}
        _hook(payload, self.repo.root)
        self.assertFalse(self.repo.log.exists())

    def _tool(self, tool, tool_input, agent="agent-2", session="s1"):
        payload = {"hook_event_name": "PreToolUse", "tool_name": tool, "cwd": self.repo.root,
                   "tool_use_id": "w", "session_id": session, "tool_input": tool_input}
        if agent:
            payload["agent_id"] = agent
        return _hook(payload, self.repo.root)

    def _denied(self, result):
        code, output = result
        return code == 0 and output is not None \
            and output["hookSpecificOutput"]["permissionDecision"] == "deny"

    def assertAllowed(self, result):
        """止めない結果は、exit 0 で出力が無いこと（`_denied` が False なだけでは exit 1・2 も通る）。"""
        self.assertEqual(result, (0, None))

    def _link(self, outside):
        """作業ツリーの外に置いた、作業ツリーの中の file への symlink。"""
        link = Path(outside, "looks-outside.txt")
        link.symlink_to(Path(self.repo.root, "f.txt"))
        return link

    @unittest.skipIf(os.name == "nt", "symlink を作るため、POSIX でだけ走らせる（Windows は developer mode が要る）")
    def test_review_window_stops_subagent_writes_to_the_repository(self):
        """レビューの skill の間、同じ session の subagent は作業ツリーへ Write 系で書けない。

        作業ツリーの外（scratchpad、/tmp）への書き込み、Bash（前後の比べで知らせる）、main の文脈、
        ほかの session は止めない。
        """
        first = self.repo.shas[0]
        self._skill("PreToolUse", f"{first}..HEAD", tool_use_id="r1")
        inside = str(Path(self.repo.root, "f.txt"))
        with tempfile.TemporaryDirectory() as outside:
            for name, result, denied in (
                ("作業ツリーへの Write", self._tool("Write", {"file_path": inside, "content": "x"}), True),
                ("相対 path の Edit", self._tool("Edit", {"file_path": "f.txt"}), True),
                ("cwd からの .. を含む相対 path", self._tool("Write", {"file_path": "x/../f.txt"}), True),
                ("外に見える symlink を通した Write", self._tool("Write", {"file_path": str(self._link(outside))}), True),
                (".git の中への Write", self._tool("Write", {"file_path": str(Path(self.repo.root, ".git", "x"))}), True),
                ("作業ツリーの外への Write", self._tool("Write", {"file_path": str(Path(outside, "a.json"))}), False),
                ("Bash の git（前後の比べで知らせる）", self._tool("Bash", {"command": f"git worktree add {outside}/w"}), False),
                ("作業ツリーの外の repository の git", self._tool("Bash", {"command": f"cd {outside} && git init -q g"}), False),
                ("main の文脈", self._tool("Write", {"file_path": inside}, agent=None), False),
                ("ほかの session", self._tool("Write", {"file_path": inside}, session="s2"), False),
            ):
                with self.subTest(call=name):
                    if denied:
                        self.assertTrue(self._denied(result), result)
                    else:
                        self.assertAllowed(result)
        # 後の hook で窓が閉じれば、止めない。
        self._skill("PostToolUse", "x", tool_use_id="r1", response={"success": True, "result": REPORT})
        self.assertAllowed(self._tool("Write", {"file_path": inside}))

    def test_review_reports_changes_made_during_the_review(self):
        """後の hook は写しを比べ、レビューの間に worktree が変わっていれば exit 2 で知らせる。

        変わらなければ何も出さない。変わったもの（追跡の外の file）を名前で示し、別の session の
        作業のせいのこともあると書く。
        """
        first = self.repo.shas[0]
        self._skill("PreToolUse", f"{first}..HEAD", tool_use_id="q1")
        self.assertEqual(
            self._skill("PostToolUse", "x", tool_use_id="q1", response={"success": True, "result": REPORT}),
            (0, None))
        self._skill("PreToolUse", f"{first}..HEAD", tool_use_id="q2")
        Path(self.repo.root, "left-by-review.txt").write_text("x", encoding="utf-8")
        code, output = self._skill("PostToolUse", "x", tool_use_id="q2",
                                   response={"success": True, "result": REPORT})
        self.assertEqual((code, output), (2, None))
        notice = _hook.stderr.decode("utf-8")
        self.assertIn("left-by-review.txt", notice)
        self.assertIn("別の session", notice)
        # 印は後の hook で消える（知らせは1回だけ）。
        self.assertEqual(list(Path(self.repo.root, ".git", record.REVIEW_WINDOW_DIR).glob("*.json")), [])

    def test_review_reports_further_changes_to_an_already_changed_file(self):
        """前から変更のあった file をさらに書き換えても、status の行は変わらないが、中身の比べで知らせる。"""
        Path(self.repo.root, "f.txt").write_text("before the review", encoding="utf-8")
        self._skill("PreToolUse", f"{self.repo.shas[0]}..HEAD", tool_use_id="m1")
        Path(self.repo.root, "f.txt").write_text("changed during the review", encoding="utf-8")
        code, _ = self._skill("PostToolUse", "x", tool_use_id="m1", response={"success": True, "result": REPORT})
        self.assertEqual(code, 2)
        self.assertIn("追跡している file の中身が変わった", _hook.stderr.decode("utf-8"))

    def test_commit_in_another_worktree_is_not_reported(self):
        """ほかの worktree の commit で、そちらの HEAD が変わっても知らせない（worktree は path だけを比べる）。"""
        with tempfile.TemporaryDirectory() as parent:
            other = str(Path(parent, "other"))
            self.repo._git("worktree", "add", "-q", "-b", "other", other)
            self._skill("PreToolUse", f"{self.repo.shas[0]}..HEAD", tool_use_id="o1")
            subprocess.run(["git", "-C", other, *GIT_IDENTITY, "commit", "-q", "--allow-empty", "-m", "o"],
                           check=True, capture_output=True)
            result = self._skill("PostToolUse", "x", tool_use_id="o1",
                                 response={"success": True, "result": REPORT})
            self.repo._git("worktree", "remove", "--force", other)
        self.assertEqual(result, (0, None))

    def test_fix_run_does_not_open_the_window(self):
        """`--fix` は直しを作業ツリーに書く実行なので、窓を開かない（止めも知らせもしない）。"""
        self._skill("PreToolUse", f"--fix {self.repo.shas[0]}..HEAD", tool_use_id="x1")
        self.assertAllowed(self._tool("Write", {"file_path": str(Path(self.repo.root, "f.txt"))}))
        self.assertFalse(Path(self.repo.root, ".git", record.REVIEW_WINDOW_DIR, "x1.json").exists())

    def test_snapshot_timeout_is_reported(self):
        """写しが時間切れになったら、止めも知らせもしないが、時間切れと stderr に出す。"""
        with mock.patch.object(record, "_snapshot",
                               side_effect=subprocess.TimeoutExpired(["git", "status"], 5)):
            payload = {"hook_event_name": "PreToolUse", "tool_name": "Skill", "cwd": self.repo.root,
                       "tool_use_id": "t9", "session_id": "s1", "agent_id": "a",
                       "tool_input": {"skill": "code-review", "args": "high --max-findings all"}}
            raw = io.BytesIO()
            err = io.TextIOWrapper(raw, encoding="utf-8")
            with mock.patch.object(record.hook_input, "read_payload", return_value=payload), \
                    contextlib.redirect_stderr(err):
                code = record.main()
                err.flush()
        self.assertEqual(code, record.hook_input.NOTICE)
        self.assertIn("時間切れ", raw.getvalue().decode("utf-8"))

    def _post_in_process(self, tool_use_id, **patches):
        """後の hook を、この process の中で走らせる（`record` の関数を差し替えるため）。exit と stderr を返す。"""
        payload = {"hook_event_name": "PostToolUse", "tool_name": "Skill", "cwd": self.repo.root,
                   "tool_use_id": tool_use_id, "session_id": "s1", "agent_id": "agent-1",
                   "tool_input": {"skill": "code-review", "args": f"{self.repo.shas[0]}..HEAD"},
                   "tool_response": {"success": True, "result": REPORT}}
        raw = io.BytesIO()
        err = io.TextIOWrapper(raw, encoding="utf-8")
        with contextlib.ExitStack() as stack:
            for name, error in patches.items():
                stack.enter_context(mock.patch.object(record, name, side_effect=error))
            stack.enter_context(mock.patch.object(record.hook_input, "read_payload", return_value=payload))
            stack.enter_context(contextlib.redirect_stderr(err))
            code = record.main()
            err.flush()
        return code, raw.getvalue().decode("utf-8")

    def test_timeout_hint_says_whether_the_marker_is_left(self):
        """後の hook の時間切れの知らせは、印が残るかを、実際に印が残るかに合わせて書く。

        印を消した後の2つ目の写しで切れたら、印は残らない。印を消す前（git の共通の dir）で切れたら、残る。
        """
        marker_dir = Path(self.repo.root, ".git", record.REVIEW_WINDOW_DIR)
        timeout = subprocess.TimeoutExpired(["git", "status"], 5)
        for name, patch, left in (("2つ目の写し", "_snapshot", False), ("git の共通の dir", "_common_dir", True)):
            with self.subTest(at=name):
                tool_use_id = f"h-{patch}"
                self.assertEqual(self._skill("PreToolUse", f"{self.repo.shas[0]}..HEAD", tool_use_id=tool_use_id),
                                 (0, None), _hook.stderr)
                code, stderr = self._post_in_process(tool_use_id, **{patch: timeout})
                self.assertEqual(code, record.hook_input.NOTICE)
                self.assertIn("時間切れ", stderr)
                self.assertEqual(Path(marker_dir, f"{tool_use_id}.json").exists(), left)
                self.assertEqual("それが残り" in stderr, left, stderr)

    def test_timeout_hint_hedges_when_no_marker_was_placed(self):
        """前の hook が印を置かない `--fix` の実行でも、後の hook の時間切れの知らせは「置いていれば」と書く。"""
        self.assertEqual(self._skill("PreToolUse", f"--fix {self.repo.shas[0]}..HEAD", tool_use_id="h-fix"),
                         (0, None), _hook.stderr)
        self.assertFalse(Path(self.repo.root, ".git", record.REVIEW_WINDOW_DIR, "h-fix.json").exists())
        code, stderr = self._post_in_process(
            "h-fix", _common_dir=subprocess.TimeoutExpired(["git", "rev-parse"], 5))
        self.assertEqual(code, record.hook_input.NOTICE)
        self.assertIn("前の hook が印を置いていれば", stderr)

    def test_change_of_only_the_index_is_reported(self):
        """`MM` の file の staged の版だけを変えても、次の commit に入る中身の変化として知らせる。

        status の行（`MM` のまま）と `git diff HEAD`（HEAD と作業ツリー）は変わらない。
        """
        path = Path(self.repo.root, "f.txt")
        path.write_text("index-1", encoding="utf-8")
        self.repo._git("add", "f.txt")
        path.write_text("worktree", encoding="utf-8")
        self._skill("PreToolUse", f"{self.repo.shas[0]}..HEAD", tool_use_id="i1")
        blob = subprocess.run(["git", "-C", self.repo.root, "hash-object", "-w", "--stdin"], input="index-2",
                              capture_output=True, text=True, check=True).stdout.strip()
        self.repo._git("update-index", "--cacheinfo", f"100644,{blob},f.txt")
        code, _ = self._skill("PostToolUse", "x", tool_use_id="i1", response={"success": True, "result": REPORT})
        self.assertEqual(code, 2)
        notice = _hook.stderr.decode("utf-8")
        self.assertIn("index", notice)
        self.assertNotIn("status：", notice)
        self.assertNotIn("追跡している file の中身が変わった", notice)

    def test_change_of_only_the_index_is_reported_from_a_subdirectory(self):
        """cwd が subdir でも、root の `MM` の file の staged の版だけの変化を知らせる。

        `git ls-files` は cwd の下の file だけを出すので、木の全体を出す形にしないと見落とす。
        """
        sub = Path(self.repo.root, "sub")
        sub.mkdir()
        path = Path(self.repo.root, "f.txt")
        path.write_text("index-1", encoding="utf-8")
        self.repo._git("add", "f.txt")
        path.write_text("worktree", encoding="utf-8")
        self._skill("PreToolUse", f"{self.repo.shas[0]}..HEAD", tool_use_id="i2", cwd=str(sub))
        blob = subprocess.run(["git", "-C", self.repo.root, "hash-object", "-w", "--stdin"], input="index-2",
                              capture_output=True, text=True, check=True).stdout.strip()
        self.repo._git("update-index", "--cacheinfo", f"100644,{blob},f.txt")
        code, _ = self._skill("PostToolUse", "x", tool_use_id="i2", response={"success": True, "result": REPORT},
                              cwd=str(sub))
        self.assertEqual(code, 2)
        self.assertIn("index", _hook.stderr.decode("utf-8"))

    def test_change_of_a_root_file_is_reported_from_a_subdirectory_with_relative_diff(self):
        """`diff.relative=true` と subdir の cwd でも、root の ` M` の file の書き換えを知らせる。

        `git diff HEAD` は、この設定で cwd の下だけを比べるので、木の根で走らせないと見落とす。
        """
        self.repo._git("config", "diff.relative", "true")
        sub = Path(self.repo.root, "sub")
        sub.mkdir()
        path = Path(self.repo.root, "f.txt")
        path.write_text("worktree-1", encoding="utf-8")
        self._skill("PreToolUse", f"{self.repo.shas[0]}..HEAD", tool_use_id="r1", cwd=str(sub))
        path.write_text("worktree-2", encoding="utf-8")
        code, _ = self._skill("PostToolUse", "x", tool_use_id="r1", response={"success": True, "result": REPORT},
                              cwd=str(sub))
        self.assertEqual(code, 2)
        notice = _hook.stderr.decode("utf-8")
        self.assertIn("追跡している file の中身が変わった", notice)
        self.assertNotIn("status：", notice)

    def test_review_reports_deleted_branches_and_stashes(self):
        """branch の削除と stash の drop は、status に出ないが、ref と stash の比べで知らせる。"""
        self.repo._git("branch", "kept")
        Path(self.repo.root, "f.txt").write_text("stashed", encoding="utf-8")
        self.repo._git("stash", "-q")
        for name, change in (("branch -D", ("branch", "-D", "kept")), ("stash drop", ("stash", "drop", "-q"))):
            with self.subTest(change=name):
                self._skill("PreToolUse", f"{self.repo.shas[0]}..HEAD", tool_use_id=f"d-{change[0]}")
                self.repo._git(*change)
                code, _ = self._skill("PostToolUse", "x", tool_use_id=f"d-{change[0]}",
                                      response={"success": True, "result": REPORT})
                self.assertEqual(code, 2)
                self.assertIn("branch、tag、stash、notes", _hook.stderr.decode("utf-8"))

    @unittest.skipIf(os.name == "nt", "symlink を作るため、POSIX でだけ走らせる（Windows は developer mode が要る）")
    def test_review_window_opens_beside_a_nested_repository_and_symlinks(self):
        """入れ子の repository、dir を指す symlink、壊れた symlink が追跡の外にあっても、窓を開き、比べられる。

        追跡の外の file は、できた・消えたを status の行で見つける（中身の書き換えは見つけない。限界）。
        """
        root = Path(self.repo.root)
        subprocess.run(["git", "init", "-q", str(root / "nested")], check=True)
        Path(root, "sub").mkdir()
        Path(root, "sub", "a.txt").write_text("a", encoding="utf-8")
        os.symlink("sub", root / "linkdir")
        os.symlink("nowhere", root / "broken")
        code, _ = self._skill("PreToolUse", f"{self.repo.shas[0]}..HEAD", tool_use_id="n1")
        self.assertEqual(code, 0, _hook.stderr.decode("utf-8"))
        self.assertTrue(self._denied(self._tool("Write", {"file_path": str(root / "f.txt")})))
        Path(root, "new.txt").write_text("x", encoding="utf-8")
        code, _ = self._skill("PostToolUse", "x", tool_use_id="n1", response={"success": True, "result": REPORT})
        self.assertEqual(code, 2)
        self.assertIn("new.txt", _hook.stderr.decode("utf-8"))

    def test_change_of_a_tracked_file_is_shown_beside_new_untracked_files(self):
        """前から ` M` の file の書き換えは、追跡の外の file ができても、知らせの中に別の行で出る。"""
        Path(self.repo.root, "f.txt").write_text("before", encoding="utf-8")
        self._skill("PreToolUse", f"{self.repo.shas[0]}..HEAD", tool_use_id="u1")
        Path(self.repo.root, "f.txt").write_text("during", encoding="utf-8")
        Path(self.repo.root, "left.txt").write_text("x", encoding="utf-8")
        code, _ = self._skill("PostToolUse", "x", tool_use_id="u1", response={"success": True, "result": REPORT})
        self.assertEqual(code, 2)
        notice = _hook.stderr.decode("utf-8")
        self.assertIn("left.txt", notice)
        self.assertIn("追跡している file の中身が変わった", notice)

    @unittest.skipIf(os.name == "nt", "外部の diff の道具を sh の script で作るため、POSIX でだけ走らせる")
    def test_external_diff_driver_does_not_run_for_the_snapshot(self):
        """写しの `git diff` は、利用者の外部の diff の道具を動かさない。

        先に、ふつうの `git diff` でその道具が動くことを確かめる（動かない道具では、何も確かめない）。
        hook が exit 0 で写しを取り終え、印を置いたことも確かめる（`git diff` の前に失敗しても通らない）。
        """
        with tempfile.TemporaryDirectory() as tool_dir:
            marker = Path(tool_dir, "ran")
            tool = Path(tool_dir, "ext-diff")
            tool.write_text(f"#!/bin/sh\n: > '{marker}'\n", encoding="utf-8")
            tool.chmod(0o755)
            self.repo._git("config", "diff.external", str(tool))
            Path(self.repo.root, "f.txt").write_text("changed", encoding="utf-8")
            self.repo._git("diff", "--ext-diff")
            self.assertTrue(marker.exists(), "fixture の外部の diff の道具が動かない")
            marker.unlink()
            result = self._skill("PreToolUse", f"{self.repo.shas[0]}..HEAD", tool_use_id="e1")
            self.assertEqual(result, (0, None), _hook.stderr)
            self.assertTrue(Path(self.repo.root, ".git", record.REVIEW_WINDOW_DIR, "e1.json").exists())
            self.assertFalse(marker.exists(), "写しが外部の diff の道具を動かした")

    def test_review_window_expires_and_is_swept(self):
        """後の hook が来ずに印が残っても、`REVIEW_WINDOW_SECONDS` を過ぎたら止めない（止めない側に倒れる）。

        新しい印を置くときに、切れた印と、読めずに古い印を消す。
        """
        window = Path(self.repo.root, ".git", record.REVIEW_WINDOW_DIR)
        window.mkdir()
        old = time.time() - record.REVIEW_WINDOW_SECONDS - 1
        Path(window, "old.json").write_text(json.dumps({"session": "s1", "at": old}), encoding="utf-8")
        broken = Path(window, "broken.json")
        broken.write_text('{"session"', encoding="utf-8")
        os.utime(broken, (old, old))
        leftover = Path(window, "r0.json.1.tmp")
        leftover.write_text("{", encoding="utf-8")
        os.utime(leftover, (old, old))
        self.assertAllowed(self._tool("Write", {"file_path": str(Path(self.repo.root, "f.txt"))}))
        self._skill("PreToolUse", f"{self.repo.shas[0]}..HEAD", tool_use_id="r2")
        self.assertEqual(sorted(m.name for m in window.glob("*.json")), ["r2.json"])
        self.assertFalse(leftover.exists())

    def test_review_windows_of_two_reviews_do_not_erase_each_other(self):
        """2つのレビューの印は別の file なので、片方の後の hook でもう片方の印が消えない。"""
        first = self.repo.shas[0]
        self._skill("PreToolUse", f"{first}..HEAD", tool_use_id="a1")
        self._skill("PreToolUse", f"{first}..HEAD", tool_use_id="b1", session="s2")
        self._skill("PostToolUse", "x", tool_use_id="b1", session="s2",
                    response={"success": True, "result": REPORT})
        self.assertTrue(self._denied(self._tool("Write", {"file_path": str(Path(self.repo.root, "f.txt"))})))
        self.assertEqual([m.name for m in Path(self.repo.root, ".git", record.REVIEW_WINDOW_DIR).glob("*.json")],
                         ["a1.json"])

    def test_broken_marker_is_reported_not_silent(self):
        """読めない印は飛ばすが、黙らない（stderr に出す）。"""
        window = Path(self.repo.root, ".git", record.REVIEW_WINDOW_DIR)
        window.mkdir()
        Path(window, "cut.json").write_text('{"session": "s1", "at"', encoding="utf-8")
        result = self._tool("Write", {"file_path": str(Path(self.repo.root, "f.txt"))})
        self.assertAllowed(result)
        self.assertIn("読めない", _hook.stderr.decode("utf-8"))

    @unittest.skipIf(os.name == "nt", "git の包みを `#!/bin/sh` の script で置くため、POSIX でだけ走らせる")
    def test_log_protection_runs_when_the_window_check_fails(self):
        """窓の検査が例外を出しても、log の保護は走る（窓の検査で log の保護を飛ばさない）。

        `git worktree list` だけが失敗する git の包みを PATH の先に置き、窓を開いた状態で log へ
        Write させる。log の保護が deny し、窓の検査の失敗は stderr に出る。
        """
        self._skill("PreToolUse", f"{self.repo.shas[0]}..HEAD", tool_use_id="r6")
        real = shutil.which("git")
        with tempfile.TemporaryDirectory() as shim:
            git = Path(shim, "git")
            git.write_text(f'#!/bin/sh\nfor a in "$@"; do [ "$a" = worktree ] && exit 1; done\nexec "{real}" "$@"\n',
                           encoding="utf-8")
            git.chmod(0o755)
            payload = {"hook_event_name": "PreToolUse", "tool_name": "Write", "cwd": self.repo.root,
                       "tool_use_id": "w", "session_id": "s1", "agent_id": "agent-2",
                       "tool_input": {"file_path": str(self.repo.log)}}
            result = _hook(payload, self.repo.root,
                           session_env={"PATH": f"{shim}{os.pathsep}{os.environ['PATH']}"})
        self.assertTrue(self._denied(result), result)
        # 窓の検査まで届く Write（log でない作業ツリーの file）では、窓の検査の失敗が try で受けられ、
        # 「確かめられなかった」と出る（例外で main の「記録できなかった」に落ちない）。
        with tempfile.TemporaryDirectory() as shim:
            git = Path(shim, "git")
            git.write_text(f'#!/bin/sh\nfor a in "$@"; do [ "$a" = worktree ] && exit 1; done\nexec "{real}" "$@"\n',
                           encoding="utf-8")
            git.chmod(0o755)
            payload["tool_input"] = {"file_path": str(Path(self.repo.root, "f.txt"))}
            code, output = _hook(payload, self.repo.root,
                                 session_env={"PATH": f"{shim}{os.pathsep}{os.environ['PATH']}"})
        self.assertEqual((code, output), (0, None))
        self.assertIn("確かめられなかった", _hook.stderr.decode("utf-8"))

    def test_denied_review_does_not_open_the_window(self):
        """記録の側が止めた実行（ターミナルの background）はレビューが走らないので、印を置かない。"""
        self._skill("PreToolUse", f"{self.repo.shas[0]}..HEAD", tool_use_id="r3",
                    session_env={"CLAUDE_CODE_ENTRYPOINT": "cli"})
        self.assertFalse(Path(self.repo.root, ".git", record.REVIEW_WINDOW_DIR).exists())
        self.assertAllowed(self._tool("Write", {"file_path": str(Path(self.repo.root, "f.txt"))}))

    def test_unrecorded_review_still_opens_the_window(self):
        """範囲の無い実行（PR 番号など）は記録しないが、レビューは走るので印を置く。"""
        code, _ = self._skill("PreToolUse", "high --max-findings all --comment 834", tool_use_id="r4")
        self.assertEqual(code, record.hook_input.NOTICE)
        self.assertTrue(self._denied(self._tool("Write", {"file_path": str(Path(self.repo.root, "f.txt"))})))

    def test_writes_to_the_log_are_denied(self):
        for tool, tool_input in (
            ("Write", {"file_path": str(self.repo.log), "content": "x"}),
            ("Edit", {"file_path": f".git/{rc.LOG_NAME}"}),
            ("Bash", {"command": f"echo x >> .git/{rc.LOG_NAME}"}),
            ("PowerShell", {"command": f"Add-Content .git/{rc.LOG_NAME} x"}),
            ("Bash", {"command": f"printf x | tee -a .git/{rc.LOG_NAME}"}),
            ("Bash", {"command": f"sed -i 1d .git/{rc.LOG_NAME}"}),
        ):
            with self.subTest(tool=tool):
                payload = {"hook_event_name": "PreToolUse", "tool_name": tool,
                           "cwd": self.repo.root, "tool_input": tool_input}
                _, output = _hook(payload, self.repo.root)
                self.assertEqual(output["hookSpecificOutput"]["permissionDecision"], "deny")

    def test_commands_that_only_name_the_hook_are_allowed(self):
        # hook の名前では止めない（止めるのは log の名前だけ）。
        hook = "scripts/hooks/" + "review_record" + ".py"
        for command in (f"git add scripts/review_coverage.py {hook}", f"git diff -- {hook}",
                        f"sed -n 1,20p {hook}", f"python3 -m py_compile {hook}"):
            with self.subTest(command=command):
                payload = {"hook_event_name": "PreToolUse", "tool_name": "Bash",
                           "cwd": self.repo.root, "tool_input": {"command": command}}
                self.assertEqual(_hook(payload, self.repo.root), (0, None))

    def test_other_writes_are_allowed(self):
        payload = {"hook_event_name": "PreToolUse", "tool_name": "Write",
                   "cwd": self.repo.root, "tool_input": {"file_path": "a.txt"}}
        self.assertEqual(_hook(payload, self.repo.root), (0, None))


class HookInputTests(unittest.TestCase):
    """`hooks/hook_input.py` と、merge の前の検査が失敗をどちらへ倒すか。"""

    def test_failures_to_read_the_stream_are_input_errors(self):
        class Broken:
            def read(self):
                raise OSError("stdin を読めない")

        for stream in (Broken(), object(), io.BytesIO(b"\xff"), io.BytesIO(b"{")):
            with self.subTest(stream=type(stream).__name__):
                with self.assertRaises(guard.hook_input.HookInputError):
                    guard.hook_input.read_payload(stream)

    def _main(self, command, error):
        payload = {"tool_name": "Bash", "tool_input": {"command": command}}
        with mock.patch.object(guard.hook_input, "read_payload", return_value=payload), \
                mock.patch.object(guard.hook_input, "report") as report, \
                mock.patch.object(guard, "_check_merge"), \
                mock.patch.object(guard, "_check_coderabbit_review"), \
                mock.patch.object(guard, "_check_review_coverage", side_effect=error):
            return guard.main(), report

    def test_unexpected_error_in_the_merge_checks_blocks(self):
        code, report = self._main("gh pr merge 7 --squash", RuntimeError("想定外"))
        self.assertEqual(code, guard.hook_input.BLOCK)
        self.assertIn("RuntimeError", report.call_args.args[0])

    def test_deny_in_the_merge_checks_is_not_turned_into_a_block(self):
        # `_deny` の `SystemExit(0)` は、予想しない例外として受けない。
        with self.assertRaises(SystemExit) as raised:
            self._main("gh pr merge 7 --squash", SystemExit(0))
        self.assertEqual(raised.exception.code, 0)


class ReviewCoverageMergeTests(unittest.TestCase):
    """`gh pr merge` の前に、記録が merge-base から head までつながるかを見る。"""

    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.repo = _Repo(self._tmp.name)
        self.base, self.mid, self.head = self.repo.shas

    def tearDown(self):
        self._tmp.cleanup()

    def _log(self, *ranges):
        with open(self.repo.log, "a", encoding="utf-8") as handle:
            for index, (a, b) in enumerate(ranges):
                key = f"t{index}"
                handle.write(json.dumps({"event": "started", "tool_use_id": key,
                                         "from": a, "to": b}) + "\n")
                handle.write(json.dumps({"event": "completed", "tool_use_id": key,
                                         "success": True, "report": True}) + "\n")

    def _merge(self, body_ranges=(), files=("README.md",), comments=(), refs=("develop", "x"),
               squashed=(), body=None, args=None):
        """`_check_review_coverage` を process の中で呼ぶ。`gh` は差し替える。

        `gh` の shim を使わないのは、Windows で shim を起動できないためである。
        git は一時の repository で本物を使う。
        """
        if body is None:
            body = _self_review("、".join(
                f"`{a[:7]}..{b[:7]}`" for a, b in body_ranges))

        def fake_gh(command, deadline=None):
            if command[:2] == ["pr", "view"]:
                return json.dumps({"number": 7, "url": "https://github.com/o/r/pull/7",
                                   "baseRefOid": self.base, "headRefOid": self.head,
                                   "baseRefName": refs[0], "headRefName": refs[1],
                                   "body": body})
            path = next(a for a in command if a.startswith("repos/"))
            if path.endswith("/pulls") and "/commits/" in path:
                sha = path.split("/commits/")[1].split("/")[0]
                pulls = [{"merge_commit_sha": sha, "merged_at": "t",
                          "base": {"ref": "develop"}}] if sha in squashed else []
                return json.dumps(pulls)
            if "/files" in path:
                return "\n".join(files)
            if "/comments" in path:
                # 文字列は所有者のコメント、組は (type, 本文, repository との関係) のコメントにする。
                items = [{"user": {"type": kind}, "body": body, "author_association": relation}
                         for kind, body, relation in (("User", c, "OWNER") if isinstance(c, str) else c
                                                      for c in comments)]
                return json.dumps([items])
            raise AssertionError(command)

        out, here = io.StringIO(), os.getcwd()
        os.chdir(self.repo.root)
        try:
            with mock.patch.object(guard, "_gh_json", fake_gh), \
                    contextlib.redirect_stdout(out):
                try:
                    guard._check_review_coverage(
                        ["7", "--match-head-commit", self.head] if args is None else args, None)
                except SystemExit:
                    pass
        finally:
            os.chdir(here)
        text = out.getvalue().strip()
        return json.loads(text) if text else None

    def assertDenied(self, output, text):
        self.assertIsNotNone(output, "通してしまった")
        self.assertIn(text, _reason(output))

    def test_no_record_is_denied(self):
        self.assertDenied(self._merge(), "つながっていない")

    def _connected(self):
        """記録と本文の範囲が head までつながった状態にする。pin の検査だけが残る。"""
        self._log((self.base, self.head))
        return [(self.base, self.head)]

    def test_merge_without_a_pinned_head_is_denied(self):
        # 確認の画面で待つ間に push された commit を merge させない。
        ranges = self._connected()
        self.assertDenied(self._merge(ranges, args=["7"]), "`--match-head-commit`")

    def test_short_or_repeated_pins_are_denied(self):
        ranges = self._connected()
        for args in (
            ["7", "--match-head-commit", self.head[:7]],
            ["7", "--match-head-commit", self.head + "0"],
            ["7", "--match-head-commit"],
            ["7", "--match-head-commit", self.head, "--match-head-commit", self.head],
            ["7", "--match-head-commit", self.head, f"--match-head-commit={self.mid}"],
            # `--subject` の値は件名であって、pin ではない。
            ["7", "--subject", "--match-head-commit", self.head],
        ):
            with self.subTest(args=args):
                self.assertDenied(self._merge(ranges, args=args), "`--match-head-commit`")

    def test_clustered_short_options_are_denied(self):
        # gh が `-st` を `--squash --subject` と読めば、後ろの pin が件名の値に食われる。
        # gh の読み方に頼らず、まとめた短い option は止める。
        ranges = self._connected()
        for args in (
            ["7", "--subject", "s", "-st", f"--match-head-commit={self.head}"],
            ["7", "-sd", "--match-head-commit", self.head],
            ["7", "-tSubject", "--match-head-commit", self.head],
            ["7", "-Ro/r", "--match-head-commit", self.head],
            # 値の語も見る。`-` で始まる件名も止まる（止めすぎの側）。
            ["7", "--subject", "-ab", "--match-head-commit", self.head],
        ):
            with self.subTest(args=args):
                self.assertDenied(self._merge(ranges, args=args), "まとめて書いた短い option")

    def test_single_short_options_are_allowed(self):
        ranges = self._connected()
        for args in (
            ["7", "-s", "-d", "-t", "s", "-F", "b", "--match-head-commit", self.head],
            ["7", "--subject=-ab", "--match-head-commit", self.head],
        ):
            with self.subTest(args=args):
                self.assertIsNone(self._merge(ranges, args=args))

    def test_pin_other_than_the_head_is_denied(self):
        ranges = self._connected()
        output = self._merge(ranges, args=["7", "--match-head-commit", self.mid])
        self.assertDenied(output, "違う")
        self.assertIn(self.mid[:7], _reason(output))

    def test_pinned_head_is_allowed_in_both_forms(self):
        ranges = self._connected()
        for args in (
            ["7", "--match-head-commit", self.head.upper()],
            ["7", f"--match-head-commit={self.head}"],
            ["7", "--subject", "s", "--match-head-commit", self.head],
        ):
            with self.subTest(args=args):
                self.assertIsNone(self._merge(ranges, args=args))

    def test_approval_of_another_sha_is_denied_even_with_the_pin(self):
        # 慎重に扱う path では、承認のコメントの SHA、pin、head の3つが合わなければ止める。
        ranges = self._connected()
        files = ("scripts/hooks/gh_metadata_guard.py",)
        self.assertDenied(self._merge(ranges, files=files, comments=[f"承認 {self.mid}"]),
                          "承認のコメントが無い")
        self.assertIsNone(self._merge(ranges, files=files, comments=[f"承認 {self.head}"]))

    def test_connected_records_and_body_are_allowed(self):
        ranges = [(self.base, self.mid), (self.mid, self.head)]
        self._log(*ranges)
        self.assertIsNone(self._merge(ranges))

    def test_gap_in_records_is_denied(self):
        self._log((self.base, self.mid))
        self.assertDenied(self._merge([(self.base, self.mid)]), self.mid[:7])

    def test_body_range_without_record_is_denied(self):
        self._log((self.base, self.head))
        self.assertDenied(self._merge([(self.base, self.mid), (self.mid, self.head)]),
                          "記録が無い")

    def test_body_must_reach_head_too(self):
        self._log((self.base, self.head))
        self.assertDenied(self._merge([]), "本文")

    def test_ranges_outside_the_field_are_not_read(self):
        # 欄の外に書いた範囲は、記録があってつながっていても数えない。
        self._log((self.base, self.head))
        whole = f"`{self.base[:7]}..{self.head[:7]}`"
        self.assertDenied(self._merge(body=_self_review("", after=f"指摘の対応：{whole}")),
                          "つながっていない")

    def test_broken_field_is_denied_with_the_ci_message(self):
        self._log((self.base, self.head))
        whole = f"`{self.base[:7]}..{self.head[:7]}`"
        self.assertDenied(self._merge(body=f"## 自己レビュー\n{whole}\n"),
                          rc.broken_field_message())

    def test_broken_field_is_denied_even_with_nothing_to_chain(self):
        # merge-base と head が同じ（つなぐものが無い）でも、欄が無ければ止める。
        self.head = self.base
        self.assertDenied(self._merge(body="## 自己レビュー\n"), rc.broken_field_message())
        self.assertIsNone(self._merge(body=_self_review("")))

    def test_unreadable_body_range_is_skipped_like_ci(self):
        # rebase の前の範囲（もう読めない commit）が本文に残っていても、CI と同じく飛ばす。
        self._log((self.base, self.head))
        gone = ("dead111" + "0" * 33, "beef222" + "0" * 33)
        with mock.patch.object(guard.hook_input, "report") as report:
            self.assertIsNone(self._merge([gone, (self.base, self.head)]))
        self.assertIn(rc.skipped_ranges_message(["dead111..beef222"]),
                      report.call_args.args[0])

    def test_promotion_checks_each_commit_and_the_approval_comment(self):
        promotion = ("main", "develop")
        squashed = (self.mid, self.head)
        self.assertIsNone(self._merge(refs=promotion, squashed=squashed))
        files = ["AGENTS.md"]
        self.assertDenied(self._merge(files=files, refs=promotion, squashed=squashed),
                          "承認のコメント")
        self.assertIsNone(self._merge(files=files, comments=[f"承認 {self.head}"],
                                      refs=promotion, squashed=squashed))

    def test_promotion_direct_commit_needs_a_record(self):
        promotion = ("main", "develop")
        # mid は PR を通らずに入った commit。記録が無ければ止め、`mid^..mid` を含む記録で通す。
        self.assertDenied(self._merge(refs=promotion, squashed=(self.head,)), self.mid[:7])
        self._log((self.base, self.mid))
        self.assertIsNone(self._merge(refs=promotion, squashed=(self.head,)))
        # base が main でも head が develop でなければ、昇格として扱わない。
        self.assertDenied(self._merge(refs=("main", "feature")), "つながっていない")

    def test_sensitive_path_needs_a_comment_with_the_head_sha(self):
        self._log((self.base, self.head))
        ranges = [(self.base, self.head)]
        files = ["scripts/hooks/review_record.py"]
        self.assertIsNone(self._merge(ranges, ["README.md"], []))
        # 本文の前後の空白を除いた全体が「承認」＋空白＋40桁の SHA なら数える。前後の空白・改行・
        # 全角の空白、画面で書いた `\r\n`、大文字の SHA を読む。字下げした1行だけの本文
        # （U+2028 で区切ったものを含む）も、意図どおり数える。
        head = self.head
        for comment in (f"承認 {head}", f"\r\n  承認 {head}\r\n", f"　承認　{head}　",
                        f"承認 {head.upper()}", f"     承認 {head}"):
            with self.subTest(comment=comment):
                self.assertIsNone(self._merge(ranges, files, [comment]))
        # 他の文があるもの、SHA が 40 桁でないもの、別の commit の SHA、所有者のアカウントでないものは数えない。
        for comment in (f"承認をお願いします {head}", f"確認した。\n承認 {head}",
                        f"```\n承認 {head}\n```", f"承認 {head[:7]}", f"承認 {self.mid}",
                        ("Bot", f"承認 {head}", "OWNER"),
                        *(("User", f"承認 {head}", relation) for relation in (
                            "NONE", "CONTRIBUTOR", "COLLABORATOR", "MEMBER", None))):
            with self.subTest(comment=comment):
                self.assertDenied(self._merge(ranges, files, [comment]), "承認のコメント")
        # 想定と違う形の応答は、落ちずに止める。
        self.assertDenied(self._merge(ranges, files, [("User", ["x"], "OWNER")]), "確認できなかった")

    # log に足す、鎖に入りえない範囲の本数。終わりは手元に無い commit（別の clone や rebase の前）。
    STALE_RANGES = 300

    def _stale(self):
        return [(f"{index:040x}", f"{index + 1:040x}") for index in range(self.STALE_RANGES)]

    def _git_calls(self, **merge):
        """`_merge` の間に git を呼んだ回数と、その出力。"""
        real = rc._git
        with mock.patch.object(rc, "_git", side_effect=real) as spy:
            output = self._merge(**merge)
        return spy.call_count, output

    def test_git_calls_do_not_grow_with_the_log(self):
        """log の範囲の本数が増えても、merge の前の検査で git を呼ぶ回数は変わらない。"""
        ranges = [(self.base, self.mid), (self.mid, self.head)]
        self._log(*ranges)
        small, output = self._git_calls(body_ranges=ranges)
        self.assertIsNone(output)
        # 鎖の外の範囲と、終わりが merge-base の範囲（到達点より先へ進めない）を足す。
        self._log(*self._stale(), (self.base, self.base))
        large, output = self._git_calls(body_ranges=ranges)
        self.assertIsNone(output)
        self.assertEqual(small, large)

    def test_logged_body_range_off_the_chain_is_not_reported_missing(self):
        """本文に残った rebase の前の範囲は、log に記録があれば「記録が無い」と言わない。"""
        self.repo._git("checkout", "-q", "-b", "old", self.base)
        Path(self.repo.root, "g.txt").write_text("old", encoding="utf-8")
        self.repo._git("add", "g.txt")
        self.repo._git("commit", "-q", "-m", "old")
        old = self.repo._git("rev-parse", "HEAD").strip()
        self.repo._git("checkout", "-q", "main")
        ranges = [(self.base, old), (self.base, self.head)]
        # log に無ければ、鎖の外の範囲でも「記録が無い」で止める。
        self._log((self.base, self.head))
        self.assertDenied(self._merge(ranges), "記録が無い")
        self._log((self.base, old))
        self.assertIsNone(self._merge(ranges))

    def test_promotion_record_ending_outside_the_range_is_not_counted(self):
        """昇格では、`mid^..mid` を含んでも、終わりが昇格の範囲の外の記録は数えない。"""
        promotion = ("main", "develop")
        self.repo._git("checkout", "-q", "-b", "side", self.mid)
        Path(self.repo.root, "g.txt").write_text("side", encoding="utf-8")
        self.repo._git("add", "g.txt")
        self.repo._git("commit", "-q", "-m", "side")
        side = self.repo._git("rev-parse", "HEAD").strip()
        self.repo._git("checkout", "-q", "main")
        self._log((self.base, side))
        output = self._merge(refs=promotion, squashed=(self.head,))
        self.assertDenied(output, self.mid[:7])
        self.assertIn("終わりが昇格の範囲の中", _reason(output))

    def test_promotion_git_calls_do_not_grow_with_the_log(self):
        promotion = ("main", "develop")
        self._log((self.base, self.mid))
        small, output = self._git_calls(refs=promotion, squashed=(self.head,))
        self.assertIsNone(output)
        # 鎖の外の範囲を、本物の記録より前に置く（後ろに置くと、照らし合わせが先に打ち切られる）。
        Path(self.repo.log).unlink()
        self._log(*self._stale(), (self.base, self.mid))
        large, output = self._git_calls(refs=promotion, squashed=(self.head,))
        self.assertIsNone(output)
        self.assertEqual(small, large)

    def test_promotion_git_calls_do_not_grow_with_repeated_records(self):
        """同じ範囲を何度もレビューして記録が重なっても、git を呼ぶ回数は変わらない。"""
        promotion = ("main", "develop")
        # mid は PR を通らずに入った commit。`mid..head` は mid の変更を含まないので覆わない。
        self._log((self.mid, self.head))
        small, output = self._git_calls(refs=promotion, squashed=(self.head,))
        self.assertIsNotNone(output)
        self._log(*[(self.mid, self.head)] * self.STALE_RANGES)
        large, output = self._git_calls(refs=promotion, squashed=(self.head,))
        self.assertIsNotNone(output)
        self.assertEqual(small, large)

    def test_promotion_record_ends_at_the_commit_or_at_the_head(self):
        """終わりが commit そのもの、head そのもの、commit が head と同じ、のどれでも覆う。"""
        promotion = ("main", "develop")
        cases = (
            # (PR を通らずに入った commit, 記録の範囲)
            (self.mid, (self.base, self.mid)),   # 終わりが commit そのもの（`<sha>^..<sha>`）
            (self.mid, (self.base, self.head)),  # 終わりが head そのもの
            (self.head, (self.mid, self.head)),  # commit が head と同じ
        )
        for direct, entry in cases:
            with self.subTest(direct=direct[:7], record=(entry[0][:7], entry[1][:7])):
                Path(self.repo.log).unlink(missing_ok=True)
                squashed = tuple(sha for sha in (self.mid, self.head) if sha != direct)
                self.assertDenied(self._merge(refs=promotion, squashed=squashed), direct[:7])
                self._log(entry)
                self.assertIsNone(self._merge(refs=promotion, squashed=squashed))

    def test_promotion_git_calls_do_not_grow_with_distinct_records(self):
        """終わりが範囲の中にある別々の記録が増えても、git を呼ぶ回数は変わらない。

        覆う記録は、並べたときに最後に来る。覆わない記録を先に照らしても、範囲ごとには git を呼ばない。
        """
        promotion = ("main", "develop")
        # head は PR を通らずに入った commit。`base..head` が `head^..head` を含む。
        self._log((self.base, self.head))
        small, output = self._git_calls(refs=promotion, squashed=(self.mid,))
        self.assertIsNone(output)
        # 始まりが別々（手元に無い commit）で、終わりが範囲の中（mid）の記録。並べると先に来る。
        Path(self.repo.log).unlink()
        self._log(*[(f"{index:040x}", self.mid) for index in range(self.STALE_RANGES)],
                  (self.base, self.head))
        large, output = self._git_calls(refs=promotion, squashed=(self.mid,))
        self.assertIsNone(output)
        self.assertEqual(small, large)

    def test_git_calls_run_under_the_check_deadline(self):
        """gh の照会の後に期限が尽きたら、git の呼び出しの前で止める。"""
        ranges = [(self.base, self.head)]
        self._log(*ranges)
        for refs in (("develop", "x"), ("main", "develop")):
            with self.subTest(refs=refs), \
                    mock.patch.object(guard, "CHECK_DEADLINE_SECONDS", 0):
                output = self._merge(ranges, refs=refs, squashed=(self.head,))
                self.assertDenied(output, "TimeoutExpired")
                # 文は検査ごとの期限を持つ検査の文である。文そのものは test_hooks の
                # `test_late_hint_is_fixed_text` が字のとおりに固定する。
                self.assertIn(
                    guard._late_hint(subprocess.TimeoutExpired(["git"], 1), check_deadline=True),
                    _reason(output))

    def test_other_failures_do_not_mention_the_deadline(self):
        self._log((self.base, self.head))
        output = self._merge([(self.base, self.head)], ["AGENTS.md"], [("User", ["x"], "OWNER")])
        self.assertDenied(output, "確認できなかった")
        self.assertNotIn("期限", _reason(output))


class WithinTests(unittest.TestCase):
    def test_only_ranges_ending_in_the_given_commits_are_kept(self):
        ranges = [("a", "b"), ("b", "c"), ("x", "y")]
        self.assertEqual(rc.within(ranges, ["b", "c"]), [("a", "b"), ("b", "c")])
        # 同じ範囲の記録が重なっても、1本として返す。
        self.assertEqual(rc.within(ranges * 3, ["c"]), [("b", "c")])
        self.assertEqual(rc.within(ranges, []), [])

    def test_expired_deadline_raises_without_running_git(self):
        with mock.patch.object(rc.subprocess, "run") as run:
            with self.assertRaises(subprocess.TimeoutExpired):
                rc.resolve("HEAD", deadline=0)
        run.assert_not_called()


class CiEntryPointTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.repo = _Repo(self._tmp.name)

    def tearDown(self):
        self._tmp.cleanup()

    def _run(self, body, same=False):
        base, _, head = self.repo.shas
        if same:
            head = base
        env = dict(os.environ, PR_BODY=body, PYTHONIOENCODING="utf-8")
        return subprocess.run(
            [sys.executable, str(SCRIPTS_ROOT / "review_coverage.py"), "--base", base,
             "--head", head, "--pr-body-env", "PR_BODY"],
            capture_output=True, text=True, encoding="utf-8", cwd=self.repo.root, env=env,
        )

    def test_connected_body_passes_and_gap_fails(self):
        base, mid, head = self.repo.shas
        ok = self._run(_self_review(f"`{base[:7]}..{mid[:7]}` `{mid[:7]}..{head[:7]}`"))
        self.assertEqual(ok.returncode, 0, ok.stderr)
        gap = self._run(_self_review(f"`{base[:7]}..{mid[:7]}`"))
        self.assertEqual(gap.returncode, 1)
        self.assertIn("つながっていない", gap.stderr)

    def test_unreadable_ranges_are_skipped_with_a_warning(self):
        # rebase の前の範囲（CI の clone では読めない commit）が本文に残っていても、今の範囲が
        # つながっていれば通す。読めない範囲だけでは通さない。
        base, mid, head = self.repo.shas
        gone = "`dead111..beef222`"
        ok = self._run(_self_review(f"{gone} `{base[:7]}..{head[:7]}`"))
        self.assertEqual(ok.returncode, 0, ok.stderr)
        self.assertIn("::warning::", ok.stderr)
        self.assertIn("dead111..beef222", ok.stderr)
        only_gone = self._run(_self_review(f"{gone}"))
        self.assertEqual(only_gone.returncode, 1)
        self.assertIn("つながっていない", only_gone.stderr)

    def test_ranges_outside_the_field_are_not_read(self):
        # 説明の文に書いた範囲は、つながっていても数えない。欄が無ければ、そう知らせて止める。
        base, _, head = self.repo.shas
        whole = f"`{base[:7]}..{head[:7]}`"
        outside = self._run(_self_review("", after=f"指摘の対応：{whole} を直した。"))
        self.assertEqual(outside.returncode, 1)
        self.assertIn("つながっていない", outside.stderr)
        no_field = self._run(f"## 自己レビュー\n{whole}\n")
        self.assertEqual(no_field.returncode, 1)
        self.assertIn("範囲の欄が無いか", no_field.stderr)

    def test_broken_field_fails_even_with_nothing_to_chain(self):
        # merge-base と head が同じでも、欄が無ければ止める。欄があれば、つなぐものが無いので通す。
        no_field = self._run("## 自己レビュー\n", same=True)
        self.assertEqual(no_field.returncode, 1)
        self.assertIn("範囲の欄が無いか", no_field.stderr)
        empty = self._run(_self_review(""), same=True)
        self.assertEqual(empty.returncode, 0, empty.stderr)


if __name__ == "__main__":
    unittest.main(verbosity=2)
