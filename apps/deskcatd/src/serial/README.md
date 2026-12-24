# `deskcatd`の`serial`

| 知りたいこと | 置き場所 |
|---|---|
| 含むもの・含まないもの、wire仕様の正本、暫定値 | [`mod.rs`](mod.rs)のmodule doc |
| 実deviceのbackend（errorの正規化、portの排他、openの失敗の扱い、`HUPCL`） | [`device.rs`](device.rs) |
| 設定の型、既定値を持たない理由、`config`へ移す前提 | [`config.rs`](config.rs) |
| `id`の採番と上限 | [`ids.rs`](ids.rs) |
| `serial2`の選定 | [`Cargo.toml`](../../Cargo.toml)のcomment |

## examples

- [`serial_link`](../../examples/serial_link.rs)：`SerialDevice`でPi linkを動かし、往復とlinkの監視を観察する。
- [`show_text_probe`](../../examples/show_text_probe.rs)：`show_text`を1件だけ送り、ACKを表示する。

引数、出力の読み方、期待するACKは、それぞれのmodule docが持つ。**`serial_link`の`--motion-diagnostic`は、同じdocの前提を確かめてから使う。**
`deskcatd`の依存ごとbuildされるので、Piには`libssl-dev`が要る。`pkg-config`が無いPiでどうなるかは確かめていない。
Pi上の検証済みのcommandは[検証済みコマンド](../../../../docs/toolchains/verified-commands.md#raspberry-pi)が正本である。

実portで確かめたことと残りは`mod.rs`の「含まないもの」、`HUPCL`の判断は`device.rs`の「決めていないこと」が持つ。

## 検証

**commandの正本は[検証済みコマンド](../../../../docs/toolchains/verified-commands.md)である。**

`Cargo.toml`の`[lints] workspace = true`を消さない。workspace lintはmemberへ
自動継承されず、消すと`unsafe_code = "forbid"`、`missing_docs = "warn"`、
`clippy::all = deny`がすべて無効になる。**しかもbuildは通るため気づかない。**
