// DeskCat の 3D プリントの筐体の寸法（#829）。寸法はこの file だけに置く。
//
// 単位は mm。各値の行に、出所か状態を書く。
//   [資料]   メーカー資料の値（製品の袋の表示を含む）。出所は #829 の issuecomment-7249527544 の表か、
//            その行のコメントに書く。
//   [正本]   docs/hardware/enclosure-and-neck.md の「物理的な完成形」が決めた値。
//   [計算]   資料の値から出した値。式を書く。現物では測っていない。
//   [一般値] 3D プリントで慣行として使う値。安全要件の5項目に効かない。
//            現物に当てて直す（#829 の作業リストの3・4）。
//   [選択]   正本が決めていない所で、このモデルが選んだ値。理由を書く。
//   [測定]   現物を測った値。測った人、日、記録の経路を書く。
//   [一般値＋余裕] 測らないと決めた値。一般値に余裕を足し、作業リストの3の当て合わせで確かめる。
//   TBD      資料にも測定にも無い値。undef にする。
//
// TBD の値は undef のままにする。値を思い出して入れない（AGENTS.md の「推測禁止」）。
// 印刷用の出力は、TBD が1つでも残ると need() の assert で止まる。
// 形を見るだけのときは -D ALLOW_TBD=true を渡す。そのとき TBD に依る形
// （穴、ボス、隙間）は描かず、代わりの数字も使わない（echo で名前を出す）。

ALLOW_TBD = false;

// TBD を使う所はこれを通す。値があれば返す。無ければ、ALLOW_TBD のときは undef を返し
// （呼んだ側が形を描かない）、そうでなければ止める。
function need(v, name) =
    !is_undef(v) ? v
    : ALLOW_TBD ? echo(str("TBD のため描かない: ", name)) undef
    : assert(false, str("TBD のままでは印刷用の出力を作れない: ", name));

// ---------------------------------------------------------------------------
// 座標：胴の内側の、前・左・床の角を原点にする。x＝幅（前から見て左→右）、
// y＝奥行き（前→後ろ）、z＝高さ（床→ふた）。左右は前から見たときの左右（正本）。
// ---------------------------------------------------------------------------

// --- 印刷できる大きさ（Bambu Lab A1 mini） --------------------------------
// [資料] Bambu Studio の printer profile の printable_area と printable_height。
// slicer の設定値で、公式の仕様の数字は TBD（#829）。食い違ったら小さいほうを使う。
BED = [180, 180, 180];

// --- 印刷の一般値 -----------------------------------------------------------
WALL       = 2.4;   // [一般値] 壁の厚み（壁の線の数は README の「印刷のしかた」）
FLOOR      = 2.4;   // [一般値] 床とふたの厚み
FIT        = 0.3;   // [一般値] はめ合いの片側の隙間（後ろの壁、ふた）
BOARD_GAP  = 0.5;   // [一般値] 基板の外形の周りの逃げ（片側）
GUIDE_T    = 1.2;   // [一般値] 基板の位置決めの L 字の縁の厚み
// 胴の外の角と縁の丸め（作業リストの8の(1)）。上（ふた）と後ろ（後ろの壁）の縁は、差し込むため丸めない。
CORNER_R   = 4;     // [選択] 前の2つの縦の角の丸め。頭の前の面の縁（HEAD_FRONT_R）にそろえる
EDGE_R_FRONT = 4;   // [選択] 前の面の下の縁の丸め。同上
EDGE_R_SIDE  = 10;  // [選択] 左右の面の下の縁の丸め。頭の前から見た角（HEAD_R）にそろえる
// 外だけを丸めると、丸めが WALL より深い所で壁を突き抜ける（半径 R の外の丸めと内側の直角の角の間の
// 厚みは R − √2 (R − WALL)）。下の縁は、内側の角に外と同じ中心の丸みの肉（半径 R − WALL）を足して厚みを保つ
// （body.scad の inner_fill）。前の縦の角は、内側の形（inner_plan）を同じ中心で丸めて保つ。
assert(EDGE_R_FRONT >= WALL && EDGE_R_SIDE >= WALL && FLOOR == WALL,
       "下の縁の丸めの内側の肉は、半径が WALL 以上で、床と壁が同じ厚みのときだけ厚みを保つ");
// 後ろの2つの角は、壁の厚みだけで丸め、内側を直角にする。後ろの壁の差し込みの縁を、左右の壁に
// 沿ったまっすぐな脚にして、後ろの壁の板に接するまで伸ばすため（内側が丸いと、板から離れるか壁に食い込む）。
CORNER_R_REAR = WALL; // [選択]
assert(CORNER_R_REAR <= WALL, "CORNER_R_REAR が WALL を超えると、胴の内側の後ろの角が丸くなり、後ろの壁の差し込みの縁の脚が壁に食い込む");
TAPE_RECESS = 0.0;  // [選択] 両面テープの面の掘り込み。平らな面に貼る（#829 の本文）

// --- 胴の内側 ---------------------------------------------------------------
// 内側 128 × 150 × 80（版9。奥行きの長い形にし、頭を前寄りに置く）。2026-12-01 に所有者が作業セッション C の
// 確認の画面で承認した（範囲：版9 の外見の3点で作業リストの7・8を作り直すこと）。前の正本の値 130 × 120 × 55
// （発泡スチロールの箱から来た寸法）を置き換える。幅は、中の物を並べて収まる値として TL と決めた（判断：TL）。
BODY_IN = [128, 150, 80];
BODY_OUT = [BODY_IN.x + 2 * WALL, BODY_IN.y + 2 * WALL, BODY_IN.z + FLOOR + FLOOR]; // [計算]

// --- サーボ（SERVO-01、SG90） -----------------------------------------------
// [資料] TowerPro 公式の寸法表。記号の読みは #34 の issuecomment-6172627887。
SG90_A = 30.3; // 底から出力軸の先まで
SG90_B = 22.7; // 本体の長さ（取付耳を除く）
SG90_C = 27;   // 底から本体の上面まで
SG90_D = 12.2; // 幅
SG90_E = 32.3; // 取付耳を含む全長
SG90_F = 17;   // 底から取付耳の面の下まで
SG90_EAR_REACH   = (SG90_E - SG90_B) / 2; // [計算] 4.8。耳の出っ張り
SG90_SHAFT_ABOVE_EAR = SG90_A - SG90_F;   // [計算] 13.3。耳の面から軸の先まで
SG90_BODY_ABOVE_EAR  = SG90_C - SG90_F;   // [計算] 10。耳の面から本体の上面まで
// 出力軸は本体の長さの向きで片側に寄る。寄りの量は資料に無い。
// 最初の印刷は、ずれを 0 とみなし、本体の中心を軸の位置（SERVO_AXIS）に置く。本体の長さは奥行き（前後）の
// 向きに置くので、軸は前後にだけ外れ、左右は揃う。外れた量は作業リストの3で見て、
// 作業リストの4でふたの切り抜きと下穴を動かす。測らない（PM のセッションの判断。TL のセッションが同意した）。
SG90_SHAFT_OFFSET = 0;      // [選択] 本体の長さの中心から軸の中心まで。作業リストの3で確かめる
SG90_EAR_HOLE_PITCH = 28;   // [測定] 所有者が 2026-11-29 に測った（PM の記録、TL の中継。道具の申告なし）。穴は本体の中心に対して対称とみなす（選択）
// 下穴は小さく開け、付属のねじに合わせて手で広げる（小さいほうへ外すと、広げれば足りる）。
SG90_EAR_PILOT_D = 1.5;  // [一般値＋余裕] ふたの下穴の径。作業リストの3の当て合わせで確かめる
// servo の軸は、胴の幅の真ん中で、前の壁の内側から 30（頭を前寄りに置く。作業リストの9の見比べの値。
// 版9 の外見として 2026-12-01 に所有者が承認した）。前の正本「胴の幅と奥行きの真ん中」を置き換える。
// 頭が胴・線に当たる位置は、assembly.scad で出し直し、作業リストの3で現物で確かめる。
SERVO_AXIS = [BODY_IN.x / 2, 30]; // [選択]
SERVO_BOTTOM_CLEAR = 2; // [一般値] servo の本体の底と ESP32 の上の隙間。servo の本体は動かない
// 十字形ホーン（#34 で選んだ）。頭の底の下面に十字の受けを掘り、腕を入れて回り止めにする。
// 受けの4本の腕は、どれも長い腕の長さで掘る（短い腕は、その中に収まる）。
HORN_ARM_LONG = 18.5;    // [測定] 所有者が 2026-11-29 に測った（PM の記録、TL の中継。道具の申告なし）。中心から、いちばん長い腕の先まで
HORN_ARM_W    = 7;       // [一般値＋余裕] 受けの溝の幅。作業リストの3の当て合わせで確かめる（狭ければ作り直す）
HORN_RECESS   = 1.0;     // [選択] 受けの深さ。腕の厚み（測っていない）より浅くし、頭の底を腕の下の面より上に保つ。浅いほど首の隙間が広い
HORN_CENTER_HOLE_D = 8;  // [一般値＋余裕] 頭の底の中心の穴。ホーンの中心のねじの頭を逃がし、ドライバーを通す
// ホーンを頭へねじで留めるかは、作業リストの3で現物の腕の穴の位置を見てから決める。
// それまでは十字の受けで回り止めにし、頭は自重でホーンに載る。

// --- 首（頭と胴の隙間） -----------------------------------------------------
// 頭の底と胴のふたの隙間は、首を振ったときに頭が胴に当たるか（持続的拘束、
// 安全要件の5項目）に効く。
// 頭の底の下面は、ホーンの上面から受けの深さ（HORN_RECESS）だけ下にある。
// ホーンの上面は、軸の先より下へは来ない（ホーンは軸の先にかぶさる）。そこで隙間の
// 下限を、耳の面から軸の先まで（SG90_SHAFT_ABOVE_EAR、寸法表からの計算値 13.3）
// − 受けの深さ、とする。
// **計算値＋余裕であり、測っていない。当たる位置は作業リストの3で確かめる。**
// ホーンは軸に押し込んでいない（これまでの記録のとおり）。
function neck_gap() = SG90_SHAFT_ABOVE_EAR - HORN_RECESS; // [計算] 12.3

// --- 胴の中の配置（版9。2026-12-01） ----------------------------------------
// 中の配置は、機能と外見に効かない所として TL と決めた（判断：TL、2026-12-01）。承認：所有者、2026-12-01、作業セッション C。
// 範囲：#829 の筐体の中の配置のうち、機能と外見に効かないものを TL の判断で決めること。
// どの板も床に寝かせ、板どうしに高さの差を付けない（板どうしの線の束が固いため）。
// 端子の位置は、所有者の示した机の上の写真（2026-12-01）から C が読み取った。**測定ではない**（誤差は ±5 くらい）。
// 上から見た大きさは [x, y] で書く（_PLAN）。位置（_POS）は、上から見た左前の角。
B1_SIZE = [81.28, 50.8, 8.5];   // [資料] 秋月の製品ページ。EIC-3901 [長い辺, 短い辺, 高さ]
BB601_SIZE = [45, 34.5, 8.5];   // [資料] 秋月の製品ページ。BB-601 [長い辺, 短い辺, 高さ]
// B1（ESP32 を挿す大きい板）：長い辺を前後に、ESP32 の USB の端を後ろに向ける。
// 左の壁から EDGE_R_SIDE − WALL（7.6）離す。横の下の縁の丸めの内側の肉の上に板を載せない（板が傾く）ため。
B1_PLAN = [B1_SIZE.y, B1_SIZE.x];
B1_POS  = [EDGE_R_SIDE - WALL, 2];  // [選択]
// ESP32 の USB のプラグと、その先で線を曲げる空き。B1 の後ろの端から後ろへ取る。
USB_PLUG_X = [9.8, 21.8];  // [選択] B1 の左の端からの範囲。写真で読んだ差し口の位置に、プラグの太さを見込んだ
USB_PLUG_L = 22;           // プラグの長さ。写真の読み取り（測定ではない）
USB_BEND   = 15;           // [選択] プラグの先で線を曲げる空き（線はまっすぐのまま挿す）
USB_SPACE = [[B1_POS.x + USB_PLUG_X[0], B1_POS.x + USB_PLUG_X[1]],
             [B1_POS.y + B1_PLAN.y, B1_POS.y + B1_PLAN.y + USB_PLUG_L + USB_BEND]]; // [計算] [x の範囲, y の範囲]
