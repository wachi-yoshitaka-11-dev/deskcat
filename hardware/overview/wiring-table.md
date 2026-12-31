<!-- generate.py が生成する。手で直さない。 -->
# 全体の配線（最終形のつながり）

ブレッドボード（B1・B2・B3）、電源の基板 `PROTO-02`、Pi、サーボ、LCD、AC アダプター M-12001 の、**最終形のつながり**である。この表は配線・通電の許可ではない。つながりの正本は回路図 [`../deskcat.kicad_sch`](../deskcat.kicad_sch) で、この表と [`layout.svg`](layout.svg) は、回路図から書き出した netlist（[`deskcat-netlist.xml`](deskcat-netlist.xml)）から生成する。位置は胴の中の位置関係（[enclosure-and-neck.md](../../docs/hardware/enclosure-and-neck.md) の`物理的な完成形`）だけで、寸法は表さない。電源の基板は未実装の計画である（[universal-board/plan.md](../universal-board/plan.md)、#405）。X1〜X3（Pi との UART の2本と GND の線）は、案Bの構成では #809 で決まるまでつながない（power-budget.md の`案Bを採る条件`の(e)。X3 の扱いは #803）。

**描かない物：**#18 の試験の間だけの物（端子台S、`PSU-BENCH-01`、試験用の負荷、試験用の shunt）。[`../bench-18/`](../bench-18/wiring-table.md) にある。

## まとまりと置き場所

| まとまり | 何 | 置き場所 | 回路図の参照番号 |
|---|---|---|---|
| LCD | LCD（DISP-01） | 頭。背板の前の面（ふたの上、サーボの前寄り） | J1 |
| SERVO | サーボ（SERVO-01） | ふたの上の天板。軸は幅の真ん中の前寄り | M1 |
| PROTO-02 | 電源の基板 PROTO-02 | 右の壁の内側の前寄りに立てる | C1、C2、F1、J5、J6、J7、J8、Q1、R18、R20、W1 |
| M-12001 | AC アダプター M-12001 | 後ろの壁の下の右寄りの切り欠きから線が入る | PS1 |
| Pi | Raspberry Pi Zero W | 右の後ろの床に寝かせる | J4、J9 |
| B2 | B2（BB-601。LCD の14本を受ける） | 床の右前 | R1、R2、R3、R6 |
| B1 | B1（EIC-3901。ESP32） | 床の左前 | D1、D2、R4、R5、R7、R8、R9、R12、R13、R14、R15、R16、R17、R19、U1 |
| B3 | B3（BB-601。ENV-01・ACCEL-01） | 床の真ん中の後ろ | J2、J3、R10、R11 |

## 線（まとまりの間）

板どうしの線（S）と、LCD への首の14本（番号は `J1` の pin）は、[結線表](../breadboard-rebuild/wiring-table.md)にある。

| ID | 節点 | 端1 | 端2 | 線 |
|---|---|---|---|---|
| X1 | `PI-UART-TX-Pi` | B1 | Pi（J4 pin 8） | X1（B1:D5 → Pi の header pin 8（GPIO14 `TXD`）） |
| X2 | `PI-UART-RX-Pi` | B1 | Pi（J4 pin 10） | X2（B1:D6 → Pi の header pin 10（GPIO15 `RXD`）） |
| X3 | `GND` | B1 | Pi（J4 pin 39） | X3（B1:A18 → Pi の header pin 39（GND）） |
| X4 | `SERVO-SIG` | B1 | SERVO（M1 pin yellow） | X4（B1:D7 → サーボの plug の黄の穴） |
| P1 | `5V-IN` | M-12001（PS1 pin +） | PROTO-02（J5 pin +） | M-12001 の線（Micro-B の手前で切った導体） |
| P2 | `GND` | M-12001（PS1 pin -） | PROTO-02（J5 pin -） | M-12001 の線（同上） |
| P3 | `5V-NODE` | PROTO-02（J6 pin +） | SERVO（M1 pin red） | サーボの赤（サーボの plug に挿した jumper wire を J6 に挟む）。J6 から給電する前に、power-budget.md の`サーボ接続前`が求める`通電前の配線確認手順`の行を通す |
| P4 | `ADC-SHUNT` | PROTO-02（J6 pin -） | SERVO（M1 pin brown） | サーボの茶（同上）。節点は shunt のサーボ側（`/ADC-SHUNT`） |
| P5 | `5V-NODE` | PROTO-02（J7 pin +） | Pi（J9 pin VBUS） | `CABLE-PI-PWR-01`（`109314` を切った導体）→ Pi の `PWR IN` |
| P6 | `GND` | PROTO-02（J7 pin -） | Pi（J9 pin GND） | `CABLE-PI-PWR-01`（同上） |
| P7 | `5V-NODE` | PROTO-02（J8 pin +） | B1（U1 pin J2-19） | ESP32 の 5V pin へ（案B）。線とつなぎは TBD（T3）。決まるまで J8 から ESP32 へ給電しない |
| X5 | `GND` | PROTO-02（J8 pin -） | B1（U1 pin J2-14） | 共通 GND の戻り（plan.md の A7）。J8− が star point へ直結する。ESP32 board の GND pin へ直接つなぐ。線とつなぎは TBD（T3）。B1 のレールの GND と ESP32 の GND のつなぎには、周辺 module の 3V3 の枝と ADC-5V の分圧の戻り（R9）の電流が流れる（扱いは #809） |
| P8 | `ADC-SHUNT` | PROTO-02（W1 pin 1） | B1（U1 pin J2-7） | `ADC-SHUNT`（GPIO32）へ。`111641` 1本をふた側へ通す（`W1`。道は [plan.md](../universal-board/plan.md#基板から出る線) の W1 の行）。GPIO32 につなぐ前に、power-budget.md の`サーボ接続前`が求める`通電前の配線確認手順`の行を通す |

## 決まっていない所（TBD）

| ID | 間 | 何 |
|---|---|---|
| T2 | B2 – LCD | LCD の VCC（pin 1）の電圧：今の構成（3V3 pin、J1 開放）は #461 の承認範囲で、段階Cへ広げない（段階Cでは DISP-01 を使わない）。最終は、`HW-TBD-024`・`HW-TBD-025`(a) と回路図の版の一致が揃えば #809 |
| T3 | PROTO-02 – B1 | J8 の枝（P7・X5）の線とつなぎの部材（ブレッドボードの接点とジャンパー線は使わない）と、案Bで 5V-NODE に載る B1 上の要素（power-budget.md の`案Bを採る条件`(d)）の扱い：#809。決まるまで J8 から ESP32 へ給電しない |
