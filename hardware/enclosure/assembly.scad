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
ANGLES = [-NECK_CABLE_MAX, -60, -45, -30, -15, 0, 15, 30, 45, 60, NECK_CABLE_MAX]; // 線の道のりを出す角度（線から決まる上限まで）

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
        // 軸を前寄り（前の壁から SERVO_AXIS.y）に置いたので、頭の底の角は、回すとふたの前の縁の外へ出る。
        // 頭の底とふたは平らで、隙間は角度で変わらない（外へ出ても胴には当たらない）。前へ傾いたときは、
        // 頭の底の前の端（軸から HEAD_AXIS_FROM_FRONT）と、ふたの前の縁（軸から SERVO_AXIS.y + WALL）の、
        // 軸に近い方で受ける。首 0° では頭の前の端が近い。その傾きを出す（いちばん大きい側）。
        d_front = min(HEAD_AXIS_FROM_FRONT, SERVO_AXIS.y + WALL);
        echo(str("モデルの値（現物で確かめていない）：頭が前へ傾いて、底がふたに触れる傾き ",
                 atan(g / d_front), " 度（軸から ", d_front, "）"));
    }
}

// 束の頭の側の留め位置（溝の右の縁へ寄せた束の中心。軸からの座標、首 0°）と、ふたの側の留め位置
TIE_HEAD = [HEAD_CABLE_X + HEAD_CABLE_SLOT / 2 - LCD_BUNDLE_D / 2, LCD_TIE_HEAD_Y];
TIE_SLIT = [LCD_TIE_SLIT_X, LID_SLIT_Y];
// 留め位置の誤差の見本（−TOL から TOL を 4 等分）
TIE_DS = [for (i = [0 : 4]) -LCD_TIE_TOL + i * LCD_TIE_TOL / 2];

// servo の本体を、束の半分の太さだけ太らせた四角（軸からの座標）。束は、この中を通れない
// （頭の底と servo の本体の上面の隙間は狭く、通ると挟まる）。角は丸めずに数える（道が長く出る、厳しい側）。
SV_HALF = [SG90_D / 2 + LCD_BUNDLE_D / 2, SG90_B / 2 + LCD_BUNDLE_D / 2];
SV_CY = -SG90_SHAFT_OFFSET;
SV_CORNERS = [[SV_HALF.x, SV_CY + SV_HALF.y], [-SV_HALF.x, SV_CY + SV_HALF.y],
              [-SV_HALF.x, SV_CY - SV_HALF.y], [SV_HALF.x, SV_CY - SV_HALF.y]];
// 線分 a→b が太らせた四角の内側（縁は含まない）を通るか。Liang-Barsky の切り取りで、点で見ずに判定する
function clip_t(p, q, t) = p == 0 ? (q <= 0 ? undef : t) : let(r = q / p) p < 0 ? [max(t[0], r), t[1]] : [t[0], min(t[1], r)];
function seg_hits(a, b) = let(d = b - a, e = 1e-6,
        t1 = clip_t(-d.x, a.x + SV_HALF.x - e, [0, 1]),
        t2 = is_undef(t1) ? undef : clip_t(d.x, SV_HALF.x - e - a.x, t1),
        t3 = is_undef(t2) ? undef : clip_t(-d.y, a.y - (SV_CY - SV_HALF.y) - e, t2),
        t4 = is_undef(t3) ? undef : clip_t(d.y, SV_CY + SV_HALF.y - e - a.y, t3))
    !is_undef(t4) && t4[1] - t4[0] > 1e-9;
function seg_clear(a, b) = !seg_hits(a, b);
// a から b までの、太らせた四角を避ける道のり（まっすぐ、角1つ、隣り合う角2つを回る道のうち、短いもの）
function around(a, b) = min(concat(
    seg_clear(a, b) ? [norm(b - a)] : [],
    [for (i = [0 : 3]) let(c = SV_CORNERS[i]) if (seg_clear(a, c) && seg_clear(c, b)) norm(c - a) + norm(b - c)],
    [for (i = [0 : 3], j = [(i + 1) % 4, (i + 3) % 4]) let(c = SV_CORNERS[i], d = SV_CORNERS[j])
        if (seg_clear(a, c) && seg_clear(c, d) && seg_clear(d, b)) norm(c - a) + norm(d - c) + norm(b - d)],
    [1e9]));

