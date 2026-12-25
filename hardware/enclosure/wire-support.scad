// 電源の線の受け（#829 の作業リスト10）。#405 の後の M-12001 と CABLE-PI-PWR-01（109314）を支える1つの部品。
// 座標は params.scad と同じ（組んだ向き）。床に立つ塔と、右の壁の爪2つ（J5_CLAW_Y の前の2つ）に載る橋である。
// 上から下ろして載せる。ふたの下まで立つ柱2本が、浮き上がりを止める。Pi には触れない。
//
// 出力：
//   openscad -D 'PART="support"' -o wire-support.stl wire-support.scad
include <params.scad>

PART = "support";
$fn = 48;

// --- 線の道 ---
PI_WIRE_D = 3.8;              // [資料] 109314 の外径（hardware-bom.md の CABLE-PI-PWR-01 の行）
BEND = 5;                     // [選択] 曲げ半径の下限（外径の倍数。判断：TL）
R1 = BEND * POWER_CABLE_D;    // [計算] M-12001
R2 = BEND * PI_WIRE_D;        // [計算] 109314
// M-12001 の渡りの中心の高さ。線の下の面は、Pi の左の端（x 96）の上で約 43.7、x 97.5 で約 45.2［計算］。
// J5_ROUTE_Z の 44 は目安で、守るのは Pi のピンの線の余裕の上の端（41。body.scad の check_layout が見る）。
// 上は、右の壁の吐く穴の下の端（54.5）まで
RUN_Z = 51.7;                 // [選択]
RISE = [89.5, 126];           // [選択] 床から立ち上がった線の中心 [x, y]
WALL_X = 125.5;               // [選択] 右の壁ぞいの線の中心の x（爪の溝の中）
// 渡りの向きの、右の壁への垂線からの傾き。渡りの弧と角の弧の2つで、RISE から WALL_X に着く角度
TILT = acos(((WALL_X - RISE.x) / R1 - 1) / sqrt(2)) - 45; // [計算]
RUN_END = [RISE.x + R1 * cos(TILT), RISE.y - R1 * sin(TILT)]; // [計算] 渡りの弧の終わり
CORNER = [RUN_END.x - R1 * sin(TILT), RUN_END.y - R1 * cos(TILT)]; // [計算] 角の弧の中心
// 109314：J7 の口（後ろ向き。plan.md）から後ろへ出て左へ曲がり、Pi の給電の差し口の y へ寄る弧の中心
PI_RUN_Z = 54.7;              // [計算] J7 の ＋ (3,3) と − (3,4) の間の高さ
PI_ARC = [96, 77.4];          // [選択]

// --- 部品 ---
GROOVE = 0.15;                // [一般値] 線の溝の、線の半径に足す隙
GRIP = 0.45;                  // [選択] 溝の口を、線の外径より狭める幅。外の被覆がたわんで入る
CLAW_FIT = 0.3;               // [一般値] 爪の柱の周りの隙（片側）
LID_GAP = 0.5;                // [選択] 柱の上の端とふたの板の隙
CLAWS = [J5_CLAW_Y[0], J5_CLAW_Y[1]];
POST_X = [BODY_IN.x - POWER_CABLE_D - 1 - USB_CLAW_T, BODY_IN.x - POWER_CABLE_D - 1]; // [計算] 爪の外の柱（body.scad の j5_claws）
TOWER_X = [85.6, 94.6];       // [選択] B3 の位置決めの縁と Pi の間
FACE_Y = 126.4;               // [選択] 後ろの面。刷るときの下の面
DECK_Z = [J5_ROUTE_Z[0], J5_ROUTE_Z[0] + 3.2]; // [選択] 橋の板。爪の底に載る

// 線の下の側の溝が、口の幅（外径 − GRIP）になる高さ
function lip_z(z, d) = z + sqrt(pow(d / 2 + GROOVE, 2) - pow((d - GRIP) / 2, 2));

// 受けを作る箱と、線の道の箱：[名前, [[x0, x1], [y0, y1], [z0, z1]]]。body.scad の check_layout も、この箱で重なりを見る
function support_boxes() = let(top = BODY_IN.z - LID_GAP, y0 = CLAWS[0] - 0.8) [
    ["塔", [TOWER_X, [107, FACE_Y], [0, DECK_Z[1]]]],
    ["橋の板", [[TOWER_X[0], 127.4], [y0, FACE_Y], DECK_Z]],
    ["右の壁ぞいの受け", [[POST_X[1] + CLAW_FIT, 127.4], [y0, FACE_Y], [DECK_Z[0], RUN_Z - 1.5]]],
    ["M-12001 をはめる溝", [[105.5, 111.5], [118, FACE_Y], [DECK_Z[0], lip_z(RUN_Z, POWER_CABLE_D)]]],
    ["109314 への腕", [[TOWER_X[0], 93], [92.4, FACE_Y], [48, 52.4]]],
    ["109314 をはめる溝", [[TOWER_X[0], 93], [92.4, 98.6], [48, lip_z(PI_RUN_Z, PI_WIRE_D)]]],
    ["ふたの下まで立つ柱（左）", [[88, 93], [105.5, FACE_Y], [DECK_Z[1], top]]],
    ["ふたの下まで立つ柱（右。爪の柱にかぶさる）", [[119.5, 124.8], [120.8, FACE_Y], [DECK_Z[0], top]]]];
