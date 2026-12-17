#!/usr/bin/env python3
"""`merge_cleanup.py`の回帰test。`gh`と`git`はmockする。networkへは出ない。"""

import io
import json
import os
import subprocess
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
BODY = "## 作業リスト\r\n\r\n- [x] 1. 済み\r\n- [ ] 1b. 進める\r\n- [ ] 1b-0. 別\r\n  - [ ] 3. 字下げ\r\n"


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
        new = mc.check_item(BODY, "1b")
        self.assertEqual(new, BODY.replace("- [ ] 1b. ", "- [x] 1b. "))

    def test_indented_item(self):
        self.assertIn("  - [x] 3. ", mc.check_item(BODY, "3"))

    def test_crlf_line_with_only_the_id(self):
        self.assertEqual(mc.check_item("- [ ] 4\r\n", "4"), "- [x] 4\r\n")

    def test_missing_or_duplicate_stops(self):
        with self.assertRaises(mc.CleanupError):
            mc.check_item(BODY, "1")  # 既にチェック済み
        with self.assertRaises(mc.CleanupError):
            mc.check_item(BODY + "- [ ] 1b. 重複\n", "1b")


class ChainTest(unittest.TestCase):
    """表示した鎖のうち本文の手順を、偽の`gh`をPATHに置いた`bash`で走らせる。"""

    def run_edit_step(self, now, orig, done):
        with tempfile.TemporaryDirectory() as tmp:
            t = Path(tmp)
            (t / "bin").mkdir()
            gh = t / "bin" / "gh"
            gh.write_text(f"#!/bin/sh\nif [ \"$2\" = view ]; then printf %s {mc.shlex.quote(now)}; "
                          f"else echo \"$@\" >> {t}/log; fi\n")
            gh.chmod(0o755)
            for name, text in (("orig-body", orig), ("done-body", done)):
                (t / f"{name}-9.txt").write_text(text)
            step = " &&\n".join(mc.cleanup_commands(pr(), 5, t, "/top").split(" &&\n")[:2])
            code = subprocess.run(["bash", "-c", step], env={**os.environ, "PATH": f"{t}/bin:{os.environ['PATH']}"},
                                  capture_output=True).returncode
            log = (t / "log").read_text() if (t / "log").exists() else ""
        return code, log

    def test_unchanged_body_is_edited(self):
        code, log = self.run_edit_step("A\n", "A\n", "B\n")
        self.assertEqual(code, 0)
        self.assertTrue(log.startswith("issue edit 5 "), log)

    def test_done_body_skips_edit(self):
        self.assertEqual(self.run_edit_step("B\n", "A\n", "B\n"), (0, ""))

    def test_other_body_stops(self):
        code, log = self.run_edit_step("C\n", "A\n", "B\n")
        self.assertNotEqual(code, 0)
        self.assertEqual(log, "")


class MainTest(unittest.TestCase):
    def call(self, data, *args):
        out, err = io.StringIO(), io.StringIO()
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(mc, "_run", fake_run(data)), \
                redirect_stdout(out), redirect_stderr(err):
            code = mc.main(["9", "5", *args, "--out", tmp])
            files = {p.name: p.read_bytes().decode("utf-8") for p in Path(tmp).iterdir()}
        return code, out.getvalue(), err.getvalue(), files

    def test_open_prints_merge_commands_only(self):
        code, out, _, files = self.call(pr("OPEN", "main"), "1b")
        self.assertEqual(code, 1)
        self.assertEqual(files, {})
        self.assertIn(f"--match-head-commit {SHA}", out)
        self.assertIn(f"'承認 {SHA}'", out)
        self.assertIn("--merge --subject='-x '\"'\"'q'\"'\"''", out)

    def test_closed_unmerged_stops(self):
        self.assertEqual(self.call(pr("CLOSED"), "1b")[0], 2)

    def test_merged_writes_files_and_prints(self):
        code, out, _, files = self.call(pr(), "1b")
        self.assertEqual(code, 0)
        self.assertEqual(files["issue-body-9.md"], BODY.replace("- [ ] 1b. ", "- [x] 1b. "))
        self.assertEqual(files["orig-body-9.txt"], BODY + "\n")
        self.assertEqual(files["done-body-9.txt"], files["issue-body-9.md"] + "\n")
        self.assertIn(MERGE, files["comment-9.md"])
        self.assertIn("2026-12-18", files["comment-9.md"])  # JST
        self.assertEqual(json.loads(files["plan-9.local.json"])["expected"], {"Target date": "@closed"})
        self.assertIn("journal-9.local.json", out)
        self.assertLess(out.index("gh issue edit"), out.index("github_metadata.py apply"))
        self.assertLess(out.index("merge --ff-only"), out.index("gh issue comment"))
        self.assertIn("gh issue edit 5 --repo", out)
        self.assertIn("diff --quiet HEAD --", out)
        self.assertIn("merge --ff-only FETCH_HEAD", out)
        self.assertNotIn("cd ", out)
        block = out.split("\n\n", 1)[1].strip().split("\n")
        self.assertEqual(len(block), 5)
        self.assertTrue(all(line.endswith(" &&") for line in block[:-1]))

    def test_missing_item_writes_nothing(self):
        code, _, err, files = self.call(pr(), "7")
        self.assertEqual((code, files), (2, {}))
        self.assertIn("0 行", err)


if __name__ == "__main__":
    unittest.main()
