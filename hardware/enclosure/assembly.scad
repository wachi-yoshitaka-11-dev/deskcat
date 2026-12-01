// DeskCat の頭と胴を、首の高さで組んだ形（#829）。印刷はしない。確かめるための file。
//
//   openscad -D 'NECK_ANGLE=30' -o assembly.stl assembly.scad
//
// 結果（ECHO の「モデルの値」）は、このモデルの寸法から出した値であり、
// **現物で確かめた値ではない。**当たる位置は、印刷した筐体にサーボに通電せずに当てて
// 確かめる（#829 の受け入れ条件）。#18 の段2の再開の入力にする。
//
// 首は横振りの1軸（#34）。頭は servo の軸の周りに水平に回る。頭の底とふたは平らで、
// 回しても高さの隙間は変わらない。そこで確かめるのは次の3つである。
//   1. 高さの隙間：頭の底と、ふた・servo の本体の上面（耳のねじの頭は測らないので、作業リストの3で見る）
//   2. 傾き：頭がホーンの上で傾いたとき、頭の底の角がふたに触れる角度
//   3. 線：頭の底の切り欠きと、ふたの切り込みの水平の離れ（回す角度ごと）と、LCD の線の余り

include <body.scad>
include <head.scad>

PART = "none";       // body.scad と head.scad の出力を止める
NECK_ANGLE = 0;      // 描く頭の角度（度。上から見て反時計回りが正）
ANGLES = [-90, -60, -45, -30, -15, 0, 15, 30, 45, 60, 90]; // 線の離れを出す角度。#18 の可動域ではない

LID_TOP = BODY_IN.z + FLOOR; // ふたの上面＝耳の上の面

function rot(p, a) = [p.x * cos(a) - p.y * sin(a), p.x * sin(a) + p.y * cos(a)];

module neck_checks() {
    g = neck_gap();
    if (!is_undef(g)) {
        echo(str("モデルの値（現物で確かめていない）：頭の底とふたの隙間 ", g));
        assert(g > 0, "頭の底がふたに当たる");
        // servo の本体の上面（寸法表の記号の読みからの計算値）。頭の底のうち、いちばん近い所
        gc = g - SG90_BODY_ABOVE_EAR;
        echo(str("モデルの値（現物で確かめていない）：頭の底と servo の本体の上面の隙間 ", gc));
        assert(gc > 0, "頭の底が servo の本体の上面に当たる");
        off = need(SG90_SHAFT_OFFSET, "SG90_SHAFT_OFFSET");
        if (!is_undef(off)) {
            rc = sqrt(pow(SG90_B / 2 + abs(off), 2) + pow(SG90_D / 2, 2));
            echo(str("モデルの値（現物で確かめていない）：頭の底が servo の本体の角に触れる傾き ",
                     atan(gc / rc), " 度（軸から ", rc, " の点）"));
        }
        // 傾き：頭の底の外形の、軸からいちばん遠い点で数える（角の丸めを無視するので小さめに出る）
        r = sqrt(pow(HEAD_W / 2, 2) + pow(HEAD_D / 2, 2));
        echo(str("モデルの値（現物で確かめていない）：頭の底の角がふたに触れる傾き ",
                 atan(g / r), " 度（軸から ", r, " の点）"));
        // 軸を前寄り（前の壁から SERVO_AXIS.y）に置いたので、頭の底の角は、回すとふたの前の縁の外へ出る。
        // 頭の底とふたは平らで、隙間は角度で変わらない（外へ出ても胴には当たらない）。前へ傾いたときは、
        // 頭の底の前の端（軸から HEAD_AXIS_FROM_FRONT）と、ふたの前の縁（軸から SERVO_AXIS.y + WALL）の、
        // 軸に近い方で受ける。首 0° では頭の前の端が近い。その傾きを出す（いちばん大きい側）。
        d_front = min(HEAD_AXIS_FROM_FRONT, SERVO_AXIS.y + WALL);
        echo(str("モデルの値（現物で確かめていない）：頭が前へ傾いて、底がふたに触れる傾き ",
                 atan(g / d_front), " 度（軸から ", d_front, "）"));
    }
}

// 線の出口（切り欠きの前の端）を、首の角度 a だけ回した点（軸からの座標）
function exit_at(a) = rot([HEAD_CABLE_X, HEAD_CABLE_Y], a);

