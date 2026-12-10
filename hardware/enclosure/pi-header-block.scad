// Pi の 40 pin header の押さえ（#829）。寸法は params.scad の「Pi の 40 pin header の押さえ」の節。
// 座標は箱の中（params.scad）。刷るときは上の面を下にする（STL もこの向きで出す）。
//
// 出力：
//   openscad -D 'PART="block"' -o pi-header-block.stl pi-header-block.scad
//   openscad -D 'PART="test"'  -o pi-header-block-test.stl pi-header-block.scad
include <params.scad>

PART = "block";
$fn = 24;

E = 0.01;
FIT_MAX = max(HDR_FIT_STEPS);
// 外形は固定する。壁の側（+x）と pin 1 の端（+y）は、樹脂の外形から HDR_BLK_WALL。段の幅は、内側（−x）と
// pin 39 の端（−y）へ足し、外形もそちらへ FIT_MAX だけ広げる（いちばんゆるい段で壁が HDR_BLK_WALL）
X1 = HDR_BASE.x / 2 + HDR_BLK_WALL;
Y1 = HDR_BASE.y / 2 + HDR_BLK_WALL;
X0 = -X1 - FIT_MAX;
Y0 = -Y1 - FIT_MAX;
function in_list(n, l) = len([for (m = l) if (m == n) m]) > 0;
function on_step(v, l) = len([for (s = l) if (abs(s - v) < 1e-6) s]) == 1;
assert(on_step(HDR_FIT, HDR_FIT_STEPS), str("HDR_FIT が段に無い：", HDR_FIT));
// 口の穴と、隣の pin の逃げのあいだの壁（いちばんゆるい段で）
assert(HDR_PITCH / 2 - HDR_BLK_CLEAR_D / 2 - FIT_MAX / 2 >= HDR_BLK_INNER_MIN, "口の穴と pin の逃げのあいだの壁が薄い");

// 縁の内のりと口の穴は、+x・+y の面を名目の位置に置き、段の幅 f を −x・−y へ足す。pin の逃げは f / 2 だけ同じ向きへ寄せる
module base2d(f) { translate([-HDR_BASE.x / 2 - f, -HDR_BASE.y / 2 - f]) square([HDR_BASE.x + f, HDR_BASE.y + f]); }
module hsg2d(f) { for (n = HDR_USED) translate([hdr_x(n) - HDR_PITCH / 2 - f, hdr_y(n) - HDR_PITCH / 2 - f]) square(HDR_PITCH + f); }
module clear2d(f) { for (n = [1 : 40]) if (!in_list(n, HDR_USED)) translate([hdr_x(n) - f / 2, hdr_y(n) - f / 2]) circle(d = HDR_BLK_CLEAR_D); }

module block(f = HDR_FIT) {
    difference() {
        translate([X0, Y0, -HDR_BLK_SKIRT]) cube([X1 - X0, Y1 - Y0, HDR_BLK_SKIRT + HDR_BLK_PLATE]);
        translate([0, 0, -HDR_BLK_SKIRT - E]) linear_extrude(HDR_BLK_SKIRT + E) base2d(f);
        translate([0, 0, -E]) linear_extrude(HDR_BLK_PLATE + 2 * E) { hsg2d(f); clear2d(f); }
    }
}

// 試しの部品：箱の pin 39 の端の切れ端。縁と口の穴に、同じ段を当てる。段の番号（1 から。1 がいちばんきつい）は、
// 内側（−x）の上の角の切り欠きの数で見分ける
SLICE_Y1 = hdr_y(33) + HDR_PITCH / 2;
NOTCH = [0.6, 0.8, 1.3];   // 切り欠きの深さ（x）、幅（y）、並べる間隔
NOTCH_Y0 = hdr_y(39) + HDR_PITCH / 2 + NOTCH[2] / 2;
assert(NOTCH_Y0 + (len(HDR_FIT_STEPS) - 1) * NOTCH[2] + NOTCH[1] <= SLICE_Y1 - NOTCH[1] / 2, "切り欠きが切れ端に収まらない");
assert(-HDR_PITCH / 2 - HDR_BLK_CLEAR_D / 2 - FIT_MAX / 2 - (X0 + NOTCH[0]) >= HDR_BLK_WALL, "切り欠きの奥の壁が薄い");
module slice(f, i) {
    difference() {
        intersection() {
            block(f);
            translate([X0 - 1, Y0 - 1, -HDR_BLK_SKIRT - 1]) cube([X1 - X0 + 2, SLICE_Y1 - Y0 + 1, HDR_BLK_SKIRT + HDR_BLK_PLATE + 2]);
        }
        for (k = [0 : i - 1]) translate([X0 - E, NOTCH_Y0 + k * NOTCH[2], -E]) cube([NOTCH[0] + E, NOTCH[1], HDR_BLK_PLATE + 2 * E]);
    }
}

// 刷る向きへの変換：x 軸まわりに 180° 回す（鏡に映さない）。上の面（z ＝ HDR_BLK_PLATE）がベッド（z ＝ 0）へ移る
PRINT_M = [[1, 0, 0, 0], [0, -1, 0, 0], [0, 0, -1, HDR_BLK_PLATE], [0, 0, 0, 1]];
module tests() {
    for (i = [0 : len(HDR_FIT_STEPS) - 1])
        translate([i * (X1 - X0 + 2), 0, 0]) multmatrix(PRINT_M) translate([0, -(SLICE_Y1 + Y0) / 2, 0]) slice(HDR_FIT_STEPS[i], i + 1);
}

if (PART == "block") multmatrix(PRINT_M) block();
else if (PART == "test") tests();
else if (PART == "view") block();
