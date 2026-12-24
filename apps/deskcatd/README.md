# deskcatd

Raspberry Pi Zero W（V1.1）向けのRustサービスである。ESP32とのシリアル接続と状態同期、感情・性格の状態、行動のスケジューリング、コマンド生成、独り言、設定・API・ストレージの統合を受け持つ。

- Pi上のtoolchainの状態：[Raspberry Pi開発端末Setup](../../docs/runbooks/raspberry-pi-development-machine-setup.md)（targetを実機で確定したことを指し、`deskcatd`の動作の検証ではない）
- Pi上で検証済みのcommandと範囲：[検証済みコマンド](../../docs/toolchains/verified-commands.md#raspberry-pi)
- 導入と運用：[deploy/README.md](../../deploy/README.md)
- 終了の規則は`src/daemon.rs`、引数は`src/cli.rs`（`--help`）が持つ。必須の引数は既定値を持たない。

| module | 責務 |
|---|---|
| [`serial`](src/serial/README.md) | host側のserial session（上限付きI/O、切断の観測、送信queue、実deviceのbackend） |
| [`domain`](src/domain/README.md) | 感情、接触event、行動判断、純粋ロジック |
| [`config`](src/config/README.md) | 型付き設定のparseと検証の基盤。ほかのmoduleは、まだ使っていない |

## 独り言

`--speech-min-interval-ms`と`--speech-duration-ms`を両方指定した場合に限り、`domain`の固定文候補を`show_text`で送る。最短間隔と表示時間の運用値は未確定で、systemdのunitには指定していない（既定はoff）。

## 実機確認用の引数

**運用では付けない。systemdのunitにも指定しない。**値はどれも暫定で、根拠は無い。形式と検査は`--help`が持ち、不正なら終了1で起動しない。

### 表情の送信（`--probe-expression`）

撫でるeventが無いbuildで、赤LED（`happy`の受理で点く）を確かめる（[#514](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514)）。

```text
deskcatd <必須の引数> --no-companion --probe-expression happy --probe-interval-ms <ms>
```

- session確立と`status`の受信の後、指定の表情と`neutral`を、指定の間隔で交互に送る。`play_motion`は送らない。
- 間隔は、赤の点灯時間（[led-514-demo.md](../../docs/hardware/led-514-demo.md#役割と表示)）より長くする。
- firmwareは、LEDを持つ製品buildか、`bringup-led-514`と`face-21`を併せたbuildを使う（`no-touch-487`単独はLEDを持たない）。撫でるeventを読むbuildでは、`Mind`の表情が混ざる。

### Companionの値の上書き（`--companion-*`）

休憩・寝起き・環境の反応を、1回の実機の窓で確かめる（[#685](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/685)）。指定した項目だけ、`Config::MVP`（`src/domain/companion.rs`）の値を起動時に上書きする。首振り・motionの経路と安全制限は変えない。

- 上書きできるのは、休憩の間隔、寝る時刻と起きる時刻（日本時間）、暑い・寒い・乾燥・気圧低下の入る側と戻る側である。
- **片側だけを指定した場合も、`Config::MVP`の残り片側との関係を検査する**（例: `--companion-hot-on-c 20`だけだと、`hot_off_c`の28と矛盾して拒否される）。
- `--no-companion`とは併用できない。

```text
deskcatd <必須の引数> --companion-rest-interval-ms 60000 --companion-sleep-at 14:30 --companion-wake-at 14:40
```