// 前の正本の表（B1 の行）は USB の向きに「約 28」を空けるとしていた。今の形は、プラグの先へ 37 を空ける
// （USB_PLUG_L + USB_BEND）。差は作業リストの3で、線を挿して確かめる。
// B2（LCD の板。BB-601）：頭の下に置き、LCD の線を短くする。長い辺を前後に。
B2_PLAN = [BB601_SIZE.y, BB601_SIZE.x];
B2_POS  = [69.9, 2];       // [選択]
// B3（センサの板。BB-601）：床に寝かせ、温湿度センサ（ENV-01）を左（x の小さい側）へ出す。長い辺を前後に。
// ENV-01 を ESP32 の USB の空きから 9 以上、Pi から 40 以上離す（判断：TL）。
B3_PLAN = [BB601_SIZE.y, BB601_SIZE.x];
B3_POS  = [48.6, 98];      // [選択] 電源の線（J5）は、B3 の右と Pi の間で立ち上がる（NOTCH_X。判断：TL、2026-12-01）
// 板どうしの線は、W の字に曲げて、板の面から WIRE_TOP までに収める（出所は所有者が示した値で、2026-12-01、作業セッション C。線の長さからは出していない）。
WIRE_TOP = 58.5;           // [選択] 床から線の束の上の端まで（板の高さ 8.5 ＋ 50）
// 板どうしの束は、ESP32 の真ん中の上をまたがせ、USB の端のボタン（EN・BOOT）の上は通さない（束の重さで
// EN が押されるとリセットになる）。組み立ての注意として README に書く。

// LED 2本（白 LED-COMM-01 OSPW5111B-QR、赤 LED-REACT-01 OSHR5161A-QR）。胴の前の壁から見せる
// （docs/hardware/led-514-demo.md の「筐体から見える」。位置を前の壁にすることは、2026-11-29 に所有者が
// 選んだ（TL のセッションの確認の画面、TL の中継））。
// 外形は、メーカーの datasheet の Outline Dimension の図（秋月の掲載の写し）。
//   白：https://akizukidenshi.com/goodsaffix/OSPW5111B-QR.pdf（VER A.0）。∅5.0、つばが無い（Without Edge）、公差 ±0.25
//   赤：https://akizukidenshi.com/goodsaffix/OSHR5161A-QR.pdf。∅5.0、つば ∅5.8・厚み 1.0、頭の先からつばの下まで 8.7、公差 ±0.3
// 前の壁は貫かず、外の面から LED_WINDOW_D の穴で頭（ドーム）を見せる。内側から LED の太さの受けを掘り、
// 壁の内側の面に筒を立てて LED を差し込む。つばの無い白も、窓の縁で止まる。赤のつばは受けより太くなりうるので
// （最大 6.1）、筒を短くして、つばが筒の後ろの端より後ろに残るようにする（body.scad の check_leds）。
LED_D        = 5.0;   // [資料] 2本とも ∅5.0
LED_TOL      = 0.3;   // [資料] 2本の公差の大きいほう（赤の ±0.3）
LED_RED_LEN  = 8.7;   // [資料] 赤の、頭の先からつばの下の面まで（つばを含む）
LED_RED_FLANGE_D = 5.8; // [資料] 赤のつばの径
LED_RED_FLANGE_T = 1.0; // [資料] 赤のつばの厚み
LED_SEAT_D   = LED_D + LED_TOL + 2 * FIT; // [計算] 5.9。LED の胴の径の上限に、はめ合いの隙間を足した受けの径（つばは入れない）
// LED の受けの中のずれ（LED の中心が受けの中心から片側へ動ける量）：刷った殻の白の筒と手元の LED を、試しの部品の
// 目盛りで読んだ値（#829 の issuecomment-7484703211・7484810876、2026-12-07。J 58・R 83・I 52・K 51）。受けの径 − LED の径が
// 0.6 より大きく 0.9 より小さい。赤の筒は白と同じ寸法・同じ板とみなした［仮定］。受けの奥の約 1.0 と LED の傾きは読んでいない
LED_SEAT_PLAY = [0.3, 0.45]; // [実測] 片側のずれの [下の端, 上の端]。今までの出所の無い見込み（片側 0.9）に代える
LED_WINDOW_D = 3.5;   // [選択] 外から見える窓の径。LED_D より細くして、LED が外へ抜けないようにする。窓の半径を
                      // 頭の丸みの半径（2.35）より十分小さくし、窓が印刷で太くなっても入り込みの深さがほとんど変わらないようにする
LED_FRONT_SKIN = 1.0; // [一般値] 窓の縁として前の壁に残す厚み（LCD_WALL_SKIN_MIN と同じ考え）
LED_SLEEVE_T = GUIDE_T; // [一般値] LED を差し込む筒の壁の厚み
// LED の頭は窓の縁で止まるが、頭の丸みは窓へ入り込み、そのぶん LED は前へ出る。図の頭は円弧で、
// 高さ（約 2.0。図に寸法は無く、図の線から読んだ値）は胴の半径 2.5 より低く、半球より平らに描かれている。
// そこで、胴の径の下限（5.0 − 0.3）の半球とみなし、入り込みを大きい側に取る。**この見なしは図の描き方に
// 拠る仮定で、頭の形の寸法では確かめていない**（作業リストの3で、頭が窓から出る量を見る）。
// 窓は印刷で太くなりうるので、径に LED_PRINT_ALLOW の両側分を足して入り込みを出す。
LED_PRINT_ALLOW = FIT; // [一般値] 印刷した寸法のばらつき（はめ合いの隙間と同じ値）。窓の径（両側）と、
                      // 窓の縁から筒の後ろの端までの2つの面（窓の縁の面、筒の後ろの端）に、それぞれ見込む
LED_WINDOW_D_MAX = LED_WINDOW_D + 2 * LED_PRINT_ALLOW; // [選択]＋[一般値] 4.1。印刷で太くなった窓の径
LED_DOME_IN_WINDOW = (LED_D - LED_TOL) / 2 - sqrt(pow((LED_D - LED_TOL) / 2, 2) - pow(LED_WINDOW_D_MAX / 2, 2)); // [計算] 1.20（上の仮定の上の値）
LED_SLEEVE_L = 3;     // [選択] 筒の長さ（壁の内側の面から）。窓の縁から筒の後ろの端まで 4.4 にする。赤の頭の先から
                      // つばの前の面までの下限 7.1（8.7 − 0.3 − 1.0 − 0.3）から、頭の入り込み 1.20 と印刷の余裕 0.3 × 2 を
                      // 引いた 5.30 より短い（check_leds が確かめ、残りを echo に出す）
// 位置は前の壁の右上に横に並べる（2026-11-30 に所有者が作業セッション C の確認の画面で選んだ）。
LED_PITCH = 10;       // [選択] 窓の中心の間隔。筒の外の径（8.3）に、筒の間の隙間を足した
LED_Z = 66;           // [選択] 窓の中心の高さ（床から）。ふたの差し込む縁より下の、上の端（版9 の図の位置）
// LED の本体と脚が胴の中で占める所（check_layout）。白の長さは記録に無く、赤と同じとみなす（作業リストの3で見る）。
// 窓の縁から後ろへ、本体（頭の入り込みは見込まず長い側）、その後ろに脚と線の曲げの見込みを置く。線が下へ降りる道は
// モデルに入れていない（作業リストの4で決める）。
LED_BODY_BACK = -WALL + LED_FRONT_SKIN + LED_RED_LEN + LED_TOL; // [計算] 約 7.6。前の壁の内側の面から本体の後ろの端まで
LED_LEG_SPACE = 10;   // [一般値] 本体の後ろの、脚と線の曲げの見込み
LED_X = [95, 95 + LED_PITCH]; // [選択] 窓の中心（左の壁の内側から）。前から見て左が赤、右が白（作業リストの8の(5)）。
                      // 版9 の図の位置。右の端は前の角の丸めを避ける
// --- ENV-01 と通気の穴（作業リストの7） ----------------------------------------
// ENV-01（AE-BME280）の外形 [資料] docs/hardware/sensor-datasheet-notes.md の Environmental sensor の節
// （6pin SIP、2.54 mm ピッチ、基板 16 × 10）。**その節は出典に Bosch の datasheet と AE-BME280 の説明書の
// 2つを挙げ、16 × 10 がどちらから来たかを行ごとには書いていない。**現物は測っていない。
ENV_BOARD = [16, 10];   // [資料] 長い辺がピンの並び。本体はピンの列から、短い辺の分だけ板の外へ出るとみなす（厳しい側）
ENV_COLS = [10, 15];    // [資料] 結線表。B3 の a 行の、この列に挿す。B3 の 1 列は後ろの端の側（写真の読み取り）、a 行は左の辺の側
BB_PITCH = 2.54;        // [資料] 同上のピッチ。BB-601 の穴の間隔も同じとみなす
// BB-601 の a 行の穴から板の左の辺まで、1 列の穴から板の後ろの辺までの距離は、記録が無い（TBD）。
// どちらも 0 から ENV_POS_TOL までのどこかとして、ENV-01 の位置に幅を持たせる。
ENV_POS_TOL = 3;        // [一般値] 上の2つの距離の幅。出所は無い。作業リストの3で、現物に当てて確かめる
// 穴の大きさと数は [一般値]。出所は特定の資料ではなく、FDM 印刷で穴を開けるときの慣行（縦の壁の穴は縦に長く、
// 幅を狭くして、上の縁の橋渡しを短くする）。安全の5項目の値ではない。効き目は、作業リストの3で箱を閉じたときと
// 開けたときの温度を比べて確かめる。
VENT_W = 2;             // [一般値] 穴の幅
VENT_PITCH = 4;         // [一般値] 穴の中心の間隔
VENT_EDGE = 1.5;        // [一般値] 穴と、壁・角の丸め・床に貼る板・脚・ふたの縁・ほかの穴との最小の離れ
// 空気は、床（ENV-01 のすぐ前と腹の下）と左の壁の下（ENV-01 の横）から入り、左の壁の上の前と右の壁の上の後ろから出る。
// ENV-01 の真下の床は、左の後ろ足と B3 の板で埋まり、穴を置けない（判断：TL、2026-12-01。脚の形は所有者が承認）。
// ENV-01 がいちばん上流に来る。見た目は左右でそろえ、貫通させない側は外から同じ形の溝にする（判断：TL、2026-12-01）。
// 穴はどれも横長のスリット（幅 VENT_W、長さ VENT_LEN）を VENT_PITCH の間隔で並べた区画にする（版9 の外見）。
VENT_LEN = 30;          // [選択] スリットの長さ（版9 の外見）
VENT_GROOVE_D = 1.6;    // [選択] 貫通させない溝の深さ。壁と床の内側に 0.8 を残す
// 横の区画：[y の前の端, z の下の端, 本数]。上の段は3つ、下の段は1つ（左が貫通、右が溝）。
// 上の段は、前の2つが左だけ貫通（右は溝）、後ろの1つが右だけ貫通（左は溝）。右の前の2つの内側には電源の基板が
// 立つため（判断：TL、2026-12-01）。外から見た並びは左右で同じ。
// 上の段は、ふたの差し込む縁より下の上の端。下の段は、ENV-01 の横で、横の下の縁の丸めの内側の肉より上の下の端。
VENT_SIDE_UP = [[14, 54.5, 5], [58, 54.5, 5], [102, 54.5, 5]]; // [選択]
VENT_SIDE_UP_RIGHT_THRU = [false, false, true];               // [選択] 上の段の各区画で、右を貫通にするか（左はその逆）
function up_blocks(right_thru) = [for (i = [0 : len(VENT_SIDE_UP) - 1]) if (VENT_SIDE_UP_RIGHT_THRU[i] == right_thru) VENT_SIDE_UP[i]];
VENT_SIDE_LOW = [[102, 10, 5]];                                 // [選択] 2026-12-01 に足した（所有者の問い、判断：TL）
// 床の区画：スリットを前後に向けて並べる。左の区画（ENV-01 のすぐ前）は貫通、右は x で左右対称の溝。
// 脚の上には置かない（脚でふさがる）。
VENT_FLOOR_X = [40, 44];             // [選択] スリットの中心（ENV-01 の本体の x の範囲の中。左の後ろ足と B3 の間）
VENT_FLOOR_Y = [86, 99];             // [選択] B1 の後ろの縁から、ENV-01 の本体の前の縁のすぐ前まで
VENT_FLOOR_ENV_GAP = 8;              // [選択] 左の区画の後ろの端から ENV-01 の本体の前の縁までの上限
// 床の真ん中の区画（貫通）：前足と後ろ足の間の、腹の下。板の下を避ける。前と横の脚の間から外気が入る。
VENT_FLOOR_MID_X = [62, 66, 70, 74, 78, 82, 86, 90, 94]; // [選択] スリットの中心（B1 の右と脚の間）
VENT_FLOOR_MID_Y = [51, 82];                     // [選択] B2 の後ろから、B3 と Pi の前まで
// 胴は、床の下に寝かせた脚（LEG_*）の上に載る。脚と脚の間が、床の穴へ外気を通す隙間になる。
// Pi Zero W（SBC-01）[資料] 公式の機械図。右の後ろの床に、長い辺を前後にして寝かせ、ピンは上（判断：TL、2026-12-01。
// 前の正本「右の壁の内側の後ろ寄りに立てる」を置き換える。立てると挿した線が抜けやすいため）。
PI_SIZE = [65, 30];
PI_HOLE_PITCH_LONG  = 58;    // [資料] 長い辺の向きの穴の間隔
PI_HOLE_EDGE        = 3.5;   // [資料] 穴の中心の、端からの距離
PI_HOLE_PITCH_SHORT = PI_SIZE.y - 2 * PI_HOLE_EDGE; // [計算] 23。公式の機械図の3つの寸法（短辺 30、上下の縁から穴の中心まで 3.5）からの計算値。図に 23 の寸法線は無い（PM の読み、TL からの中継）
PI_SCREW            = 2.5;   // [資料] M2.5
// Pi を留めるねじは、なべタッピンねじ 2.3×6（所有者が入手したねじの袋の表示（2026-11-29。PM のセッションの記録、TL のセッションの中継））。図の注記は M2.5 の穴で、
// 2.3 はそこを通る細さとして選ばれた（PM のセッションの判断）。Pi の取付穴に通ることは、
// 2026-11-29 に所有者が現物で確かめた（作業セッション C への申告）。
PI_SCREW_L          = 6;     // [資料] 上の袋の表示
PI_STANDOFF_H       = 6;     // [一般値] 床から基板の裏までの柱の高さ。2.3×6 のタッピンねじが基板を通って柱にかかり、先が柱の穴の深さを超えない長さ
PI_STANDOFF_D       = 5.5;   // [一般値] 柱の外径
PI_H_HEADER         = 10;    // [測定] 所有者が 2026-11-29 に測った（PM の記録、TL の中継。道具の申告なし）。基板の下の面から、ピンヘッダーの上の端まで。上へ出る線は含まない（下限）
PI_WIRE_SPACE       = 25;    // [一般値＋余裕] Pi のヘッダーから出るジャンパー線と、その曲げの分。測らない。作業リストの3で確かめる
PI_SCREW_HOLE_D     = 2.0;   // [一般値＋余裕] 柱の下穴。2.3 のタッピンねじが切り込む太さ。硬すぎれば手で広げる。作業リストの3で確かめる
// Pi の位置。給電の口（PWR）は左（x の小さい側）を向き、y 約 90（写真の読み取り。公式の機械図で確かめる）。
PI_PLAN = [PI_SIZE.y, PI_SIZE.x];
PI_POS  = [96, 79];          // [選択]
// Pi の給電のプラグ（109314。まっすぐのまま）と、その先の線の空き。短絡安全の対象経路で選んだ品なので L 字にしない（TL）。
PI_PLUG_SPACE = [[59, PI_POS.x], [84, 96]]; // [選択] [x の範囲, y の範囲]。プラグの長さは未確認で、実物で合わせる
// 電源の基板（PROTO-02）[資料] hardware-bom.md の 72 × 47.5。右の壁の前寄りに立てる（判断：TL、2026-12-01。
// 前の正本「左の壁の内側に立てる」を置き換える。左の壁の前は B1 が占めるため）。
PROTO02_SIZE = [72, 47.5];
// 基板は、部品面を内側にしたまま壁の面の中で 180° 回して立てる（列1 が後ろ、行1 が上。判断：TL、2026-12-01）。
// J5 の口（列1 の縁）は後ろを向き、後ろの壁の下の切り欠きに近い。J6・J7 の口（行17 の縁）は床を向く。
PROTO02_BEND = 17;           // [一般値] J6・J7 の口から床へ出た線を曲げる空き。CABLE-PI-PWR-01 の外径 3.8（BOM）の約4倍
                             // （動かさない線の曲げ半径の一般の目安）に、外径の半分を足した値。資料の値ではない（plan.md の M6）
