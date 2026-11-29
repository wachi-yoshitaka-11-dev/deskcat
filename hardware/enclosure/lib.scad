// 胴と頭で使う形の部品（#829）。寸法の値は持たない。params.scad の後に include する。

// 角を丸めた箱。[x, y, z] の外形を、原点から正の向きに置く。
module rounded_box(size, r) {
    rr = min(r, size.x / 2, size.y / 2);
    hull() for (x = [rr, size.x - rr], y = [rr, size.y - rr])
        translate([x, y, 0]) cylinder(r = rr, h = size.z);
}

// 基板の外形の位置決め。四隅に L 字の低い縁を立てる（テープで貼る面の目印）。
// origin は基板の角、size は基板の [長さ, 幅]。面は z=0、縁は +z へ立つ。
module corner_guides(size, h = 1.2, len = 6, t = 1.2) {
    g = BOARD_GAP;
    for (cx = [0, 1], cy = [0, 1]) {
        x0 = cx == 0 ? -g - t : size.x + g;
        y0 = cy == 0 ? -g - t : size.y + g;
        translate([x0, y0, 0]) cube([t, t, h]);
        translate([cx == 0 ? x0 : x0 - len + t, y0, 0]) cube([len, t, h]);
        translate([x0, cy == 0 ? y0 : y0 - len + t, 0]) cube([t, len, h]);
    }
}

