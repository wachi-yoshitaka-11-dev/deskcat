# 共通Rust crate

このディレクトリには、host workspace用のlibraryを置く。

| crate | 責務 | 状態 |
|---|---|---|
| [`deskcat-protocol`](deskcat-protocol/README.md) | ESP32–Pi間のmessage型、serialization、byte列からの上限付き受信 | 作成済み（#9、#10） |
| [`deskcat-serial`](deskcat-serial/README.md) | host側のserial session。上限付きI/O、切断の観測、再接続の上限とrate limit、上限のある送信queue。**実deviceのopenは含まない** | 作成済み（#11） |
| [`deskcat-core`](deskcat-core/src/lib.rs) | firmwareとhostが共有する、busを知らない純粋なlogic（#903）。attributeは`no_std`だが、`face`が`deskcat-protocol`の型を使うため、protocolを通して`std`を引く（#903の作業リスト3でprotocolをこのcrateへ移すと解ける）。`face`：`set_expression`の表情の図形（矩形の列）、受理の判定の順序、帯への分け方（#21）。`sensor::tap`：ADXL345のtap検出の設定値、`INT_SOURCE`の読み方、`tapped`を送ってよいかの判定（#21）。`sensor::accel`：ADXL345の連続測定の設定値、復号、窓ごとの統計（#15）。`sensor::touch`：XPT2046の制御byteと3 byte応答の復号、撫での状態機械（しきい値は呼び出し側が渡す。#14）。`sensor::env`：BME280の補償（#16）。LCD・SPI・I2Cを知らない | 作成済み（#903で`deskcat-face`・`deskcat-tap`・`deskcat-accel`・`deskcat-touch`・`deskcat-env`を束ねた） |
| [`deskcat-domain`](deskcat-domain/README.md) | 感情、接触event、行動判断、純粋ロジック | 作成済み（#491） |
| `deskcat-config` | 型付き設定と検証 | 予定 |
| `deskcat-api` | 文章生成の境界とfallback動作 | 予定 |
| `deskcat-storage` | snapshot、event log、rotation、復旧 | 予定 |

各Cargo packageは、最初の着手可能なIssueを実装するときに作成する。作成したcrateはroot `Cargo.toml`の`members`へ追加する。
