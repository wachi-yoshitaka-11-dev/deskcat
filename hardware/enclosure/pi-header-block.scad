// Pi の 40 pin header の押さえ（#829）。寸法は params.scad の「Pi の 40 pin header の押さえ」の節。
// 座標は箱の中（params.scad）。刷るときは上の面を下にする（STL もこの向きで出す）。
//
// 出力：
//   openscad -D 'PART="block"' -o pi-header-block.stl pi-header-block.scad
//   openscad -D 'PART="test"'  -o pi-header-block-test.stl pi-header-block.scad
// 試しの部品の番号は字体 Liberation Sans Bold で刻む（線とすき間はこの字体で確かめた）。無い端末では試しの部品を出し直さない
include <params.scad>

PART = "block";
$fn = 24;

E = 0.01;
FIT_MAX = max(HDR_FIT_STEPS);
// 外形は、いちばんゆるい段でも壁が HDR_BLK_WALL_MIN を割らない大きさに固定する
hx = HDR_BASE.x / 2 + FIT_MAX / 2 + HDR_BLK_WALL_MIN;
hy = HDR_BASE.y / 2 + FIT_MAX / 2 + HDR_BLK_WALL_MIN;
TROUGH = HDR_PITCH + HDR_BLK_CLEAR_D;             // pin の逃げの幅（2列ぶん）
function in_list(n, l) = len([for (m = l) if (m == n) m]) > 0;
function on_step(v, l) = len([for (s = l) if (abs(s - v) < 1e-6) s]) == 1;
assert(on_step(HDR_FIT, HDR_FIT_STEPS), str("HDR_FIT が段に無い：", HDR_FIT));
// 壁の厚み（どれも、いちばんゆるい段で）
assert(hx - (HDR_PITCH / 2 + (HDR_PITCH + FIT_MAX) / 2) >= HDR_BLK_WALL_MIN - 1e-6, "口の穴の外の壁が薄い");
assert(hy - (hdr_y(1) + (HDR_PITCH + FIT_MAX) / 2) >= HDR_BLK_WALL_MIN - 1e-6, "口の穴の端の壁が薄い");
assert(hx - TROUGH / 2 >= HDR_BLK_WALL_MIN, "pin の逃げの外の壁が薄い");
assert(HDR_SLIT_W > HSG_WIRE_D, "切れ目が線より細い");
assert(HDR_BLK_HOLE_H < HDR_BLK_H - HDR_BLK_WALL_MIN, "口の穴が口を囲む高さが無い");
assert(HDR_BLK_H >= HSG_L[1], "箱が口の長さの上限より低い");
// 真上から下ろすとき（縁の下の端が口の上の端より上）、箱の上の面が、右の壁の爪の下の面より下にある
CLAW_GAP = (J5_ROUTE_Z[0] - USB_CLAW_T) - (PI_STANDOFF_H + HDR_PCB_T[1] + HDR_BASE_H[1] + HSG_L[1] + HDR_BLK_SKIRT + HDR_BLK_H);
assert(CLAW_GAP > 0, str("下ろす道で爪に当たる：", CLAW_GAP));

// 口の穴（幅 HDR_PITCH ＋ f）。隣り合う口はつながって1つの穴になる
module hsg2d(f) { for (n = HDR_USED) translate([hdr_x(n), hdr_y(n)]) square(HDR_PITCH + f, center = true); }
// 線を横から入れる切れ目。口の真上から壁の側（+x）の外まで。壁の側の列（偶数の pin）の口は、外の壁が切れ目のあいだに
// 細く残るので、穴の幅のまま外まで開く
module slit2d(f) {
    for (n = HDR_USED) let(w = hdr_x(n) > 0 ? HDR_PITCH + f : HDR_SLIT_W)
        translate([hdr_x(n), hdr_y(n) - w / 2]) square([hx + 1 - hdr_x(n), w]);
}

module block(f = HDR_FIT) {
    difference() {
        translate([-hx, -hy, -HDR_BLK_SKIRT]) cube([2 * hx, 2 * hy, HDR_BLK_SKIRT + HDR_BLK_H]);
        // 縁の内のり（樹脂が入る）
        translate([0, 0, -HDR_BLK_SKIRT - E]) linear_extrude(HDR_BLK_SKIRT + E)
            square([HDR_BASE.x + f, HDR_BASE.y + f], center = true);
        // pin の逃げ
        translate([0, 0, -E]) linear_extrude(HDR_BLK_HOLE_H + E) square([TROUGH, 19 * HDR_PITCH + HDR_BLK_CLEAR_D], center = true);
        // 口の穴と切れ目（下から上まで）
        translate([0, 0, -HDR_BLK_SKIRT - E]) linear_extrude(HDR_BLK_SKIRT + HDR_BLK_H + 2 * E) { hsg2d(f); slit2d(f); }
    }
}

// 試しの部品：箱の pin 39 の端の切れ端。縁と口の穴に、同じ段を当てる。段の番号（1 から。1 がいちばんきつい）を、
// 上の面（ベッドの面）に裏返して太字1字で刻む
LABEL_SZ = 3.5;
SLICE_Y1 = hdr_y(33) + HDR_PITCH / 2;
assert(SLICE_Y1 - (hdr_y(39) + (HDR_PITCH + FIT_MAX) / 2) - LABEL_SZ >= 2 * HDR_BLK_WALL_MIN, "番号を刻む所が狭い");
module label2d(i) { text(str(i), size = LABEL_SZ, font = "Liberation Sans:style=Bold", halign = "center", valign = "center", $fn = 16); }
module slice(f, i) {
    difference() {
        intersection() {
            block(f);
            translate([-hx - 1, -hy - 1, -HDR_BLK_SKIRT - 1]) cube([2 * hx + 2, SLICE_Y1 + hy + 1, HDR_BLK_SKIRT + HDR_BLK_H + 2]);
        }
        translate([0, SLICE_Y1 - HDR_BLK_WALL_MIN - LABEL_SZ / 2, HDR_BLK_H - 0.4]) linear_extrude(0.4 + E) mirror([1, 0, 0]) label2d(i);
    }
}

// 刷る向きへの変換：x 軸まわりに 180° 回す（鏡に映さない）。上の面（z ＝ HDR_BLK_H）がベッド（z ＝ 0）へ移る
PRINT_M = [[1, 0, 0, 0], [0, -1, 0, 0], [0, 0, -1, HDR_BLK_H], [0, 0, 0, 1]];
module tests() {
    for (i = [0 : len(HDR_FIT_STEPS) - 1])
        translate([i * (2 * hx + 2), 0, 0]) multmatrix(PRINT_M) translate([0, -(SLICE_Y1 - hy) / 2, 0]) slice(HDR_FIT_STEPS[i], i + 1);
}

if (PART == "block") multmatrix(PRINT_M) block();
else if (PART == "test") tests();
else if (PART == "view") block();
