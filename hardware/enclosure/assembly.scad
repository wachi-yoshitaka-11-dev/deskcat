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
//   2. 傾き：頭がホーンの上で傾いたとき、頭の底が servo の本体の角に触れる角度と、頭が前へ傾いて底がふたに触れる角度と、
//      底がふたの留め具のレバーの上の板に触れる角度
//   3. 線：頭の留め位置からふたの留め位置までの道のり（回す角度ごと）と、LCD の線の余り（束の太さ LCD_BUNDLE_DS ごと）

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
        // ふたの留め具のレバーの上の板と軸の受けは、ふたの上から LEVER_TOP_FLOAT + LEVER_TOP_T 出る。頭が回って掃く円（軸から r_head）の
        // 中に入る所の高さの隙間と、頭が傾いてそこに触れる傾きを出す（左右は軸の x で鏡なので、左で数える）。
        // 傾くと軸から遠い点ほど下がるので、触れる傾きは、レバーが円の中に入るなら円の縁（r_head）で数える（いちばん小さい側）
        gl = g - LEVER_TOP_FLOAT - LEVER_TOP_T;
        r_head = norm([HEAD_W / 2, max(HEAD_AXIS_FROM_FRONT, HEAD_D - HEAD_AXIS_FROM_FRONT)]);
        lever_tops = concat([[[-WALL - FIT - LEVER_T, LEVER_AXIS[0] - LEVER_KNUCKLE_R], LEVER_Y]],
                            [for (k = LEVER_KNUCKLES) [[LEVER_AXIS[0] - LEVER_KNUCKLE_R, LEVER_AXIS[0] + LEVER_KNUCKLE_R], k]]);
        dl = min([for (r = lever_tops) norm([max(r[0][0] - SERVO_AXIS.x, SERVO_AXIS.x - r[0][1], 0), max(r[1][0] - SERVO_AXIS.y, SERVO_AXIS.y - r[1][1], 0)])]);
        assert(gl > 0, "頭の底が、ふたの留め具のレバーの上の板に当たる");
        echo(str("モデルの値（現物で確かめていない）：頭の底と、ふたの留め具のレバーの上の板の隙間 ", gl,
                 "。頭が掃く円（軸から ", r_head, "）とレバーのいちばん近い所（軸から ", dl, "）",
                 dl < r_head ? str("。頭が傾いてレバーに触れる傾き（円の縁で数えた下限） ", atan(gl / r_head), " 度") : "。頭の掃く円の外"));
    }
}

// 束の頭の側の留め位置（溝の右の縁へ寄せた束の中心。軸からの座標、首 0°）と、ふたの側の留め位置
// （切り込みの LCD_TIE_SLIT_SIDE の縁へ寄せた束の中心）。どちらも束の太さ d で決まる
function tie_head(d) = [HEAD_CABLE_X + HEAD_CABLE_SLOT / 2 - d / 2, LCD_TIE_HEAD_Y];
function tie_slit(d) = [LCD_TIE_SLIT_X, LID_SLIT_Y + LCD_TIE_SLIT_SIDE * (CABLE_SLIT_W - d) / 2];
// 留め位置の誤差の見本（−TOL から TOL を 4 等分）
TIE_DS = [for (i = [0 : 4]) -LCD_TIE_TOL + i * LCD_TIE_TOL / 2];
// 両端の、寄せた縁に直交する向きの誤差の見本（刷った縁の位置のずれ。両端と真ん中。頭は x、ふたは y）
EDGE_DS = [-LCD_TIE_EDGE_TOL, 0, LCD_TIE_EDGE_TOL];

// servo の本体を、束の半分の太さだけ太らせた四角（軸からの座標）。束は、この中を通れない
// （頭の底と servo の本体の上面の隙間は狭く、通ると挟まる）。角は丸めずに数える（道が長く出る、厳しい側）。
function sv_half(d) = [SG90_D / 2 + d / 2, SG90_B / 2 + d / 2];
SV_CY = -SG90_SHAFT_OFFSET;
function sv_corners(d) = let(h = sv_half(d)) [[h.x, SV_CY + h.y], [-h.x, SV_CY + h.y], [-h.x, SV_CY - h.y], [h.x, SV_CY - h.y]];
// 線分 a→b が太らせた四角の内側（縁は含まない）を通るか。Liang-Barsky の切り取りで、点で見ずに判定する
function clip_t(p, q, t) = p == 0 ? (q <= 0 ? undef : t) : let(r = q / p) p < 0 ? [max(t[0], r), t[1]] : [t[0], min(t[1], r)];
function seg_hits(a, b, d) = let(h = sv_half(d), v = b - a, e = 1e-6,
        t1 = clip_t(-v.x, a.x + h.x - e, [0, 1]),
        t2 = is_undef(t1) ? undef : clip_t(v.x, h.x - e - a.x, t1),
        t3 = is_undef(t2) ? undef : clip_t(-v.y, a.y - (SV_CY - h.y) - e, t2),
        t4 = is_undef(t3) ? undef : clip_t(v.y, SV_CY + h.y - e - a.y, t3))
    !is_undef(t4) && t4[1] - t4[0] > 1e-9;
