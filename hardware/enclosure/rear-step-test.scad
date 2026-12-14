// 後ろの壁の差し込む縁の、外の面の出を選ぶ試しの部品（#829）。刷り直さずに1つで広い幅を見る。
// 左右の脚を、差す向き（−y）に STEP_P の7段にする。先（前）が薄く、奥（後ろの壁の板の側）が厚い。
// 出は、殻の内の面（左は x＝0、右は x＝BODY_IN.x）から殻の側へ出る量（mm）。負は隙。
// 脚の内の面は、刷ってある後ろの壁の縁の内の面（壁から WALL + FIT）にそろえ、外の面だけを段にする。
// 各段の内の面に段の番号（1〜7）を刻む。殻の後ろの開口へ手で押し、止まった所で、殻の中に入った段の番号を読む。
//
// 脚の置き場（殻の内の物を避ける。値は params.scad）：
//   y：STEP_Y（133〜150）。左の下の通気の穴（y 102〜132）の後ろ。
//   左の脚の z：LEFT_Z。下の縁の丸めの肉（〜7.6）の上、USB の爪（57.6〜）の下。
//   右の脚の z：RIGHT_Z。J5 の爪（〜52.4）の上、ふたの差し込む縁（75.7〜）の下。右の低い所は Pi とその線の空き（x 〜126）に当たる。
//   板（後ろの壁の厚みの所、殻の外）は脚をつなぐ枠だけにし、床の高さに物を置かない（開口の下を通る線を押さえない）。
//
// 出力（刷る向き：後ろの壁の板の外の面を下。脚は上へ立ち、上ほど細くなるのでサポートは要らない）：
//   openscad -o rear-step-test.stl rear-step-test.scad

include <params.scad>
use <body.scad>

STEP_P = [-0.05, 0.3, 0.6, 0.9, 1.2, 1.6, 2.0]; // [選択] 段の外の面の出（先から奥へ。判断：TL、2026-12-13）
STEP_Y = [133, BODY_IN.y];  // [選択] 脚の y の範囲（前の端は左の下の通気の穴の後ろ。判断：TL）
LEFT_Z  = [10, 38];         // [選択] 左の脚の z の範囲
RIGHT_Z = [53, 74];         // [選択] 右の脚の z の範囲
STEP_IN = WALL + FIT;       // [計算] 脚の内の面の、殻の内の面からの位置（刷ってある縁と同じ）
LEAD = 0.5;                 // [一般値] 先の端の入りの面取り
NUM_SIZE = 3.5;              // [選択] 番号の字の大きさ
NUM_D = 0.6;                // [一般値] 番号を刻む深さ
FRAME_W = 14;               // [選択] 板の左右の柱の幅（殻の外の面から）
BAR_Z = [40, 50];           // [選択] 板の左右の柱をつなぐ横の棒の z

n = len(STEP_P);
step_l = (STEP_Y[1] - STEP_Y[0]) / n;

assert(STEP_Y[0] > VENT_SIDE_LOW[0][0] + VENT_LEN, "脚が左の下の通気の穴に掛かる");
assert(LEFT_Z[0] > EDGE_R_SIDE - WALL + FIT, "左の脚が下の縁の丸めの肉に当たる");
assert(LEFT_Z[1] < USB_ROUTE_Z[0] - USB_CLAW_T, "左の脚が USB の爪に当たる");
assert(RIGHT_Z[0] > J5_ROUTE_Z[1] + USB_CLAW_T, "右の脚が J5 の爪に当たる");
assert(RIGHT_Z[1] < BODY_IN.z - LID_LIP - FIT, "右の脚がふたの差し込む縁に当たる");
for (k = [1 : n - 1]) assert(STEP_P[k] > STEP_P[k - 1], "段の出が先から奥へ増えていない");
assert(STEP_IN - STEP_P[0] - NUM_D >= 1.5, "いちばん薄い段で、番号の底の肉が薄い");

// 左の脚の上から見た形（x, y）。外の面（x の小さい側）を段にし、段の間は 45° の面でつなぐ。
// 奥の端は板の中まで伸ばして板とつなぐ。
function leg_outline() = concat(
    [[STEP_IN, STEP_Y[0]], [-STEP_P[0] + LEAD, STEP_Y[0]], [-STEP_P[0], STEP_Y[0] + LEAD]],
    [for (k = [1 : n - 1], q = [0, 1]) let(yb = STEP_Y[0] + k * step_l)
        q == 0 ? [-STEP_P[k - 1], yb] : [-STEP_P[k], yb + (STEP_P[k] - STEP_P[k - 1])]],
    [[-STEP_P[n - 1], STEP_Y[1] + WALL / 2], [STEP_IN, STEP_Y[1] + WALL / 2]]);

// 左の脚の形（番号なし）。z の範囲 zr。
module left_leg(zr) {
    translate([0, 0, zr[0]]) linear_extrude(zr[1] - zr[0]) polygon(leg_outline());
}

// 脚の内の面に刻む番号（1〜7）。right が偽なら左の脚（内の面は +x を向く）、真なら右の脚（−x を向く）。
// どちらも殻の内から見て読める向きにする。隣の段の字が重ならないよう、高さを交互にずらす。
module step_numbers(zr, right) {
    for (k = [0 : n - 1]) {
        zc = zr[0] + (zr[1] - zr[0]) * (k % 2 == 0 ? 0.3 : 0.7);
        y = STEP_Y[0] + (k + 0.5) * step_l;
        if (right) translate([BODY_IN.x - STEP_IN + NUM_D, y, zc]) rotate([90, 0, -90])
            linear_extrude(NUM_D + 1) text(str(k + 1), size = NUM_SIZE, halign = "center", valign = "center");
        else translate([STEP_IN - NUM_D, y, zc]) rotate([90, 0, 90])
            linear_extrude(NUM_D + 1) text(str(k + 1), size = NUM_SIZE, halign = "center", valign = "center");
    }
}

// 殻の外の、後ろの壁の厚みの所に置く枠（左右の柱と横の棒）の範囲。外形は胴の外形と重ねて決める。
module frame_mask() {
    x0 = -WALL - 1; x1 = BODY_IN.x + WALL + 1;
    translate([0, BODY_IN.y, 0]) {
        translate([x0, 0, LEFT_Z[0] - 2]) cube([FRAME_W + WALL + 1, WALL, BAR_Z[1] - LEFT_Z[0] + 2]);
        translate([x0, 0, BAR_Z[0]]) cube([x1 - x0, WALL, BAR_Z[1] - BAR_Z[0]]);
        translate([x1 - FRAME_W - WALL - 1, 0, BAR_Z[0]]) cube([FRAME_W + WALL + 1, WALL, RIGHT_Z[1] + 2 - BAR_Z[0]]);
    }
}

module rear_step_test() {
    intersection() {
        body_outline();
        frame_mask();
    }
    difference() {
        union() {
            left_leg(LEFT_Z);
            translate([BODY_IN.x, 0, 0]) mirror([1, 0, 0]) left_leg(RIGHT_Z);
        }
        step_numbers(LEFT_Z, false);
        step_numbers(RIGHT_Z, true);
    }
}

// 刷る向き：板の外の面（y＝BODY_IN.y + WALL）を z＝0 に置き、脚を上へ立てる。
translate([0, 0, BODY_IN.y + WALL]) rotate([-90, 0, 0]) rear_step_test();

echo(str("段（番号、外の面の出、y の範囲）：",
         [for (k = [0 : n - 1]) [k + 1, STEP_P[k], [STEP_Y[0] + k * step_l, STEP_Y[0] + (k + 1) * step_l]]]));
