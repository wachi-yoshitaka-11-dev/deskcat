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
//   3. 線：頭の底の切り欠きと、ふたの切り込みの水平の離れ（回す角度ごと）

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
        // 回しても、頭の底はふたの外へ出ない（ふたの上で傾いたときの受けが、どの角度でもある）
        assert(r < min(BODY_OUT.x, BODY_OUT.y) / 2, "回すと頭の底の角がふたの外へ出る");
    }
}

module cable_checks() {
    g = neck_gap();
    w = need(HEAD_CABLE_SLOT, "HEAD_CABLE_SLOT");
    ws = need(CABLE_SLIT_W, "CABLE_SLIT_W");
    if (!is_undef(g) && !is_undef(w) && !is_undef(ws)) {
        // 頭の底の切り欠きの中心（頭の座標。head.scad の cable_slot と同じ式）
        p = [HEAD_CABLE_X, HY1 - WALL - BACK_LIP - w / 2];
        // ふたの切り込みの、頭の切り欠きにいちばん近い点（軸からの座標。body.scad の cable_slit）
        // 切り込みは軸の位置（y＝0）から後ろの縁（y＝BODY_IN.y / 2）まで。その上でいちばん近い点を取る
        for (a = ANGLES) {
            pa = rot(p, a);
            q = [HEAD_CABLE_X, min(max(pa.y, 0), BODY_IN.y / 2)];
            d = norm(pa - q);
            echo(str("モデルの値（現物で確かめていない）：", a, " 度で、線の出口どうしの水平の離れ ", d,
                     "、まっすぐ渡す長さ ", sqrt(d * d + g * g)));
        }
    }
}

neck_checks();
cable_checks();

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
