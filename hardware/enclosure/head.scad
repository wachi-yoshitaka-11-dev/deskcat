// DeskCat の頭（#829）。寸法は params.scad だけに置く。
//
// 部品：
//   head_shell()  頭の殻（前の面に LCD の窓、内側に LCD のボス、底にホーンの受け、上に耳）
//   head_back()   背のふた（差し込む。LCD と線へ触れるときに外す）
//   head_clamp()  頭留めの筒（頭の中から座金と床の中心の穴に差し、ホーンの真ん中のねじで頭をホーンへ留める）
//   head_clamp_washer() 頭留めの座金（床の上に置き、頭が浮いたときに筒の肩を 45° のすり鉢で受けて止める（抜け止め）。両面にすり鉢があり、裏表が無い）
//   screw_gauge() ホーンの真ん中のねじの太さと頭の大きさを、刷った穴に入れて知る試し片
//   hold_test()   頭の底でホーンの長い腕を溝で締めて抱える形の試し片5片。頭と同じく、床の面を縦にして刷る
// 出力は PART で選ぶ（"shell"、"back"、"clamp"、"clamp_washer"、"screw_gauge"、"hold_test"、"assembly"）。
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

// 底の下面の、ホーンの受け。試し片（hold_test）と同じ溝と凹みを、帯の差 HOLD_FIT で掘る。長い腕は前後の向き、A（長い方）を前に置く。
// 受けの深さは腕の厚み（HORN_T）。床の上の面と受けの天井（z＝HORN_RECESS）は動かさず、受けのまわりの台（horn_boss）で底を HEAD_FLOOR_DROP 下げる。
// 中心には、ホーンの中心のねじの頭を逃がす穴を通す。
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
// まっすぐ開け、頭の中の束を背の開口から挿したまま滑り込ませる。header は横向きの右の辺にある（sensor-datasheet-notes.md）。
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
    intersection() {
        head_outline();
        translate([-HEAD_W / 2 - 1, HY1 - WALL, -1]) cube([HEAD_W + 2, WALL, HEAD_SHELL_H + 2]);
    }
    // 差し込む縁
    intersection() {
        difference() {
            head_outline(WALL + LIP_FIT);
            head_outline(WALL + LIP_FIT + BACK_LIP_T);
        }
        translate([-HEAD_W / 2, HY1 - WALL - BACK_LIP, -1]) cube([HEAD_W, BACK_LIP, HEAD_SHELL_H + 2]);
    }
}

// 頭留めの筒と座金。頭の座標で組んだ位置に置く（座金の下の面が床の上の面 z＝FLOOR）。刷るときは clamp_print()、clamp_washer_print() で置く。
function clamp_lip_z() = HORN_RECESS + CLAMP_LIP_UP; // 底の縁の下の面
function clamp_neck_z() = FLOOR + CLAMP_WASHER_CS;   // 座金のくびれの穴の下の端（上のすり鉢は、くびれの上の端から上へ広がる）
// 上のすり鉢は、くびれの上の端で径 CLAMP_WASHER_HOLE、上へ 45° で広がる。肩は筒の外径から 45° で広がる。
// 肩の下の端（径 CLAMP_OD）の高さは、すり鉢の面を径 CLAMP_OD まで下へ延ばした高さに、すき間 CLAMP_SHOULDER_GAP を足した高さ。
// 縁がホーンに載ったとき、肩はすり鉢から CLAMP_SHOULDER_GAP 上にあり、頭がその分浮くと肩がすり鉢に面で当たる
function clamp_shoulder_z() = clamp_neck_z() + CLAMP_WASHER_NECK - (CLAMP_WASHER_HOLE - CLAMP_OD) / 2 + CLAMP_SHOULDER_GAP;
module head_clamp() {
    z0 = clamp_lip_z();
    zs = clamp_shoulder_z();
    top = zs + CLAMP_SHOULDER_H;
    difference() {
        union() {
            translate([0, 0, z0]) cylinder(d = CLAMP_OD, h = zs - z0, $fn = 64);
            translate([0, 0, zs]) cylinder(d1 = CLAMP_OD, d2 = CLAMP_OD + 2 * CLAMP_SHOULDER_H, h = CLAMP_SHOULDER_H, $fn = 64);
        }
        // 筒の内（ねじの頭が入る）と、底の縁の穴（ねじ山が通る）。どちらも試し片と同じ $fn
        translate([0, 0, z0 + CLAMP_LIP_T]) cylinder(d = CLAMP_BORE, h = top, $fn = 64);
        translate([0, 0, z0 - 1]) cylinder(d = CLAMP_LIP_HOLE, h = CLAMP_LIP_T + 2, $fn = 64);
    }
}
module head_clamp_washer() {
    cs_d = CLAMP_WASHER_HOLE + 2 * CLAMP_WASHER_CS; // すり鉢の、座金の面での径
    difference() {
        translate([0, 0, FLOOR]) cylinder(d = CLAMP_WASHER_D, h = CLAMP_WASHER_T, $fn = 64);
        // 下のすり鉢（下へ広がる）、くびれの穴、上のすり鉢（上へ広がる）
        translate([0, 0, FLOOR - 0.01]) cylinder(d1 = cs_d + 0.02, d2 = CLAMP_WASHER_HOLE, h = CLAMP_WASHER_CS + 0.01, $fn = 64);
        translate([0, 0, clamp_neck_z() - 0.01]) cylinder(d = CLAMP_WASHER_HOLE, h = CLAMP_WASHER_NECK + 0.02, $fn = 64);
        translate([0, 0, clamp_neck_z() + CLAMP_WASHER_NECK]) cylinder(d1 = CLAMP_WASHER_HOLE, d2 = cs_d + 0.02, h = CLAMP_WASHER_CS + 0.01, $fn = 64);
    }
}
// 刷る向き：筒は組んだときと同じ向きで、底の縁の下の面をベッドに着ける。座金は片方の面をベッドに着ける
// （ベッドの側のすり鉢は、ベッドへ向かって 45° で広がる穴なので、サポートは要らない）
module clamp_print() {
    translate([0, 0, -clamp_lip_z()]) head_clamp();
}
module clamp_washer_print() {
    translate([0, 0, -FLOOR]) head_clamp_washer();
}