// servo の本体を、束の半分の太さだけ太らせた四角（軸からの座標）。束は、この中を通れない
// （頭の底と servo の本体の上面の隙間は狭く、通ると挟まる）。角は丸めずに数える（道が長く出る、厳しい側）。
SV_HALF = [SG90_D / 2 + LCD_BUNDLE_D / 2, SG90_B / 2 + LCD_BUNDLE_D / 2];
SV_CY = -SG90_SHAFT_OFFSET;
SV_CORNERS = [[SV_HALF.x, SV_CY + SV_HALF.y], [-SV_HALF.x, SV_CY + SV_HALF.y],
              [-SV_HALF.x, SV_CY - SV_HALF.y], [SV_HALF.x, SV_CY - SV_HALF.y]];
function in_servo(p) = abs(p.x) < SV_HALF.x - 1e-6 && abs(p.y - SV_CY) < SV_HALF.y - 1e-6;
function seg_clear(a, b) = len([for (i = [1 : 59]) if (in_servo(a + (b - a) * i / 60)) 1]) == 0;
// a から b までの、太らせた四角を避ける道のり（まっすぐ、角1つ、隣り合う角2つを回る道のうち、短いもの）
function around(a, b) = min(concat(
    seg_clear(a, b) ? [norm(b - a)] : [],
    [for (i = [0 : 3]) let(c = SV_CORNERS[i]) if (seg_clear(a, c) && seg_clear(c, b)) norm(c - a) + norm(b - c)],
    [for (i = [0 : 3], j = [(i + 1) % 4, (i + 3) % 4]) let(c = SV_CORNERS[i], d = SV_CORNERS[j])
        if (seg_clear(a, c) && seg_clear(c, d) && seg_clear(d, b)) norm(c - a) + norm(d - c) + norm(b - d)],
    [1e9]));
// ふたの切り込みの中で、束の中心が来られる x の範囲（軸から）
SLIT_QX = [LID_SLIT_X0 + LCD_BUNDLE_D / 2, BODY_IN.x - SERVO_AXIS.x - LCD_BUNDLE_D / 2];

module cable_checks() {
    g = neck_gap();
    w = need(HEAD_CABLE_SLOT, "HEAD_CABLE_SLOT");
    ws = need(CABLE_SLIT_W, "CABLE_SLIT_W");
    if (!is_undef(g) && !is_undef(w) && !is_undef(ws)) {
        for (a = ANGLES) {
            pa = exit_at(a);
            d = min([for (qx = [SLIT_QX[0] : 3 : SLIT_QX[1]]) around(pa, [qx, LID_SLIT_Y])]);
            echo(str("モデルの値（現物で確かめていない）：", a, " 度で、線の出口からふたの切り込みまでの、servo を避けた水平の道のり ", d,
                     "、まっすぐ渡す長さ ", sqrt(d * d + g * g)));
        }
        // 束が servo の本体の上に来ない：頭の切り欠きのどの点も、軸から servo の本体の角＋束の半分の太さ＋1 より外
        rc = sqrt(pow(SG90_B / 2 + abs(SG90_SHAFT_OFFSET), 2) + pow(SG90_D / 2, 2));
        r_slot = HEAD_CABLE_X - w / 2; // 切り欠きは x ≥ これ の帯（前後にまっすぐ）
        echo(str("モデルの値（現物で確かめていない）：頭の切り欠きの軸からの距離 ", r_slot, "、servo の本体の角まで ", rc));
        assert(r_slot >= rc + LCD_BUNDLE_D / 2 + 1, "頭の切り欠きが軸に近く、首を回すと束が頭の底と servo の本体の間に挟まる");
        // ふたの切り込みの左の端で、束が servo の本体の側面に触れない
        side_gap = SLIT_QX[0] - LCD_BUNDLE_D / 2 - SG90_D / 2;
        echo(str("モデルの値（現物で確かめていない）：ふたの切り込みの左の端の束と servo の本体の側面の離れ ", side_gap));
        assert(side_gap >= BOARD_GAP, "ふたの切り込みの左の端で、束が servo の本体の側面に触れる");
    }
}

