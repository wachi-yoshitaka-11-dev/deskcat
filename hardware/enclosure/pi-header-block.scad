// Pi の 40 pin header の押さえ（#829）。寸法は params.scad の「Pi の 40 pin header の押さえ」の節。
// header の樹脂の上に載る1つのブロック。使わない pin を穴でつかみ、差し込み口（X1〜X3）は窪みに入れて、
// 窪みの天井で口の浮きを止める。窪みとのあいだの壁が刷れない薄さになる所は、壁を抜いて窪みを横へ開く。
// 座標はブロックの中（params.scad）。刷るときは天井を下にする（STL もこの向きで出す）。
//
// 出力：
//   openscad -D 'PART="block"' -o pi-header-block.stl pi-header-block.scad
//   openscad -D 'PART="test"'  -o pi-header-block-test.stl pi-header-block.scad
//   openscad -D 'PART="slot"'  -o pi-header-block-slot.stl pi-header-block.scad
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
// 溝の段は、名目で、どの段にも線が入り（線の外径の上限以上）、どの段でも口を止められる（口の幅の下限より細い）。
// 刷った狂いはここで見ず、切れ端の試しで確かめる（判断：TL）
assert(min(HDR_SLOT_STEPS) >= HSG_WIRE_D, "溝の段に線の外径より細い段がある");
assert(max(HDR_SLOT_STEPS) < HSG_W[0], "溝の段に口の幅の下限より広い段がある");
// 1.65 より広い段を足すのは未決（#829）
assert(max(HDR_SLOT_STEPS) <= 1.65, "溝の段に 1.65 より広い段がある");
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
module slot2d(w) {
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

// pin 1〜5 の塊の首（天井だけでつながる所）の強さ。手で押す力 LED_HAND_PUSH が塊の中ほどにかかるとき、曲げとせん断を見る。
// 幅は首でいちばん細い所（溝の横の天井の帯：−x の外形から、口 8・10 の溝の縁まで）、腕は首の根元（pin 12 の逃げの下の縁）から
// とる。根元は帯より広いので、どちらも実際より厳しい側。せん断は長方形の断面の最大（平均の 1.5 倍）
NECK_W = hx + hdr_x(8) - max(HDR_SLOT_STEPS) / 2;                 // [計算] 首の帯の幅
NECK_ROOT = feat(12)[2];                                          // [計算] 首の根元の y
NECK_LEVER = (feat(7)[3] + hy) / 2 - NECK_ROOT;                   // [計算] 塊の中ほどまでの腕
NECK_SIGMA = LED_HAND_PUSH * NECK_LEVER / (NECK_W * HDR_BLK_CEIL * HDR_BLK_CEIL / 6); // [計算] 曲げ（層の面の中）
NECK_TAU = 1.5 * LED_HAND_PUSH / (NECK_W * HDR_BLK_CEIL);         // [計算] せん断の最大（層をまたぐ）
assert(NECK_SIGMA <= HDR_BLK_PLANE_LIMIT, str("首の曲げ ", NECK_SIGMA, " MPa が上限を超える"));
assert(NECK_TAU <= HDR_BLK_LAYER_LIMIT, str("首のせん断 ", NECK_TAU, " MPa が上限を超える"));

module block(sw = HDR_SLOT_W, hd = HDR_HOLE_D) {
    difference() {
        translate([-hx, -hy, 0]) cube([2 * hx, 2 * hy, BLK_H]);
        cavity();
        for (n = GRIP) translate([hdr_x(n), hdr_y(n), -E]) cylinder(d = hd, h = HDR_BLK_HOLE_H + E);
        // 天井の溝
        translate([0, 0, HDR_BLK_POCKET_H - E]) linear_extrude(HDR_BLK_CEIL + 2 * E) slot2d(sw);
    }
}

// 試しの部品。どれも刷る向きで出す（穴・筒は上へ開く）。段の番号（1 から。1 がいちばん細い）を太字1字で刻む
// （ノズル 0.4 で字の線とすき間がつぶれない大きさ。値の数字は字が細くなるので刻まない）
TAB = 6;   // 窪みの部品の、番号を刻む札の長さ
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
module tests() {
    for (i = [0 : len(HDR_HOLE_STEPS) - 1]) translate([i * 9, 0, 0]) test_hole(HDR_HOLE_STEPS[i], i + 1);
    for (i = [0 : len(HDR_POCKET_STEPS) - 1]) translate([i * 9, 14, 0]) test_pocket(HDR_POCKET_STEPS[i], i + 1);
}

// 刷る向き：天井を下に
// 刷る向きへの変換：x 軸まわりに 180° 回す（鏡に映さない）。天井の上の面（z ＝ BLK_H）がベッド（z ＝ 0）へ、
// 底の面（z ＝ 0）が上（z ＝ BLK_H）へ移り、行列式が +1（鏡像でない）であることを見る
PRINT_M = [[1, 0, 0, 0], [0, -1, 0, 0], [0, 0, -1, BLK_H], [0, 0, 0, 1]];
function det3(m) = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
                 + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
function apply(m, p) = [for (r = [0 : 2]) m[r][0] * p.x + m[r][1] * p.y + m[r][2] * p.z + m[r][3]];
assert(det3(PRINT_M) == 1, "刷る向きへの変換が鏡像になる");
assert(apply(PRINT_M, [0, 0, BLK_H]).z == 0 && apply(PRINT_M, [0, 0, 0]).z == BLK_H, "刷る向きで天井がベッドに着かない");

// 溝の試し：本体の切れ端。口 8・10 の所と口 39 の所を、本体と同じ block() から、溝の幅だけ段ごとに変えて切り出す。
// pin の穴だけは段のいちばん太い径にする（試しの部品と一緒に刷るので、どの穴の段を選んでも切れ端が樹脂まで下りるように。
// 溝と天井の形は穴の径によらない）
// 切る y は pin の列のあいだで、空洞と溝（窪み・逃げの四角）から 2 × HDR_BLK_WALL_MIN 以上離し、両側に pin の穴を含める
// （口 39 の側は、ブロックの端で切らない）
SLICE_Y = [[hdr_y(13) - HDR_PITCH / 2, hdr_y(3) + HDR_PITCH / 2],   // 口 8・10（pin 3〜5 と 13・14 の穴を含む）
           [-hy - 1, hdr_y(35) + HDR_PITCH / 2]];                 // 口 39（pin 35・36 の穴を含む）
SLICE_PINS = [[6, 7, 8, 9, 10, 11, 12], [37, 38, 39, 40]];
for (g = [0 : 1]) for (n = SLICE_PINS[g])
    assert((SLICE_Y[g][0] < -hy || SLICE_Y[g][0] <= feat(n)[2] - 2 * HDR_BLK_WALL_MIN)
           && (SLICE_Y[g][1] > hy || feat(n)[3] + 2 * HDR_BLK_WALL_MIN <= SLICE_Y[g][1]),
           str("切れ端が空洞か溝を切る：pin ", n));
assert(len([for (g = SLICE_PINS, n = g) if (in_list(n, HDR_USED)) n]) == len(HDR_USED), "切れ端に入らない口がある");
// 番号は、切った端の面のうち pin の穴より上（z が穴の深さ ＋ 0.6 より上）に刻む
// 切り口の面 y0..y1 の間を彫る（rotate([90,0,0]) は局所の z を -y へ写す）。mir は +y から見る面で文字を正しく読ませる。
module slice_label(i, y0, y1, mir) {
    translate([0, y1, HDR_BLK_HOLE_H + 0.6 + 2.2]) rotate([90, 0, 0]) mirror([mir ? 1 : 0, 0, 0])
        linear_extrude(y1 - y0) label2d(i);
}
module slice(w, i, g) {
    difference() {
        intersection() {
            block(w, max(HDR_HOLE_STEPS));
            translate([-hx - 1, SLICE_Y[g][0], -1]) cube([2 * hx + 2, SLICE_Y[g][1] - SLICE_Y[g][0], BLK_H + 2]);
        }
        if (g == 0) slice_label(i, SLICE_Y[g][0] - E, SLICE_Y[g][0] + 0.4, false);
        else slice_label(i, SLICE_Y[g][1] - 0.4, SLICE_Y[g][1] + E, true);
    }
}
module slices() {
    for (i = [0 : len(HDR_SLOT_STEPS) - 1], g = [0 : 1])
        translate([i * 9, g * 22, 0]) multmatrix(PRINT_M) translate([0, -(max(SLICE_Y[g][0], -hy) + SLICE_Y[g][1]) / 2, 0])
            slice(HDR_SLOT_STEPS[i], i + 1, g);
}

if (PART == "block") multmatrix(PRINT_M) block();
else if (PART == "test") tests();
else if (PART == "slot") slices();
else if (PART == "view") block();