// 渡りの弧の内の面（下の面）の、x が px より右でいちばん低い高さ。線の太さの分は低い側に見る
function m12001_low(px) = let(r = POWER_CABLE_D / 2, u = (px - RISE.x - r * sin(TILT)) / cos(TILT))
    RUN_Z - R1 + sqrt(max(0, pow(R1 - r, 2) - pow(max(0, R1 - u), 2)));
function m12001_boxes() = let(r = POWER_CABLE_D / 2) [
    ["立ち上がり", [[RISE.x - r, RISE.x + r], [RISE.y - r, REAR_LIP_Y0], [0, RUN_Z + r]]],
    ["渡り", [[RISE.x - r, WALL_X + r], [J5_CLAW_Y[0] - USB_CLAW_T / 2, RISE.y + r], [RUN_Z - r, RUN_Z + r]]],
    ["Pi の上の弧", [[PI_POS.x, RUN_END.x], [RUN_END.y - r, RISE.y + r], [m12001_low(PI_POS.x), RUN_Z]]]];
// J7 の口から左へ渡り、Pi の給電のプラグの左の先で U の字に下りる。下りる所は、支えの無い見込みの箱
function pi_wire_boxes() = let(r = PI_WIRE_D / 2, x = PI_ARC.x - R2 - r) [
    ["渡り", [[x, BODY_IN.x - PROTO02_STANDOFF_H - PROTO02_PCB_T], [PROTO02_POS[0] + PROTO02_SIZE.x, PI_ARC.y + R2 + r], [PI_RUN_Z - r, PI_RUN_Z + r]]],
    ["下りる所", [[PI_PLUG_SPACE[0][0] - R2, x], [90 - r, 90 + r], [PI_STANDOFF_H, PI_RUN_Z + r]]]]; // y 90 は Pi の給電の口（PI_POS の注記）

assert(RUN_Z + POWER_CABLE_D / 2 < VENT_SIDE_UP[2][1], "M-12001 が右の壁の吐く穴に掛かる");
assert(TOWER_X[0] > B3_POS.x + B3_PLAN.x + BOARD_GAP + GUIDE_T && TOWER_X[1] < PI_POS.x - 1, "塔が B3 の縁か Pi に当たる");
assert(DECK_Z[0] >= PI_STANDOFF_H + PI_H_HEADER + PI_WIRE_SPACE, "橋が Pi のピンの線の余裕に入る");

module box(a, b) translate(a) cube(b - a);
module arc(r, d, a) rotate_extrude(angle = a) translate([r, 0]) circle(d = d + 2 * GROOVE);

// 弧どうしは、つなぎ目の面が重ならないよう少し重ねる
module m12001() {
    d = POWER_CABLE_D;
    translate([RISE.x, RISE.y, 0]) cylinder(d = d + 2 * GROOVE, h = RUN_Z - R1 + 0.5);
    translate([RISE.x, RISE.y, RUN_Z - R1]) rotate([0, 0, -TILT]) translate([R1, 0, 0]) rotate([90, 0, 0]) rotate([0, 0, 90]) arc(R1, d, 90);
    translate([CORNER.x, CORNER.y, RUN_Z]) arc(R1, d, 93 - TILT);
    translate([WALL_X, CORNER.y + 0.5, RUN_Z]) rotate([90, 0, 0]) cylinder(d = d + 2 * GROOVE, h = 10);
}
module pi_wire() translate([PI_ARC.x, PI_ARC.y, PI_RUN_Z]) rotate([0, 0, 90]) arc(R2, PI_WIRE_D, 60);

module support() {
    difference() {
        union() {
            for (b = support_boxes()) box([for (r = b[1]) r[0]], [for (r = b[1]) r[1]]);
            hull() {                                                                          // 109314 をはめる溝の後ろを 45° で下げる
                box([TOWER_X[0], 92.4, 48], [93, 98.6, lip_z(PI_RUN_Z, PI_WIRE_D)]);
                box([TOWER_X[0], 98.6, 48], [93, 98.6 + lip_z(PI_RUN_Z, PI_WIRE_D) - 52.4, 52.4]);
            }
        }
        m12001();
        pi_wire();
        // 線が橋の板の高さを斜めに横切る所は、板を後ろへ開ける（薄い底を残さない）。刷るときの天井は、ベッドから 45° の山形
        translate([RISE.x, RISE.y, RUN_Z - R1]) rotate([0, 0, -TILT]) linear_extrude(DECK_Z[1] + 1 - RUN_Z + R1)
            let(x0 = TOWER_X[0] - RISE.x + 2, x1 = 11.5, y0 = -POWER_CABLE_D / 2 - GROOVE, a = tan(45 - TILT), b = tan(45 + TILT), x = (a * x0 + b * x1) / (a + b))
                polygon([[x0, 6], [x0, y0], [x, y0 - a * (x - x0)], [x1, y0], [x1, 6]]);
        // 爪の外の柱（上の端は J5_ROUTE_Z の上の端）を上からかわす穴
        for (y = CLAWS) box([POST_X[0] - CLAW_FIT, y - USB_CLAW_T / 2 - CLAW_FIT, DECK_Z[0] - 1],
                            [POST_X[1] + CLAW_FIT, y + USB_CLAW_T / 2 + CLAW_FIT, J5_ROUTE_Z[1] + 1]);
    }
}

// 刷る向き：後ろの面（y ＝ FACE_Y）をベッドに置く
if (PART == "support") translate([0, 0, FACE_Y]) rotate([-90, 0, 0]) support();
else if (PART == "view") support();
else if (PART == "wires") { m12001(); pi_wire(); }
