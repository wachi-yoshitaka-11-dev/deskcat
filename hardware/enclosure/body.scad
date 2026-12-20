// DeskCat の胴（#829）。寸法は params.scad だけに置く。
//
// 部品：
//   body_shell()  胴の殻（床・前・左右の壁。後ろとふたは開いている）
//   rear_panel()  後ろの壁（抜いて外せる。何も付けない。正本）
//   lid(n)        ふた（servo を留める。線の切り込み。左右の壁の上の端を挟む外の出っ張り）。n は試し片の番号（LID_GROOVE_PICK）
//   lid_test()    ふたの溝の幅を選ぶ試し片5つ
// 出力は PART で選ぶ（"shell"、"rear"、"lid"、"lid_test"、"rear_test"、"assembly"）。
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
            legs();
        }
        // 中をくり抜く（ふたは別の部品）。角は外形と同じ中心で丸め、壁の厚みを角でも保つ
        linear_extrude(BODY_IN.z + 1) inner_plan(0);
        // 後ろの壁の厚みの分を、左右の壁ごと切り離す（後ろの壁の板がここに入る）
        rear_slab();
        led_holes();
        vent_holes();
    }
    // 下の縁の丸めの内側の肉（外形の中だけ。外の丸みからはみ出さない）
    intersection() {
        inner_fill();
        body_outline();
    }
    led_sleeves();
    // 床に寝かせる3枚の板の位置決め
    for (b = [[B1_POS, B1_PLAN], [B2_POS, B2_PLAN], [B3_POS, B3_PLAN]])
        translate([b[0].x, b[0].y, 0]) corner_guides(b[1], t = GUIDE_T);
    pi_standoffs();
    usb_fork();
    usb_claws();
    j5_claws();
    proto02_standoffs();
}

// Pi のねじの先が、柱の下穴の深さを超えないこと。基板の厚みは測っていないので 0 とみなす（厳しい側）。
// 今の値（ねじ 6、柱 6）は、厚みを 0 とみなすと等しく、先が柱の底（床の面）にちょうど届く。
// 実際は基板の厚みの分だけ浅くなるので、先は柱の底に届かない。作業リストの3で確かめる。
// 等しいときは通す（厚み 0 は起こらない前提の上の境目のため。柱を伸ばして Pi の位置を動かすほどではない）。
assert(PI_SCREW_L <= PI_STANDOFF_H, "Pi のねじの先が、柱の下穴の底を超えて床に当たる");

// Pi Zero W を床に寝かせる、M2.5 の穴に合わせた柱4本。
module pi_standoffs() {
    short = need(PI_HOLE_PITCH_SHORT, "PI_HOLE_PITCH_SHORT");
    hole = need(PI_SCREW_HOLE_D, "PI_SCREW_HOLE_D");
    if (!is_undef(short) && !is_undef(hole))
        for (p = pi_holes())
            translate([p.x, p.y, 0]) difference() {
                cylinder(d = PI_STANDOFF_D, h = PI_STANDOFF_H);
                translate([0, 0, -0.1]) cylinder(d = hole, h = PI_STANDOFF_H + 0.2);
            }
}

// Pi の取付穴の中心（上から見た x, y）。長い辺は前後の向き。
function pi_holes() = [for (dx = [0, PI_HOLE_PITCH_SHORT], dy = [0, PI_HOLE_PITCH_LONG])
    [PI_POS.x + PI_HOLE_EDGE + dx, PI_POS.y + PI_HOLE_EDGE + dy]];

// ESP32 の USB の線の受け。プラグの先に床から立てる柱2本で、線を挟んで横へずれないようにする
// （上は開ける。線の重さをプラグに掛けないため）。
// 組んだ現物：真ん中側（x の大きい側）の1本は線の道をふさいだので、線の下の面に合わせて切り、線を下から支える台にした
// （#829 issuecomment-7454261744。高さは測っていない）。形は刷ったときのまま描く（params.scad の USB_FORK_H のコメント）。
module usb_fork() {
    cx = (USB_SPACE[0][0] + USB_SPACE[0][1]) / 2;
    for (s = [-1, 1])
        translate([cx + s * (USB_CABLE_W / 2 + USB_FORK_T / 2) - USB_FORK_T / 2, USB_FORK_Y - USB_FORK_T / 2, 0])
            cube([USB_FORK_T, USB_FORK_T, USB_FORK_H]);
}

// ESP32 の USB の線を、左の壁ぞいに支える爪。壁から出した L の形で、上を開けて線を落とし込む。
// 組んだ現物では使わない部品である（線は床の上をまっすぐ後ろへ通す。判断：TL）。刷ってあるので形は残す。
module usb_claws() {
    for (y = USB_CLAW_Y)
        translate([0, y - USB_CLAW_T / 2, USB_ROUTE_Z[0] - USB_CLAW_T]) {
            cube([USB_CABLE_W + USB_CLAW_T, USB_CLAW_T, USB_CLAW_T]);                 // 底
            translate([USB_CABLE_W, 0, 0]) cube([USB_CLAW_T, USB_CLAW_T, USB_ROUTE_Z[1] - USB_ROUTE_Z[0] + USB_CLAW_T]); // 外の柱
        }
}

// 電源の基板（PROTO-02）を右の壁に留める柱4本。四隅の取付穴からタッピンねじ 2.6×6（LCD と同じ）をねじ込む（作業リストの7）。
module proto02_standoffs() {
    for (p = PROTO02_MOUNT) {
        translate([BODY_IN.x, p[0], p[1]]) rotate([0, -90, 0]) difference() {
            cylinder(d = PROTO02_STANDOFF_D, h = PROTO02_STANDOFF_H);
            translate([0, 0, -0.1]) cylinder(d = LCD_SCREW_HOLE_D, h = PROTO02_STANDOFF_H + 0.2);
        }
        if (proto02_on_groove(p)) {
            b = proto02_pad(p);
            difference() {
                translate([BODY_IN.x - PROTO02_PAD_T, b[0][0], b[1][0]]) cube([PROTO02_PAD_T + 0.01, b[0][1] - b[0][0], b[1][1] - b[1][0]]);
                translate([BODY_IN.x + 0.1, p[0], p[1]]) rotate([0, -90, 0]) cylinder(d = LCD_SCREW_HOLE_D, h = PROTO02_PAD_T + 0.2);
            }
        }
    }
}
// 柱の根元が、右の壁の溝の区画の裏に来るか（溝は貫通しない区画。貫通の区画は下の assert が柱を離す）
function proto02_on_groove(p) = let(r = PROTO02_STANDOFF_D / 2)
    len([for (s = side_slots(up_blocks(false))) if (!apart([p[0] - r, p[0] + r], [s[0], s[1]]) && !apart([p[1] - r, p[1] + r], [s[2], s[3]])) 1]) > 0;
// 台の [y の範囲, z の範囲]
function proto02_pad(p) = let(h = PROTO02_STANDOFF_D / 2 + PROTO02_PAD_MARGIN) [[p[0] - h, p[0] + h], [p[1] - h, p[1] + h]];
// ねじの先が柱の底（壁の面）を超えない（基板の厚みを 0 とみなす。Pi の柱と同じ考え方）。
// 柱は、はんだ面の導体とはんだの盛りを壁に触れさせない高さにする。
assert(LCD_SCREW_L <= PROTO02_STANDOFF_H, "電源の基板のねじの先が、柱の底を超えて右の壁に当たる");
assert(PROTO02_STANDOFF_H >= PROTO02_SOLDER_SIDE + 1, "電源の基板のはんだ面が右の壁に近い");
// 台は柱の根元に収まり、はんだ面に触れない。台の上と下の縁は、溝の上と下の肉の帯に載る（溝を幅いっぱいにまたぐ）
assert(PROTO02_STANDOFF_H - PROTO02_PAD_T >= PROTO02_SOLDER_SIDE + 1, "柱の台が電源の基板のはんだ面に近い");
for (p = PROTO02_MOUNT) if (proto02_on_groove(p)) {
    b = proto02_pad(p);
    for (s = side_slots(up_blocks(false)))
        if (!apart(b[0], [s[0], s[1]]) && !apart(b[1], [s[2], s[3]]))
            assert(s[2] >= b[1][0] && s[3] <= b[1][1], "柱の台が、溝を上下の幅いっぱいにまたいでいない");
}
// 柱が、右の上の段の貫通の穴と、J5 の爪に当たらない
for (p = PROTO02_MOUNT) {
    r = PROTO02_STANDOFF_D / 2;
    for (s = side_slots(up_blocks(true)))
        assert(apart([p[0] - r, p[0] + r], [s[0] - VENT_EDGE, s[1] + VENT_EDGE]) || apart([p[1] - r, p[1] + r], [s[2] - VENT_EDGE, s[3] + VENT_EDGE]),
               "電源の基板の柱が右の上の貫通の穴に掛かる");
    for (y = J5_CLAW_Y) assert(apart([p[0] - r, p[0] + r], [y - USB_CLAW_T / 2, y + USB_CLAW_T / 2]), "電源の基板の柱が J5 の爪に当たる");
}

// J5 の爪が、右の壁の穴（貫通と溝）の上に載らない（溝の裏の薄い所に付けない）
for (y = J5_CLAW_Y, s = concat(side_slots(VENT_SIDE_UP), side_slots(VENT_SIDE_LOW)))
    assert(apart([y - USB_CLAW_T / 2, y + USB_CLAW_T / 2], [s[0] - VENT_EDGE, s[1] + VENT_EDGE])
           || apart([J5_ROUTE_Z[0] - USB_CLAW_T, J5_ROUTE_Z[1] + USB_CLAW_T], [s[2] - VENT_EDGE, s[3] + VENT_EDGE]),
           str("J5 の爪（y ", y, "）が右の壁の穴に掛かる"));

