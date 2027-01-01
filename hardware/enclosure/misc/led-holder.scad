// LED の押さえの部品（#829 作業リスト4 の B。二重の筒の形）。寸法はこの file の下の値（胴の値は ../params.scad）。
// 組（赤・白）ごとに、胴の前の壁の筒の外へはまる指3本（外の筒）と、LED の胴の後ろ（白）に嵌まる穴・つば（赤）が通る穴を持つ
// 内の筒と、裏の板を持つ。穴の後ろの端の輪は後ろへの止め。2組は、裏の板の上から前へ伸びる細い橋（コの字）でつなぐ。
// LED の脚は、輪と裏の板の穴を通す。
// 座標は胴の内側（../params.scad。y は前の壁の内側から後ろが正）。刷るときは裏の板の後ろの面を下にする（筒の軸が縦）。
//
// 指の先の内の面は、胴の筒にかぶる長さ（LED_CLIP_LIP_L）だけ厚くする。かぶる所の内の径は LIP_D（LED_CLIP_LIP_D の段。今は 7.0 の1つ）。
//
// 出力（README の「出力」）：
//   openscad -D 'PART="holder"' -o led-holder.stl led-holder.scad
include <../params.scad>

// LED の受けの中のずれ（LED の中心が受けの中心から片側へ動ける量）：刷った殻の白の筒と手元の LED を、試しの部品の
// 目盛りで読んだ値（#829 の issuecomment-7484703211・7484810876、2026-12-07。J 58・R 83・I 52・K 51）。受けの径 − LED の径が
// 0.6 より大きく 0.9 より小さい。赤の筒は白と同じ寸法・同じ板とみなした［仮定］。受けの奥の約 1.0 と LED の傾きは読んでいない。
// 押さえの部品の輪の穴と脚の空きの確かめ（LED_CLIP_LEG_GAP の注釈）で、LED の片寄りとして使う。両端メスの筒の下の端（LED_HOUSING_BOTTOM）は、
// 赤の筒を読んでいないので、資料の値から出した 0.6 のまま（弱めない）
LED_SEAT_PLAY = [0.3, 0.45]; // [実測] 片側のずれの [下の端, 上の端]

// --- LED の押さえの部品（作業リスト4 の B。二重の筒の形。判断：TL、2026-12-08） ---------------------------
// 二重の筒（外の筒が前の壁の筒にはまり、内の筒が LED に嵌まる）を2組つないだ1つの部品。形は TL の判断（2026-12-08）で次のとおりにした。
// - 外の筒：胴の前の壁の筒（LED の受け。外の径 2 × led_sleeve_r()、長さ LED_SLEEVE_L）の外に、縦の切り込みで分けた指3本ではまる。
//   指は自由なときの内の径が筒の外より細く、はめると外へたわみ、その力の摩擦で部品を留める（割らない筒は、締まりの力が
//   印刷で揃えられない差で大きく変わるので採らない）。組の位置は、指の先が前の壁に当たるまで押して決める。
// - 内の筒：白は LED の胴の後ろに、穴の嵌まりではまって留める（判断：TL、2026-12-08）。白の穴の設計の径は、
//   試しの部品の穴 52 と同じ 5.2（試しの板と同じく、穴の軸を縦にして刷る）。赤の穴（LED_CLIP_BORE_RED）はつばより太く、
//   つばを締めない。赤は後ろの輪と前の窓の縁の間で留める（判断：TL、2026-12-12）。穴の後ろの端の輪（内の径 LED_CLIP_RING_ID）は、LED の後ろの面の位置の幅の上の端より
//   後ろにあり、後ろへの止めだけを持つ。脚は輪と裏の板の穴（同じ径）を通る。
// - 裏の板：組ごとの丸い板（隣の組の側を平らに切る）。2組は細い橋（LED_CLIP_BRIDGE）でつなぎ、2つの胴の筒の間隔の
//   ずれを橋のたわみで受ける。柱・ばね・差し板・前の爪は使わない。ねじ・テープ・接着も使わない。
// LED の脚は切らず曲げず、横（x）に並べてまっすぐ後ろへ出し、部品の穴を通してから、手持ちの両端メスの線を脚に差す。
// 両端メスの他端に両端オスの線を差し、両端オスの他端を B1 の L1・−1・L6・−6 へ差す。線とつなぎ目は胴の中で垂らす。
// 内の筒の嵌まりの出所：試しの部品の結果（#829 の issuecomment-7484703211・7484810876。名目 5.0 の LED の胴が穴 52 を通り、
// 穴 51 を通らない）と、白の LED が試しの部品の穴の嵌まりで十分に留まった所有者の観察（issuecomment-7486757124）
// ［仮定：留まったのは穴 52］。嵌まりの保持の力は数で示していない。赤の保持は、所有者の確かめ（窓から見え、指で軽く引いても
// 抜けない）で受ける。
LED_LEG_PITCH = 2.54;  // [一般値] LED の脚の間隔
LED_LEG_D = 0.6;       // [一般値] LED の脚の太さ
// 脚の長さ：赤は 26.0 MIN（[資料] https://akizukidenshi.com/goodsaffix/OSHR5161A-QR.pdf、sha256 7a10981a…）。
// 白は資料から取れない（https://akizukidenshi.com/goodsaffix/OSPW5111B-QR.pdf の図の文字が読めない）。
// 形の確かめは、長さが分からない白にも当てるため、15〜30 の幅で行う。
LED_LEG_L_RANGE = [15, 30]; // [一般値] 確かめる脚の長さの幅
LED_JUMPER_W = 2.54;   // [一般値] 両端メス・両端オスの端の筒の太さ（角）
LED_JUMPER_L = 14;     // [一般値] 端の筒の長さ。つなぎ目（メスとオスを突き合わせた）は 2 × 14
LED_JUMPER_IN = 6;     // [一般値] 脚がメスの筒に差さる深さ
LED_JUMPER_WIRE_D = 1.5; // [一般値] 両端メス・両端オスの線の太さ
// LED の後ろの面の位置の幅（前の壁の内側の面から）。白の長さは記録に無く、赤と同じとみなす（params.scad の LED_BODY_BACK と同じ）。
// 短い側：窓の縁が印刷で薄く、LED が短く、頭が窓へ入り込み切った値。長い側：窓の縁が印刷で厚く、LED が長い値。
LED_BACK_RANGE = [-WALL + LED_FRONT_SKIN - LED_PRINT_ALLOW + LED_RED_LEN - LED_TOL - LED_DOME_IN_WINDOW,
                  -WALL + LED_FRONT_SKIN + LED_PRINT_ALLOW + LED_RED_LEN + LED_TOL]; // [計算] 5.5〜7.9

