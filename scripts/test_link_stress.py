#!/usr/bin/env python3
"""`link_stress.py`の回帰test。多くは port を開かず、送る byte 列の性質だけを確かめる（Issue #24）。

`OpenPortLockTest`だけは擬似端末を開き、port の排他の lock を確かめる。
"""

import contextlib
import io
import json
import subprocess
import sys
import unittest
from pathlib import Path
from unittest import mock

SCRIPTS = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPTS))

import link_stress as ls  # noqa: E402


class LinkStressTest(unittest.TestCase):
    def test_corpus_is_every_invalid_fixture_case(self):
        lines = ls.corpus_lines()
        self.assertEqual(len(lines), len(ls.load_cases("invalid.json")))
        for line in lines:
            self.assertTrue(line.endswith(b"\n"))
            self.assertEqual(line.count(b"\n"), 1)

    def test_noise_is_deterministic_invalid_utf8_without_inner_newline(self):
        a, b = ls.noise_lines(50), ls.noise_lines(50)
        self.assertEqual(a, b)
        for line in a:
            self.assertEqual(line[0], 0xFF)
            self.assertEqual(line.count(b"\n"), 1)
            self.assertLessEqual(len(line), ls.MAX_LINE_BYTES)
            with self.assertRaises(UnicodeDecodeError):
                line.decode("utf-8")

    def test_oversize_lines_exceed_the_limit(self):
        for line in ls.oversize_lines(20):
            self.assertGreater(len(line), ls.MAX_LINE_BYTES)
            self.assertEqual(line.count(b"\n"), 1)

    def test_flood_lines_are_valid_get_status_with_distinct_ids(self):
        lines = ls.build_payload("flood", 30, 24_000_001)
        ids = set()
        for line in lines:
            obj = json.loads(line)
            self.assertEqual(obj["type"], "get_status")
            self.assertEqual(obj["sid"], 24_000_001)
            ids.add(obj["id"])
            self.assertLess(len(line), ls.MAX_LINE_BYTES)
        self.assertEqual(len(ids), 30)

    def test_hello_uses_the_given_sid(self):
        obj = json.loads(ls.hello_line(777))
        self.assertEqual((obj["type"], obj["sid"], obj["id"]), ("hello", 777, 1))

    def test_newline_free_mode_ends_with_one_newline(self):
        data = b"".join(ls.build_payload("newline-free", 3, 1))
        self.assertEqual(data.count(b"\n"), 1)
        self.assertTrue(data.endswith(b"\n"))

    def test_dump_runs_without_a_port(self):
        for mode in ls.MODES:
            out = subprocess.run(
                [sys.executable, str(SCRIPTS / "link_stress.py"), "--mode", mode, "--count", "3", "--dump"],
                capture_output=True,
                check=False,
            )
            self.assertEqual(out.returncode, 0, mode)
            self.assertTrue(out.stdout.startswith(b'{"v":1'), mode)

    def test_port_and_baud_are_required_without_dump(self):
        out = subprocess.run(
            [sys.executable, str(SCRIPTS / "link_stress.py"), "--mode", "corpus"],
            capture_output=True,
            check=False,
        )
        self.assertEqual(out.returncode, 2)

    def _dump(self, mode, count):
        return subprocess.run(
            [sys.executable, str(SCRIPTS / "link_stress.py"), "--mode", mode, "--count", str(count), "--dump"],
            capture_output=True,
            check=False,
        )

    def _accepted(self, mode, count):
        """引数の検査だけを通す。`run` を差し替えるので、payload は作らず、port も開かない。"""
        argv = ["--mode", mode, "--count", str(count), "--dump"]
        with mock.patch.object(ls, "run", return_value=0) as run, \
                contextlib.redirect_stderr(io.StringIO()):
            try:
                ls.main(argv)
            except SystemExit as error:
                self.assertEqual(error.code, 2, (mode, count))
                self.assertFalse(run.called)
                return False
        self.assertTrue(run.called)
        return True

    def test_negative_count_is_rejected(self):
        # 負の数では stress の入力が無いまま recovered=yes を出しうる
        for mode in ls.MODES:
            out = self._dump(mode, -1)
            self.assertEqual(out.returncode, 2, mode)
            self.assertEqual(out.stdout, b"", mode)

    def test_zero_count_is_rejected_where_count_is_the_stress(self):
        # count が stress の量になる mode では 0 も拒む。flood の 0 は確認だけを送り直す使い方（runbook）があるので通す
        for mode in ("noise", "oversize", "newline-free"):
            self.assertFalse(self._accepted(mode, 0), mode)
            self.assertTrue(self._accepted(mode, 1), mode)
        self.assertTrue(self._accepted("flood", 0))
        self.assertTrue(self._accepted("corpus", 0))

    def test_flood_count_that_reaches_probe_id_is_rejected(self):
        # flood の id（100 から）が確認の PROBE_ID に届く数は拒む。境目の両側を見る
        # 上限の式は flood の id が 100 から始まることに拠るので、そこも確かめる
        self.assertEqual([json.loads(line)["id"] for line in ls.build_payload("flood", 3, 1)], [100, 101, 102])
        limit = ls.PROBE_ID - 100
        self.assertTrue(self._accepted("flood", limit))
        self.assertFalse(self._accepted("flood", limit + 1))
        self.assertTrue(self._accepted("noise", limit + 1))


class OpenPortLockTest(unittest.TestCase):
    """`open_port` が `deskcatd` と同じ排他の lock を取ることを、擬似端末で確かめる。"""

    def setUp(self):
        import os
        import pty

        self.os = os
        self.master, self.slave = pty.openpty()
        self.path = os.ttyname(self.slave)

    def tearDown(self):
        self.os.close(self.master)
        self.os.close(self.slave)

    def test_a_locked_port_ends_with_the_lock_exit_code(self):
        import fcntl

        holder = self.os.open(self.path, self.os.O_RDWR | self.os.O_NOCTTY)
        try:
            fcntl.flock(holder, fcntl.LOCK_EX | fcntl.LOCK_NB)
            with contextlib.redirect_stderr(io.StringIO()):
                with self.assertRaises(SystemExit) as raised:
                    ls.open_port(self.path, 115200)
            self.assertEqual(raised.exception.code, ls.PORT_LOCKED_EXIT)
            self.assertNotEqual(ls.PORT_LOCKED_EXIT, 1, "回復の失敗と同じ code にしない")
        finally:
            self.os.close(holder)

    def test_an_opened_port_holds_the_lock(self):
        import fcntl

        fd = ls.open_port(self.path, 115200)
        try:
            other = self.os.open(self.path, self.os.O_RDWR | self.os.O_NOCTTY)
            try:
                with self.assertRaises(BlockingIOError):
                    fcntl.flock(other, fcntl.LOCK_EX | fcntl.LOCK_NB)
            finally:
                self.os.close(other)
        finally:
            self.os.close(fd)


if __name__ == "__main__":
    unittest.main()
