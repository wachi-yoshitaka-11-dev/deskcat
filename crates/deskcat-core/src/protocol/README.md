# `deskcat_core::protocol`

ESP32–Raspberry Pi protocolのRust実装。

**wire仕様の正本は[`docs/protocol/esp32-pi-protocol.md`](../../../../docs/protocol/esp32-pi-protocol.md)である。**
このmoduleは仕様を置き換えない。仕様がDraftである間、`v: 1`が一致してもwire互換は保証されず、
互換の根拠は[共有fixture](../../tests/fixtures/README.md)の一致である。

実装の説明はcodeのdocが持つ（`cargo doc --open`で読む）。

| file | 持つもの |
|---|---|
| `mod.rs` | 範囲（含むもの、含まないもの） |
| `message.rs` | message typeと、型を起こしていないものの理由 |
| `decode.rs` | 検証の順序と、失敗時のcode |
| `framing.rs`、`receiver.rs` | byte列からlineを組み立てる受信器 |
| `pi_session.rs` | ESP32が持つPi sessionの判定 |
| `limits.rs` | 上限の値と、string上限が行長を保証しないこと |

検証のcommandは[検証済みコマンド](../../../../docs/toolchains/verified-commands.md)が持つ。