// PLA の値と、位置のずれ
LED_HOLD_E = 3500;      // [一般値] PLA の弾性率（MPa）
LED_HOLD_EPS = 0.02;    // [選択] 指の根元に許すひずみ（判断：TL、2026-12-11）。現物で確かめた値ではない（7.6 の指の根元のひずみは、g の見込みで約 0.005）。筒の軸を縦にして刷るので、指は層をはがす向きに曲がる
LED_GRAV = 9.81e-3;     // [一般値] 1 g の重さ（N）
LED_WIRE_MASS = 8;      // [一般値] 部品に掛かる線の重さの見込み（g）。両端メス4本と両端オス4本を1本 約1 g とみなし、全部が掛かるとした。量っていない
LED_MASS = 0.3;         // [一般値] LED 1本の重さ（g）。量っていない
LED_JUMPER_MASS = 0.15; // [一般値] 両端メスの筒1つの重さ（g）。量っていない
LED_PLA_DENSITY = 1.24e-3; // [一般値] g/mm³
LED_CLIP_VOL = 1500;    // [計算] led-holder.stl の体積（約 1416 mm³）を切り上げた値（下の assert は、この値の重さで数える）
LED_CLIP_MU = [0.2, 0.4]; // [一般値] PLA と PLA の摩擦係数の [低い側, 高い側]
LED_HAND_PUSH = 20;     // [一般値] 指で押し込める力の目安（N）
LED_CLIP_POS_TOL = 2 * LED_PRINT_ALLOW; // [一般値] 部品の2つの面の間の印刷のずれ（前の形の LED_HOLD_POS_TOL[1] と同じ）

// 押さえの部品（led-holder.scad）。x は胴の内側の左から、y は前の壁の内側から（後ろが正）、z は床から。組の中心は LED_X、LED_Z
// 指：組ごとに3本。隣の組へ向く向き（赤は +x、白は −x）を 0° として、LED_CLIP_FINGER_A の向きに、弧 LED_CLIP_FINGER_W の幅で置く
LED_CLIP_FINGER_A = [60, 180, 300]; // [選択] 指の向き（°）。隣の組の向き（0°）を避ける
LED_CLIP_FINGER_W = 38;  // [選択] 指1本の弧の幅（°）。隣の組の指と、外へたわんでも離れる幅
// 指の自由なときの内の径（輪の目盛り）。胴の筒の外は、試しの部品の輪の目盛りで 8.3 以下（R＝83 はきつめに入り、
// 84 は少し緩い。82 は試していないので、下の端 8.2 は見込み。#829 の issuecomment-7484703211）。これに、指と輪の形の違いを含めた刷りの不確かさ ±LED_CLIP_FIT_TOL を足す
LED_SLEEVE_OD_RING = [8.2, 8.3]; // [実測] 胴の筒の外の径（輪の目盛り、2026-12-07）の [下（見込み）, 上]
LED_CLIP_FIT_TOL = 0.1;   // [一般値] 刷りの不確かさ（径。判断：TL、2026-12-08）
LED_CLIP_FINGER_D = 7.6;  // [選択] 指の自由なときの内の径（判断：TL、2026-12-11）
LED_CLIP_FINGER_T = 1.6;  // [選択] 指の肉（半径の向き。ノズル 0.4 の4本分）
// 指の先の内の厚み（判断：TL、2026-12-14）。7.6 の指は、刷った物が少し引くと抜けた（#829 の issuecomment-7683160070）。
// 指の先から LED_CLIP_LIP_L の長さ（胴の筒にかぶる所）だけ、内の面を厚くする。指の外・肉・弧の幅は変えない。
// 刷った指の内の径は設計より太くなる。その量 g は測っていない。7.4・7.2・7.0 の3段を刷って試し、留まった 7.0 の1段を使う（7705331338）
LED_CLIP_FINGER_GROW = [0.6, 0.8]; // [選択] g の幅（判断：TL、2026-12-15）。測っていない。7.8 の指が殻からすぐ外れ（issuecomment-7593265933）、
                                   // 7.6 の指が少し引くと抜けた（7683160070）ことと、胴の筒の外の径（LED_SLEEVE_OD_RING）から見込んだ。
                                   // 下の端 0.6 は推定：かぶる所の内の径 7.4・7.2・7.0 の3段を緩い順に替えて組む手順で、7.0 で留まった
                                   // （7705331338）ので、7.4 と 7.2 は引くと抜けたと読み、7.2 が受け持った g の上の端 0.6 を下の端にした
