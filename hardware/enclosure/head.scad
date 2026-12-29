// DeskCat の頭（#829）。寸法は params.scad だけに置く。
//
// 部品：
//   head_shell()  頭の殻（前の面に LCD の窓、内側に LCD のボス、底にホーンの受け、上に耳）
//   head_back()   背のふた（差し込む。LCD と線へ触れるときに外す）
//   head_cone(i)  頭留めの駒（床の中心の穴に置き、ホーンの真ん中のねじで頭をホーンへ押さえる。i は番号−1）
// 出力は PART で選ぶ（"shell"、"back"、"cone"、"assembly"）。
// 頭の座標：x＝servo の軸から右、y＝軸から後ろ、z＝頭の底の下面から上。

include <params.scad>
include <lib.scad>

PART = "assembly";

$fn = 48;

HY0 = -HEAD_AXIS_FROM_FRONT; // 殻の前の面
HY1 = HY0 + HEAD_D;          // 殻の背の面

// 前から見た形（角を HEAD_R で丸める）。inset だけ内へ寄せる。
module head_profile(inset) {
    w = HEAD_W - 2 * inset;
    rr = HEAD_R - inset;
    translate([-w / 2, inset]) offset(r = rr) offset(delta = -rr) square([w, HEAD_SHELL_H - 2 * inset]);
}

// 前から見た形の、厚み t の板を y に置く（y から後ろへ t）。
module head_slab(y, inset, t = 0.01) {
    translate([0, y + t, 0]) rotate([90, 0, 0]) linear_extrude(t) head_profile(inset);
}

// 前から見た形を前の面から後ろへ押し出し、前の面の縁を HEAD_FRONT_R で丸める。inset だけ内へ寄せ、
// 縁の丸めは外と同じ中心にする（壁の厚みを縁でも保つ）。奥行きは前の面（inset だけ後ろ）から、背の面の先まで。
module head_outline(inset = 0) {
    rf = max(HEAD_FRONT_R - inset, 0.5);
    y0 = HY0 + inset;
    dd = HEAD_D - inset + (inset > 0 ? 1 : 0);
    hull() {
        for (a = [0 : 15 : 90]) head_slab(y0 + rf * (1 - cos(a)), inset + rf * (1 - sin(a)));
        head_slab(y0 + rf, inset, dd - rf);
    }
}

// コンセプト画像の耳（見た目だけ）。前の面を立て、後ろへ厚くして横から見て三角にする。
module ear_solid(xc, yf) {
    hull() {
        // 根元：前の面から後ろへ EAR_LEN の長さの、前の角を丸めた板
        translate([xc, yf, HEAD_SHELL_H - HEAD_R]) hull() {
            translate([0, EAR_FRONT, 0]) scale([EAR_BASE / 2, EAR_FRONT, 1]) cylinder(r = 1, h = 1);
            translate([0, EAR_LEN - 1, 0]) scale([EAR_BASE / 2, 1, 1]) cylinder(r = 1, h = 1);
        }
        translate([xc, yf + EAR_TIP_R * 0.8, HEAD_H - EAR_TIP_R]) scale([1, 0.8, 1]) sphere(r = EAR_TIP_R);
    }
}

module ears() {
    for (s = [-1, 1]) {
        xc = s * (HEAD_W / 2 - EAR_INSET - EAR_BASE / 2);
        yf = HY0 + EAR_Y;
        ear_solid(xc, yf);
    }
}

// LCD の基板の中心は、頭の x＝0（軸の上）、z＝LCD_CENTER_Z に置く。
// 前の面の窓は、見える領域（VA）に合わせる。VA は短い辺の向きでは真ん中にある。
module lcd_window() {
    w = LCD_VA.x + 2 * LCD_WINDOW_MARGIN;
    h = LCD_VA.y + 2 * LCD_WINDOW_MARGIN;
    translate([LCD_VA_X - w / 2, HY0 - 1, LCD_CENTER_Z - h / 2])
        cube([w, WALL + 2, h]);
}

