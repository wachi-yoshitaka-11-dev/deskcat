# Conformance fixture

[Protocol](../../../../docs/protocol/esp32-pi-protocol.md)の§12が要求する共有fixtureを置く。どの群を共有fixtureにするかは、同じ§12が持つ。

| File | 内容 |
|---|---|
| `valid.json` | decodeに成功し、round-tripできるline |
| `invalid.json` | 分類済みerror codeで失敗するline |
| `framing.json` | byte列を受信器へ流したときの結果の並び |

どのfileも`{ "fixture_schema": <version>, "cases": [ ... ] }`の形を持つ。`fixture_schema`はfileごとの形式のversionであり、wire protocolの`v`とは無関係である。形式を変えるときは値を上げ、読み手側の対応を同時に更新する。

caseのKeyは、読むtestの型が持つ（`valid.json`と`invalid.json`は[protocol_conformance.rs](../protocol_conformance.rs)、`framing.json`は[protocol_framing.rs](../protocol_framing.rs)）。`note`は、そのcaseが何を固定しているかである（`framing.json`では必須）。

## `valid.json`のcase

`line`は改行を含む。`canonical`が`true`なら、再encodeした結果がbyte単位で`line`と一致しなければならない。`false`なのは、未知の追加payload fieldを含むcase、省略可のfieldに`null`を置いたcase（どちらも§3により再encodeで落ちる）、CRLFで終わるcase（再encodeでは`\n`になる）である。これらは値の一致だけを要求する。

## `framing.json`のcase

JSON文字列の`line`では、invalid UTF-8もbyte単位の分割も表現できないため、別の形にする。`expect_pending_bytes`は、全chunkを流し終えた時点でbufferに残っているbody byte数である。

`rejected`に`cause`を持つのは、§4.6がUTF-8とJSONの不正をまとめて`parse_errors`とし、`code`だけでは両者を区別できないためである。

**切り方を変えても結果は変わらない。**firmware側の実装も同じ義務を負う。

## 追加するときの規則

- `name`はfile全体で一意にする（testが検査する）。
- 期待値をRust側のtest codeへ書かない。fileへ書く。
- 上限の境界は「ちょうど」と「1 byte超過」を対にして入れる。片方だけでは境界を固定できない。
- **string上限のcaseはASCIIだけで書かない。**上限はUTF-8 byte長であって文字数ではない。ASCIIだけでは、byte数を文字数と取り違えた実装を検出できない。
- `line`のbyte長に意味があるcaseは、手計算せず生成して確認する。
- `framing.json`のbyte長に意味があるcaseは、`capacity`との関係が分かるように`note`へ書く。
- caseを削るときは`fixtures_are_not_empty`／`framing_fixtures_are_not_empty` testの下限も一緒に見直す。