LED_CLIP_LIP_D = [7.0]; // [選択] かぶる所の内の径の段（led-holder.stl）。7.0 で留まった（7705331338）
LED_CLIP_LIP_G = [[0.55, 0.8]]; // [選択] 段ごとに受け持つ g の範囲。範囲の両端で下の確かめを通す
LED_CLIP_LIP_L = LED_SLEEVE_L - 0.3; // [選択] 2.7。厚くする長さ（指の先から）。内の筒の前の端（LED_CLIP_TUBE_Y）と LED_CLIP_FINGER_GAP 空ける
// 締まり（径）の [最小, 最大]。かぶる所の内の径 d、g のとき
function led_clip_interf(d, g) = [LED_SLEEVE_OD_RING[0] - (d + g) - LED_CLIP_FIT_TOL, LED_SLEEVE_OD_RING[1] - (d + g) + LED_CLIP_FIT_TOL];
// 段 i の締まりの [最小（g が範囲の大きい端）, 最大（g が小さい端）]
function led_clip_lip_interf(i) = [led_clip_interf(LED_CLIP_LIP_D[i], LED_CLIP_LIP_G[i][1])[0], led_clip_interf(LED_CLIP_LIP_D[i], LED_CLIP_LIP_G[i][0])[1]];
LED_CLIP_INTERF_MAX = max([for (i = [0 : len(LED_CLIP_LIP_D) - 1]) led_clip_lip_interf(i)[1]]); // [計算] 0.85。全段の締まりの最大（指の先の出・胴の筒の応力・箱に使う）
LED_CLIP_INTERF_MIN = min([for (i = [0 : len(LED_CLIP_LIP_D) - 1]) led_clip_lip_interf(i)[0]]); // [計算] 0.3。全段の締まりの最小（橋の確かめに使う）
LED_CLIP_LEAD = 1.3;      // [選択] 指の先の内の面取りの長さ（先で内の半径を led_sleeve_r() ＋ 0.3 まで広げ、筒の端に乗り上げさせる）。
                          // 厚くした段でも斜面がゆるく、乗り上げの力が LED_HAND_PUSH 以下になる長さ（下の段ごとの assert）
// 輪：輪の前の面を、LED の後ろの面の位置の幅の上の端（LED_BACK_RANGE[1]）に置く。白は内の筒の穴の嵌まりで留まり、輪は
// 後ろへの止めだけを持つ。赤は穴でつばを締めないので、輪まで後ろへ動ける（下の LED_CLIP_PLAY）
LED_CLIP_RING_Y = LED_BACK_RANGE[1]; // [計算] 7.9。輪の前の面（指の先が前の壁に着いたとき）
LED_CLIP_RING_ID = 4.0;   // [選択] 輪と裏の板の穴の内の径（判断：TL、2026-12-08）
// 内の筒の穴（嵌まり）：前の端 LED_CLIP_TUBE_Y から輪の前の面まで。前の端は胴の筒の後ろの端に名目で着く（指の先と、内の筒の
// 前の端の、先に着くほうで止まる。部品の2つの面の印刷のずれで、指の先は最大 LED_CLIP_POS_TOL 手前で止まりうる）
LED_CLIP_TEST_T = 1.6;    // [選択] 試しの部品の穴の板の設計の厚み。刷った物を測った記録は無い（#829 の作業リスト4 の A の試しの部品）
LED_CLIP_BORE_W = 5.2;    // [選択] 白の穴の設計の径。試しの部品の穴 52 と同じ（判断：TL、2026-12-08）
LED_CLIP_BORE_RED = [6.4]; // [選択] 赤の穴の設計の径。つばの径の上限 6.1 に、縦の穴が細く刷れる分を足した（判断：TL、2026-12-12）
LED_CLIP_TUBE_Y = LED_SLEEVE_L; // [計算] 3.0。内の筒の前の端
LED_CLIP_TUBE_GAP = 0.4;  // [一般値] 内の筒の穴の外の肉の最小（半径）
LED_CLIP_SLOT = 0.4;      // [一般値] 指の横の縁と内の筒の間（周の向き、指の下の半径で）
LED_CLIP_CONE_A = 60;     // [選択] 穴の前の端の面取りの、軸からの角（°）。受けの中で片寄った LED の後ろの端を、穴の中心へ寄せる
LED_CLIP_ROOT_Y = LED_SLEEVE_L + 9; // [選択] 12。指の根元（裏の板の前の面）。根元から当たる所までの長さ Lc は 9.3〜9.6（LED_CLIP_LC）
LED_CLIP_PLATE_T = 1.6;   // [一般値] 裏の板の厚み
LED_CLIP_FLAT = 4.45;     // [選択] 裏の板を、隣の組の側で中心から切る距離（2つの板の間を 2 × (LED_PITCH / 2 − LED_CLIP_FLAT) 空ける）
function led_clip_r_out() = LED_CLIP_FINGER_D / 2 + LED_CLIP_FINGER_T; // [計算] 5.4。指と裏の板の外の半径
// 橋：2つの裏の板の上から、前へ伸びる2本の脚と、前の端で左右を渡す梁（コの字）。脚が x へ曲がって間隔のずれを受ける
LED_CLIP_BRIDGE_X = [[97.0, 97.8], [102.2, 103.0]]; // [選択] 2本の脚の x
LED_CLIP_BRIDGE_Z = [72.4, 74.0]; // [選択] 脚と梁の z（指の上の端より上、ふたの縁より下）
LED_CLIP_BRIDGE_Y = 5.0;  // [選択] 梁の前の端の y（梁の厚みは 0.8）
LED_CLIP_PITCH_TOL = 0.2; // [一般値] 2つの胴の筒と、部品の2つの組の中心の間隔のずれの和（位置のずれ。径のずれではない）