// ボスがタッチパネルの外形に掛からないこと（遠い端の側の穴が近い）。
module check_lcd_bosses() {
    far_gap = LCD_PANEL_FROM_FAR_END - LCD_HOLE_FROM_FAR_END - LCD_BOSS_D / 2;
    near_gap = (LCD_PCB.x - LCD_PANEL_FROM_FAR_END - LCD_PANEL.x)
             - (LCD_PCB.x - LCD_HOLE_FROM_FAR_END - LCD_HOLE_PITCH.x) - LCD_BOSS_D / 2;
    echo(str("LCD のボスとタッチパネルの隙間: 遠い端 ", far_gap, "、header の側 ", near_gap));
    assert(far_gap > 0, "LCD のボスが遠い端の側でタッチパネルに掛かる");
    assert(near_gap > 0, "LCD のボスが header の側でタッチパネルに掛かる");
}
check_lcd_bosses();

// LCD のねじ（タッピンねじ 2.6×6）の先が、前の壁の中の下穴に収まり、壁を貫かないこと。
module check_lcd_screw() {
    tip = LCD_SCREW_L - LCD_PCB.z - LCD_PANEL_T; // ねじの先が、前の壁の内側の面から入る量
    echo(str("モデルの値（現物で確かめていない）：LCD のねじの先が前の壁に入る量 ", tip,
             "、壁の中の下穴の深さ ", LCD_PILOT_INTO_WALL, "、下穴の奥に残る壁 ", WALL - LCD_PILOT_INTO_WALL));
    assert(LCD_PILOT_INTO_WALL > tip, "LCD のねじの先が、前の壁の中の下穴の底に当たる");
    assert(WALL - LCD_PILOT_INTO_WALL >= LCD_WALL_SKIN_MIN, "LCD の下穴の奥に残る前の壁が薄すぎる");
}
check_lcd_screw();

// LCD のボスの下穴を、前の壁の中へ LCD_PILOT_INTO_WALL だけ伸ばす（殻からくり抜く）。
module lcd_pilots_in_wall() {
    hole = need(LCD_SCREW_HOLE_D, "LCD_SCREW_HOLE_D");
    if (!is_undef(hole))
        for (sx = [-1, 1], sz = [-1, 1])
            translate([LCD_HOLE_X + sx * LCD_HOLE_PITCH.x / 2, HY0 + WALL - LCD_PILOT_INTO_WALL, LCD_CENTER_Z + sz * LCD_HOLE_PITCH.y / 2])
                rotate([-90, 0, 0]) cylinder(d = hole, h = LCD_PILOT_INTO_WALL + 0.1);
}

// LCD の取付穴に合うボス。前の壁の内側から、基板の前の面まで。
module lcd_bosses() {
    hole = need(LCD_SCREW_HOLE_D, "LCD_SCREW_HOLE_D");
    if (!is_undef(hole))
        for (sx = [-1, 1], sz = [-1, 1])
            translate([LCD_HOLE_X + sx * LCD_HOLE_PITCH.x / 2, HY0 + WALL, LCD_CENTER_Z + sz * LCD_HOLE_PITCH.y / 2])
                rotate([-90, 0, 0]) difference() {
                    cylinder(d = LCD_BOSS_D, h = LCD_PANEL_T);
                    translate([0, 0, -0.1]) cylinder(d = hole, h = LCD_PANEL_T + 0.2);
                }
}

