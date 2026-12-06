// LED の床の部品（#829 作業リスト4 の B）。寸法は params.scad の「LED の押さえの部品・線の受けの部品・床の部品」の節。
// 線の受けの部品（led-tray.scad）を載せた後に、たるみの溝より後ろで下ろし、取っ手を押して赤と白の両端メスの筒の下へ
// 後ろから水平に滑り込ませる（赤の下は、吊りの後ろで左へ渡した延ばし）。左右の縁を線の受けの部品の唇に挟ませ、舌の上の爪を後ろの止めの前に落として止める。
// 座標は胴の内側（params.scad）。刷るときは床の下の面を下にする（PART="floor"）。
//
// 出力：openscad -D 'PART="floor"' -o led-floor.stl led-floor.scad
include <params.scad>

PART = "floor";

// 舌（切り込みの前の端から後ろ）と、その上の爪、後ろへ延ばした取っ手
module led_floor_tongue() {
    fz = LED_FLOOR_Z;
    tg = LED_FLOOR_TONGUE;
    hd = LED_FLOOR_HANDLE;
    st = LED_TRAY_STOP;
    y1 = LED_FLOOR_Y[1];
    translate([tg[0][0], tg[1] - 0.5, fz[0]]) cube([tg[0][1] - tg[0][0], y1 - tg[1] + 0.5, fz[1] - fz[0]]); // 床へ 0.5 食い込ませる
    // 爪：前の面は斜め（差し込むとき止めに当たって舌を下へ押す）、後ろの面は垂直（抜けを止める）
    translate([st[0][0], 0, 0]) rotate([90, 0, 90]) linear_extrude(st[0][1] - st[0][0])
        polygon([[y1 - 1, fz[1]], [y1, fz[1]], [y1, fz[1] + LED_FLOOR_CLAW_H]]);
    // 取っ手：床と同じ高さの板（舌へ 1 食い込ませる）と、指で押す所
    // 止めの後ろの端より後ろは LED_FLOOR_HANDLE_RAISE だけ高くする（差し込む途中に下がっても J8・W1 の線に当たらない）
    hr = LED_FLOOR_HANDLE_RAISE;
    translate([hd[0][0], hd[1][0] - 1, fz[0]]) cube([hd[0][1] - hd[0][0], hr[0] + 0.5 - (hd[1][0] - 1), fz[1] - fz[0]]);
    translate([hd[0][0], hr[0], fz[0] + hr[1]]) cube([hd[0][1] - hd[0][0], hd[1][1] - hr[0], fz[1] - fz[0]]);
    translate([hd[0][0], hr[0], fz[1] - 0.01]) cube([hd[0][1] - hd[0][0], 0.5, hr[1] + 0.02]); // 段のつなぎ
    translate([hd[0][0], hd[2][0], fz[0] + hr[1]]) cube([hd[0][1] - hd[0][0], hd[1][1] - hd[2][0], hd[2][1] - fz[0] - hr[1]]);
}

// dy は後ろへずらした量（滑り込ませる途中の確かめ）。tongue_dz は舌を下げた量（爪が止めをくぐるとき。舌の根元を軸に回す）。
// 刷る形はどちらも 0
module led_floor(dy = 0, tongue_dz = 0) translate([0, dy, 0]) {
    t = LED_HOLD_T;
    fx = LED_FLOOR_X;
    fy = LED_FLOOR_Y;
    fz = LED_FLOOR_Z;
    e = LED_FLOOR_EDGE;
    tg = LED_FLOOR_TONGUE;
    difference() {
        translate([fx[0], fy[0], fz[0]]) cube([fx[1] - fx[0], fy[1] - fy[0], fz[1] - fz[0]]);   // 床
        translate([tg[0][0] - tg[2], tg[1], fz[0] - 1]) cube([tg[0][1] - tg[0][0] + 2 * tg[2], fy[1] - tg[1] + 1, fz[1] - fz[0] + 2]); // 舌の周りの切り込み
    }
    for (x = [fx[0] - e[0], fx[1]]) translate([x, e[1], fz[0]]) cube([e[0], fy[1] - e[1], fz[1] - fz[0]]); // 唇に入る縁
    for (x = [fx[0], fx[1] - t]) translate([x, fy[0], fz[1]]) cube([t, fy[1] - fy[0], LED_FLOOR_WALL_TOP - fz[1]]); // 左右の壁
    // 赤の筒の下：渡し（吊りの後ろの端より後ろで、床の左の端から左へ）と延ばし（赤の筒の下へ前へ）。
    // 渡しの右の端は、舌の切り込みの左の端まで。床の左の端の後ろを、渡しまで延ばしてつなぐ
    rd = LED_FLOOR_RED;
    by = LED_FLOOR_BRIDGE_Y;
    xr = tg[0][0] - tg[2];
    translate([rd[0][0], by[0], fz[0]]) cube([xr - rd[0][0], by[1] - by[0], fz[1] - fz[0]]);
    translate([rd[0][0], rd[1], fz[0]]) cube([rd[0][1] - rd[0][0], by[1] - rd[1], fz[1] - fz[0]]);
    translate([fx[0], fy[1] - 0.5, fz[0]]) cube([xr - fx[0], by[1] - fy[1] + 0.5, fz[1] - fz[0]]);
    a = atan2(tongue_dz, fy[1] - tg[1]);
    translate([0, tg[1], fz[0]]) rotate([-a, 0, 0]) translate([0, -tg[1], -fz[0]]) led_floor_tongue();
}

if (PART == "floor") translate([0, 0, -LED_FLOOR_Z[0]]) led_floor();
else if (PART != "none") assert(false, str("PART が不明: ", PART));