function seg_clear(a, b, d) = !seg_hits(a, b, d);
// a から b までの、太らせた四角を避ける道のり（まっすぐ、角1つ、隣り合う角2つを回る道のうち、短いもの）
function around(a, b, d) = let(cs = sv_corners(d)) min(concat(
    seg_clear(a, b, d) ? [norm(b - a)] : [],
    [for (i = [0 : 3]) let(c = cs[i]) if (seg_clear(a, c, d) && seg_clear(c, b, d)) norm(c - a) + norm(b - c)],
    [for (i = [0 : 3], j = [(i + 1) % 4, (i + 3) % 4]) let(c = cs[i], e = cs[j])
        if (seg_clear(a, c, d) && seg_clear(c, e, d) && seg_clear(e, b, d)) norm(c - a) + norm(e - c) + norm(b - e)],
    [1e9]));

module cable_checks() {
    g = neck_gap();
    w = need(HEAD_CABLE_SLOT, "HEAD_CABLE_SLOT");
    ws = need(CABLE_SLIT_W, "CABLE_SLIT_W");
    if (!is_undef(g) && !is_undef(w) && !is_undef(ws)) {
        for (bd = LCD_BUNDLE_DS) {
            for (a = ANGLES) {
                d = around(rot(tie_head(bd), a), tie_slit(bd), bd);
                echo(str("モデルの値（現物で確かめていない）：束 ", bd, "、", a, " 度で、頭の留め位置からふたの留め位置までの、servo を避けた水平の道のり ", d,
                         "、まっすぐ渡す長さ ", sqrt(d * d + g * g)));
            }
        }
        dmax = max(LCD_BUNDLE_DS);
        assert(min(LCD_BUNDLE_DS) > 0 && dmax <= w, "数える束の太さが、頭の底の溝の幅に入らない");
        // 束が servo の本体の上に来ない：頭の切り欠きのどの点も、軸から servo の本体の角＋束の半分の太さ＋1 より外
        rc = sqrt(pow(SG90_B / 2 + abs(SG90_SHAFT_OFFSET), 2) + pow(SG90_D / 2, 2));
        r_slot = HEAD_CABLE_X - w / 2; // 切り欠きは x ≥ これ の帯（前後にまっすぐ）
        echo(str("モデルの値（現物で確かめていない）：頭の切り欠きの軸からの距離 ", r_slot, "、servo の本体の角まで ", rc));
        assert(r_slot >= rc + dmax / 2 + 1, "頭の切り欠きが軸に近く、首を回すと束が頭の底と servo の本体の間に挟まる");
        // ふたの留め位置（誤差の幅を含む）で、束が servo の本体の側面に触れない
        side_gap = LCD_TIE_SLIT_X - LCD_TIE_TOL - dmax / 2 - SG90_D / 2;
        echo(str("モデルの値（現物で確かめていない）：ふたの留め位置の束（太さ ", dmax, "）と servo の本体の側面の離れ ", side_gap));
        assert(side_gap >= BOARD_GAP, "ふたの留め位置で、束が servo の本体の側面に触れる");
    }
}

