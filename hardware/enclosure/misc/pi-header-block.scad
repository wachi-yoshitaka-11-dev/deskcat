// Pi の 40 pin header の押さえ（#829）。寸法はこの file の下の値。
// 座標は箱の中（下の注釈）。刷るときは上の面を下にする（STL もこの向きで出す）。
//
// 出力：
//   openscad -D 'PART="block"' -o pi-header-block.stl pi-header-block.scad
include <../params.scad>

// --- Pi の 40 pin header の押さえ（#829。header の樹脂にはめる1つの低い箱） ---
// 下の縁が header の樹脂を囲んではまり、その上の板の穴が、差し込み口（X1 pin 8、X2 pin 10、X3 pin 39。HDR_USED）を囲む。
// はめる向き：縁を下にし、長い穴（口2つ）が pin 8・10 の上に、四角い穴が pin 39 の上に来る向き。
// ほかの pin は、板を上へ抜ける逃げの穴を通る。
// 座標は箱の中：原点＝header の樹脂の上の面の中心、x＝列の向き（奇数の列が −x。胴の座標と同じ向き）、
// y＝並びの向き（pin 1 が +y。胴の座標と同じ向き）、z＝上。
HDR_PITCH = 2.54;             // [資料] Pololu #1900 の寸法図の口のピッチ。header に挿さるので header のピッチと同じ
HDR_BASE = [2 * HDR_PITCH, 20 * HDR_PITCH]; // [一般値] header の樹脂の外形（5.08 × 50.8）
HDR_USED = [8, 10, 39];       // [正本] hardware/breadboard-rebuild/wiring-table.md の X1〜X3 の Pi の端
HDR_BLK_WALL = 0.6;           // [選択] 縁と外の壁の厚み（判断：TL）
HDR_BLK_INNER_MIN = 0.4;      // [一般値] 口の穴と pin の逃げのあいだの壁の下限（ノズルの線1本）
HDR_BLK_SKIRT = 1.7;          // [選択] 縁が樹脂の上の面から下がる長さ（判断：TL）
HDR_BLK_PLATE = 8.3;          // [選択] 板の厚み（穴が口を囲む長さ）。縁と合わせて全高 10（判断：PM と TL）
HDR_BLK_CLEAR_D = 1.3;        // [選択] pin の逃げの穴の径（pin の対角 0.91 ＋ 0.4）
HDR_BLK_PROBE = [34, 2.9];    // [一般値] テスターの棒の先は径 2 mm ほど（GND の pin 34 の穴の径）
HDR_FIT_STEPS = [0, 0.1, 0.2, 0.3, 0.4]; // [選択] 口の穴（HDR_PITCH）に足す幅の段。いちばん大きい値は、外形を −x・−y へ広げる量にも使う
HDR_FIT = 0.3;                // [選択] 上の段のどれか
HDR_SKIRT_FIT = 0;            // [選択] 下の縁の内のりの、header の樹脂の外形に足す値（幅と長さの両方）。下の縁の試しの +0.00 の片を使う（#829 issuecomment-7864542621）
HDR_SKIRT_MARK = [0.8, 0.8, 2]; // [選択] 下の縁の下の端の切り込みの幅・高さ・間隔
// 下の縁の、Pi の真ん中の側（−x）の壁に開ける切り欠き。header の台のすぐ横の基板の部品をよける
HDR_SKIRT_NOTCH = 16;         // [選択] 切り欠きの長さ（y の向き。header の長さの真ん中に置く。判断：PM、TL）
// [計算] pin n の位置（ブロックの中の座標）
function hdr_x(n) = (n % 2 == 1 ? -1 : 1) * HDR_PITCH / 2;
function hdr_y(n) = (9.5 - floor((n - 1) / 2)) * HDR_PITCH;


PART = "block";
$fn = 24;

E = 0.01;
FIT_MAX = max(HDR_FIT_STEPS);
// 外形は固定する。壁の側（+x）と pin 1 の端（+y）は、樹脂の外形から HDR_BLK_WALL。段の幅は内側（−x）と
// pin 39 の端（−y）へ足し、外形もそちらへ FIT_MAX だけ広げる
X1 = HDR_BASE.x / 2 + HDR_BLK_WALL;
Y1 = HDR_BASE.y / 2 + HDR_BLK_WALL;
X0 = -X1 - FIT_MAX;
Y0 = -Y1 - FIT_MAX;
function in_list(n, l) = len([for (m = l) if (m == n) m]) > 0;
function on_step(v, l) = len([for (s = l) if (abs(s - v) < 1e-6) s]) == 1;
assert(on_step(HDR_FIT, HDR_FIT_STEPS), str("HDR_FIT が段に無い：", HDR_FIT));
assert(HDR_SKIRT_FIT >= 0 && HDR_SKIRT_FIT <= FIT_MAX, "下の縁の値が、0 から外形の広げ（FIT_MAX）の外");
assert(HDR_SKIRT_NOTCH > 0 && HDR_SKIRT_NOTCH < HDR_BASE.y - 2 * HDR_PITCH, "縁の切り欠きが、縁の長さに収まらない");
// 口の穴と、隣の pin の逃げのあいだの壁（いちばんゆるい段で）
assert(HDR_PITCH / 2 - HDR_BLK_CLEAR_D / 2 - FIT_MAX / 2 >= HDR_BLK_INNER_MIN, "口の穴と pin の逃げのあいだの壁が薄い");
assert(HDR_PITCH - HDR_BLK_CLEAR_D / 2 - HDR_BLK_PROBE[1] / 2 >= HDR_BLK_INNER_MIN, "棒の穴と隣の pin の逃げのあいだの壁が薄い");
assert(X1 - hdr_x(HDR_BLK_PROBE[0]) - HDR_BLK_PROBE[1] / 2 >= HDR_BLK_INNER_MIN, "棒の穴と外の面のあいだの壁が薄い");