// ねじが軸に掛かる長さ（名目）＝ ねじの頭の下の長さ − 縁を上げた量 − 縁の厚み − 軸の先からホーンの上の面まで
function clamp_engage() = CLAMP_SCREW_L - CLAMP_LIP_UP - CLAMP_LIP_T - HORN_TOP_ABOVE_SHAFT_TIP;

// 筒と座金の当たりの表。触れうる組のすき間、力の通り道の各つなぎの載る幅、刷る向きで下を向く面の角度を並べる。
// 各行は [名前, 名目, 悪い側, 悪い側で要る下限] で、ECHO に出し、assert で確かめる。
// 悪い側は、刷る誤差 CLAMP_TOL_D（径）・CLAMP_TOL_Z（高さ）と、筒と座金が床の穴の中で片寄る量を、すき間が縮む向きに重ねた値。
// 数は見込みで、測っていない（「ねじが軸に掛かる長さ」の行だけは、所有者が定規で測った値を使う）。ホーンのハブの上の面が腕の上の面より高いかは、記録に無いので数えていない（高さの行は、ハブが腕と同じ高さとした値）。
// 縁はホーンに載るので、筒の高さはホーンの上の面から決まる。高さの悪い側は、筒の長さ・頭の床の厚み・座金の厚みの誤差を重ねる。
function clamp_gap_table() = let (
    shift_tube = (HORN_CENTER_HOLE_D - CLAMP_OD) / 2 + CLAMP_TOL_D,      // 筒が床の穴の中で片寄る量の上限（筒の外が床の穴の壁に当たるまで）
    shift_washer = shift_tube + (CLAMP_WASHER_HOLE - CLAMP_OD) / 2 + CLAMP_TOL_D, // 座金が床の穴に対して片寄る量の上限
    cs_d = CLAMP_WASHER_HOLE + 2 * CLAMP_WASHER_CS,
    zs = clamp_shoulder_z(),
    ws_top = FLOOR + CLAMP_WASHER_T,
    lip_top = clamp_lip_z() + CLAMP_LIP_T,
    lcd_bottom = LCD_CENTER_Z - LCD_PCB.y / 2,
    room = (HEAD_SHELL_H - WALL) - lip_top,
    shift_rel = (CLAMP_WASHER_HOLE - CLAMP_OD) / 2 + CLAMP_TOL_D,       // 座金が筒に対して横へ片寄る量の上限
    lip_float = max(0, shift_rel - (CLAMP_SHOULDER_GAP - CLAMP_TOL_D - 3 * CLAMP_TOL_Z)), // 肩が先に当たったときの、縁がホーンから浮く量の上限
    engage = clamp_engage()                                             // ねじが軸に掛かる長さ（名目）
) [
    // 縁がホーンに載ったときの、肩とすり鉢のすき間（軸の向き）。すり鉢が細く・肩が太く出る（径の差の半分）、筒が短く、床が厚く、座金が厚く出る。
    // 座金が筒に対して横へ片寄る分（下の shift_rel）は、この行では数えない。片寄ると片側のすき間が同じだけ縮み、肩が先に座金に当たりうる。
    // それは許す状態で、下の「肩が先に当たったとき」の行で照らす
    ["肩 ↔ 座金のすり鉢（軸の向き）", CLAMP_SHOULDER_GAP, CLAMP_SHOULDER_GAP - CLAMP_TOL_D - 3 * CLAMP_TOL_Z, 0.05],
    // 筒の外と座金のくびれの穴（片側）。筒が太く、穴が細く出る
    ["筒の外 ↔ 座金のくびれの穴（片側）", FIT, FIT - CLAMP_TOL_D, 0],
    // 肩の下の端と床の上の面（高さ）。肩が床の穴の縁に当たらない。筒が短く、床が厚く出る
    ["肩の下の端 ↔ 床の上の面（高さ）", zs - FLOOR, zs - FLOOR - 2 * CLAMP_TOL_Z, 0.5],
    // 肩の上の端と座金の上の面（高さ）。肩が座金から出ない。筒が長く、床が薄く、座金が薄く出る
    ["肩の上の端 ↔ 座金の上の面（高さ）", ws_top - (zs + CLAMP_SHOULDER_H), ws_top - (zs + CLAMP_SHOULDER_H) - 3 * CLAMP_TOL_Z, 0],
    // 座金の下の面の床に載る輪の内の縁と、床の穴の縁（片側）。座金がいちばん片寄り、すり鉢が細く・床の穴が太く出ても、載る輪が全部床の上にある
    ["座金の載る輪の内の縁 ↔ 床の穴の縁（片側）", cs_d / 2 - HORN_CENTER_HOLE_D / 2, cs_d / 2 - CLAMP_TOL_D / 2 - (HORN_CENTER_HOLE_D / 2 + CLAMP_TOL_D / 2) - shift_washer, 0],
    // 座金の載る輪の幅（片側）
    ["座金の載る輪の幅（片側）", (CLAMP_WASHER_D - cs_d) / 2, (CLAMP_WASHER_D - cs_d) / 2 - CLAMP_TOL_D, 1],
    // 座金の外と、頭の底の線の切り欠き
    ["座金の外 ↔ 線の切り欠き", HEAD_CABLE_X - HEAD_CABLE_SLOT / 2 - CLAMP_WASHER_D / 2, HEAD_CABLE_X - HEAD_CABLE_SLOT / 2 - CLAMP_WASHER_D / 2 - shift_washer - CLAMP_TOL_D, 1],
    // 座金の上の面と LCD の基板の下の端（高さ）
    ["座金の上の面 ↔ LCD の基板の下の端（高さ）", lcd_bottom - ws_top, lcd_bottom - ws_top - CLAMP_TOL_Z, 1],
    // 筒の外と床の穴の壁は、縦の面どうしなので触れてよい（片寄りを止めるのはこの当たり）。表には載せない
    // ねじの頭が縁に載る幅（片側）。頭は試し片の8番を通らなかったので、頭の径は8番の穴より大きい。縁の穴が太く出る
    ["ねじの頭の載る幅（片側）", (GAUGE_HOLES[7] - CLAMP_LIP_HOLE) / 2, (GAUGE_HOLES[7] - CLAMP_LIP_HOLE) / 2 - CLAMP_TOL_D / 2, 0.5],
    // 筒の壁。名目で TL の 0.8、悪い側で 0.7（判断：PM、外径 6.6 を選んだとき）。外が細く、内が太く出る
    ["筒の壁", (CLAMP_OD - CLAMP_BORE) / 2, (CLAMP_OD - CLAMP_BORE) / 2 - CLAMP_TOL_D, 0.7],
    // 縁の上の面から天井の内側まで（高さ）と、ビットの長さの上限の差。ビットは背の口から寝かせて入れ、軸の真上で立てる
    ["縁の上の面 ↔ 天井の内側 − ビット", room - BIT_L_MAX, room - BIT_L_MAX - CLAMP_TOL_Z, 1],
    // ねじが軸に掛かる長さ ＝ ねじの頭の下からの長さ − 縁を上げた量 − 縁の厚み − 軸の先からホーンの上の面まで（clamp_engage()。測った値。締めたときにホーンが軸に下がりきる前提）。
    // 悪い側は、軸の先からホーンの上の面までが CLAMP_HORN_TOP_TOL 厚い向きに振れ、縁が CLAMP_TOL_Z 厚く出たとき（ねじの頭の下からの長さは振らない。判断：PM、TL の数え方）。
    // 下限は一般値で、安全要件の5項目の値ではない。
    // 元の留め方（ねじの頭がホーンに直に載る）より縁の厚みだけ浅いので、押し込まずに締めて、ねじの先が軸のねじ穴の奥に当たることはない
    ["ねじが軸に掛かる長さ", engage, engage - CLAMP_HORN_TOP_TOL - CLAMP_TOL_Z, CLAMP_ENGAGE_MIN],
    // 肩が先に当たったとき（座金が片寄り、上の1行目のすき間が片側で閉じたとき。許す状態）：締める力は ねじの頭 → 縁 → 筒 → 肩 → 座金 → 床 → ホーン と
    // 通り、頭はホーンへ押さえられる。縁はホーンから lip_float（最大 0.3）浮き、その分ねじが軸に掛かる長さが減る
    ["ねじが軸に掛かる長さ（肩が先に当たったとき）", engage, engage - CLAMP_HORN_TOP_TOL - CLAMP_TOL_Z - lip_float, CLAMP_ENGAGE_MIN],

    // 力の通り道の各つなぎで、面が載る幅（片側、水平に見た幅）。締める力は ねじの頭 → 縁 → ホーン で、ねじの頭 → 縁は上の「ねじの頭の載る幅」の行。
    // 縁 → ホーンは、ホーンのハブの形が記録に無いので数えていない。下の2行は、頭が浮いて肩が座金に当たったとき（抜け止め）と、
    // 肩が先に当たったときの通り道
    // 肩 → すり鉢：肩（半径 CLAMP_OD/2 〜 CLAMP_OD/2＋CLAMP_SHOULDER_H）と上のすり鉢（半径 くびれ/2 〜 cs_d/2）の重なり。45° どうしなので、
    // 径の誤差は筒の高さだけを変え、重なりは肩が細く・すり鉢が太く出たときにいちばん狭い。座金が片寄ると、当たる側（すき間が縮む側）では
    // すり鉢が筒の軸へ寄るので重なりは広がる。片寄りの無い値で数える
    ["載る幅（抜け止め・肩が先に当たったとき）：筒の肩 → 座金のすり鉢（片側）",
        min(CLAMP_OD / 2 + CLAMP_SHOULDER_H, cs_d / 2) - max(CLAMP_OD / 2, CLAMP_WASHER_HOLE / 2),
        min(CLAMP_OD / 2 + CLAMP_SHOULDER_H - CLAMP_TOL_D / 2, cs_d / 2 + CLAMP_TOL_D / 2) - max(CLAMP_OD / 2 - CLAMP_TOL_D / 2, CLAMP_WASHER_HOLE / 2 + CLAMP_TOL_D / 2), 0.5],
    // 座金 → 床：座金の下の面の、すり鉢の外の輪のうち、床の上にある幅。座金がいちばん片寄った側で、床の穴が太く、すり鉢が太く、座金が細く出たとき
    // （床 → ホーンのつなぎは、ホーンの腕の幅と厚みが記録に無いので数えていない。床は受けの溝の天井で腕に載る）
    ["載る幅（抜け止め・肩が先に当たったとき）：座金 → 床（片側）",
        CLAMP_WASHER_D / 2 - max(cs_d / 2, HORN_CENTER_HOLE_D / 2),
        CLAMP_WASHER_D / 2 - CLAMP_TOL_D / 2 - max(cs_d / 2 + CLAMP_TOL_D / 2, HORN_CENTER_HOLE_D / 2 + CLAMP_TOL_D / 2 + shift_washer), 1],

    // 刷る向きで下を向く面の、水平からの角度（度）。45 以上なら宙に浮かず、サポートは要らない。
    // 筒（底の縁をベッドに着ける）：下を向く面は肩の円錐だけ。底の縁の下の面はベッドの上
    ["刷る向きで下を向く面：筒の肩の角度", atan2(CLAMP_SHOULDER_H, CLAMP_SHOULDER_H), atan2(CLAMP_SHOULDER_H, CLAMP_SHOULDER_H), 45],
    // 座金（片方の面をベッドに着ける）：下を向く面は、ベッドの側のすり鉢の面だけ（くびれの穴は縦、上のすり鉢は上を向く）
    ["刷る向きで下を向く面：座金のすり鉢の角度", atan2(CLAMP_WASHER_CS, (cs_d - CLAMP_WASHER_HOLE) / 2), atan2(CLAMP_WASHER_CS, (cs_d - CLAMP_WASHER_HOLE) / 2), 45]
];

