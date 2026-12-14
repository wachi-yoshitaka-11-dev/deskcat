# Conformance fixture

`docs/protocol/esp32-pi-protocol.md` §12が要求する共有fixtureを置く。

**Rust側に期待値を埋め込まず、言語に依存しないJSON fileとして持つ。**
`docs/protocol/esp32-pi-protocol.md` §12（必須fixtureとtest）が、環境が許す範囲で、hostとfirmwareの両実装が同じfixtureを
使うよう求めているためである。コードを共有するかどうかによらず両側が読めるよう、言語に依存しない形にする。firmware側の実装
（Issue #10）は、この同じfileを読んで検証する。

## File

| File | 内容 |
|---|---|
| `valid.json` | decodeに成功し、round-tripできるline |
| `invalid.json` | 分類済みerror codeで失敗するline |
| `framing.json` | byte列を受信器へ流したときの結果の並び（#10） |

`valid.json`と`invalid.json`は次の形を持つ。`framing.json`は別の形であり、下に節を分ける。

```json
{ "fixture_schema": 1, "cases": [ ... ] }
```

`fixture_schema`はこのfile形式のversionであり、wire protocolの`v`とは無関係である。
形式を変えるときは値を上げ、読み手側の対応を同時に更新する。

### `valid.json`のcase

| Key | 意味 |
|---|---|
| `name` | case名。file全体で一意 |
| `line` | wire上のline。改行を含む |
| `canonical` | `true`なら、再encodeした結果がbyte単位で`line`と一致しなければならない |
| `expect.type` | 期待するmessage type |
| `expect.sid` / `expect.id` | 期待するenvelope identity |
| `note` | 任意。そのcaseが何を固定しているか |

`canonical`が`false`なのは、未知の追加payload fieldを含むcase（§3によりdecodeで無視され、
再encodeで落ちる）、省略可のfieldに`null`を置いたcase（§3により省略と同じに扱われ、
再encodeで落ちる）、CRLFで終わるcase（再encodeでは`\n`になる）である。
これらは値の一致だけを要求する。

### `invalid.json`のcase

| Key | 意味 |
|---|---|
| `name` | case名。file全体で一意 |
| `line` | wire上のline |
| `expect_error` | §7のerror code文字列 |
| `note` | 任意 |

### `framing.json`

`valid.json`／`invalid.json`の`line`はJSON文字列である。**したがってinvalid UTF-8も、
byte単位の分割も表現できない。**形が根本的に違うため、既存fileの`fixture_schema`を上げるのではなく
別fileにした。`fixture_schema`はfileごとの形式versionなので、この新fileは`1`から始まる。

```json
{ "fixture_schema": 2, "cases": [ ... ] }
```

| Key | 意味 |
|---|---|
| `name` | case名。file全体で一意 |
| `note` | そのcaseが何を固定しているか |
| `capacity` | bodyの最大byte数。省略時は`MAX_LINE_BODY_BYTES` |
| `chunks` | 1回のreadに相当するbyte列の並び |
| `expect` | 期待する結果の並び |
| `expect_pending_bytes` | 全chunkを流し終えた時点で、bufferに残っているbody byte数 |

`chunks`の各要素は`utf8`と`hex`の**どちらか一方だけ**を持つ。ASCIIのcaseを読めるまま保ちつつ、
invalid UTF-8をhexで表せるようにするためである。両方書くと同じbyte列の正本が2つになる。
`framing_fixture_chunks_have_exactly_one_encoding` testが検査する。

`expect`の各要素は`outcome`で形が決まる。

| `outcome` | Key |
|---|---|
| `frame` | `type`、`sid`、`id` |
| `rejected` | `code`（§7）、`cause` |

`cause`は`invalid_utf8`／`decode`／`oversize`のいずれかである。§4.6がUTF-8とJSONの不正を
まとめて`parse_errors`とするため、`code`だけでは受け入れ条件「Invalid UTF-8とJSONを分類できる」を
fixtureから確認できない。`cause`はそのためにある。

#### 切り方を変えても結果は変わらない

`framing.json`の中心的な不変条件である。runnerは各caseを、**`chunks`のとおり／全部まとめて1回／
1 byteずつ／すべての2分割**の4通りで回し、同じ`expect`の並びを要求する。§12が求める
「すべてのbyte境界で分割したmessage」を、Rustのtest codeではなくfixtureの契約として置くためである。
firmware側の実装も同じ義務を負う。

`capacity`をcase単位で持たせているのは、oversizeのcaseを`MAX_LINE_BYTES`から切り離すためである。
`capacity: 64`なら超過caseが人の読める長さで書ける。§2の候補値が動いてもfixtureは生き残る。

## 分担

§12.1は、§12の一覧と表を5群に分ける。**このdirectoryが持つのはSchema群とFraming／parse群の2群である。**
残る群は共有fixtureにしない。理由と、どこで確かめるかは§12.1の表が正本である。

| 群 | 対象 | 置き場 |
|---|---|---|
| Framing／parse | 分割受信、CRLF、invalid UTF-8、line長境界 | **作成済み。**line長境界とCRLFは#9、byte単位の分割受信とinvalid UTF-8は#10（`framing.json`） |
| Schema | envelope、type固有payload、上限、未知version／type | **作成済み。**#9（`valid.json`、`invalid.json`） |
| Session判定 | 遷移の成否、`stale_session`、retired session、再送 | このdirectoryに置かない。各側のtestが持つ（§12.1） |
| Budgetと応答 | 受理上限、遷移budget／cooldown、予約枠、送出上限 | このdirectoryに置かない。値が`PROTO-TBD-011`／`012`／`017`で未確定のため、決まるまで作らない（§12.1） |

