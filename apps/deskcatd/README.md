# deskcatd

Raspberry Pi Zero W（V1.1）向けのRustサービスである。ESP32とのシリアル接続と状態同期、感情・性格の状態、行動のスケジューリング、コマンド生成、独り言、設定・API・ストレージの統合を受け持つ。

- Pi上のtoolchainの状態：[Raspberry Pi開発端末Setup](../../docs/runbooks/raspberry-pi-development-machine-setup.md)（targetを実機で確定したことを指し、`deskcatd`の動作の検証ではない）
- Pi上で検証済みのcommandと範囲：[検証済みコマンド](../../docs/toolchains/verified-commands.md#raspberry-pi)
- 導入と運用、独り言の有効化：[deploy/README.md](../../deploy/README.md)
- moduleの一覧は`src/lib.rs`、終了の規則は`src/daemon.rs`、引数は`src/cli.rs`（`--help`）が持つ。

## 実機確認用の引数

**運用では付けない。systemdのunitにも指定しない。**値はどれも暫定で、根拠は無い。形式と検査は`--help`が持ち、不正なら終了1で起動しない。

### 表情の送信（`--probe-expression`）

撫でるeventが無いbuildで、赤LED（`happy`の受理で点く）を確かめる（[#514](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514)）。

```text
deskcatd <必須の引数> --no-companion --probe-expression happy --probe-interval-ms <ms>
```

- 間隔は、赤の点灯時間（[led-514-demo.md](../../docs/hardware/led-514-demo.md#役割と表示)）より長くする。
- firmwareは、LEDを持つ製品buildか、`bringup-led-514`と`face-21`を併せたbuildを使う（`no-touch-487`単独はLEDを持たない）。撫でるeventを読むbuildでは、`Mind`の表情が混ざる。

### Companionの値の上書き（`--companion-*`）

休憩・寝起き・環境の反応を、1回の実機の窓で確かめる（[#685](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/685)）。首振り・motionの経路と安全制限は変えない。

時刻は日本時間である。片側だけを指定すると、`Config::MVP`の残り片側と矛盾して拒否されることがある。

```text
deskcatd <必須の引数> --companion-rest-interval-ms 60000 --companion-sleep-at 14:30 --companion-wake-at 14:40
```
