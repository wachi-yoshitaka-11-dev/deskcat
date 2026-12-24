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

### host（VM）で確認済みの挙動（link監視追加前で、`boot`にACKを返していた版の実行記録）

**擬似端末を相手に実走させた。実serial portではない。今の版の記録でもない。**結果は[当時の表](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/59283d8a09606a87664814f334f9cc5a7ba4c280/apps/deskcatd/src/serial/README.md#hostvmで確認済みの挙動link監視追加前でbootにackを返していた版の実行記録)にある。

## 実機に残っていること

実portでのopenと往復は[EXP-029](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-029-piのserial_linkで実portgpio-uartdevserial0を開き行の往復とprotocolの往復と信号線を外したときの観察を行った)で観察した（`mod.rs`と`config.rs`のdocは、openと通信をまだ「確かめていない」と書いている。この節が今の状態である）。次は確かめていない。

- 実portでのlink喪失判定とpartial I/O
- `HUPCL`の判断（`device.rs`の「決めていないこと」）

## 検証

**commandの正本は[検証済みコマンド](../../../../docs/toolchains/verified-commands.md)である。**

`Cargo.toml`の`[lints] workspace = true`を消さない。workspace lintはmemberへ
自動継承されず、消すと`unsafe_code = "forbid"`、`missing_docs = "warn"`、
`clippy::all = deny`がすべて無効になる。**しかもbuildは通るため気づかない。**
