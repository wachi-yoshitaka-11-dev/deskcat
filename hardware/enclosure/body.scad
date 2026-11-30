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
            feet();
        }
        // 中をくり抜く（ふたは別の部品）。角は外形と同じ中心で丸め、壁の厚みを角でも保つ
        linear_extrude(BODY_IN.z + 1) inner_plan(0);
        // 後ろの壁の厚みの分を、左右の壁ごと切り離す（後ろの壁の板がここに入る）
        rear_slab();
        power_hole();
        led_holes();
        vent_holes();
    }
    led_sleeves();
    // 床の上の板（B1、B2）の位置決め
    translate([B1_POS.x, B1_POS.y, 0]) corner_guides([B1_SIZE.x, B1_SIZE.y], t = GUIDE_T);
    translate([B2_POS.x, B2_POS.y, 0]) corner_guides([BB601_SIZE.x, BB601_SIZE.y], t = GUIDE_T);
    // 前の壁の内側の B3（長い辺を横に、壁に貼る）
    translate([B3_X, 0, B3_Z])
        rotate([-90, 0, 0]) mirror([0, 1, 0]) corner_guides([BB601_SIZE.x, BB601_SIZE.y], len = B3_GUIDE_LEN, t = GUIDE_T);
    pi_standoffs();
}

// Pi のねじの先が、柱の下穴の深さを超えないこと。基板の厚みは測っていないので 0 とみなす（厳しい側）。
// 今の値（ねじ 6、柱 6）は、厚みを 0 とみなすと等しく、先が柱の底（右の壁の面）にちょうど届く。
// 実際は基板の厚みの分だけ浅くなるので、先は柱の底に届かない。作業リストの3で確かめる。
// 等しいときは通す（厚み 0 は起こらない前提の上の境目のため。柱を伸ばして Pi の位置を動かすほどではない）。
assert(PI_SCREW_L <= PI_STANDOFF_H, "Pi のねじの先が、柱の下穴の底を超えて右の壁に当たる");

// Pi Zero W を右の壁の内側に立てる、M2.5 の穴に合わせた柱4本。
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

// LED を見せる前の壁の穴。外の面から窓（LED_WINDOW_D）、内側の面から LED の太さの受け（LED_SEAT_D）を
// 掘り、窓の縁として LED_FRONT_SKIN を残す。y＝0 が前の壁の内側の面、y＝−WALL が外の面。
module led_holes() {
    for (x = LED_X) {
        translate([x, -WALL - 1, LED_Z]) rotate([-90, 0, 0]) cylinder(d = LED_WINDOW_D, h = WALL + 2);
        translate([x, -WALL + LED_FRONT_SKIN, LED_Z]) rotate([-90, 0, 0])
            cylinder(d = LED_SEAT_D, h = WALL - LED_FRONT_SKIN + LED_SLEEVE_L + 1);
    }
}

// LED を差し込む筒。前の壁の内側の面から後ろへ立てる（中は led_holes() の受けと同じ径）。
module led_sleeves() {
    for (x = LED_X)
        translate([x, 0, LED_Z]) rotate([-90, 0, 0]) difference() {
            cylinder(d = LED_SEAT_D + 2 * LED_SLEEVE_T, h = LED_SLEEVE_L);
            translate([0, 0, -1]) cylinder(d = LED_SEAT_D, h = LED_SLEEVE_L + 2);
        }
}

