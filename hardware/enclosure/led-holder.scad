// LED の押さえの部品（#829 作業リスト4 の B。二重の筒の形）。寸法は params.scad の「LED の押さえの部品」の節。
// 組（赤・白）ごとに、胴の前の壁の筒の外へはまる指3本（外の筒）と、LED の胴の後ろ（白）に嵌まる穴・つば（赤）が通る穴を持つ
// 内の筒と、裏の板を持つ。穴の後ろの端の輪は後ろへの止め。2組は、裏の板の上から前へ伸びる細い橋（コの字）でつなぐ。
// LED の脚は、輪と裏の板の穴を通す。
// 座標は胴の内側（params.scad。y は前の壁の内側から後ろが正）。刷るときは裏の板の後ろの面を下にする（筒の軸が縦）。
//
// 指の先の内の面は、胴の筒にかぶる長さ（LED_CLIP_LIP_L）だけ厚くする。かぶる所の内の径は LIP_D（LED_CLIP_LIP_D の段のどれか）。
//
// 出力（段ごと。README の「出力」）：
//   openscad -D 'PART="holder"' -D LIP_D=7.4 -o led-holder-l74.stl led-holder.scad
include <params.scad>

PART = "holder";
RED_BORE = 6.4;  // 赤の穴の設計の径。LED_CLIP_BORE_RED のどれか
LIP_D = 7.4;     // 指の先のかぶる所の内の径。LED_CLIP_LIP_D のどれか
$fn = 96;
assert(abs(round(RED_BORE * 10) - RED_BORE * 10) < 1e-6 && (led_clip_red_window(RED_BORE) || RED_BORE / 2 <= led_clip_tube_r() - LED_CLIP_TUBE_GAP + 1e-6),
       str("RED_BORE が 0.1 刻みでないか、指の下の内の筒の肉が薄くなる：", RED_BORE));
assert(len([for (b = LED_CLIP_BORE_RED) if (abs(b - RED_BORE) < 1e-6) b]) == 1, str("RED_BORE が LED_CLIP_BORE_RED に無い：", RED_BORE));
assert(len([for (d = LED_CLIP_LIP_D) if (abs(d - LIP_D) < 1e-6) d]) == 1, str("LIP_D が LED_CLIP_LIP_D に無い：", LIP_D));

// 扇の柱：x-z の面で、角 ac を中心に ±w/2、y が y0〜y1
module led_clip_wedge(ac, w, y0, y1, r) {
    rotate([0, -ac, 0]) rotate([-90, 0, 0]) translate([0, 0, y0])
        linear_extrude(y1 - y0) polygon([[0, 0], for (t = [-w / 2 : w / 8 : w / 2]) [r * cos(t), r * sin(t)]]);
}

