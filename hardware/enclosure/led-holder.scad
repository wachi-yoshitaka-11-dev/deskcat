// LED の押さえの部品 L（#829 作業リスト4 の B）。寸法は params.scad の「LED の押さえの部品・線の受けの部品・床の部品」の節。
// 電源の基板の前の上の柱に上から載せ、立てた板を前の壁と柱の間に下ろし、前の爪を赤と白の LED の筒の間の谷に載せる。
// LED 2本を後ろから前の壁の筒へ押し当てる。線とつなぎ目は胴の中で垂らす（受ける部品は無い）。
// 座標は胴の内側（params.scad）。刷るときは上の面（LED_HOLD_TOP）を下にする（PART="holder"）。
// 差し板（PART="shims"）：L を載せた後、立てた板と前の壁の間へ上から差す4枚（厚み LED_SHIM_T）。寝かせて刷る（厚みが z）。
//
// 出力：openscad -D 'PART="holder"' -o led-holder.stl led-holder.scad
//       openscad -D 'PART="shims"' -o led-shims.stl led-holder.scad
include <params.scad>

PART = "holder";

// 押し当て：LED の脚の間を通る1枚の板。前の面の下の端から後ろへ 45° で下がる斜め（上から下ろすときに LED の上の縁に乗る）。
// 上の端は、腕の前のつなぎ（z LED_HOLD_LINK_Z0 から、厚み LED_HOLD_T）へ 0.4 食い込ませて、部品を1つにつなぐ
module led_holder_pad(lx) {
    p = LED_HOLD_PAD;
    translate([lx - p[0], 0, 0]) rotate([90, 0, 90]) linear_extrude(2 * p[0])
        polygon([[LED_HOLD_YF, p[2] + 0.4], [LED_HOLD_YF, p[1]], [p[3], p[1] - (p[3] - LED_HOLD_YF)], [p[3], p[2] + 0.4]]);
}

// 腕1本のつづら折り（動く所）。原点は腕の左の端の x。zd は押し当てが後ろへ動いた量（確かめのとき。刷る形は 0）。
// いちばん後ろの板は、後ろの横の梁（led_holder の "fix"）の中にある
module led_holder_zigzag(zd) {
    t = LED_HOLD_T;
    n = LED_HOLD_ZZ_N;
    w = LED_HOLD_ARM[1];
    h = LED_HOLD_TOP - LED_HOLD_ARM_Z0;
    zp = LED_HOLD_ZZ_P - zd / (n - 1);
    for (i = [0 : n - 2]) translate([0, LED_HOLD_ZZ_Y0 + zd + i * zp, LED_HOLD_ARM_Z0]) cube([w, t, h]);
    for (i = [0 : n - 2]) translate([0, LED_HOLD_ZZ_Y0 + zd + i * zp, i % 2 == 0 ? LED_HOLD_TOP - t : LED_HOLD_ARM_Z0]) cube([w, zp + t, t]);
    // 前のつなぎ：LED の胴の上を通って押し当てへ（いちばん前の板の下の端につく）
    translate([0, LED_HOLD_YF + zd, LED_HOLD_LINK_Z0]) cube([w, LED_HOLD_ZZ_Y0 - LED_HOLD_YF + t, t]);
}

