#!/usr/bin/env python3
"""`merge_cleanup.py`の回帰test。`gh`と`git`はmockする。networkへは出ない。"""

import io
import json
import os
import shlex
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


def pr(state="MERGED", base="develop", body="## 作業リストの項目\n\n#5 の作業リスト1b\n"):
    return {"number": 9, "state": state, "mergedAt": "2026-12-17T15:30:00Z", "body": body,
            "mergeCommit": {"oid": MERGE}, "headRefOid": SHA, "title": "-x 'q'", "baseRefName": base}


class CheckItemTest(unittest.TestCase):
    def test_checks_exactly_the_item(self):
        self.assertEqual(mc.check_items(BODY, ["1b"]), BODY.replace("- [ ] 1b. ", "- [x] 1b. "))

    def test_indented_item(self):
        self.assertIn("  - [x] 3. ", mc.check_items(BODY, ["3"]))

    def test_crlf_line_with_only_the_id(self):
        self.assertEqual(mc.check_items("## 作業リスト\r- [ ] 4\r\n", ["4"]), "## 作業リスト\r- [x] 4\r\n")
        self.assertEqual(mc.check_items("## 作業リスト\n- [ ] 2.1 調べる\n", ["2.1"]), "## 作業リスト\n- [x] 2.1 調べる\n")
        with self.assertRaises(mc.CleanupError):
            mc.check_items("## 作業リスト\n- [x] 2. 済み\n- [ ] 2.1 調べる\n", ["2"])  # 2は2.1に当たらない
        for sub in ("2．1", "2.a", "2:1"):
            with self.subTest(sub=sub), self.assertRaises(mc.CleanupError):
                mc.check_items(f"## 作業リスト\n- [ ] {sub} 調べる\n", ["2"])

    def test_missing_or_duplicate_stops(self):
        with self.assertRaises(mc.CleanupError):
            mc.check_items(BODY, ["1"])  # 作業リストの側は既にチェック済み。受け入れ条件の1は選ばない
        with self.assertRaises(mc.CleanupError):
            mc.check_items(BODY.replace("  - [ ] 3.", "- [ ] 1b. 重複\r\n  - [ ] 3."), ["1b"])

    def test_only_inside_work_list_section(self):
        with self.assertRaises(mc.CleanupError):
            mc.check_items(BODY, ["4"])  # 検証の節の行は数えない
        with self.assertRaises(mc.CleanupError):
            mc.check_items("- [ ] 1. 節が無い\n", ["1"])
        body = "## 作業リスト\n### 詳細\n- [ ] 2. 下の階層\n# 上\n- [ ] 2. 外\n"
        self.assertEqual(mc.check_items(body, ["2"]), body.replace("[ ] 2. 下", "[x] 2. 下"))

    def test_code_fence_is_skipped(self):
        body = "## 作業リスト\n```bash\n# 見出しではない\n- [ ] 9. 見本\n```\n- [ ] 2. b\n"
        self.assertIn("- [x] 2. b", mc.check_items(body, ["2"]))
        with self.assertRaises(mc.CleanupError):
            mc.check_items(body, ["9"])
        inline = "## 作業リスト\n```sh` は見本\n- [ ] 3. c\n"  # 行の頭のinline codeはfenceでない
        tilde = "## 作業リスト\n~~~ a`b\n- [ ] 2. x\n~~~\n- [ ] 2. y\n"  # ~のfenceはinfo stringに`を含んでよい
        self.assertIn("- [x] 2. y", mc.check_items(tilde, ["2"]))
        self.assertIn("- [x] 3. c", mc.check_items(inline, ["3"]))

    def test_numbered_and_quoted_lines_like_issue_checklist(self):
        body = "## 作業リスト\n1. [ ] 5 番号付き\n> - [ ] 6. 引用\n"
        self.assertEqual(mc.check_items(body, ["5"]), body.replace("1. [ ] 5", "1. [x] 5"))
        self.assertEqual(mc.check_items(body, ["6"]), body.replace("> - [ ] 6", "> - [x] 6"))