// 縁の内のりと口の穴は、+x・+y の面を名目の位置に置き、足す幅を −x・−y へ足す。pin の逃げは f / 2 だけ同じ向きへ寄せる
// 縁の内のりは、幅と長さの両方に HDR_SKIRT_FIT を足す
module base2d(f, l) { translate([-HDR_BASE.x / 2 - f, -HDR_BASE.y / 2 - l]) square([HDR_BASE.x + f, HDR_BASE.y + l]); }
// 縁の Pi の真ん中の側（−x）の壁を、長さの真ん中で HDR_SKIRT_NOTCH だけ、縁の高さの全部を抜く
module notch2d() { translate([X0 - 1, -HDR_SKIRT_NOTCH / 2]) square([1 - X0, HDR_SKIRT_NOTCH]); } // x は外の面の外から、header の中心線（x＝0）まで
// 口が2つ並ぶ穴（n と n + 2）は、並びの向きの両端へ f / 2 ずつ足す。隣の pin の逃げとの壁が下限を切れば、逃げまで抜く
module hsg2d(f) {
    for (n = HDR_USED) {
        translate([hdr_x(n) - HDR_PITCH / 2 - f, hdr_y(n) - HDR_PITCH / 2 - f]) square(HDR_PITCH + f);
        if (in_list(n + 2, HDR_USED)) {
            translate([hdr_x(n) - HDR_PITCH / 2 - f, hdr_y(n + 2) - HDR_PITCH / 2 - 1.5 * f]) square([HDR_PITCH + f, 2 * HDR_PITCH + 2 * f]);
            if (HDR_PITCH / 2 - HDR_BLK_CLEAR_D / 2 - f < HDR_BLK_INNER_MIN)
                translate([hdr_x(n) - f / 2 - HDR_BLK_CLEAR_D / 2, hdr_y(n + 4) - f / 2]) square([HDR_BLK_CLEAR_D, 3 * HDR_PITCH]);
        }
    }
}
module clear2d(f) {
    for (n = [1 : 40]) if (!in_list(n, HDR_USED))
        translate([hdr_x(n) - f / 2, hdr_y(n) - f / 2]) circle(d = n == HDR_BLK_PROBE[0] ? HDR_BLK_PROBE[1] : HDR_BLK_CLEAR_D);
}

module block(f = HDR_FIT, sf = HDR_SKIRT_FIT, mark = 3) {
    difference() {
        translate([X0, Y0, -HDR_BLK_SKIRT]) cube([X1 - X0, Y1 - Y0, HDR_BLK_SKIRT + HDR_BLK_PLATE]);
        translate([0, 0, -HDR_BLK_SKIRT - E]) linear_extrude(HDR_BLK_SKIRT + E) { base2d(sf, sf); notch2d(); }
        // +x の壁の下の端の切り込み mark 本（pin 1 の端の近く）。組むと基板の側に隠れ、はまりに効かない
        if (mark > 0) for (j = [0 : mark - 1])
            translate([HDR_BASE.x / 2 - E, Y1 - 3 - j * HDR_SKIRT_MARK[2] - HDR_SKIRT_MARK[0], -HDR_BLK_SKIRT - E])
                cube([HDR_BLK_WALL + 2 * E, HDR_SKIRT_MARK[0], HDR_SKIRT_MARK[1] + E]);
        translate([0, 0, -E]) linear_extrude(HDR_BLK_PLATE + 2 * E) { hsg2d(f); clear2d(f); }
    }
}

// 刷る向きへの変換：x 軸まわりに 180° 回す（鏡に映さない）。上の面（z ＝ HDR_BLK_PLATE）がベッド（z ＝ 0）へ移る
PRINT_M = [[1, 0, 0, 0], [0, -1, 0, 0], [0, 0, -1, HDR_BLK_PLATE], [0, 0, 0, 1]];

if (PART == "block") multmatrix(PRINT_M) block();
else if (PART == "view") block();