// 筒と座金が床の穴と頭の中に収まり、ねじの頭が縁に載り、ビットが軸の真上で立つこと。
module check_head_clamp() {
    // 縁の穴と筒の内は、試し片の読んだ番号の穴と同じ径
    assert(CLAMP_LIP_HOLE == GAUGE_HOLES[4] && CLAMP_BORE == GAUGE_HOLES[8], "縁の穴か筒の内径が、試し片の読んだ番号の穴と違う");
    assert(CLAMP_LIP_HOLE < CLAMP_BORE, "底の縁の穴が筒の内径より小さくない（試し片の読みが重なる。止めて相談）");
    assert(clamp_lip_z() + CLAMP_LIP_T < FLOOR, "底の縁が床の上の面より上に来る");
    for (r = clamp_gap_table()) {
        echo(str("当たりの表（見込み）：", r[0], "　名目 ", r[1], "　悪い側 ", r[2], "　下限 ", r[3]));
        assert(r[2] >= r[3] - 1e-9, str("当たりの表の下限を割る：", r[0])); // 1e-9 は小数の計算の丸めの分（6.6 − 5.0 などが下限ちょうどになる）
    }
    assert(CLAMP_LIP_UP == 0, "底の縁がホーンに直に載らない（締める力の通り道が変わる）");
    // 頭が浮ける量（肩と座金のすり鉢のすき間）は、誤差が広がる側に重なっても受けの深さより小さく、浮いてもホーンの腕は受けから外れない。
    // ハブの上の面と腕の上の面の高さの差は測っていない（差があれば、その分さらに浮く）。この assert と、README の組む手順8
    // （上がらないか、1 mm 未満で止まることを見る。止まらずに上がるか、腕が受けから外れるなら、通電せずに知らせる）で守る
    lift_max = CLAMP_SHOULDER_GAP + CLAMP_TOL_D + 3 * CLAMP_TOL_Z; // 真上に浮ける量の上限
    assert(lift_max < HORN_T, "頭が浮ける量が受けの深さ以上で、浮くとホーンの腕が受けから外れる");
    // 片側を持ち上げて傾けたときの扱いは https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/829#issuecomment-7741048079
    // ねじの頭は、ホーンに直に載せたとき（SG90 の元の留め方）より、縁の厚みだけ上に来る。掛かる長さは表の「ねじが軸に掛かる長さ」の行
    echo(str("モデルの値：ねじが軸に掛かる長さ 元の留め方 ", CLAMP_SCREW_L - HORN_TOP_ABOVE_SHAFT_TIP, "、この留め方 ", clamp_engage()));
}
check_head_clamp();

