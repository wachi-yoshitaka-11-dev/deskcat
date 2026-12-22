# ESP32 firmware

このディレクトリには、ESP-WROOM-32D開発ボード（秋月電子 M-13628）用のRust firmwareを置く。基板裏面silkscreenは`ESP32_DevKitc_V4`である。

専用のESP-IDF/Xtensa toolchainを使用するため、rootのhost workspaceとは別のCargo workspaceとする。

責務:

- LCD
- touch、加速度、環境sensor
- サーボPWMと強制安全上限
- JSON Lines通信
- watchdog、reset reason、診断、fail-safe動作

## 現在の状態

製品build（featureなし）と試験buildの構成、各featureが有効にするI/Oは、`src/main.rs`のmodule doc「buildの構成」節と、下の「build構成と通電」の表が持つ。pinは[gpio-assignment.md](../../docs/hardware/gpio-assignment.md)の`信号inventory`が正本である。

**製品buildの通電は不可である**（条件は[Power Budget](../../docs/hardware/power-budget.md)の`製品build（featureなし）の通電の条件`が`TBD`として持つ）。

**製品build（develop `72def39f1448631ab8fc8d568309eec0652be6e4`）を、2026-12-15 に実機で2回通電した**（[#903](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903)の作業リスト9。受け入れは[issuecomment-7737691792](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7737691792)と[issuecomment-7738693289](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7738693289)）。

- 2回目の通電で、同じdevelopの`deskcatd`とつなぎ、6項目を確かめた：LCDの表情、Pi link（`hello`の確立）、`environment`、撫での反応、叩く反応、task watchdog（登録の後、2回の通電の間に`task_wdt`・`panic`・`brownout`のlogが0件）。撫でと叩くの反応は、`deskcatd`の寝る時間帯を試験用の引数でずらして確かめた。
- **電流・電圧・温度は測っていない。**この通電で動いたことは、製品buildの通電の条件の根拠ではなく、値は `TBD` のまま残る。
- **[gpio-assignment.md](../../docs/hardware/gpio-assignment.md)の`信号線をつないでよい条件`の6（Pi との GND の線の確かめ）は行わなかった。条件6 から外れている。**この窓の接続は、所有者の承認（2026-12-15T14:07:26Z と 14:41:02Z。出所は CS のセッションの選択肢の画面で、PM のセッションが中継した。範囲は、この窓の2回の通電に限り、条件6 を行わずに Pi とつなぐこと）で行った。条件6 の見直しは #903 の作業リスト10 が持ち、それまでは次の窓にも条件6 が当たる。
- 条件1（2本の線にそれぞれ直列の 4.7 kΩ）を確かめた記録は、ESP32→Pi の線の導通の読みだけで、Pi→ESP32 の線には無い。
- 窓の細部は[当時の版の「現在の状態」](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/59283d8a09606a87664814f334f9cc5a7ba4c280/firmware/esp32/README.md#現在の状態)と[Version Record](../../docs/toolchains/version-records/2026-12-15-product-build-window-native.md)にある。

確かめていないこと、暫定のこと:

- 上の版の組み合わせ以外と、長い運転。
- `bringup-display-13`の段階描画経路は、実機で確認していない（[`EXP-016`〜`EXP-018`](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md)で書き込んだ版とは、送るcommandの列が違う）。
- `crate::led`（[#514](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514)）は`LED-COMM`（GPIO2、白）と`LED-REACT`（GPIO5、赤）を駆動する。動作は`src/led.rs`のmodule doc、配線と試験の手順は[led-514-demo.md](../../docs/hardware/led-514-demo.md)が持つ。**既定の製品buildのこの動作は、build-onlyの確認までで、実機で動かした記録は無い。**
- heartbeatとhealth snapshotの周期（`src/config.rs`）は**暫定値である。`ProtocolCounters`はすべて 0 のままである**（増やす経路が無い。`src/health.rs`のmodule doc）。
- **`PiLink`と`BootSession`のhost testはまだ無い。**Piとつないでよい場面と条件は、gpio-assignment.mdの`信号線をつないでよい条件`が持つ。protocolの既知の制約は`src/console.rs`にある。

| 項目 | 確定版 |
|---|---|
| Crate | `deskcat-esp32` |
| Rust target | `xtensa-esp32-espidf` |
| Rust channel | `esp-1.95.0.0`（Xtensa Rust 1.95.0.0） |
| ESP-IDF | `v5.5.3`（tools install dirは`workspace`） |
| linker | `ldproxy` |

採用根拠と確定条件は[ESP32 Rust toolchain](../../docs/toolchains/esp32-rust-toolchain.md)、導入手順は[ESP32開発端末セットアップ](../../docs/runbooks/esp32-development-machine-setup.md)、実測環境は[Version Record](../../docs/toolchains/version-records/2026-08-06-esp32-build-linux.md)にある。

## Build

**commandの正本は[検証済みコマンド](../../docs/toolchains/verified-commands.md)である。**
ESP32 Build profileの端末で、このディレクトリにて実行する。**ここへcommandを写さない**（[#911](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/911)）。

`export-esp.sh`を読み込まないと失敗する。`ESP_IDF_TOOLS_INSTALL_DIR=workspace`のため、ESP-IDF本体とmanaged toolは`.embuild/`（約4.4 GB）へ展開される。`.embuild/`と`target/`は`.gitignore`で除外し、applicationの`Cargo.lock`は追跡する。

環境に`IDF_PATH`が設定されていると、`.cargo/config.toml`で選んだESP-IDF versionを上書きする。`[env]`の`force = true`はこの変数を保護できないため、**`build.rs`が設定を検出してbuildを止める。**意図した外部SDKを使う場合だけ`DESKCAT_ALLOW_EXTERNAL_IDF_PATH=1`（値は厳密に`1`。`0`や`false`では通らない）を設定して通し、出力される`cargo:warning`をVersion Recordの`IDF_PATH present`へ記録する。

**止めるのが`build.rs`とは限らない。**`IDF_PATH`の指す先が実在しない場合は、依存の`esp-idf-sys`が先に別のerror（`could not determine esp-idf version from ...`）で失敗する。どちらでもbuildは止まるが、`build.rs`のguardのmessageは出ない。実測は[Version Record](../../docs/toolchains/version-records/2026-08-06-esp32-build-linux.md)にある。

## host crateの再利用

`deskcat-core`をpath dependencyで使う（判断の記録は[#915](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/915)）。lockfileはroot `Cargo.lock`とこのディレクトリの`Cargo.lock`の2つに分かれる。`rust-version`を上げてはならない理由は`crates/deskcat-core/Cargo.toml`にある。

- **既定buildの`main()`はservoを駆動しない。**limiterへ渡す値（可動域、速度、加速度等）はどれも未確定であり、firmwareはまだ持たない。
- `bench-servo-test-17`付きのbuildを除くbuildで、`src/servo.rs`を通って角度を出せるのは、同fileの`LimitedServo`だけである。成立の条件は同fileのmodule docにある。
- `bench-servo-test-17`付きのbuildは、`Sg90::move_to_angle_once`でlimiterを通らずに1回動かす。単独の指令角は規約上の98.33度（1583 µs）、派生の`bench-servo-90-17`は規約上の90度である。実機の機械的中央は未確認（`HW-TBD-010`）。buildと実行の条件は[servo-safety-limits.md](../../docs/hardware/servo-safety-limits.md#初回動作の実行手順人間とaiの作業順序)に従う。

## build構成と通電

**この表にある組み合わせについて、どのfeatureの組み合わせが、何に触れ、何を書き、通電してよいかは、この表が持つ。**表に無い組み合わせは、表の下の注記を参照する。他の文書はこの表を参照だけで指し、
build構成の説明を書き写さない（featureの一覧と、各featureが足すものは`src/main.rs`のmodule doc「buildの構成」節）。
通電の手順と条件は[Power Budget](../../docs/hardware/power-budget.md)が正本であり（`ACCEL-01`／`ENV-01`単体bring-upの手順の条件(2)は`bringup-i2c-15-16`単独、`DISP-01`追加接続の手順の条件(2)は`bringup-display-13`付きbuildを要求する。featureなしの製品buildは、同書の別の節が`TBD`を持つ）、この表の「通電」欄は、その条件を各構成に当てた結果である。

| build構成（`--features`） | LCD・backlight | ADXL345へ書く | BME280へ書く | Piへ送る | 通電（Power Budgetの手順） | 値の所在 |
|---|---|---|---|---|---|---|
| （既定・製品） | 初期化と点灯。点けたまま表情を描く。**LCDとタッチは`SpiDriver`を共有し、busは転送ごとに取る。**タッチ（`X`・`Y`・`Z1`）を20 msごとに読み、状態機械で撫でを判定する | **ADXL345のDevice IDが`0xE5`のときだけ書く**。INT線を使わず`INT_SOURCE`をI2Cで読む | **Chip IDが`0x60`のときだけ書く**（`ctrl_hum`、`ctrl_meas`。forced・×1・IIR off。60 sごとに1回測る。`src/env_report.rs`） | `boot`、ACK、`status`、`tapped`・`shaken`（IDが一致した場合）、`head_touched`（撫でと判定した場合）、`environment`（測れた量だけ。session確立後） | **不可**（`TBD`。条件はPower Budgetの`製品build（featureなし）の通電の条件`節） | `deskcat_core::face`、`deskcat_core::sensor::tap`、`deskcat_core::sensor::touch`、`deskcat_core::sensor::env`、`src/touch.rs`（撫での判定の値）、`src/led.rs`（GPIO2／GPIO5。白の点灯／点滅と、`happy`を受理したときの赤の1秒点灯。上の`crate::led`の段落） |
| `no-touch-487`（単独。`link-gap-20`との併用は下の`link-gap-20,no-touch-487`の行。既定・製品の変種） | 初期化と点灯。点けたまま表情を描く（既定・製品と同じ）。**タッチは読まない** | 既定・製品と同じ | 既定・製品と同じ | 既定・製品と同じ。ただし`head_touched`は送らない | **不可**（`docs/hardware/tbd-register.md`の`HW-TBD-042`。通電は[Hardware Safety Policy](../../docs/governance/hardware-safety-policy.md#値の決め方)の「値の決め方」の受け入れによる。Power Budgetの`touchを読まない製品build（no-touch-487）の通電の条件`の節の`XPT2046`の電流の箇条。LEDは駆動しない（GPIO2・GPIO5に触れない）。実機では`EXP-062`・`EXP-065`で動かした） | `deskcat_core::face`、`deskcat_core::sensor::tap`、`deskcat_core::sensor::env`、`src/touch.rs`の`IdleTouch` |
| `no-touch-487,led-no-touch-514`（#514。`no-touch-487`にLEDだけを戻す） | `no-touch-487`と同じ | 既定・製品と同じ | 既定・製品と同じ | `no-touch-487`と同じ | **不可**（`docs/hardware/tbd-register.md`の`HW-TBD-042`。通電は[Hardware Safety Policy](../../docs/governance/hardware-safety-policy.md#値の決め方)の「値の決め方」の受け入れによる。Power Budgetの`touchを読まない製品build（no-touch-487）の通電の条件`の節の`XPT2046`の電流の箇条。`no-touch-487`にLEDの2枝（白＝GPIO2、赤＝GPIO5）を足す。足す電流と熱の余裕は、2026-10-12にユーザーが承認した`led-514-demo.md`の`3V3 pinへ負荷を足す条件`のとおり。実機で動かした記録は`EXP-069`） | `src/led.rs`、`src/config.rs`の`LED_*` |
| `link-gap-20`（単独、または`no-touch-487`とだけ併用。製品buildに受信の間隔のlogを足す。#20の`HW-TBD-017`の実測用） | 併用の相手と同じ（単独は既定・製品、`no-touch-487`付きはそのとおり） | 同じ | 同じ | 同じ。UART0にlog（`link_gap`の行。初回だけ`link_gap_bins`の行も）を足すだけで、Piへ送るものは変えない | **不可**（`docs/hardware/tbd-register.md`の`HW-TBD-042`。通電は[Hardware Safety Policy](../../docs/governance/hardware-safety-policy.md#値の決め方)の「値の決め方」の受け入れによる。Power Budgetの`touchを読まない製品build（no-touch-487）の通電の条件`の節の`XPT2046`の電流の箇条。`no-touch-487`付きだけが対象で、I/Oは`no-touch-487`と同じでUART0のlogが増えるだけである。単独は既定・製品と同じく不可（`TBD`。[Hardware Safety Policy](../../docs/governance/hardware-safety-policy.md#値の決め方)の「値の決め方」も参照）。`no-touch-487`との併用の実機の結果は[EXP-066](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-066-受信の間隔の-log-を足した製品-buildlink-gap-20no-touch-487でpi-が送る-frame-の到着の間隔をlcd-の描画センサーの読み出しpi-の負荷と同時に測った)） | `crates/deskcat-core`の`safety`の`RxGapStats`、`src/pi_link.rs`の`log_link_gap` |
| `bringup-i2c-15-16` | 触れない | 書かない（Device IDを読むだけ） | 書かない（Chip IDを読むだけ） | `boot`、ACK、`status` | `ACCEL-01`／`ENV-01`単体bring-upの手順で可 | — |
| `env-sample-16`（単独） | 触れない | 書かない（Device IDを読むだけ） | **Chip IDが`0x60`のときだけ** `ctrl_hum` と `ctrl_meas` へ書き、forced測定を1回行う。raw・補償値・fault件数と、変換の所要時間（`env_conversion`）はUART0へlog | `boot`、ACK、`status`（センサー値は載せない） | **不可**（新しい書き込みを含む構成の通電手順と承認は未確定） | `deskcat_core::sensor::env` |
| `env-sample-16-slow`（単独。`env-sample-16`を含む） | 触れない | 書かない（Device IDを読むだけ） | 上と同じ。ただしoversamplingを温度・気圧・湿度とも×16にして変換を遅くする | 上と同じ | **不可**（実機未確認） | `deskcat_core::sensor::env` |
| `env-sample-16-repeat`（単独。`env-sample-16-slow`を含む） | 触れない | 書かない（Device IDを読むだけ） | 上と同じ（×16）。ただし変換を、最初の変換の開始から30秒、130 ms周期で繰り返す（`ctrl_meas`への書き込みも毎回）。`env_conversion`は毎回（`seq`・`started_ms`付き）、`env_raw`・`env_reading`は1回目だけ、終了時に`env_repeat_done`をUART0へlog | 上と同じ | **不可**（実機未確認） | `deskcat_core::sensor::env` |
| `accel-sample-15`（単独） | 触れない | **Device IDが`0xE5`のときだけ**、`POWER_CTL`・`INT_ENABLE`（tapを止める）・`BW_RATE`・`DATA_FORMAT`・`FIFO_CTL`へ書き、±2 g・100 Hzの連続測定を始める。FIFOを読み、raw値と窓ごとの統計をUART0へlog | 書かない（Chip IDを読むだけ） | `boot`、ACK、`status`（センサー値は載せない） | **不可**（新しい書き込みを含む構成の通電手順と承認は未確定。2026-10-17にユーザーが承認した1回の通電が[EXP-033](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-033-accel-01adxl345の静止sampleaccel-sample-15の初回通電)にあり、この表の可否を変えない） | `deskcat_core::sensor::accel`、`deskcat_core::sensor::tap`（`INT_SOURCE`のaddress） |
| `touch-sample-14`（単独） | 初期化しない。`LCD-CS`（GPIO22）をHighに固定するだけ | 書かない（Device IDを読むだけ） | 書かない（Chip IDを読むだけ） | `boot`、ACK、`status` | **不可**（`EXP-038`はこの表の「不可」のまま、条件6つを満たさずにユーザーの承認を得て1回書き込んだ。touch用5本は`EXP-041`の終わりに足した状態のまま（同記録の「終わりの状態」）で、その後の現物は確認していない。`EXP-041`も同じく「不可」のまま、ユーザーの承認を得て1回書き込んだ。実機に書き込んだのはdevelop `79f29ea`の版（`EXP-038`）とdevelop `b9a04e8`の版（`EXP-041`。`T_IRQ`の変化と`MARK`のlog、busの持ち方の置き換えを含む）である。Power Budgetにこの構成の手順が無い。LCD module上のXPT2046はLCDのVCCで動くため、LCDのVCCを抜いたまま起動しない。実機側でユーザーの新たな承認が要る） | `deskcat_core::sensor::touch`、`src/touch.rs` |
| `touch-lcd-14`（単独） | 初期化と点灯。表情を帯ごとに塗り続ける。**LCDとタッチは`SpiDriver`を共有し、busは転送ごとに取る**（製品buildも同じ型。握り続ける型は`touch-sample-14`だけ） | 書かない（Device IDを読むだけ） | 書かない（Chip IDを読むだけ） | `boot`、ACK、`status`。`set_expression`は`hardware_unavailable`で拒否する | **不可**（`EXP-041`はこの表の「不可」のまま、ユーザーの承認を得て1回書き込んだ（develop `b9a04e8`の版）。LCDのVCC・9本・touch用5本が挿さった構成の手順と承認が要る。Power Budgetにこの構成の手順が無い） | `deskcat_core::sensor::touch`、`deskcat_core::face`、`src/touch_lcd.rs` |
| `debug-motion-19`（単独。製品buildには入らない） | 触れない | 書かない（Device IDを読むだけ） | 書かない（Chip IDを読むだけ） | `boot`、ACK、`status`。UART0のconsoleから読んだ`MOTION <name> <target>`は、servoを駆動せず、catalogが空のため全て拒否する。`set_expression`は`hardware_unavailable`で拒否する | **不可**（Power Budgetにこの構成の手順が無い。実機では動かしていない） | `src/debug_motion.rs`、`crates/deskcat-core/src/safety/` |
| `bringup-display-13` | 初期化と点灯。fillと四隅patternの後に消灯 | 書かない | 書かない | 同上 | **不可**（`docs/hardware/tbd-register.md`の`HW-TBD-042`。通電は[Hardware Safety Policy](../../docs/governance/hardware-safety-policy.md#値の決め方)の「値の決め方」の受け入れによる。Power Budgetの`touchを読まない製品build（no-touch-487）の通電の条件`の節の`XPT2046`の電流の箇条。Power Budgetの`DISP-01`追加接続のbring-upの手順を参照する。） | — |
| `face-21` | 初期化と点灯。点けたまま表情を描く | 書かない | 書かない | 同上。`set_expression`に受理のACKを返しうる | **不可**（`ACCEL-01`／`ENV-01`単体の手順は`bringup-i2c-15-16`単独限定、`DISP-01`の手順は`bringup-display-13`必須） | `deskcat_core::face` |
| `face-21,bringup-display-13` | bring-upの後も点灯のまま表情を描く（bring-upの間は`set_expression`を`busy`で拒否） | 書かない | 書かない | 同上 | **不可**（`docs/hardware/tbd-register.md`の`HW-TBD-042`。通電は[Hardware Safety Policy](../../docs/governance/hardware-safety-policy.md#値の決め方)の「値の決め方」の受け入れによる。Power Budgetの`touchを読まない製品build（no-touch-487）の通電の条件`の節の`XPT2046`の電流の箇条。Power Budgetの`DISP-01`追加接続のbring-upの手順を参照する。） | `deskcat_core::face` |
| `tap-21` | 触れない | **ADXL345のDevice IDが`0xE5`のときだけ書く**（`deskcat_core::sensor::tap::shake::registers`。`SHAKE`が`Some`でLinkを使うなら10件。一致しなければ何も書かず、Device IDを読むだけ）。INT線は使わず`INT_SOURCE`をI2Cで読む | 書かない | `boot`、ACK、`status`、`tapped`・`shaken`（Device IDが`0xE5`でなければどちらも送らない） | **不可**（`ACCEL-01`／`ENV-01`単体の手順は`bringup-i2c-15-16`単独限定） | `deskcat_core::sensor::tap` |
| `mem-probe-23,face-21,tap-21`（#23の計測用。製品buildと同じ構成（タッチの撫での判定と`ENV-01`の周期測定・`environment`の送出を除く）にlogを足す） | 初期化と点灯。点けたまま表情を描く（製品buildと同じ）。タッチは読まない（製品buildと違う） | **ADXL345のDevice IDが`0xE5`のときだけ書く**（製品buildと同じ） | 書かない（Chip IDを読むだけ） | `boot`、ACK、`status`、`tapped`・`shaken`（IDが一致した場合）。`show_text`と`set_expression`を受理する。`environment`は送らない（周期測定は製品buildだけ） | **不可**（`DISP-01`追加接続の手順の条件(2)は`bringup-display-13`を要求し、製品buildの節（Power Budgetの`製品build（featureなし）の通電の条件`。`TBD`）の対象でもない。この構成の通電は、ユーザーの承認が要る） | `src/mem_probe.rs`。health snapshotと同じ周期（10秒）で、空きheap、起動からの最小の空きheap、main taskのstackのhigh water markを1行logへ出す。**この構成だけが`unsafe`を持つ**（`main.rs`の先頭の`cfg_attr`。製品buildは`forbid(unsafe_code)`のまま） |
| `tap-21,face-21,bringup-display-13`（デモ用） | `face-21,bringup-display-13`と同じ | `tap-21`と同じ（Device IDが`0xE5`のときだけ書く） | 書かない | 上の全部。ただし`head_touched`と`environment`は送らない（撫での判定と`ENV-01`の周期測定・送出は既定・製品だけ） | **不可**（`docs/hardware/tbd-register.md`の`HW-TBD-042`。通電は[Hardware Safety Policy](../../docs/governance/hardware-safety-policy.md#値の決め方)の「値の決め方」の受け入れによる。Power Budgetの`touchを読まない製品build（no-touch-487）の通電の条件`の節の`XPT2046`の電流の箇条。Power Budgetの`DISP-01`追加接続のbring-upの手順を参照する。） | `deskcat_core::face`、`deskcat_core::sensor::tap` |

**LCDを点けるbuild（既定・製品と、`bringup-display-13`か`face-21`を含む構成）は、`TOUCH-CS`（GPIO21）をHighに保つ**（転送の間だけLowにする）。この段の構成のうちタッチを読むのは既定・製品だけで（`src/touch.rs`の`StrokeDetector`。`no-touch-487`付きは`IdleTouch`で読まない）、`bringup-display-13`か`face-21`を含む構成は読まない（`IdleTouch`）。`touch-sample-14`・`touch-lcd-14`は別の型でタッチを読む（上の表）。GPIO21には外部10 kΩのpull-upがあり、High はその電気的な状態と同じ側である。

この表に無い組み合わせ（`bringup-led-514`、`bench-servo-test-17`・`bench-servo-90-17`（`bench-servo-test-17`を含む）、`debug-motion-19`と`face-21`・`tap-21`・`bringup-display-13`との組み合わせなど）は対象外であり、この表は通電の可否を決めていない。`bringup-led-514`は、2026-10-12にユーザーが承認した条件（LEDの2枝を足して通電すること。書き込みと各回の通電）で、ESP32単体へ通電した。承認と観察は[led-514-demo.md](../../docs/hardware/led-514-demo.md)と[EXP-025](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-025-追加ledの点灯試験赤だけ白だけ両方)にある。
`tap-21`が足す負荷（測定modeの`ACCEL-01`の約140 µA typ）の扱いは、Power Budgetの`face-21`の常時点灯の段落が持つ。
**揺れ（`shaken`。Protocol §4.3a、#685）の検出は、`deskcat_core::sensor::tap::shake::SHAKE`の暫定の値で有効になる**（値と根拠、確かめていないことは`deskcat_core::sensor::tap::shake`が持つ。`None`なら有効にならず、Activityを設定せず、`shaken`も送らない）。実機で`shaken`がPiへ届くことは確かめていない。
デモのジェスチャは、`tap-21`では「撫でる」ではなく「指で、ADXL345のモジュールを軽く叩く」である（閾値の根拠は`crates/deskcat-core`の`sensor::tap`）。

## 未確定の前提

- 機種と搭載moduleは確定している。根拠は[hardware-bom.md](../../docs/hardware/hardware-bom.md)のMCU-01、chipの識別は[esp32-rust-toolchain.md](../../docs/toolchains/esp32-rust-toolchain.md)が持つ。
- **USB抜き差しによる電源再投入後の起動出力は未検証である**（host側のserial portがUSB enumerate後にしか存在せず、その時点で起動出力が終わっているため）。
- flash・実機通電はESP32 Flash / HIL profile端末と人間の監視を要する（[Hardware Safety Policy](../../docs/governance/hardware-safety-policy.md)、初回通電）。
