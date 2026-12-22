# Conformance fixture

[Protocol](../../../../docs/protocol/esp32-pi-protocol.md)の§12が要求する共有fixtureを置く。どの群を共有fixtureにするかは、同じ§12が持つ。

**Rust側に期待値を埋め込まず、言語に依存しないJSON fileとして持つ。**hostとfirmwareの両実装が、同じfileを使うためである。検証したのはhost側だけで、firmware側の状態は§12が持つ。

| File | 内容 |
|---|---|
| `valid.json` | decodeに成功し、round-tripできるline |
| `invalid.json` | 分類済みerror codeで失敗するline |
| `framing.json` | byte列を受信器へ流したときの結果の並び |

どのfileも`{ "fixture_schema": <version>, "cases": [ ... ] }`の形を持つ。`fixture_schema`はfileごとの形式のversionであり、wire protocolの`v`とは無関係である。形式を変えるときは値を上げ、読み手側の対応を同時に更新する。

## `valid.json`のcase

| Key | 意味 |
|---|---|
| `name` | case名。file全体で一意 |
| `line` | wire上のline。改行を含む |
| `canonical` | `true`なら、再encodeした結果がbyte単位で`line`と一致しなければならない |
| `expect.type` | 期待するmessage type |
| `expect.sid` / `expect.id` | 期待するenvelope identity |
| `note` | 任意。そのcaseが何を固定しているか |

`canonical`が`false`なのは、未知の追加payload fieldを含むcase、省略可のfieldに`null`を置いたcase（どちらも§3により再encodeで落ちる）、CRLFで終わるcase（再encodeでは`\n`になる）である。これらは値の一致だけを要求する。

## `invalid.json`のcase

| Key | 意味 |
|---|---|
| `name` | case名。file全体で一意 |
| `line` | wire上のline |
| `expect_error` | §7のerror code文字列 |
| `note` | 任意 |

## `framing.json`のcase

JSON文字列の`line`では、invalid UTF-8もbyte単位の分割も表現できないため、別の形にする。

| Key | 意味 |
|---|---|
| `name` | case名。file全体で一意 |
| `note` | そのcaseが何を固定しているか |
| `capacity` | bodyの最大byte数。省略時は`MAX_LINE_BODY_BYTES` |
| `chunks` | 1回のreadに相当するbyte列の並び。各要素は`utf8`と`hex`の**どちらか一方だけ**を持つ |
| `expect` | 期待する結果の並び |
| `expect_pending_bytes` | 全chunkを流し終えた時点で、bufferに残っているbody byte数 |

`expect`の各要素は`outcome`で形が決まる。

| `outcome` | Key |
|---|---|
| `frame` | `type`、`sid`、`id` |
| `rejected` | `code`（§7）、`cause` |

`cause`は`invalid_utf8`／`decode`／`oversize`のいずれかである。§4.6がUTF-8とJSONの不正をまとめて`parse_errors`とするため、`code`だけでは両者を区別できない。

**切り方を変えても結果は変わらない。**runnerは各caseを、`chunks`のとおり／全部まとめて1回／1 byteずつ／すべての2分割の4通りで回し、同じ`expect`の並びを要求する。firmware側の実装も同じ義務を負う。

## 追加するときの規則

- `name`はfile全体で一意にする（testが検査する）。
- 期待値をRust側のtest codeへ書かない。fileへ書く。
- 上限の境界は「ちょうど」と「1 byte超過」を対にして入れる。片方だけでは境界を固定できない。
- **string上限のcaseはASCIIだけで書かない。**上限はUTF-8 byte長であって文字数ではない。ASCIIだけでは、byte数を文字数と取り違えた実装を検出できない。
- `line`のbyte長に意味があるcaseは、手計算せず生成して確認する。
- `framing.json`のbyte長に意味があるcaseは、`capacity`との関係が分かるように`note`へ書く。
- caseを削るときは`fixtures_are_not_empty`／`framing_fixtures_are_not_empty` testの下限も一緒に見直す。