class NamedItemsTest(unittest.TestCase):
    def read(self, text, issue=5):
        return mc.named_items(f"## 作業リストの項目\n{text}\n", issue)[0]

    def test_each_line_is_one_item(self):
        body = ("## 結果\n#5 の作業リスト9 は別の節\n## 作業リストの項目\n\n"
                "- #5 の作業リスト 8b-2b（`a` を除く）\n* #5 の作業リスト 2c-規則。\n#5の作業リスト3.1\n"
                "- #5 の作業リスト 8b-2b\n## 範囲\n#5 の作業リスト7\n")
        self.assertEqual(mc.named_items(body, 5), (["8b-2b", "2c-規則", "3.1"], []))

    def test_lines_outside_the_form_stop_with_example(self):  # 形の外の行は、1つでもあれば止める
        for text in ("- #5 の作業リスト 8b-2b（a）、8b-2c（b）", "#5 の作業リスト3、2 件の直し", "#5 の作業リスト3 及び b1",
                     "#5 の作業リスト3 や A2", "#5 の作業リスト3、４", "#5 の作業リスト３", "#５ の作業リスト3",
                     "#5 の作業リスト3（a、4", "#5 の作業リスト3（メモ：\n#5 の作業リスト4 と同じ形）",
                     "#5 の作業リスト3（#5 の作業リスト4 と同じ形）", "#5 の作業リスト3（`)`）",
                     "- #5 の作業リスト3 と同じ手で #5 の作業リスト4 を見る", "other/repo#5 の作業リスト3", "＃5 の作業リスト3",
                     "#5 の項目3", "#6 の作業リスト3 と同じ", "#5 の作業リスト2．1", "#5 の作業リスト3.1を埋める",
                     "#5 の作業リスト3 の下の控えのうち1行", "#5 の作業リスト3〜5", "#5 の作業リスト3。説明",
                     "#5 の作業リスト3\n説明の文", "作業リスト3", "```\n#5 の作業リスト3\n```"):
            with self.subTest(text=text), self.assertRaises(mc.CleanupError) as caught:
                self.read(text)
            self.assertIn("「- #1060 の作業リスト 8b-2b（message.rs を除く）」を1行に1つ", str(caught.exception))
        with self.assertRaises(mc.CleanupError):
            mc.named_items("## 結果\n#5 の作業リスト3\n", 5)  # 節が無い

    def test_allowed_lines_outside_the_form(self):  # 許すのは、型のコメント・Issueなし：・空の行の3つだけ
        template = (Path(__file__).resolve().parent.parent / ".github" / "pull_request_template.md").read_text("utf-8")
        filled = template.replace("## 作業リストの項目\n", "## 作業リストの項目\n\n- #5 の作業リスト2\n", 1)
        self.assertEqual(mc.named_items(filled, 5), (["2"], []))  # 型の閉じたコメント
        self.assertEqual(self.read("<!-- メモ\n2行目 -->\n\n   \n- #5 の作業リスト3 <!-- x -->"), ["3"])
        self.assertEqual(self.read("Issueなし：決まりの例外\n- #5 の作業リスト3"), ["3"])
        with self.assertRaises(mc.CleanupError):
            self.read("Issueなし：決まりの例外")  # 名指しが無い

    def test_comments_and_fences(self):
        for body in ("## 作業リストの項目\n```html\n<!--\n```\n#5 の作業リスト3\n<!-- x -->\n",
                     "## 作業リストの項目\n```\n-->\n```\n#5 の作業リスト3\n",
                     "## 作業リストの項目\n#5 の作業リスト3\n<!-- 閉じない #5 の作業リスト4\n",
                     "## 作業リストの項目\n#5 の作業リスト3 は `<!--` を字として書く\n"):  # inline code でも止まる（既知の制限）
            with self.subTest(body=body), self.assertRaises(mc.CleanupError):
                mc.named_items(body, 5)

    def test_comments_and_fences_outside_the_section_are_not_read(self):
        body = ("## 結果\n```\n## 作業リストの項目\n<!--\n```\n## 作業リストの項目\n<!-- 型\n## 見出しでない -->\n"
                "- #5 の作業リスト3\n### 下の階層\n- #5 の作業リスト4\n## 変更\n- 型の `<!--` を直す\n```\n-->\n```\n<!-- 閉じない\n")
        self.assertEqual(mc.named_items(body, 5), (["3", "4"], []))

    def test_other_issue_lines_are_cited(self):  # 同じ形の別の Issue の行は止めず、引いているだけとして返す
        self.assertEqual(mc.named_items("## 作業リストの項目\n- #5 の作業リスト2\n- #6 の作業リスト1（a）\n#813 の作業リスト12。\n", 5),
                         (["2"], [(6, "- #6 の作業リスト1（a）"), (813, "#813 の作業リスト12。")]))
        with self.assertRaises(mc.CleanupError):
            self.read("- #6 の作業リスト1")  # #5 の名指しが無い

    def test_mark_is_appended_at_line_end(self):
        body = "## 作業リスト\r\n- [ ] 2. a  \r\n- [ ] 3. b\n- [ ] 4. c"
        self.assertEqual(mc.check_items(body, ["2", "4"], "（PR #9、bbbbbbbb）"),
                         "## 作業リスト\r\n- [x] 2. a（PR #9、bbbbbbbb）\r\n- [ ] 3. b\n- [x] 4. c（PR #9、bbbbbbbb）")
        with self.assertRaises(mc.CleanupError) as caught:
            mc.check_items(body, ["2", "5", "6"], "m")
        self.assertIn("項目：5（0 行）、6（0 行）", str(caught.exception))


