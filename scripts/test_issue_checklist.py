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

> 引用の注：5 の後の段落（取りやめ）

- [x] 6. 最後の済んだ項目
  - 6 の注

```text
## 作業リストの中の code fence の見出しは節を終えない
- [ ] fence の中の項目
```

```cmd``` を使う行（fence ではない）

段3の作業リスト以外

### 小見出し（節の中）

- [ ] 7. 小見出しの下の項目

## 検証

- [ ] 検証の項目（節の外）
"""


class SectionTests(unittest.TestCase):
    def test_reads_only_named_section(self):
        entries = checklist.section_lines(BODY, "作業リスト")
        text = "\n".join(line for line, _ in entries)
        self.assertNotIn("受け入れ条件の項目", text)
        self.assertNotIn("検証の項目", text)
        self.assertIn("code fence の見出しは節を終えない", text)

    def test_missing_section_fails(self):
        with self.assertRaises(checklist.ChecklistError):
            checklist.section_lines(BODY, "存在しない節")

    def test_heading_containing_name_matches(self):
        body = "### 段3の作業リスト\n- [ ] 1. 項目\n"
        entries = checklist.section_lines(body, "作業リスト")
        self.assertEqual(entries[0], ("- [ ] 1. 項目", False))

    def test_level1_heading_does_not_match(self):
        with self.assertRaises(checklist.ChecklistError):
            checklist.section_lines("# 作業リスト\n- [ ] 1.\n", "作業リスト")

    def test_fence_closer_needs_nothing_after(self):
        body = "## 作業リスト\n```\n```text\n## 検証\n```\n## 検証\n- [ ] x\n"
        text = "\n".join(line for line, _ in checklist.section_lines(body, "作業リスト"))
        self.assertIn("```text\n## 検証\n```", text)
        self.assertNotIn("- [ ] x", text)

    def test_inline_backticks_do_not_open_fence(self):
        body = "## 作業リスト\n```cmd``` を使う\n## 検証\n- [ ] x\n"
        text = "\n".join(line for line, _ in checklist.section_lines(body, "作業リスト"))
        self.assertNotIn("- [ ] x", text)

    def test_crlf_body(self):
        body = "## 作業リスト\r\n- [ ] 1. 項目\r\n  - 注\r\n"
        _, units = checklist.split_units(checklist.section_lines(body, "作業リスト"))
        self.assertEqual(units, [[("- [ ] 1. 項目", False), ("  - 注", False)]])


class UnitTests(unittest.TestCase):
    def setUp(self):
        self.preamble, self.units = checklist.split_units(
            checklist.section_lines(BODY, "作業リスト")
        )

    def _render(self, include_checked=False):
        return checklist.render(self.preamble, self.units, include_checked)

    def test_splits_top_level_items(self):
        firsts = [unit[0][0] for unit in self.units]
        self.assertEqual(len(firsts), 7)
        self.assertTrue(firsts[0].startswith("- [x] 1."))
        self.assertTrue(firsts[6].startswith("- [ ] 7."))

    def test_keeps_long_line_whole(self):
        text, *_ = self._render()
        self.assertIn(LONG_NOTE, text)

    def test_keeps_indented_notes_and_nested_items(self):
        text, *_ = self._render()
        self.assertIn("  - 判断：TL", text)
        self.assertIn("- [x] 4. 親は済み\n  - [ ] 4a. 子は未チェック", text)
        self.assertIn("  空行の後の字下げの注", text)
        self.assertIn("段落の続きの行", text)

    def test_skips_checked_by_default(self):
        text, count, _, hidden_notes = self._render()
        self.assertEqual(count, 5)
        self.assertEqual(hidden_notes, 2)
        self.assertNotIn("済んだ項目", text)
        self.assertNotIn("6 の注", text)

    def test_all_includes_checked(self):
        text, count, _, hidden_notes = self._render(True)
        self.assertEqual(count, 7)
        self.assertEqual(hidden_notes, 0)
        self.assertIn("  - 済んだ項目の注", text)

    def test_marks_cancelled(self):
        text, _, cancelled, _ = self._render()
        self.assertEqual(cancelled, 2)
        self.assertIn(f"{checklist.CANCEL_MARK}\n- [ ] 3. 取りやめた項目", text)
        self.assertIn(f"{checklist.CANCEL_MARK}\n- [ ] 5. 段落の続き", text)

    def test_keeps_unindented_paragraph_after_blank(self):
        text, *_ = self._render()
        self.assertIn("段落の続きの行\n\n> 引用の注：5 の後の段落（取りやめ）", text)

    def test_preamble_is_always_shown(self):
        text, *_ = self._render()
        self.assertTrue(text.startswith(f"{checklist.PREAMBLE_MARK}\n前置きの文。"))

    def test_fence_items_are_not_units(self):
        firsts = [unit[0][0] for unit in self.units]
        self.assertNotIn("- [ ] fence の中の項目", firsts)
        checked_only = [("- [x] 1.", False), ("- [ ] fence", True)]
        self.assertFalse(checklist.has_unchecked(checked_only))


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
        first = out.splitlines()[0]
        self.assertTrue(first.startswith("#1078 作業リスト：未チェックを含む項目 5"))
        self.assertIn("取りやめの注あり 2", first)
        self.assertIn("下に注のあるもの 2（--all で出る）", first)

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