// part："all"（全部）、"mov"（腕と押し当ての動く所）、"fix"（それ以外）
module led_holder(zd = 0, part = "all") {
    t = LED_HOLD_T;
    cx = LED_HOLD_COL_X;
    b = LED_HOLD_BAR;
    if (part != "fix") {
        for (lx = LED_X) translate([lx + LED_HOLD_ARM[0], 0, 0]) led_holder_zigzag(zd);
        translate([0, zd, 0]) for (lx = LED_X) led_holder_pad(lx);
    }
    if (part != "mov") {
        // 立てた板（前の壁と、柱・電源の基板の前の端の間）と、柱の上に載せる板
        // 立てた板は台形（右の縁は LED_HOLD_XR。傾いたときの横の振れでも LED_HOLD_XR_LIMIT を越えない）。棒とつなぎの右の端も、この縁で切る
        seat_z = LED_HOLD_POST[1] + PROTO02_STANDOFF_D / 2 + FIT;
        translate([0, LED_HOLD_COL_Y[1], 0]) rotate([90, 0, 0]) linear_extrude(LED_HOLD_COL_Y[1] - LED_HOLD_COL_Y[0])
            polygon(concat([[cx[0], LED_HOLD_COL_Z0]], LED_HOLD_XR, [[cx[0], LED_HOLD_TOP]]));
        sx = LED_HOLD_SEAT_X;
        translate([sx[0], LED_HOLD_COL_Y[0], seat_z])
            cube([sx[1] - sx[0], LED_HOLD_POST[0] + PROTO02_STANDOFF_D / 2 + 0.5 - LED_HOLD_COL_Y[0], LED_HOLD_SEAT_T]);
        // 棒（LED の上を左右に渡す梁）と、立てた板へのつなぎ
        bx1 = led_hold_xr(LED_HOLD_TOP);
        translate([LED_HOLD_X0, b[0][0], b[1]]) cube([bx1 - LED_HOLD_X0, b[0][1] - b[0][0], LED_HOLD_TOP - b[1]]);
        translate([cx[0], LED_HOLD_COL_Y[1] - 0.2, b[1]]) cube([bx1 - cx[0], b[0][0] - LED_HOLD_COL_Y[1] + 0.4, LED_HOLD_TOP - b[1]]);
        // 左の固い壁（棒から後ろの横の梁へ）。前の端（赤のつばの上）は、LED_HOLD_WALL_FRONT の高さより上だけ
        sl = LED_HOLD_SPINE_L;
        wf = LED_HOLD_WALL_FRONT;
        translate([sl[0][0], b[0][0], wf[1]]) cube([sl[0][1] - sl[0][0], wf[0] + 0.2 - b[0][0], LED_HOLD_TOP - wf[1]]);
        translate([sl[0][0], wf[0], sl[1]]) cube([sl[0][1] - sl[0][0], LED_HOLD_Y1 - wf[0], LED_HOLD_TOP - sl[1]]);
        // 右の背骨（棒から後ろの横の梁へ）
        sr = LED_HOLD_SPINE_R;
        translate([sr[0], b[0][0], LED_HOLD_ARM_Z0]) cube([sr[1] - sr[0], LED_HOLD_Y1 - b[0][0], LED_HOLD_TOP - LED_HOLD_ARM_Z0]);
        // 後ろの横の梁（腕のいちばん後ろの板を含む。左の壁から右の背骨まで）
        translate([sl[0][0], LED_HOLD_Y_LAST, LED_HOLD_ARM_Z0]) cube([sr[1] - sl[0][0], LED_HOLD_Y1 - LED_HOLD_Y_LAST, LED_HOLD_TOP - LED_HOLD_ARM_Z0]);
        // 前の爪（赤と白の LED の筒の間の谷に載る板）と、棒へのつなぎ
        vl = LED_HOLD_VSTOP_LINK;
        // 上の面の両の角は 45° の面取り（傾いたときに角がふたの縁へ上がらない。平らな所は ±LED_HOLD_VSTOP_TOP_FLAT）
        hw = LED_HOLD_VSTOP_HW;
        fl = LED_HOLD_VSTOP_TOP_FLAT;
        tp = LED_HOLD_TOP;
        for (c = [[LED_HOLD_VSTOP_Y[0], LED_HOLD_VSTOP_Y[1], LED_HOLD_VSTOP_Z0], [LED_HOLD_VSTOP_Y[1] - 0.2, vl[1], vl[0]]]) // 爪と、棒へのつなぎ
            translate([0, c[1], 0]) rotate([90, 0, 0]) linear_extrude(c[1] - c[0])
                polygon([[LED_HOLD_VSTOP_X - hw, c[2]], [LED_HOLD_VSTOP_X + hw, c[2]],
                         [LED_HOLD_VSTOP_X + hw, tp - (hw - fl)], [LED_HOLD_VSTOP_X + fl, tp],
                         [LED_HOLD_VSTOP_X - fl, tp], [LED_HOLD_VSTOP_X - hw, tp - (hw - fl)]]);
    }
}

// 差し板1枚（組んだ位置。x LED_SHIM_X、前の面は前の壁の内側、下の端は z lift）
module led_shim(t, lift = 0) translate([LED_SHIM_X[0], 0, lift]) cube([LED_SHIM_X[1] - LED_SHIM_X[0], t, LED_SHIM_H]);

if (PART == "holder") translate([0, 0, LED_HOLD_TOP]) rotate([180, 0, 0]) led_holder();
else if (PART == "shims") for (i = [0 : len(LED_SHIM_T) - 1]) // 寝かせて x に並べる（厚みが z）
    translate([i * (LED_SHIM_X[1] - LED_SHIM_X[0] + 5), 0, 0]) cube([LED_SHIM_X[1] - LED_SHIM_X[0], LED_SHIM_H, LED_SHIM_T[i]]);
else if (PART != "none") assert(false, str("PART が不明: ", PART));
