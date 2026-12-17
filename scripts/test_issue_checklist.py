#!/usr/bin/env python3
"""`issue_checklist.py`の回帰test。

`gh`はmockするか、偽の`gh`だけをPATHに置く。networkへは出ない。節の行を1行も落とさず、行の中身を変えずに
出すこと、印の付け方、節の境、code fence、読めないときに失敗することを検査する。
"""

import io
import json
import sys
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))

import issue_checklist as checklist  # noqa: E402

LONG_NOTE = "長い注" * 200

SECTION = f"""前置きの文。

- [x] 1. 済んだ項目
  - 済んだ項目の注
- [ ] 2. 進める項目（{LONG_NOTE}）
  - 判断：TL
- [ ] 3. 取りやめた項目（2026-12-12 の決めで取りやめ。作業リスト9 へ）
1. 段1
   - [x] 4. 済み
2. 段2
   - [ ] 5. 段2 の項目

> 引用の注：5 は取りやめ
* * *
  ```text
  - [ ] fence の中の項目
  ## fence の中の見出しは節を終えない
  ```

```cmd``` を使う行（fence ではない）

### 小見出し（節の中）

- [ ] 7. 小見出しの下の項目"""

BODY = f"""## 受け入れ条件

- [ ] 受け入れ条件の項目（作業リストではない）

## 作業リスト

{SECTION}

## 作業リストの決まり

- [x] 9. 2つ目の節の済んだ項目

## 検証

- [ ] 検証の項目（節の外）
"""


def _found(body=BODY, name="作業リスト"):
    return checklist.sections(body, name)


def _unmark(text):
    """印の3字を外した行を返す。"""
    return "\n".join(line[3:] for line in text.split("\n"))


class SectionTests(unittest.TestCase):
    def test_reads_only_named_sections(self):
        self.assertEqual(
            [heading for heading, _ in _found()],
            ["## 作業リスト", "## 作業リストの決まり"],
        )

    def test_missing_section_fails(self):
        with self.assertRaises(checklist.ChecklistError):
            _found(name="存在しない節")

    def test_heading_containing_name_matches(self):
        found = _found("### 段3の作業リスト\n- [ ] 1. 項目\n")
        self.assertEqual(found[0][1][0], ("- [ ] 1. 項目", False))

    def test_level1_heading_does_not_match(self):
        with self.assertRaises(checklist.ChecklistError):
            _found("# 作業リスト\n- [ ] 1.\n")

    def test_fence_closer_needs_nothing_after(self):
        body = "## 作業リスト\n```\n```text\n## 検証\n```\n## 検証\n- [ ] x\n"
        lines = [line for line, _ in _found(body)[0][1]]
        self.assertEqual(lines, ["```", "```text", "## 検証", "```"])

    def test_inline_backticks_do_not_open_fence(self):
        body = "## 作業リスト\n```cmd``` を使う\n## 検証\n- [ ] x\n"
        self.assertEqual(_found(body)[0][1], [("```cmd``` を使う", False)])

    def test_unclosed_fence_reads_longer_not_shorter(self):
        body = "## 作業リスト\n- [ ] 1\n```text\n## 検証\n- [ ] 2\n"
        lines = [line for line, _ in _found(body)[0][1]]
        self.assertEqual(lines, ["- [ ] 1", "```text", "## 検証", "- [ ] 2", ""])


    def test_seven_hashes_are_not_a_heading(self):
        lines = [line for line, _ in _found("###### 作業リスト\n#######\n- [ ] a\n")[0][1]]
        self.assertEqual(lines, ["#######", "- [ ] a", ""])

    def test_unclosed_fence_hiding_heading_falls_back(self):
        body = "## 受け入れ\n- x\n  ```\n  code\n## 作業リスト\n- [ ] a\n"
        self.assertEqual(_found(body)[0][1][0], ("- [ ] a", False))

    def test_closer_less_indented_than_opener_closes(self):
        body = "## 作業リスト\n ```sh\n echo\n```\n- [ ] 2\n## 検証\n- [ ] 3\n"
        _, unchecked, _ = checklist.render(_found(body))
        self.assertEqual(unchecked, 1)

    def test_code_less_indented_than_opener_stays_in_fence(self):
        body = "## 作業リスト\n- [ ] 1\n    ```sh\n  # 準備\n    ```\n- [ ] 2\n"
        _, unchecked, _ = checklist.render(_found(body))
        self.assertEqual(unchecked, 2)

    def test_quoted_fence_line_does_not_close_fence(self):
        body = "## 作業リスト\n```markdown\n> ```\n## 例\n```\n- [ ] 2\n"
        _, unchecked, _ = checklist.render(_found(body))
        self.assertEqual(unchecked, 1)