// LED の窓と筒が、前の壁の平らな所に収まり、B3 の位置決め、ふたの差し込む縁、前足に当たらないこと。
module check_leds() {
    r = LED_SEAT_D / 2 + LED_SLEEVE_T;            // 筒の外の半径
    b3_x0 = B3_X - BOARD_GAP - GUIDE_T;           // B3 の位置決めの縁の左の端
    b3_x1 = B3_X + BB601_SIZE.x + BOARD_GAP + GUIDE_T;
    flat_x0 = CORNER_R - WALL;                     // 前の角の丸めが終わる所（内側）
    lid_z = BODY_IN.z - LID_LIP - FIT;             // ふたの差し込む縁の下の端
    paw_top = PAW_HEIGHT - FLOOR;                  // 前足の上の端（床の内側の面から）
    assert(LED_WINDOW_D_MAX < LED_D - LED_TOL, "窓が（印刷で太くなると）LED より太く、LED が外へ抜ける");
    assert(LED_FRONT_SKIN < WALL, "窓の縁が前の壁より厚い");
    // 赤のつば（最大 LED_RED_FLANGE_D + LED_TOL）は受けより太くなりうるので、頭が窓の縁に着いたとき、
    // つばの前の面が筒の後ろの端より後ろにあること。長さとつばの厚みは公差で短い側・厚い側を取り、
    // 頭が窓へ入り込むぶん（LED_DOME_IN_WINDOW。窓は印刷で太くなった径）と、窓の縁の面と筒の後ろの端の
    // 印刷のばらつき（LED_PRINT_ALLOW を2つ）を引く。
    seat_depth = WALL - LED_FRONT_SKIN + LED_SLEEVE_L;   // 窓の縁から筒の後ろの端まで
    // 窓の縁の面から、赤のつばの前の面まで（下限）
    to_flange = (LED_RED_LEN - LED_TOL) - (LED_RED_FLANGE_T + LED_TOL) - LED_DOME_IN_WINDOW - 2 * LED_PRINT_ALLOW;
    assert(LED_RED_FLANGE_D + LED_TOL <= LED_SEAT_D || to_flange > seat_depth,
           "赤の LED のつばが、頭が窓の縁に着く前に筒に入り、受けに詰まる");
    assert(LED_PITCH > 2 * r, "LED の筒どうしが重なる");
    for (x = LED_X) {
        assert(apart([x - r, x + r], [b3_x0, b3_x1]), str("LED の筒が B3 の位置決めの縁に当たる：x ", x));
        assert(x - r >= flat_x0 && x + r <= BODY_IN.x - flat_x0, str("LED の筒が前の角の丸めに掛かる：x ", x));
    }
    assert(LED_Z + r <= lid_z, "LED の筒が、ふたの差し込む縁に当たる");
    assert(LED_Z - r >= paw_top, "LED の窓が前足に掛かる");
    echo(str("モデルの値（現物で確かめていない）：LED の筒の外の径 ", 2 * r, "、赤のつばの前の面から筒の後ろの端まで（下限。頭の入り込みと印刷の余裕を引いた後） ",
             to_flange - seat_depth, "、LED の頭が前の面から出る量（上限。窓の縁が印刷で薄くなった値） ", LED_DOME_IN_WINDOW - (LED_FRONT_SKIN - LED_PRINT_ALLOW),
             "、筒の上の端からふたの縁まで ",
             lid_z - (LED_Z + r), "、B3 の位置決めの縁から左の筒まで ", min(LED_X) - r - b3_x1,
             "、右の筒から前の角の丸めまで ", BODY_IN.x - flat_x0 - (max(LED_X) + r)));
}
check_leds();

// 通気の穴（作業リストの7）。吸う穴は床の ENV-01 の真下、吐く穴は右の壁の高い所。
module vent_holes() {
    for (x = VENT_IN_X)
        translate([x - VENT_W / 2, VENT_IN_Y[0], -FLOOR - 1]) cube([VENT_W, VENT_IN_Y[1] - VENT_IN_Y[0], FLOOR + 2]);
    for (y = VENT_OUT_Y)
        translate([BODY_IN.x - 1, y - VENT_W / 2, VENT_OUT_Z[0]]) cube([WALL + 2, VENT_W, VENT_OUT_Z[1] - VENT_OUT_Z[0]]);
}

// 後ろの仮の脚（作業リストの7）。作業リストの8で後ろ足に置き換える。
module feet() {
    for (p = FOOT_POS)
        translate([p.x, p.y, -FLOOR - FOOT_H]) cylinder(d = FOOT_D, h = FOOT_H + 0.01);
}

