// LED の押さえの部品（#829 作業リスト4 の B）。寸法は params.scad の「LED の押さえの部品と床の部品」の節。
// 電源の基板の前の上の柱に上から載せて掛け、前の爪を赤と白の LED の筒の間の谷に載せ、LED 2本を後ろから前の壁の筒へ押し当てる。
// 座標は胴の内側（params.scad）。刷るときは上の面（LED_HOLD_TOP）を下にする（PART="holder"）。
//
// 出力：openscad -D 'PART="holder"' -o led-holder.stl led-holder.scad
include <params.scad>

PART = "holder";

// 押し当て：LED の脚の間を通る1枚の板。前の面の下の端から後ろへ 45° で下がる斜め（上から下ろすときに LED の上の縁に乗る）。
// 上の端は、腕の前のつなぎ（z LED_HOLD_LINK_Z0 から、厚み LED_HOLD_T）へ 0.4 食い込ませて、部品を1つにつなぐ
module led_holder_pad(lx) {
    p = LED_HOLD_PAD;
    translate([lx - p[0], 0, 0]) rotate([90, 0, 90]) linear_extrude(2 * p[0])
        polygon([[LED_HOLD_YF, p[2] + 0.4], [LED_HOLD_YF, p[1]], [p[3], p[1] - (p[3] - LED_HOLD_YF)], [p[3], p[2] + 0.4]]);
}

// 腕1本のつづら折り。原点は腕の左の端の x。zd は押し当てが後ろへ動いた量（確かめのとき。刷る形は 0）。
// mov = true で動く所（前の端から最後の板の前まで）、false で動かない所（最後の板と、たるみの溝へのつなぎ）
module led_holder_zigzag(zd, mov) {
    t = LED_HOLD_T;
    n = LED_HOLD_ZZ_N;
    w = LED_HOLD_ARM[1];
    h = LED_HOLD_TOP - LED_HOLD_ARM_Z0;
    zp = LED_HOLD_ZZ_P - zd / (n - 1);
    y_last = LED_HOLD_ZZ_Y0 + (n - 1) * LED_HOLD_ZZ_P;
    if (mov) {
        for (i = [0 : n - 2]) translate([0, LED_HOLD_ZZ_Y0 + zd + i * zp, LED_HOLD_ARM_Z0]) cube([w, t, h]);
        for (i = [0 : n - 2]) translate([0, LED_HOLD_ZZ_Y0 + zd + i * zp, i % 2 == 0 ? LED_HOLD_TOP - t : LED_HOLD_ARM_Z0]) cube([w, zp + t, t]);
        // 前のつなぎ：LED の胴の上を通って押し当てへ（いちばん前の板の途中につく）
        translate([0, LED_HOLD_YF + zd, LED_HOLD_LINK_Z0]) cube([w, LED_HOLD_ZZ_Y0 - LED_HOLD_YF + t, t]);
    } else {
        translate([0, y_last, LED_HOLD_ARM_Z0]) cube([w, t, h]);
        // 後ろの端：たるみの溝の床へ
        translate([0, y_last, LED_HOLD_TROUGH[2][0]]) cube([w, LED_HOLD_SPINE_Y1 + 0.1 - y_last, LED_HOLD_TOP - LED_HOLD_TROUGH[2][0]]);
    }
}