// --- 数の確かめ（判断：TL、2026-12-08 の条件） ---
// 指：根元から当たる所（胴の筒の後ろの端）まで Lc の片持ち。当たる所で半径の向きに δ（締まり / 2）たわむ。
// k = 3·E·I / Lc³、I = 幅 × t³ / 12（幅は弧の長さ）、根元のひずみ ε = 3·t·δ / (2·Lc²)。当たる所は、厚くした所の後ろの端と
// 胴の筒の後ろの端の、前のほう
function led_clip_k(lc) = let(w = (LED_CLIP_FINGER_D / 2 + LED_CLIP_FINGER_T / 2) * LED_CLIP_FINGER_W * PI / 180)
    3 * LED_HOLD_E * w * pow(LED_CLIP_FINGER_T, 3) / 12 / pow(lc, 3);
LED_CLIP_LC = [LED_CLIP_ROOT_Y - min(LED_CLIP_LIP_L, LED_SLEEVE_L),
               LED_CLIP_ROOT_Y - min(LED_CLIP_LIP_L, LED_SLEEVE_L - LED_CLIP_POS_TOL)]; // [計算] Lc の [指の先が壁に着く, 先が 0.6 手前で止まる]。9.3・9.6。
               // 厚くした所の後ろの端の面取り（最大 0.3）で当たる所が前へ寄っても、Lc は 9.3〜9.6 の中にある。押し込みは短い側、保持は長い側で数える
// 受ける力：部品・LED 2本・両端メスの筒4つ・線の全部の重さ（重い側）。その10倍を、組1つの保持で受ける（2組あるが、片方だけで受ける厳しい側）
LED_CLIP_LOAD = (LED_CLIP_VOL * LED_PLA_DENSITY + 2 * LED_MASS + 4 * LED_JUMPER_MASS + LED_WIRE_MASS) * LED_GRAV; // [計算] 約 0.1 N
function led_clip_hold_min(imin) = LED_CLIP_MU[0] * len(LED_CLIP_FINGER_A) * led_clip_k(LED_CLIP_LC[1]) * imin / 2; // 組1つの保持の最小
function led_clip_push_straight(imax) = LED_CLIP_MU[1] * len(LED_CLIP_FINGER_A) * led_clip_k(LED_CLIP_LC[0]) * imax / 2; // 組1つの真っすぐな所の押し込みの最大
// 乗り上げの終わり（面取りの後ろの端が胴の筒の後ろの端に乗る所。Lc = 根元 − LED_CLIP_LEAD）の押し込み：指3本が δ たわみ、
// 斜面（軸からの傾き tanθ = (led_sleeve_r() ＋ 0.3 − d/2) / LED_CLIP_LEAD）のくさびで 3·k·δ·(tanθ + μ)/(1 − μ·tanθ)
function led_clip_push_ramp(d, imax) = let(t = (led_sleeve_r() + 0.3 - d / 2) / LED_CLIP_LEAD, mu = LED_CLIP_MU[1])
    len(LED_CLIP_FINGER_A) * led_clip_k(LED_CLIP_ROOT_Y - LED_CLIP_LEAD) * imax / 2 * (t + mu) / (1 - mu * t);
function led_clip_eps_max(imax) = 3 * LED_CLIP_FINGER_T * (imax / 2) / (2 * pow(LED_CLIP_LC[0], 2)); // 指の根元のひずみの最大
// 段ごとに、受け持つ g の範囲の両端で数える（保持は締まりの最小、押し込み・ひずみは最大）
for (i = [0 : len(LED_CLIP_LIP_D) - 1]) let(f = led_clip_lip_interf(i), d = LED_CLIP_LIP_D[i]) {
    assert(f[0] > 0, str("段 ", d, "：指の締まりの最小が 0 以下：", f[0]));
    assert(led_clip_hold_min(f[0]) >= 10 * LED_CLIP_LOAD, str("段 ", d, "：組1つの保持の最小 ", led_clip_hold_min(f[0]), " N が、受ける力の10倍 ", 10 * LED_CLIP_LOAD, " N より小さい"));
    assert(led_clip_push_straight(f[1]) <= LED_HAND_PUSH, str("段 ", d, "：組1つの真っすぐな所の押し込みの最大 ", led_clip_push_straight(f[1]), " N が、手で押せる目安 ", LED_HAND_PUSH, " N を超える"));
    assert(led_clip_eps_max(f[1]) <= LED_HOLD_EPS, str("段 ", d, "：指の根元のひずみ ", led_clip_eps_max(f[1]), " が ", LED_HOLD_EPS, " を超える"));
    assert(led_clip_push_ramp(d, f[1]) <= LED_HAND_PUSH, str("段 ", d, "：組1つの乗り上げの終わりの押し込み ", led_clip_push_ramp(d, f[1]), " N が、手で押せる目安 ", LED_HAND_PUSH, " N を超える"));
}
// 段の g の範囲が、つながって LED_CLIP_FINGER_GROW を覆う（どの g でも、確かめを通す段が1つ以上ある）
assert(len(LED_CLIP_LIP_G) == len(LED_CLIP_LIP_D) && LED_CLIP_LIP_G[0][0] <= LED_CLIP_FINGER_GROW[0]
       && LED_CLIP_LIP_G[len(LED_CLIP_LIP_G) - 1][1] >= LED_CLIP_FINGER_GROW[1]
       && (len(LED_CLIP_LIP_G) == 1 || len([for (i = [1 : len(LED_CLIP_LIP_G) - 1]) if (LED_CLIP_LIP_G[i][0] > LED_CLIP_LIP_G[i - 1][1]) i]) == 0),
       str("段の g の範囲が、", LED_CLIP_FINGER_GROW, " を切れ目なく覆わない：", LED_CLIP_LIP_G));
