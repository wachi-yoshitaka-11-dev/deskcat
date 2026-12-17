# 共通Rust crate

このディレクトリには、firmwareとhostが共有するlibraryを置く。Piだけが使うcode（serial・domain・config）は、#903で[`apps/deskcatd`](../apps/deskcatd/README.md)のmoduleへ移した。

| crate | 責務 | 状態 |
|---|---|---|
| [`deskcat-core`](deskcat-core/src/lib.rs) | firmwareとhostが共有する、busを知らない純粋なlogic（#903）。`no_std`で、`alloc`を使う。[`protocol`](deskcat-core/src/protocol/README.md)：ESP32–Pi間のmessage型、serialization、byte列からの上限付き受信、duplicate履歴（#9、#10、#19）。`face`：`set_expression`の表情の図形（矩形の列）、受理の判定の順序、帯への分け方（#21）。`sensor::tap`：ADXL345のtap検出の設定値、`INT_SOURCE`の読み方、`tapped`を送ってよいかの判定（#21）。`sensor::accel`：ADXL345の連続測定の設定値、復号、窓ごとの統計（#15）。`sensor::touch`：XPT2046の制御byteと3 byte応答の復号、撫での状態機械（しきい値は呼び出し側が渡す。#14）。`sensor::env`：BME280の補償（#16）。`safety`：servoのhard limitとtrajectory limiting、通信断の検知、motionの振り分け（値は持たず、呼び出し側から受け取る。#19、#20）。`servo_angle`：首のservoの角度規約（度と制御pulse幅の対応。安全制限でもcalibrationでもない。#18）。LCD・SPI・I2Cを知らない | 作成済み（#903で`deskcat-face`・`deskcat-tap`・`deskcat-accel`・`deskcat-touch`・`deskcat-env`・`deskcat-protocol`・`deskcat-servo`を束ねた） |

各Cargo packageは、最初の着手可能なIssueを実装するときに作成する。作成したcrateはroot `Cargo.toml`の`members`へ追加する。ただし、Piだけが使うcodeはcrateにせず、`apps/deskcatd`のmoduleとして置く（#903）。
