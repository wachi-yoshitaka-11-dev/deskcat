// DeskCat の胴（#829）。寸法は params.scad だけに置く。
//
// 部品：
//   body_shell()  胴の殻（床・前・左右の壁。後ろとふたは開いている）
//   rear_panel()  後ろの壁（抜いて外せる。何も付けない。正本）
//   lid()         ふた（servo を留める。線の切り込み）
// 出力は PART で選ぶ（"shell"、"rear"、"lid"、"assembly"）。
//   openscad -D 'PART="shell"' -o body-shell.stl body.scad

include <params.scad>
include <lib.scad>

PART = "assembly";

$fn = 48;

// --- 胴の殻 -----------------------------------------------------------------

module body_shell() {
    difference() {
        union() {
            body_outline();
            front_paws();
            tail();
        }
        // 中をくり抜く（ふたは別の部品）
        cube([BODY_IN.x, BODY_IN.y + 1, BODY_IN.z + 1]);
        // 後ろの壁の厚みの分を、左右の壁ごと切り離す（後ろの壁の板がここに入る）
        rear_slab();
        power_hole();
    }
    // 床の上の板（B1、B2）の位置決め
    translate([B1_POS.x, B1_POS.y, 0]) corner_guides([B1_SIZE.x, B1_SIZE.y]);
    translate([B2_POS.x, B2_POS.y, 0]) corner_guides([BB601_SIZE.x, BB601_SIZE.y]);
    // 前の壁の内側の B3（長い辺を横に、壁に貼る）
    translate([B3_X, 0, (BODY_IN.z - BB601_SIZE.y) / 2])
        rotate([-90, 0, 0]) mirror([0, 1, 0]) corner_guides([BB601_SIZE.x, BB601_SIZE.y]);
    pi_standoffs();
}

// Pi Zero W を右の壁の内側に立てる、M2.5 の柱4本。
module pi_standoffs() {
    short = need(PI_HOLE_PITCH_SHORT, "PI_HOLE_PITCH_SHORT");
    hole = need(PI_SCREW_HOLE_D, "PI_SCREW_HOLE_D");
    if (!is_undef(short) && !is_undef(hole)) {
        z0 = PI_POS_Z + (PI_SIZE.y - short) / 2;
        for (dy = [0, PI_HOLE_PITCH_LONG], dz = [0, short])
            translate([BODY_IN.x, PI_POS_Y + PI_HOLE_EDGE + dy, z0 + dz])
                rotate([0, -90, 0]) difference() {
                    cylinder(d = PI_STANDOFF_D, h = PI_STANDOFF_H);
                    translate([0, 0, -0.1]) cylinder(d = hole, h = PI_STANDOFF_H + 0.2);
                }
    }
}

// 電源の線の入口（左の壁の後ろ寄り。正本）
module power_hole() {
    d = need(POWER_HOLE_D, "POWER_HOLE_D");
    if (!is_undef(d))
        translate([-WALL - 1, BODY_IN.y - POWER_HOLE_FROM_REAR, POWER_HOLE_Z])
            rotate([0, 90, 0]) cylinder(d = d, h = WALL + 2);
}

// コンセプト画像の前足。床の前の縁に、半球を2つ置く（見た目だけ）。
module front_paws() {
    for (x = [BODY_IN.x / 2 - PAW_SPACING / 2, BODY_IN.x / 2 + PAW_SPACING / 2])
        translate([x, -WALL, -FLOOR]) intersection() {
            scale([1, PAW_DEPTH / PAW_R, PAW_HEIGHT / PAW_R]) sphere(r = PAW_R);
            translate([-PAW_R, -PAW_DEPTH, 0]) cube([2 * PAW_R, PAW_DEPTH + PAW_R, PAW_HEIGHT]);
        }
}

