// Pi の 40 pin header の押さえ（#829）。寸法は params.scad の「Pi の 40 pin header の押さえ」の節。
// header の樹脂の上に載る1つのブロック。使わない pin を穴でつかみ、差し込み口（X1〜X3）は窪みに入れて、
// 窪みの天井で口の浮きを止める。窪みとのあいだの壁が刷れない薄さになる所は、壁を抜いて窪みを横へ開く。
// 座標はブロックの中（params.scad）。刷るときは天井を下にする（STL もこの向きで出す）。
//
// 出力：
//   openscad -D 'PART="block"' -o pi-header-block.stl pi-header-block.scad
//   openscad -D 'PART="test"'  -o pi-header-block-test.stl pi-header-block.scad
// 試しの部品の番号は字体 Liberation Sans Bold で刻む（線とすき間はこの字体で確かめた）。無い端末では試しの部品を出し直さない
include <params.scad>

PART = "block";
$fn = 24;

E = 0.01;
BLK_H = HDR_BLK_POCKET_H + HDR_BLK_CEIL;
hx = HDR_BASE.x / 2 + HDR_BLK_OVER;
hy = HDR_BASE.y / 2 + HDR_BLK_OVER;
function in_list(n, l) = len([for (m = l) if (m == n) m]) > 0;
GRIP = [for (n = [1 : 40]) if (!in_list(n, HDR_USED) && !in_list(n, HDR_DROP)) n];

// 選んだ値が段のどれかであること
function on_step(v, l) = len([for (s = l) if (abs(s - v) < 1e-6) s]) == 1;
assert(on_step(HDR_HOLE_D, HDR_HOLE_STEPS), str("HDR_HOLE_D が段に無い：", HDR_HOLE_D));
assert(on_step(HDR_POCKET_W, HDR_POCKET_STEPS), str("HDR_POCKET_W が段に無い：", HDR_POCKET_W));
assert(on_step(HDR_SLOT_W, HDR_SLOT_STEPS), str("HDR_SLOT_W が段に無い：", HDR_SLOT_W));
// 口がいちばん浮いても、pin が口の中に HDR_PIN_KEEP 以上残る
LIFT_MAX = HDR_BLK_POCKET_H + HDR_BLK_PRINT_TOL - HSG_L[0];
assert(HDR_HSG_PIN_IN - LIFT_MAX >= HDR_PIN_KEEP, str("口の浮きが大きすぎる：", LIFT_MAX));
// 窪みは口の長さの上限より深い（ブロックが口を押し下げない）
assert(HDR_BLK_POCKET_H - HDR_BLK_PRINT_TOL >= HSG_L[1], "窪みが口の長さの上限より浅い");
// 穴は pin の先より深い
assert(HDR_BLK_HOLE_H >= HDR_PIN_GRIP[1] + HDR_BLK_PRINT_TOL, "pin の穴が浅い");
// 溝の段は線の外径の上限をはさむ（線が手で押さずに入るいちばん細い段を試しで選ぶ）
assert(HDR_SLOT_STEPS[0] < HSG_WIRE_D && HSG_WIRE_D <= HDR_SLOT_STEPS[len(HDR_SLOT_STEPS) - 1], "溝の段が線の外径の上限をはさまない");
// 天井は口の片側だけにかかる。ブロックが穴の遊びぶんずれても、口（幅の下限）の縁に HDR_HSG_LEDGE_MIN 以上かかる
assert(HDR_SLOT_W <= HDR_SLOT_USE_MAX, str("溝の幅 ", HDR_SLOT_W, " は、使える上限 ", HDR_SLOT_USE_MAX, " を超える"));
assert(HDR_PIN_PLAY >= (max(HDR_HOLE_STEPS) - HDR_PIN_W) / 2 - 1e-9, "HDR_PIN_PLAY が穴の段の上限に合わない");
assert(len(GRIP) == 29, str("つかむ pin の数：", len(GRIP)));

// 空洞の部品1つ：[x0, x1, y0, y1]（窪みと、つかまない pin の逃げ）
function feat(n) = let(w = in_list(n, HDR_USED) ? HDR_POCKET_W : HDR_BLK_CLEAR_D)
    [hdr_x(n) - w / 2, hdr_x(n) + w / 2, hdr_y(n) - w / 2, hdr_y(n) + w / 2];
