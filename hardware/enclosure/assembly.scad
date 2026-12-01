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

// 線の出口の位置（頭の座標）を、首の角度 a だけ回した点
function exit_at(a) = rot([HEAD_CABLE_X, HEAD_CABLE_Y], a);
// ふたの切り込みの中の、束の中心が来られる点のうち、回した出口にいちばん近い点（軸からの座標）
function slit_point(pa) = [min(max(pa.x, LID_SLIT_X0 + CABLE_SLIT_W / 2), BODY_IN.x - SERVO_AXIS.x), LID_SLIT_Y];

module cable_checks() {
    g = neck_gap();
    w = need(HEAD_CABLE_SLOT, "HEAD_CABLE_SLOT");
    ws = need(CABLE_SLIT_W, "CABLE_SLIT_W");
    if (!is_undef(g) && !is_undef(w) && !is_undef(ws)) {
        for (a = ANGLES) {
            pa = exit_at(a);
            d = norm(pa - slit_point(pa));
            echo(str("モデルの値（現物で確かめていない）：", a, " 度で、線の出口どうしの水平の離れ ", d,
                     "、まっすぐ渡す長さ ", sqrt(d * d + g * g)));
        }
        // 束が servo の本体の上（頭の底との隙間は狭い）に来ない：出口の中心は、どの角度でも
        // servo の本体の角より、束の半分の太さ＋1 だけ外にある（出口は軸の周りの円を回る）
        rc = sqrt(pow(SG90_B / 2 + abs(SG90_SHAFT_OFFSET), 2) + pow(SG90_D / 2, 2));
        r_exit = norm([HEAD_CABLE_X, HEAD_CABLE_Y]);
        echo(str("モデルの値（現物で確かめていない）：線の出口の軸からの距離 ", r_exit, "、servo の本体の角まで ", rc));
        assert(r_exit >= rc + LCD_BUNDLE_D / 2 + 1, "線の出口が軸に近く、首を回すと束が頭の底と servo の本体の間に挟まる");
    }
}

// LCD の線の余り（判断：TL、2026-12-01）。線の長さ LCD_WIRE_LEN から、次の道のりを引いた値。
//   LCD の header の pin → 根元 10 → 頭の底の出口（まっすぐ）→ 底の厚み → 首（ふたの切り込みの、いちばん近い点へまっすぐ）
//   → ふたの厚み → B2 の挿し口の上（まっすぐ）→ 根元 10
// header の pin はいちばん遠いもの、B2 の挿し口は B2 の四隅のいちばん遠いもの（挿し口の向きを決めていないので厳しい側）で数える。
// 曲がりとたるみは式に無い。B2 の挿し口が板の後ろの端に来ると、束は J8 の曲げを避けて回る（LCD_PATH_ALLOW）。
module lcd_slack_checks() {
    g = neck_gap();
    if (!is_undef(g)) {
        hy0 = -HEAD_AXIS_FROM_FRONT;
        pin_y = hy0 + WALL + LCD_PANEL_T + LCD_PCB.z + LCD_WIRE_ROOT; // 基板の背の面から根元を立てた点
        pins = [for (i = [0 : LCD_HEADER_PINS - 1])
            [LCD_HEADER_X, pin_y, LCD_CENTER_Z + (i - (LCD_HEADER_PINS - 1) / 2) * 2.54]];
        head = LCD_WIRE_ROOT + max([for (p = pins) norm(p - [HEAD_CABLE_X, HEAD_CABLE_Y, FLOOR])]) + FLOOR;
        lid_under = BODY_IN.z - LID_LIP - FIT;
        corners = [for (x = [B2_POS.x, B2_POS.x + B2_PLAN.x], y = [B2_POS.y, B2_POS.y + B2_PLAN.y]) [x, y, B2_HOLE_Z]];
        need_at = function (a) let(pa = exit_at(a), q = slit_point(pa), d = norm(pa - q),
                                   qb = [SERVO_AXIS.x + q.x, SERVO_AXIS.y + q.y, lid_under])
            head + sqrt(d * d + g * g) + (LID_TOP - lid_under)
            + max([for (c = corners) norm(c - qb)]) + LCD_PATH_ALLOW + LCD_WIRE_ROOT;
        s0 = LCD_WIRE_LEN - need_at(0);
        s45 = LCD_WIRE_LEN - max(need_at(45), need_at(-45));
        s90 = LCD_WIRE_LEN - max(need_at(90), need_at(-90));
        echo(str("モデルの値（現物で確かめていない）：LCD の線の余り（線 ", LCD_WIRE_LEN, " の申告から）0° ", s0,
                 "、±45° ", s45, "、±90° ", s90, "（下限 ", LCD_SLACK_MIN, "）。頭の中の道のり ", head));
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
