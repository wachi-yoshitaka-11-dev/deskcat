#!/usr/bin/env python3
"""`merge_cleanup.py`の回帰test。`gh`と`git`はmockする。networkへは出ない。"""

import io
import json
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))

import merge_cleanup as mc  # noqa: E402

SHA = "a" * 40
MERGE = "b" * 40
BODY = ("## 受け入れ条件\r\n\r\n- [ ] 1. 条件\r\n\r\n## 作業リスト\r\n\r\n- [x] 1. 済み\r\n- [ ] 1b. 進める\r\n"
        "- [ ] 1b-0. 別\r\n  - [ ] 3. 字下げ\r\n\r\n## 検証\r\n\r\n- [ ] 4. 節の外\r\n")


def fake_run(pr):
    def run(command):
        if command[:3] == ["gh", "pr", "view"]:
            return json.dumps(pr)
        if command[:3] == ["gh", "issue", "view"]:
            return json.dumps({"body": BODY})
        if command[:2] == ["git", "rev-parse"]:
            return "/top/.git\n"
        raise AssertionError(command)
    return run


def pr(state="MERGED", base="develop"):
    return {"number": 9, "state": state, "mergedAt": "2026-12-17T15:30:00Z",
            "mergeCommit": {"oid": MERGE}, "headRefOid": SHA, "title": "-x 'q'", "baseRefName": base}


class CheckItemTest(unittest.TestCase):
    def test_checks_exactly_the_item(self):
        self.assertEqual(mc.check_item(BODY, "1b"), BODY.replace("- [ ] 1b. ", "- [x] 1b. "))

    def test_indented_item(self):
        self.assertIn("  - [x] 3. ", mc.check_item(BODY, "3"))

    def test_crlf_line_with_only_the_id(self):
        self.assertEqual(mc.check_item("## 作業リスト\r- [ ] 4\r\n", "4"), "## 作業リスト\r- [x] 4\r\n")
        self.assertEqual(mc.check_item("## 作業リスト\n- [ ] 2.1 調べる\n", "2.1"), "## 作業リスト\n- [x] 2.1 調べる\n")
        with self.assertRaises(mc.CleanupError):
            mc.check_item("## 作業リスト\n- [x] 2. 済み\n- [ ] 2.1 調べる\n", "2")  # 2は2.1に当たらない
        for sub in ("2．1", "2.a", "2:1"):
            with self.subTest(sub=sub), self.assertRaises(mc.CleanupError):
                mc.check_item(f"## 作業リスト\n- [ ] {sub} 調べる\n", "2")

    def test_missing_or_duplicate_stops(self):
        with self.assertRaises(mc.CleanupError):
            mc.check_item(BODY, "1")  # 作業リストの側は既にチェック済み。受け入れ条件の1は選ばない
        with self.assertRaises(mc.CleanupError):
            mc.check_item(BODY.replace("  - [ ] 3.", "- [ ] 1b. 重複\r\n  - [ ] 3."), "1b")

    def test_only_inside_work_list_section(self):
        with self.assertRaises(mc.CleanupError):
            mc.check_item(BODY, "4")  # 検証の節の行は数えない
        with self.assertRaises(mc.CleanupError):
            mc.check_item("- [ ] 1. 節が無い\n", "1")
        body = "## 作業リスト\n### 詳細\n- [ ] 2. 下の階層\n# 上\n- [ ] 2. 外\n"
        self.assertEqual(mc.check_item(body, "2"), body.replace("[ ] 2. 下", "[x] 2. 下"))

    def test_code_fence_is_skipped(self):
        body = "## 作業リスト\n```bash\n# 見出しではない\n- [ ] 9. 見本\n```\n- [ ] 2. b\n"
        self.assertIn("- [x] 2. b", mc.check_item(body, "2"))
        with self.assertRaises(mc.CleanupError):
            mc.check_item(body, "9")
        inline = "## 作業リスト\n```sh` は見本\n- [ ] 3. c\n"  # 行の頭のinline codeはfenceでない
        tilde = "## 作業リスト\n~~~ a`b\n- [ ] 2. x\n~~~\n- [ ] 2. y\n"  # ~のfenceはinfo stringに`を含んでよい
        self.assertIn("- [x] 2. y", mc.check_item(tilde, "2"))
        self.assertIn("- [x] 3. c", mc.check_item(inline, "3"))

    def test_numbered_and_quoted_lines_like_issue_checklist(self):
        body = "## 作業リスト\n1. [ ] 5 番号付き\n> - [ ] 6. 引用\n"
        self.assertEqual(mc.check_item(body, "5"), body.replace("1. [ ] 5", "1. [x] 5"))
        self.assertEqual(mc.check_item(body, "6"), body.replace("> - [ ] 6", "> - [x] 6"))