// 厚くした所の内の径は、指の内の径より細い
assert(max(LED_CLIP_LIP_D) < LED_CLIP_FINGER_D, "厚くした所の内の径が、指の内の径以上");
// 指が筒にかかる長さ：指の先が最も手前で止まっても、面取りの後ろから筒の後ろの端まで残る
// 厚くした所は、後ろの端の 45° の面取りを除いて数える（いちばん厚い段で短い）
assert(min(LED_CLIP_LIP_L - (LED_CLIP_FINGER_D - min(LED_CLIP_LIP_D)) / 2, LED_SLEEVE_L - LED_CLIP_POS_TOL) - LED_CLIP_LEAD >= 1.0,
       "指の先が手前で止まると、厚くした所が胴の筒にかかる長さが 1.0 より短い");
// 胴の筒の締め付け：指3本の力（締まりの最大）を、筒の後ろの端の輪が受ける。3点の力の輪の、力の掛かる所の曲げ
// M = F·R/2·(3/π − cot(60°))（最大）を、幅 1、肉 LED_SLEEVE_T の断面で受ける応力
LED_SLEEVE_RING_STRESS = let(f = led_clip_k(LED_CLIP_LC[0]) * LED_CLIP_INTERF_MAX / 2, r = LED_SEAT_D / 2 + LED_SLEEVE_T / 2)
    6 * (f * r / 2 * (3 / PI - 1 / tan(60))) / pow(LED_SLEEVE_T, 2); // [計算] MPa
assert(LED_SLEEVE_RING_STRESS <= LED_HOLD_E * LED_HOLD_EPS, str("胴の筒の後ろの端の応力 ", LED_SLEEVE_RING_STRESS, " MPa が大きい"));
// 指の先の外への出の最大：当たる所の δ に、その先（指の先から当たる所までの長さ）の傾き 3δ/(2·Lc) の分を足す
function led_clip_tip_out() = LED_CLIP_INTERF_MAX / 2 * (1 + 3 * min(LED_CLIP_LIP_L, LED_SLEEVE_L) / (2 * LED_CLIP_LC[0])); // [計算] 0.61
// 指と隣の組：指が外へ最大までたわんでも、2組の指と裏の板が離れる
function led_clip_finger_xmax() = (led_clip_r_out() + led_clip_tip_out()) * cos(LED_CLIP_FINGER_A[0] - LED_CLIP_FINGER_W / 2); // [計算] 隣の側の端の x（中心から）
assert(LED_PITCH - 2 * max(led_clip_finger_xmax(), LED_CLIP_FLAT) - 2 * LED_PRINT_ALLOW >= 0.3,
       str("2組の指・裏の板の間が狭い：", LED_PITCH - 2 * max(led_clip_finger_xmax(), LED_CLIP_FLAT) - 2 * LED_PRINT_ALLOW));
// 輪：LED の後ろの面に掛かる幅が、刷りの不確かさ（径 ±LED_CLIP_FIT_TOL）を引いても残る。白は胴の半径の下限、赤はつばの半径の下限
LED_CLIP_RING_LAND = [(LED_D - LED_TOL) / 2 - (LED_CLIP_RING_ID + LED_CLIP_FIT_TOL) / 2,
                      (LED_RED_FLANGE_D - LED_TOL) / 2 - (LED_CLIP_RING_ID + LED_CLIP_FIT_TOL) / 2]; // [計算] [白, 赤]
assert(min(LED_CLIP_RING_LAND) >= 0.3, str("輪が LED の後ろの面に掛かる幅が狭い：", LED_CLIP_RING_LAND));
// 脚：脚（中心から ±LED_LEG_PITCH/2、太さ LED_LEG_D）と穴の縁の空き。穴が刷りで細い側でも残る（名目の位置）。LED が受けの中で
// 片寄る（LED_SEAT_PLAY[1]）と、空きを越えて脚が縁に触れうる（脚は線なので、触れても通る）
LED_CLIP_LEG_GAP = (LED_CLIP_RING_ID - LED_CLIP_FIT_TOL) / 2 - (LED_LEG_PITCH / 2 + LED_LEG_D / 2); // [計算] 0.38
assert(LED_CLIP_LEG_GAP > 0, str("脚が穴の縁に当たる：", LED_CLIP_LEG_GAP));
// 前後の遊び（赤と、白の嵌まりが緩いとき）：指の先が前の壁に着き、LED が短いとき、LED は輪まで後ろへ遊ぶ。遊びの最大は、輪の前の面の後ろの最悪
// （LED_CLIP_RING_Y ＋ LED_CLIP_POS_TOL）から、LED の後ろの面の短い側を引いた量。そのときでも、LED の胴（頭の丸みの付け根）が
// 胴の筒の後ろの端より前に残り（受けから外れない）、頭は窓の縁の後ろにあって窓から見える
LED_CLIP_PLAY = LED_CLIP_RING_Y + LED_CLIP_POS_TOL - LED_BACK_RANGE[0]; // [計算] 約 3.0
LED_CLIP_ROOT_MARGIN = LED_SLEEVE_L - (LED_CLIP_RING_Y + LED_CLIP_POS_TOL - (LED_RED_LEN - LED_TOL - (LED_D + LED_TOL) / 2)); // [計算]
assert(LED_CLIP_ROOT_MARGIN > 0, str("遊びの最大で、LED の胴の付け根が胴の筒の後ろの端を越える：", LED_CLIP_ROOT_MARGIN));
// 橋：2本の脚（長さ = 裏の板の前の面 − 梁の後ろの端）の x への曲がりで、間隔のずれを受ける。2本は梁を介して直列
LED_CLIP_BRIDGE_L = LED_CLIP_ROOT_Y - (LED_CLIP_BRIDGE_Y + 0.8); // [計算] 6.2
LED_CLIP_BRIDGE_K = let(i = (LED_CLIP_BRIDGE_Z[1] - LED_CLIP_BRIDGE_Z[0]) * pow(LED_CLIP_BRIDGE_X[0][1] - LED_CLIP_BRIDGE_X[0][0], 3) / 12)
    3 * LED_HOLD_E * i / pow(LED_CLIP_BRIDGE_L, 3) / 2; // [計算] N/mm（x の向き）