// 底の下面の、ホーンの受け。溝と凹みを、帯の差 HOLD_FIT で掘る。長い腕は前後の向き、A（長い方）を前に置く。
// 受けの深さは腕の厚み（HORN_T）。床の上の面と受けの天井（z＝HORN_RECESS）は動かさず、受けのまわりの台（horn_boss）で底を HEAD_FLOOR_DROP 下げる。
// 中心には、ねじを通し、頭留めの駒を受ける穴を通す。
module horn_seat() {
    if (!is_undef(need(HORN_ARM_LONG, "HORN_ARM_LONG")))
        translate([0, 0, -HEAD_FLOOR_DROP - 0.1]) linear_extrude(HORN_T + 0.1) rotate([0, 0, 90]) hold_seat_2d(HOLD_FIT);
    translate([0, 0, -HEAD_FLOOR_DROP - 1]) cylinder(d = HORN_CENTER_HOLE_D, h = FLOOR + HEAD_FLOOR_DROP + 2);
}
module horn_boss() {
    if (!is_undef(need(HORN_ARM_LONG, "HORN_ARM_LONG")))
        translate([0, 0, -HEAD_FLOOR_DROP]) linear_extrude(HEAD_FLOOR_DROP + 0.01) rotate([0, 0, 90]) offset(r = HOLD_BOSS_WALL, $fn = 32) hold_seat_2d(HOLD_FIT);
}
// 受けのまわりの台は、頭のいちばん低い所。台の下面と、ふた・servo の本体の上面の隙間を確かめる（assembly.scad の neck_checks は頭の z＝0 で数える）
module check_horn_boss_gap() {
    assert(HEAD_FLOOR_DROP >= 0, "受けの深さが腕の厚みより深い（台が負になる）");
    g = neck_gap_boss();
    echo(str("モデルの値（現物で確かめていない）：受けのまわりの台の下面と、ふたの隙間 ", g, "、servo の本体の上面の隙間 ", g - SG90_BODY_ABOVE_EAR));
    assert(g - SG90_BODY_ABOVE_EAR > 0, "受けのまわりの台が servo の本体の上面に当たる");
    // 台が本体の上面に触れる傾きの下限。本体の上面でいちばん遠い角（軸から rc）を台が覆うときに、この傾きになる（覆うかは首の角度で変わる）
    off = need(SG90_SHAFT_OFFSET, "SG90_SHAFT_OFFSET");
    if (!is_undef(off)) {
        rc = sqrt(pow(SG90_B / 2 + abs(off), 2) + pow(SG90_D / 2, 2));
        echo(str("モデルの値（現物で確かめていない）：受けのまわりの台が servo の本体の上面に触れる傾きの下限 ",
                 atan((g - SG90_BODY_ABOVE_EAR) / rc), " 度（台が軸から ", rc, " の角を覆うとき）"));
    }
}
check_horn_boss_gap();
// 受けの台の、軸からの左右（x）の広がり（短い腕の溝の端＋台の幅）。凹みと長い腕の溝の幅はこれより内（assert）
function horn_boss_x() = HORN_ARM_SHORT + HOLD_SHORT_CLR + HOLD_BOSS_WALL;

// 底の右の、線を通す切り欠き。前の端（出口）は (HEAD_CABLE_X, HEAD_CABLE_Y) で、そこから背の縁まで前後に
// まっすぐ開け、頭の中の束を背の開口から挿したまま滑り込ませる。header は横向きの右の辺にある（firmware/esp32/src/display.rs）。
// 束は、溝の右の床に前後に並べた穴2つの間の橋へ結束バンドで留め、溝の右の縁へ寄せる（留め位置は LCD_TIE_HEAD_Y）。
module cable_slot() {
    w = need(HEAD_CABLE_SLOT, "HEAD_CABLE_SLOT");
    if (!is_undef(w)) {
        hull() {
            translate([HEAD_CABLE_X, HEAD_CABLE_Y, -1]) cylinder(d = w, h = FLOOR + 2);
            translate([HEAD_CABLE_X - w / 2, HY1 + 1 - 0.01, -1]) cube([w, 0.01, FLOOR + 2]);
        }
        for (y = head_tie_holes_y()) translate([head_tie_holes_x(w), y, -1]) cylinder(d = LCD_TIE_HOLE_D, h = FLOOR + 2);
    }
}
// 頭の留め穴の中心。溝の右の縁から LCD_TIE_HOLE_GAP 離し、留め位置の前と後ろに橋の幅だけ離して並べる
function head_tie_holes_x(w) = HEAD_CABLE_X + w / 2 + LCD_TIE_HOLE_GAP + LCD_TIE_HOLE_D / 2;
function head_tie_holes_y() = [for (s = [-1, 1]) LCD_TIE_HEAD_Y + s * (LCD_TIE_HOLE_GAP + LCD_TIE_HOLE_D) / 2];

