//! 接触eventから表情と首の動きの意図を決め、時間でneutralへ戻す。
//!
//! # 範囲
//!
//! 含むもの:
//!
//! - 感情の状態（[`Expression`]）と、接触event（[`ContactEvent`]）による遷移
//! - 判断の出力（[`Reaction`]）。表情の名前と、首の動きの**意図**（[`MotionIntent`]）
//! - 時間の進行でneutralへ戻ること（[`Mind::tick`]）
//! - 同じ種類のeventが短い間隔で続いたときの抑制と、その計数（[`Counters`]）
//! - ローカル独り言の文候補と頻度制限（[`LocalSpeech`]）
//! - 温湿度・気圧・揺れ・時刻による吹き出し・表情・首振りの要求（[`Companion`]）
//!
//! 含まないもの:
//!
//! - serial、file、network、GPIO、GUI。**時計も読まない。**時刻は呼び出し側が
//!   [`Millis`]で渡す。同じ入力列から必ず同じ出力列が出る
//! - wire形式（`deskcat_core::protocol`）への変換。`apps/deskcatd`が持つ
//! - 首の角度、速度、回数。サーボの安全制限は、設計上ESP32が強制する分担である（AGENTS.mdのプロジェクト境界）
//! - 表情の見た目
//! - protocolの`(sid, id)`による重複の判定。`serial`の責務である。
//!   ここで抑えるのは、別の`id`で短い間隔に届いた同じ種類のeventである
//!
//! # 遷移
//!
//! | 入力 | 表情 | 首の意図 |
//! |---|---|---|
//! | [`ContactEvent::HeadTouched`] | [`Expression::Happy`] | [`MotionIntent::Sway`] |
//! | [`ContactEvent::Tapped`] | [`Expression::Surprised`] | [`MotionIntent::Sway`] |
//! | 保つ時間（[`Timing`]）の経過 | [`Expression::Neutral`] | なし |
//!
//! 受け付けたeventは今の表情を上書きし、保つ時間を測り直す。
//!
//! **自分の首振りの振動をtapと読むと、首を振り続ける。**そのため呼び出し側（`daemon`）は、首振りを送ってから
//! `motion_settle_ms`の間（[`Companion::in_own_motion`]）のtapでは、首振りを送らない。
//!
//! # 残っている相互作用（このmoduleでは抑えない）
//!
//! **[`MotionIntent::Sway`]の振動を加速度がtapとして拾うと、[`ContactEvent::Tapped`]が
//! `Happy`を`Surprised`で上書きしうる。**このmoduleはmotionがいつ終わるかを知らない
//! （完了eventは無い）。どこで抑えるか（ESP32のclassifierか`deskcatd`か）は#22で決める。

mod companion;
mod local_speech;
mod mind;

pub use companion::{
    Ambient, Bubble, Companion, Config, Counters as CompanionCounters, Face, LocalMinutes,
    NeckRequest, Output,
};
pub use local_speech::{LOCAL_SPEECH_LINES, LocalSpeech, SpeechCounters};

pub use mind::{
    ContactEvent, Counters, EventCounts, Expression, Millis, Mind, MotionIntent, Reaction, Timing,
};
