// LED の押さえの部品（#829 作業リスト4 の B。二重の筒の形）。寸法は params.scad の「LED の押さえの部品」の節。
// 組（赤・白）ごとに、胴の前の壁の筒の外へはまる指3本（外の筒）と、LED の後ろの面を押さえる輪（内の筒）と、裏の板を持つ。
// 2組は、裏の板の上から前へ伸びる細い橋（コの字）でつなぐ。LED の脚は、輪と裏の板の穴を通す。
// 座標は胴の内側（params.scad。y は前の壁の内側から後ろが正）。刷るときは裏の板の後ろの面を下にする（筒の軸が縦）。
//
// 出力：openscad -D 'PART="holder"' -o led-holder.stl led-holder.scad
include <params.scad>

PART = "holder";
$fn = 96;

// 組1つ。lx は中心の x、s は隣の組の向き（赤は +1、白は −1）
module led_clip_unit(lx, s) {
    ro = led_clip_r_out();
    rf = LED_CLIP_FINGER_D / 2;
    y0 = LED_CLIP_ROOT_Y;
    translate([lx, 0, LED_Z]) {
        // 指3本（y 0〜根元）。先の内側は面取り（led_sleeve_r() ＋ 0.3 から、LED_CLIP_LEAD の長さで rf へ）
        for (a = LED_CLIP_FINGER_A) {
            ac = (s > 0 ? 0 : 180) + (s > 0 ? a : -a);
            intersection() {
                difference() {
                    rotate([-90, 0, 0]) cylinder(r = ro, h = y0 + 0.01);
                    rotate([-90, 0, 0]) translate([0, 0, -0.01]) cylinder(r = rf, h = y0 + 0.1);
                    rotate([-90, 0, 0]) translate([0, 0, -0.01]) cylinder(r1 = led_sleeve_r() + 0.3, r2 = rf, h = LED_CLIP_LEAD + 0.01);
                }
                // 弧の幅の扇（x-z の面で、角 ac を中心に ±LED_CLIP_FINGER_W/2）
                rotate([0, -ac, 0]) rotate([-90, 0, 0]) translate([0, 0, -1])
                    linear_extrude(y0 + 2) polygon([[0, 0],
                        for (t = [-LED_CLIP_FINGER_W / 2 : LED_CLIP_FINGER_W / 8 : LED_CLIP_FINGER_W / 2]) [2 * ro * cos(t), 2 * ro * sin(t)]]);
            }
        }
        // 内の筒（輪の前の面 LED_CLIP_RING_Y から根元まで）
        translate([0, LED_CLIP_RING_Y, 0]) rotate([-90, 0, 0]) difference() {
            cylinder(d = LED_CLIP_RING_OD, h = y0 - LED_CLIP_RING_Y + 0.01);
            translate([0, 0, -0.1]) cylinder(d = LED_CLIP_RING_ID, h = y0 - LED_CLIP_RING_Y + 0.2);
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
