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
        # 各 net の図はそれぞれ規則を満たすので、違う net の接触を見ないと通る。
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

    def _route(self, *holes):
        """穴（列, 行）を順に結ぶ /GND の導体。"""
        return "".join(_segment(csp.hole_mm(*a), csp.hole_mm(*b), self.gnd, 100 + i)
                       for i, (a, b) in enumerate(zip(holes, holes[1:])))

    def _without_j7_conductor(self):
        """J7− (3,4) から R18 の導体 (6,4) までの導体を外した写しの本文。"""
        row = {csp.hole_mm(c, 4) for c in range(3, 7)}
        text = self.text
        for seg in list(csp.blocks(self.text, "segment")):
            ends = [tuple(float(v) for v in csp.re.search(rf"\({k} ([-\d.]+) ([-\d.]+)\)", seg).groups()) for k in ("start", "end")]
            if set(ends) <= row:
                text = text.replace("\t" + seg + "\n", "", 1)
        self.assertNotEqual(text, self.text)
        return text

    def test_j7_onto_j5_hole_is_rejected(self):
        # B と J5− の間が切れると、servo の戻りが X5・X3・Pi を通って流れる形
        route = self._route((3, 4), (1, 4), (1, 12), (2, 12))
        code, err = self._run(route, self._without_j7_conductor())
        self.assertEqual(code, 1)
        self.assertIn("J7− の導体が、B の穴でなく", err)

    def test_j7_onto_both_b_and_j5_is_rejected(self):
        # B への導体を残したまま、J5− の穴へもつなぐ
        code, err = self._run(self._route((3, 4), (1, 4), (1, 12), (2, 12)))
        self.assertEqual(code, 1)
        self.assertIn("J7− の導体が、B の穴でなく", err)

    def test_j7_sharing_with_capacitor_return_is_rejected(self):
        route = self._route((3, 4), (1, 4), (1, 14), (4, 14))
        code, err = self._run(route, self._without_j7_conductor())
        self.assertEqual(code, 1)
        self.assertIn("J7− と C1− の導体が、B の手前でつながっている", err)

    def test_capacitor_return_onto_node_midpoint_is_rejected(self):
        code, err = self._run(self._route((4, 14), (3, 14), (3, 12)))
        self.assertEqual(code, 1)
        self.assertIn("C1− の導体が、B の穴でなく", err)

    def _with_second_pad(self, ref, num, hole):
        """部品 `ref` に、番号 `num` の足と同じ net の足をもう1つ、穴 `hole`（列, 行）に足した写しの本文。

        KiCad では同じ番号の足が複数あってよい（4本足のスイッチ、取付穴など）。
        """
        footprint = next(fp for fp in csp.blocks(self.text, "footprint ") if f'(property "Reference" "{ref}"' in fp)
        at = csp.re.search(r"\n\t\t\(at ([-\d.]+) ([-\d.]+)( [-\d.]+)?\)", footprint)
        self.assertIsNone(at.group(3), f"{ref} は回転していない前提")
        pad = next(b for b in csp.blocks(footprint, "pad ") if b.startswith(f'(pad "{num}"'))
        x, y = csp.hole_mm(*hole)
        moved = csp.re.sub(r"\(at [-\d.]+ [-\d.]+\)",
                           f"(at {round(x - float(at.group(1)), 3)} {round(y - float(at.group(2)), 3)})", pad, count=1)
        self.assertNotEqual(moved, pad)
        return self.text.replace(footprint, footprint.replace(pad, pad + "\n\t\t" + moved, 1), 1)

    def _net_of(self, ref, num):
        footprint = next(fp for fp in csp.blocks(self.text, "footprint ") if f'(property "Reference" "{ref}"' in fp)
        pad = next(b for b in csp.blocks(footprint, "pad ") if b.startswith(f'(pad "{num}"'))
        return csp.re.search(r'\(net \d+ "([^"]*)"\)', pad).group(1)

    def test_second_pad_with_same_number_is_checked_where_it_is(self):
        # 規則が名前で引かない足（J7 の +）の2つ目を、/GND の導体（列 21 を縦に通る）の上に置く。
        # 足を番号で1つに縮めると、この接触を見逃す
        code, err = self._run(text=self._with_second_pad("J7", "+", (21, 10)))
        self.assertEqual(code, 1)
        self.assertIn(f"{GND} の導体が J7 の足 +（net {self._net_of('J7', '+')}）の上を通る", err)

    def test_second_pad_with_same_number_off_conductors_passes(self):
        # 規則が名前で引かない足なら、同じ番号の足があること自体は止めない
        code, err = self._run(text=self._with_second_pad("J7", "+", (2, 1)))
        self.assertEqual(code, 0, err)

    def test_second_pad_of_a_named_terminal_is_rejected(self):
        # J7−（Pi の GND）の2つ目の足。同じ net なので規則6は通り、規則4は最初の足しか見ないので、
        # 2つ目の足が J8 の枝につながっても見逃す。名前で引く足は1つだけであることを規則7で止める
        for ref, num in (("J7", "-"), ("W1", "1")):
            code, err = self._run(text=self._with_second_pad(ref, num, (2, 1)))
            self.assertEqual(code, 1, (ref, num))
            self.assertIn(f"{ref} の足 {num} が 2 つある", err)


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
