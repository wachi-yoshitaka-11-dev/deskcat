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
| `duplicate.json` | duplicate履歴へ記録・照会したときの結果の並び（#999） |

`valid.json`と`invalid.json`は次の形を持つ。`framing.json`と`duplicate.json`は別の形であり、下に節を分ける。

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
{ "fixture_schema": 1, "cases": [ ... ] }
```

| Key | 意味 |
|---|---|
| `name` | case名。file全体で一意 |
| `note` | そのcaseが何を固定しているか |
| `capacity` | bodyの最大byte数。省略時は`MAX_LINE_BODY_BYTES` |
| `prefix_budget` | 任意。oversize時にidentity復元へ渡すprefixのbyte数。省略時は行buffer全体 |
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
| `rejected` | `code`（§7）、`cause`、任意の`identity`（`[sid, id]`）と`type` |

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

### `duplicate.json`

`deskcat_core::protocol::DuplicateHistory`（現在sessionのduplicate履歴。§8手順8、§9）の判定を固定する。
hostとfirmwareが同じ実装を使うため、同じfileで両側を検証できる。

```json
{ "fixture_schema": 1, "cases": [ ... ] }
```

| Key | 意味 |
|---|---|
| `name` | case名。file全体で一意 |
| `note` | そのcaseが何を固定しているか |
| `capacity` | 保持件数の上限 |
| `retention_ms` | 保持期間（ms） |
| `steps` | 履歴への操作の並び。先頭から順に行う |

保持件数と保持期間は`PROTO-TBD-005`で未確定のため、**caseごとにfixtureが持つ。**`framing.json`の`capacity`と同じく、
値を先取りせず、境界を人の読める大きさで書くためである。

`steps`の各要素は`op`で形が決まる。

| `op` | Key | 意味 |
|---|---|---|
| `record` | `id`、`now_ms`、`result` | `id`を処理し、結果`result`（文字列）を記録する |
| `lookup` | `id`、`now_ms`、`expect`、`result` | 照会の結果が`expect`（`new`／`replay`／`expired`）であること。`result`は`replay`のときだけ置き、replayされる結果と一致すること |
| `len` | `expect` | 保持しているentryの件数 |
| `clear` | なし | 異なる`sid`へのsession遷移を確定したときの破棄 |

`result`は結果の中身を区別するためだけの文字列であり、wireのACKの形ではない。

## 分担

§12.1は、§12の一覧と表を5群に分ける。**このdirectoryが持つのはSchema群、Framing／parse群、Duplicate replay群の3群である。**
残る2群は共有fixtureにしない。理由と、どこで確かめるかは§12.1の表が正本である。

| 群 | 対象 | 置き場 |
|---|---|---|
| Framing／parse | 分割受信、CRLF、invalid UTF-8、line長境界 | **作成済み。**line長境界とCRLFは#9、byte単位の分割受信とinvalid UTF-8は#10（`framing.json`） |
| Schema | envelope、type固有payload、上限、未知version／type | **作成済み。**#9（`valid.json`、`invalid.json`） |
| Duplicate replay | 同一`(sid, id)`のretry、保持結果の返却、失われた結果、session遷移での破棄 | **作成済み。**#999（`duplicate.json`） |
| Session判定 | 遷移の成否、`stale_session`、retired session、再送 | このdirectoryに置かない。各側のtestが持つ（§12.1） |
| Budgetと応答 | 受理上限、遷移budget／cooldown、予約枠、送出上限 | このdirectoryに置かない。値が`PROTO-TBD-011`／`012`／`017`で未確定のため、決まるまで作らない（§12.1） |

## 追加するときの規則

- `name`はfile全体で一意にする。`fixture_case_names_are_unique`（`valid.json`・`invalid.json`）、`framing_fixture_case_names_are_unique`（`framing.json`）、`duplicate_fixture_case_names_are_unique`（`duplicate.json`）のtestが検査する。
- 期待値をRust側のtest codeへ書かない。fileへ書く。
- 上限の境界は「ちょうど」と「1 byte超過」を対にして入れる。片方だけでは境界を固定できない。
- **string上限のcaseはASCIIだけで書かない。**上限はUTF-8 byte長であって文字数ではない。
  ASCIIだけでは両者が一致するため、byte数を文字数と取り違えた実装をfixtureが検出できない。
  `multibyte_string_over_limit_but_under_char_count`が、その取り違えを名指しで失敗させる。
- `line`のbyte長に意味があるcaseは、手計算せず生成して確認する。
- case を削るときは`fixtures_are_not_empty`／`framing_fixtures_are_not_empty`／`duplicate_fixtures_are_not_empty` testの下限も
  一緒に見直す。下限は、fixtureが空でもtestが成功してしまう事故を防ぐためにある。
- `framing.json`のbyte長に意味があるcaseは、`capacity`との関係が分かるように`note`へ書く。
  境界のcaseは「ちょうど」と「1 byte超過」を対で置く。
