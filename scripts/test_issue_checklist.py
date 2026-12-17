#!/usr/bin/env python3
"""`issue_checklist.py`の回帰test。

`gh`はmockする。networkへは出ない。行を切らずに出すこと、字下げの注と入れ子の
項目を落とさないこと、取りやめの印、節の境、読めないときに失敗することを検査する。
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

BODY = f"""## 受け入れ条件

- [ ] 受け入れ条件の項目（作業リストではない）

## 作業リスト

前置きの文。

- [x] 1. 済んだ項目
  - 済んだ項目の注
- [ ] 2. 進める項目（{LONG_NOTE}）
  - 判断：TL
- [ ] 3. 取りやめた項目（2026-12-12 の決めで取りやめ。作業リスト9 へ）
- [x] 4. 親は済み
  - [ ] 4a. 子は未チェック

  空行の後の字下げの注
- [ ] 5. 段落の続きのある項目
段落の続きの行
- [x] 6. 最後の済んだ項目

```text
## 作業リストの中の code fence の見出しは節を終えない
```

## 検証

- [ ] 検証の項目（節の外）
"""


class SectionTests(unittest.TestCase):
    def test_reads_only_named_section(self):
        lines = checklist.section_lines(BODY, "作業リスト")
        text = "\n".join(lines)
        self.assertNotIn("受け入れ条件の項目", text)
        self.assertNotIn("検証の項目", text)
        self.assertIn("code fence の見出しは節を終えない", text)

    def test_missing_section_fails(self):
        with self.assertRaises(checklist.ChecklistError):
            checklist.section_lines(BODY, "存在しない節")

    def test_deeper_heading_stays_in_section(self):
        body = "## 作業リスト\n\n### 小見出し\n\n- [ ] 1. 項目\n\n## 次\n- [ ] x\n"
        units = checklist.split_units(checklist.section_lines(body, "作業リスト"))
        self.assertEqual(units, [["- [ ] 1. 項目"]])

    def test_crlf_body(self):
        body = "## 作業リスト\r\n- [ ] 1. 項目\r\n  - 注\r\n"
        units = checklist.split_units(checklist.section_lines(body, "作業リスト"))
        self.assertEqual(units, [["- [ ] 1. 項目", "  - 注"]])


class UnitTests(unittest.TestCase):
    def setUp(self):
        self.units = checklist.split_units(
            checklist.section_lines(BODY, "作業リスト")
        )

    def test_splits_top_level_items(self):
        firsts = [unit[0] for unit in self.units]
        self.assertEqual(len(firsts), 6)
        self.assertTrue(firsts[0].startswith("- [x] 1."))
        self.assertTrue(firsts[5].startswith("- [x] 6."))

    def test_keeps_long_line_whole(self):
        text, _, _ = checklist.render(self.units, include_checked=False)
        self.assertIn(LONG_NOTE, text)

    def test_keeps_indented_notes_and_nested_items(self):
        text, _, _ = checklist.render(self.units, include_checked=False)
        self.assertIn("  - 判断：TL", text)
        self.assertIn("- [x] 4. 親は済み\n  - [ ] 4a. 子は未チェック", text)
        self.assertIn("  空行の後の字下げの注", text)
        self.assertIn("段落の続きの行", text)

    def test_skips_checked_by_default(self):
        text, count, _ = checklist.render(self.units, include_checked=False)
        self.assertEqual(count, 4)
        self.assertNotIn("済んだ項目", text)
        self.assertNotIn("最後の済んだ項目", text)

    def test_all_includes_checked(self):
        text, count, _ = checklist.render(self.units, include_checked=True)
        self.assertEqual(count, 6)
        self.assertIn("  - 済んだ項目の注", text)

    def test_marks_cancelled(self):
        text, _, cancelled = checklist.render(self.units, include_checked=False)
        self.assertEqual(cancelled, 1)
        self.assertIn(f"{checklist.CANCEL_MARK}\n- [ ] 3. 取りやめた項目", text)

    def test_preamble_and_fence_are_not_units(self):
        text, _, _ = checklist.render(self.units, include_checked=True)
        self.assertNotIn("前置きの文", text)
        self.assertNotIn("```", text)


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

    def test_prints_summary_and_units(self):
        code, out, _ = self._run(["1078"], json.dumps({"body": BODY}))
        self.assertEqual(code, 0)
        self.assertEqual(
            self.arguments, ["issue", "view", "1078", "--json", "body"]
        )
        self.assertTrue(out.startswith("#1078 作業リスト：未チェックを含む項目 4"))
        self.assertIn("取りやめの注あり 1", out.splitlines()[0])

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

    def test_rejects_non_number(self):
        with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            checklist.main(["#5"])

    def test_no_unchecked(self):
        body = "## 作業リスト\n- [x] 1. 済み\n"
        code, out, _ = self._run(["5"], json.dumps({"body": body}))
        self.assertEqual(code, 0)
        self.assertEqual(out, "#5 作業リスト：未チェックを含む項目 0（取りやめの注あり 0）\n")


class RunGhTests(unittest.TestCase):
    def test_missing_gh_is_checklist_error(self):
        with mock.patch.object(
            checklist.subprocess, "run", side_effect=FileNotFoundError("gh")
        ):
            with self.assertRaises(checklist.ChecklistError):
                checklist._run_gh(["issue", "view", "1"])


if __name__ == "__main__":
    unittest.main()