PROTO02_POS  = [5, PROTO02_BEND]; // [選択]／[計算] [前の壁の内側から y, 床から z]
// 留め方：右の壁に刷った柱4本に、四隅の取付穴からタッピンねじ 2.6×6 の4本で留める（LCD と同じねじ。判断：TL（2026-12-04）。
// https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/829#issuecomment-7416437079。8本あり、LCD 4本と合わせて足りる：https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/829#issuecomment-7416481384）。
// 溝では支えない（#829 の作業リストの7、判断：TL。2026-11-30 に左の壁で決め、2026-12-01 に右の壁へ移した）。
// 柱の下穴は LCD と同じ LCD_SCREW_HOLE_D。2.5 は LCD のボスで合った結果による。柱は刷る向きが違うので、#405 で基板を作った後に確かめる。
PROTO02_HOLE_PITCH = [66, 41.5]; // [資料] 取付穴の間隔 [長辺, 短辺]。plan.md の`寸法の出所`（秋月の寸法図 p517-dimm.pdf）
// 取付穴は板の中央に対称にあるとみなす（plan.md の A13 と同じ前提）。なので 180° 回しても柱の位置は変わらない。
PROTO02_PCB_T = 1.6;         // [資料] hardware-bom.md の PROTO-02 の行（板厚）
PROTO02_SOLDER_SIDE = 2;     // [一般値] はんだ面の芯線（111641 の導体 0.75）と、はんだの盛りの高さの見込み。測っていない
PROTO02_STANDOFF_H = 6;      // [一般値] 壁から基板の裏までの柱の高さ。ねじ 6 が、基板の厚みを 0 とみなしても柱の底を超えない
PROTO02_STANDOFF_D = 7;      // [一般値] 柱の外径
PROTO02_F1_H = 18.9;         // [資料] F1（MF-R135）の部品面からの高さ B の最大（plan.md の`寸法の出所`）
PROTO02_Q1_H = 20.9;         // [計算] Q1（2SJ334）の部品面から本体の上端までの最大の見込み。座りが未定なので最大で数える（plan.md の M2）
PROTO02_Q1_HOLE = [10, 7];    // [正本] Q1 の真ん中の足（D）の穴（plan.md の部品の表。S (10,8)、D (10,7)、G (10,6)）
PROTO02_Q1_BODY = [4.5, 10];  // [資料] Q1 の本体の厚み（列の向き）と長さ（行の向き）。datasheet の外形（plan.md の`F1 と Q1 の間隔`と図の説明）
PROTO02_PART_H = max(PROTO02_F1_H, PROTO02_Q1_H); // [計算] 20.9。部品面からいちばん高い部品の上端まで
PROTO02_DEPTH = PROTO02_STANDOFF_H + PROTO02_PCB_T + PROTO02_PART_H; // [計算] 28.5。右の壁の内側から部品の先まで
PROTO02_TB_H = 11;           // [選択] 端子台（114217）の部品面からの高さの見込み。口の高さ（plan.md の M4）と合わせて現物で確かめる
PROTO02_TB_DEPTH = PROTO02_STANDOFF_H + PROTO02_PCB_T + PROTO02_TB_H; // [計算] 右の壁の内側から端子台の先まで
// 柱の中心 [y, z]（4本）
PROTO02_MOUNT = [for (dy = [0, PROTO02_HOLE_PITCH.x], dz = [0, PROTO02_HOLE_PITCH.y])
    [PROTO02_POS[0] + (PROTO02_SIZE.x - PROTO02_HOLE_PITCH.x) / 2 + dy, PROTO02_POS[1] + (PROTO02_SIZE.y - PROTO02_HOLE_PITCH.y) / 2 + dz]];

// --- 線の通り道と開口 -------------------------------------------------------
// [正本] 電源の線は、後ろの壁の下の辺の切り欠きから入れる（尻尾に見立てる。作業リストの8の(4)）。
// 切り欠きは真ん中から右へ寄せる。真ん中では、B3 の後ろに線が立ち上がる空きが無いため（中の置き方では解けない。
// 判断：TL。外見の変更は所有者が 2026-12-01 に作業セッション C の画面で承認。範囲は、切り欠きを右へ約 26 寄せること）。
// ESP32 の USB の線は胴の中にしまい、外へ出さない（power-budget.md の`ESP32の給電経路`節の`案Bを採る条件`(c)）。
// 切り欠きの幅と高さは、電源の線の太さから出す。
POWER_CABLE_D = 4;     // [測定] 4 mm（ノギス）。M-12001 の線の太さ。所有者が 2026-11-30 に測った（作業セッション C の記録）
NOTCH_X = 90;          // [選択] 切り欠きの中心の x（内側の左から）。B3 の位置決めの縁（〜84.8）と Pi（96〜。逃げ 0.5）の間の真ん中
NOTCH_R = 1;           // [一般値] 切り欠きの上の角の丸めと、下の口の面取り。線を挟まないため
REAR_LIP = 4;          // [一般値] 後ろの壁を開口へ差し込む縁の深さ
LID_LIP  = 4;          // [一般値] ふたを殻へ差し込む縁の深さ
// 後ろの壁の差し込みの縁（左右の脚と床の帯）の位置。縁を作る所（body.scad の rear_lip）と、
// 確かめる所（check_layout）は、どちらもこの値を使う。
REAR_LIP_Y0 = BODY_IN.y - REAR_LIP;               // [計算] 縁の前の面
REAR_LIP_LEG_X = [FIT, BODY_IN.x - FIT - WALL];   // [計算] 左右の脚の左の面
REAR_LIP_H = BODY_IN.z - LID_LIP - FIT;           // [計算] 上は、ふたの差し込みの縁の下で止める
// ESP32 の USB の線：プラグの先で上へ立ち上げ、線の束の上とふたの縁の下の間（USB_ROUTE_Z）を、
// 左の壁ぞいに後ろの開口へ引く（判断：TL）。線の重さをプラグに掛けないよう、プラグの先に床から立てる
// 受け（USB_FORK）を置き、左の壁の内側の爪（USB_CLAW）で支える。爪はふたに付けない（ふたを開けるとプラグを引くため）。
USB_CABLE_W = 5;       // [選択] 受けと爪の溝の幅。一般的な USB の線が入る値。線の太さは未確認で、実物で合わせる
USB_ROUTE_Z = [60, 72]; // [選択] 線を通す高さ
USB_FORK_Y = USB_SPACE[1][0] + USB_PLUG_L + 2; // [選択] 受けの中心の y（プラグの先の 2 後ろ）
USB_FORK_H = 24;       // [選択] 受けの高さ（床から）
USB_FORK_T = 2.4;      // [一般値] 受けの柱の厚み
USB_CLAW_Y = [139];    // [選択] 爪の中心の y。左の壁の上の段の溝の区画の間に置く（溝の裏の薄い所に付けない）
USB_CLAW_T = 2.4;      // [一般値] 爪の厚み
// 電源の線（M-12001。J5 へ）の道：後ろの壁の下の切り欠きから、B3 と Pi の間を上がり、
// Pi の後ろの端の上を右へ渡り、右の壁の内側の爪に沿って前へ進み、電源の基板の J5 の口（後ろ向き）へ入る。
// J5＋ から F1 までは過電流の保護の手前。J5 の線は Pi の pin の列の上を z 44 以上で通し、裸の pin の先から約 28 空ける。
// 爪の間は 20〜21（判断：TL、2026-12-01）。
J5_ROUTE_Z = [44, 50];   // [選択] 右の壁ぞいの線の高さ。Pi の pin の線の余裕（PI_WIRE_SPACE）より上、右の上の吐く穴より下
J5_CLAW_Y = [102, 122, 143]; // [選択] 右の壁の内側の爪の中心の y
// 爪（y 102）から J5 の口までの区間（判断：TL、2026-12-01）。口の後ろへまっすぐ挿す長さを取り、その後ろで、
// 壁ぎわの高さから口の高さと x へ S 字に寄せる。口に入る所では外の被覆を剥き、＋と−の導体（外径の見積もり約 2）が入る。
// この曲げは Pi の上の線の余裕の上の方を使う（柔らかい X1〜X3 の線。触れてよいが押し付けない）。
J5_STRAIGHT = 5;         // [一般値] 口の後ろへまっすぐ挿す長さ
J5_COND_R = 8;           // [一般値] 導体の曲げ半径の目安（外径の見積もり 2 の4倍）
J5_BEND_MARGIN = 2;      // [一般値] J5 の口の前の曲げに残す余裕（印刷と線の太さの誤差に負けない幅。判断：TL、2026-12-01）
J5_ROWS = [11, 12];      // [資料] plan.md の J5 の足の行（＋ (2,11)、− (2,12)）
J5_PIN_CLEAR = 15;       // [選択] 口の高さで、Pi の裸の pin の先から空ける高さの下限（判断：TL）
// J8・W1 の線（111641、仕上がり外径 1.55。hardware-bom.md の WIRE-PWR-01 の行）は、口から基板の面に沿って
// 上へ出て、胴の内へ向けて曲げる（判断：TL）。曲げ半径は外径の J8_BEND_R_MULT 倍（下）。
// 曲げる高さは基板の上の縁（行1 の縁）まで上げず、上の端を J8_BEND_TOP で止める（判断：TL、2026-12-06）。
// 上には LED の両端メスの筒（脚に差した所）がある。上限は LED の節の assert（筒の下の端と、基板の高さのばらつき）
J8_TB_MOUTH = 3.10;      // [資料] 端子台 114217 の足の列から口の面まで（奥行 6.20 の半分。plan.md の部品の寸法の表）
J8_STRAIGHT = J5_STRAIGHT; // [一般値] 口からまっすぐ出す長さ（J5 と同じ値）
// 曲げの上の端は、J8 の口の z（行8 の穴 ＋ J8_TB_MOUTH、約 46.4）＋ まっすぐ出す長さ ＋ 曲げ半径 ＋ 線の半径 以上
// （body.scad の check_layout が assert する）。口の基板の面からの高さ（plan.md の M4）は未確認で、#405 で基板を作るときに
// 口の位置が図面と違えば、この assert が止める。その時は TL に戻す（両端メスの筒との空きが変わるため）。
J8_BEND_TOP = 60.0;      // [選択] J8・W1 の線の曲げの上の端（床から）。上の assert が通る値（要るのは約 59.92）。
                         // 上限は LED の節の assert（両端メスの筒の下の端から、筒の垂れと基板の高さのばらつきを引いた所）