## protocolのtestの名前

`docs/protocol/esp32-pi-protocol.md`の§12の項目のうち、test・fixtureのcaseが期待結果をすべて持つものを、ここに置く。
期待結果は右の列のtestとcaseが持つ。testが期待結果の一部しか持たない項目と、testの無い項目は§12にある。

### 共有fixtureが持つ項目

| 項目 | test・fixtureのcase |
|---|---|
| 受け入れるすべてのmessage type | `valid_fixtures_decode_as_expected`、`valid_fixtures_round_trip`（`crates/deskcat-core/tests/protocol_conformance.rs`）、`valid.json`の各typeのcase |
| すべてのbyte境界で分割したmessage | `valid_fixtures_decode_when_split_at_every_byte_boundary`（`crates/deskcat-core/tests/protocol_conformance.rs`）、`framing_fixtures_hold_for_every_chunking`（`crates/deskcat-core/tests/protocol_framing.rs`） |
| 1回のreadに含まれる複数message | `valid_fixtures_decode_when_concatenated_into_one_read`（`crates/deskcat-core/tests/protocol_conformance.rs`）、`framing.json`の`two_lines_in_one_read` |
| CRLF入力 | `valid.json`の`crlf_line_ending`、`framing.json`の`crlf_*` |
| Invalid UTF-8 | `framing.json`の`invalid_utf8_*` |
| Invalid JSON | `invalid.json`の`not_json`・`top_level_*`、`framing.json`の`invalid_json_then_valid_line` |
| Field不足 | `invalid.json`の`missing_envelope_*`、`missing_*`を含むpayloadのcase |
| 不正なfield type | `invalid.json`の`envelope_v_wrong_type`、`*_wrong_type`、`*_not_a_*`、`payload_is_null`・`payload_is_number` |
| 未知のversion | `invalid.json`の`unsupported_major_version`、`unsupported_version_takes_precedence_over_unknown_type` |
| 未知のtype | `invalid.json`の`unknown_message_type` |
| 最大値と同じ長さのline | `valid.json`の`line_at_maximum_length`、`framing.json`の`body_at_capacity` |
| 最大値を1 byte超えるline | `invalid.json`の`line_one_byte_over_maximum`、`framing.json`の`body_one_byte_over_capacity` |

### 各側のtestが持つ項目

左の列は§12の表の「Fixture setup」である。

| Fixture setup | test |
|---|---|
| 直前の1件の`sid`で**以前処理済みだった**`hello`の`(sid, id)` | `a_startup_hello_from_the_previous_sid_is_stale_and_does_not_switch_back`（`crates/deskcat-core/tests/protocol_pi_session.rs`） |
| Piが`play_motion`を送った | `play_motion_is_not_tracked_and_never_resent`（`apps/deskcatd/src/serial/peer.rs`） |
| `rate_limited`で拒否された`hello` | `cell_hello_rate_limited_is_resent_with_the_same_id_after_the_cooldown`（`apps/deskcatd/tests/daemon.rs`） |
| `rate_limited`で拒否された`hello`を回数の上限まで再送 | `cell_hello_rate_limited_budget_is_finite`（`apps/deskcatd/tests/daemon.rs`） |
| `reply_sid`と`reply_to`が現在の未完了commandに一致し、envelopeの`sid`も現在の相手sessionであるACK | `correlate_ack_matches_a_pending_request`（`apps/deskcatd/src/serial/peer.rs`） |
| 上限値の`id`が通常のmessageへ払い出された状態 | `the_maximum_id_is_reserved_and_never_allocated_as_an_ordinary_id`（`apps/deskcatd/src/serial/ids.rs`） |
| PiがESP32の`sid`を覚える前に`boot`を受けた | `a_first_boot_establishes_the_esp32_sid`（`apps/deskcatd/src/serial/peer.rs`）、`a_boot_sends_nothing_and_the_hello_ok_sends_get_status_and_tracks_it`（`apps/deskcatd/tests/serial_simulator.rs`） |
| PiがESP32の`sid`を覚える前に、Piの`hello`へのACKを受けた | `a_hello_ack_before_the_boot_establishes_the_esp32_sid_and_is_correlated`（`apps/deskcatd/tests/serial_simulator.rs`） |
| 通常commandが`stale_session`で拒否された（Piが受ける） | `stale_session_on_a_command_asks_for_a_restart_without_a_new_hello`（`apps/deskcatd/tests/daemon.rs`） |

## 追加するときの規則

- `name`はfile全体で一意にする。`fixture_case_names_are_unique`（`valid.json`・`invalid.json`）、`framing_fixture_case_names_are_unique`（`framing.json`）のtestが検査する。
- 期待値をRust側のtest codeへ書かない。fileへ書く。
- 上限の境界は「ちょうど」と「1 byte超過」を対にして入れる。片方だけでは境界を固定できない。
- **string上限のcaseはASCIIだけで書かない。**上限はUTF-8 byte長であって文字数ではない。
  ASCIIだけでは両者が一致するため、byte数を文字数と取り違えた実装をfixtureが検出できない。
  `multibyte_string_over_limit_but_under_char_count`が、その取り違えを名指しで失敗させる。
- `line`のbyte長に意味があるcaseは、手計算せず生成して確認する。
- case を削るときは`fixtures_are_not_empty`／`framing_fixtures_are_not_empty` testの下限も
  一緒に見直す。下限は、fixtureが空でもtestが成功してしまう事故を防ぐためにある。
- `framing.json`のbyte長に意味があるcaseは、`capacity`との関係が分かるように`note`へ書く。
  境界のcaseは「ちょうど」と「1 byte超過」を対で置く。