module cable_checks() {
    g = neck_gap();
    w = need(HEAD_CABLE_SLOT, "HEAD_CABLE_SLOT");
    ws = need(CABLE_SLIT_W, "CABLE_SLIT_W");
    if (!is_undef(g) && !is_undef(w) && !is_undef(ws)) {
        for (a = ANGLES) {
            d = around(rot(TIE_HEAD, a), TIE_SLIT);
            echo(str("モデルの値（現物で確かめていない）：", a, " 度で、頭の留め位置からふたの留め位置までの、servo を避けた水平の道のり ", d,
                     "、まっすぐ渡す長さ ", sqrt(d * d + g * g)));
        }
        // 束が servo の本体の上に来ない：頭の切り欠きのどの点も、軸から servo の本体の角＋束の半分の太さ＋1 より外
        rc = sqrt(pow(SG90_B / 2 + abs(SG90_SHAFT_OFFSET), 2) + pow(SG90_D / 2, 2));
        r_slot = HEAD_CABLE_X - w / 2; // 切り欠きは x ≥ これ の帯（前後にまっすぐ）
        echo(str("モデルの値（現物で確かめていない）：頭の切り欠きの軸からの距離 ", r_slot, "、servo の本体の角まで ", rc));
        assert(r_slot >= rc + LCD_BUNDLE_D / 2 + 1, "頭の切り欠きが軸に近く、首を回すと束が頭の底と servo の本体の間に挟まる");
        // ふたの留め位置（誤差の幅を含む）で、束が servo の本体の側面に触れない
        side_gap = LCD_TIE_SLIT_X - LCD_TIE_TOL - LCD_BUNDLE_D / 2 - SG90_D / 2;
        echo(str("モデルの値（現物で確かめていない）：ふたの留め位置の束と servo の本体の側面の離れ ", side_gap));
        assert(side_gap >= BOARD_GAP, "ふたの留め位置で、束が servo の本体の側面に触れる");
    }
}

// LCD の線の余り（判断：TL、2026-12-01）。線の長さ LCD_WIRE_LEN から、次の道のりを引いた値。
//   LCD の header の pin → 根元 10 → 頭の留め位置（まっすぐ）→ 底の厚み → 首（servo の本体を避けて、ふたの留め位置へ）
//   → ふたの厚み → B2 の挿し口の上（まっすぐ）→ 根元 10
// header の pin はいちばん遠いもの、B2 の挿し口は向き（B2_HOLE_SETS）ごとにいちばん遠いもので数え、余りの少ない向きで見る。
// 束は両端で結束バンドで留める（LCD_TIE_*）。束が溝と切り込みの中で滑って張りの小さい所へ動くとはみなさない
// （摩擦と曲がりで止まりうる）。留め位置は、両端とも前後・左右に LCD_TIE_TOL の誤差の最悪で数える。
// 曲がりとたるみは式に無い。B2 の挿し口が板の後ろの端に来ると、束は J8 の曲げを避けて回る（LCD_PATH_ALLOW）。
// 角度は ±45° と、線から決まる上限 ±NECK_CABLE_MAX（その間は 5° おき）で見る。
module lcd_slack_checks() {
    g = neck_gap();
    if (!is_undef(g)) {
        hy0 = -HEAD_AXIS_FROM_FRONT;
        pin_y = hy0 + WALL + LCD_PANEL_T + LCD_PCB.z + LCD_WIRE_ROOT; // 基板の背の面から根元を立てた点
        pins = [for (i = [0 : LCD_HEADER_PINS - 1])
            [LCD_HEADER_X, pin_y, LCD_CENTER_Z + (i - (LCD_HEADER_PINS - 1) / 2) * 2.54]];
        head_at = function (h) LCD_WIRE_ROOT + max([for (p = pins) norm(p - [h.x, h.y, FLOOR])]) + FLOOR;
        lid_under = BODY_IN.z - LID_LIP - FIT;
        need_at = function (a, H, h, q) let(pa = rot(h, a), d = around(pa, q),
                qb = [SERVO_AXIS.x + q.x, SERVO_AXIS.y + q.y, lid_under])
            (LID_TOP - lid_under) + LCD_PATH_ALLOW + LCD_WIRE_ROOT + head_at(h) + sqrt(d * d + g * g)
            + max([for (c = H) norm([c.x, c.y, B2_HOLE_Z] - qb)]);
        // 頭の側は前後（y）にだけずれる（束は溝の右の縁へ寄せて留める）。ふたの側は左右（x）にだけずれる
        // （束は切り込みの前と後ろの穴の間で幅の真ん中に来る）
        worst = function (A) LCD_WIRE_LEN - max([for (H = B2_HOLE_SETS, a = [A, -A], dh = TIE_DS, dq = TIE_DS)
            need_at(a, H, TIE_HEAD + [0, dh], TIE_SLIT + [dq, 0])]);
        s0 = worst(0);
        s45 = worst(45);
        smax = worst(NECK_CABLE_MAX);
        echo(str("モデルの値（現物で確かめていない）：LCD の線の余り（線 ", LCD_WIRE_LEN, " の申告から）0° ", s0,
                 "、±45° ", s45, "、±", NECK_CABLE_MAX, "° ", smax, "（下限 ", LCD_SLACK_MIN, "）"));
        assert(s45 >= LCD_SLACK_MIN[0], str("±45° で LCD の線の余りが下限を割る：", s45));
        for (A = [50 : 5 : NECK_CABLE_MAX - 1])
            assert(worst(A) >= LCD_SLACK_MIN[1], str("±", A, "° で LCD の線の余りが下限を割る：", worst(A)));
        assert(smax >= LCD_SLACK_MIN[1], str("±", NECK_CABLE_MAX, "° で LCD の線の余りが下限を割る：", smax));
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
