// 胴と頭で使う形の部品（#829）。寸法の値は持たない。params.scad の後に include する。

// 上から見て角を丸めた形（2D）。[x, y] を原点から正の向きに置く。
// 前（y が小さい側）の2つの角は rf、後ろの2つの角は rb で丸める。0 は直角。
module rounded_plan(size, rf, rb) {
    e = 0.01;
    hull() for (x = [0, 1], y = [0, 1]) {
        r = y == 0 ? rf : rb;
        if (r > 0)
            translate([x == 0 ? r : size.x - r, y == 0 ? r : size.y - r]) circle(r = r);
        else
            translate([x == 0 ? 0 : size.x - e, y == 0 ? 0 : size.y - e]) square(e);
    }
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

