#!/usr/bin/env python3
"""`check_star_point.py` の test。基板ファイルの写しに導体を足し、検査が止めるかを確かめる。

使い方: `python3 -I hardware/universal-board/test_check_star_point.py`。標準ライブラリだけで動く。
"""

import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import check_star_point as csp  # noqa: E402

GND, ADC_SHUNT = "/GND", "/ADC-SHUNT"


def _segment(start, end, net_id, number):
    return (
        "\t(segment\n"
        f"\t\t(start {start[0]} {start[1]})\n"
        f"\t\t(end {end[0]} {end[1]})\n"
        "\t\t(width 0.5)\n"
        '\t\t(layer "B.Cu")\n'
        f"\t\t(net {net_id})\n"
        f'\t\t(uuid "00000000-0000-0000-0000-{number:012d}")\n'
        "\t)\n"
    )


class CheckStarPointTest(unittest.TestCase):
    def setUp(self):
        self.text = csp.PCB.read_text(encoding="utf-8")
        nets = dict((name, n) for n, name in csp.re.findall(r'^\t\(net (\d+) "([^"]*)"\)', self.text, csp.re.M))
        self.gnd, self.adc = nets[GND], nets[ADC_SHUNT]

    def _run(self, extra="", text=None):
        """写しの基板（既定は commit された基板）に `extra` の導体を足して検査し、(終了コード, stderr) を返す。"""
        text = self.text if text is None else text
        if extra:
            index = text.index("\t(segment")
            text = text[:index] + extra + text[index:]
        with tempfile.TemporaryDirectory() as directory:
            pcb = Path(directory) / "deskcat.kicad_pcb"
            pcb.write_text(text, encoding="utf-8")
            out, err = io.StringIO(), io.StringIO()
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
                code = csp.main(pcb)
        return code, err.getvalue()

    def test_committed_board_passes(self):
        code, err = self._run()
        self.assertEqual(code, 0, err)

    def test_gnd_conductor_onto_w1_is_rejected(self):
        # 指摘5の例：穴 (13,9) から (15,9) を通って W1 の穴 (15,10) まで /GND の導体を足す。
        # 各 net の図はそれぞれ規則を満たすので、違う net の接触を見ないと通る（直す前は OK だった）。
        h13_9, h15_9, w1 = csp.hole_mm(13, 9), csp.hole_mm(15, 9), csp.hole_mm(15, 10)
        extra = _segment(h13_9, h15_9, self.gnd, 1) + _segment(h15_9, w1, self.gnd, 2)
        code, err = self._run(extra)
        self.assertEqual(code, 1)
        self.assertIn("W1 の足 1", err)
        self.assertIn(f"{GND} の導体", err)

    def test_crossing_conductors_of_different_nets_are_rejected(self):
        # /ADC-SHUNT の導体（W1 から R20 の足1 へ、列 15 を縦に通る）を、/GND の導体が横切る。
        # 交わる点 (15,11) は pad ではなく、どちらの導体の端でもない。
        extra = _segment(csp.hole_mm(14, 11), csp.hole_mm(16, 11), self.gnd, 3)
        code, err = self._run(extra)
        self.assertEqual(code, 1)
        self.assertIn("が触れている", err)

    def _with_second_w1_pad(self, hole):
        """W1 に、同じ番号 "1"・同じ net（/ADC-SHUNT）の足をもう1つ、穴 `hole`（列, 行）に足した写しの本文。

        KiCad では同じ番号の足が複数あってよい（4本足のスイッチ、取付穴など）。
        """
        footprint = next(fp for fp in csp.blocks(self.text, "footprint ") if '(property "Reference" "W1"' in fp)
        pad = next(csp.blocks(footprint, "pad "))
        origin = csp.hole_mm(15, 10)  # W1 の位置（回転なし）
        x, y = csp.hole_mm(*hole)
        moved = pad.replace("(at 0 0)", f"(at {round(x - origin[0], 3)} {round(y - origin[1], 3)})", 1)
        self.assertNotEqual(moved, pad)
        return self.text.replace(footprint, footprint.replace(pad, pad + "\n\t\t" + moved, 1), 1)

    def test_second_pad_with_same_number_is_checked_where_it_is(self):
        # 2つ目の足を /GND の導体（列 21 を縦に通る）の上に置く。足を番号で1つに縮めると、この接触を見逃す
        code, err = self._run(text=self._with_second_w1_pad((21, 10)))
        self.assertEqual(code, 1)
        self.assertIn(f"{GND} の導体が W1 の足 1（net {ADC_SHUNT}）の上を通る", err)

    def test_second_pad_with_same_number_off_conductors_passes(self):
        # 同じ番号の足があること自体は止めない。導体に触れない所なら、規則は満たされたまま
        code, err = self._run(text=self._with_second_w1_pad((2, 1)))
        self.assertEqual(code, 0, err)


class TouchesTest(unittest.TestCase):
    def test_crossing(self):
        self.assertTrue(csp._touches((0, 0), (2, 2), (0, 2), (2, 0)))

    def test_endpoint_on_segment(self):
        self.assertTrue(csp._touches((0, 0), (2, 0), (1, 0), (1, 5)))

    def test_collinear_overlap(self):
        self.assertTrue(csp._touches((0, 0), (2, 0), (1, 0), (3, 0)))

    def test_point_on_segment(self):
        self.assertTrue(csp._touches((1, 0), (1, 0), (0, 0), (2, 0)))

    def test_apart(self):
        self.assertFalse(csp._touches((0, 0), (2, 0), (0, 1), (2, 1)))
        self.assertFalse(csp._touches((0, 0), (2, 0), (3, 0), (4, 0)))
        self.assertFalse(csp._touches((0, 0), (1, 1), (2, 0), (3, -1)))


if __name__ == "__main__":
    unittest.main()