// 切り欠きが、ホーンの受けの溝と中心の穴に掛からない（溝の縁から 1 以上）。
module check_cable_slot() {
    w = need(HEAD_CABLE_SLOT, "HEAD_CABLE_SLOT");
    if (!is_undef(w)) {
        // 切り欠きは前後にまっすぐ背の縁まで通るので、受けの台の左右の広がり（horn_boss_x）との離れで見る
        long = horn_boss_x();
        assert(HORN_HUB_R + HOLD_HUB_CLR + HOLD_BOSS_WALL <= long && (max([for (p = HORN_LONG_A_W) p[1]]) + HOLD_LOOSE) / 2 + HOLD_BOSS_WALL <= long,
               "受けの台の左右の広がりを、短い腕の溝で数えられない");
        gap = HEAD_CABLE_X - w / 2 - long;
        echo(str("モデルの値（現物で確かめていない）：頭の底の線の切り欠きと、ホーンの受けの溝の離れ ", gap));
        assert(gap >= 1, "頭の底の線の切り欠きが、ホーンの受けの溝に近すぎる");
        // 留め位置（誤差の幅を含む）が溝の前の端より後ろにあり、留め穴が頭の右の壁とホーンの受けから離れる
        assert(LCD_TIE_HEAD_Y - LCD_TIE_TOL >= HEAD_CABLE_Y, "頭の留め位置が溝の前の端より前に来る");
        // 背のふたの差し込みの縁（head_back の BACK_LIP の帯）は、背の開口の前に BACK_LIP の幅で床に載るので、その帯より前に置く
        assert(max(head_tie_holes_y()) + LCD_TIE_HOLE_D / 2 <= HY1 - WALL - BACK_LIP, "頭の留め穴の後ろの縁が、背のふたの差し込みの縁の帯（HY1 − WALL − BACK_LIP）に掛かる");
        assert(head_tie_holes_x(w) + LCD_TIE_HOLE_D / 2 + VENT_EDGE <= HEAD_W / 2 - WALL, "頭の留め穴が右の壁に近い");
        assert(head_tie_holes_x(w) - LCD_TIE_HOLE_D / 2 >= long + 1, "頭の留め穴がホーンの受けの台に近い");
    }
}
check_cable_slot();

module head_shell() {
    difference() {
        union() {
            head_outline();
            ears();
            horn_boss();
        }
        // 殻の中を、耳の付け根ごとくり抜く（耳が殻の中を埋めないように）
        head_outline(WALL);
        lcd_window();
        lcd_pilots_in_wall();
        horn_seat();
        cable_slot();
        // 背を開ける（背のふたは別の部品）
        translate([-HEAD_W / 2 - 1, HY1 - WALL, -1]) cube([HEAD_W + 2, WALL + 1, HEAD_SHELL_H + 2]);
    }
    lcd_bosses();
}

module head_back() {
    difference() {
        intersection() {
            head_outline();
            translate([-HEAD_W / 2 - 1, HY1 - WALL, -1]) cube([HEAD_W + 2, WALL, HEAD_SHELL_H + 2]);
        }
        for (m = [0, 1]) mirror([m, 0, 0]) back_grip();
    }
    // 差し込む縁
    intersection() {
        difference() {
            head_outline(WALL + LIP_FIT);
            head_outline(WALL + LIP_FIT + BACK_LIP_T);
        }
        translate([-HEAD_W / 2, HY1 - WALL - BACK_LIP, -1]) cube([HEAD_W, BACK_LIP, HEAD_SHELL_H + 2]);
    }
    for (m = [0, 1]) mirror([m, 0, 0]) back_lip_out();
}