// 穴の試し片。番号は各穴のすぐ下に彫る（1 が細い側）。軸が通るいちばん細い穴（1〜6）と、頭まで通るいちばん細い穴（7〜15）の番号を答えてもらう。
module screw_gauge() {
    n = len(GAUGE_HOLES);
    rows = [[for (i = [0 : GAUGE_PER_ROW - 1]) i], [for (i = [GAUGE_PER_ROW : n - 1]) i]];
    // 各列の穴の中心の x（左から詰める）
    function xs(r) = [for (k = [0 : len(r) - 1])
        GAUGE_GAP + sum_d(r, k) + GAUGE_GAP * k + GAUGE_HOLES[r[k]] / 2];
    function sum_d(r, k) = k == 0 ? 0 : GAUGE_HOLES[r[k - 1]] + sum_d(r, k - 1);
    // 各列の高さは、その列のいちばん太い穴と番号（高さ 3）と、その間の 1 で決める。穴は番号のすぐ上に置く
    num_h = 3;
    function dmax(r) = max([for (i = r) GAUGE_HOLES[i]]);
    function row_h(r) = num_h + 1 + dmax(r) + GAUGE_GAP;
    y0s = [GAUGE_GAP, GAUGE_GAP + row_h(rows[0])];
    len_x = max([for (r = rows) xs(r)[len(r) - 1] + GAUGE_HOLES[r[len(r) - 1]] / 2 + GAUGE_GAP]);
    difference() {
        cube([len_x, y0s[1] + row_h(rows[1]), GAUGE_T]);
        for (j = [0 : 1]) let (r = rows[j], y0 = y0s[j])
            for (k = [0 : len(r) - 1]) {
                translate([xs(r)[k], y0 + num_h + 1 + GAUGE_HOLES[r[k]] / 2, -1]) cylinder(d = GAUGE_HOLES[r[k]], h = GAUGE_T + 2, $fn = 64);
                translate([xs(r)[k], y0, GAUGE_T - 0.6]) linear_extrude(1)
                    text(str(r[k] + 1), size = num_h, halign = "center");
            }
    }
}

