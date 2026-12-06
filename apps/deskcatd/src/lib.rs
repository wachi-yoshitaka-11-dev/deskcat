//! `deskcatd`のlibrary部分。接触eventから表情を決め、ESP32へ送る。
//!
//! wire仕様の正本は`docs/protocol/esp32-pi-protocol.md`、感情の判断は[`domain`]、
//! serial linkと送受信の相関は[`serial`]である。**ほかのmoduleで再実装しない。**
//! [`domain`]・[`serial`]・[`config`]は、Piだけが使うのでこのcrateのmoduleに置く。残りのmoduleが持つのは、それらをつなぐ呼び出し側（linkの一生）と、[`cloud_speech`]である。[`cloud_speech`]はClaudeで独り言を生成し、1日の予算の上限を強制して、その状態を予算fileへ永続化する。
//!
//! # 範囲
//!
//! 含むもの:
//!
//! - `sid`の選び方（[`sid`]）
//! - 欲しい表情と、ESP32が出している表情の同期（[`expression_sync`]）
//! - 要求への結果を振る舞いへ写す分類（[`disposition`]）
//! - linkの1周（[`daemon`]）。受信、再送、感情の時間進行、送信、終了の判断
//! - Claudeでの独り言の生成と、その1日の予算の強制と永続化（[`cloud_speech`]）
//! - 引数の解析（[`cli`]）、起動からの期限（[`watchdog`]）、loop（[`runner`]）。実体は`src/main.rs`が渡す
//!
//! 含まないもの:
//!
//! - 首の動きの値。変換のコードは[`motion`]にあるが、値は`PROTO-TBD-008`で未決のため`play_motion`は送らない（`Mind`の首の意図も`Companion`の首振り（揺れ・休憩）も同じ経路で、送らずに数える。寝ている間は出さない）
//! - Pi実機での確認

pub mod cli;
pub mod cloud_speech;
pub mod config;
pub mod daemon;
pub mod disposition;
pub mod domain;
pub mod expression_sync;
pub mod motion;
pub mod runner;
pub mod serial;
pub mod sid;
pub mod watchdog;
