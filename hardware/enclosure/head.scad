// DeskCat の頭（#829）。寸法は params.scad だけに置く。
//
// 部品：
//   head_shell()  頭の殻（前の面に LCD の窓、内側に LCD のボス、底にホーンの受け、上に耳）
//   head_back()   背のふた（差し込む。LCD と線へ触れるときに外す）
//   head_clamp()  頭留めの筒（頭の中から座金と床の中心の穴に差し、ホーンの真ん中のねじで頭をホーンへ留める）
//   head_clamp_washer() 頭留めの座金（床の上に置き、筒の肩を 45° のすり鉢で受ける）
//   screw_gauge() ホーンの真ん中のねじの太さと頭の大きさを、刷った穴に入れて知る試し片
// 出力は PART で選ぶ（"shell"、"back"、"clamp"、"clamp_washer"、"screw_gauge"、"assembly"）。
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

// 底の下面の、十字形ホーンの受け。4本とも長い腕の長さで掘る（params.scad）。
// 中心には、ホーンの中心のねじの頭を逃がす穴を通す。
module horn_seat() {
    long = need(HORN_ARM_LONG, "HORN_ARM_LONG");
    if (!is_undef(long))
        for (a = [0, 90])
            rotate([0, 0, a]) translate([-long - FIT, -HORN_ARM_W / 2, -0.1])
                cube([2 * (long + FIT), HORN_ARM_W, HORN_RECESS + 0.1]);
    translate([0, 0, -1]) cylinder(d = HORN_CENTER_HOLE_D, h = FLOOR + 2);
}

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
    long = need(HORN_ARM_LONG, "HORN_ARM_LONG");
    w = need(HEAD_CABLE_SLOT, "HEAD_CABLE_SLOT");
    if (!is_undef(long) && !is_undef(w)) {
        // 切り欠きは前後にまっすぐ背の縁まで通るので、x の向きの腕（長さ long＋FIT）の先との離れで見る。
        // y の向きの腕（x＝±HORN_ARM_W/2＋FIT）とは、切り欠きの左の縁の方が外にある
        gap = HEAD_CABLE_X - w / 2 - (long + FIT);
        echo(str("モデルの値（現物で確かめていない）：頭の底の線の切り欠きと、ホーンの受けの溝の離れ ", gap));
        assert(gap >= 1, "頭の底の線の切り欠きが、ホーンの受けの溝に近すぎる");
        assert(HEAD_CABLE_X - w / 2 > HORN_ARM_W / 2 + FIT, "切り欠きの向きが、この確かめの前提（右）と合わない");
        // 留め位置（誤差の幅を含む）が溝の前の端より後ろにあり、留め穴が頭の右の壁とホーンの受けから離れる
        assert(LCD_TIE_HEAD_Y - LCD_TIE_TOL >= HEAD_CABLE_Y, "頭の留め位置が溝の前の端より前に来る");
        // 背のふたの差し込みの縁（head_back の BACK_LIP の帯）は、背の開口の前に BACK_LIP の幅で床に載るので、その帯より前に置く
        assert(max(head_tie_holes_y()) + LCD_TIE_HOLE_D / 2 <= HY1 - WALL - BACK_LIP, "頭の留め穴の後ろの縁が、背のふたの差し込みの縁の帯（HY1 − WALL − BACK_LIP）に掛かる");
        assert(head_tie_holes_x(w) + LCD_TIE_HOLE_D / 2 + VENT_EDGE <= HEAD_W / 2 - WALL, "頭の留め穴が右の壁に近い");
        assert(head_tie_holes_x(w) - LCD_TIE_HOLE_D / 2 >= long + FIT + 1, "頭の留め穴がホーンの受けの溝に近い");
    }
}
check_cable_slot();

module head_shell() {
    difference() {
        union() {
            head_outline();
            ears();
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
            head_outline(WALL + FIT);
            head_outline(2 * WALL + FIT);
        }
        translate([-HEAD_W / 2, HY1 - WALL - BACK_LIP, -1]) cube([HEAD_W, BACK_LIP, HEAD_SHELL_H + 2]);
    }
}

// 頭留めの筒と座金。頭の座標で組んだ位置に置く（座金の下の面が床の上の面 z＝FLOOR）。刷るときは clamp_print()、clamp_washer_print() で置く。
function clamp_lip_z() = HORN_RECESS + CLAMP_LIP_UP; // 底の縁の下の面
// すり鉢は、座金の下の面で径 CLAMP_WASHER_HOLE、上へ 45° で広がる。肩は筒の外径から 45° で広がり、名目ではすり鉢に面で当たる。
// 肩の下の端（径 CLAMP_OD）の高さは、すり鉢の面を径 CLAMP_OD まで下へ延ばした高さ
function clamp_shoulder_z() = FLOOR - (CLAMP_WASHER_HOLE - CLAMP_OD) / 2;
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
    difference() {
        translate([0, 0, FLOOR]) cylinder(d = CLAMP_WASHER_D, h = CLAMP_WASHER_T, $fn = 64);
        translate([0, 0, FLOOR - 0.01])
            cylinder(d1 = CLAMP_WASHER_HOLE - 0.02, d2 = CLAMP_WASHER_HOLE + 2 * CLAMP_WASHER_T + 0.02, h = CLAMP_WASHER_T + 0.02, $fn = 64);
    }
}
// 刷る向き：筒は組んだときと同じ向きで、底の縁の下の面をベッドに着ける。座金は床に載る面をベッドに着ける
module clamp_print() {
    translate([0, 0, -clamp_lip_z()]) head_clamp();
}
module clamp_washer_print() {
    translate([0, 0, -FLOOR]) head_clamp_washer();
}