WIRE_111641_D = 1.55;    // [資料] hardware-bom.md の WIRE-PWR-01 の行
J8_BEND_R_MULT = 5;      // [一般値] 線の曲げ半径の下限（外径の倍数。7.75）。Amphenol の資料の「使っている間 5×」（判断：TL、2026-12-06。
                         // 資料はこのセッションでは読んでいない）。前は4倍
J8_HOLES = [[12, 8], [13, 8], [15, 10]]; // [資料] plan.md の J8 ＋・−と W1 の穴（列, 行）
// PROTO-02 の端の穴の中心から板の縁まで [長辺の向き, 短辺の向き]（plan.md の A13）。列1 は後ろ、行1 は上
PROTO02_EDGE = [2.98, 3.43]; // [計算] plan.md の A13
function proto02_hole(c, r) = [PROTO02_POS[0] + PROTO02_SIZE.x - PROTO02_EDGE[0] - (c - 1) * BB_PITCH,
                               PROTO02_POS[1] + PROTO02_SIZE.y - PROTO02_EDGE[1] - (r - 1) * BB_PITCH]; // [y, z]
// 部品の箱を2つに分ける（判断：TL、2026-12-01）。前の上の角（LED の本体と脚の見込みが入る所）には部品が無い。
// plan.md の部品の位置から：列 c の y、行 r の z は proto02_hole。前の列（W1 の線より前）でいちばん高い部品は、
// 列21・17、行7〜9 に立てる C1・C2（径 8）で、その上を通るのは W1（列15）と J8（列12〜13）の、曲げの高さ（J8_BEND_TOP）まで上がって胴の内へ曲がる線だけ。
// 部品の配置（plan.md）が変わったら直す。
PROTO02_CAP_D = 8;            // [資料] C1・C2（16WXA470MEFC8X9）の径（plan.md の A4）
PROTO02_UPPER_Z0 = proto02_hole(21, 8)[1] + PROTO02_CAP_D / 2; // [計算] 約 47.3。前の列の部品の上の端
PROTO02_UPPER_Y0 = proto02_hole(15, 1)[0] - 4 * WIRE_111641_D; // [計算] 約 32.3。W1 の線の前から曲げ半径の分
// 後ろの上の柱は、右の壁の溝の区画の裏に来る。溝の底の膜（0.8）の上に柱を立てないよう、壁の内側に溝をまたぐ台を足す
// （判断：TL、2026-12-01）。台は柱の根元の一部で、柱の高さ（壁から基板の裏まで）は変えない。
PROTO02_PAD_T = 2;            // [一般値] 台の厚み
PROTO02_PAD_MARGIN = 4;       // [一般値] 柱の外の縁から台の縁まで（溝の上と下の肉の帯へ届く幅。check で確かめる）
// [正本] 14本は、ふたの縁から切り込みを入れて通す（正本は servo の線も同じ切り込みとするが、通るかは線が servo の
// 本体から出る高さで決まる。記録が無いので測って決める）。切り込みは、servo の切り抜きの右の縁から、
// 右の縁まで横に入れる（[選択]。位置は LID_SLIT_Y。頭の出口からいちばん近い縁で、首がまっすぐのとき頭の下に隠れる）。
CABLE_SLIT_W = 10;     // [一般値＋余裕] ふたの切り込みの幅（束ねた14本。servo の線が通るかは、線の出口の高さを測って決める）。作業リストの3で確かめる
// [正本] 背面から USB・端子・配線へ触れる。後ろの壁は抜いて外せ、何も付けない。

// --- LED の押さえの部品（作業リスト4 の B。判断：TL、2026-12-06） -------------------------------------
// LED 2本は前の壁の筒に入れ、後ろから押さえの部品（L、led-holder.scad）で前へ押し当てる。L は電源の基板の前の上の柱
// （PROTO02_MOUNT[1]）に上から載せ、基板の前の端より前（前の壁と柱の間）へ下ろした板で傾きを止める。基板の裏には
// 何も入れない。ねじ・テープ・接着を使わない。
// LED の脚は切らず曲げず、横（x）に並べてまっすぐ後ろへ出し、手持ちの両端メスの線を脚に差す。両端メスの他端に
// 両端オスの線を差し、両端オスの他端を B1 の L1・−1・L6・−6 へ差す。線とつなぎ目は胴の中で垂らし、受ける部品は置かない
// （判断：TL、2026-12-06。前の巡の線の受けの部品と床の部品は、柱の上で左へ滑るのを形で止める手が無く、外した）。
// LCD の束が部品に触れることと、押し当てが LED の軸から外れて LED を少し傾けることは許す（所有者の承認 2026-12-06）。
// 値は、OpenSCAD で部品・殻・ふた・check_layout の箱・LED・脚・筒・線の道と重ならないことを確かめた形
// （[選択]。確かめの組と結果は PR に書く）。刷った後に現物で当てて直す（作業リストの3）。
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
// LED の後ろの面の位置の幅（前の壁の内側の面から）。白の長さは記録に無く、赤と同じとみなす（上の LED_BODY_BACK と同じ）。
// 短い側：窓の縁が印刷で薄く、LED が短く、頭が窓へ入り込み切った値。長い側：窓の縁が印刷で厚く、LED が長い値。
LED_BACK_RANGE = [-WALL + LED_FRONT_SKIN - LED_PRINT_ALLOW + LED_RED_LEN - LED_TOL - LED_DOME_IN_WINDOW,
                  -WALL + LED_FRONT_SKIN + LED_PRINT_ALLOW + LED_RED_LEN + LED_TOL]; // [計算] 5.5〜7.9

// PLA の値と、位置のずれ
LED_HOLD_E = 3500;      // [一般値] PLA の弾性率（MPa）
LED_HOLD_G = LED_HOLD_E / 2.7; // [一般値] PLA のせん断弾性率（ポアソン比 0.35 とみなした E / (2·(1 + 0.35))）
LED_HOLD_EPS = 0.01;    // [一般値] 腕の根元に許すひずみ
LED_HOLD_POS_TOL = [LED_PRINT_ALLOW, 2 * LED_PRINT_ALLOW]; // [一般値] 位置のずれ（両向き）[柱, 部品の印刷]
LED_HOLD_T = 0.8;       // [一般値] 薄い壁の厚み（ノズル 0.4 の2本分）。つづら折りの板
LED_GRAV = 9.81e-3;     // [一般値] 1 g の重さ（N）
// 重さの見込み（[計算]。STL の体積 × PLA の密度 1.24 g/cm³ の [一般値]。中まで詰まっているとみなす重い側）と、線の重さ
// （[一般値]。両端メス・両端オス 8 本を 1 本 1 g とみなした見込み。量っていない。出所は無い）
LED_PLA_DENSITY = 1.24e-3; // [一般値] g/mm³
LED_HOLD_VOL = 3800;    // [計算] led-holder.stl の体積（mm³、3784）を切り上げた値
LED_WIRE_MASS = 8;      // [一般値] 揺れで LED に掛かる線の重さの見込み（g）。両端メス4本と両端オス4本を1本 約1 g とみなし、全部が1本の LED に掛かるとした。量っておらず、資料も無い
LED_POST_X = [BODY_IN.x - PROTO02_STANDOFF_H + FIT, BODY_IN.x - FIT]; // [計算] 122.3〜127.7。前の上の柱の x（基板の裏の面と右の壁から FIT）
LED_HOLD_XR_LIMIT = 124.2; // [選択] 立てた板の右の縁の、傾きの振れと印刷を引く前の上限。右の壁の内側（128）の出っ張り（z 5.5 まで）と
                           // 右前の縦の角の丸みから離した所（重なりの確かめで見た）。前の巡の形（R の柱の左の面）と同じ値で、板の形を変えない

// 押さえの部品 L（led-holder.scad）。x は胴の内側の左から、y は前の壁の内側から、z は床から。
LED_HOLD_POST = PROTO02_MOUNT[1];  // [計算] [8, 61.5]。L を載せる柱（電源の基板の前の上の柱）の中心 [y, z]
// 立てた板：前の壁と、前の柱（上と下）・電源の基板の前の端の間に下ろす板。L が柱の中心のまわりに後ろへ倒れる向き（重さと
// 予圧の反力）に回ると、板の下の端が前の壁に当たって止まる。左は白の筒の外、右は柱の上の板の右の端。x に広くして、倒す力で
// 曲がりにくくする
LED_HOLD_COL_X = [112, 123.6]; // [選択] 112〜123.6。右は箱（check_layout）の上限で、形の右の縁は下の LED_HOLD_XR
// 板の前の面と前の壁の隙間（判断：TL、2026-12-06。所有者が差し板を承認）：設計の隙間 LED_HOLD_GAP0 に、殻と部品の印刷のずれの
// 和が足される。きつい側は、刷ったふたと後ろの壁が差し込めた観察（#829 の issuecomment-7454165429）から和 0.6 までとみなす。
// ゆるい側は観察が無く、[一般値] の LED_HOLD_GAP_LOOSE。残る隙間は、下の差し板で埋める
LED_HOLD_GAP0 = 0.6;    // [選択] 設計の隙間
LED_HOLD_GAP_LOOSE = 4 * LED_PRINT_ALLOW; // [一般値] 1.2。殻と部品の印刷のずれ（それぞれ ±2 × LED_PRINT_ALLOW）の和のゆるい側
LED_HOLD_COL_Y = [LED_HOLD_GAP0, LED_HOLD_POST[0] - PROTO02_STANDOFF_D / 2]; // [計算] 0.6〜4.5（厚み 3.9）。後ろの面は柱の前の面
// 差し板（判断：TL、2026-12-06。所有者が承認）：L を載せた後、板と前の壁の間（x LED_SHIM_X）へ、厚い物から上から指で差す。
// 入らなければ抜いて次に薄い物を試し、最初に入った1枚を残す。入る条件は 厚み ＋ LED_SHIM_TOL ≤ 隙間、入った後に残る隙間は
// 隙間 −（厚み − LED_SHIM_TOL）。どれも入らなければ隙間がそのまま残る。残る隙間の最大（LED_SHIM_GAP_MAX）で回転を数える
LED_SHIM_T = [0.4, 0.8, 1.2, 1.6]; // [選択] 差し板の厚み（刻み 0.4）
// 試しの部品（LED_SEAT_PLAY）の目盛りは、小さな丸い穴と軸の径の差しか読めず、上の隙間のずれ（殻の壁の面・柱の位置・板の厚み）の
// 代わりにならない。差し板は4枚のまま（判断の出所：作業セッション、2026-12-07）
LED_SHIM_TOL = 0.1;     // [一般値] 差し板の厚みのずれ（厚みは印刷の z の向き）
LED_SHIM_PATH_X = [112, 118]; // [選択] 差し板の通り道の x（立てた板の下の端の幅の中。前の爪・LED の筒・電源の基板の柱から外れる）
LED_SHIM_X = [LED_SHIM_PATH_X[0] + LED_PRINT_ALLOW, LED_SHIM_PATH_X[1] - LED_PRINT_ALLOW]; // [計算] 112.3〜117.7。差し板の x
function led_shim_left(g) = g - max(concat([0], [for (t = LED_SHIM_T) if (t + LED_SHIM_TOL <= g) t - LED_SHIM_TOL])); // [計算] 隙間 g で残る隙間
// 残る隙間の最大：隙間の幅（0 から LED_HOLD_GAP0 ＋ LED_HOLD_GAP_LOOSE）の中で、差し板が入り始める直前と、隙間の最大で見る
LED_SHIM_GAP_MAX = max([for (g = concat([for (t = LED_SHIM_T) t + LED_SHIM_TOL - 1e-6], [LED_HOLD_GAP0 + LED_HOLD_GAP_LOOSE]))
                        if (g <= LED_HOLD_GAP0 + LED_HOLD_GAP_LOOSE) led_shim_left(g)]); // [計算] 約 0.6
LED_HOLD_COL_Z0 = 3; // [選択] 板の下の端。床の内側（z 0、前の壁との角の丸みは z 0.7 まで）より上で、低いほど後ろへ倒れる回転が小さい
LED_HOLD_SEAT_X = [LED_POST_X[0], 123.4]; // [選択] 122.3〜123.4。柱の上に載せる板の x。右の端は、L が傾いたときの横の振れでも LED_HOLD_XR_LIMIT を越えない所（下の assert）
LED_HOLD_SEAT_T = 1.6;  // [一般値] 柱の上に載せる板の厚み（壁の線2本）
LED_HOLD_TOP = 74.7;    // [選択] 部品の上の端。刷るときはこの面を下にする。ふたの差し込む縁（前の壁に沿う）の下に入る所
                        // （前の爪、立てた板）が、谷・柱に載る高さと印刷と回転の最悪でも縁と重ならず（下の assert）、かつ部品が浮ける
                        // 高さが前の爪が谷から抜ける高さより低い（下の assert）値