// ENV-01 の本体の範囲。a 行の穴と 1 列の穴から板の縁までの距離（TBD）を 0〜ENV_POS_TOL の幅で見込み、
// B3 は位置決めの縁の中で BOARD_GAP だけ動くとする。返すのは [[x の最小, x の最大], [z の最小, z の最大]] の、
// いちばん広い範囲と、どの場合にも本体が掛かる範囲。
function env_x(e) = let(
        x_right = B3_X + BB601_SIZE.x,                              // 板の右の辺（1 列の側）
        c0 = x_right - e - (ENV_COLS[1] - 1) * BB_PITCH,            // 15 列の穴
        c1 = x_right - e - (ENV_COLS[0] - 1) * BB_PITCH,            // 10 列の穴
        over = (ENV_BOARD.x - (ENV_COLS[1] - ENV_COLS[0]) * BB_PITCH) / 2)
    [c0 - over, c1 + over];

module check_vents() {
    lid_z = BODY_IN.z - LID_LIP - FIT;
    flat = CORNER_R - WALL;                               // 前の角の丸めが終わる所（内側）
    b3_guide_x = [B3_X - BOARD_GAP - GUIDE_T + B3_GUIDE_LEN, B3_X + BB601_SIZE.x + BOARD_GAP + GUIDE_T - B3_GUIDE_LEN]; // 下の角の位置決めの内の端
    // ENV-01 の本体：e は 1 列の穴から右の辺までの距離（0〜ENV_POS_TOL）、B3 の左右の動き BOARD_GAP も足す
    wide = [env_x(ENV_POS_TOL)[0] - BOARD_GAP, env_x(0)[1] + BOARD_GAP];
    env_low = B3_Z - BOARD_GAP - ENV_BOARD.y;             // a 行の穴が板の下の辺にあり、板が下へ動いた場合
    assert(env_low >= ENV_FLOOR_CLEAR, str("ENV-01 の本体の下の端（", env_low, "）が床に近すぎる"));
    assert(wide[0] >= b3_guide_x[0] && wide[1] <= b3_guide_x[1], "ENV-01 の本体が B3 の下の角の位置決めに掛かる");
    for (e = [0, ENV_POS_TOL], d = [-BOARD_GAP, BOARD_GAP]) {
        r = env_x(e) + [d, d];
        hit = [for (x = VENT_IN_X) if (span([x - VENT_W / 2, x + VENT_W / 2], r)) x];
        assert(len(hit) > 0, str("ENV-01 の下に吸う穴が無い（1 列から辺まで ", e, "、板のずれ ", d, "）"));
    }
    // 吸う穴（床）：床に貼る板の位置決めの下に掛からない（掛かると板でふさがる）。前の角の丸めと脚を避ける
    b1_y0 = B1_POS.y - BOARD_GAP - GUIDE_T;               // B1 の位置決めの前の端（B2 はさらに後ろ）
    assert(VENT_IN_Y[1] + VENT_EDGE <= b1_y0, "吸う穴が、床に貼る B1 の下に掛かる");
    assert(VENT_IN_Y[0] >= VENT_EDGE, "吸う穴が前の壁に近すぎる");
    for (x = VENT_IN_X) {
        assert(x - VENT_W / 2 >= flat + VENT_EDGE && x + VENT_W / 2 <= BODY_IN.x - flat - VENT_EDGE, str("吸う穴が前の角の丸めに掛かる：x ", x));
        for (p = FOOT_POS)
            assert(apart([x - VENT_W / 2, x + VENT_W / 2], [p.x - FOOT_D / 2 - VENT_EDGE, p.x + FOOT_D / 2 + VENT_EDGE])
                   || !span([VENT_IN_Y[0], VENT_IN_Y[1]], [p.y - FOOT_D / 2 - VENT_EDGE, p.y + FOOT_D / 2 + VENT_EDGE]),
                   str("吸う穴が脚に掛かる：x ", x));
        // 前足の下へ伸ばした所（外形を囲む四角で見る。厳しい側）
        for (px = PAW_X)
            assert(apart([x - VENT_W / 2, x + VENT_W / 2], [px - PAW_R - VENT_EDGE, px + PAW_R + VENT_EDGE])
                   || VENT_IN_Y[0] >= -WALL + PAW_DEPTH + VENT_EDGE,
                   str("吸う穴が前足の下の支えに掛かる：x ", x));
    }
    for (i = [1 : len(VENT_IN_X) - 1]) assert(VENT_IN_X[i] - VENT_IN_X[i - 1] >= VENT_W + VENT_EDGE, "吸う穴どうしが近すぎる");
    // 脚：4つ以上で、胴の内側の真ん中を前後左右から囲む（前だけだと後ろへ傾く）。重さの中心は測っていないので、
    // 内側の真ん中で代える
    c = [BODY_IN.x / 2, BODY_IN.y / 2];
    sup = concat([for (px = PAW_X) [px, -WALL]], FOOT_POS);   // 前足2つと、後ろの仮の脚
    assert(len(sup) >= 4, "支えが4つより少ない");
    for (sx = [-1, 1], sy = [-1, 1])
        assert(len([for (p = sup) if (sx * (p.x - c.x) > 0 && sy * (p.y - c.y) > 0) p]) > 0,
               str("胴の真ん中の", sx < 0 ? "左" : "右", sy < 0 ? "前" : "後ろ", "に支えが無い"));
    assert(FOOT_H > 0, "支えの高さが 0 で、底の隙間が無い");
    // 吐く穴
    pi_y0 = PI_POS_Y - PI_STANDOFF_D / 2;                 // Pi の前の端（柱の外を含む）
    tail_y = BODY_IN.y - TAIL_FROM_REAR - TAIL_D / 2;     // 尻尾の付け根の前の端
    for (y = VENT_OUT_Y) {
        assert(y - VENT_W / 2 >= flat + VENT_EDGE, str("吐く穴が前の角の丸めに掛かる：y ", y));
        assert(y + VENT_W / 2 + VENT_EDGE <= pi_y0, str("吐く穴が Pi の後ろに入る：y ", y));
        assert(y + VENT_W / 2 + VENT_EDGE <= tail_y, str("吐く穴が尻尾に掛かる：y ", y));
    }
    for (i = [1 : len(VENT_OUT_Y) - 1]) assert(VENT_OUT_Y[i] - VENT_OUT_Y[i - 1] >= VENT_W + VENT_EDGE, "吐く穴どうしが近すぎる");
    assert(VENT_OUT_Z[1] + VENT_EDGE <= lid_z, "吐く穴が、ふたの差し込む縁に掛かる");
    echo(str("モデルの値（現物で確かめていない）：ENV-01 の本体の x ", wide, "（幅を見込んだ範囲）、下の端 ", env_low,
             "、吸う穴の面積 ", len(VENT_IN_X) * VENT_W * (VENT_IN_Y[1] - VENT_IN_Y[0]),
             "、吐く穴の面積 ", len(VENT_OUT_Y) * VENT_W * (VENT_OUT_Z[1] - VENT_OUT_Z[0]), "、底の隙間 ", FOOT_H));
}
check_vents();