// 間隔のずれを受ける力が、指の横の向きの硬さ（指3本、およそ 1.5 × k）で組を動かす量は、締まりの最小の 1/4 より小さい
assert(LED_CLIP_BRIDGE_K * LED_CLIP_PITCH_TOL / (1.5 * led_clip_k(LED_CLIP_LC[0])) <= LED_CLIP_INTERF_MIN / 2 / 4,
       str("橋が硬く、間隔のずれで組が横へ動く：", LED_CLIP_BRIDGE_K * LED_CLIP_PITCH_TOL / (1.5 * led_clip_k(LED_CLIP_LC[0]))));
// 橋と指：指が外へ最大までたわんでも、指の上の端は橋の下の端より下
assert(LED_Z + led_clip_r_out() + led_clip_tip_out() + LED_PRINT_ALLOW <= LED_CLIP_BRIDGE_Z[0], "指の上の端が橋に近い");

// 内の筒の穴（判断：TL、2026-12-08 の条件）
// 面取り：前の端の半径は、LED の後ろの端の半径の最大（白は胴、赤はつば）に、受けの中のずれ LED_SEAT_PLAY[1] を足す。
// 指の下の内の筒の外の半径を越えない
function led_clip_tube_r() = 3.5; // [選択] 指の下の内の筒の外の半径（指の径から切り離す。判断：TL、2026-12-11）
LED_CLIP_FINGER_GAP = 0.3; // [選択] 指の内の面と、その下の内の筒の外の間（半径）。この隙間で刷った指が、たわんで胴の筒にはまった（#829 の issuecomment-7626771336）
assert(LED_CLIP_FINGER_D / 2 - led_clip_tube_r() >= LED_CLIP_FINGER_GAP - 1e-6, str("指と内の筒の隙間が狭い：", LED_CLIP_FINGER_D / 2 - led_clip_tube_r()));
// 厚くした所（内の半径は内の筒の外より細くなりうる）は、内の筒の前の端より LED_CLIP_FINGER_GAP 前で終わる
assert(LED_CLIP_TUBE_Y - LED_CLIP_LIP_L >= LED_CLIP_FINGER_GAP - 1e-6, str("厚くした所と内の筒の前の端の間が狭い：", LED_CLIP_TUBE_Y - LED_CLIP_LIP_L));
// 赤の穴の外の肉が LED_CLIP_TUBE_GAP より薄くなるときは、指の下の内の筒を、穴の区間（前の端から輪の前の面まで）だけ抜く（窓）。
// 赤はつばを穴で締めず、後ろの輪と前の窓の縁の間で留める。白は穴の締まりで留めるので抜かない
function led_clip_red_window(bore) = led_clip_tube_r() - bore / 2 < LED_CLIP_TUBE_GAP - 1e-6; // [計算] 赤の穴の径 bore で窓を抜くか。6.4 で true
LED_CLIP_BORE_SHRINK = 0.2; // [一般値] 縦の穴が設計より細く刷れる見込み（径）。白の試しの穴 5.2 に名目 5.0 の胴が締まって留まったことから見込んだ
assert(min(LED_CLIP_BORE_RED) > LED_RED_FLANGE_D + LED_TOL + LED_CLIP_BORE_SHRINK + 1e-6,
       str("赤の穴が、つばの径の上限に細く刷れる分を足した値より細い：", min(LED_CLIP_BORE_RED)));
LED_CLIP_ENTRY_R = [(LED_D + LED_TOL) / 2 + LED_SEAT_PLAY[1], (LED_RED_FLANGE_D + LED_TOL) / 2 + LED_SEAT_PLAY[1]]; // [計算] [白, 赤] 3.1・3.5
function led_clip_cone_l(bore, i) = (LED_CLIP_ENTRY_R[i] - bore / 2) / tan(LED_CLIP_CONE_A); // [計算] 面取りの長さ。i は 0 が白、1 が赤
assert(max(LED_CLIP_ENTRY_R) <= led_clip_tube_r(), str("穴の面取りの前の端が、指の下の内の筒の外を越える：", LED_CLIP_ENTRY_R));
assert(led_clip_tube_r() - LED_CLIP_BORE_W / 2 >= LED_CLIP_TUBE_GAP - 1e-6, str("白の、指の下の内の筒の肉が薄い：", led_clip_tube_r() - LED_CLIP_BORE_W / 2));
for (b = LED_CLIP_BORE_RED) assert(led_clip_red_window(b) || led_clip_tube_r() - b / 2 >= LED_CLIP_TUBE_GAP - 1e-6, str("指の下の内の筒の肉が薄い：", led_clip_tube_r() - b / 2));
// 嵌まる長さ（白）：穴の嵌まりの始まりの最悪（内の筒が短く刷れ、指の先が壁に着いたとき）から、LED の後ろの面の短い側まで。
// 試しの板の厚み以上（条件3）
LED_CLIP_FIT_START = LED_CLIP_TUBE_Y + LED_CLIP_POS_TOL + led_clip_cone_l(LED_CLIP_BORE_W, 0); // [計算] 約 3.89
LED_CLIP_FIT_L_W = [LED_BACK_RANGE[0] - LED_CLIP_FIT_START,
                    LED_BACK_RANGE[1] - (LED_CLIP_TUBE_Y + led_clip_cone_l(LED_CLIP_BORE_W, 0))]; // [計算] [最小, 最大] 約 1.61〜4.61