LED_HOLD_X0 = 88;       // [選択] 棒の左の端
LED_HOLD_BAR = [[4.6, 7.8], 71.5];  // [選択] 棒（LED の上を左右に渡す梁）の y の範囲と下の端。赤のつばの上を通るので、下の端は左の固い壁の前の端と同じ高さ以上（下の assert）
// 押し当て：LED の脚の間を通る1枚の板。前の面で LED の後ろの面を押す。下の端は 45° の斜めで、上から下ろすとき
// LED の上の縁に乗って後ろへ逃げる。
LED_HOLD_ARM_Z0 = 70.2; // [選択] 腕の下の端。両端メスの筒の上の端に、L が低く載る最悪を足した高さより上（下の assert）
LED_HOLD_LINK_Z0 = LED_HOLD_ARM_Z0; // [計算] 押し当てから腕へのつなぎの下の端。つなぎは押し当てと一緒に動き、組んだ形では LED の
                         // 後ろの面より後ろ（脚の上）にある。上から下ろす途中で LED の胴の上（中心で 68.65）を通るので、その上に置く
LED_HOLD_PAD = [0.6, 64.0, LED_HOLD_LINK_Z0, 8.3]; // [選択] [x の半幅, 前の面の下の端, 上の端（つなぎの下の端）, 後ろの端]。脚（中心から ±1.27）の間を片側 0.37 空けて通る
LED_HOLD_YF = 3.35;     // [選択] 押し当ての前の面（たわむ前）。上から下ろすとき、押し当てが LED の筒（後ろの端 LED_SLEEVE_L ＋ 印刷 0.3）
                        // の上に当たらない、いちばん前の値。予圧の最小を大きくするには前へ寄せたいが、筒で決まる
// 腕：LED ごとに1本のつづら折り（判断：TL、2026-12-06）。縦の板（y の厚み LED_HOLD_T、z LED_HOLD_ARM_Z0〜LED_HOLD_TOP）を
// 間隔 LED_HOLD_ZZ_P で LED_HOLD_ZZ_N 枚並べ、上下を交互に渡す。前の端は、LED の胴の上を通るつなぎで押し当てへ、
// 後ろの端は後ろの横の梁へ。腕は押し当てに対して左右対称に置く（片寄ると腕がねじれ、押し当ての面が回る。判断：TL、2026-12-06）。
// ばね（[計算]。曲がる板は N − 1 枚（いちばん後ろの板は後ろの横の梁の中にある）。a は縦の板の曲がる長さ（板の高さ − 渡しの
// 厚み）、いちばん前の板だけは、つなぎの上の面から上の渡しまでの a0。b は渡しの長さ（間隔）、t は板の厚み、I は腕の幅 × t³ / 12。
// 板1枚のたわみやすさ c = a²·(a/3 + b) を足した Σc で、k = E·I / Σc、たわみ δ での根元のひずみの最大 ε = δ·a·t / (2·Σc)
// （a は長い方の板））。たわみの上限 ≥ 予圧の最大を、下の assert が確かめる。値は README の限界の項
LED_HOLD_ARM_HW = 0.6;  // [選択] 腕の半幅（幅 1.2）。ばねを柔らかくして、予圧の反力で L を倒す力を小さくする（判断：TL、2026-12-06）。
                        // 細くするほど k が下がり、揺れで縮む量が増える。下の「抜けない」の assert が下限を決める（k 約 0.19 以上）
LED_HOLD_ARM = [-LED_HOLD_ARM_HW, 2 * LED_HOLD_ARM_HW]; // [計算] 腕の [左の端の x（LED の中心から）, 幅]
LED_HOLD_ZZ_Y0 = 8.2;   // [選択] いちばん前の縦の板の前の面
LED_HOLD_ZZ_P = 1.97;   // [選択] 縦の板の間隔
LED_HOLD_ZZ_N = 20;     // [選択] 縦の板の枚数（曲がるのは N − 1 枚）
LED_HOLD_Y_LAST = LED_HOLD_ZZ_Y0 + (LED_HOLD_ZZ_N - 1) * LED_HOLD_ZZ_P; // [計算] いちばん後ろの板の前の面
LED_HOLD_Y1 = LED_HOLD_Y_LAST + 2 * LED_HOLD_T; // [計算] 後ろの横の梁（いちばん後ろの板を含む）の後ろの面。L の後ろの端
// 左の固い壁（判断：TL、2026-12-06）：赤の腕の左（LCD の14本の束の側）に置く、ばねでない壁。棒から後ろの横の梁へ渡す。
// 下の端は腕と同じ。ただし前の端（LED の後ろの面の最大＋ y のずれより前）は、赤のつばの上を通るので、つばの上の端の最大に、
// FIT と、L が低く載る最悪を足した高さより上だけにする
LED_HOLD_SPINE_L = [[LED_X[0] + LED_HOLD_ARM[0] - 0.8 - LED_HOLD_T, LED_X[0] + LED_HOLD_ARM[0] - 0.8], LED_HOLD_ARM_Z0]; // [選択] [x の範囲, 下の端]
LED_HOLD_SPINE_R = [111.2, 112.0]; // [選択] 右の背骨（棒から後ろの横の梁へ）の x
// 前の爪（V の止め。判断：TL、2026-12-06）：赤と白の LED の筒（body.scad の led_sleeves。殻と一体に刷ってある）の間の谷に
// 上から載せる板。下の面の両の角が2本の筒の上の丸みに載り、L の x と、左の下がりを決める。y は筒の長さの中
LED_HOLD_VSTOP_TOP_FLAT = 0.3; // [選択] 前の爪の上の面の平らな所の半幅。外は 45° の面取り（ふたの縁の assert）
LED_HOLD_VSTOP_HW = 1.3;  // [選択] 爪の半幅。筒の間の z LED_Z での隙間 1.7 が、筒の径の印刷のばらつきで 2.0 まで広がっても、爪が印刷で 0.3 細くても（2.3）載る
LED_HOLD_VSTOP_Y = [0.3, LED_SLEEVE_L - 0.3]; // [選択] 爪の y（前の壁と 0.3、筒の後ろの端の内）
function led_sleeve_r() = LED_SEAT_D / 2 + LED_SLEEVE_T; // [計算] 4.15。筒の外の半径
LED_HOLD_VSTOP_X = (LED_X[0] + LED_X[1]) / 2; // [計算] 100。谷の中心
// 筒の中心から爪の角までの高さ。dr は筒の半径の印刷のずれ、dw は爪の半幅の印刷のずれ
function led_hold_vstop_dz(dr = 0, dw = 0) = sqrt(pow(led_sleeve_r() + dr, 2) - pow(LED_PITCH / 2 - LED_HOLD_VSTOP_HW - dw, 2)); // [計算] 1.88
LED_HOLD_VSTOP_Z0 = LED_Z + led_hold_vstop_dz(); // [計算] 67.88。爪の下の面
// 谷に載る高さの印刷のずれ（筒の径と爪の幅をそれぞれ LED_PRINT_ALLOW 太く／細く。半径と半幅には半分ずつ効く）。
// 載る高さは、半径と半幅のずれの約 r / dz 倍動く
LED_HOLD_SEAT_DZ = [led_hold_vstop_dz(-LED_PRINT_ALLOW / 2, -LED_PRINT_ALLOW / 2) - led_hold_vstop_dz(),
                    led_hold_vstop_dz(LED_PRINT_ALLOW / 2, LED_PRINT_ALLOW / 2) - led_hold_vstop_dz()]; // [計算] −0.80〜+0.55
LED_HOLD_VSTOP_LINK = [LED_HOLD_BAR[1], LED_HOLD_BAR[0][0] + 0.2]; // [選択] 爪から棒へのつなぎの [下の端, 後ろの端]
// 予圧（押し当てが後ろへたわむ量）の最大：LED の後ろの面の幅に、柱と部品のずれを見込む
LED_HOLD_PRELOAD_MAX = LED_BACK_RANGE[1] - LED_HOLD_YF + LED_HOLD_POS_TOL[0] + LED_HOLD_POS_TOL[1]; // [計算] 5.45
LED_HOLD_MAX_DEFLECT = LED_HOLD_PRELOAD_MAX; // [計算] 押し当てが後ろへ動く量の上限
function led_hold_zz_a() = LED_HOLD_TOP - LED_HOLD_ARM_Z0 - LED_HOLD_T;  // [計算] 3.7
function led_hold_zz_a0() = LED_HOLD_TOP - LED_HOLD_T - (LED_HOLD_LINK_Z0 + LED_HOLD_T); // [計算] 2.9。いちばん前の板
function led_hold_c(a) = a * a * (a / 3 + LED_HOLD_ZZ_P);
function led_hold_csum() = (LED_HOLD_ZZ_N - 2) * led_hold_c(led_hold_zz_a()) + led_hold_c(led_hold_zz_a0());
function led_hold_k() = LED_HOLD_E * LED_HOLD_ARM[1] * pow(LED_HOLD_T, 3) / 12 / led_hold_csum(); // [計算] LED ごとの k（N/mm）
function led_hold_deflect_max() = LED_HOLD_EPS * 2 * led_hold_csum() / (max(led_hold_zz_a(), led_hold_zz_a0()) * LED_HOLD_T); // [計算] ひずみ LED_HOLD_EPS までのたわみ
assert(led_hold_deflect_max() >= LED_HOLD_PRELOAD_MAX,
       str("押さえの部品の腕：予圧の最大 ", LED_HOLD_PRELOAD_MAX, " が、ひずみ ", LED_HOLD_EPS, " までのたわみ ", led_hold_deflect_max(), " を超える"));
// 傾き：左は谷、右は柱の上の板で載る。2つの支えの高さの差（谷に載る高さ・部品の印刷・柱）で、y の軸のまわりに傾く。
// 谷が低い向き（左が下がる）の差は LED_HOLD_TILT_DZ、谷が高い向き（右が下がる）の差は LED_HOLD_TILT_DZ_R。
// 谷より左の所は、谷からの距離に比例して下がる（led_hold_drop）
LED_HOLD_TILT_DZ = -LED_HOLD_SEAT_DZ[0] + LED_HOLD_POS_TOL[1] + LED_HOLD_POS_TOL[0]; // [計算] 1.69
LED_HOLD_TILT_DZ_R = LED_HOLD_SEAT_DZ[1] + LED_HOLD_POS_TOL[1] + LED_HOLD_POS_TOL[0]; // [計算] 1.45
LED_HOLD_TILT_SPAN = (LED_HOLD_SEAT_X[0] + LED_HOLD_SEAT_X[1]) / 2 - LED_HOLD_VSTOP_X; // [計算] 22.85。谷から柱の上の板の真ん中まで
// 横の振れ（判断：TL、2026-12-06。前の形にもあった見落としを、この巡で足した）：傾くと、軸（谷と柱の上の板を結ぶ線。
// 高さは柱の上の板の下の面から前の爪の下の面まで）より下の所は、軸からの高さに比例して横へ振れる。左が下がると下の所は
// 右へ、右が下がると上の所が右へ振れる。立てた板の右の縁は、高さごとに、振れの最悪と印刷を見込んで、LED_HOLD_XR_LIMIT から
// 引っ込める（台形の板）
LED_HOLD_TILT_Z = [LED_HOLD_POST[1] + PROTO02_STANDOFF_D / 2 + FIT, LED_HOLD_VSTOP_Z0]; // [計算] 軸の高さの [下, 上]（65.3、67.88）
function led_hold_xr_max(z) = LED_HOLD_XR_LIMIT
    - 2 * LED_PRINT_ALLOW                                                // 印刷
    - max(LED_HOLD_TILT_DZ / LED_HOLD_TILT_SPAN * max(0, LED_HOLD_TILT_Z[1] - z),     // 左が下がる傾き（軸より下が右へ）
          LED_HOLD_TILT_DZ_R / LED_HOLD_TILT_SPAN * max(0, z - LED_HOLD_TILT_Z[0])); // 右が下がる傾き（軸より上が右へ）。2つは同時に起きない
// 左と右の傾きの振れが等しくなる高さ（右の縁の折れ目の1つ）
LED_HOLD_TILT_ZX = (LED_HOLD_TILT_DZ * LED_HOLD_TILT_Z[1] + LED_HOLD_TILT_DZ_R * LED_HOLD_TILT_Z[0]) / (LED_HOLD_TILT_DZ + LED_HOLD_TILT_DZ_R); // [計算]
function led_hold_xr(z) = led_hold_xr_max(z) - 0.01; // [計算] 立てた板・柱の上の板・棒の右の縁（z ごと。折れ目は下の LED_HOLD_XR の z だけ）
LED_HOLD_XR = [for (z = [LED_HOLD_COL_Z0, LED_HOLD_POST[1] + PROTO02_STANDOFF_D / 2, LED_HOLD_TILT_Z[0], LED_HOLD_TILT_ZX, LED_HOLD_TILT_Z[1], LED_HOLD_TOP]) [led_hold_xr(z), z]]; // [計算] 右の縁の折れ目 [x, z]
for (z = [LED_HOLD_TILT_Z[0], LED_HOLD_TILT_Z[0] + LED_HOLD_SEAT_T])
    assert(LED_HOLD_SEAT_X[1] <= led_hold_xr_max(z), str("柱の上に載せる板の右の端が、傾いたときの横の振れで LED_HOLD_XR_LIMIT を越える（z ", z, "）"));
