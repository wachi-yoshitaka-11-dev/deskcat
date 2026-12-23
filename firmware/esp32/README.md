# ESP32 firmware

ESP-WROOM-32D開発ボード（秋月電子 M-13628。基板裏面のsilkscreenは`ESP32_DevKitc_V4`）用のRust firmwareを置く。LCD、touch・加速度・環境sensor、サーボPWMと強制安全上限、JSON Lines通信、watchdog・診断・fail-safe動作を受け持つ。
専用のtoolchainを使うため、rootのhost workspaceとは別のCargo workspaceとする。

## 現在の状態

**製品build（featureなし）の通電は不可である**（下の「build構成と通電」の表）。

2026-12-15に、所有者の承認で、製品build（develop `72def39f1448631ab8fc8d568309eec0652be6e4`）を実機で2回通電した（[#903](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903)の作業リスト9。承認の範囲は[1回目](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7737691792)と[2回目](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7738693289)、環境は[Version Record](../../docs/toolchains/version-records/2026-12-15-product-build-window-native.md)）。

- 2回目に、同じdevelopの`deskcatd`とつなぎ、LCDの表情、Pi link（`hello`の確立）、`environment`、撫での反応、叩く反応、task watchdog（登録の後、2回の通電の間に`task_wdt`・`panic`・`brownout`のlogが0件）を確かめた。撫でと叩くの反応は、`deskcatd`の寝る時間帯を試験用の引数でずらして確かめた。
- **電流・電圧・温度は測っていない。**動いたことは通電の条件の根拠にならず、値は`TBD`のまま残る。
- **[gpio-assignment.md](../../docs/hardware/gpio-assignment.md)の`信号線をつないでよい条件`の6は行わなかった。**承認はこの2回に限る。条件6の見直しは#903の作業リスト10が持ち、それまでは次の窓にも条件6が当たる。条件1（2本の線に直列の4.7 kΩ）を確かめた記録は、ESP32→Piの線の導通の読みだけで、Pi→ESP32の線には無い。

確かめていないこと、暫定のこと:

- 上の版の組み合わせ以外と、長い運転。
- `bringup-display-13`の段階描画経路の、実機での動作。
- 製品build（featureなし）のLED（`src/led.rs`）の表示。確かめた記録が無い。
- heartbeatとhealth snapshotの周期（`src/config.rs`）は暫定値で、`ProtocolCounters`はすべて0のままである（`src/health.rs`）。
- `PiLink`と`BootSession`のhost testはまだ無い。

| 項目 | 確定版 |
|---|---|
| Rust target | `xtensa-esp32-espidf` |
| Rust channel | `esp-1.95.0.0`（Xtensa Rust 1.95.0.0） |
| ESP-IDF | `v5.5.3`（tools install dirは`workspace`） |
| linker | `ldproxy` |

採用根拠は[ESP32 Rust toolchain](../../docs/toolchains/esp32-rust-toolchain.md)、導入手順は[ESP32開発端末セットアップ](../../docs/runbooks/esp32-development-machine-setup.md)、この版を実測した環境は[2026-08-06の記録][vr-0806]にある。

## Build

commandは[検証済みコマンド](../../docs/toolchains/verified-commands.md)が持つ。ESP32 Build profileの端末で、このディレクトリにて実行する。
ESP-IDF本体とmanaged toolは`.embuild/`（約4.4 GB）へ展開される。

環境に`IDF_PATH`があると、`.cargo/config.toml`で選んだESP-IDFの版を上書きするため、**`build.rs`がbuildを止める。**意図した外部SDKを使う場合だけ`DESKCAT_ALLOW_EXTERNAL_IDF_PATH=1`（値は厳密に`1`）で通し、出力される`cargo:warning`をVersion Recordの`IDF_PATH present`へ記録する。
指す先が実在しない場合は、依存の`esp-idf-sys`が先に`could not determine esp-idf version from ...`で失敗し、`build.rs`のmessageは出ない（実測は[2026-08-06の記録][vr-0806]）。

## servo

- **既定buildの`main()`はservoを駆動しない。**limiterへ渡す値（可動域、速度、加速度等）はどれも未確定で、firmwareはまだ持たない。
- `bench-servo-test-17`付きのbuildだけは、limiterを通らずに1回動かす（指令角は規約上の98.33度＝1583 µs、`bench-servo-90-17`は90度。機械的中央は未確認、`HW-TBD-010`）。buildと実行の条件は[servo-safety-limits.md](../../docs/hardware/servo-safety-limits.md#初回動作の実行手順人間とaiの作業順序)に従う。ほかのbuildの制限は`src/servo.rs`のmodule docが持つ。

## build構成と通電

どのbuildが何に触れ、何を書き、何を送り、通電してよいかは、この表が持つ。ほかの文書は、この表を指すだけにする。featureの意味と併用の可否は`src/main.rs`のmodule doc「buildの構成」節が持つ。
「通電」の欄は、[Power Budget](../../docs/hardware/power-budget.md)の手順と条件を各buildに当てた結果である。**単体手順**は同書の`ACCEL-01`／`ENV-01`単体bring-upの手順（`bringup-i2c-15-16`単独だけ）、**追加手順**は`DISP-01`追加接続のbring-upの手順（`bringup-display-13`付きだけ）を指す。

- 書く欄：この表のbuildはどれも、ADXL345とBME280のIDを読む。書くのは、IDが一致したときだけである（ADXL345は`0xE5`、BME280は`0x60`）。`tapped`・`shaken`も、ADXL345のIDが一致したときだけ送る。
- 送る欄：「基本」は`boot`・ACK・`status`。
- **注1**：`IdleTouch`を持つbuildの`XPT2046`の電流が`TBD`である（[`HW-TBD-042`](../../docs/hardware/tbd-register.md)。Power Budgetの`touchを読まない製品build（no-touch-487）の通電の条件`の`XPT2046`の電流の箇条）。通電は、[Hardware Safety Policy](../../docs/governance/hardware-safety-policy.md#値の決め方)の「値の決め方」の受け入れによる。

| build構成（`--features`） | LCD・touch・LED | ADXL345へ書く | BME280へ書く | Piへ送る | 通電 |
|---|---|---|---|---|---|
| （既定・製品） | 点灯したまま表情を描く。touchを20 msごとに読み、撫でを判定する。LEDを駆動する | tapと揺れの設定 | 60 sごとに1回のforced測定 | 基本、`tapped`、`shaken`、`head_touched`、`environment`（測れた量だけ） | **不可**（`TBD`。Power Budgetの`製品build（featureなし）の通電の条件`） |
| `no-touch-487`（単独） | 製品と同じ。ただしtouchを読まず、LED（GPIO2・GPIO5）に触れない | 製品と同じ | 製品と同じ | 製品と同じ。`head_touched`は送らない | **不可**（注1） |
| `no-touch-487,led-no-touch-514` | `no-touch-487`にLEDを戻す | 製品と同じ | 製品と同じ | `no-touch-487`と同じ | **不可**（注1。LEDの2枝が足す電流と熱の余裕は、[led-514-demo.md](../../docs/hardware/led-514-demo.md)の`3V3 pinへ負荷を足す条件`のとおり） |
| `link-gap-20`（単独、または`no-touch-487`と併用） | 相手と同じ（単独は製品）。UART0に受信の間隔のlogを足すだけ | 同左 | 同左 | 同左 | **不可**（単独は製品と同じ`TBD`。`no-touch-487`付きは注1） |
| `bringup-i2c-15-16` | 触れない | 書かない | 書かない | 基本 | 単体手順で可 |
| `env-sample-16`（単独） | 触れない | 書かない | forced測定を1回 | 基本 | **不可**（新しい書き込みを含む構成の通電手順と承認は未確定） |
| `env-sample-16-slow`（単独） | 触れない | 書かない | 同上を×16で | 基本 | **不可**（実機未確認） |
| `env-sample-16-repeat`（単独） | 触れない | 書かない | 同上（×16）を30秒、130 ms周期で繰り返す | 基本 | **不可**（実機未確認） |
| `accel-sample-15`（単独） | 触れない | ±2 g・100 Hzの連続測定の設定（tapは止める） | 書かない | 基本 | **不可**（新しい書き込みを含む構成の通電手順と承認は未確定） |
| `touch-sample-14`（単独） | LCDを初期化せず、`LCD-CS`（GPIO22）をHighに固定する。touchを読む | 書かない | 書かない | 基本 | **不可**（Power Budgetに手順が無い。ユーザーの新たな承認が要る。`XPT2046`はLCDのVCCで動くため、LCDのVCCを抜いたまま起動しない） |
| `touch-lcd-14`（単独） | 点灯して表情を塗り続け、touchを読む | 書かない | 書かない | 基本。`set_expression`は拒否 | **不可**（Power Budgetに手順が無い。LCDのVCC・9本・touch用5本が挿さった構成の手順と承認が要る） |
| `debug-motion-19`（単独） | 触れない | 書かない | 書かない | 基本。`set_expression`は拒否。consoleの`MOTION`も、servoを駆動せず全て拒否 | **不可**（Power Budgetに手順が無い。実機では動かしていない） |
| `bringup-display-13` | 点灯し、fillと四隅patternの後に消灯 | 書かない | 書かない | 基本 | **不可**（注1。手順は追加手順） |
| `face-21` | 点灯したまま表情を描く | 書かない | 書かない | 基本。`set_expression`を受理しうる | **不可**（単体手順も追加手順も当たらない） |
| `face-21,bringup-display-13` | bring-upの後も点灯のまま表情を描く | 書かない | 書かない | 基本。bring-upの間は`set_expression`を`busy`で拒否 | **不可**（注1。手順は追加手順） |
| `tap-21` | 触れない | tapと揺れの設定 | 書かない | 基本、`tapped`、`shaken` | **不可**（単体手順が当たらない） |
| `mem-probe-23,face-21,tap-21` | 点灯したまま表情を描く。touchは読まない。memoryのlogを足す | tapと揺れの設定 | 書かない | 基本、`tapped`、`shaken`。`show_text`と`set_expression`を受理 | **不可**（追加手順が当たらず、`製品build（featureなし）の通電の条件`の対象でもない。通電はユーザーの承認が要る） |
| `tap-21,face-21,bringup-display-13`（デモ用） | `face-21,bringup-display-13`と同じ | tapと揺れの設定 | 書かない | 基本、`tapped`、`shaken` | **不可**（注1。手順は追加手順） |

**LCDを点けるbuild（既定・製品と、`bringup-display-13`か`face-21`を含む構成）は、`TOUCH-CS`（GPIO21）をHighに保つ**（転送の間だけLow）。このうちtouchを読むのは既定・製品だけで、`no-touch-487`付きと、`bringup-display-13`か`face-21`を含む構成は読まない（`IdleTouch`）。`touch-sample-14`・`touch-lcd-14`は別の型で読む。

この表に無い組み合わせ（`bringup-led-514`、`bench-servo-test-17`・`bench-servo-90-17`、`debug-motion-19`と`face-21`・`tap-21`・`bringup-display-13`との組み合わせなど）の通電の可否は、この表では決めていない。
実機で動かした[当時の記録](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md)は、この表の可否を変えない。

flashと実機の通電は、ESP32 Flash / HIL profileの端末と人間の監視を要する（[Hardware Safety Policy](../../docs/governance/hardware-safety-policy.md)）。

[vr-0806]: https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records/2026-08-06-esp32-build-linux.md