// 組1つ。lx は中心の x、s は隣の組の向き（赤は +1、白は −1）
module led_clip_unit(lx, s) {
    ro = led_clip_r_out();
    rf = LED_CLIP_FINGER_D / 2;
    y0 = LED_CLIP_ROOT_Y;
    translate([lx, 0, LED_Z]) {
        // 指3本（y 0〜根元）。内の面は、先から LED_CLIP_LIP_L までは LIP_D / 2（後ろの端は 45° で rf へ）、その後ろは rf。
        // 先の内側は面取り（led_sleeve_r() ＋ 0.3 から、LED_CLIP_LEAD の長さで LIP_D / 2 へ）
        rl = LIP_D / 2;
        for (a = LED_CLIP_FINGER_A) {
            ac = (s > 0 ? 0 : 180) + (s > 0 ? a : -a);
            intersection() {
                difference() {
                    rotate([-90, 0, 0]) cylinder(r = ro, h = y0 + 0.01);
                    rotate([-90, 0, 0]) translate([0, 0, LED_CLIP_LIP_L]) cylinder(r = rf, h = y0 - LED_CLIP_LIP_L + 0.1);
                    // 厚くした所の後ろの端は 45° の面取り（刷る向きで、内へ張り出す段を作らない）
                    rotate([-90, 0, 0]) translate([0, 0, -0.01]) cylinder(r = rl, h = LED_CLIP_LIP_L - (rf - rl) + 0.02);
                    rotate([-90, 0, 0]) translate([0, 0, LED_CLIP_LIP_L - (rf - rl)]) cylinder(r1 = rl, r2 = rf, h = rf - rl + 0.01);
                    rotate([-90, 0, 0]) translate([0, 0, -0.01]) cylinder(r1 = led_sleeve_r() + 0.3, r2 = rl, h = LED_CLIP_LEAD + 0.01);
                }
                led_clip_wedge(ac, LED_CLIP_FINGER_W, -1, y0 + 1, 2 * ro);  // 弧の幅の扇
            }
        }
        // 内の筒（前の端 LED_CLIP_TUBE_Y から根元まで）。外は指の外の半径まで埋め、指の下と横だけ空ける（指が外へたわめる）。
        // 穴（嵌まり）は前の端から輪の前の面まで、前の端に面取り。輪から後ろは輪の穴（LED_CLIP_RING_ID）
        bore = s > 0 ? RED_BORE : LED_CLIP_BORE_W;
        er = LED_CLIP_ENTRY_R[s > 0 ? 1 : 0];
        tr = led_clip_tube_r();
        sa = LED_CLIP_SLOT / tr * 180 / PI;
        difference() {
            intersection() {
                translate([0, LED_CLIP_TUBE_Y, 0]) rotate([-90, 0, 0]) cylinder(r = ro, h = y0 - LED_CLIP_TUBE_Y + 0.01);
                translate([0, 0, 0]) rotate([-90, 0, 0])
                    translate([s > 0 ? -ro - 1 : -LED_CLIP_FLAT, -ro - 1, -1]) cube([ro + 1 + LED_CLIP_FLAT, 2 * ro + 2, y0 + 2]);
            }
            for (a = LED_CLIP_FINGER_A) {
                ac = (s > 0 ? 0 : 180) + (s > 0 ? a : -a);
                difference() {
                    led_clip_wedge(ac, LED_CLIP_FINGER_W + 2 * sa, LED_CLIP_TUBE_Y - 1, y0, 2 * ro);
                    // 赤で led_clip_red_window(RED_BORE) のときは、穴の区間（輪の前の面より前）の指の下を抜く（窓）
                    yw = (s > 0 && led_clip_red_window(RED_BORE)) ? LED_CLIP_RING_Y : LED_CLIP_TUBE_Y - 2;
                    translate([0, yw, 0]) rotate([-90, 0, 0]) cylinder(r = tr, h = y0 - yw + 1);
                }
            }
            translate([0, LED_CLIP_TUBE_Y - 0.01, 0]) rotate([-90, 0, 0]) cylinder(d = bore, h = LED_CLIP_RING_Y - LED_CLIP_TUBE_Y + 0.01);
            translate([0, LED_CLIP_TUBE_Y - 0.01, 0]) rotate([-90, 0, 0])
                cylinder(r1 = er, r2 = bore / 2, h = led_clip_cone_l(bore, s > 0 ? 1 : 0) + 0.01);
            translate([0, LED_CLIP_TUBE_Y - 1, 0]) rotate([-90, 0, 0]) cylinder(d = LED_CLIP_RING_ID, h = y0 - LED_CLIP_TUBE_Y + 2);
        }
        // 裏の板（丸い板の、隣の組の側を平らに切る）。穴は輪と同じ径
        translate([0, y0, 0]) rotate([-90, 0, 0]) difference() {
            intersection() {
                cylinder(r = ro, h = LED_CLIP_PLATE_T);
                translate([s > 0 ? -ro - 1 : -LED_CLIP_FLAT, -ro - 1, -1]) cube([ro + 1 + LED_CLIP_FLAT, 2 * ro + 2, LED_CLIP_PLATE_T + 2]);
            }
            translate([0, 0, -0.1]) cylinder(d = LED_CLIP_RING_ID, h = LED_CLIP_PLATE_T + 0.2);
        }
    }
}

// 橋：裏の板の上の端から z LED_CLIP_BRIDGE_Z まで立てた台と、前へ伸びる2本の脚と、前の端で左右を渡す梁
module led_clip_bridge() {
    bz = LED_CLIP_BRIDGE_Z;
    y0 = LED_CLIP_ROOT_Y;
    for (bx = LED_CLIP_BRIDGE_X) {
        translate([bx[0], y0, LED_Z]) cube([bx[1] - bx[0], LED_CLIP_PLATE_T, bz[1] - LED_Z]);   // 台（裏の板の厚みの中）
        translate([bx[0], LED_CLIP_BRIDGE_Y, bz[0]]) cube([bx[1] - bx[0], y0 - LED_CLIP_BRIDGE_Y + 0.01, bz[1] - bz[0]]); // 脚
    }
    translate([LED_CLIP_BRIDGE_X[0][0], LED_CLIP_BRIDGE_Y, bz[0]]) cube([LED_CLIP_BRIDGE_X[1][1] - LED_CLIP_BRIDGE_X[0][0], 0.8, bz[1] - bz[0]]);
}

module led_holder() {
    led_clip_unit(LED_X[0], 1);
    led_clip_unit(LED_X[1], -1);
    led_clip_bridge();
}

// 刷る向き：裏の板の後ろの面（y = LED_CLIP_ROOT_Y + LED_CLIP_PLATE_T）を z 0 に。筒の軸が縦、指の先が上
if (PART == "holder")
    translate([-(LED_X[0] + LED_X[1]) / 2, -LED_Z, LED_CLIP_ROOT_Y + LED_CLIP_PLATE_T]) rotate([-90, 0, 0]) led_holder();
else if (PART == "assembled") led_holder();
else if (PART != "none") assert(false, str("PART が不明: ", PART));
