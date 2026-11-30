#!/usr/bin/env python3
"""`scripts/precommit_lint.py` の test（#814 の作業リストの6）。

本物の ruff と cargo は使わない。PATH には git と、呼ばれたら引数と dir を記録する偽の道具だけを
置く。CI の runner には本物の cargo があるので、PATH をそのまま継ぐと「道具が無い」場合を作れない。
"""

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent / "precommit_lint.py"
GIT = shutil.which("git")


class PrecommitLintTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        base = Path(self.temp.name)
        self.repo = base / "repo"
        self.bin = base / "bin"
        self.log = base / "calls.log"
        self.repo.mkdir()
        self.bin.mkdir()
        os.symlink(GIT, self.bin / "git")
        self._git("init", "-q")
        self._git("config", "user.email", "test@example.invalid")
        self._git("config", "user.name", "test")

    def tearDown(self):
        self.temp.cleanup()

    def _git(self, *args):
        subprocess.run([GIT, *args], cwd=self.repo, check=True, capture_output=True)

    def _stage(self, *paths):
        for path in paths:
            target = self.repo / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text("x = 1\n", encoding="utf-8")
        self._git("add", *paths)

    def _tool(self, name, code=0):
        """呼ばれたら名前・dir・引数を1行で記録し、`code` で終わる偽の道具を置く。"""
        script = self.bin / name
        script.write_text(
            "#!/bin/sh\n"
            f"printf '%s|%s|%s\\n' '{name}' \"$(pwd)\" \"$*\" >> '{self.log}'\n"
            f"exit {code}\n",
            encoding="utf-8",
        )
        script.chmod(0o755)

    def _cargo(self, code=0, version_code=0, locate=None):
        """偽の cargo。`fmt --version` は `version_code` で終わり、記録しない。

        `locate-project` は `locate`（未指定なら、その dir の `Cargo.toml`）を出し、記録しない。
        それ以外の呼び出しは記録し、`code` で終わる。
        """
        located = f"printf '%s\\n' '{locate}'" if locate else "printf '%s/Cargo.toml\\n' \"$(pwd)\""
        script = self.bin / "cargo"
        script.write_text(
            "#!/bin/sh\n"
            f"if [ \"$*\" = 'fmt --version' ]; then exit {version_code}; fi\n"
            f"if [ \"$1\" = 'locate-project' ]; then {located}; exit 0; fi\n"
            f"printf '%s|%s|%s\\n' 'cargo' \"$(pwd)\" \"$*\" >> '{self.log}'\n"
            f"exit {code}\n",
            encoding="utf-8",
        )
        script.chmod(0o755)

    def _run(self):
        result = subprocess.run(
            [sys.executable, str(SCRIPT)], cwd=self.repo, capture_output=True, text=True,
            env={"PATH": str(self.bin), "HOME": self.temp.name},
        )
        calls = self.log.read_text(encoding="utf-8").splitlines() if self.log.exists() else []
        return result.returncode, result.stderr, calls

    def test_nothing_staged_runs_nothing(self):
        self._tool("ruff")
        self._tool("cargo")
        code, _, calls = self._run()
        self.assertEqual(code, 0)
        self.assertEqual(calls, [])

    def test_missing_tools_are_skipped_with_a_notice(self):
        self._stage("a.py", "src/lib.rs")
        code, stderr, calls = self._run()
        self.assertEqual(code, 0)
        self.assertEqual(calls, [])
        self.assertIn("ruff が無い", stderr)
        self.assertIn("cargo が無い", stderr)

    def test_ruff_checks_only_staged_python_files(self):
        self._tool("ruff")
        self._stage("a.py", "notes.md", "pkg/b.py")
        code, _, calls = self._run()
        self.assertEqual(code, 0)
        self.assertEqual(len(calls), 1)
        name, directory, args = calls[0].split("|")
        self.assertEqual(name, "ruff")
        self.assertEqual(Path(directory).resolve(), self.repo.resolve())
        self.assertEqual(args, "check --isolated --select E4,E7,E9,F --force-exclude -- a.py pkg/b.py")

    def test_ruff_failure_only_warns(self):
        self._tool("ruff", code=1)
        self._stage("a.py")
        code, stderr, _ = self._run()
        self.assertEqual(code, 0)
        self.assertIn("警告", stderr)

    def test_cargo_fmt_runs_once_per_workspace(self):
        self._cargo()
        self._stage("crates/x/src/lib.rs", "apps/y/main.rs", "firmware/esp32/src/main.rs")
        code, _, calls = self._run()
        self.assertEqual(code, 0)
        directories = sorted(Path(call.split("|")[1]).resolve() for call in calls)
        self.assertEqual(directories, sorted([self.repo.resolve(), (self.repo / "firmware/esp32").resolve()]))
        for call in calls:
            self.assertEqual(call.split("|")[2], "fmt --all -- --check")

    def test_cargo_fmt_failure_only_warns_and_names_the_workspace(self):
        self._cargo(code=1)
        self._stage("firmware/esp32/src/main.rs")
        code, stderr, _ = self._run()
        self.assertEqual(code, 0)
        self.assertIn("警告", stderr)
        self.assertIn("firmware/esp32", stderr)

    def test_cargo_fmt_that_cannot_start_is_skipped_with_a_notice(self):
        self._cargo(code=1, version_code=1)
        self._stage("firmware/esp32/src/main.rs")
        code, stderr, calls = self._run()
        self.assertEqual(code, 0)
        self.assertEqual(calls, [])
        self.assertIn("firmware/esp32 では cargo fmt を起動できない", stderr)

    def test_workspace_resolved_elsewhere_is_skipped_with_a_notice(self):
        # worktree の下で、firmware の cargo が上位の workspace を拾った場合。
        self._cargo(code=1, locate="/elsewhere/Cargo.toml")
        self._stage("firmware/esp32/src/main.rs")
        code, stderr, calls = self._run()
        self.assertEqual(code, 0)
        self.assertEqual(calls, [])
        self.assertIn("workspace の root と読まない", stderr)

    def _broken(self, name):
        """PATH にあるが起動できない道具。shebang が無い interpreter を指す。"""
        script = self.bin / name
        script.write_text("#!/nonexistent/interpreter\n", encoding="utf-8")
        script.chmod(0o755)

    def test_ruff_that_cannot_start_is_skipped_with_a_notice(self):
        # #858 の CodeRabbit の指摘。起動の OSError で commit を止めない。
        self._broken("ruff")
        self._stage("a.py")
        code, stderr, _ = self._run()
        self.assertEqual(code, 0, stderr)
        self.assertIn("ruff を起動できない", stderr)
        self.assertNotIn("Traceback", stderr)

    def test_cargo_that_cannot_start_is_skipped_with_a_notice(self):
        self._broken("cargo")
        self._stage("src/lib.rs")
        code, stderr, _ = self._run()
        self.assertEqual(code, 0, stderr)
        self.assertIn("cargo を起動できない", stderr)
        self.assertNotIn("Traceback", stderr)

    def test_deleted_files_are_not_checked(self):
        self._stage("a.py")
        self._git("commit", "-q", "-m", "x")
        self._git("rm", "-q", "a.py")
        self._tool("ruff")
        code, _, calls = self._run()
        self.assertEqual(code, 0)
        self.assertEqual(calls, [])


if __name__ == "__main__":
    unittest.main()
