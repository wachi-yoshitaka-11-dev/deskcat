// LED の線の受けの部品 R（#829 作業リスト4 の B）。寸法は params.scad の「LED の押さえの部品・線の受けの部品・床の部品」の節。
// 電源の基板の前と後ろの上の柱に、梁を上から載せ、立てた柱を前の壁と前の柱の間（押さえの部品の立てた板の右）に下ろす。
// 両端メスと両端オスのつなぎ目を受けに、両端メスの余りを溝に入れ、床の部品（led-floor.scad）を吊りの唇に挟む。
// 押さえの部品（led-holder.scad）とは触れない。
// 座標は胴の内側（params.scad）。刷るときは上の面（LED_TRAY_TOP）を下にする（PART="tray"）。
//
// 出力：openscad -D 'PART="tray"' -o led-tray.stl led-tray.scad
include <params.scad>

PART = "tray";

module led_tray() {
    t = LED_HOLD_T;
    top = LED_TRAY_TOP;
    sz = LED_TRAY_SEAT_Z;
    cx = LED_TRAY_COL_X;
    cy = LED_HOLD_COL_Y;
    bx = LED_TRAY_BEAM_X;
    jy = LED_TRAY_JOG_Y;
    tr = LED_TRAY_TROUGH;
    // 立てた柱（前の壁と前の柱の間。右前の縦の角を面取り）と、前の柱の上の梁
    ch = LED_TRAY_COL_CHAMFER;
    translate([0, 0, LED_TRAY_COL_Z0]) linear_extrude(top - LED_TRAY_COL_Z0)
        polygon([[cx[0], cy[0]], [cx[1] - ch, cy[0]], [cx[1], cy[0] + ch], [cx[1], cy[1]], [cx[0], cy[1]]]);
    translate([cx[0], cy[1] - 0.2, sz]) cube([cx[1] - cx[0], jy[1] - cy[1] + 0.2, top - sz]);
    // 曲がり角（前の梁から後ろの梁へ）と、後ろの柱の上までの梁
    translate([bx[0], jy[0], sz]) cube([cx[1] - bx[0], jy[1] - jy[0], top - sz]);
    translate([bx[0], jy[0], sz]) cube([bx[1] - bx[0], LED_TRAY_BEAM_Y1 - jy[0], top - sz]);
    // 梁から溝へのつなぎ
    translate([tr[0][1] - t, tr[1][0], tr[2][0]]) cube([bx[0] + 0.2 - (tr[0][1] - t), tr[1][1] - tr[1][0], top - tr[2][0]]);
    // たるみの溝（上が開いた箱）
    difference() {
        translate([tr[0][0], tr[1][0], tr[2][0]]) cube([tr[0][1] - tr[0][0], tr[1][1] - tr[1][0], tr[2][1] - tr[2][0]]);
        translate([tr[0][0] + t, tr[1][0] + t, tr[2][0] + t]) cube([tr[0][1] - tr[0][0] - 2 * t, tr[1][1] - tr[1][0] - 2 * t, tr[2][1]]);
    }
    // つなぎ目の受け（上が開いた箱）。左の壁に切り欠き。右の端の塊を、溝の床へ食い込ませる
    r = LED_TRAY_RCV;
    rw = LED_TRAY_RCV_WALL;
    x_in = r[0][1] - LED_TRAY_RCV_BLOCK;
    difference() {
        translate([r[0][0], r[1][0], r[2][0]]) cube([x_in - r[0][0], r[1][1] - r[1][0], r[2][1] - r[2][0]]);
        translate([r[0][0] + rw[1], r[1][0] + rw[0], r[2][0] + rw[0]]) cube([x_in - r[0][0] - rw[1] + 0.01, r[1][1] - r[1][0] - 2 * rw[0], r[2][1]]);
        translate([r[0][0] - 1, LED_TRAY_RCV_SLOT[0], r[2][0] + rw[0]]) cube([rw[1] + 2, LED_TRAY_RCV_SLOT[1] - LED_TRAY_RCV_SLOT[0], r[2][1]]);
    }
    translate([x_in, r[1][0], r[2][0]]) cube([LED_TRAY_RCV_BLOCK, r[1][1] - r[1][0], tr[2][0] + t - r[2][0]]);
    // 床の部品の吊り（左右）と唇・前の止め
    hy = LED_TRAY_HANG_Y;
    hz = LED_TRAY_HANG_Z;
    lp = LED_TRAY_LIP;
    for (i = [0, 1]) {
        x0 = LED_TRAY_HANG_X[i];
        xi = i == 0 ? x0 + t : x0 - lp[0];   // 唇は内側へ出す
        translate([x0, hy[0], hz[0]]) cube([t, hy[1] - hy[0], hz[1] - hz[0]]);
        translate([x0, hz[3], hz[0]]) cube([t, hy[1] - hz[3], hz[2] - hz[0]]);
        translate([xi, hy[0], hz[0]]) cube([lp[0], hy[1] - hy[0], lp[1]]);                    // 下の唇
        translate([xi, hy[0], LED_FLOOR_Z[1] + lp[3]]) cube([lp[0], hy[1] - hy[0], lp[2]]);   // 上の唇
        // 前の止め（吊りの壁の前にも掛けて、壁と角だけで接しないようにする）
        translate([min(x0, xi), hy[0] - 0.5, hz[0]]) cube([t + lp[0], 0.5, LED_FLOOR_Z[1] + lp[3] + lp[2] - hz[0]]);
    }
    // 後ろの止め（床の部品の爪を受ける）
    st = LED_TRAY_STOP;
    translate([st[0][0], st[1][0], LED_FLOOR_Z[1] + lp[3]]) cube([st[0][1] - st[0][0], st[1][1] - st[1][0], hz[2] - LED_FLOOR_Z[1] - lp[3]]);
}

if (PART == "tray") translate([0, 0, LED_TRAY_TOP]) rotate([180, 0, 0]) led_tray();
else if (PART != "none") assert(false, str("PART が不明: ", PART));