class MainTest(unittest.TestCase):
    def call(self, data, *args):
        out, err = io.StringIO(), io.StringIO()
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(mc, "_run", fake_run(data)), \
                redirect_stdout(out), redirect_stderr(err):
            code = mc.main(["9", *args, "--out", tmp])
            files = {p.name: p.read_bytes().decode("utf-8") for p in Path(tmp).iterdir()}
        return code, out.getvalue(), err.getvalue(), files

    def test_open_prints_merge_commands_only(self):
        code, out, _, files = self.call(pr("OPEN", "main"), "5", "--rest", "残り無し")
        self.assertEqual(code, 1)
        self.assertEqual(files, {})
        self.assertIn(f"--match-head-commit {SHA}", out)
        self.assertEqual(out.count(f"9 --repo {mc.REPO} "), 2)
        self.assertFalse(any(c in line for line in out.splitlines() if line.startswith("gh pr merge") for c in "<>"))
        self.assertIn(f"'承認 {SHA}'", out)
        self.assertIn("--merge --subject='-x '\"'\"'q'\"'\"''", out)

    def test_closed_unmerged_stops(self):
        self.assertEqual(self.call(pr("CLOSED"), "5", "--rest", "残り無し")[0], 2)

    def test_merged_writes_files_and_prints(self):
        code, out, _, files = self.call(pr(), "5", "--rest", "作業リストの 1b-0、3")
        self.assertEqual(code, 0)
        self.assertEqual(files["issue-body-9-5.md"], BODY.replace("- [ ] 1b. 進める", "- [x] 1b. 進める（PR #9、bbbbbbbb）"))
        self.assertIn("作業リスト 1b は PR #9", files["comment-9-5.md"])
        self.assertIn(MERGE, files["comment-9-5.md"])
        self.assertIn("2026-12-18", files["comment-9-5.md"])  # JST
        self.assertIn("まだ残っていること：作業リストの 1b-0、3\n", files["comment-9-5.md"])
        self.assertEqual(files["issue-before-9-5.md"], json.dumps({"body": BODY}))
        self.assertEqual(set(files), {"issue-before-9-5.md", "issue-body-9-5.md", "comment-9-5.md"})
        parts = out.split("\n\n")
        block, ff = parts[1].strip().split("\n"), parts[3]
        self.assertEqual((len(parts), len(block)), (5, 4))
        self.assertEqual(parts[2], "上が通ったら、別の Bash の呼び出しで走らせる：")
        self.assertTrue(out.endswith("\n\n引いているだけの行（チェックしない。その Issue の片付けは、Issue ごとに走らせる）：無し\n"))
        self.assertRegex(block[0], r"^\{ gh issue view 5 --repo \S+ --json body \| cmp - \S+/issue-before-9-5\.md \|\| ")
        self.assertTrue(block[1].startswith("gh issue edit 5 --repo"))
        self.assertEqual([line.endswith(" &&") for line in block], [True, True, True, False])
        self.assertTrue(block[2].startswith("gh issue comment 5 --repo"))
        self.assertEqual(block[3], "python3 scripts/github_metadata.py check --number 9")
        self.assertNotIn("fetch", parts[1])  # fetch と gh を同じ command に置かない
        self.assertNotIn("gh ", ff)
        self.assertIn("diff --quiet HEAD -- &&", ff)
        self.assertIn(" fetch origin develop && ", ff)
        self.assertTrue(ff.endswith("|| { echo 'ff を止めた。上の出力と、上の checkout の branch と未 commit の変更を見る'; false; }; }"))
        self.assertNotIn("cd ", out)

    def test_changed_issue_body_stops_before_the_edit(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(mc, "_run", fake_run(pr())), \
                redirect_stdout(io.StringIO()) as out:
            self.assertEqual(mc.main(["9", "5", "--out", tmp, "--rest", "残り無し"]), 0)
            block = out.getvalue().split("\n\n")[1]
            for body, calls in ((BODY, ["view", "edit", "comment"]), (BODY + "間の変更", ["view"])):
                with self.subTest(calls=calls):
                    log = Path(tmp) / "calls"
                    log.write_text("", encoding="utf-8")
                    fake = ('gh() { echo "$2" >> "$LOG"; if [ "$2" = view ]; then printf %s "$NOW"; fi; }\n'
                            "python3() { :; }\n")
                    result = subprocess.run(["bash", "-c", fake + block], capture_output=True, text=True,
                                            env={**os.environ, "LOG": str(log), "NOW": json.dumps({"body": body})})
                    self.assertEqual(result.returncode == 0, body == BODY, result.stderr)
                    self.assertEqual(log.read_text("utf-8").split(), calls)
                    self.assertEqual("走らせ直す" in result.stdout, body != BODY)

    def test_relative_out_is_shown_absolute(self):
        out = io.StringIO()
        here = os.getcwd()
        with tempfile.TemporaryDirectory(prefix="a b") as tmp, mock.patch.object(mc, "_run", fake_run(pr())), \
                redirect_stdout(out):  # 空白のあるpathは引用符で囲んで表示する
            tmp = os.path.realpath(tmp)
            os.chdir(tmp)
            try:
                self.assertEqual(mc.main(["9", "5", "--out", "rel", "--rest", "残り無し"]), 0)
            finally:
                os.chdir(here)
            self.assertTrue((Path(tmp) / "rel" / "comment-9-5.md").is_file())
            self.assertTrue((Path(tmp) / "rel" / "comment-9-5.md").read_text("utf-8").endswith("\n\n残り無し。\n"))
        self.assertIn(f"--body-file {shlex.quote(str(Path(tmp) / 'rel' / 'issue-body-9-5.md'))}", out.getvalue())

    def test_promotion_to_main_without_item_does_not_stop(self):
        code, out, err, files = self.call(pr(base="main"))
        self.assertEqual((code, err), (0, ""))
        self.assertEqual(files, {})
        block = out.split("\n\n", 1)[1].strip().split("\n")
        self.assertEqual(block, ["python3 scripts/github_metadata.py check --number 9"])
        self.assertNotIn("gh issue", out)
        self.assertNotIn("merge --ff-only", out)

    def test_no_issue_body(self):
        body = "## 作業リストの項目\n\nIssueなし：作業リストの決まりの例外の直し\n"
        code, _, err, files = self.call(pr(base="main", body=body))  # Issueを省いたmainのPRでは、本文を読まないので止まらない
        self.assertEqual((code, err, files), (0, "", {}))
        code, _, err, files = self.call(pr(body=body), "5", "--rest", "残り無し")  # Issueを渡したのにIssueなしの本文なら止まる
        self.assertEqual((code, files), (2, {}))
        self.assertIn("名指しが無い", err)

    def test_issue_and_item_needed_unless_main(self):
        self.assertEqual(self.call(pr())[0], 2)
        self.assertEqual(self.call(pr(base="feat/x"))[0], 2)
        for argv in (["9", "5", "--out", "x"], ["9", "5", "1b", "--out", "x", "--rest", "a"],  # 項目は渡さない
                     ["9", "5", "--out", "x", "--rest", " "], ["9", "--out", "x", "--rest", "a"]):
            with self.subTest(argv=argv), self.assertRaises(SystemExit), redirect_stderr(io.StringIO()):
                mc.main(argv)

    def test_empty_rest_is_rejected(self):
        for rest in (["--rest", ""], ["--rest="], ["--rest", "\u3000"]):
            with self.subTest(rest=rest), self.assertRaises(SystemExit) as caught, redirect_stderr(io.StringIO()):
                mc.main(["9", "5", "--out", "x", *rest])
            self.assertEqual(caught.exception.code, 2)

    def test_out_before_positionals(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(mc, "_run", fake_run(pr())), \
                redirect_stdout(io.StringIO()):
            self.assertEqual(mc.main(["9", "--out", tmp, "5", "--rest", "残り無し"]), 0)

    def test_missing_item_writes_nothing(self):
        code, _, err, files = self.call(pr(body="## 作業リストの項目\n- #5 の作業リスト1b\n- #5 の作業リスト7\n"), "5", "--rest", "残り無し")
        self.assertEqual((code, files), (2, {}))
        self.assertIn("項目：7（0 行）", err)

    def test_pr_filling_two_items_checks_both(self):
        body = "## 作業リストの項目\n\n- #5 の作業リスト 1b（a）\n- #6 の作業リスト 2\n- #5 の作業リスト 1b-0（b）。\n"
        code, out, _, files = self.call(pr(body=body), "5", "--rest", "残り無し")
        self.assertEqual(code, 0)
        new = files["issue-body-9-5.md"]
        self.assertIn("- [x] 1b. 進める（PR #9、bbbbbbbb）\r\n", new)
        self.assertIn("- [x] 1b-0. 別（PR #9、bbbbbbbb）\r\n", new)
        self.assertIn("作業リスト 1b、1b-0 は PR #9", files["comment-9-5.md"])
        self.assertIn("#5 の作業リストでチェックする項目：1b、1b-0", out)
        self.assertIn("走らせる）：\n#6：- #6 の作業リスト 2\n", out)

    def test_two_issues_in_the_same_out_keep_both_files(self):
        data = pr(body="## 作業リストの項目\n\n- #5 の作業リスト 1b\n- #6 の作業リスト 1b-0\n")
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(mc, "_run", fake_run(data)):
            for issue in ("5", "6"):
                out = io.StringIO()
                with redirect_stdout(out):
                    self.assertEqual(mc.main(["9", issue, "--out", tmp, "--rest", "残り無し"]), 0)
                self.assertIn(f"issue-body-9-{issue}.md", out.getvalue())
                self.assertIn(f"comment-9-{issue}.md", out.getvalue())
            for issue, item in (("5", "1b"), ("6", "1b-0")):
                self.assertIn(f"- [x] {item}. ", (Path(tmp) / f"issue-body-9-{issue}.md").read_text("utf-8"))
                self.assertIn(f"作業リスト {item} は", (Path(tmp) / f"comment-9-{issue}.md").read_text("utf-8"))


if __name__ == "__main__":
    unittest.main()