// LCD の線の余り（判断：TL、2026-12-01）。線の長さ LCD_WIRE_LEN から、次の道のりを引いた値。
//   LCD の header の pin → 根元 10 → 頭の底の出口（まっすぐ）→ 底の厚み → 首（servo の本体を避けて、ふたの切り込みへ）
//   → ふたの厚み → B2 の挿し口の上（まっすぐ）→ 根元 10
// header の pin はいちばん遠いもの、B2 の挿し口は向き（B2_HOLE_SETS）ごとにいちばん遠いもので数え、余りの少ない向きで見る。
// 束は、ふたの切り込みの中でも頭の切り欠き（前の端から背の縁まで）の中でも、張りが小さくなる所、つまり道のりの短い所へ
// 動く（どちらも縁から開いた溝で、束を押さえる物が無い）。そこで両方の中の位置を 3〜5 おきに動かし、いちばん短い道で数える。
// 曲がりとたるみは式に無い。B2 の挿し口が板の後ろの端に来ると、束は J8 の曲げを避けて回る（LCD_PATH_ALLOW）。
// 前の版は B2 の四隅のいちばん遠い角で数えていたが、挿し口の来ない角を含み、厳しすぎた。
module lcd_slack_checks() {
    g = neck_gap();
    if (!is_undef(g)) {
        hy0 = -HEAD_AXIS_FROM_FRONT;
        pin_y = hy0 + WALL + LCD_PANEL_T + LCD_PCB.z + LCD_WIRE_ROOT; // 基板の背の面から根元を立てた点
        pins = [for (i = [0 : LCD_HEADER_PINS - 1])
            [LCD_HEADER_X, pin_y, LCD_CENTER_Z + (i - (LCD_HEADER_PINS - 1) / 2) * 2.54]];
        head_at = function (ey) LCD_WIRE_ROOT + max([for (p = pins) norm(p - [HEAD_CABLE_X, ey, FLOOR])]) + FLOOR;
        head = head_at(HEAD_CABLE_Y);
        // 頭の切り欠きの中で束の中心が来られる y（前の端から、背のふたの差し込む縁の手前まで）
        eys = [HEAD_CABLE_Y : 5 : HEAD_D - HEAD_AXIS_FROM_FRONT - WALL - BACK_LIP - LCD_BUNDLE_D / 2];
        lid_under = BODY_IN.z - LID_LIP - FIT;
        need_at = function (a, H) (LID_TOP - lid_under) + LCD_PATH_ALLOW + LCD_WIRE_ROOT
            + min([for (ey = eys, qx = [SLIT_QX[0] : 3 : SLIT_QX[1]])
                let(pa = rot([HEAD_CABLE_X, ey], a), h = around(pa, [qx, LID_SLIT_Y]),
                    qb = [SERVO_AXIS.x + qx, SERVO_AXIS.y + LID_SLIT_Y, lid_under])
                head_at(ey) + sqrt(h * h + g * g) + max([for (c = H) norm([c.x, c.y, B2_HOLE_Z] - qb)])]);
        worst = function (A) LCD_WIRE_LEN - max([for (H = B2_HOLE_SETS, a = [A, -A]) need_at(a, H)]);
        s0 = worst(0);
        s45 = worst(45);
        s90 = worst(90);
        echo(str("モデルの値（現物で確かめていない）：LCD の線の余り（線 ", LCD_WIRE_LEN, " の申告から）0° ", s0,
                 "、±45° ", s45, "、±90° ", s90, "（下限 ", LCD_SLACK_MIN, "）。頭の中の道のり（切り欠きの前の端で） ", head));
        assert(s45 >= LCD_SLACK_MIN[0], str("±45° で LCD の線の余りが下限を割る：", s45));
        assert(s90 >= LCD_SLACK_MIN[1], str("±90° で LCD の線の余りが下限を割る：", s90));
    }
}

neck_checks();
cable_checks();
lcd_slack_checks();

color("ivory") body_shell();
color("wheat") rear_panel();
color("ivory", 0.5) lid();
g0 = neck_gap();
translate([SERVO_AXIS.x, SERVO_AXIS.y, LID_TOP + (is_undef(g0) ? 0 : g0)])
    rotate([0, 0, NECK_ANGLE]) {
        if (is_undef(g0)) echo("TBD のため、頭をふたの上面に置いて描く（隙間は描かない）");
        color("ivory") head_shell();
        color("wheat") head_back();
    }