// 右の縁の外の面から、殻の内の面より BACK_LIP_OUT 外まで出す帯。z は BACK_LIP_OUT_Z、y は縁の前の端から板まで。
// 前の端（y）と上下の端（z）は、45° の面で縁の外の面へつなぐ。1 と 0.1 は、縁と板へ食い込ませる重なり。
module back_lip_out() {
    x0 = HEAD_W / 2 - WALL - LIP_FIT; // 縁の外の面
    d = BACK_LIP_OUT + LIP_FIT;
    y0 = HY1 - WALL - BACK_LIP;
    y1 = HY1 - WALL + 0.1;
    z = BACK_LIP_OUT_Z;
    assert(z[0] - d >= HEAD_R && z[1] + d <= HEAD_SHELL_H - HEAD_R, "背のふたの縁の出が、殻の角の丸めに掛かる");
    intersection() {
        translate([0, y1, 0]) rotate([90, 0, 0]) linear_extrude(y1 - y0)
            polygon([[x0 - 1, z[0] - d], [x0, z[0] - d], [x0 + d, z[0]], [x0 + d, z[1]], [x0, z[1] + d], [x0 - 1, z[1] + d]]);
        linear_extrude(HEAD_SHELL_H)
            polygon([[x0 - 1, y0], [x0, y0], [x0 + d, y0 + d], [x0 + d, y1], [x0 - 1, y1]]);
    }
}
// 板の右の縁に掘る、爪を掛ける溝。内の端は帯の外の面に合わせ、帯の根元を板に載せたままにする。
module back_grip() {
    x = HEAD_W / 2 - WALL + BACK_LIP_OUT;
    translate([x, HY1 - WALL - 1, BACK_GRIP_Z[0]]) cube([WALL, 1 + BACK_GRIP_D, BACK_GRIP_Z[1] - BACK_GRIP_Z[0]]);
}
// 刷る向き：板の外の面をベッドに着け、縁を上に立てる
module back_print() {
    translate([0, 0, HY1]) rotate([-90, 0, 0]) head_back();
}

// 頭留めの駒。頭の座標で組んだ位置に置く。
function cone_gap(i) = (CONE_BASE_D[i] - HORN_CENTER_HOLE_D) / 2 + FLOOR - HORN_RECESS; // 駒の底とホーンの上の面のすき間（45° なので、半径の差が高さの差）
function cone_h(i) = (CONE_TOP_D - CONE_BASE_D[i]) / 2 + CONE_RIM_H;
function cone_engage(i) = HORN_SCREW_L - HORN_TOP_ABOVE_SHAFT_TIP - CONE_WEB - cone_gap(i); // ねじが軸に掛かる長さ
module head_cone(i) {
    translate([0, 0, HORN_RECESS + cone_gap(i)]) difference() {
        union() {
            cylinder(d1 = CONE_BASE_D[i], d2 = CONE_TOP_D, h = cone_h(i) - CONE_RIM_H, $fn = 96);
            translate([0, 0, cone_h(i) - CONE_RIM_H]) cylinder(d = CONE_TOP_D, h = CONE_RIM_H, $fn = 96);
        }
        translate([0, 0, -1]) cylinder(d = CONE_HOLE, h = CONE_WEB + 2, $fn = 64);
        translate([0, 0, CONE_WEB]) cylinder(d = CONE_BORE, h = cone_h(i), $fn = 64);
        for (k = [0 : i]) rotate((k - i / 2) * CONE_MARK[2] - 90) translate([CONE_MARK[1], 0, cone_h(i) - CONE_RIM_H]) cylinder(d = CONE_MARK[0], h = CONE_RIM_H + 1, $fn = 24);
    }
}
// 刷る向き：底をベッドに着け、番号の順に並べる
module cone_print() {
    for (i = [0 : len(CONE_BASE_D) - 1]) translate([i * CONE_PITCH, 0, -HORN_RECESS - cone_gap(i)]) head_cone(i);
}
// 駒の数。悪い側は、床と駒の高さ、床の穴と円すいの径の誤差を、悪い向きに重ねた値。掛かる長さは、穴の垂れの分も引く。ホーンの真ん中の上の面が腕より高いかは測っていないので、同じ高さとして数える。
module check_head_cone() {
    tol = 2 * CONE_TOL + 2 * CONE_TOL / 2;
    for (i = [0 : len(CONE_BASE_D) - 1]) {
        e = cone_engage(i) - HORN_TOP_TOL - tol - CONE_HOLE_SAG;
        echo(str("モデルの値（現物で確かめていない）：駒 ", i + 1, "　底とホーンのすき間 ", cone_gap(i), "、悪い側 ", cone_gap(i) - tol,
                 "　ねじが軸に掛かる長さ ", cone_engage(i), "、悪い側 ", e));
        // 2 は穴が垂れて 1 で空回りしたときに使うので、すき間に垂れの分を足して見る。垂れが無ければ、2 の底は悪い側でホーンに当たる
        assert(cone_gap(i) - tol + (i == 1 ? CONE_HOLE_SAG : 0) > 1e-9, "駒の底がホーンに当たり、頭を押さえない");
        // 1 は最初に試す駒で、穴が垂れていれば下限を割りうる。空回りしたら 2 に替えるので、下限は 2 で見る。
        // 3 は、1 の底がホーンに当たったときに使う。そのときの掛かりは下で見る
        if (i == 1) assert(e >= HORN_SCREW_ENGAGE_MIN - 1e-9, "ねじが軸に掛かる長さが下限を割る");
        assert(HORN_RECESS + cone_gap(i) + cone_h(i) < LCD_CENTER_Z - LCD_PCB.y / 2, "駒が LCD の基板の高さに届く");
        assert(HEAD_SHELL_H - WALL - (HORN_RECESS + cone_gap(i) + CONE_WEB) > BIT_L_MAX, "ビットが頭の中で立たない");
    }
    // 1 の底がホーンに当たるとき、ねじの頭はホーンから CONE_WEB 上にある。3 に替えると、すき間の差だけ上がる
    assert(HORN_SCREW_L - HORN_TOP_ABOVE_SHAFT_TIP - CONE_WEB - (cone_gap(2) - cone_gap(0)) - HORN_TOP_TOL - 2 * CONE_TOL >= HORN_SCREW_ENGAGE_MIN,
           "1 の底がホーンに当たって 3 に替えたとき、ねじが軸に掛かる長さが下限を割る");
    assert((HORN_SCREW_HEAD_D - CONE_HOLE - CONE_TOL) / 2 >= 0.5, "ねじの頭が駒の底に載る幅が狭い");
    assert(CONE_MARK[1] - CONE_MARK[0] / 2 > CONE_BORE / 2 && CONE_MARK[1] + CONE_MARK[0] / 2 < CONE_TOP_D / 2, "番号のくぼみが、内の穴か外の縁に掛かる");
}
check_head_cone();