class MainTest(unittest.TestCase):
    def call(self, data, *args):
        out, err = io.StringIO(), io.StringIO()
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(mc, "_run", fake_run(data)), \
                redirect_stdout(out), redirect_stderr(err):
            code = mc.main(["9", *args, "--out", tmp])
            files = {p.name: p.read_bytes().decode("utf-8") for p in Path(tmp).iterdir()}
        return code, out.getvalue(), err.getvalue(), files

    def test_open_prints_merge_commands_only(self):
        code, out, _, files = self.call(pr("OPEN", "main"), "5", "1b", "--rest", "残り無し")
        self.assertEqual(code, 1)
        self.assertEqual(files, {})
        self.assertIn(f"--match-head-commit {SHA}", out)
        self.assertEqual(out.count(f"9 --repo {mc.REPO} "), 2)
        self.assertFalse(any(c in line for line in out.splitlines() if line.startswith("gh pr merge") for c in "<>"))
        self.assertIn(f"'承認 {SHA}'", out)
        self.assertIn("--merge --subject='-x '\"'\"'q'\"'\"''", out)

    def test_closed_unmerged_stops(self):
        self.assertEqual(self.call(pr("CLOSED"), "5", "1b", "--rest", "残り無し")[0], 2)

    def test_merged_writes_files_and_prints(self):
        code, out, _, files = self.call(pr(), "5", "1b", "--rest", "作業リストの 1b-0、3")
        self.assertEqual(code, 0)
        self.assertEqual(files["issue-body-9.md"], BODY.replace("- [ ] 1b. ", "- [x] 1b. "))
        self.assertIn(MERGE, files["comment-9.md"])
        self.assertIn("2026-12-18", files["comment-9.md"])  # JST
        self.assertIn("まだ残っていること：作業リストの 1b-0、3\n", files["comment-9.md"])
        self.assertEqual(json.loads(files["plan-9.local.json"])["expected"], {"Target date": "@closed"})
        block = out.split("\n\n", 1)[1].strip().split("\n")
        self.assertEqual(len(block), 4)
        self.assertTrue(block[0].startswith("gh issue edit 5 --repo"))
        self.assertTrue(all(line.endswith(" &&") for line in block[:3]))
        self.assertIn("journal-9.local.json", block[1])
        self.assertTrue(block[2].startswith("gh issue comment 5 --repo"))
        self.assertIn("diff --quiet HEAD -- &&", block[3])
        self.assertTrue(block[3].endswith("|| { echo 'ff を止めた。上の出力と、上の checkout の branch と未 commit の変更を見る'; false; }; }"))
        self.assertNotIn("cd ", out)

    def test_relative_out_is_shown_absolute(self):
        out = io.StringIO()
        here = os.getcwd()
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(mc, "_run", fake_run(pr())), redirect_stdout(out):
            tmp = os.path.realpath(tmp)
            os.chdir(tmp)
            try:
                self.assertEqual(mc.main(["9", "5", "3", "--out", "rel", "--rest", "残り無し"]), 0)
            finally:
                os.chdir(here)
            self.assertTrue((Path(tmp) / "rel" / "comment-9.md").is_file())
            self.assertTrue((Path(tmp) / "rel" / "comment-9.md").read_text("utf-8").endswith("\n\n残り無し。\n"))
        self.assertIn(f"--body-file {Path(tmp) / 'rel' / 'issue-body-9.md'}", out.getvalue())

    def test_promotion_to_main_without_item_does_not_stop(self):
        code, out, err, files = self.call(pr(base="main"))
        self.assertEqual((code, err), (0, ""))
        self.assertEqual(set(files), {"plan-9.local.json"})
        block = out.split("\n\n", 1)[1].strip().split("\n")
        self.assertEqual(len(block), 1)
        self.assertTrue(block[0].startswith("python3 scripts/github_metadata.py apply"))
        self.assertNotIn("gh issue", out)
        self.assertNotIn("merge --ff-only", out)

    def test_issue_and_item_needed_unless_main(self):
        self.assertEqual(self.call(pr())[0], 2)
        self.assertEqual(self.call(pr(base="feat/x"))[0], 2)
        for argv in (["9", "5", "--out", "x"], ["9", "5", "1b", "--out", "x"], ["9", "5", "", "--out", "x", "--rest", "a"],
                     ["9", "5", "1b", "--out", "x", "--rest", " "], ["9", "--out", "x", "--rest", "a"]):
            with self.subTest(argv=argv), self.assertRaises(SystemExit), redirect_stderr(io.StringIO()):
                mc.main(argv)

    def test_empty_rest_is_rejected(self):
        for rest in (["--rest", ""], ["--rest="], ["--rest", "\u3000"]):
            with self.subTest(rest=rest), self.assertRaises(SystemExit) as caught, redirect_stderr(io.StringIO()):
                mc.main(["9", "5", "1b", "--out", "x", *rest])
            self.assertEqual(caught.exception.code, 2)

    def test_out_before_positionals(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(mc, "_run", fake_run(pr())), \
                redirect_stdout(io.StringIO()):
            self.assertEqual(mc.main(["9", "--out", tmp, "5", "1b", "--rest", "残り無し"]), 0)

    def test_missing_item_writes_nothing(self):
        code, _, err, files = self.call(pr(), "5", "7", "--rest", "残り無し")
        self.assertEqual((code, files), (2, {}))
        self.assertIn("0 行", err)


if __name__ == "__main__":
    unittest.main()