assert(led_hold_xr(LED_HOLD_COL_Z0) - LED_HOLD_COL_X[0] >= 4, str("立てた板の下の端の幅が狭い：", led_hold_xr(LED_HOLD_COL_Z0) - LED_HOLD_COL_X[0]));
// 右が下がる傾きで、軸より下の所は左へ振れる（下の端で約 4.1）。立てた板の左は、名目の形と振れた形を重なりの確かめで見た（PR に書く）
// 後ろへ倒れる回転（柱の中心のまわり。前が上がり、後ろが下がる）：L の重心は柱より後ろにあり、予圧の反力（y の向き）は
// 柱の中心より上に掛かる。前の爪は谷に下から載るだけなので、この回転を止めない。止めるのは、立てた板の下の端が前の壁に
// 当たる所。回転の最大は、板の前の面と前の壁の間に差し板を入れた後に残る隙間（LED_SHIM_GAP_MAX）を板の長さで割った角と、倒す力で板が曲がる角
// （片持ちの先の角 M·L / (3·E·I)）の和。倒す力は、予圧の最大の反力 × つばの上の端までの高さと、L の重さ × 後ろの端までの長さ
LED_HOLD_COL_L = LED_HOLD_POST[1] - LED_HOLD_COL_Z0; // [計算] 58.5。柱の中心から板の下の端まで
function led_hold_pitch_m(d = LED_HOLD_PRELOAD_MAX) = 2 * led_hold_k() * d * (LED_Z + (LED_RED_FLANGE_D + LED_TOL) / 2 - LED_HOLD_POST[1])
    + LED_HOLD_VOL * LED_PLA_DENSITY * LED_GRAV * (LED_HOLD_Y1 - LED_HOLD_POST[0]); // [計算] N·mm。d は腕のたわみ（予圧）
// 板は台形なので、先のたわみは δ = (M / L) ∫ s² / (E·I(s)) ds（s は下の端からの高さ）を 60 に分けて足す。回転は隙間 / L ＋ δ / L
function led_hold_col_i(z) = (led_hold_xr(z) - LED_HOLD_COL_X[0]) * pow(LED_HOLD_COL_Y[1] - LED_HOLD_COL_Y[0], 3) / 12;
function led_hold_col_s2i(n = 60) = let(ds = LED_HOLD_COL_L / n)
    [for (i = [0 : n - 1]) let(s = (i + 0.5) * ds) s * s * ds / led_hold_col_i(LED_HOLD_COL_Z0 + s)] * [for (i = [0 : n - 1]) 1];
function led_hold_pitch_at(d) = LED_SHIM_GAP_MAX / LED_HOLD_COL_L
    + led_hold_pitch_m(d) / LED_HOLD_COL_L * led_hold_col_s2i() / (LED_HOLD_E * LED_HOLD_COL_L); // [計算] rad
LED_HOLD_PITCH = led_hold_pitch_at(LED_HOLD_PRELOAD_MAX); // [計算] rad。予圧の最大で倒す力が最大のとき
function led_hold_pitch_drop(y) = LED_HOLD_PITCH * max(0, y - LED_HOLD_POST[0]); // 柱より後ろの所の下がり
function led_hold_pitch_rise(y) = LED_HOLD_PITCH * max(0, LED_HOLD_POST[0] - y); // 柱より前の所の上がり
// 予圧の最小：LED の後ろの面の幅と、柱と部品のずれと、回転で押し当てが後ろへ動く分（つばの上の端の高さで）。
// 予圧が最小のときに倒す力は、回転を引く前の予圧（LED_HOLD_PRELOAD0）で数える（回転を引いた後より大きく、安全な側）
LED_HOLD_PRELOAD0 = LED_BACK_RANGE[0] - LED_HOLD_YF - LED_HOLD_POS_TOL[0] - LED_HOLD_POS_TOL[1]; // [計算] 1.25
LED_HOLD_PRELOAD = [LED_HOLD_PRELOAD0
                    - led_hold_pitch_at(LED_HOLD_PRELOAD0) * (LED_Z + (LED_RED_FLANGE_D + LED_TOL) / 2 - LED_HOLD_POST[1]),
                    LED_HOLD_PRELOAD_MAX]; // [計算] 予圧の [最小, 最大]
assert(LED_HOLD_PRELOAD[0] > 0, str("押さえの部品の予圧の最小が 0 以下：", LED_HOLD_PRELOAD[0]));
// 抜けない（判断：TL、2026-12-06。前の基準「予圧が揺れの力より大きい」は、LED が全く動かないことを求めていて強すぎた）：
// 揺れの力が LED を後ろへ押すと、腕は力 / k まで縮む。そのとき LED の胴（頭の丸みの付け根）が、筒の後ろの端を越えないこと。
// 押し当ての前の面の、ばねが伸びきった所は、名目 LED_HOLD_YF から、ずれ（柱・印刷）と回転のぶん後ろ。LED の後ろの面はそこ ＋ 縮み。
// 胴の付け根は、後ろの面から（長さの短い側 − 頭の高さ）前。頭の高さは、胴の半径の上限の半球とみなす（README の項6 と同じ仮定。出所は無い）。
// 頭が窓へ深く入る Δ は、LED を前へ出す向きで、縮んだ後の位置（押し当てで決まる）を変えないので、ここには入らない
LED_SHAKE_G = 10;        // [一般値] 揺れの加速度（g）
LED_SHAKE_LED_F = 0.034; // [一般値] LED 1本の揺れの力（N）
LED_SHAKE_F = LED_SHAKE_LED_F + LED_WIRE_MASS * LED_GRAV * LED_SHAKE_G; // [計算] 0.82。線の重さが全部1本の LED に掛かるとみなす
function led_hold_shake_back() = let(d = LED_SHAKE_F / led_hold_k())
    LED_HOLD_YF + LED_HOLD_POS_TOL[0] + LED_HOLD_POS_TOL[1]
    + led_hold_pitch_at(max(d, LED_HOLD_PRELOAD0)) * (LED_Z + (LED_RED_FLANGE_D + LED_TOL) / 2 - LED_HOLD_POST[1]) + d; // [計算] 縮んだ後の後ろの面の y
LED_HOLD_EXIT_MARGIN = LED_SLEEVE_L - (led_hold_shake_back() - (LED_RED_LEN - LED_TOL - (LED_D + LED_TOL) / 2)); // [計算] 胴の付け根が筒の後ろの端まで残す長さ
assert(LED_HOLD_EXIT_MARGIN > 0, str("揺れで LED の胴が筒の後ろの端を越える：", LED_HOLD_EXIT_MARGIN));
function led_hold_drop(x) = max(0, LED_HOLD_TILT_DZ * (LED_HOLD_VSTOP_X - x) / LED_HOLD_TILT_SPAN);
// L が低く載る最悪（名目からの下がり）：谷に載る高さの低い側、部品の印刷、傾き、回転
function led_hold_low(x, y) = -LED_HOLD_SEAT_DZ[0] + LED_HOLD_POS_TOL[1] + led_hold_drop(x) + led_hold_pitch_drop(y);
// 左の固い壁の前の端：y の後ろの端と、下の端（赤のつばの上の端の最大 ＋ FIT ＋ L が低く載る最悪）
LED_HOLD_WALL_FRONT_Y = LED_BACK_RANGE[1] + FIT + LED_HOLD_POS_TOL[0] + LED_HOLD_POS_TOL[1]; // [計算] 9.1
LED_HOLD_WALL_FRONT = [LED_HOLD_WALL_FRONT_Y,
    LED_Z + (LED_RED_FLANGE_D + LED_TOL) / 2 + FIT + led_hold_low(LED_HOLD_SPINE_L[0][0], LED_HOLD_WALL_FRONT_Y)]; // [計算] [9.1, 約 71.4]
assert(LED_HOLD_BAR[1] >= LED_HOLD_WALL_FRONT[1], str("押さえの部品の棒の下の端が、赤のつばの上を通る高さ ", LED_HOLD_WALL_FRONT[1], " より低い"));
// 両端メスの筒（脚に差した所）の上の端と、腕・左の固い壁・後ろの横の梁の下の端。筒の y は LED の後ろの面より後ろ
// （脚 15 以上から差し込みの深さを引いた所）で、L の後ろの端までの全部に重なりうるとみなす
LED_HOUSING_TOP = LED_Z + LED_JUMPER_W / 2; // [計算] 67.27。筒の上の端（上へは、受けの中での LED の浮きは見ない。重さで下がる）
assert(LED_HOLD_ARM_Z0 - led_hold_low(LED_HOLD_SPINE_L[0][0], LED_HOLD_Y1) >= LED_HOUSING_TOP + FIT,
       str("押さえの部品の腕・壁・後ろの横の梁が、低く載る最悪で両端メスの筒に近い：", LED_HOLD_ARM_Z0 - led_hold_low(LED_HOLD_SPINE_L[0][0], LED_HOLD_Y1)));
assert(LED_HOLD_LINK_Z0 >= LED_Z + (LED_D + LED_TOL) / 2, "押し当てのつなぎが、上から下ろす途中で LED の胴に当たる");
// 押し当てが LED の後ろの面の真ん中（軸の高さ）を押す：LED は重さで受けの下へ寄り、中心は LED_Z − ずれ（LED_SEAT_PLAY の
// 両端）に、受けの位置の印刷 ±LED_PRINT_ALLOW。押し当ての前の面は z LED_HOLD_PAD[1] から LED_HOLD_PAD[2] ＋ 0.4 までで、
// L が高く載る最悪（led_hold_high）と低く載る最悪（led_hold_low）で上下する。ずれの両端と L の高低の4通りで、前の面が
// LED の中心の高さをまたぐこと（中心より上だけを押すと LED を傾け、中心より下だけを押すとつなぎが胴に近づく）
function led_hold_pad_center_margin(lx, play) = let(
    zc_low = LED_Z - play - LED_PRINT_ALLOW, zc_high = LED_Z - play + LED_PRINT_ALLOW,
    face_bottom = LED_HOLD_PAD[1] + led_hold_high(lx, LED_HOLD_YF),
    face_top = LED_HOLD_PAD[2] + 0.4 - led_hold_low(lx, LED_HOLD_YF))
    min(zc_low - face_bottom, face_top - zc_high); // [計算] 前の面が中心の高さから上下に残す最小
for (lx = LED_X, play = LED_SEAT_PLAY)
    assert(led_hold_pad_center_margin(lx, play) > 0,
           str("押し当ての前の面が、LED の中心の高さをまたがない（x ", lx, "、ずれ ", play, "、残り ", led_hold_pad_center_margin(lx, play), "）"));
// 浮きとふた：L を下へ押さえるのは自重だけ（柱の上の板と前の爪で載る。ばねの力は y の向き）。
// ふたの差し込む縁の下に入るのは、前の爪と立てた板（前の縁の下）。前の爪の上の端は、谷に載る高さの高い側と印刷と回転で
// 上がり、板の上の端は、柱の上の板の載る高さ（LED_HOLD_POS_TOL[0]）と印刷と回転で上がる。ふたの縁の下の端は、
// 印刷で低い側の BODY_IN.z − LID_LIP − FIT
LED_LID_UNDER = [BODY_IN.z - LID_LIP - FIT, BODY_IN.z - LID_LIP + LED_PRINT_ALLOW]; // [計算] ふたの縁の下の端 [低い側, 高い側]
// 差し板の高さ：下の端は床と前の壁の角の肉（半径 EDGE_R_FRONT − WALL。壁ぎわで最も高い）に載りうる。そこから印刷の最悪でも、
// 上の端がふたの差し込む縁の下の端（低い側）より下に来る高さ
LED_SHIM_LIFT = EDGE_R_FRONT - WALL; // [計算] 1.6。差し板の下の端が床から上がる最大
LED_SHIM_H = LED_LID_UNDER[0] - LED_SHIM_LIFT - LED_PRINT_ALLOW; // [計算] 73.8
assert(LED_SHIM_LIFT + LED_SHIM_H + LED_PRINT_ALLOW <= LED_LID_UNDER[0], "差し板の上の端が、ふたの差し込む縁に当たる");
assert(LED_SHIM_LIFT < LED_HOLD_COL_Z0, "差し板の下の端が、立てた板の下の端より上に来る（板の下の端を受けない）");
// 左右の傾き（この巡で足した。前の形にもあった抜け）：L の高さは、前の爪（谷）と柱の上の板の高さを結ぶ線で決まり、x ごとに
// 変わる。前の爪（x 谷）は谷に高く載る分、柱の上の板は柱の高さの分だけ上がり、その間と左は直線で延ばす。さらに部品の
// 印刷と、後ろへ倒れる回転で前が上がる分を足す。前の爪は幅があるので、傾くと角が上がる。上の面の角を 45° で面取りし、
// 平らな所を ±LED_HOLD_VSTOP_TOP_FLAT にして、上がる分を平らな所の端までにする
function led_hold_high(x, y) = let(f = ((LED_HOLD_SEAT_X[0] + LED_HOLD_SEAT_X[1]) / 2 - x) / LED_HOLD_TILT_SPAN)
    LED_HOLD_SEAT_DZ[1] * f + LED_HOLD_POS_TOL[0] * (1 - f) + LED_PRINT_ALLOW + led_hold_pitch_rise(y); // [計算] 名目からの上がり