// --- ホーンを抱える形 ---------------------------------------------------
// 1片の座標：x＝長い腕の向き（−x＝頭の前）、y＝短い腕の向き、z＝頭の底の下面から上（頭の中へ）。溝の深さは腕の厚みと同じで、腕の上の面は床の天井に載る。
// 長い腕は2本で形が違うので、溝も別にする。A（長い方）を前（−x）、B（短い方）を後ろ（+x）に置く。B の溝は A より短く狭いので、A は B の溝に入らない（逆には組めない）。
// 長い腕は、帯（HOLD_BAND_R）の中だけ腕の幅＋fit（負は締める）で締め、帯の外は HOLD_LOOSE の遊びで当てない。
// 帯の端は片側 45° でつなぐ（立てて刷るとき下を向く段を作らない）。短い腕は締めず、腕の幅と長さに HOLD_SHORT_CLR の遊びで沿わせる（回り止めは長い腕で受ける）。
// 真ん中の丸い所は、腕の深さの丸い凹みで逃がす。床を抜く真ん中の穴は頭と同じ HORN_CENTER_HOLE_D（上の縁に頭留めの駒が載る）。
function horn_w(t, r) = r <= t[0][0] ? t[0][1] : r >= t[len(t) - 1][0] ? t[len(t) - 1][1]
    : let (i = max([for (k = [0 : len(t) - 2]) if (t[k][0] <= r) k]))
      t[i][1] + (t[i + 1][1] - t[i][1]) * (r - t[i][0]) / (t[i + 1][0] - t[i][0]);