// コンセプト画像の前足。床の前の縁に、半球を2つ置く。底の外形のまま FOOT_H だけ下へ伸ばし、胴の前の支えにする。
module front_paws() {
    for (x = PAW_X)
        translate([x, -WALL, -FLOOR]) {
            paw();
            translate([0, 0, -FOOT_H]) linear_extrude(FOOT_H + 0.01) projection(cut = true) translate([0, 0, -0.01]) paw();
        }
}

module paw() {
    intersection() {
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

// 胴の内側の平面の形（上から見た形）。inset だけ内へ寄せる。角は外形の丸めと同じ中心にする
// （前の角は CORNER_R − WALL、後ろの角は直角）。
module inner_plan(inset) {
    translate([inset, inset])
        rounded_plan([BODY_IN.x - 2 * inset, BODY_IN.y - 2 * inset],
                     max(CORNER_R - WALL - inset, 0.5), max(CORNER_R_REAR - WALL - inset, 0));
}

// ふたの差し込む縁の平面の形（壁の内側に沿う、厚み WALL の輪）
module lip_plan() {
    difference() {
        inner_plan(FIT);
        inner_plan(FIT + WALL);
    }
}

// 胴の外形の平面の形
module outer_plan() {
    translate([-WALL, -WALL]) rounded_plan([BODY_OUT.x, BODY_OUT.y], CORNER_R, CORNER_R_REAR);
}

// 胴の外形（角を丸めた箱。ふたは含まない）
module body_outline() {
    translate([0, 0, -FLOOR]) linear_extrude(BODY_IN.z + FLOOR) outer_plan();
}

// 後ろの壁の厚みの板の範囲
module rear_slab() {
    translate([-WALL - 1, BODY_IN.y, -FLOOR - 1])
        cube([BODY_OUT.x + 2, WALL + 1, BODY_IN.z + FLOOR + 2]);
}

// 後ろの壁の差し込む縁の範囲（左右の脚と床の帯。U の形で、後ろは開く）。
// どれも y＝BODY_IN.y まで伸ばし、後ろの壁の板（y＝BODY_IN.y から）に接する。
// 胴の内側の後ろの角は直角なので、脚は左右の壁に沿ってまっすぐ置ける。
// 位置と高さは params.scad の REAR_LIP_Y0、REAR_LIP_LEG_X、REAR_LIP_H。
module rear_lip() {
    for (x = REAR_LIP_LEG_X)
        translate([x, REAR_LIP_Y0, 0]) cube([WALL, BODY_IN.y - REAR_LIP_Y0, REAR_LIP_H]);
    translate([FIT, REAR_LIP_Y0, 0]) cube([BODY_IN.x - 2 * FIT, BODY_IN.y - REAR_LIP_Y0, WALL]);
}

// 板と、開口へ差し込む縁。ESP32 の USB の線を出す切り欠きを下の辺に開ける。
module rear_panel() {
    difference() {
        union() {
            // 板は、胴の角の丸めに合わせる
            intersection() {
                body_outline();
                rear_slab();
            }
            rear_lip();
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
// 耳を留めるねじの下穴、後ろの縁から軸の位置までの線の切り込み（cable_slit）を開ける。
module lid() {
    difference() {
        union() {
            translate([0, 0, BODY_IN.z]) linear_extrude(FLOOR) outer_plan();
            translate([0, 0, BODY_IN.z - LID_LIP]) linear_extrude(LID_LIP) lip_plan();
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

// servo の本体の底が、B1 の上の ESP32 と、その上の線に当たらないか。
module check_servo_clearance() {
    h = need(ESP32_H_ON_B1, "ESP32_H_ON_B1");
    ws = need(ESP32_WIRE_SPACE, "ESP32_WIRE_SPACE");
    if (!is_undef(h) && !is_undef(ws)) {
        servo_bottom = BODY_IN.z + FLOOR - SG90_F;
        top = B1_SIZE.z + h + ws;
        echo(str("モデルの値（現物で確かめていない）：servo の本体の底 ", servo_bottom,
                 "、ESP32 の上の線の余裕の上 ", top, "、隙間 ", servo_bottom - top));
        assert(servo_bottom > top + SERVO_BOTTOM_CLEAR,
            str("servo の底 ", servo_bottom, " が ESP32 の上の線 ", top, " に近すぎる"));
    }
}

// 2つの区間 [a0, a1] と [b0, b1] の重なりの長さ
function span(a, b) = max(min(a[1], b[1]) - max(a[0], b[0]), 0);
// 2つの区間が、隙間を空けて離れているか（接しているだけのときは false）
function apart(a, b) = a[1] < b[0] || b[1] < a[0];

// Pi を右の壁に立てたときの張り出しを、B1 と、その右の ESP32 の USB の空き（正本の 28）を
// 合わせた範囲と比べる。
// - 固いもの（Pi の基板とヘッダー）と、ESP32 の測った高さまでの箱は、重ならないことを assert で確かめる
//   （x と y では重なるので、高さで離れている必要がある）
// - USB の線のプラグの高さは測っていない。線の余裕（Pi のヘッダーの先と、ESP32 の上）どうしの
//   重なりと合わせて、ECHO に出し、作業リストの3で確かめる
// - Pi の箱と、後ろの壁の差し込みの縁が重ならないことを assert で確かめる
module check_pi_space() {
    hp = need(PI_H_HEADER, "PI_H_HEADER");
    wp = need(PI_WIRE_SPACE, "PI_WIRE_SPACE");
    he = need(ESP32_H_ON_B1, "ESP32_H_ON_B1");
    we = need(ESP32_WIRE_SPACE, "ESP32_WIRE_SPACE");
    if (!is_undef(hp) && !is_undef(wp) && !is_undef(he) && !is_undef(we)) {
        rigid_x = [BODY_IN.x - PI_STANDOFF_H - hp, BODY_IN.x]; // Pi の固いもの（柱、基板、ヘッダー）
        wire_x = [rigid_x[0] - wp, BODY_IN.x];                 // 線の余裕まで含めた範囲
        pi_y = [PI_POS_Y, PI_POS_Y + PI_SIZE.x];
        pi_z = [PI_POS_Z, PI_POS_Z + PI_SIZE.y];
        esp_x = [B1_POS.x, B1_POS.x + B1_SIZE.x + B1_USB_SPACE]; // B1 と USB の空き
        esp_y = [B1_POS.y, B1_POS.y + B1_SIZE.y];
        esp_top = B1_SIZE.z + he;       // 測った高さの上
        wire_top = esp_top + we;        // 線の余裕の上
        rigid = [span(rigid_x, esp_x), span(pi_y, esp_y), span(pi_z, [0, esp_top])];
        assert(apart(rigid_x, esp_x) || apart(pi_y, esp_y) || pi_z[0] > esp_top,
            str("Pi の固いものが、B1 の上の ESP32 と USB の空きに掛かるか接する（x ", rigid[0], " × y ", rigid[1],
                " × z ", rigid[2], "）"));
        // 線の余裕どうしの重なりは、ESP32 のある B1 の上だけで数える（USB の空きの上に ESP32 の線は無い）
        b1_x = [B1_POS.x, B1_POS.x + B1_SIZE.x];
        ov = [span(wire_x, b1_x), span(pi_y, esp_y), span(pi_z, [0, wire_top])];
        echo(str("モデルの値（現物で確かめていない）：Pi の張り出し ", BODY_IN.x - wire_x[0],
                 "（固いものは ", BODY_IN.x - rigid_x[0], "）、Pi の下の端の高さ ", pi_z[0],
                 "、ESP32 の測った高さの上 ", esp_top, "。Pi の固いものは、USB の空きの上に x ", rigid[0],
                 " × y ", rigid[1], " で掛かる（USB の線のプラグの高さは測っていない）。",
                 "線の余裕どうしの B1 の上での重なり x ", ov[0], " × y ", ov[1], " × z ", ov[2]));
        assert(apart(wire_x, [B2_POS.x, B2_POS.x + BB601_SIZE.x]) || apart(pi_y, [B2_POS.y, B2_POS.y + BB601_SIZE.y]),
            "Pi の張り出しが B2 に掛かるか接する");
        // 後ろの壁の差し込みの縁（右の脚と床の帯）。Pi の y の範囲が縁の前の面より前なら、どちらにも掛からない
        lip_y = [REAR_LIP_Y0, BODY_IN.y];
        assert(apart(pi_y, lip_y), "Pi が後ろの壁の差し込みの縁に掛かるか接する");
        // 頭の線の束は、ふたの切り込み（cable_slit）から胴の中へ下り、Pi の線の余裕の上を通る
        sw = need(CABLE_SLIT_W, "CABLE_SLIT_W");
        if (!is_undef(sw)) {
            slit_x = [SERVO_AXIS.x + HEAD_CABLE_X - sw / 2, SERVO_AXIS.x + HEAD_CABLE_X + sw / 2];
            slit_y = [SERVO_AXIS.y, BODY_IN.y];
            echo(str("モデルの値（現物で確かめていない）：ふたの切り込み（頭の線の束が下りる所）と、",
                     "Pi の線の余裕の重なり x ", span(slit_x, wire_x), " × y ", span(slit_y, pi_y)));
        }
    }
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