// part："all"（全部）、"mov"（腕と押し当ての動く所）、"fix"（それ以外）
module led_holder(zd = 0, part = "all") {
    t = LED_HOLD_T;
    cx = LED_HOLD_COL_X;
    if (part != "fix") {
        for (lx = LED_X) translate([lx + LED_HOLD_ARM[0], 0, 0]) led_holder_zigzag(zd, true);
        translate([0, zd, 0]) for (lx = LED_X) led_holder_pad(lx);
    }
    if (part != "mov") {
        for (lx = LED_X) translate([lx + LED_HOLD_ARM[0], 0, 0]) led_holder_zigzag(zd, false);
        // 立てた柱（基板の裏と右の壁の間、柱の前）と、柱の上に載せる板
        seat_z = LED_HOLD_POST[1] + PROTO02_STANDOFF_D / 2 + FIT;
        translate([cx[0], LED_HOLD_COL_Y[0], LED_HOLD_COL_Z0]) cube([cx[1] - cx[0], LED_HOLD_COL_Y[1] - LED_HOLD_COL_Y[0], LED_HOLD_TOP - LED_HOLD_COL_Z0]);
        translate([cx[0], LED_HOLD_COL_Y[0], seat_z])
            cube([cx[1] - cx[0], LED_HOLD_POST[0] + PROTO02_STANDOFF_D / 2 + 0.5 - LED_HOLD_COL_Y[0], LED_HOLD_SEAT_T]);
        // 棒（LED の上を左右に渡す梁）と、立てた柱へのつなぎ
        b = LED_HOLD_BAR;
        translate([LED_HOLD_X0, b[0][0], b[1]]) cube([cx[1] - LED_HOLD_X0, b[0][1] - b[0][0], LED_HOLD_TOP - b[1]]);
        translate([cx[0], LED_HOLD_COL_Y[1] - 0.2, b[1]]) cube([cx[1] - cx[0], b[0][0] - LED_HOLD_COL_Y[1] + 0.4, LED_HOLD_TOP - b[1]]);
        // 背骨（棒からたるみの溝へ）。左は赤の腕の左の固い壁、右はたるみの溝の右の壁の前
        // 左の固い壁の前の端（赤のつばの上）は、LED_HOLD_WALL_FRONT の高さより上だけ
        sl = LED_HOLD_SPINE_L;
        wf = LED_HOLD_WALL_FRONT;
        translate([sl[0][0], b[0][0], wf[1]]) cube([sl[0][1] - sl[0][0], wf[0] + 0.2 - b[0][0], LED_HOLD_TOP - wf[1]]);
        translate([sl[0][0], wf[0], sl[1]]) cube([sl[0][1] - sl[0][0], LED_HOLD_SPINE_Y1 + t - wf[0], LED_HOLD_TOP - sl[1]]);
        translate([LED_HOLD_TROUGH[0][1] - t, b[0][0], LED_HOLD_TROUGH[2][0]]) cube([t, LED_HOLD_SPINE_Y1 - b[0][0], LED_HOLD_TOP - LED_HOLD_TROUGH[2][0]]);
        // 前の爪（赤と白の LED の筒の間の谷に載る板）と、棒へのつなぎ
        vx = LED_HOLD_VSTOP_X - LED_HOLD_VSTOP_HW;
        vl = LED_HOLD_VSTOP_LINK;
        translate([vx, LED_HOLD_VSTOP_Y[0], LED_HOLD_VSTOP_Z0]) cube([2 * LED_HOLD_VSTOP_HW, LED_HOLD_VSTOP_Y[1] - LED_HOLD_VSTOP_Y[0], LED_HOLD_TOP - LED_HOLD_VSTOP_Z0]);
        translate([vx, LED_HOLD_VSTOP_Y[1] - 0.2, vl[0]]) cube([2 * LED_HOLD_VSTOP_HW, vl[1] - LED_HOLD_VSTOP_Y[1] + 0.2, LED_HOLD_TOP - vl[0]]);
        // たるみの溝（上が開いた箱）
        tr = LED_HOLD_TROUGH;
        difference() {
            translate([tr[0][0], tr[1][0], tr[2][0]]) cube([tr[0][1] - tr[0][0], tr[1][1] - tr[1][0], tr[2][1] - tr[2][0]]);
            translate([tr[0][0] + t, tr[1][0] + t, tr[2][0] + t]) cube([tr[0][1] - tr[0][0] - 2 * t, tr[1][1] - tr[1][0] - 2 * t, tr[2][1]]);
        }
        // つなぎ目の受け（上が開いた箱）。左の壁に切り欠き。右の端の塊を、たるみの溝の床へ食い込ませる
        r = LED_HOLD_RCV;
        rw = LED_HOLD_RCV_WALL;
        x_in = r[0][1] - LED_HOLD_RCV_BLOCK;
        difference() {
            translate([r[0][0], r[1][0], r[2][0]]) cube([x_in - r[0][0], r[1][1] - r[1][0], r[2][1] - r[2][0]]);
            translate([r[0][0] + rw[1], r[1][0] + rw[0], r[2][0] + rw[0]]) cube([x_in - r[0][0] - rw[1] + 0.01, r[1][1] - r[1][0] - 2 * rw[0], r[2][1]]);
            translate([r[0][0] - 1, LED_HOLD_RCV_SLOT[0], r[2][0] + rw[0]]) cube([rw[1] + 2, LED_HOLD_RCV_SLOT[1] - LED_HOLD_RCV_SLOT[0], r[2][1]]);
        }
        translate([x_in, r[1][0], r[2][0]]) cube([LED_HOLD_RCV_BLOCK, r[1][1] - r[1][0], tr[2][0] + t - r[2][0]]);
        // 床の部品の吊り（左右）と唇・前の止め
        hy = LED_HOLD_HANG_Y;
        hz = LED_HOLD_HANG_Z;
        lp = LED_HOLD_LIP;
        for (i = [0, 1]) {
            x0 = LED_HOLD_HANG_X[i];
            xi = i == 0 ? x0 + t : x0 - lp[0];   // 唇は内側へ出す
            translate([x0, hy[0], hz[0]]) cube([t, hy[1] - hy[0], hz[1] - hz[0]]);
            translate([x0, hz[3], hz[0]]) cube([t, hy[1] - hz[3], hz[2] - hz[0]]);
            translate([xi, hy[0], hz[0]]) cube([lp[0], hy[1] - hy[0], lp[1]]);                    // 下の唇
            translate([xi, hy[0], LED_FLOOR_Z[1] + lp[3]]) cube([lp[0], hy[1] - hy[0], lp[2]]);   // 上の唇
            // 前の止め（吊りの壁の前にも掛けて、壁と角だけで接しないようにする）
            translate([min(x0, xi), hy[0] - 0.5, hz[0]]) cube([t + lp[0], 0.5, LED_FLOOR_Z[1] + lp[3] + lp[2] - hz[0]]);
        }
        // 後ろの止め（床の部品の爪を受ける）
        st = LED_HOLD_STOP;
        translate([st[0][0], st[1][0], LED_FLOOR_Z[1] + lp[3]]) cube([st[0][1] - st[0][0], st[1][1] - st[1][0], hz[2] - LED_FLOOR_Z[1] - lp[3]]);
    }
}

if (PART == "holder") translate([0, 0, LED_HOLD_TOP]) rotate([180, 0, 0]) led_holder();
else if (PART != "none") assert(false, str("PART が不明: ", PART));