function band_out(r) = max(0, HOLD_BAND_R[0] - r, r - HOLD_BAND_R[1]); // 帯の外へ出た距離
function hold_long_slot_w(t, r, fit) = min(horn_w(t, r) + HOLD_LOOSE, horn_w(t, min(max(r, HOLD_BAND_R[0]), HOLD_BAND_R[1])) + fit + 2 * band_out(r));
// 溝の輪郭の r。表の点と帯の端を必ず含め、間は 0.1 刻み
function hold_sort(v) = len(v) <= 1 ? v : let (m = v[0]) concat(hold_sort([for (x = v) if (x < m) x]), [m], hold_sort([for (x = v) if (x > m) x])); // 重なりは1つに
function hold_rs(t, lend) = let (ks = hold_sort(concat([0, lend], [for (v = concat([for (p = t) p[0]], HOLD_BAND_R)) if (v > 0 && v < lend) v])))
    concat([for (s = [0 : len(ks) - 2]) let (a = ks[s], b = ks[s + 1], n = max(1, ceil((b - a) / 0.1))) for (i = [0 : n - 1]) a + (b - a) * i / n], [lend]);
// 片側（s＝+1 で +x、−1 で −x）の溝の輪郭（2D）
module hold_slot(s, wf, rs) {
    polygon(concat([for (r = rs) [s * r, wf(r) / 2]], [for (i = [len(rs) - 1 : -1 : 0]) [s * rs[i], -wf(rs[i]) / 2]]));
}
// 受けの輪郭（2D、片の座標）：長い腕 A（−x）と B（+x）の溝、短い腕の溝、真ん中の丸い所の凹み
module hold_seat_2d(fit) {
    sl = HORN_ARM_SHORT + HOLD_SHORT_CLR;     // 短い腕の溝の端（先の側だけに遊びを取る）
    check_hold_arm(HORN_LONG_A_W, HORN_ARM_LONG, fit, "A");
    check_hold_arm(HORN_LONG_B_W, HORN_ARM_LONG_B, fit, "B");
    assert(HORN_ARM_LONG > HORN_ARM_LONG_B + FIT + 1, "A が B の溝に入りうる（逆に組める）");
    hold_slot(-1, function (r) hold_long_slot_w(HORN_LONG_A_W, r, fit), hold_rs(HORN_LONG_A_W, HORN_ARM_LONG + FIT));
    hold_slot(1, function (r) hold_long_slot_w(HORN_LONG_B_W, r, fit), hold_rs(HORN_LONG_B_W, HORN_ARM_LONG_B + FIT));
    for (s = [-1, 1]) rotate([0, 0, 90]) hold_slot(s, function (r) horn_w(HORN_SHORT_W, r) + HOLD_SHORT_CLR, hold_rs(HORN_SHORT_W, sl));
    circle(r = HORN_HUB_R + HOLD_HUB_CLR, $fn = 64);
}
module check_hold_arm(t, tip, fit, name) {
    rs = hold_rs(t, tip + FIT);
    assert(HOLD_BAND_R[0] >= t[0][0] && HOLD_BAND_R[1] <= t[len(t) - 1][0], str(name, "：帯が測った範囲の外"));
    assert(HOLD_BAND_R[1] <= tip - 1, str(name, "：帯が腕の先の丸みに掛かる"));
    // 帯の中は締め、帯の端の 45° のつなぎ（HOLD_RAMP_MAX 以内）の外は、腕の幅の表＋HOLD_LOOSE で当てない
    for (r = [HOLD_BAND_R[0] : 0.25 : HOLD_BAND_R[1]]) assert(abs(hold_long_slot_w(t, r, fit) - (horn_w(t, r) + fit)) < 1e-6, str(name, "：帯の中の溝が腕の幅＋差でない：r = ", r));
    for (r = rs) if (band_out(r) >= HOLD_RAMP_MAX) assert(hold_long_slot_w(t, r, fit) >= horn_w(t, r) + HOLD_LOOSE - 1e-6, str(name, "：帯の外で溝が狭い：r = ", r));
}

if (PART == "shell") head_shell();
else if (PART == "cone") cone_print();
else if (PART == "back") back_print();
else if (PART == "assembly") {
    color("ivory") head_shell();
    color("wheat") head_back();
    color("tan") head_cone(0);
} else if (PART != "none") assert(false, str("PART が不明: ", PART));