// --- ホーンを抱える形の試し片 ---------------------------------------------------
// 1片の座標：x＝長い腕の向き（−x＝頭の前）、y＝短い腕の向き、z＝頭の底の下面から上（頭の中へ）。溝の深さは腕の厚みと同じで、腕の上の面は床の天井に載る。
// 長い腕は2本で形が違うので、溝も別にする。A（長い方）を前（−x）、B（短い方）を後ろ（+x）に置く。B の溝は A より短く狭いので、A は B の溝に入らない（逆には組めない）。
// 長い腕は、帯（HOLD_BAND_R）の中だけ腕の幅＋fit（負は締める）で締め、帯の外は HOLD_LOOSE の遊びで当てない。
// 帯の端は片側 45° でつなぐ（立てて刷るとき下を向く段を作らない）。短い腕は締めず、腕の幅と長さに HOLD_SHORT_CLR の遊びで沿わせる（回り止めは長い腕で受ける）。
// 真ん中の丸い所は、腕の深さの丸い凹みで逃がす。床を抜く真ん中の穴は頭と同じ HORN_CENTER_HOLE_D（頭留めの筒と座金を、留まらなかったときの手として残す）。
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
module hold_piece(fit, num) {
    f = HORN_T + HOLD_CEIL;
    assert(HOLD_SIZE.x / 2 > HORN_ARM_LONG + FIT + 2, "1片が長い腕より小さい");
    difference() {
        translate([-HOLD_SIZE.x / 2, -HOLD_SIZE.y / 2, 0]) cube([HOLD_SIZE.x, HOLD_SIZE.y, f]);
        translate([0, 0, -0.1]) linear_extrude(HORN_T + 0.1) hold_seat_2d(fit);
        translate([0, 0, -1]) cylinder(d = HORN_CENTER_HOLE_D, h = f + 2, $fn = 64);
        // 番号（頭の中の側の面、溝の無い角）。刷る向きに立てたとき（片の x が上）に読める向き
        translate([HOLD_SIZE.x / 2 - 4, HOLD_SIZE.y / 2 - 6, f - 0.6]) rotate([0, 0, -90]) linear_extrude(1) text(str(num), size = 6, halign = "center", valign = "top");
    }
}
// 本物の頭の殻と同じ向きに立てて並べる（床が縦、頭の前の側が下）。長い腕は頭の前後の向き（刷るとき縦）に置き、溝の幅が層の面に乗る。
// 下の縁に倒れ止めの足を、頭の中の側（z ≥ 0）だけに付ける
module hold_test() {
    for (i = [0 : len(HOLD_FITS) - 1])
        translate([(i % 3) * (HOLD_SIZE.y + 6), floor(i / 3) * 14, HOLD_SIZE.x / 2]) rotate([90, 0, 0]) rotate([0, 0, 90]) {
            hold_piece(HOLD_FITS[i], i + 1);
            translate([-HOLD_SIZE.x / 2, -HOLD_SIZE.y / 2, 0]) cube([1.5, HOLD_SIZE.y, HORN_T + HOLD_CEIL + 6]);
        }
}

if (PART == "shell") head_shell();
else if (PART == "clamp") clamp_print();
else if (PART == "clamp_washer") clamp_washer_print();
else if (PART == "screw_gauge") screw_gauge();
else if (PART == "hold_test") hold_test();
else if (PART == "back") head_back();
else if (PART == "assembly") {
    color("ivory") head_shell();
    color("wheat") head_back();
    color("tan") head_clamp();
    color("tan") head_clamp_washer();
} else if (PART != "none") assert(false, str("PART が不明: ", PART));