// LCD の線の余り（判断：TL、2026-12-01）。線の長さ LCD_WIRE_LEN から、次の道のりを引いた値。
//   LCD の header の pin → 根元 10 → 頭の留め位置（まっすぐ）→ 底の厚み → 首（servo の本体を避けて、ふたの留め位置へ）
//   → ふたの厚み → B2 の挿し口の上（まっすぐ）→ 根元 10
// header の pin はいちばん遠いもの、B2 の挿し口は向き（B2_HOLE_SETS）ごとにいちばん遠いもので数え、余りの少ない向きで見る。
// 束は両端で留め（頭の側は結束バンド、ふたの側はねじりっこ）、縁の片方へ寄せる（LCD_TIE_*）。束が溝と切り込みの中で滑って
// 張りの小さい所へ動くとはみなさない（摩擦と曲がりで止まりうる）。寄せた向きの位置は束の太さで決まり、縁に沿う向きには
// LCD_TIE_TOL の誤差の最悪で数える（頭は前後、ふたは左右）。両端とも、刷った縁の位置のずれ LCD_TIE_EDGE_TOL を
// 縁に直交する向き（頭は左右、ふたは前後）にも見込み、その最悪で数える（判断：TL、2026-12-07）。束の太さは測っていないので、LCD_BUNDLE_DS のどの太さでも通す。
// 曲がりとたるみは式に無い。B2 の挿し口が板の後ろの端に来ると、束は J8 の曲げを避けて回る（LCD_PATH_ALLOW）。
// 毎回の確かめは、±45° と、線から決まる上限 ±NECK_CABLE_MAX と、その間の 5° おきで見る（1° おきは時間がかかるため）。
// -D SCAN_THETA=true を渡すと、束の太さごとに、余りを ±46° から 1° おきに見て下限を保ついちばん大きい角度を全部の束について
// ECHO に出してから、いちばん低いものが NECK_CABLE_MAX＋1 以上であること（上限は走査の角度から 1° 下げた値）を assert する。
// 走査は、余りの assert より先に行う（下限を割る太さでも、全部の束の角度を出すため）。NECK_CABLE_MAX を出し直すときと、束の太さを測って数え直すときに使う（数分かかる）。
SCAN_THETA = false;
module lcd_slack_checks() {
    g = neck_gap();
    // tie_head と tie_slit は HEAD_CABLE_SLOT と CABLE_SLIT_W を使うので、cable_checks と同じく TBD では数えない
    w = need(HEAD_CABLE_SLOT, "HEAD_CABLE_SLOT");
    ws = need(CABLE_SLIT_W, "CABLE_SLIT_W");
    if (!is_undef(g) && !is_undef(w) && !is_undef(ws)) {
        hy0 = -HEAD_AXIS_FROM_FRONT;
        pin_y = hy0 + WALL + LCD_PANEL_T + LCD_PCB.z + LCD_WIRE_ROOT; // 基板の背の面から根元を立てた点
        pins = [for (i = [0 : LCD_HEADER_PINS - 1])
            [LCD_HEADER_X, pin_y, LCD_CENTER_Z + (i - (LCD_HEADER_PINS - 1) / 2) * 2.54]];
        head_at = function (h) LCD_WIRE_ROOT + max([for (p = pins) norm(p - [h.x, h.y, FLOOR])]) + FLOOR;
        lid_under = BODY_IN.z - LID_LIP - FIT;
        need_at = function (a, H, h, q, bd) let(pa = rot(h, a), d = around(pa, q, bd),
                qb = [SERVO_AXIS.x + q.x, SERVO_AXIS.y + q.y, lid_under])
            (LID_TOP - lid_under) + LCD_PATH_ALLOW + LCD_WIRE_ROOT + head_at(h) + sqrt(d * d + g * g)
            + max([for (c = H) norm([c.x, c.y, B2_HOLE_Z] - qb)]);
        worst = function (A, bd) LCD_WIRE_LEN - max([for (H = B2_HOLE_SETS, a = [A, -A], dh = TIE_DS, dq = TIE_DS, dx = EDGE_DS, dy = EDGE_DS)
            need_at(a, H, tie_head(bd) + [dx, dh], tie_slit(bd) + [dq, dy], bd)]);
        // 走査：束ごとの角度を先に全部出してから、いちばん低いものに1回 assert する（どの束で割っても、ほかの束の角度も出す）。
        // NECK_CABLE_MAX は走査の角度から 1° 下げた値なので、どの束の角度も NECK_CABLE_MAX＋1 以上であることを求める。
        if (SCAN_THETA) {
            tops = [for (bd = LCD_BUNDLE_DS) let(bad = [for (A = [46 : 1 : 120]) if (worst(A, bd) < LCD_SLACK_MIN[1]) A])
                len(bad) == 0 ? 120 : bad[0] - 1];
            for (i = [0 : len(LCD_BUNDLE_DS) - 1])
                echo(str("モデルの値（現物で確かめていない）：束 ", LCD_BUNDLE_DS[i], " で、余りが下限を保ついちばん大きい角度 ",
                         tops[i] >= 120 ? ">= 120" : tops[i],
                         tops[i] < NECK_CABLE_MAX + 1 ? str("（NECK_CABLE_MAX＋1＝", NECK_CABLE_MAX + 1, " より下。下限を割る）") : ""));
            assert(min(tops) >= NECK_CABLE_MAX + 1, str("1° おきの走査で、いちばん低い角度 ", min(tops), " が NECK_CABLE_MAX＋1＝",
                   NECK_CABLE_MAX + 1, " より下（どこかの束で、NECK_CABLE_MAX までに LCD の線の余りが下限を割る）"));
        }
        for (bd = LCD_BUNDLE_DS) {
            s0 = worst(0, bd);
            s45 = worst(45, bd);
            smax = worst(NECK_CABLE_MAX, bd);
            echo(str("モデルの値（現物で確かめていない）：束 ", bd, " で、LCD の線の余り（線 ", LCD_WIRE_LEN, " の申告から）0° ", s0,
                     "、±45° ", s45, "、±", NECK_CABLE_MAX, "° ", smax, "（下限 ", LCD_SLACK_MIN, "）"));
            assert(s45 >= LCD_SLACK_MIN[0], str("束 ", bd, "、±45° で LCD の線の余りが下限を割る：", s45));
            for (A = [50 : 5 : NECK_CABLE_MAX - 1])
                assert(worst(A, bd) >= LCD_SLACK_MIN[1], str("束 ", bd, "、±", A, "° で LCD の線の余りが下限を割る：", worst(A, bd)));
            assert(smax >= LCD_SLACK_MIN[1], str("束 ", bd, "、±", NECK_CABLE_MAX, "° で LCD の線の余りが下限を割る：", smax));
        }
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