// コンセプト画像の尻尾。右の壁の外の後ろ寄りに、上へ巻いた形（見た目だけ）。
// 後ろの壁には付けない（正本：後ろの壁には何も付けない）。
module tail() {
    translate([BODY_IN.x + WALL - 1, BODY_IN.y - TAIL_FROM_REAR, -FLOOR + TAIL_D / 2])
        for (i = [0 : TAIL_SEGMENTS - 1]) {
            a0 = i * 90 / TAIL_SEGMENTS;
            a1 = (i + 1) * 90 / TAIL_SEGMENTS;
            hull() {
                translate([TAIL_R * (1 - cos(a0)), 0, TAIL_R * sin(a0)]) sphere(d = TAIL_D);
                translate([TAIL_R * (1 - cos(a1)), 0, TAIL_R * sin(a1)]) sphere(d = TAIL_D);
            }
        }
}

// --- 後ろの壁 ---------------------------------------------------------------

// 板と、開口へ差し込む縁。ESP32 の USB の線を出す切り欠きを下の辺に開ける。
// 胴の外形（角を丸めた箱。ふたは含まない）
module body_outline() {
    translate([-WALL, -WALL, -FLOOR])
        rounded_box([BODY_OUT.x, BODY_OUT.y, BODY_IN.z + FLOOR], CORNER_R);
}

// 後ろの壁の厚みの板の範囲
module rear_slab() {
    translate([-WALL - 1, BODY_IN.y, -FLOOR - 1])
        cube([BODY_OUT.x + 2, WALL + 1, BODY_IN.z + FLOOR + 2]);
}

module rear_panel() {
    difference() {
        union() {
            // 板は、胴の角の丸めに合わせる
            intersection() {
                body_outline();
                rear_slab();
            }
            // 差し込む縁（開口の内側へ入る）。上は、ふたの差し込みの縁の下で止める
            translate([FIT, BODY_IN.y - REAR_LIP, 0])
                difference() {
                    cube([BODY_IN.x - 2 * FIT, REAR_LIP, BODY_IN.z - LID_LIP - FIT]);
                    translate([WALL, -0.1, WALL])
                        cube([BODY_IN.x - 2 * FIT - 2 * WALL, REAR_LIP + 0.2, BODY_IN.z]);
                }
        }
        usb_notch();
    }
}

module usb_notch() {
    w = need(USB_CABLE_D, "USB_CABLE_D");
    if (!is_undef(w))
        translate([B1_POS.x + B1_SIZE.x, BODY_IN.y - REAR_LIP - 1, -FLOOR - 1])
            cube([w + 2 * BOARD_GAP, REAR_LIP + WALL + 2, FLOOR + w + 1]);
}

// --- ふた -------------------------------------------------------------------

// ふたは殻の上の縁に載せ、内側へ縁を差し込む。servo の本体を通す切り抜きと、
// 耳を留めるねじ穴、縁から servo の切り抜きまでの線の切り込みを開ける。
module lid() {
    difference() {
        union() {
            translate([-WALL, -WALL, BODY_IN.z])
                rounded_box([BODY_OUT.x, BODY_OUT.y, FLOOR], CORNER_R);
            translate([FIT, FIT, BODY_IN.z - LID_LIP])
                difference() {
                    cube([BODY_IN.x - 2 * FIT, BODY_IN.y - 2 * FIT, LID_LIP]);
                    translate([WALL, WALL, -0.1])
                        cube([BODY_IN.x - 2 * FIT - 2 * WALL, BODY_IN.y - 2 * FIT - 2 * WALL, LID_LIP + 0.2]);
                }
        }
        servo_cutout();
        cable_slit();
    }
}