assert(LED_CLIP_FIT_L_W[0] >= LED_CLIP_TEST_T, str("白の嵌まる長さの最小 ", LED_CLIP_FIT_L_W[0], " が、試しの板の厚み ", LED_CLIP_TEST_T, " より短い"));
// 赤：つば（厚み LED_RED_FLANGE_T）が、LED の後ろの面の位置の幅のどこでも、穴の面取りより後ろにある
assert(LED_BACK_RANGE[0] - LED_RED_FLANGE_T >= LED_CLIP_TUBE_Y + LED_CLIP_POS_TOL + led_clip_cone_l(min(LED_CLIP_BORE_RED), 1),
       "赤のつばの前の面が、穴の面取りにかかる");
// 押し込む力の目安：白の嵌まりを滑らせる力は、試しの板の穴を通した力の、長さの比（最大 LED_CLIP_FIT_L_W[1] / LED_CLIP_TEST_T）倍とみなす
LED_CLIP_FIT_MULT = LED_CLIP_FIT_L_W[1] / LED_CLIP_TEST_T; // [計算] 約 2.9
// 輪は LED の後ろの面の上の端より後ろ（後ろへの止めだけ。条件4）
assert(LED_CLIP_RING_Y >= LED_BACK_RANGE[1], "輪が LED の後ろの面の上の端より前にある");

LED_LID_UNDER = [BODY_IN.z - LID_LIP - FIT, BODY_IN.z - LID_LIP + LED_PRINT_ALLOW]; // [計算] ふたの縁の下の端 [低い側, 高い側]
assert(LED_CLIP_BRIDGE_Z[1] + LED_PRINT_ALLOW <= LED_LID_UNDER[0], "橋の上の端が、ふたの差し込む縁に当たる");

// 両端メスの筒の下の端と、J8・W1 の線の曲げの上の端（判断：TL、2026-12-06）。筒は赤の下で J8 の曲げの箱と上から見て重なりうる。
// 筒の下の端：名目（LED_Z − 筒の太さの半分）から、受けの中での LED の垂れ 0.6（受けの半径 2.95 − LED の半径の下限 2.35）、
// 受けの位置の印刷 0.3、脚の太さ 0.05、筒の寸法 0.05、筒の中での脚の片寄り 0.25 を引いた最悪（[一般値]）。
// LED が受けの中で傾いて筒が後ろで下がる分は入れていない（押さえの部品の内の筒の穴が LED の後ろの端を筒の軸へ寄せるとみなした。確かめていない）
LED_HOUSING_BOTTOM = LED_Z - LED_JUMPER_W / 2 - (LED_SEAT_D / 2 - (LED_D - LED_TOL) / 2) - LED_PRINT_ALLOW - 0.05 - 0.05 - 0.25; // [計算] 63.48
// 筒の垂れ：線の重さで脚がたわみ、筒の後ろの端が下がる（[計算]。脚 ∅LED_LEG_D、長さ 30、銅の E 110 GPa の柔らかい側、筒 0.15 g と
// 線 1 g を全部脚が持つ最悪で約 0.3。値は [一般値] で、量っていない）
LED_HOUSING_SAG = 0.3; // [計算]
LED_J8_BOARD_TOL = 0.8; // [一般値] 基板の高さのばらつき（線の曲げの上の端を上げる向き）
assert(LED_HOUSING_BOTTOM - LED_HOUSING_SAG - (J8_BEND_TOP + LED_J8_BOARD_TOL) >= 0,
       str("両端メスの筒の下の端が、J8・W1 の線の曲げに近い：", LED_HOUSING_BOTTOM - LED_HOUSING_SAG - (J8_BEND_TOP + LED_J8_BOARD_TOL)));

// 両端メスの筒は、裏の板の後ろの面より後ろ（脚 15 以上から差し込みの深さを引いた所）
assert(LED_BACK_RANGE[0] + LED_LEG_L_RANGE[0] - LED_JUMPER_IN >= LED_CLIP_ROOT_Y + LED_CLIP_POS_TOL + LED_CLIP_PLATE_T,
       "両端メスの筒が、裏の板の後ろの面より前に来る（脚が板を抜けた後に、差さる長さが残らない）");


PART = "holder";
RED_BORE = 6.4;  // 赤の穴の設計の径。LED_CLIP_BORE_RED のどれか
LIP_D = 7.0;     // 指の先のかぶる所の内の径。LED_CLIP_LIP_D の段
$fn = 96;
assert(abs(round(RED_BORE * 10) - RED_BORE * 10) < 1e-6 && (led_clip_red_window(RED_BORE) || RED_BORE / 2 <= led_clip_tube_r() - LED_CLIP_TUBE_GAP + 1e-6),
       str("RED_BORE が 0.1 刻みでないか、指の下の内の筒の肉が薄くなる：", RED_BORE));