LED_HOLD_TILT_MAX = max(LED_HOLD_TILT_DZ, LED_HOLD_TILT_DZ_R) / LED_HOLD_TILT_SPAN; // [計算] 傾きの最大（rad）
assert(LED_LID_UNDER[0] - (LED_HOLD_TOP + led_hold_high(LED_HOLD_VSTOP_X, LED_HOLD_VSTOP_Y[0]) + LED_HOLD_TILT_MAX * LED_HOLD_VSTOP_TOP_FLAT) >= 0,
       str("押さえの部品の前の爪の上の端が、ふたの差し込む縁に当たる：", LED_LID_UNDER[0] - (LED_HOLD_TOP + led_hold_high(LED_HOLD_VSTOP_X, LED_HOLD_VSTOP_Y[0]) + LED_HOLD_TILT_MAX * LED_HOLD_VSTOP_TOP_FLAT)));
assert(LED_LID_UNDER[0] - (LED_HOLD_TOP + led_hold_high(LED_HOLD_COL_X[0], LED_HOLD_COL_Y[0])) >= 0,
       str("押さえの部品の立てた板の上の端（左の端）が、ふたの差し込む縁に当たる：", LED_LID_UNDER[0] - (LED_HOLD_TOP + led_hold_high(LED_HOLD_COL_X[0], LED_HOLD_COL_Y[0]))));
// 浮ける高さ（縁の高い側 − 爪の上の端の低い側）と、爪が谷から抜ける高さ（筒の上の端 − 爪の下の面）を、印刷のずれの
// 3通り（細い・名目・太い）で比べる
function led_hold_lift(dr, dw) = LED_LID_UNDER[1] - (LED_HOLD_TOP - LED_PRINT_ALLOW + led_hold_vstop_dz(dr, dw) - led_hold_vstop_dz());
function led_hold_escape(dr, dw) = led_sleeve_r() + dr - led_hold_vstop_dz(dr, dw);
for (d = [-LED_PRINT_ALLOW / 2, 0, LED_PRINT_ALLOW / 2])
    assert(led_hold_lift(d, d) < led_hold_escape(d, d),
           str("押さえの部品が、ふたの下で ", led_hold_lift(d, d), " 浮けて、前の爪が谷から抜ける（", led_hold_escape(d, d), "）"));

// 両端メスの筒の下の端と、J8・W1 の線の曲げの上の端（判断：TL、2026-12-06）。筒は赤の下で J8 の曲げの箱と上から見て重なりうる。
// 筒の下の端：名目（LED_Z − 筒の太さの半分）から、受けの中での LED の垂れ（試しの部品で読んだ片側のずれの上の端
// LED_SEAT_PLAY[1]）、受けの位置の印刷 0.3、脚の太さ 0.05、筒の寸法 0.05、筒の中での脚の片寄り 0.25 を引いた最悪（[一般値]）
LED_HOUSING_BOTTOM = LED_Z - LED_JUMPER_W / 2 - LED_SEAT_PLAY[1] - LED_PRINT_ALLOW - 0.05 - 0.05 - 0.25; // [計算] 63.63
// 筒の垂れ：線の重さで脚がたわみ、筒の後ろの端が下がる（[計算]。脚 ∅LED_LEG_D、長さ 30、銅の E 110 GPa の柔らかい側、筒 0.15 g と
// 線 1 g を全部脚が持つ最悪で約 0.3。値は [一般値] で、量っていない）
LED_HOUSING_SAG = 0.3; // [計算]
LED_J8_BOARD_TOL = 0.8; // [一般値] 基板の高さのばらつき（線の曲げの上の端を上げる向き）
assert(LED_HOUSING_BOTTOM - LED_HOUSING_SAG - (J8_BEND_TOP + LED_J8_BOARD_TOL) >= 0,
       str("両端メスの筒の下の端が、J8・W1 の線の曲げに近い：", LED_HOUSING_BOTTOM - LED_HOUSING_SAG - (J8_BEND_TOP + LED_J8_BOARD_TOL)));

// 押さえの部品・両端メスの筒を包む箱（body.scad の check_layout が、ほかの物の箱と比べる）
function led_holder_boxes() = let(
    pad_low = LED_HOLD_PAD[1] - (LED_HOLD_PAD[3] - LED_HOLD_YF),
    jw = LED_JUMPER_W / 2 + LED_LEG_PITCH / 2,
    seat_z = LED_HOLD_POST[1] + PROTO02_STANDOFF_D / 2 + FIT)
[
    ["押さえの部品の立てた板", [LED_HOLD_COL_X, LED_HOLD_COL_Y, [LED_HOLD_COL_Z0, LED_HOLD_TOP]]],
    ["差し板の通り道", [LED_SHIM_PATH_X, [0, LED_HOLD_GAP0 + LED_HOLD_GAP_LOOSE], [0, LED_LID_UNDER[0]]]],
    ["押さえの部品の柱に載せる板", [LED_HOLD_SEAT_X, [LED_HOLD_COL_Y[0], LED_HOLD_POST[0] + PROTO02_STANDOFF_D / 2 + 0.5], [seat_z, seat_z + LED_HOLD_SEAT_T]]],
    ["押さえの部品の棒", [[LED_HOLD_X0, LED_HOLD_COL_X[1]], [LED_HOLD_COL_Y[1] - 0.2, LED_HOLD_BAR[0][1]], [LED_HOLD_BAR[1], LED_HOLD_TOP]]],
    ["押さえの部品の腕と背骨と後ろの横の梁", [[LED_HOLD_SPINE_L[0][0], LED_HOLD_SPINE_R[1]], [LED_HOLD_BAR[0][1], LED_HOLD_Y1], [LED_HOLD_ARM_Z0, LED_HOLD_TOP]]],
    ["押さえの部品の押し当てと前のつなぎ", [[min(LED_X) - LED_HOLD_PAD[0], max(LED_X) + LED_HOLD_ARM[0] + LED_HOLD_ARM[1]],
        [LED_HOLD_YF, LED_HOLD_PAD[3] + LED_HOLD_MAX_DEFLECT], [pad_low, LED_HOLD_LINK_Z0 + LED_HOLD_T]]],
    ["押さえの部品の前の爪", [[LED_HOLD_VSTOP_X - LED_HOLD_VSTOP_HW, LED_HOLD_VSTOP_X + LED_HOLD_VSTOP_HW], [LED_HOLD_VSTOP_Y[0], LED_HOLD_VSTOP_LINK[1]],
        [LED_HOLD_VSTOP_Z0, LED_HOLD_TOP]]],
    ["両端メスの筒（脚に差した所）", [[min(LED_X) - jw, max(LED_X) + jw],
        [LED_BACK_RANGE[0] + LED_LEG_L_RANGE[0] - LED_JUMPER_IN, LED_BACK_RANGE[1] + LED_LEG_L_RANGE[1] - LED_JUMPER_IN + LED_JUMPER_L],
        [LED_Z - LED_JUMPER_W / 2, LED_Z + LED_JUMPER_W / 2]]],
];
// --- LCD（DISP-01、MSP2807）--------------------------------------------------
// [資料] LCDWiki の外形図 MSP2807_Size.pdf（REV V1.0、sha256 ece2b5ea…511425d。
// 2026-11-29 に取り直して一致）。図を目で読んだ値で、測定値ではない。
// 横向きに置き、表示面を前に向ける（正本）。14 pin の header は、前から見て右の辺に
// ある（sensor-datasheet-notes.md）。ここでは x＝長い辺（header の側が +x）、
// z＝短い辺、原点＝基板の中心とする。「遠い端」は header と反対の短い辺。
LCD_PCB   = [86.00, 50.00, 1.60];   // [資料] 86.00(PCB)、50.00(PCB)、1.60(PCB)
// 取付穴。背面の図は 76.08(HOLE) と 44.00(HOLE)、遠い端から 3.00、長い辺から 3.00。
// #34 と #829 の最初のコメントの「78.08」は誤り（#829 の issuecomment-7249808717）。
// 作業リストの3（印刷して当てる）で確かめる。
LCD_HOLE_PITCH = [76.08, 44.00];    // [資料]
LCD_HOLE_FROM_FAR_END = 3.00;       // [資料]
LCD_HOLE_X = -LCD_PCB.x / 2 + LCD_HOLE_FROM_FAR_END + LCD_HOLE_PITCH.x / 2; // [計算] −1.96
LCD_HOLE_D     = 3.20;              // [資料] 4-∅3.20
LCD_HOLE_RING_D = 4.70;             // [資料] 4-∅4.70（図に併記。何の径かは図に書いていない）
LCD_SCREW      = 2.6;               // [資料] タッピンねじ 2.6×6（https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/829#issuecomment-7416437079。判断：TL（2026-12-04））。初めの M3 が LCD の ∅3.20 の取付穴に通ることは、2026-11-29 に所有者が現物で確かめた（作業セッション C への申告）
LCD_T_TOTAL    = 5.60;              // [資料] Total Thickness excluding Header ±0.2
LCD_H_HEADER   = 12.78;             // [資料] Total height (include Header)
// 表示の部品（タッチパネル）の外形。前の図の LCD TP：69.20 × 50.00、遠い端から 6.40。
LCD_PANEL = [69.20, 50.00];         // [資料]
LCD_PANEL_FROM_FAR_END = 6.40;      // [資料]
// 見える領域（LCD VA）：59.45 × 45.20、遠い端から 8.45、長い辺から 2.40。
LCD_VA = [59.45, 45.20];            // [資料]
LCD_VA_FROM_FAR_END = 8.45;         // [資料]
LCD_VA_X = -LCD_PCB.x / 2 + LCD_VA_FROM_FAR_END + LCD_VA.x / 2; // [計算] −4.825
// 表示の領域（LCD AA）：57.60 × 43.20、遠い端から 9.30、長い辺から 3.40。
LCD_AA = [57.60, 43.20];            // [資料]（sensor-datasheet-notes.md の値と一致）
LCD_AA_FROM_FAR_END = 9.30;         // [資料]

