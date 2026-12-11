# deskcatd

`deskcatd`は、Raspberry Pi Zero W（V1.1）**向けに設計する**Rustサービスである。
Pi上のtoolchainの状態の正本は
[Raspberry Pi Rust Toolchain](../../docs/toolchains/raspberry-pi-rust-toolchain.md)であり、
同文書の状態はtargetを実機で確定したことを指す。`deskcatd`の動作を検証したという意味ではない。
`deskcatd`をPiで動かした記録は、[EXP-024](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-024-deskcatdの常駐systemdをpiへ導入し電源投入での起動とfailedからの戻しを確かめた)と
[EXP-027](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-027-pi-zero-wでdeskcatdを直接buildしhttps接続とsystemd-credentialと偽esp32での常駐を観察した)にある。
Pi上で検証済みのcommandと、その範囲の正本は[検証済みコマンド](../../docs/toolchains/verified-commands.md#raspberry-pi)の`Raspberry Pi`節である。

責務:

- ESP32とのシリアル接続と状態同期
- 感情・性格状態の管理
- 行動のスケジューリング
- コマンド生成
- アイドル時の独り言
- 設定、API、ストレージの統合

## module

Piだけが使うcodeは、#903でこのcrateのmoduleにまとめた（移す前は`crates/`の別のcrateだった）。

| module | 責務 | 移す前 |
|---|---|---|
| [`serial`](src/serial/README.md) | host側のserial session。上限付きI/O、切断の観測、再接続の上限とrate limit、上限のある送信queue、実deviceのbackend | `crates/deskcat-serial`（#11） |
| [`domain`](src/domain/README.md) | 感情、接触event、行動判断、純粋ロジック | `crates/deskcat-domain`（#491） |
| [`config`](src/config/README.md) | 型付き設定のparseと検証の基盤。ほかのmoduleは、まだ使っていない | `crates/deskcat-config` |

## 現在の実装

[Issue #491](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/491)の段階2bとして、libraryを作成した
（`src/`。2b-i）。接触eventから表情を決めてESP32へ送り、sessionのやり直しをprocessの終了で行う。
終了と再開の規則は`src/daemon.rs`のmodule docが持つ。

binary（`src/main.rs`）、stderrのlogger、引数、起動からの期限（watchdog）は2b-iiで足した。**引数は既定値を持たない**
（`--help`を参照）。

#23 の Host 段階では、`--speech-min-interval-ms` と `--speech-duration-ms` を両方指定した場合に限り、
`domain`（`src/domain/`）の固定文候補を `show_text` として送る。最短間隔と表示時間の運用値は未確定で、
systemd unit には指定していないため既定は off である。送信前には protocol の文字列制限を検査し、
拒否と無応答を分類して counter と log に残す。firmware は `show_text` を受けて描画へ渡し、ACK を返す（#587）が、
実 LCD での表示は未確認である。

## 実機確認用の表情の送信（`--probe-expression`）

[Issue #514](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514)の赤LED（`happy`の受理で点く）を、
撫でるeventが無いbuildでも確かめるための引数である。**運用では付けない。**systemdのunitにも指定しない。

```text
deskcatd <必須の引数> --no-companion --probe-expression happy --probe-interval-ms <ms>
```

- 2つの引数は**両方**要る。`--no-companion`も要る（`Companion`も欲しい表情を書き換えるため、併用を拒否する）。
- ESP32のsession確立と`status`の受信の後、`set_expression`を**指定の表情と`neutral`で交互に**送る。切り替えは指定の間隔ごとである
  （同じ表情は`ExpressionSync`が送り直さないため、`neutral`を挟む）。`happy`を受理したときだけ赤が点く（`neutral`など他の表情では点かない。点灯時間は[led-514-demo.md](../../docs/hardware/led-514-demo.md#役割と表示)が正本）。
- **probe中は`play_motion`を送らない**（値があっても積まない）。limiter・heartbeatの経路は変えていない。引数が無ければ従来と同じである。
- 表情名は`happy`などの`set_expression`の名前。知らない名前、`neutral`、間隔0、片方だけの指定は、終了1で拒否する。
- 間隔の値に根拠は無い。赤の点灯時間（[led-514-demo.md](../../docs/hardware/led-514-demo.md#役割と表示)）より長い値で観察する。
- 赤を確かめるfirmwareは、LEDを持つ製品buildか、`bringup-led-514`と`face-21`を併せたbuildである（`no-touch-487`はLEDを持たない）。撫でるeventを読むbuildでは、`Mind`の表情が混ざる。

## Companionの値の上書き（`--companion-*`）

[Issue #685](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/685)の休憩・寝起き・環境の反応を、1回の実機の窓で
確かめるための試験用の引数である。**運用では付けない。**systemdのunitにも指定しない。Piの時計は動かさず、`Config::MVP`
（`apps/deskcatd/src/domain/companion.rs`）の値だけを起動時に上書きする。**指定した項目だけ**を上書きし、1つも指定しなければ
`Config::MVP`と同じである。値はすべて一般値の初期値で、安全要件の5項目に効かない。首振り・motionの経路と安全制限は変えない。

| 引数 | 上書きする値 | 形式 |
|---|---|---|
| `--companion-rest-interval-ms` | 休憩のお知らせの間隔 | ミリ秒。0は不可 |
| `--companion-sleep-at` / `--companion-wake-at` | 寝る時刻 / 起きる時刻（日本時間。UTC+9固定。`cloud_speech::local_minutes`） | `HH:MM`（`00:00`〜`23:59`）。2つは異なる値 |
| `--companion-hot-on-c` / `--companion-hot-off-c` | 暑い（上側）の入る側 / 戻る側（℃） | 小数。`off` < `on` |
| `--companion-cold-on-c` / `--companion-cold-off-c` | 寒い（下側）の入る側 / 戻る側（℃） | 小数。`off` > `on` |
| `--companion-dry-on-pct` / `--companion-dry-off-pct` | 乾燥（下側）の入る側 / 戻る側（%） | 小数。`off` > `on` |
| `--companion-pressure-drop-on-hpa` / `--companion-pressure-drop-off-hpa` | 気圧低下の入る側 / 戻る側（下がり幅、hPa） | 小数。`off` < `on` |

- 起動時に検査し、不正なら終了1で起動しない。小数は有限の値だけを受け付ける。**片側だけを指定した場合も、`Config::MVP`の残り片側との関係を検査する**（例: `--companion-hot-on-c 20`だけだと`hot_off_c`の28と矛盾して拒否される）。
- `--no-companion`とは併用できない（上書きする相手が無い）。
- 例（休憩を1分、夜を窓の時刻から10分間にして、1回の窓で見る）:

```text
deskcatd <必須の引数> --companion-rest-interval-ms 60000 --companion-sleep-at 14:30 --companion-wake-at 14:40
```

systemdのunitは`deploy/systemd/deskcatd.service`にある。値は暫定で、根拠は無い。Pi実機で未確認である。
