#!/usr/bin/env python3
"""`issue_checklist.py`の回帰test。

行が落ちないこと、印の付き方、数、stdoutがcp932でも落ちないことを検査する。
`gh`はmockするか、偽の`gh`だけをPATHに置く。networkへは出ない。
"""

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

import issue_checklist as checklist  # noqa: E402

LONG_NOTE = "長い注" * 200
TRAILING = "\x20\x20"  # 行末の空白。editor に消されないよう字で書く

BODY = f"""## 作業リスト

- [x] 1. 済んだ項目
  - 済んだ項目の注
- [ ] 2. 進める項目（{LONG_NOTE}）
- [ ] 3. 取りやめた項目（2026-12-12 の決めで取りやめ）
   * [ ] 4. 入れ子の項目
> - [ ] 5. 引用の中の項目
1. [ ] 6. 番号の項目

```text
## fence の中の見出し
```

行末に空白のある行{TRAILING}
引用の注：5 は取りやめ
"""


def _unmark(text):
    return [line[3:] for line in text.split("\n")]


class BodyLinesTests(unittest.TestCase):
    def test_crlf_and_trailing_newline(self):
        self.assertEqual(checklist.body_lines("a\r\nb\rc\n"), ["a", "b", "c"])

    def test_blank_lines_are_kept(self):
        self.assertEqual(checklist.body_lines("a\n\n\nb\n\n"), ["a", "", "", "b", ""])

    def test_empty_body(self):
        self.assertEqual(checklist.body_lines(""), [])


class RenderTests(unittest.TestCase):
    def setUp(self):
        self.lines = checklist.body_lines(BODY)
        self.text, self.unchecked, self.cancelled = checklist.render(self.lines)

    def test_no_line_is_dropped_or_changed(self):
        self.assertEqual(_unmark(self.text), self.lines)
        self.assertEqual("\n".join(self.lines) + "\n", BODY)
        self.assertIn("行末に空白のある行  ", self.lines)

    def test_marks(self):
        marks = {line[3:]: line[:2] for line in self.text.split("\n")}
        self.assertEqual(marks[f"- [ ] 2. 進める項目（{LONG_NOTE}）"], "◆　")
        self.assertEqual(marks["- [ ] 3. 取りやめた項目（2026-12-12 の決めで取りやめ）"], "◆※")
        self.assertEqual(marks["   * [ ] 4. 入れ子の項目"], "◆　")
        self.assertEqual(marks["> - [ ] 5. 引用の中の項目"], "◆　")
        self.assertEqual(marks["1. [ ] 6. 番号の項目"], "◆　")
        self.assertEqual(marks["引用の注：5 は取りやめ"], "　※")
        self.assertEqual(marks["- [x] 1. 済んだ項目"], "　　")
        self.assertEqual(marks["## fence の中の見出し"], "　　")

    def test_counts(self):
        self.assertEqual(self.unchecked, 5)
        self.assertEqual(self.cancelled, 2)


class MainTests(unittest.TestCase):
    def _run(self, argv, output=None, error=None):
        def fake_gh(arguments):
            self.arguments = arguments
            if error is not None:
                raise error
            return output

        stdout, stderr = io.StringIO(), io.StringIO()
        with mock.patch.object(checklist, "_run_gh", side_effect=fake_gh), \
                redirect_stdout(stdout), redirect_stderr(stderr):
            code = checklist.main(argv)
        return code, stdout.getvalue(), stderr.getvalue()

    def test_prints_summary_and_body(self):
        code, out, _ = self._run(["1078"], json.dumps({"body": BODY}))
        self.assertEqual(code, 0)
        self.assertEqual(self.arguments, ["issue", "view", "1078", "--json", "body"])
        lines = out.split("\n")
        self.assertEqual(lines[0], "#1078：行 16、◆未チェックの行 5、※取りやめを含む行 2")
        self.assertEqual(_unmark("\n".join(lines[2:-1])), checklist.body_lines(BODY))

    def test_passes_repo(self):
        self._run(["5", "--repo", "o/r"], json.dumps({"body": BODY}))
        self.assertEqual(self.arguments[-2:], ["--repo", "o/r"])

    def test_gh_failure_exits_2(self):
        code, _, err = self._run(["5"], error=checklist.ChecklistError("gh failed"))
        self.assertEqual(code, 2)
        self.assertIn("gh failed", err)

    def test_unreadable_response_exits_2(self):
        code, _, err = self._run(["5"], "not json")
        self.assertEqual(code, 2)
        self.assertIn("読めない", err)

    def test_rejects_non_number(self):
        with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            checklist.main(["#5"])


class EncodingTests(unittest.TestCase):
    def test_cp932_stdout_keeps_marks(self):
        body = "- [ ] 1. 取りやめ \U0001f600"
        with tempfile.TemporaryDirectory() as directory:
            fake = Path(directory) / "gh"
            fake.write_text(
                "#!/bin/sh\nprintf '%s' '" + json.dumps({"body": body}) + "'\n",
                encoding="utf-8",
            )
            fake.chmod(0o755)
            # PATH は偽の gh の dir だけにし、本物の gh へ届かないようにする。
            environment = dict(os.environ, PATH=directory, PYTHONIOENCODING="cp932")
            result = subprocess.run(
                [sys.executable, str(Path(checklist.__file__)), "1"],
                capture_output=True, env=environment,
            )
        self.assertEqual(result.returncode, 0, result.stderr.decode("utf-8", "replace"))
        lines = result.stdout.decode("cp932").splitlines()
        self.assertEqual(lines[2], "◆※ - [ ] 1. 取りやめ ?")


class RunGhTests(unittest.TestCase):
    def test_missing_gh_is_checklist_error(self):
        with mock.patch.object(checklist.subprocess, "run", side_effect=FileNotFoundError("gh")):
            with self.assertRaises(checklist.ChecklistError):
                checklist._run_gh(["issue", "view", "1"])


if __name__ == "__main__":
    unittest.main()