// servo の軸は、胴の幅と奥行きの真ん中（正本）。本体の長さは y の向きに置く（選択）。
module servo_cutout() {
    off = need(SG90_SHAFT_OFFSET, "SG90_SHAFT_OFFSET");
    pitch = need(SG90_EAR_HOLE_PITCH, "SG90_EAR_HOLE_PITCH");
    hole = need(SG90_EAR_PILOT_D, "SG90_EAR_PILOT_D");
    if (!is_undef(off)) {
        cy = SERVO_AXIS.y - off; // 本体の長さの中心
        translate([SERVO_AXIS.x - SG90_D / 2 - BOARD_GAP, cy - SG90_B / 2 - BOARD_GAP, BODY_IN.z - LID_LIP - 1])
            cube([SG90_D + 2 * BOARD_GAP, SG90_B + 2 * BOARD_GAP, LID_LIP + FLOOR + 2]);
        if (!is_undef(pitch) && !is_undef(hole))
            for (s = [-1, 1])
                translate([SERVO_AXIS.x, cy + s * pitch / 2, BODY_IN.z - 1])
                    cylinder(d = hole, h = FLOOR + 2);
    }
}

// 線の切り込み：ふたの後ろの縁から、軸の位置（奥行きの真ん中）まで。頭の底の切り欠きの真下に置く
// （HEAD_CABLE_X）。正本は縁からとだけ書く。
// 後ろの縁にしたのは選択で、B2 が後ろ寄りにあるため。servo の線は、servo がふたの下に下がるので、
// 胴の中にあり、この切り込みを通らない（正本の「同じふたの切り込みから」は、天板がふたの上にあった形）。
module cable_slit() {
    w = need(CABLE_SLIT_W, "CABLE_SLIT_W");
    if (!is_undef(w))
        translate([SERVO_AXIS.x + HEAD_CABLE_X - w / 2, SERVO_AXIS.y, BODY_IN.z - LID_LIP - 1])
            cube([w, BODY_IN.y - SERVO_AXIS.y + WALL + 1, LID_LIP + FLOOR + 2]);
}

// --- 確かめ -----------------------------------------------------------------

// servo の本体の底が、B1 の上の ESP32 に当たらないか。
module check_servo_clearance() {
    servo_bottom = BODY_IN.z + FLOOR - SG90_F;
    top = B1_SIZE.z + ESP32_H_ON_B1 + ESP32_WIRE_SPACE;
    echo(str("モデルの値（現物で確かめていない）：servo の本体の底 ", servo_bottom,
             "、ESP32 の上の線の余裕の上 ", top, "、隙間 ", servo_bottom - top));
    assert(servo_bottom > top + SERVO_BOTTOM_CLEAR,
        str("servo の底 ", servo_bottom, " が ESP32 の上の線 ", top, " に近すぎる"));
}

// Pi を右の壁に立てたときの、胴の中への張り出し（柱、基板からヘッダーの先、線の余裕）。
// B1 の右の、ESP32 の USB のための空き（正本の 28）と、奥行きで重なる範囲を出す。
// 重なりは、USB の線の高さと Pi の下の端の高さ次第なので、作業リストの3で確かめる。
module check_pi_space() {
    reach = PI_STANDOFF_H + PI_H_HEADER + PI_WIRE_SPACE;
    x0 = BODY_IN.x - reach;
    y_overlap = (B1_POS.y + B1_SIZE.y) - PI_POS_Y;
    echo(str("モデルの値（現物で確かめていない）：Pi の張り出し ", reach, "（x ", x0, " から右の壁まで）、",
             "B1 の右の USB の空きと奥行きで重なる長さ ", max(y_overlap, 0),
             "、Pi の下の端の高さ ", PI_POS_Z));
    assert(x0 > B2_POS.x + BB601_SIZE.x, "Pi の張り出しが B2 に掛かる");
}

check_servo_clearance();
check_pi_space();

// --- 出力 -------------------------------------------------------------------

if (PART == "shell") body_shell();
else if (PART == "rear") rear_panel();
else if (PART == "lid") lid();
else if (PART == "assembly") {
    color("ivory") body_shell();
    color("wheat") rear_panel();
    color("ivory", 0.6) lid();
} else if (PART != "none") assert(false, str("PART が不明: ", PART));