CAV = [for (n = concat(HDR_USED, HDR_DROP)) n];
// 空洞の断面。窪み・逃げの四角と、外形の外の枠を合わせ、あいだに残る 2 × HDR_BLK_WALL_MIN より細い肉を埋める
// （閉じる操作：外へ広げてから同じだけ縮める）。薄い壁は抜けて窪みが横へ開き、天井から下がる細い柱も残らない
module cavity2d() {
    intersection() {
        offset(r = -HDR_BLK_WALL_MIN) offset(r = HDR_BLK_WALL_MIN) union() {
            for (n = CAV) let(r = feat(n)) translate([r[0], r[2]]) square([r[1] - r[0], r[3] - r[2]]);
            difference() { square([2 * hx + 8, 2 * hy + 8], center = true); square([2 * hx, 2 * hy], center = true); }
        }
        square([2 * hx + 2, 2 * hy + 2], center = true);
    }
}
// 天井の溝の断面。口の真上から、窪みが開いた側（奇数の列は −x、偶数の列は +x）の外までの溝を、空洞と同じく
// 外形の外の枠と合わせて閉じる（溝どうし・溝と外形のあいだの 2 × HDR_BLK_WALL_MIN より細い天井を残さない）
module slot2d() {
    w = HDR_SLOT_W;
    intersection() {
        union() {
            offset(r = -HDR_BLK_WALL_MIN) offset(r = HDR_BLK_WALL_MIN) union() {
                for (n = HDR_USED) hull() for (x = [hdr_x(n), sign(hdr_x(n)) * (hx + 2)])
                    translate([x, hdr_y(n)]) circle(d = w);
                difference() { square([2 * hx + 8, 2 * hy + 8], center = true); square([2 * hx, 2 * hy], center = true); }
            }
        }
        square([2 * hx + 2, 2 * hy + 2], center = true);
    }
}
module cavity() { translate([0, 0, -E]) linear_extrude(HDR_BLK_POCKET_H + E) cavity2d(); }

module block() {
    difference() {
        translate([-hx, -hy, 0]) cube([2 * hx, 2 * hy, BLK_H]);
        cavity();
        for (n = GRIP) translate([hdr_x(n), hdr_y(n), -E]) cylinder(d = HDR_HOLE_D, h = HDR_BLK_HOLE_H + E);
        // 天井の溝
        translate([0, 0, HDR_BLK_POCKET_H - E]) linear_extrude(HDR_BLK_CEIL + 2 * E) slot2d();
    }
}

// 試しの部品。どれも刷る向きで出す（穴・筒・溝は上へ開く）。段の番号（1 から。1 がいちばん細い）を太字1字で刻む
// （ノズル 0.4 で字の線とすき間がつぶれない大きさ。値の数字は字が細くなるので刻まない）
TAB = 6;   // 窪み・溝の部品の、番号を刻む札の長さ
LABEL_SZ = 4;
module label2d(i) { text(str(i), size = LABEL_SZ, font = "Liberation Sans:style=Bold", halign = "center", valign = "center", $fn = 16); }
module label(i, z) { translate([0, 0, z]) linear_extrude(0.4 + E) label2d(i); }
// pin の穴：2 × 2 の 4 穴（ブロックと同じピッチ・深さ・外形からの幅。止まり穴）。header の上で隣の pin に当たらないよう、
// 外形は穴の組の中心から ±hx（ブロックと同じ）。番号は、穴の壁を薄くしないよう、閉じた端の面（ベッドの面）に裏返して刻む
module test_hole(d, i) {
    h = HDR_BLK_HOLE_H + HDR_TEST_T;
    difference() {
        translate([-hx, -hx, 0]) cube([2 * hx, 2 * hx, h]);
        for (i = [-1, 1], j = [-1, 1]) translate([i * HDR_PITCH / 2, j * HDR_PITCH / 2, HDR_TEST_T])
            cylinder(d = d, h = HDR_BLK_HOLE_H + E);
        translate([0, 0, -E]) linear_extrude(0.4 + E) mirror([1, 0, 0]) label2d(i);
    }
}
// 窪み：四角の筒（高さ 6、底は開く）。口を上から入れて確かめる
module test_pocket(w, i) {
    difference() {
        translate([-w / 2 - 1.2, -w / 2 - 1.2 - TAB, 0]) cube([w + 2.4, w + 2.4 + TAB, 6]);
        translate([-w / 2, -w / 2, -E]) cube([w, w, 6 + 2 * E]);
        translate([0, -w / 2 - 1.2 - TAB / 2, 0]) label(i, 6 - 0.4);
    }
}
// 溝：天井と同じ厚みの板に、+y の端まで開いた溝
module test_slot(w, i) {
    difference() {
        translate([-4, -4 - TAB, 0]) cube([8, 8 + TAB, HDR_TEST_T]);
        translate([-w / 2, 0, -E]) cube([w, 4 + E, HDR_TEST_T + 2 * E]);
        translate([0, -4 - TAB / 2, 0]) label(i, HDR_TEST_T - 0.4);
    }
}
module tests() {
    for (i = [0 : len(HDR_HOLE_STEPS) - 1]) translate([i * 9, 0, 0]) test_hole(HDR_HOLE_STEPS[i], i + 1);
    for (i = [0 : len(HDR_POCKET_STEPS) - 1]) translate([i * 9, 14, 0]) test_pocket(HDR_POCKET_STEPS[i], i + 1);
    for (i = [0 : len(HDR_SLOT_STEPS) - 1]) translate([i * 12, 34, 0]) test_slot(HDR_SLOT_STEPS[i], i + 1);
}

// 刷る向き：天井を下に
// 刷る向きへの変換：x 軸まわりに 180° 回す（鏡に映さない）。行列式が +1 であることで、鏡像でないことを見る
PRINT_M = [[1, 0, 0, 0], [0, -1, 0, 0], [0, 0, -1, BLK_H], [0, 0, 0, 1]];
function det3(m) = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
                 + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
assert(det3(PRINT_M) == 1, "刷る向きへの変換が鏡像になる");
if (PART == "block") multmatrix(PRINT_M) block();
else if (PART == "test") tests();
else if (PART == "view") block();
