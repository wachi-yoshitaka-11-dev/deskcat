#!/usr/bin/env python3
"""`issue_checklist.py`の回帰test。

`gh`はmockする。networkへは出ない。行を切らずに出すこと、字下げの注、入れ子の
項目、checkboxの無い箇条、空行の後の段落、節の中の見出し、2つ目の節、fence、
取りやめの印、節の境、読めないときに失敗することを検査する。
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
- 注：5 の下の checkbox の無い箇条
* * *
- [x] 6. 最後の済んだ項目
  - 6 の注
  ```text
  - [ ] fence の中の項目
  ```

```text
## fence の中の見出しは節を終えない
```

```cmd``` を使う行（fence ではない）

### 小見出し（節の中）

小見出しの下の文。

- [ ] 7. 小見出しの下の項目

## 作業リストの決まり

決まりの前置き。

- [x] 9. 2つ目の節の済んだ項目

## 検証

- [ ] 検証の項目（節の外）
"""


def _found(body=BODY, name="作業リスト"):
    return checklist.sections(body, name)


def _text(found):
    return "\n".join(line for _, entries in found for line, _ in entries)


class SectionTests(unittest.TestCase):
    def test_reads_only_named_sections(self):
        found = _found()
        self.assertEqual(
            [heading for heading, _ in found],
            ["## 作業リスト", "## 作業リストの決まり"],
        )
        text = _text(found)
        self.assertNotIn("受け入れ条件の項目", text)
        self.assertNotIn("検証の項目", text)
        self.assertIn("fence の中の見出しは節を終えない", text)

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
        text = _text(_found(body))
        self.assertIn("```text\n## 検証\n```", text)
        self.assertNotIn("- [ ] x", text)

    def test_inline_backticks_do_not_open_fence(self):
        body = "## 作業リスト\n```cmd``` を使う\n## 検証\n- [ ] x\n"
        self.assertNotIn("- [ ] x", _text(_found(body)))

    def test_crlf_body(self):
        found = _found("## 作業リスト\r\n- [ ] 1. 項目\r\n  - 注\r\n")
        self.assertEqual(
            checklist.split_blocks(found[0][1]),
            [("item", [("- [ ] 1. 項目", False), ("  - 注", False)])],
        )


class RenderTests(unittest.TestCase):
    def setUp(self):
        self.text, self.shown, self.cancelled, self.hidden = checklist.render(
            _found(), include_checked=False
        )

    def test_section_headings_and_context_are_shown(self):
        self.assertTrue(self.text.startswith("## 作業リスト\n\n前置きの文。"))
        self.assertIn("### 小見出し（節の中）\n\n小見出しの下の文。\n\n- [ ] 7.", self.text)
        self.assertIn("## 作業リストの決まり\n\n決まりの前置き。", self.text)

    def test_keeps_long_line_whole(self):
        self.assertIn(LONG_NOTE, self.text)

    def test_keeps_notes_nested_items_and_bullets(self):
        self.assertIn("  - 判断：TL", self.text)
        self.assertIn("- [x] 4. 親は済み\n  - [ ] 4a. 子は未チェック", self.text)
        self.assertIn("  空行の後の字下げの注", self.text)
        self.assertIn(
            "段落の続きの行\n\n> 引用の注：5 の後の段落（取りやめ）\n"
            "- 注：5 の下の checkbox の無い箇条\n* * *",
            self.text,
        )

    def test_skips_checked_items_and_counts_their_notes(self):
        self.assertEqual(self.shown, 5)
        self.assertEqual(self.hidden, 2)
        self.assertNotIn("済んだ項目", self.text)
        self.assertNotIn("6 の注", self.text)
        self.assertNotIn("fence の中の項目", self.text)

    def test_marks_cancelled(self):
        self.assertEqual(self.cancelled, 2)
        self.assertIn(f"{checklist.CANCEL_MARK}\n- [ ] 3. 取りやめた項目", self.text)
        self.assertIn(f"{checklist.CANCEL_MARK}\n- [ ] 5. 段落の続き", self.text)

    def test_all_includes_checked(self):
        text, shown, _, hidden = checklist.render(_found(), include_checked=True)
        self.assertEqual(shown, 8)
        self.assertEqual(hidden, 0)
        self.assertIn("  - 済んだ項目の注", text)
        self.assertIn("- [x] 9. 2つ目の節の済んだ項目", text)

    def test_fence_item_is_not_unchecked(self):
        block = [("- [x] 1.", False), ("  - [ ] fence", True)]
        self.assertFalse(checklist.has_unchecked(block))
        self.assertTrue(checklist.has_note(block))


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

    def test_prints_summary_and_blocks(self):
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
        self.assertEqual(
            out,
            "#5 作業リスト：未チェックを含む項目 0（取りやめの注あり 0）\n\n## 作業リスト\n",
        )


class RunGhTests(unittest.TestCase):
    def test_missing_gh_is_checklist_error(self):
        with mock.patch.object(
            checklist.subprocess, "run", side_effect=FileNotFoundError("gh")
        ):
            with self.assertRaises(checklist.ChecklistError):
                checklist._run_gh(["issue", "view", "1"])


if __name__ == "__main__":
    unittest.main()