// 電源の線（J5 へ）を右の壁の内側で支える爪。USB の爪を右の壁へ鏡にした形。
module j5_claws() {
    w = POWER_CABLE_D + 1;
    for (y = J5_CLAW_Y)
        translate([BODY_IN.x, y - USB_CLAW_T / 2, J5_ROUTE_Z[0] - USB_CLAW_T]) mirror([1, 0, 0]) {
            cube([w + USB_CLAW_T, USB_CLAW_T, USB_CLAW_T]);
            translate([w, 0, 0]) cube([USB_CLAW_T, USB_CLAW_T, J5_ROUTE_Z[1] - J5_ROUTE_Z[0] + USB_CLAW_T]);
        }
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

// LED の窓と筒が、前の壁の平らな所に収まり、ふたの差し込む縁に当たらないこと。
module check_leds() {
    r = LED_SEAT_D / 2 + LED_SLEEVE_T;            // 筒の外の半径
    flat_x0 = CORNER_R - WALL;                     // 前の角の丸めが終わる所（内側）
    lid_z = BODY_IN.z - LID_LIP - FIT;             // ふたの差し込む縁の下の端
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
    for (x = LED_X)
        assert(x - r >= flat_x0 && x + r <= BODY_IN.x - flat_x0, str("LED の筒が前の角の丸めに掛かる：x ", x));
    assert(LED_Z + r <= lid_z, "LED の筒が、ふたの差し込む縁に当たる");
    echo(str("モデルの値（現物で確かめていない）：LED の筒の外の径 ", 2 * r, "、赤のつばの前の面から筒の後ろの端まで（下限。頭の入り込みと印刷の余裕を引いた後） ",
             to_flange - seat_depth, "、LED の頭が前の面から出る量（上限。窓の縁が印刷で薄くなった値） ", LED_DOME_IN_WINDOW - (LED_FRONT_SKIN - LED_PRINT_ALLOW),
             "、筒の上の端からふたの縁まで ", lid_z - (LED_Z + r),
             "、右の筒から前の角の丸めまで ", BODY_IN.x - flat_x0 - (max(LED_X) + r)));
}
check_leds();

// --- 通気の穴 ---------------------------------------------------------------

// 横の区画の各スリットの [y0, y1, z0, z1]
function side_slots(blocks) = [for (b = blocks, k = [0 : b[2] - 1])
    [b[0], b[0] + VENT_LEN, b[1] + k * VENT_PITCH, b[1] + k * VENT_PITCH + VENT_W]];
// 床のスリットの [x0, x1]。m が真のときは左右の鏡の位置
function floor_slots(m) = [for (x = VENT_FLOOR_X) let(c = m ? BODY_IN.x - x : x) [c - VENT_W / 2, c + VENT_W / 2]];

// 左右の壁と床の穴。貫通（through）か、外から VENT_GROOVE_D の溝かを、区画ごとに選ぶ。
module vent_holes() {
    // x0 の壁（左）と x1 の壁（右）。through なら壁を貫く
    module side(blocks, right, through) {
        d = through ? WALL + 2 : VENT_GROOVE_D + 1;
        x = right ? (through ? BODY_IN.x - 1 : BODY_IN.x + WALL - VENT_GROOVE_D) : -WALL - 1;
        for (s = side_slots(blocks)) translate([x, s[0], s[2]]) cube([d, s[1] - s[0], s[3] - s[2]]);
    }
    side(up_blocks(true), true, true);      // 右の上の後ろ：貫通（吐く）
    side(up_blocks(false), true, false);    // 右の上の前：溝（内側に電源の基板）
    side(up_blocks(false), false, true);    // 左の上の前：貫通（吐く）
    side(up_blocks(true), false, false);    // 左の上の後ろ：溝
    side(VENT_SIDE_LOW, false, true);   // 左の下：貫通（吸う）
    side(VENT_SIDE_LOW, true, false);   // 右の下：溝
    for (s = floor_slots(false))        // 床の左：貫通（吸う）
        translate([s[0], VENT_FLOOR_Y[0], -FLOOR - 1]) cube([VENT_W, VENT_FLOOR_Y[1] - VENT_FLOOR_Y[0], FLOOR + 2]);
    for (s = floor_slots(true))         // 床の右：溝
        translate([s[0], VENT_FLOOR_Y[0], -FLOOR - 1]) cube([VENT_W, VENT_FLOOR_Y[1] - VENT_FLOOR_Y[0], VENT_GROOVE_D + 1]);
    for (x = VENT_FLOOR_MID_X)          // 床の真ん中：貫通（吸う）
        translate([x - VENT_W / 2, VENT_FLOOR_MID_Y[0], -FLOOR - 1]) cube([VENT_W, VENT_FLOOR_MID_Y[1] - VENT_FLOOR_MID_Y[0], FLOOR + 2]);
}
assert(VENT_GROOVE_D < WALL && VENT_GROOVE_D < FLOOR, "溝が壁か床を貫く");

// ENV-01 の本体の上から見た範囲 [[x0, x1], [y0, y1]]。e は、a 行の穴から板の左の辺まで、1 列の穴から
// 板の後ろの辺までの距離（どちらも 0〜ENV_POS_TOL）。本体はピンの列から左へ ENV_BOARD.y だけ板の外へ出る。
function env_box(e) = let(
        yc = B3_POS.y + B3_PLAN.y - e - ((ENV_COLS[0] + ENV_COLS[1]) / 2 - 1) * BB_PITCH)
    [[B3_POS.x + e - ENV_BOARD.y, B3_POS.x + e], [yc - ENV_BOARD.x / 2, yc + ENV_BOARD.x / 2]];

module check_vents() {
    lid_z = BODY_IN.z - LID_LIP - FIT;
    fill = EDGE_R_SIDE - WALL;                 // 横の下の縁の丸めの内側の肉の高さと幅
    flat = CORNER_R - WALL;                    // 前の角の丸めが終わる所（内側）
    // 横の区画
    for (s = side_slots(concat(VENT_SIDE_UP, VENT_SIDE_LOW))) {
        assert(s[0] >= flat + VENT_EDGE, str("横の穴が前の角の丸めに掛かる：y ", s[0]));
        assert(s[1] + VENT_EDGE <= REAR_LIP_Y0, str("横の穴が後ろの壁の差し込みの縁に掛かる：y ", s[1]));
        // 後ろの壁の舌（z が REAR_LIP_TAB_Z0〜REAR_LIP_TAB_H）から z で VENT_EDGE 以内に掛かる区画は、舌の前の面より VENT_EDGE 前に置く
        assert(apart([s[2] - VENT_EDGE, s[3] + VENT_EDGE], [REAR_LIP_TAB_Z0, REAR_LIP_TAB_H]) || s[1] + VENT_EDGE <= REAR_LIP_TAB_Y0, str("横の穴が後ろの壁の舌に掛かる：y ", s[1], "、z ", s[2], "〜", s[3]));
        assert(s[2] >= fill + VENT_EDGE, str("横の穴が下の縁の丸めの肉に掛かる：z ", s[2]));
        assert(s[3] + VENT_EDGE <= lid_z, str("横の穴が、ふたの差し込む縁に掛かる：z ", s[3]));
    }
    // 区画どうしは重ならない（同じ壁の上の段と下の段）
    for (a = VENT_SIDE_UP, b = VENT_SIDE_LOW)
        assert(apart([a[0], a[0] + VENT_LEN], [b[0], b[0] + VENT_LEN])
               || b[1] + (b[2] - 1) * VENT_PITCH + VENT_W + VENT_EDGE <= a[1], "横の上の段と下の段が重なる");
    // 右の上の段の貫通の区画の内側に、電源の基板が来ない
    for (s = side_slots(up_blocks(true)))
        assert(apart([s[0], s[1]], [PROTO02_POS[0], PROTO02_POS[0] + PROTO02_SIZE.x])
               || s[2] >= PROTO02_POS[1] + PROTO02_SIZE.y + VENT_EDGE, "右の上の穴を電源の基板がふさぐ");
    // 左の下の段（貫通）は ENV-01 の横にあり、USB のプラグと線の受けがその前に来ない
    for (b = VENT_SIDE_LOW, e = [0, ENV_POS_TOL]) {
        yc = (env_box(e)[1][0] + env_box(e)[1][1]) / 2;
        assert(yc > b[0] && yc < b[0] + VENT_LEN, str("左の下の穴が ENV-01 の横に無い（e ", e, "）"));
    }
    assert(USB_SPACE[0][0] >= 2 * VENT_EDGE + USB_CABLE_W, "USB のプラグが左の壁に寄りすぎ、左の下の穴をふさぐ");
    // 床の区画
    all_floor = concat([for (m = [false, true], s = floor_slots(m)) [s, VENT_FLOOR_Y]],
                       [for (x = VENT_FLOOR_MID_X) [[x - VENT_W / 2, x + VENT_W / 2], VENT_FLOOR_MID_Y]]);
    for (r = all_floor) {
        assert(r[0][0] >= fill + VENT_EDGE && r[0][1] <= BODY_IN.x - fill - VENT_EDGE, str("床の穴が横の下の縁の丸めの肉に掛かる：x ", r[0][0]));
        // 脚の上に来ない（脚と脚の間から空気が入る）。脚は上から見た円の組ごとに、太い方の半径で見る
        for (l = LEGS, i = [0 : len(l[0]) - 1], j = [i : len(l[0]) - 1])
            assert(rect_seg_gap(r, [l[0][i].x, l[0][i].y], [l[0][j].x, l[0][j].y])
                   >= max(l[0][i][2], l[0][j][2]) + VENT_EDGE, str("床の穴が脚に掛かる：x ", r[0][0], "、脚 ", l));
    }
    if (len(VENT_FLOOR_X) > 1)
        for (i = [1 : len(VENT_FLOOR_X) - 1]) assert(VENT_FLOOR_X[i] - VENT_FLOOR_X[i - 1] >= VENT_W + VENT_EDGE, "床の穴どうしが近すぎる");
    // USB の線の受けの柱の下に来ない
    fork_x = let(cx = (USB_SPACE[0][0] + USB_SPACE[0][1]) / 2) [cx - USB_CABLE_W / 2 - USB_FORK_T - VENT_EDGE, cx + USB_CABLE_W / 2 + USB_FORK_T + VENT_EDGE];
    fork_y = [USB_FORK_Y - USB_FORK_T / 2 - VENT_EDGE, USB_FORK_Y + USB_FORK_T / 2 + VENT_EDGE];
    for (r = all_floor) assert(apart(r[0], fork_x) || apart(r[1], fork_y), "床の穴が USB の線の受けの下に入る");
    // 床の貫通の穴は、どの板の下にも入らない（板でふさがる）。位置決めの縁を含めた範囲で見る
    g = BOARD_GAP + GUIDE_T;
    thru = concat([for (s = floor_slots(false)) [s, VENT_FLOOR_Y]],
                  [for (x = VENT_FLOOR_MID_X) [[x - VENT_W / 2, x + VENT_W / 2], VENT_FLOOR_MID_Y]]);
    for (b = [[B1_POS, B1_PLAN], [B2_POS, B2_PLAN], [B3_POS, B3_PLAN]], r = thru)
        assert(apart(r[0], [b[0].x - g, b[0].x + b[1].x + g]) || apart(r[1], [b[0].y - g, b[0].y + b[1].y + g]),
               str("床の穴が板の下に入る：x ", r[0][0]));
    // ENV-01 のすぐ前：どの位置の幅でも、左の区画のスリットが ENV-01 の本体の x の範囲に1本以上まるごと入り、
    // 区画の後ろの端が本体の前の縁の手前 VENT_FLOOR_ENV_GAP 以内にある（真下は脚と板で埋まる。判断：TL）
    for (e = [0, ENV_POS_TOL]) {
        eb = env_box(e);
        hit = [for (s = floor_slots(false)) if (s[0] >= eb[0][0] && s[1] <= eb[0][1]) s];
        assert(len(hit) > 0, str("ENV-01 の前に床の穴が無い（e ", e, "）"));
        assert(VENT_FLOOR_Y[1] <= eb[1][0] && eb[1][0] - VENT_FLOOR_Y[1] <= VENT_FLOOR_ENV_GAP,
               str("床の左の区画が ENV-01 の本体の前の縁から離れている（e ", e, "）"));
    }
    // 吸う穴の面積は、脚を変える前（844）を下回らない（判断：TL、2026-12-01）
    assert(len(VENT_FLOOR_X) * VENT_W * (VENT_FLOOR_Y[1] - VENT_FLOOR_Y[0])
           + len(VENT_FLOOR_MID_X) * VENT_W * (VENT_FLOOR_MID_Y[1] - VENT_FLOOR_MID_Y[0])
           + len(side_slots(VENT_SIDE_LOW)) * VENT_W * VENT_LEN >= 844, "吸う穴の面積が前より小さい");
    // 脚の底が、胴の内側の真ん中を前後左右から囲む。重さの中心は測っていない
    // （Pi と電源の基板は右寄り、頭は前寄り。押して傾かないかは作業リストの3で確かめる）
    c = [BODY_IN.x / 2, BODY_IN.y / 2];
    for (sx = [-1, 1], sy = [-1, 1])
        assert(len([for (l = LEGS, p = l[0]) if (sx * (p.x - c.x) > 0 && sy * (p.y - c.y) > 0) p]) > 0,
               str("胴の真ん中の", sx < 0 ? "左" : "右", sy < 0 ? "前" : "後ろ", "に脚が無い"));
    assert(LEG_H > 0, "脚の厚みが 0 で、底の隙間が無い");
    for (l = LEGS) assert((1 + LEG_SINK) * l[1] >= LEG_H + 1, str("脚の上の端が胴の底に届かない：", l));
    // 脚は胴の外形（上から見た四角）の内側に収める。横と前へはみ出させない。後ろは、後ろの壁の下まで
    for (l = LEGS, p = l[0]) {
        assert(p.x - p[2] >= -WALL - 1e-6 && p.x + p[2] <= BODY_IN.x + WALL + 1e-6, str("脚が胴の横からはみ出る：", l));
        assert(p.y - p[2] >= -WALL - 1e-6 && p.y + p[2] <= BODY_IN.y + WALL + 1e-6, str("脚が胴の前か後ろからはみ出る：", l));
    }
    mid_area = len(VENT_FLOOR_MID_X) * VENT_W * (VENT_FLOOR_MID_Y[1] - VENT_FLOOR_MID_Y[0]);
    echo(str("モデルの値（現物で確かめていない）：吸う穴の面積 ",
             len(VENT_FLOOR_X) * VENT_W * (VENT_FLOOR_Y[1] - VENT_FLOOR_Y[0]) + mid_area + len(side_slots(VENT_SIDE_LOW)) * VENT_W * VENT_LEN,
             "（床の左 ", len(VENT_FLOOR_X) * VENT_W * (VENT_FLOOR_Y[1] - VENT_FLOOR_Y[0]), "、床の真ん中 ", mid_area, "、左の下 ", len(side_slots(VENT_SIDE_LOW)) * VENT_W * VENT_LEN, "）、吐く穴の面積 ",
             len(side_slots(VENT_SIDE_UP)) * VENT_W * VENT_LEN, "（右 ", len(side_slots(up_blocks(true))) * VENT_W * VENT_LEN,
             "、左 ", len(side_slots(up_blocks(false))) * VENT_W * VENT_LEN, "）、底の隙間 ", LEG_H,
             "、ENV-01 の本体 ", env_box(0), "〜", env_box(ENV_POS_TOL)));
}
check_vents();

// 2つの点を結ぶ線分と、点の距離
function pt_seg(p, a, b) = let(ab = b - a, t = max(0, min(1, ((p - a) * ab) / max(ab * ab, 1e-9)))) norm(p - (a + t * ab));
// 四角 [[x0, x1], [y0, y1]] と線分 ab の距離（四角の縁を 0.5 ごとに見る。脚の中心の線分は穴の外にあるので、縁の上の最小で足りる）
function rect_seg_gap(r, a, b) = min(concat(
    [for (x = [r[0][0] : 0.5 : r[0][1]], y = [r[1][0], r[1][1]]) pt_seg([x, y], a, b)],
    [for (y = [r[1][0] : 0.5 : r[1][1]], x = [r[0][0], r[0][1]]) pt_seg([x, y], a, b)]));

// 香箱座りの脚。上から見た円の列を隣どうしで包んでつないだ形を、楕円の断面で丸め、底を机の面で平らに切る。
// 底は z＝−FLOOR − LEG_H（机）。胴の中へ出た所は、殻のくり抜きで消える。後ろの壁の下へ出た所は、後ろの壁が
// 抜けるよう、胴の底より FIT 下で切る。
module legs() {
    z0 = -FLOOR - LEG_H;
    difference() {
        for (l = LEGS)
            intersection() {
                for (i = [0 : len(l[0]) - 2]) hull() for (p = [l[0][i], l[0][i + 1]])
                    translate([p.x, p.y, z0 + LEG_SINK * l[1]]) scale([p[2], p[2], l[1]]) sphere(r = 1, $fn = 32);
                translate([-100, -100, z0]) cube([400, 400, 200]);
            }
        translate([-WALL - 20, BODY_IN.y, -FLOOR - FIT]) cube([BODY_OUT.x + 40, WALL + 20, max([for (l = LEGS) l[1]]) + 1]);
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

// 横から見た形。前の面の下の縁だけを EDGE_R_FRONT で丸める（上と後ろは四角）。x の向きに長く押し出す。
module side_profile() {
    z0 = -FLOOR; z1 = BODY_IN.z + FLOOR; y0 = -WALL; y1 = BODY_IN.y + WALL;
    translate([-WALL - 1, 0, 0]) rotate([90, 0, 90]) linear_extrude(BODY_OUT.x + 2)
        hull() {
            translate([y0 + EDGE_R_FRONT, z0 + EDGE_R_FRONT]) circle(r = EDGE_R_FRONT);
            translate([y0, z1 - 0.01]) square(0.01);
            translate([y1 - 0.01, z0]) square([0.01, z1 - z0]);
        }
}

// 前から見た形。左右の面の下の縁だけを EDGE_R_SIDE で丸める（上は四角）。y の向きに長く押し出す。
module front_profile() {
    z0 = -FLOOR; z1 = BODY_IN.z + FLOOR; x0 = -WALL; x1 = BODY_IN.x + WALL;
    translate([0, BODY_IN.y + WALL + 1, 0]) rotate([90, 0, 0]) linear_extrude(BODY_OUT.y + 2)
        hull() {
            for (x = [x0 + EDGE_R_SIDE, x1 - EDGE_R_SIDE]) translate([x, z0 + EDGE_R_SIDE]) circle(r = EDGE_R_SIDE);
            translate([x0, z1 - 0.01]) square([x1 - x0, 0.01]);
        }
}

// 胴の外形（上から見た形、横から見た形、前から見た形の重なり。ふたは含まない）
module body_outline() {
    intersection() {
        translate([0, 0, -FLOOR]) linear_extrude(BODY_IN.z + FLOOR) outer_plan();
        side_profile();
        front_profile();
    }
}

// 下の縁の丸めの内側の肉。内側の直角の角に、外の丸めと同じ中心の丸み（半径 R − WALL）を残して足す。
// 左右の下の縁は後ろの端（BODY_IN.y）まで通す。後ろの壁の差し込みの縁は、この肉を避けて削る（fill_clear）。
module inner_fill() {
    rs = EDGE_R_SIDE - WALL;
    for (m = [0, 1]) translate([m * BODY_IN.x, 0, 0]) mirror([m, 0, 0])
        rotate([-90, 0, 0]) linear_extrude(BODY_IN.y) mirror([0, 1, 0]) fill_corner(rs);
    rf = EDGE_R_FRONT - WALL;
    translate([BODY_IN.x, 0, 0]) rotate([0, -90, 0]) linear_extrude(BODY_IN.x) fill_corner(rf);
}

// 角 (0, 0) から正の向きの、半径 r の丸みの外の肉（2D）
module fill_corner(r) {
    difference() {
        square([r, r]);
        translate([r, r]) circle(r = r);
    }
}

// 後ろの壁の差し込みの縁が、左右の下の縁の肉に当たらないよう、FIT だけ大きく削る形。
// 差し込む縁の奥行き（y が BODY_IN.y − REAR_LIP − 1 から BODY_IN.y）と、中の空間（x ≥ 0、z ≥ 0）だけに掛ける。
module fill_clear() {
    rs = EDGE_R_SIDE - WALL;
    for (m = [0, 1]) translate([m * BODY_IN.x, 0, 0]) mirror([m, 0, 0])
        translate([0, BODY_IN.y - REAR_LIP - 1, 0]) rotate([-90, 0, 0]) linear_extrude(REAR_LIP + 1) mirror([0, 1, 0])
            difference() {
                square([rs + FIT, rs + FIT]);
                translate([rs, rs]) circle(r = rs - FIT);
            }
}

// 後ろの壁の厚みの板の範囲
module rear_slab() {
    translate([-WALL - 1, BODY_IN.y, -FLOOR - 1])
        cube([BODY_OUT.x + 2, WALL + 1, BODY_IN.z + FLOOR + 2]);
}

// 後ろの壁の差し込む縁の範囲（左右の脚と床の帯。U の形で、後ろは開く）。
// どれも y＝BODY_IN.y まで伸ばし、後ろの壁の板（y＝BODY_IN.y から）に接する。
// 胴の内側の後ろの角は直角なので、脚は左右の壁に沿ってまっすぐ置ける。
// 脚の上の部分（z が REAR_LIP_TAB_Z0 から REAR_LIP_TAB_H）は、REAR_LIP_TAB の深さの舌にする。
// 位置と高さは params.scad の REAR_LIP_*。
module rear_lip(with_out = true) {
    for (x = REAR_LIP_LEG_X) {
        translate([x, REAR_LIP_Y0, 0]) cube([REAR_LIP_T, BODY_IN.y - REAR_LIP_Y0, REAR_LIP_H]);
        translate([x, REAR_LIP_TAB_Y0, REAR_LIP_TAB_Z0]) cube([REAR_LIP_T, BODY_IN.y - REAR_LIP_TAB_Y0, REAR_LIP_TAB_H - REAR_LIP_TAB_Z0]);
    }
    translate([LIP_FIT, REAR_LIP_Y0, 0]) cube([BODY_IN.x - 2 * LIP_FIT, BODY_IN.y - REAR_LIP_Y0, REAR_LIP_T]);
    // 脚の外へ出す部分（params.scad の REAR_LIP_OUT）。舌の y の範囲（脚より前）には付けない
    if (with_out) for (m = [0, 1]) translate([m * BODY_IN.x, 0, 0]) mirror([m, 0, 0]) rear_lip_out();
}

// 左の脚の外の面（x＝LIP_FIT）から、x＝−REAR_LIP_OUT まで外へ出す部分。y は REAR_LIP_Y0 から BODY_IN.y、
// z は REAR_LIP_OUT_Z0 から REAR_LIP_H。前の端（y）と下の端（z）は、45° の面で脚の外の面へつなぐ。
module rear_lip_out() {
    d = REAR_LIP_OUT + LIP_FIT;
    intersection() {
        translate([0, BODY_IN.y, 0]) rotate([90, 0, 0]) linear_extrude(BODY_IN.y - REAR_LIP_Y0)
            polygon([[LIP_FIT, REAR_LIP_OUT_Z0], [LIP_FIT, REAR_LIP_H], [-REAR_LIP_OUT, REAR_LIP_H], [-REAR_LIP_OUT, REAR_LIP_OUT_Z0 + d]]);
        linear_extrude(REAR_LIP_H + 1)
            polygon([[LIP_FIT, REAR_LIP_Y0], [LIP_FIT, BODY_IN.y], [-REAR_LIP_OUT, BODY_IN.y], [-REAR_LIP_OUT, REAR_LIP_Y0 + d]]);
    }
}
// 後ろの壁の脚（出を含む）と、ふたの左右の内と外の出っ張り（壁の上の端を挟む。z が BODY_IN.z − max(LID_LIP, LID_SKIRT_D) から）の離れ。
// 脚は出っ張りの下の端より FIT 下で止まる。下の2つ目の assert は、脚の出の面（x＝−REAR_LIP_OUT）と、ふたの外の出っ張りの内の面
// （x＝−WALL − lid_skirt_gap）を比べる。脚に押されて広がった壁の外の面と、隙 0 の外の出っ張りの当たりは、この assert では見ていない。
// LID_GROOVE_PICK が無い（TBD）ときは、ふたは外の出っ張りを描かない（lid）ので、比べない
assert(BODY_IN.z - max(LID_LIP, LID_SKIRT_D) - REAR_LIP_H >= FIT - 1e-6, "後ろの壁の脚が、ふたの内と外の出っ張りの下の端に近い");
assert(is_undef(LID_GROOVE_PICK) || -REAR_LIP_OUT > -WALL - lid_skirt_gap(LID_GROOVE_PICK), "後ろの壁の脚の出が、ふたの外の出っ張りの内の面より外へ出る");

// 板と、開口へ差し込む縁。電源の線（M-12001）を入れる切り欠き（cable_notch）を下の辺に開ける。
// 組んだ現物では、#405 まで後ろの壁を外したまま使い、ESP32 の USB の線を後ろの開口から外へ出す。#405 の後は後ろの壁を戻し、
// USB の線は胴の中にしまう（README の「組んだ現物との違い」と「安全」）。
module rear_panel(with_out = true) {
    difference() {
        union() {
            // 板は、胴の角の丸めに合わせる
            intersection() {
                body_outline();
                rear_slab();
            }
            rear_lip(with_out);
        }
        fill_clear();
        cable_notch();
    }
}

// 電源の線を入れる切り欠き。後ろの壁の下の辺の、NOTCH_X の位置（尻尾の位置）。上の角を NOTCH_R で丸める。
module cable_notch() {
    p = need(POWER_CABLE_D, "POWER_CABLE_D");
    if (!is_undef(p)) {
        w = p + 2 * BOARD_GAP;
        h = FLOOR + p + BOARD_GAP;
        translate([NOTCH_X - w / 2, BODY_IN.y - REAR_LIP - 1, -FLOOR - 1]) rotate([90, 0, 0]) mirror([0, 0, 1])
            linear_extrude(REAR_LIP + WALL + 2)
                union() {
                    hull() {
                        square([w, 0.01]);
                        for (x = [NOTCH_R, w - NOTCH_R]) translate([x, h + 1 - NOTCH_R]) circle(r = NOTCH_R);
                    }
                    // 下の口：板の下の辺で NOTCH_R だけ広げて面取りし、線を切り欠きへ導く（板の下の辺に乗って挟まれないように）
                    hull() {
                        translate([-NOTCH_R, 0]) square([w + 2 * NOTCH_R, 1]);
                        translate([0, 1 + NOTCH_R]) square([w, 0.01]);
                    }
                }
    }
}

// 後ろの壁の脚の出を選ぶ試し（帯）。後ろの壁を、z が REAR_TEST_Z の所で横に切り出した帯で、左右の脚と間の板を含み、
// 左右の壁を両方またぐ。帯 k の脚の外の面は、殻の内の面から REAR_TEST_P[k − 1] だけ外へ出す。出の前の端（y）と下の端（z）は直角で、
// 斜面も入りの面取りも付けない。番号は、板の上の縁（z の大きい側）の左右の真ん中に切る切り欠きの数（上のふたの帯と同じ大きさ）。
// 後ろの壁と同じく、板の外の面をベッドに着けて刷る向きで出す（脚が上）。帯は y の向きに REAR_TEST_PITCH で並べる。
module rear_test() {
    for (k = [1 : len(REAR_TEST_P)]) translate([0, (k - 1) * REAR_TEST_PITCH, 0]) rear_test_band(k);
}
module rear_test_band(k) {
    p = REAR_TEST_P[k - 1];
    m = LID_TEST_MARK;
    z0 = REAR_TEST_Z[0]; z1 = REAR_TEST_Z[1];
    // 胴の座標から、(x, y, z) → (x, z − z0, BODY_IN.y + WALL − y) へ回す（板の外の面が z＝0、帯の下の端が y＝0）
    multmatrix([[1, 0, 0, 0], [0, 0, 1, -z0], [0, -1, 0, BODY_IN.y + WALL], [0, 0, 0, 1]]) difference() {
        union() {
            intersection() {
                rear_panel(false);
                translate([-WALL - 1, BODY_IN.y - REAR_LIP_TAB - 1, z0]) cube([BODY_OUT.x + 2, REAR_LIP_TAB + WALL + 2, z1 - z0]);
            }
            for (s = [0, 1]) translate([s * BODY_IN.x, 0, 0]) mirror([s, 0, 0])
                translate([-p, REAR_LIP_Y0, z0]) cube([p + LIP_FIT + 0.01, BODY_IN.y - REAR_LIP_Y0, z1 - z0]);
        }
        for (j = [0 : k - 1]) translate([BODY_IN.x / 2 + (j - (k - 1) / 2) * m[2] - m[1] / 2, BODY_IN.y - 1, z1 - m[0]])
            cube([m[1], WALL + 2, m[0] + 1]);
    }
}
// 帯の高さは、後ろの開口を通る物と重ならない。帯の板は開口の幅いっぱいにあるので、高さで避ける。
// 下：ESP32 の USB の線（B1 の上面から、ESP32 の高さと線の幅まで。後ろの開口から外へ出る）。
// 上：右の壁の J5 の爪と線の道、左の壁の USB の爪、Pi のピンの線の上を渡って後ろへ出る給電の線、ふたの内と外の出っ張り
assert(REAR_TEST_Z[0] > B1_SIZE.z + ESP32_H_ON_B1 + USB_CABLE_W, "帯が、後ろの開口から出る USB の線の高さに掛かる");
assert(REAR_TEST_Z[1] < J5_ROUTE_Z[0] - USB_CLAW_T, "帯の右の脚が、J5 の爪と線の道の高さに掛かる");
assert(REAR_TEST_Z[1] < USB_ROUTE_Z[0] - USB_CLAW_T, "帯の左の脚が、左の壁の USB の爪の高さに掛かる");
assert(REAR_TEST_Z[1] < PI_STANDOFF_H + PI_H_HEADER + PI_WIRE_SPACE, "帯が、Pi のピンの線の上を渡る給電の線の高さに掛かる");
assert(REAR_TEST_Z[1] < BODY_IN.z - max(LID_LIP, LID_SKIRT_D), "帯が、ふたの出っ張りの高さに掛かる");
assert(REAR_TEST_Z[0] >= EDGE_R_SIDE - WALL + FIT, "帯の脚の出が、下の縁の丸めの肉に掛かる");
assert(BODY_IN.x + 2 * max(REAR_TEST_P) <= BED.x && (len(REAR_TEST_P) - 1) * REAR_TEST_PITCH + REAR_TEST_Z[1] - REAR_TEST_Z[0] <= BED.y,
       "帯3本が、印刷できる大きさに収まらない");
assert(REAR_TEST_PITCH > REAR_TEST_Z[1] - REAR_TEST_Z[0], "帯が重なる");
assert((len(REAR_TEST_P) - 1) * LID_TEST_MARK[2] + LID_TEST_MARK[1] < BODY_IN.x - 2 * (REAR_LIP_LEG_X[0] + REAR_LIP_T) - 10, "番号の切り欠きが、脚に近い");

// --- ふた -------------------------------------------------------------------

// ふたは殻の上の縁に載せ、内側へ縁を差し込む（全周）。左右は、壁の外にも出っ張りを下ろし、壁の上の端を内と外から挟む
// （params.scad の「ふたの留め具」）。servo の本体を通す切り抜きと、耳を留めるねじの下穴、servo の切り抜きから
// 右の縁までの線の切り込み（cable_slit）を開ける。n は試し片の番号（1〜5）。n が無い（TBD）ときは、外の出っ張りと
// 外へ出る板を描かない（ALLOW_TBD で形を見るときと、組んだ形の確かめ。印刷用の出力は PART="lid" の need() で止まる）。
module lid(n) {
    if (is_undef(n)) echo("TBD のため描かない: LID_GROOVE_PICK（ふたの外の出っ張り）");
    else assert(n == floor(n) && n >= 1 && n <= len(LID_GROOVE_EXTRA), str("LID_GROOVE_PICK は試し片の番号（1〜", len(LID_GROOVE_EXTRA), "）: ", n));
    o = is_undef(n) ? 0 : lid_overhang(n);
    difference() {
        union() {
            translate([0, 0, BODY_IN.z]) linear_extrude(FLOOR) {
                outer_plan();
                // 外へ出る所と、その後ろの端で胴の後ろの角の丸め（CORNER_R_REAR）が残す凹みを埋める四角
                if (!is_undef(n)) for (m = [0, 1]) mirror_x2d(m) { lid_wing(n); translate([-WALL, BODY_IN.y]) square([WALL, WALL]); }
            }
            // 差し込む縁（内の出っ張り）。番号があれば、左右の縁は壁の内の面から lid_skirt_gap(n) に置く（前と後ろは FIT）
            translate([0, 0, BODY_IN.z - LID_LIP]) linear_extrude(LID_LIP)
                if (is_undef(n)) lip_plan(); else lid_lip_plan(lid_skirt_gap(n));
            if (!is_undef(n)) { lid_skirt(n); mirror_x() lid_skirt(n); }
        }
        servo_cutout();
        cable_slit(o);
    }
}

// 差し込む縁の平面の形。左右は壁の内の面から sx、前と後ろは FIT だけ内に置いた、厚み WALL の輪
module lid_lip_plan(sx) {
    module plan(ix, iy) translate([ix, iy])
        rounded_plan([BODY_IN.x - 2 * ix, BODY_IN.y - 2 * iy], max(CORNER_R - WALL - max(ix, iy), 0.5), max(CORNER_R_REAR - WALL - max(ix, iy), 0));
    difference() {
        plan(sx, FIT);
        plan(sx + WALL, FIT + WALL);
    }
}

// 左右を鏡にする（ふたの右は左の鏡）
module mirror_x() { translate([BODY_IN.x, 0, 0]) mirror([1, 0, 0]) children(); }
// m が 1 のときだけ左右を鏡にする（2D の形にも使う）
module mirror_x2d(m) { if (m == 1) mirror_x() children(); else children(); }

// ふたの板の、左の壁の外の面より外へ出る所（上から見た形）。前の角の丸め（CORNER_R）が終わる所から後ろの端まで。
// 前の外の角は、外へ出る量と同じ半径で丸める。丸みの始まり（x ＝ −WALL、y ＝ CORNER_R − WALL）では、胴の前の角の丸みと
// 入り隅になる（承認の絵の形）。内の縁は x ＝ −WALL でまっすぐにする
module lid_wing(n) {
    o = lid_overhang(n);
    y0 = CORNER_R - WALL;
    y1 = BODY_IN.y + WALL;
    intersection() {
        hull() {
            translate([-WALL, y0 + o]) circle(r = o);
            translate([-WALL - o, y0 + o]) square([2 * o, y1 - y0 - o]);
        }
        translate([-WALL - o - 1, y0 - 1]) square([o + 1, y1 - y0 + 2]);
    }
}

// 左の外の出っ張り。ふたの板の外へ出る所のうち、壁の外の面から隙（lid_skirt_gap）より外。下の端の内の角を面取りする
module lid_skirt(n) {
    g = lid_skirt_gap(n);
    difference() {
        translate([0, 0, BODY_IN.z - LID_SKIRT_D]) linear_extrude(LID_SKIRT_D)
            intersection() {
                // 外の隙が負（壁へ食い込む番号）のときは、出っ張りの内の面が x ＝ −WALL より内に来るので、その分を足す
                union() {
                    lid_wing(n);
                    translate([-WALL - 0.01, CORNER_R - WALL]) square([max(-g, 0) + 0.02, BODY_IN.y + WALL - (CORNER_R - WALL)]);
                }
                translate([-WALL - lid_overhang(n) - 1, -WALL - 1]) square([LID_SKIRT_T + 1, BODY_OUT.y + 2]);
            }
        lid_skirt_chamfer(-WALL - g);
    }
}

// x0 の面（外の出っ張りの内の面）の下の端の角を、LID_SKIRT_CHAMFER だけ面取りする形
module lid_skirt_chamfer(x0) {
    c = LID_SKIRT_CHAMFER;
    translate([x0, -WALL - 1, BODY_IN.z - LID_SKIRT_D]) rotate([-90, 0, 0]) linear_extrude(BODY_OUT.y + 2)
        polygon([[0.01, 0.01], [-c, 0.01], [0.01, -c]]);
}

// 溝の幅を選ぶ試し片（帯）5つ。番号 n のふた（lid(n)）を、y が LID_TEST_Y0 から LID_TEST_L の所で前後に切り出した帯で、
// 左右の壁の上の端を両方またぐ。溝の位置と幅は、ふたと同じ（左右とも壁の名目の位置の真ん中）。
// 番号は、帯の前の縁の左右の真ん中に切る切り欠きの数（挟む面と出っ張りから離れた所）。
// ふたと同じく、板をベッドに着けて刷る向きで出す（出っ張りが上）。帯は y の向きに LID_TEST_PITCH で並べる。
module lid_test() {
    for (n = [1 : len(LID_GROOVE_EXTRA)]) translate([0, (n - 1) * LID_TEST_PITCH, 0]) lid_test_band(n);
}
module lid_test_band(n) {
    m = LID_TEST_MARK;
    o = lid_overhang(n);
    // 胴の座標で切り出し、x の軸の周りに 180° 回して上下を返す（板の上の面が z＝0、帯は y 0〜LID_TEST_L。番号の切り欠きは y＝LID_TEST_L の側）
    translate([0, LID_TEST_Y0 + LID_TEST_L, BODY_IN.z + FLOOR]) rotate([180, 0, 0]) difference() {
        intersection() {
            lid(n);
            translate([-WALL - o - 1, LID_TEST_Y0, BODY_IN.z - max(LID_LIP, LID_SKIRT_D) - 2]) cube([BODY_OUT.x + 2 * o + 2, LID_TEST_L, max(LID_LIP, LID_SKIRT_D) + FLOOR + 3]);
        }
        for (k = [0 : n - 1]) translate([BODY_IN.x / 2 + (k - (n - 1) / 2) * m[2] - m[1] / 2, LID_TEST_Y0 - 1, BODY_IN.z - 1])
            cube([m[1], m[0] + 1, FLOOR + 2]);
    }
}
// ふたの前寄りの穴（servo の切り抜きと耳の下穴、線の切り込みと留め穴）の後ろの端の y。値が TBD なら数えない
function lid_holes_back_y() = let(
        off = need(SG90_SHAFT_OFFSET, "SG90_SHAFT_OFFSET"), pitch = need(SG90_EAR_HOLE_PITCH, "SG90_EAR_HOLE_PITCH"),
        w = need(CABLE_SLIT_W, "CABLE_SLIT_W"))
    max(concat([0],
        is_undef(off) ? [] : [SERVO_AXIS.y - off + SG90_B / 2 + BOARD_GAP],
        is_undef(off) || is_undef(pitch) ? [] : [SERVO_AXIS.y - off + pitch / 2 + SG90_EAR_PILOT_D / 2],
        is_undef(w) ? [] : concat([SERVO_AXIS.y + LID_SLIT_Y + w / 2], [for (p = lid_tie_holes(w)) SERVO_AXIS.y + p.y + LCD_TIE_HOLE_D / 2])));
assert(LID_TEST_Y0 >= lid_holes_back_y() + 5 && LID_TEST_Y0 + LID_TEST_L <= BODY_IN.y - FIT - WALL - 5, "帯を切り出す所が、ふたの板だけの所に無い");
assert((len(LID_GROOVE_EXTRA) - 1) * LID_TEST_MARK[2] + LID_TEST_MARK[1] < BODY_IN.x - 2 * (FIT + WALL) - 10, "番号の切り欠きが、内の出っ張りに近い");
assert(LID_TEST_MARK[2] > LID_TEST_MARK[1] && LID_TEST_MARK[0] < LID_TEST_L / 2, "番号の切り欠きの大きさと間隔");
assert(BODY_OUT.x + 2 * max([for (n = [1 : len(LID_GROOVE_EXTRA)]) lid_overhang(n)]) <= BED.x && (len(LID_GROOVE_EXTRA) - 1) * LID_TEST_PITCH + LID_TEST_L <= BED.y,
       "帯5本が、印刷できる大きさに収まらない");

// servo の軸は SERVO_AXIS（左右の真ん中、前寄り。params.scad）。本体の長さは y の向きに置く（選択）。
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

// 線の切り込み：servo の切り抜きの右の縁（軸から LID_SLIT_X0）から、ふたの右の縁まで、軸から LID_SLIT_Y の所に横に入れる
// （判断：TL、2026-12-01。線の余りは assembly.scad の lcd_slack_checks）。
// 正本は縁からとだけ書く。右の縁にしたのは選択で、頭の底の溝（軸の右）からいちばん近い縁であり、
// 首がまっすぐのとき、切り込みの大部分が頭の下に隠れるため。束はそこから胴の中へ下り、頭の下の B2 へ行く。
// 束は、切り込みの前の床に左右に並べた穴2つの間の橋へねじりっこで留め、切り込みの前の縁へ寄せる（LCD_TIE_SLIT_SIDE。
// 留め具は params.scad の LCD_TIE_* のコメント）。
// 留め位置は軸から右へ LCD_TIE_SLIT_X。束の前後の位置は束の太さで決まる（切り込みの中で前後に動かない）。
// servo の線がこの切り込みを通るかは、線が servo の本体から出る高さで決まる。高さと線の長さは記録が無いので、測って決める
// （本体のうち胴の中にあるのは、底から SG90_F − FLOOR ＝ 約 14.6 まで。servo の下ではふたの下の面は BODY_IN.z で、
// 差し込みの縁 LID_LIP は周りにしかない）。
// 切り込みは、右の外の出っ張り（壁の外の面から o まで）も切って、ふたの右の端まで抜く。
module cable_slit(o) {
    w = need(CABLE_SLIT_W, "CABLE_SLIT_W");
    if (!is_undef(w)) {
        translate([SERVO_AXIS.x + LID_SLIT_X0 - 0.01, SERVO_AXIS.y + LID_SLIT_Y - w / 2, BODY_IN.z - max(LID_LIP, LID_SKIRT_D) - 1])
            cube([BODY_IN.x - SERVO_AXIS.x - LID_SLIT_X0 + WALL + o + 1, w, max(LID_LIP, LID_SKIRT_D) + FLOOR + 2]);
        for (p = lid_tie_holes(w))
            translate([SERVO_AXIS.x + p.x, SERVO_AXIS.y + p.y, BODY_IN.z - 1]) cylinder(d = LCD_TIE_HOLE_D, h = FLOOR + 2);
    }
}
// ふたの留め穴の中心（軸から）。切り込みの寄せる縁から LCD_TIE_HOLE_GAP 離し、留め位置の左と右に橋の幅だけ離して並べる
function lid_tie_holes(w) = [for (s = [-1, 1])
    [LCD_TIE_SLIT_X + s * (LCD_TIE_HOLE_GAP + LCD_TIE_HOLE_D) / 2,
     LID_SLIT_Y + LCD_TIE_SLIT_SIDE * (w / 2 + LCD_TIE_HOLE_GAP + LCD_TIE_HOLE_D / 2)]];
// 切り込みが、servo の耳のねじの下穴に掛からない（耳は切り込みの左の servo の上にある）。
// 切り込みは servo の切り抜きにつながるので、切り抜きの縁に残る肉が、耳を留めるねじの下穴を割らないことを見る。
module check_cable_slit() {
    w = need(CABLE_SLIT_W, "CABLE_SLIT_W");
    pitch = need(SG90_EAR_HOLE_PITCH, "SG90_EAR_HOLE_PITCH");
    off = need(SG90_SHAFT_OFFSET, "SG90_SHAFT_OFFSET");
    if (!is_undef(w) && !is_undef(pitch) && !is_undef(off)) {
        cy = -off; // 本体の長さの中心（軸から）
        for (s = [-1, 1])
            assert(apart([LID_SLIT_Y - w / 2, LID_SLIT_Y + w / 2], [cy + s * pitch / 2 - SG90_EAR_PILOT_D, cy + s * pitch / 2 + SG90_EAR_PILOT_D]),
                   "ふたの線の切り込みが、servo の耳のねじの下穴の前後の幅に掛かる");
        // ふたの前の縁の差し込み（LID_LIP）と LED の筒より後ろ
        assert(SERVO_AXIS.y + LID_SLIT_Y - w / 2 > LED_SLEEVE_L + WALL, "ふたの線の切り込みが前の壁の近くに来る");
        // 留め穴：誤差の幅の留め位置が切り込みの中にあり、穴が servo の切り抜き・耳の下穴・前の差し込みの縁から離れる
        dmax = max(LCD_BUNDLE_DS);
        assert(abs(LCD_TIE_SLIT_SIDE) == 1, "LCD_TIE_SLIT_SIDE は −1（前）か 1（後ろ）");
        assert(min(LCD_BUNDLE_DS) > 0 && dmax <= w, "数える束の太さが、切り込みの幅に入らない");
        assert(LCD_TIE_SLIT_X - LCD_TIE_TOL - dmax / 2 >= LID_SLIT_X0, "ふたの留め位置が切り込みの左の端より左に来る");
        assert(SERVO_AXIS.x + LCD_TIE_SLIT_X + LCD_TIE_TOL + dmax / 2 <= BODY_IN.x, "ふたの留め位置が切り込みの右の端より右に来る");
        for (p = lid_tie_holes(w)) {
            assert(p.x - LCD_TIE_HOLE_D / 2 - VENT_EDGE >= SG90_D / 2 + FIT, "ふたの留め穴が servo の切り抜きに近い");
            assert(SERVO_AXIS.y + p.y - LCD_TIE_HOLE_D / 2 >= FIT + WALL + VENT_EDGE, "ふたの留め穴が前の差し込みの縁に掛かる");
            for (s = [-1, 1])
                assert(norm([p.x, p.y - (cy + s * pitch / 2)]) >= LCD_TIE_HOLE_D / 2 + SG90_EAR_PILOT_D / 2 + VENT_EDGE,
                       "ふたの留め穴が servo の耳のねじの下穴に近い");
        }
    }
}
check_cable_slit();

// --- 確かめ -----------------------------------------------------------------

// servo の本体の底が、B1 の上の ESP32 と、その上の線、板どうしの線の束（WIRE_TOP）、USB の線の通り道に当たらないか。
module check_servo_clearance() {
    h = need(ESP32_H_ON_B1, "ESP32_H_ON_B1");
    ws = need(ESP32_WIRE_SPACE, "ESP32_WIRE_SPACE");
    if (!is_undef(h) && !is_undef(ws)) {
        servo_bottom = BODY_IN.z + FLOOR - SG90_F;
        top = max(B1_SIZE.z + h + ws, WIRE_TOP);
        echo(str("モデルの値（現物で確かめていない）：servo の本体の底 ", servo_bottom,
                 "、ESP32 の上の線と板どうしの線の束の上 ", top, "、隙間 ", servo_bottom - top));
        assert(servo_bottom > top + SERVO_BOTTOM_CLEAR,
            str("servo の底 ", servo_bottom, " が ESP32 の上の線 ", top, " に近すぎる"));
    }
    assert(USB_ROUTE_Z[0] > WIRE_TOP && USB_ROUTE_Z[1] + USB_CLAW_T <= BODY_IN.z - LID_LIP - FIT,
           "USB の線の通り道が、線の束の上とふたの差し込む縁の下の間に無い");
}

// 2つの区間 [a0, a1] と [b0, b1] の重なりの長さ
function span(a, b) = max(min(a[1], b[1]) - max(a[0], b[0]), 0);
// 2つの区間が、隙間を空けて離れているか（接しているだけのときは false）
function apart(a, b) = a[1] < b[0] || b[1] < a[0];
// 箱 [[x0, x1], [y0, y1], [z0, z1]] どうしが重なるか（接しているだけのときは重ならない）
function hits(a, b) = span(a[0], b[0]) > 0 && span(a[1], b[1]) > 0 && span(a[2], b[2]) > 0;
// 上から見た2つの四角 [[x0, x1], [y0, y1]] の間の距離（重なれば 0）
function gap2(a, b) = let(dx = max(a[0][0] - b[0][1], b[0][0] - a[0][1], 0), dy = max(a[1][0] - b[1][1], b[1][0] - a[1][1], 0))
    sqrt(dx * dx + dy * dy);

// 胴の中の物を箱で表し、どの2つも重ならないことを確かめる。高さの分からない物（プラグ、線の曲げ）は、
// [選択] の見込みの箱で表す。重ならないのはモデルの上でのことで、作業リストの3で現物を置いて確かめる。
module check_layout() {
    hp = need(PI_H_HEADER, "PI_H_HEADER");
    he = need(ESP32_H_ON_B1, "ESP32_H_ON_B1");
    wp = need(PI_WIRE_SPACE, "PI_WIRE_SPACE");
    if (!is_undef(hp) && !is_undef(he) && !is_undef(wp)) {
        g = BOARD_GAP;
        lid_z = BODY_IN.z - LID_LIP - FIT;
        // J5 の口：列1 の縁（基板の後ろの縁）、J5 の足の行の高さ
        j5_mouth_y = PROTO02_POS[0] + PROTO02_SIZE.x;
        j5_mouth_z = [for (r = J5_ROWS) proto02_hole(2, r)[1]];
        j5_claw_y0 = min(J5_CLAW_Y) - USB_CLAW_T / 2;
        // J8・W1 の穴の位置と曲げ半径
        j8_y = [for (h = J8_HOLES) proto02_hole(h[0], h[1])[0]];
        j8_z = [for (h = J8_HOLES) proto02_hole(h[0], h[1])[1]];
        j8_r = J8_BEND_R_MULT * WIRE_111641_D;
        r_led = LED_SEAT_D / 2 + LED_SLEEVE_T;
        cx = (USB_SPACE[0][0] + USB_SPACE[0][1]) / 2;
        servo_y = SERVO_AXIS.y - SG90_SHAFT_OFFSET;
        box = function (p, s, z) [[p.x - g, p.x + s.x + g], [p.y - g, p.y + s.y + g], z];
        items = [
            ["B1（ESP32 を挿した大きい板）", box(B1_POS, B1_PLAN, [0, B1_SIZE.z + he])],
            ["B2（LCD の板）", box(B2_POS, B2_PLAN, [0, BB601_SIZE.z])],
            ["B3（センサの板）", box(B3_POS, B3_PLAN, [0, BB601_SIZE.z])],
            ["ENV-01 の本体", [[env_box(0)[0][0], env_box(ENV_POS_TOL)[0][1]], [env_box(ENV_POS_TOL)[1][0], env_box(0)[1][1]], [0, BB601_SIZE.z + ENV_BOARD.y]]],
            ["ESP32 の USB のプラグと曲げ", [USB_SPACE[0], USB_SPACE[1], [0, B1_SIZE.z + he + USB_CABLE_W]]],
            ["USB の線の受け", [[cx - USB_CABLE_W / 2 - USB_FORK_T, cx + USB_CABLE_W / 2 + USB_FORK_T], [USB_FORK_Y - USB_FORK_T / 2, USB_FORK_Y + USB_FORK_T / 2], [0, USB_FORK_H]]],
            ["Pi（柱・基板・ピン）", [[PI_POS.x, PI_POS.x + PI_PLAN.x], [PI_POS.y, PI_POS.y + PI_PLAN.y], [0, PI_STANDOFF_H + hp]]],
            ["Pi の給電のプラグの空き", [PI_PLUG_SPACE[0], PI_PLUG_SPACE[1], [0, PI_STANDOFF_H + hp]]],
            ["電源の基板（PROTO-02）の下の部品", [[BODY_IN.x - PROTO02_DEPTH, BODY_IN.x], [PROTO02_POS[0], PROTO02_POS[0] + PROTO02_SIZE.x], [PROTO02_POS[1], PROTO02_UPPER_Z0]]],
            ["servo の本体", [[SERVO_AXIS.x - SG90_D / 2, SERVO_AXIS.x + SG90_D / 2], [servo_y - SG90_B / 2, servo_y + SG90_B / 2], [BODY_IN.z + FLOOR - SG90_F, BODY_IN.z]]],
            ["LED の筒・本体・脚", [[min(LED_X) - r_led, max(LED_X) + r_led], [0, LED_BODY_BACK + LED_LEG_SPACE], [LED_Z - r_led, LED_Z + r_led]]],
            ["後ろの壁の差し込みの縁", [[0, BODY_IN.x], [REAR_LIP_Y0, BODY_IN.y], [0, REAR_LIP_T]]],
            ["Pi のピンの線の余裕", [[PI_POS.x, PI_POS.x + PI_PLAN.x], [PI_POS.y, PI_POS.y + PI_PLAN.y], [PI_STANDOFF_H + hp, PI_STANDOFF_H + hp + wp]]],
            // 電源の線（J5 へ）：切り欠きの前で立ち上がり、後ろの壁の手前を右の壁へ渡り、右の壁の爪に沿って前へ。
            // この3つの箱は前の道のまま。新しい道（README の「#405 の後の M-12001」。切り欠きの前で上がり、Pi の上を斜めに渡る道）は README の記述だけ。#405 の前の受けの PR で、道を箱にして
            // J5_ROUTE_Z を確かめる（判断：TL、2026-12-07）
            ["電源の線の立ち上がり", [[NOTCH_X - POWER_CABLE_D / 2, NOTCH_X + POWER_CABLE_D / 2], [REAR_LIP_Y0 - POWER_CABLE_D, REAR_LIP_Y0], [0, J5_ROUTE_Z[1]]]],
            ["電源の線の渡り", [[NOTCH_X - POWER_CABLE_D / 2, BODY_IN.x], [REAR_LIP_Y0 - POWER_CABLE_D, REAR_LIP_Y0], J5_ROUTE_Z]],
            ["電源の線の右の壁の爪と線", [[BODY_IN.x - POWER_CABLE_D - 1 - USB_CLAW_T, BODY_IN.x], [min(J5_CLAW_Y) - USB_CLAW_T / 2, max(J5_CLAW_Y) + USB_CLAW_T / 2], [J5_ROUTE_Z[0] - USB_CLAW_T, J5_ROUTE_Z[1]]]],
            ["電源の基板の下の線の曲げの空き", [[BODY_IN.x - PROTO02_TB_DEPTH, BODY_IN.x], [PROTO02_POS[0], PROTO02_POS[0] + PROTO02_SIZE.x], [0, PROTO02_POS[1]]]],
            // J5 の口（列1 の縁、y＝基板の後ろの縁）から爪の前の縁までの、まっすぐ挿す所と S 字の曲げ
            ["J5 の口の前の線の曲げ", [[BODY_IN.x - PROTO02_DEPTH, BODY_IN.x], [j5_mouth_y, j5_claw_y0], [j5_mouth_z[0] - J5_COND_R / 4, J5_ROUTE_Z[1]]]],
            // J8・W1 の線を、口の高さから曲げの高さ（J8_BEND_TOP）まで、部品面の内側で胴の内へ曲げる空き
            ["J8・W1 の線の曲げ", [[BODY_IN.x - PROTO02_DEPTH - 2 * j8_r, BODY_IN.x - PROTO02_DEPTH], [min(j8_y) - j8_r, max(j8_y) + j8_r], [min(j8_z), J8_BEND_TOP]]],
            // 上の部品と線（部品面より内）：上の端は J8・W1 の線の曲げの上の端。後ろの列でいちばん高いのは R18 の足2 の穴 (8,3)（約 56）
            ["電源の基板（PROTO-02）の上の部品と線", [[BODY_IN.x - PROTO02_DEPTH, BODY_IN.x - PROTO02_STANDOFF_H - PROTO02_PCB_T], [PROTO02_UPPER_Y0, PROTO02_POS[0] + PROTO02_SIZE.x], [PROTO02_UPPER_Z0, J8_BEND_TOP]]],
            // 電源の基板の前の上の角（部品の無い所）の、基板と柱だけの箱
            ["電源の基板の前の上の角の基板と柱", [[BODY_IN.x - PROTO02_STANDOFF_H - PROTO02_PCB_T, BODY_IN.x], [PROTO02_POS[0], PROTO02_UPPER_Y0], [PROTO02_UPPER_Z0, PROTO02_POS[1] + PROTO02_SIZE.y]]],
            // 電源の基板の後ろの上（部品のある所）の、基板と柱だけの箱（部品と線は上の items[19]）
            ["電源の基板の後ろの上の基板と柱", [[BODY_IN.x - PROTO02_STANDOFF_H - PROTO02_PCB_T, BODY_IN.x], [PROTO02_UPPER_Y0, PROTO02_POS[0] + PROTO02_SIZE.x], [PROTO02_UPPER_Z0, PROTO02_POS[1] + PROTO02_SIZE.y]]],
        ];
        pads = [for (p = PROTO02_MOUNT) if (proto02_on_groove(p)) let(b = proto02_pad(p)) [[BODY_IN.x - PROTO02_PAD_T, BODY_IN.x], b[0], b[1]]];
        // 柱の台：電源の基板の部品の箱（台は基板の裏の、壁と基板の間）と、J5 の道（立ち上がり・渡り・爪・口の前の曲げ）から離れる
        // （台の内の面と基板の裏の離れは、上の PROTO02_SOLDER_SIDE の assert が見る）
        for (b = pads, k = [13, 14, 15, 17]) assert(!hits(b, items[k][1]), str("柱の台と ", items[k][0], " が重なる"));
        // 基板の後ろの縁より後ろへ出た台は、基板の後ろの縁の外の線（J5 の口の前の曲げ）と離れる（上の k = 17 で見る）
        // 挿してつながっている組（B1 と USB のプラグ、B3 と ENV-01）と、線を受ける組（曲げの空きの中に置く
        // USB の線の受け）と、電源の線の続いた区間（立ち上がり・渡り・爪）と、電源の基板を分けた3つの箱は、
        // 互いに接するか中にあるので比べない
        joined = [[0, 4], [2, 3], [4, 5], [13, 14], [14, 15], [12, 17], [8, 19], [8, 20], [19, 20]];
        for (i = [0 : len(items) - 1], j = [0 : len(items) - 1])
            if (i < j && len([for (k = joined) if (k == [i, j]) k]) == 0)
                assert(!hits(items[i][1], items[j][1]), str(items[i][0], " と ", items[j][0], " が重なる"));
        // 後ろの壁の脚と舌（床の帯は items の「後ろの壁の差し込みの縁」）が、胴の中の箱と左右の壁の爪に重ならない。
        // 後ろの壁は y の向きにまっすぐ差し込むので、通る所は最後の位置の箱と同じ（下の辺を支点に倒して入れても、
        // 脚と舌の前の面は最後の位置より前へ出ない）。帯の箱（11）とは接するので比べない
        lip_boxes = [for (x = REAR_LIP_LEG_X) each [
            ["後ろの壁の脚", [[x, x + REAR_LIP_T], [REAR_LIP_Y0, BODY_IN.y], [0, REAR_LIP_H]]],
            ["後ろの壁の舌", [[x, x + REAR_LIP_T], [REAR_LIP_TAB_Y0, BODY_IN.y], [REAR_LIP_TAB_Z0, REAR_LIP_TAB_H]]]]];
        claws = concat(
            [for (y = USB_CLAW_Y) ["左の壁の USB の爪", [[0, USB_CABLE_W + 2 * USB_CLAW_T], [y - USB_CLAW_T / 2, y + USB_CLAW_T / 2], [USB_ROUTE_Z[0] - USB_CLAW_T, USB_ROUTE_Z[1]]]]],
            [for (y = J5_CLAW_Y) ["右の壁の J5 の爪", [[BODY_IN.x - POWER_CABLE_D - 1 - 2 * USB_CLAW_T, BODY_IN.x], [y - USB_CLAW_T / 2, y + USB_CLAW_T / 2], [J5_ROUTE_Z[0] - USB_CLAW_T, J5_ROUTE_Z[1]]]]]);
        for (b = lip_boxes, k = [0 : len(items) - 1]) if (k != 11)
            assert(!hits(b[1], items[k][1]), str(b[0], " と ", items[k][0], " が重なる"));
        for (b = lip_boxes, c = claws) assert(!hits(b[1], c[1]), str(b[0], " と ", c[0], " が重なる"));
        // 舌の前の面と左の USB の爪の後ろの面の離れ
        echo(str("モデルの値（現物で確かめていない）：後ろの壁の舌の前の面 y ", REAR_LIP_TAB_Y0, "、左の USB の爪の後ろの面 y ",
                 max(USB_CLAW_Y) + USB_CLAW_T / 2, "、離れ ", REAR_LIP_TAB_Y0 - (max(USB_CLAW_Y) + USB_CLAW_T / 2)));
        // 組んだ現物の ESP32 の USB の線の道（判断：TL、2026-12-07）：プラグの先から、床の上をまっすぐ後ろの開口
        // （後ろの壁は #405 まで外す）へ。x はプラグと曲げの空きの幅、z は B1 の上面から、上のプラグと曲げの箱の上の端まで
        // （プラグの高さはモデルに無いので、プラグの箱と同じ見込みの幅で見る）。プラグの箱と受けの柱（線を支える）とは比べない
        usb_run = [USB_SPACE[0], [USB_SPACE[1][0] + USB_PLUG_L, BODY_IN.y], [B1_SIZE.z, B1_SIZE.z + he + USB_CABLE_W]];
        for (k = [0 : len(items) - 1]) if (k != 4 && k != 5)
            assert(!hits(usb_run, items[k][1]), str("ESP32 の USB の線のまっすぐの道と ", items[k][0], " が重なる"));
        echo(str("モデルの値（現物で確かめていない）：ESP32 の USB の線のまっすぐの道 x ", usb_run[0], "、y ", usb_run[1],
                 "、z ", usb_run[2], "。受けの柱の後ろ（y ", USB_FORK_Y + USB_FORK_T / 2, "）から後ろの開口まで、下から支える物の無い長さ ",
                 BODY_IN.y - (USB_FORK_Y + USB_FORK_T / 2)));
        // servo の耳を留めた付属のねじ（長さの記録なし）の先が、ふたの下へ出る所の真下にある物（判断：TL、2026-12-06）。
        // 下穴の点を上から見て含む箱のうち、いちばん高い上の端と、ふたの下の面（BODY_IN.z）までの空きを出す（servo の本体は除く）
        for (s = [-1, 1]) {
            ep = [SERVO_AXIS.x, servo_y + s * SG90_EAR_HOLE_PITCH / 2];
            under = [for (k = [0 : len(items) - 1]) if (k != 9 && ep.x > items[k][1][0][0] && ep.x < items[k][1][0][1]
                && ep.y > items[k][1][1][0] && ep.y < items[k][1][1][1]) k];
            top = len(under) == 0 ? 0 : max([for (k = under) items[k][1][2][1]]);
            echo(str("モデルの値（現物で確かめていない）：servo の耳の下穴（x ", ep.x, "、y ", ep.y, "）の真下の箱 ",
                     [for (k = under) items[k][0]], "。いちばん高い上の端 ", top, "（無ければ床 0）、ふたの下の面までの空き ", BODY_IN.z - top,
                     "。板どうしの線の束（箱に無い。B1 と B2 の間を渡りうる）の上の端 WIRE_TOP までは ", BODY_IN.z - WIRE_TOP));
        }
        // Q1 の本体（座りが未定なので上端は最大の PROTO02_Q1_H）：PROTO02_PART_H を PROTO02_Q1_H 以上で数えるので、
        // Q1 と J8・W1 の線の曲げの箱（items[18]）は作り方の上で重ならない。Q1 は、z が PROTO02_UPPER_Z0 より下の分が
        // 部品の下の箱（items[8]）に、上の分が上の部品と線の箱（items[19]）に入る
        // J8 の線の曲げ（判断：TL、2026-12-06）：口の z ＋ まっすぐ出す長さ ＋ 曲げ半径 ＋ 線の半径が、曲げの上の端に収まる
        for (h = [J8_HOLES[0], J8_HOLES[1]]) let(need = proto02_hole(h[0], h[1])[1] + J8_TB_MOUTH + J8_STRAIGHT + j8_r + WIRE_111641_D / 2)
            assert(need <= J8_BEND_TOP, str("J8 の線の曲げが J8_BEND_TOP に収まらない：", need, " > ", J8_BEND_TOP));
        // LED の押さえの部品と両端メスの筒（led-holder.scad）を箱で表し、LED の箱（items[10]）を除くすべての箱と比べる。
        // LED の箱とは、押し当てと筒が意図して入る。部品・LED・脚・筒・線の道の重なりは、箱ではなく形で確かめた（PR に書く）
        for (h = led_holder_boxes(), k = [0 : len(items) - 1])
            if (k != 10) assert(!hits(h[1], items[k][1]), str(h[0], " と ", items[k][0], " が重なる"));
        // 離れの条件（判断：TL）：ENV-01 は、USB のプラグと曲げから 9 以上、Pi から 40 以上
        env_wide = [items[3][1][0], items[3][1][1]];
        d_usb = gap2(env_wide, [USB_SPACE[0], USB_SPACE[1]]);
        d_pi = gap2(env_wide, [[PI_POS.x, PI_POS.x + PI_PLAN.x], [PI_POS.y, PI_POS.y + PI_PLAN.y]]);
        assert(d_usb >= 9, str("ENV-01 が USB のプラグと曲げに近い：", d_usb));
        assert(d_pi >= 40, str("ENV-01 が Pi に近い：", d_pi));
        assert(PI_POS.y + PI_PLAN.y + 1 <= REAR_LIP_Y0, "Pi が後ろの壁の差し込みの縁に近い");
        // J5 の口までの区間（判断：TL）：まっすぐ挿す長さと、S 字の曲げの長さ √(d(4R − d))（d が 2R 以上なら 2R）が、
        // 爪の前の縁と口の間に収まる。d は、壁ぎわの線の中心から口までの、x と z のずれを合わせた量。
        // 口の x は分からない（端子台の口の高さは M4 で未確認）ので、部品の先（いちばん内側）とみなす（厳しい側）
        j5_d = norm([(BODY_IN.x - (POWER_CABLE_D + 1) / 2) - (BODY_IN.x - PROTO02_DEPTH),
                     (J5_ROUTE_Z[0] + POWER_CABLE_D / 2) - (j5_mouth_z[0] + j5_mouth_z[1]) / 2]);
        j5_need = J5_STRAIGHT + (j5_d < 2 * J5_COND_R ? sqrt(j5_d * (4 * J5_COND_R - j5_d)) : 2 * J5_COND_R);
        assert(j5_need + J5_BEND_MARGIN <= j5_claw_y0 - j5_mouth_y,
               str("J5 の口の前の線の曲げが、余裕 ", J5_BEND_MARGIN, " を残して爪と口の間に収まらない：", j5_need, " > ", j5_claw_y0 - j5_mouth_y));
        assert(min(j5_mouth_z) - (PI_STANDOFF_H + hp) >= J5_PIN_CLEAR, "J5 の口の高さが、Pi の裸の pin の先に近い");
        echo(str("モデルの値（現物で確かめていない）：ENV-01 から USB のプラグと曲げまで ", d_usb, "、Pi まで ", d_pi,
                 "、電源の基板の上の端（", PROTO02_POS[1] + PROTO02_SIZE.y, "）、床から基板の下の端まで ", PROTO02_POS[1],
                 "、J5 の口の前の曲げ：要る長さ ", j5_need, "（ずれ ", j5_d, "）／爪までの長さ ", j5_claw_y0 - j5_mouth_y,
                 "、J5 の口の高さ ", j5_mouth_z, "（裸の pin の先から ", min(j5_mouth_z) - (PI_STANDOFF_H + hp), "）",
                 "、J8・W1 の穴の高さ ", j8_z, "、曲げ半径 ", j8_r, "、電源の基板の柱 ", PROTO02_MOUNT));
    }
}

check_servo_clearance();
check_layout();

// --- 出力 -------------------------------------------------------------------

if (PART == "shell") body_shell();
else if (PART == "rear") rear_panel();
else if (PART == "lid") lid(need(LID_GROOVE_PICK, "LID_GROOVE_PICK")); // ALLOW_TBD のときは、外の出っ張りの無い形を描く
else if (PART == "lid_test") lid_test();
else if (PART == "rear_test") rear_test();
else if (PART == "assembly") {
    color("ivory") body_shell();
    color("wheat") rear_panel();
    color("ivory", 0.6) lid(LID_GROOVE_PICK);
} else if (PART != "none") assert(false, str("PART が不明: ", PART));