// 筒が床の穴と頭の中に収まり、ねじの頭が縁に載り、ビットが軸の真上で立つこと。
module check_head_clamp() {
    z0 = clamp_lip_z();
    wall = (CLAMP_OD - CLAMP_BORE) / 2;
    assert(wall >= 0.8, "筒の壁が 0.8 より薄い（判断：TL）");
    assert(CLAMP_LIP_HOLE < CLAMP_BORE, "底の縁の穴が筒の内径より小さくない（試し片の読みが重なる。止めて相談）");
    assert(z0 + CLAMP_LIP_T < FLOOR, "底の縁が床の上の面より上に来る");
    assert(z0 >= HORN_RECESS, "底の縁がホーンの上の面より下に来る");
    // 座金は線の切り欠きから 1 以上離れる。LCD は床から離れた高さにあり（LCD_CENTER_Z）、座金の高さには来ない
    assert(CLAMP_WASHER_D / 2 + 1 <= HEAD_CABLE_X - HEAD_CABLE_SLOT / 2, "座金が線の切り欠きに近い");
    // 筒が床の穴の中でいちばん片寄ったときの、座金が床に載る幅
    seat = CLAMP_WASHER_D / 2 - HORN_CENTER_HOLE_D / 2 - (HORN_CENTER_HOLE_D - CLAMP_OD) / 2;
    assert(seat >= 1, "筒が片寄ると、座金が床の中心の穴の縁に片側 1 載らない");
    assert(CLAMP_OD < HORN_CENTER_HOLE_D, "筒が床の中心の穴より太い");
    // 肩の下の端は床の穴の中にあり、床の穴の縁に当たらない（肩の径が床の穴の径に届く高さが、床の上の面より上）
    assert(clamp_shoulder_z() + (HORN_CENTER_HOLE_D - CLAMP_OD) / 2 > FLOOR, "筒の肩が床の穴の縁に当たる");
    assert(CLAMP_SHOULDER_H < CLAMP_WASHER_T + (FLOOR - clamp_shoulder_z()), "筒の肩の上の端が座金の上の面から出る");
    assert(CLAMP_OD + 2 * CLAMP_SHOULDER_H < CLAMP_WASHER_D, "筒の肩が座金より太い");
    // 筒がすり鉢へ名目より深く入る量の見込み。すり鉢が太く、肩が細く出ると、径の差の半分だけ深く入る。床が薄く、筒が長く出ると、
    // 縁の下の面とホーンの上の面の離れがその分縮む。この和が縁の浮かせより小さければ、縁はホーンに当たらない
    sink = (CLAMP_TOL_D + CLAMP_TOL_D) / 2 + CLAMP_TOL_Z + CLAMP_TOL_Z;
    echo(str("モデルの値（見込み、測っていない）：縁の浮かせ ", CLAMP_LIP_UP, " のうち、刷る誤差で縮む量の見込み ", sink, "、残り ", CLAMP_LIP_UP - sink));
    assert(sink < CLAMP_LIP_UP, "刷る誤差の見込みで、縁がホーンに当たる");
    // ねじの頭は、ホーンに直に載るときより、縁を上げた量と縁の厚みだけ上に来る。軸の穴の深さは記録に無いので、
    // 足りるかは「今の掛かり − この減り が 0 より十分大きい」と、締めた後に頭を持ち上げる確かめで見る（数は作らない）
    echo(str("モデルの値：ねじが軸に掛かる長さの減り ", CLAMP_LIP_UP + CLAMP_LIP_T, "、筒の壁 ", wall));
    // ビットは背の口から寝かせて入れ、先をねじに当てたまま立てる。背は開いているので、立てたときに天井に当たらなければ途中でも当たらない。
    // ねじの頭の高さは記録に無いので、縁の上の面から天井の内側までで見る
    room = (HEAD_SHELL_H - WALL) - (z0 + CLAMP_LIP_T);
    echo(str("モデルの値（現物で確かめていない）：縁の上の面から天井の内側まで ", room, "、ビットの長さの上限 ", BIT_L_MAX));
    assert(BIT_L_MAX < room, "ビットが軸の真上で立たない");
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

if (PART == "shell") head_shell();
else if (PART == "clamp") clamp_print();
else if (PART == "clamp_washer") clamp_washer_print();
else if (PART == "screw_gauge") screw_gauge();
else if (PART == "back") head_back();
else if (PART == "assembly") {
    color("ivory") head_shell();
    color("wheat") head_back();
    color("tan") head_clamp();
    color("tan") head_clamp_washer();
} else if (PART != "none") assert(false, str("PART が不明: ", PART));
