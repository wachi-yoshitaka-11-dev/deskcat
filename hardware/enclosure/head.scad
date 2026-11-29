// DeskCat の頭（#829）。寸法は params.scad だけに置く。
//
// 部品：
//   head_shell()  頭の殻（前の面に LCD の窓、内側に LCD のボス、底にホーンの受け、上に耳）
//   head_back()   背のふた（差し込む。LCD と線へ触れるときに外す）
// 出力は PART で選ぶ（"shell"、"back"、"assembly"）。
// 頭の座標：x＝servo の軸から右、y＝軸から後ろ、z＝頭の底の下面から上。

include <params.scad>
include <lib.scad>

PART = "assembly";

$fn = 48;

HY0 = -HEAD_AXIS_FROM_FRONT; // 殻の前の面
HY1 = HY0 + HEAD_D;          // 殻の背の面

// 前から見て角を丸めた形を、前の面から後ろへ押し出す。inset だけ内へ寄せる。
// 奥行きは前の面（inset だけ後ろ）から、背の面の先まで。
module head_outline(inset = 0) {
    w = HEAD_W - 2 * inset;
    h = HEAD_SHELL_H - 2 * inset;
    rr = HEAD_R - inset;
    dd = HEAD_D - inset + (inset > 0 ? 1 : 0);
    translate([0, HY0 + inset + dd, 0]) rotate([90, 0, 0]) linear_extrude(dd)
        translate([-w / 2, inset]) offset(r = rr) offset(delta = -rr) square([w, h]);
}

// コンセプト画像の耳（見た目だけ）。
module ears() {
    for (s = [-1, 1])
        hull() {
            translate([s * (HEAD_W / 2 - EAR_INSET - EAR_BASE / 2), HY0 + HEAD_D * 0.4, HEAD_SHELL_H - HEAD_R / 2])
                scale([EAR_BASE / 2, HEAD_D * 0.2, 1]) cylinder(r = 1, h = 1);
            translate([s * (HEAD_W / 2 - EAR_INSET - EAR_BASE * 0.3), HY0 + HEAD_D * 0.4, HEAD_H - 1.5])
                sphere(r = 1.5);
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

// M3×6 の先が、前の壁の中の下穴に収まり、壁を貫かないこと。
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

// LCD の取付穴に合う M3 のボス。前の壁の内側から、基板の前の面まで。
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

// 底の後ろの右の、線を通す切り欠き。header は横向きの右の辺にある（sensor-datasheet-notes.md）。
module cable_slot() {
    w = need(HEAD_CABLE_SLOT, "HEAD_CABLE_SLOT");
    if (!is_undef(w))
        translate([HEAD_CABLE_X - w / 2, HY1 - WALL - BACK_LIP - w, -1])
            cube([w, w + BACK_LIP + WALL + 1, FLOOR + 2]);
}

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

if (PART == "shell") head_shell();
else if (PART == "back") head_back();
else if (PART == "assembly") {
    color("ivory") head_shell();
    color("wheat") head_back();
} else if (PART != "none") assert(false, str("PART が不明: ", PART));