// --- 頭（正本の頭の外形から始める） -------------------------------------------
// [正本] 頭の外形は 幅 109 × 高さ 100（底板を含む）。頭の大きさは首の荷重と
// 当たる位置に効くので、当たる位置を出すまで、これを大きく超えない（TL の判断）。
HEAD_W = 109;
HEAD_H = 100;
HEAD_D = 60;     // [正本] 底板の奥行き 60 から始める。LCD は殻の中に入れる
HEAD_SHELL_H = 80; // [選択] 殻の高さ。その上の 20 を耳にして、全体を 100 に収める
HEAD_R = 10;     // [選択] 前から見た殻の角の丸め（作業リストの8の(2)。22 から小さくした）
HEAD_FRONT_R = 4; // [選択] 殻の前の面の4つの縁の丸め（作業リストの8の(2)）
assert(HEAD_FRONT_R >= WALL, "前の面の縁の丸めは、内側も同じ中心で丸めて壁の厚みを保つので、WALL 以上にする");
HEAD_AXIS_FROM_FRONT = HEAD_D / 2; // [正本] ホーンは底板の中央
EAR_BASE = 34;   // [選択] 耳の根元の幅
EAR_INSET = 8;   // [選択] 殻の横の端から耳の根元の外側まで
// 耳は前の面を立て、後ろだけを厚くして横から見て三角にする（作業リストの8の(2)）。値はコンセプト画像
// （pages/assets/deskcat-concept.jpg）を見て決めた目安で、測っていない（寸法の正本ではない）。
EAR_Y = HEAD_D * 0.4 - 6;  // [選択] 殻の前の面から、耳の前の面まで
EAR_LEN = 36;    // [選択] 耳の前の面から、根元の後ろの端まで
EAR_FRONT = 6;   // [選択] 耳の前の面から、根元の左右の幅がいちばん広い所まで
EAR_TIP_R = 4;   // [選択] 耳の先の丸め
// 頭の座標：x＝servo の軸から右、y＝軸から後ろ、z＝頭の底の下面から上
LCD_CENTER_Z = HEAD_SHELL_H / 2 + 2;   // [選択] 殻の高さの真ん中より少し上
LCD_PANEL_T = LCD_T_TOTAL - LCD_PCB.z; // [計算] 4.0。基板の前の面から表示の面まで
LCD_SCREW_HOLE_D = 2.5;    // [一般値＋余裕] ボスの下穴。タッピンねじ 2.6×6 が現物で合った（https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/829#issuecomment-7416437079）。硬すぎれば手で広げる
// LCD を留めるねじは、タッピンねじ 2.6×6（判断：TL（2026-12-04））。初めのなべ小ねじ M3×6 は、この下穴に入らなかった（https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/829#issuecomment-7406410438）。
// 2.6×6 で LCD を頭に留められ、顔の表に変化が出なかったことを、所有者が現物で確かめた（https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/829#issuecomment-7416846538）。
// 基板 1.60 とボス 4.0 を通ると先が 0.4 余り、前の壁に当たる。ボスの長さは表示の位置を決める値なので変えず、下穴を前の壁の中へ深くする（前の面は貫かない）。
LCD_SCREW_L = 6;            // [資料] タッピンねじ 2.6×6 の長さ（https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/829#issuecomment-7416437079）
LCD_PILOT_INTO_WALL = 1.0;  // [選択] 下穴を前の壁の中へ深くする量。ねじの先の余り 0.4 に 0.6 の逃げを足した
LCD_WALL_SKIN_MIN = 1.0;    // [一般値] 下穴の奥に残す前の壁の厚みの下限（前の面に穴やへこみを出さないため）
LCD_BOSS_D = LCD_HOLE_RING_D; // [選択] ボスの外径を図の ∅4.70 の円に収める（基板の部品に触れないため）
LCD_WINDOW_MARGIN = 0.5;      // [一般値] 窓を見える領域（VA）より片側で広げる量
HEAD_CABLE_SLOT = CABLE_SLIT_W; // [一般値＋余裕] 頭の底の、線を通す切り欠きの幅（ふたの切り込みと同じ束）
BACK_LIP = 4;    // [一般値] 頭の背のふたを差し込む縁の深さ
// 線の出口（頭の底の溝の前の端）の中心の、軸からの位置。溝は前の端から背の縁まで前後にまっすぐ開ける。回るものの線は軸の近くを通す（判断：TL、2026-12-01）。
// 版9 の初めの形は、出口を後ろの右（軸から約 33）に置き、首を ±90° 振ると LCD の線が約 19 足りなかった
// （線の余りの式の前提「出口は軸から 10 以内」と合わず、TL と C が見落としていた）。
// 軸から 10 以内は、ホーンの腕と中心の穴の上で開けられない。servo の本体の上（軸から角まで約 12.9、頭の底との
// 隙間 2.3）に束が来ると、首を回したとき束が頭と servo の間に挟まる（拘束）。そこで前の右の、腕と servo の上を
// 避ける所に置く。切り欠きは、ホーンの x の向きの腕の先より外（HEAD_CABLE_X − 幅/2 ≥ 腕の先＋1）を、前の端から
// 背の縁まで前後にまっすぐ開け、頭の中の束を背の開口から挿したまま滑り込ませる（判断：TL、2026-12-01）。
// 束は溝の中で頭に留める（LCD_TIE_HEAD）。留めないと束は溝の中のどこにでも止まりえて、首を回すと余りが無くなる。
HEAD_CABLE_X = 25;   // [選択] 切り欠きの中心の、軸から右
HEAD_CABLE_Y = -10;  // [選択] 切り欠きの前の端（出口）の中心の、軸から後ろ（負は前）
// ふたの線の切り込み：servo の切り抜きの右の縁から、右の縁まで横に入れる。軸からの前後の位置。
LID_SLIT_Y = -3;     // [選択] 線の余りが多く残る位置。束を滑るとみなした式で −6.5〜0 を比べ、±90° の余りは
                     // −6.5 で 12.5、−5 で 14.1、−3 で 15.1、−1 で 13.8、0 で 12.6 だった（2026-12-01。その後、留める形に変えた）
LID_SLIT_X0 = SG90_D / 2 + BOARD_GAP; // [計算] 切り込みの左の端（servo の切り抜きの右の縁。切り抜きとつなげる）
// LCD の線の余り（assembly.scad の lcd_slack_checks）。式は、線を LCD_WIRE_LEN とし、両端の根元を
// まっすぐ 10 立ててから、頭の中・首・胴の中をまっすぐの線で結ぶ。曲がりとたるみは式に無い。
LCD_WIRE_LEN = 200;        // [申告] 線そのものの長さ 20 cm（enclosure-and-neck.md の「線そのものの長さは 20cm の申告」）
LCD_WIRE_ROOT = 10;        // [選択] 挿し口の根元をまっすぐ立てる長さ（両端）
LCD_SLACK_MIN = [20, 12];  // [選択] ±45° と ±NECK_CABLE_MAX で残す余りの下限（判断：TL、2026-12-01）
// 束を両端で結束バンドで留める（判断：TL、2026-12-01）。束は溝と切り込みの中で滑るとはみなさない（摩擦と曲がりで
// 止まりうる）。両端とも、穴2つの間の橋に留めて束を縁の片方へ寄せ、束の位置が束の太さで決まる形にする（判断：TL）。
// 頭の側は、溝の右の床に前後に並べた穴2つの間の橋に留め、束を溝の右の縁へ寄せる（溝の左はホーンの x の腕の受けに掛かる）。
// ふたの側は、切り込みの前（LCD_TIE_SLIT_SIDE）の床に左右に並べた穴2つの間の橋に留め、束を切り込みの前の縁へ寄せる。
// 寄せる縁は、余りが多く残る側を数で選んだ。縁ごとに留め位置を選び直して比べ、束 5・6・7・8 のいちばん厳しい値で、
// 前の縁は ±45° 21.28・θmax 81、後ろの縁は いちばん良くて θmax 77・±45° 20.07 だった（2026-12-01。後ろの縁は頭 −8〜4・ふた 12.6〜22 を 0.5〜1 刻みの格子で
// 探し、最良は頭 y −1.5・ふた x 17）。後ろの縁は前の縁の 81 に届かないので、前の縁を選ぶ判断は変わらない。
LCD_TIE_HEAD_Y = -6.5;     // [選択] 頭の側の留め位置の y（軸から）。下の式で、束 5〜8 のいちばん厳しい首の角度の上限が
                           // いちばん大きくなる所（−8〜−5.5 と 14〜19 を 0.5 刻みで比べた。2026-12-01）
LCD_TIE_SLIT_X = 18;       // [選択] ふたの側の留め位置の x（軸から右）。同上
LCD_TIE_SLIT_SIDE = -1;    // [選択] ふたの側で束を寄せる切り込みの縁（−1＝前、1＝後ろ）。同上
LCD_TIE_TOL = 2;           // [選択] 留め位置の誤差（縁に沿う向きに）。余りは、この幅の最悪で数える（判断：TL）
LCD_TIE_HOLE_D = 3;        // [一般値] 結束バンド（幅 2.5 の見込み）を通す穴の径
LCD_TIE_HOLE_GAP = 2.5;    // [一般値] 穴の縁と溝・切り込みの縁の離れ、同じ側の2つの穴の間の橋の幅
// LCD の14本を束ねた太さ。測っていない（所有者がふたと頭を印刷する前に測る。README の作業リストの3）。
// 測るまでは、見込みの 7 の前後の 5・6・7・8 の4つで数え、確かめ（assembly.scad）はどの太さでも通す
// （いちばん厳しいもので止まる）。数えたのはこの4点だけで、間の太さ（7.5 など）は数えていない（余りは太さに対して
// 単調でない）。溝の幅・servo を避ける太さ・留め位置・余りに効く（判断：TL、2026-12-01）。
LCD_BUNDLE_DS = [5, 6, 7, 8]; // [選択] 数える太さ。測ったら、その値で数え直す（README）。数1つでも [ ] で囲む
assert(is_list(LCD_BUNDLE_DS) && len(LCD_BUNDLE_DS) > 0, "LCD_BUNDLE_DS は [ ] で囲んだ list にする（数1つでも [7.5] のように書く）");
// 線から決まる首の角度の上限。留め位置の誤差の最悪で、どの束の太さでも、余りが ±45° で LCD_SLACK_MIN[0]、
// この角度までで LCD_SLACK_MIN[1] 以上残る、いちばん大きい角度（SCAN_THETA で 46° から 1° 刻みで探して 81°。束 5 と 8 で決まる）から 1° 下げた
// （毎回の assert は 5° おき。1° おきは SCAN_THETA のときに assert する）
// （判断：TL）。`TBD`：モデルの値であり、束の太さを測って数え直し、通電せず出力軸も回さずに、ホーンを軸に付けずに（付いていれば外して）、頭を首の軸の位置で回して確かめるまで確定しない。
// #18 へは確定値ではなく上限の候補として申し送る（enclosure-and-neck.md）。
NECK_CABLE_MAX = 80;       // [計算]
LCD_HEADER_X = LCD_PCB.x / 2 - 2; // [選択] LCD の header の pin の x（基板の右の端から 2。測っていない）
LCD_HEADER_PINS = 14;      // [資料] MSP2807 の 14 pin
LCD_PATH_ALLOW = 1;        // [選択] B2 の挿し口が板の後ろの端に来て、束が J8 の曲げを避けて回る分（机の上の計算で 0.3）
// B2 の LCD の14本の挿し口：長辺の端の11列×2行（写真の読み取り。測っていない）。板の向き（どちらの長辺の、
// どちらの端か）は決めていないので、向きごとに数え（板の向きは1つ）、余りのいちばん少ない向きで見る。
B2_HOLE_EDGE = [3.3, 1.27]; // [選択] 長辺の縁から1行目まで、短辺の縁から1列目まで。写真の読み取りを採った（測っていない。
                            // 一般値でも余裕を足した値でもない）。作業リストの3で、B2 を当てて確かめる
B2_HOLE_SETS = [for (sx = [0, 1], sy = [0, 1]) [for (r = [0, 1], c = [0 : 10])
    [sx == 0 ? B2_POS.x + B2_HOLE_EDGE[0] + r * 2.54 : B2_POS.x + B2_PLAN.x - B2_HOLE_EDGE[0] - r * 2.54,
     sy == 0 ? B2_POS.y + B2_HOLE_EDGE[1] + c * 2.54 : B2_POS.y + B2_PLAN.y - B2_HOLE_EDGE[1] - c * 2.54]]]; // [計算] 向き4通り
B2_HOLE_Z = BB601_SIZE.z + LCD_WIRE_ROOT; // [計算] B2 の挿し口から根元を立てた点の高さ

// --- ESP32（MCU-01、B1 に挿す） ----------------------------------------------
ESP32_SIZE = [54.4, 27.9];  // [資料] 秋月の製品ページ
ESP32_H_ON_B1 = 8;          // [測定] 所有者が 2026-11-29 に測った（PM の記録、TL の中継。道具の申告なし）。B1 の上面から、いちばん高い部品の上まで。上へ出る線は含まない（下限）
ESP32_WIRE_SPACE = 15;      // [一般値＋余裕] ESP32 の上へ出るジャンパー線と、その曲げの分。測らない。作業リストの3で確かめる

// --- 見た目だけの形（コンセプト画像に寄せる。部品の固定と首には関わらない） ---
// 脚（作業リストの8の(3)）：香箱座りに合わせる。形の手本は、所有者が 2026-12-01 に示した絵2枚と、下から見た
// 図に引いた線（C のセッション）。左右対称にする。胴は脚の上に載り、脚の間を空気が通る。
//   前足：外の後ろから胸の側の縁へ出て、そこで丸く折れて内の後ろへ戻る、くの字の太い腕
//   後ろ足：外の前から内の後ろへ、斜めに寄っていく太い足
// 脚はどれも胴の外形（上から見た四角）の内側に収め、横・前・後ろへはみ出させない。肉球は付けない。
// 値は絵と線を見て決めた目安で、測っていない。
LEG_H = 14;           // [選択] 胴の底から机まで
// 脚は、上から見た円 [x, y, r] の列を、隣どうしで包んでつないだ形 [[[x, y, r], ...], rz]。断面は、上から見た半径 r と、
// 高さの半径 rz の楕円で、中心を机から LEG_SINK × rz に置き、下を机の面で平らに切る。
// 胴の中へ出た所は殻のくり抜きで消える。
LEG_SINK = 0.75;      // [選択] 楕円の中心の高さ（rz に対する比）。下の 1 − 0.75 を切って平らな底にする
FORE_BEND = [[12, 17.5], [32, 1.5], [48, 34.5]]; // [選択] 左の前足の外の後ろの端、折れ目を引き寄せる点、内の後ろの端（右は鏡）
LEG_R = 13.5;         // [選択] 脚の太さの半分（上から見た。前足と後ろ足で同じ）
FORE_R = LEG_R;
FORE_N = 6;           // [選択] 前足の曲がりを分ける数（多いと書き出しでメモリが足りなくなる）
// [計算] 3点の2次ベジェ曲線で折れ目を丸める
function bez(q, t) = (1 - t) * (1 - t) * q[0] + 2 * t * (1 - t) * q[1] + t * t * q[2];
FORE_PTS = [for (i = [0 : FORE_N]) let(b = bez(FORE_BEND, i / FORE_N)) [b.x, b.y, FORE_R]];
FORE_RZ = 10;         // [選択] 前足の高さの半分
HIND_PTS = [[16, 88, LEG_R], [40, 134, LEG_R]];          // [選択] 左の後ろ足の外の前の端と内の後ろの端（右は鏡）
HIND_RZ = 9;          // [選択] 後ろ足の高さの半分
function mirror_pts(ps) = [for (p = ps) [BODY_IN.x - p.x, p.y, p[2]]];
// 脚の一覧
LEGS = [[FORE_PTS, FORE_RZ], [mirror_pts(FORE_PTS), FORE_RZ], [HIND_PTS, HIND_RZ], [mirror_pts(HIND_PTS), HIND_RZ]];

