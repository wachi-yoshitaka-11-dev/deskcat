#!/usr/bin/env python3
"""`check_markdown_size.py` の test。一時の repository で、増える・同じ・減るを確かめる。"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent / "check_markdown_size.py"


class MarkdownSize(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.git("init", "-q", "-b", "base")
        self.commit({"a.md": "あいう\n", "docs/い.md": "えお\n", "code.py": "x\n"})
        self.git("switch", "-q", "-c", "head")

    def git(self, *args):
        subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false",
                        "-c", "core.hooksPath=/dev/null", *args], cwd=self.root, check=True,
                       stdout=subprocess.DEVNULL)

    def commit(self, files):
        for name, text in files.items():
            path = self.root / name
            path.parent.mkdir(exist_ok=True)
            path.write_text(text, encoding="utf-8", errors="surrogateescape")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "t")

    def check(self, code, output):
        """CI の checkout と同じく、head を base へ merge した結果の commit で走らせる。"""
        self.git("switch", "-q", "--detach", "base")
        self.git("merge", "-q", "--no-ff", "-m", "merge", "head")
        result = subprocess.run([sys.executable, str(SCRIPT), "--base", "HEAD^1", "--head", "HEAD"],
                                cwd=self.root, capture_output=True, text=True)
        self.assertEqual((result.returncode, result.stdout), (code, output), result.stderr)

    def test_increase_fails(self):
        self.commit({"docs/new.md": "か"})
        self.check(1, "BEFORE=7 AFTER=8 DIFF=+1\n")

    def test_same_passes(self):
        """別の file で同じ量を消せば通る。`.md` でない file は数えない。"""
        self.commit({"a.md": "あ\n", "docs/い.md": "えおかき\n", "code.py": "x = 1\n"})
        self.check(0, "BEFORE=7 AFTER=7 DIFF=+0\n")

    def test_decrease_passes_after_base_decreased(self):
        """分かれた後に base が減っても、この Pull Request の分だけを数える。"""
        self.commit({"a.md": "あい\n"})
        self.git("switch", "-q", "base")
        self.commit({"docs/い.md": ""})
        self.check(0, "BEFORE=4 AFTER=3 DIFF=-1\n")

    def test_stacked_increase_fails(self):
        """下の Pull Request が squash で base に入った後、その削除を、この Pull Request の削除に数えない。"""
        self.commit({"a.md": "\n"})
        self.git("switch", "-q", "base")
        self.git("merge", "-q", "--squash", "head")
        self.git("commit", "-q", "-m", "squash")
        self.git("switch", "-q", "head")
        self.commit({"docs/new.md": "かき"})
        self.check(1, "BEFORE=4 AFTER=6 DIFF=+2\n")

    def test_bytes_that_are_not_utf8_are_not_counted(self):
        """`wc -m` と同じく、UTF-8 で読めない byte は数えない。"""
        self.commit({"docs/new.md": os.fsdecode(b"a\xffb\n")})
        self.check(1, "BEFORE=7 AFTER=10 DIFF=+3\n")

    def test_file_name_that_is_not_utf8_is_counted(self):
        self.commit({os.fsdecode(b"docs/\xff.md"): "か"})
        self.check(1, "BEFORE=7 AFTER=8 DIFF=+1\n")

    def test_submodule_is_not_counted(self):
        """名前が `.md` で終わっても、submodule は file ではない。"""
        self.git("update-index", "--add", "--cacheinfo", f"160000,{'1' * 40},docs/sub.md")
        self.git("commit", "-q", "-m", "t")
        self.check(0, "BEFORE=7 AFTER=7 DIFF=+0\n")


if __name__ == "__main__":
    unittest.main()