class RenderTests(unittest.TestCase):
    def setUp(self):
        self.text, self.unchecked, self.cancelled = checklist.render(_found())

    def test_every_line_is_kept_unchanged(self):
        first = self.text.split("\n\n   ## 作業リストの決まり")[0]
        self.assertEqual(_unmark(first).rstrip(), "## 作業リスト\n\n" + SECTION)
        self.assertIn(LONG_NOTE, self.text)

    def test_checked_items_are_shown(self):
        self.assertIn("   - [x] 1. 済んだ項目\n     - 済んだ項目の注", self.text)
        self.assertIn("   - [x] 9. 2つ目の節の済んだ項目", self.text)

    def test_marks(self):
        lines = self.text.split("\n")
        marks = {line[3:]: line[:2] for line in lines}
        self.assertEqual(marks["- [ ] 2. 進める項目（" + LONG_NOTE + "）"], "▶ ")
        self.assertEqual(marks["   - [ ] 5. 段2 の項目"], "▶ ")
        self.assertEqual(marks["- [ ] 3. 取りやめた項目（2026-12-12 の決めで取りやめ。作業リスト9 へ）"], "▶※")
        self.assertEqual(marks["> 引用の注：5 は取りやめ"], " ※")
        self.assertEqual(marks["- [x] 1. 済んだ項目"], "  ")
        self.assertEqual(marks["  - [ ] fence の中の項目"], "  ")

    def test_counts(self):
        self.assertEqual(self.unchecked, 4)
        self.assertEqual(self.cancelled, 2)

    def test_outside_sections_not_shown(self):
        self.assertNotIn("受け入れ条件の項目", self.text)
        self.assertNotIn("検証の項目", self.text)

    def test_trailing_spaces_are_kept(self):
        text, _, _ = checklist.render(_found("## 作業リスト\n- [ ] a  \n\n- [ ] b\n"))
        self.assertEqual(text, "   ## 作業リスト\n▶  - [ ] a  \n\n▶  - [ ] b")

    def test_section_heading_gets_cancel_mark(self):
        text, _, cancelled = checklist.render(_found("## 作業リスト（取りやめ分）\n- [x] a\n"))
        self.assertTrue(text.startswith(" ※ ## 作業リスト（取りやめ分）"))
        self.assertEqual(cancelled, 1)

    def test_crlf_body(self):
        text, unchecked, _ = checklist.render(_found("## 作業リスト\r\n- [ ] 1. 項目\r\n"))
        self.assertEqual(text, "   ## 作業リスト\n▶  - [ ] 1. 項目")
        self.assertEqual(unchecked, 1)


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

    def test_prints_summary_and_sections(self):
        code, out, _ = self._run(["1078"], json.dumps({"body": BODY}))
        self.assertEqual(code, 0)
        self.assertEqual(
            self.arguments, ["issue", "view", "1078", "--json", "body"]
        )
        self.assertEqual(
            out.splitlines()[0],
            "#1078 作業リスト：節 2、▶未チェックの行 4、※取りやめを含む行 2",
        )

    def test_passes_repo(self):
        self._run(["5", "--repo", "o/r"], json.dumps({"body": BODY}))
        self.assertEqual(self.arguments[-2:], ["--repo", "o/r"])

    def test_gh_failure_exits_2(self):
        code, _, err = self._run(
            ["5"], error=checklist.ChecklistError("gh failed")
        )
        self.assertEqual(code, 2)
        self.assertIn("gh failed", err)

    def test_unreadable_response_exits_2(self):
        code, _, err = self._run(["5"], "not json")
        self.assertEqual(code, 2)
        self.assertIn("読めない", err)

    def test_missing_section_exits_2(self):
        code, _, _ = self._run(["5"], json.dumps({"body": "本文だけ"}))
        self.assertEqual(code, 2)

    def test_rejects_empty_section(self):
        with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            checklist.main(["5", "--section", " "])

    def test_rejects_non_number(self):
        with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            checklist.main(["#5"])


class EncodingTests(unittest.TestCase):
    def test_cp932_stdout(self):
        import os
        import subprocess
        import tempfile

        with tempfile.TemporaryDirectory() as directory:
            fake = Path(directory) / "gh"
            fake.write_text(
                "#!/bin/sh\nprintf '%s' '{\"body\": \"## \\u4f5c\\u696d\\u30ea\\u30b9\\u30c8\\n- [ ] \\ud83d\\ude00\"}'\n",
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
        self.assertIn("作業リスト", result.stdout.decode("cp932"))


class RunGhTests(unittest.TestCase):
    def test_missing_gh_is_checklist_error(self):
        with mock.patch.object(
            checklist.subprocess, "run", side_effect=FileNotFoundError("gh")
        ):
            with self.assertRaises(checklist.ChecklistError):
                checklist._run_gh(["issue", "view", "1"])


if __name__ == "__main__":
    unittest.main()