assert(len([for (b = LED_CLIP_BORE_RED) if (abs(b - RED_BORE) < 1e-6) b]) == 1, str("RED_BORE が LED_CLIP_BORE_RED に無い：", RED_BORE));
assert(len([for (d = LED_CLIP_LIP_D) if (abs(d - LIP_D) < 1e-6) d]) == 1, str("LIP_D が LED_CLIP_LIP_D に無い：", LIP_D));

// 扇の柱：x-z の面で、角 ac を中心に ±w/2、y が y0〜y1
module led_clip_wedge(ac, w, y0, y1, r) {
    rotate([0, -ac, 0]) rotate([-90, 0, 0]) translate([0, 0, y0])
        linear_extrude(y1 - y0) polygon([[0, 0], for (t = [-w / 2 : w / 8 : w / 2]) [r * cos(t), r * sin(t)]]);
}

// 組1つ。lx は中心の x、s は隣の組の向き（赤は +1、白は −1）
module led_clip_unit(lx, s) {
    ro = led_clip_r_out();
    rf = LED_CLIP_FINGER_D / 2;
    y0 = LED_CLIP_ROOT_Y;
    translate([lx, 0, LED_Z]) {
        // 指3本（y 0〜根元）。内の面は、先から LED_CLIP_LIP_L までは LIP_D / 2（後ろの端は 45° で rf へ）、その後ろは rf。
        // 先の内側は面取り（led_sleeve_r() ＋ 0.3 から、LED_CLIP_LEAD の長さで LIP_D / 2 へ）
        rl = LIP_D / 2;
        for (a = LED_CLIP_FINGER_A) {
            ac = (s > 0 ? 0 : 180) + (s > 0 ? a : -a);
            intersection() {
                difference() {
                    rotate([-90, 0, 0]) cylinder(r = ro, h = y0 + 0.01);
                    rotate([-90, 0, 0]) translate([0, 0, LED_CLIP_LIP_L]) cylinder(r = rf, h = y0 - LED_CLIP_LIP_L + 0.1);
                    // 厚くした所の後ろの端は 45° の面取り（刷る向きで、内へ張り出す段を作らない）
                    rotate([-90, 0, 0]) translate([0, 0, -0.01]) cylinder(r = rl, h = LED_CLIP_LIP_L - (rf - rl) + 0.02);
                    rotate([-90, 0, 0]) translate([0, 0, LED_CLIP_LIP_L - (rf - rl)]) cylinder(r1 = rl, r2 = rf, h = rf - rl + 0.01);
                    rotate([-90, 0, 0]) translate([0, 0, -0.01]) cylinder(r1 = led_sleeve_r() + 0.3, r2 = rl, h = LED_CLIP_LEAD + 0.01);
                }
                led_clip_wedge(ac, LED_CLIP_FINGER_W, -1, y0 + 1, 2 * ro);  // 弧の幅の扇
            }
        }
        // 内の筒（前の端 LED_CLIP_TUBE_Y から根元まで）。外は指の外の半径まで埋め、指の下と横だけ空ける（指が外へたわめる）。
        // 穴（嵌まり）は前の端から輪の前の面まで、前の端に面取り。輪から後ろは輪の穴（LED_CLIP_RING_ID）
        bore = s > 0 ? RED_BORE : LED_CLIP_BORE_W;
        er = LED_CLIP_ENTRY_R[s > 0 ? 1 : 0];
        tr = led_clip_tube_r();
        sa = LED_CLIP_SLOT / tr * 180 / PI;
        difference() {
            intersection() {
                translate([0, LED_CLIP_TUBE_Y, 0]) rotate([-90, 0, 0]) cylinder(r = ro, h = y0 - LED_CLIP_TUBE_Y + 0.01);
                translate([0, 0, 0]) rotate([-90, 0, 0])
                    translate([s > 0 ? -ro - 1 : -LED_CLIP_FLAT, -ro - 1, -1]) cube([ro + 1 + LED_CLIP_FLAT, 2 * ro + 2, y0 + 2]);
            }
            for (a = LED_CLIP_FINGER_A) {
                ac = (s > 0 ? 0 : 180) + (s > 0 ? a : -a);
                difference() {
                    led_clip_wedge(ac, LED_CLIP_FINGER_W + 2 * sa, LED_CLIP_TUBE_Y - 1, y0, 2 * ro);
                    // 赤で led_clip_red_window(RED_BORE) のときは、穴の区間（輪の前の面より前）の指の下を抜く（窓）
                    yw = (s > 0 && led_clip_red_window(RED_BORE)) ? LED_CLIP_RING_Y : LED_CLIP_TUBE_Y - 2;
                    translate([0, yw, 0]) rotate([-90, 0, 0]) cylinder(r = tr, h = y0 - yw + 1);
                }
            }
            translate([0, LED_CLIP_TUBE_Y - 0.01, 0]) rotate([-90, 0, 0]) cylinder(d = bore, h = LED_CLIP_RING_Y - LED_CLIP_TUBE_Y + 0.01);
            translate([0, LED_CLIP_TUBE_Y - 0.01, 0]) rotate([-90, 0, 0])
                cylinder(r1 = er, r2 = bore / 2, h = led_clip_cone_l(bore, s > 0 ? 1 : 0) + 0.01);
            translate([0, LED_CLIP_TUBE_Y - 1, 0]) rotate([-90, 0, 0]) cylinder(d = LED_CLIP_RING_ID, h = y0 - LED_CLIP_TUBE_Y + 2);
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
