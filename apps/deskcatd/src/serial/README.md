# `deskcatd`の`serial`

`apps/deskcatd`のmoduleである（#903で`crates/deskcat-serial`から移した。Piだけが使うため）。
下の`src/…`・`tests/…`・`examples/…`・`Cargo.toml`は、`apps/deskcatd`から見たpathである。

Host側のserial session。上限付きのread／write、切断の観測、再接続の上限とrate limit、
上限のある送信queueを持つ。

wire仕様の正本は[ESP32–Pi Protocol](../../../../docs/protocol/esp32-pi-protocol.md)である。
message型、検証、上限付きline受信は[`deskcat_core::protocol`](../../../../crates/deskcat-core/src/protocol/README.md)が持ち、
**このmoduleは再実装しない。**

## 範囲

含むもの:

- port名とbaudを設定として扱う型（`SerialConfig`）
- byte列を運ぶ層の境界（`Transport`）とI/O errorの分類（`IoDisposition`）
- 上限のある送信queue（`Outbox`）
- 送信側の`id`採番（`IdAllocator`）
- 接続stateとcounter（`Session`）
- 実serial portの上で`Transport`を満たす型（`SerialDevice`）。`serial2`でportを開き、
  切断のerrnoと読みのtimeoutを契約どおりに正規化する（下記）
- ESP32 peer sessionの状態（`PeerSession`、`src/serial/peer.rs`）。`boot`のsession遷移、
  duplicate履歴、`hello`／`boot`以外の`stale_session`判定、Piが送った`ping`／
  `get_status`／`set_expression`への応答の相関（[Issue #12](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/12)）
- 現在sessionのduplicate履歴（`DuplicateHistory`）。保持件数と保持期間
  （`PROTO-TBD-005`）は`DuplicatePolicy`として呼び出し側から受け取り、値を持たない。
  **定義は`crates/deskcat-core/src/protocol/duplicate.rs`にある**（hostとfirmwareで共用するために
  [Issue #19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)で移した）。
  このmoduleは`deskcatd::serial::duplicate`としてre-exportする（#903の前は`deskcat_serial::duplicate`）
- 受信frameの振り分け（`handle_frame`、`src/serial/coordinator.rs`）。`ack`の相関、`status`の受理、
  現在sessionのeventの受け渡し、ESP32→Piで定義されていないtypeの計上

含まないもの:

- **実portを開いての確認**（下記）
- **domain動作。**感情、性格、行動判断、独り言は入らない。公開するのは
  connection stateとcounterだけである
- **単位時間あたりの受理上限、session遷移budget、cooldown。**`PROTO-TBD-012`が
  未確定であり、値を推測しない。`PeerSession`はこれらのbudgetに依存しない部分だけを
  扱う（`src/serial/peer.rs`のmodule doc参照）

## 実deviceのbackend（`SerialDevice`）

`serial2`でportを開く。crateの選定は[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#依存関係)の「依存関係」の
依存追加の手順に従い、`Cargo.toml`のcommentへ8項目（必要性・公式性・保守状況・target・
license・security・build負荷・代替）を記録した。**`serialport`は採らなかった。**
MPL-2.0であり、`nix`／`bitflags`／`unescaper`とCの`libudev`を引く。
Pi Zero W（公称512 MB、実測の使用可能memoryは**426 MiB**。**依存を伴うbuildがmemory不足で
安定しないかは未評価のまま残っている**——
[Raspberry Pi Rust toolchain](../../../../docs/toolchains/raspberry-pi-rust-toolchain.md)、
[Version Record](../../../../docs/toolchains/version-records/2026-08-17-pi-direct-build-native.md)）へ
持ち込む量を最小にするため、Linuxでの推移依存が`cfg-if`と`libc`の2つだけである
`serial2`を採った。

`serial2::SerialPort`は`Read + Write`を実装するため、`transport.rs`のblanket implで
**そのままでも既に`Transport`である。**それでもnewtypeを置くのは、**下層のerrorを
2点だけ正規化するため**である。

| 正規化 | なぜ要るか |
|---|---|
| `EIO`／`ENXIO`／`ENODEV` → `BrokenPipe` | LinuxでUSB serialを抜くとこのerrnoが出るが、standard libraryは対応する`ErrorKind`を持たない。`IoDisposition::classify`は知らないkindを`Fatal`にするため、**正規化しないと切断が再接続の経路へ入らない** |
| `read`の`TimedOut` → `WouldBlock` | `serial2`は`poll`満了を`TimedOut`で表すが、`Transport`の契約は「今はdataが無い」を`WouldBlock`と定めている。移さないとidleのあいだ`counters.timeouts`が増え続ける。**`write`側は移さない**（送信bufferが詰まったままなのは実際に異常である） |

`EBADF`と`ENOTTY`は**写さない。**再接続では直らないため`Fatal`が正しい。

**`open()`のerrorを`IoDisposition::classify`へ渡さない。**同関数が分類するのは確立済みの
linkの上で起きたerrorである。openの`ENOENT`／`EACCES`／`EBUSY`はUSBの再列挙中に起きる
一時的なものだが、`classify`はこれらを`Fatal`にする。再接続のloopは、openの失敗を
`Session::begin_reconnect()`が`None`を返すまで単純に再試行する。

**ただし、portのlockが取れなかった失敗（`SerialDevice::is_port_locked`）は再試行しない。**別の実行体がportを
使っている。開き直しを続けると、その実行体が終わった隙にportを取り、次に起こされた`deskcatd`を締め出す。examplesはこのとき終了code 75（`PORT_LOCKED_EXIT`）で終わる。

## examplesをPiでbuildする前に

下の2つのexample（`show_text_probe`・`serial_link`）は`deskcatd`のexampleであり、`deskcatd`の依存
（`ureq`、`native-tls`、`openssl`）ごとbuildされる。**#903で移す前の`deskcat-serial`とは違い、Piには
`libssl-dev`が要る。**`libssl-dev`が無いPiで、`deskcatd`のbuildが`openssl-sys`で止まった記録は
[EXP-027](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-027-pi-zero-wでdeskcatdを直接buildしhttps接続とsystemd-credentialと偽esp32での常駐を観察した)にある（#903で移す前のtree）。
そのときの表示は、OpenSSLが`pkg-config`のsearch pathに見つからないというものだった。
EXP-027の時点で、そのPiには`pkg-config`が導入済みだった。`pkg-config`が無いPiでどうなるかは確かめていない。
Pi上の検証済みのcommandと、`deskcatd`がまだ検証済みではないことは、
[検証済みコマンド](../../../../docs/toolchains/verified-commands.md#raspberry-pi)の`Raspberry Pi`の節が正本である。

## 任意の`show_text`を送る（`show_text_probe` example）

[Issue #23](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/23)の残作業である`PROTO-TBD-007`
（textの上限とLCDのlayout・memoryの計測）の入力を、実機の窓で出すための試験用の送り手である。
`hello`→`boot`のACKでESP32 sessionを確立してから、`show_text`を1件だけ送り、ACK（`ok`／`rejected`とcode）を
`show_text_result: …`の1行で表示して終わる。`deskcatd`のoptionではなく、製品の動作は変えない。
textそのものとdevice名は出力しない。

```bash
cargo run --example show_text_probe -- --port <path> --baud <rate> --duplicate-capacity <n> --duplicate-retention-ms <ms> --seconds <n> --text <string> [--repeat <n>] --duration-ms <ms> [--verbose]
```

送る4点（20字、21字、884 byte、30000 ms）と、送るときの注意は`examples/show_text_probe.rs`のmodule docにある。
Piでの実行は実機側の担当で、この節の確認はhost（VM）のunit testまでである。

## 動かす（`serial_link` example）

`SerialDevice`を呼ぶ実行体を1つ持つ。**このmoduleはloopを持たない**（`Session`は
transportを所有せず、pumpの引数で受け取る）ため、呼び出し側の形をここに置く。

```bash
cargo run --example serial_link -- --port <path> --baud <rate> --duplicate-capacity <n> --duplicate-retention-ms <ms> [--seconds <n>] [--ping-count <n>] [--motion-expire-after-ms <ms>] [--verbose]
```

`--port`と`--baud`は**どちらも必須である。既定値を持たせない。**Pi linkの`/dev/serial0`は
[EXP-029](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-029-piのserial_linkで実portgpio-uartdevserial0を開き行の往復とprotocolの往復と信号線を外したときの観察を行った)でopenと往復を観察した。
baudの確定は`PROTO-TBD-001`で、115200は`Candidate`である。渡した値は記録にそのまま残る。
`--duplicate-capacity`と`--duplicate-retention-ms`（`boot`のduplicate履歴の保持件数と保持期間）も
同じ理由で必須である。正本は`PROTO-TBD-005`で未確定である。

**出力にdevice名を書かない。**`Version Record Template`の禁止項目であり、出力を
そのまま記録へ貼れるようにしてある。

`--verbose`を付けない限り`Info`までを出す。`Debug`にするとread timeoutごとに1行出て
（既定50 msなので毎秒20行）、長時間の観察では本当のeventが埋まる。

この実行体は、受信したframeを種類を問わず`handle_frame`で`PeerSession`
（[Issue #12](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/12)）へ渡し、送った`hello`の`id`を
`note_hello_sent`で記録し、pumpの1周ごとに`retry_due_requests`でACK timeoutした`get_status`を送り直す。
`retry_due_requests`は、確立の直後にqueueへ入れられなかった`get_status`も送る。
接続したら`Startup`の`hello`を1回送り、送り直さない。ESP32は`PortReopen`の
`hello`を受理しないので、linkが切れたら再接続せずに停止する。
GPIO UARTで相手が応答しなくなってもdevice errorが出ない場合に備え、実行体は定期的な
`ping`の相関ACKを監視する。再送予算を使い切ったprobeが連続したら`disconnects`へ計上して
停止する（失敗の終了code）。周期1秒、連続2 probeの閾値は**暫定値**である（`PROTO-TBD-010`）。
単発のread timeoutは切断にしない。
`--ping-count <n>`（1以上）は別の診断用`ping`を最大n件送る。ACKの相関と、ACK timeoutでの同じ`id`の再送は、`get_status`と同じ経路である。診断用pingに周期は持たない。省いてもlink監視のprobeは動く。
根拠の読み方: 終了時の`counters: pings_sent=… ping_acks=… ping_rejected=… ping_retries=… ping_gave_up=…`は通算である。`pings_sent`と`ping_acks`が等しくn以上なら、送った`ping`のすべてに`ok`のACKを相関できた（n未満なら、まだ送り終えていない。等しくなければ、拒否・取り下げ・未決のまま終了・ESP32 sessionの切替で捨てた`ping`がある。`peer: session_switches`は最初の確立でも1になり、2以上なら切替があった）。これは「`ping`へのACKを相関した」根拠であり、`boot`→ACK→`get_status`→`status`の往復の成立とは別に記録する。ESP32側のlogと突き合わせる。

### #12 の `play_motion` 拒否診断

`--motion-expire-after-ms <ms>`を指定すると、空catalogに存在しない
`__deskcat_issue_12_reject_only_probe__`だけを送る。**実行前にESP32へ書いたfirmwareが
`develop`の`b3d86ce`以降で、`MotionCatalog::empty()`を使い、servoへ渡さず必ず拒否する版か確認する。**
これはmotionの動作を試すコマンドではない。`--seconds`も指定する。診断中は通常のlink probeを
止め、`--ping-count`との併用を拒否する。

```bash
cargo run --example serial_link -- --port /dev/serial0 --baud 115200 \
  --duplicate-capacity 8 --duplicate-retention-ms 30000 \
  --motion-expire-after-ms 12000 --seconds 60
```

115200は`PROTO-TBD-001`の候補値、firmwareの保持件数8・期間10秒は`pi_link.rs`の**暫定値**
（`PROTO-TBD-005`）である。別のfirmware版ではその値を読み直し、`--motion-expire-after-ms`を
firmwareの保持期間より長く、Piの`--duplicate-retention-ms`を待ち時間より十分長くする。
後者が短いとsession切替後の`boot`再送がPi側で`duplicate_expired`になり、診断は完了しない。

| 送信 | 期待するACK | 実行体の専用counter | ESP32 log |
|---|---|---|---|
| 初回の`play_motion` | `rejected/invalid_payload` | `first_rejected=1` | `pi_rx_play_motion_rejected ... replayed=false` |
| 同じ`(sid, id)`を再送 | 同じ`rejected/invalid_payload` | `replay_rejected=1` | 同じidentityで`replayed=true` |
| 保持期間を越えて同じIDを再送 | `rejected/duplicate_expired` | `duplicate_expired=1` | `code=duplicate_expired` |
| 新しいPi sidの`hello`後に旧sidから再送 | `rejected/stale_session` | `stale_session=1` | `code=stale_session` |

成功時は`motion: first_rejected=1 replay_rejected=1 duplicate_expired=1 stale_session=1 complete=true`
を出す。これは**実行体が相関したACKの数**である。firmwareの`status.payload.protocol` counterは
現版で0固定なので、この表の観測には使わない。firmware logと`sid`・`id`を突き合わせて
replayの判定を確認する。空catalogの拒否経路での観測であり、実motionの実行が二度起きないことを
実機で確かめた結果とは扱わない。motion名・speed/repeatの上限、保持方針、受理budget、
command ageは`PROTO-TBD-008`・`005`・`012`・`013`のままである。

**ESP32が`boot`→ACKより先の往復に応えるのは、`firmware/esp32`を
[Issue #487](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/487)のPR B2
（[PR #529](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/529)）以降のsourceから、Pi linkを持つbuild（`bench-servo-test-17`を有効にするbuild以外）で書き込んだ場合である。**
PR B2で、ESP32は`hello`／`ping`／`get_status`にACKを返し、`get_status`にはACKの直後に`status`を返す。
初回の接続で`boot`より先に`hello`のACKが届けば、`hello`のACK（ESP32の`sid`を未承認のため
`unapproved_hello_acks`へ数える。仕様§6）→`boot`とそのACK→`get_status`のACKと`status`、の順になる
はずである。届く順序とESP32の状態によって`hello`のACKの数え方は変わる（正本は`PeerSession`の
`pending_hello`のdocと`tests/serial_simulator.rs`）。
往復の順と、成り立つ条件は`examples/serial_link.rs`のmodule docにある。
[EXP-029](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-029-piのserial_linkで実portgpio-uartdevserial0を開き行の往復とprotocolの往復と信号線を外したときの観察を行った)で、実portからの`boot`→ACK→`get_status`→`status`と
診断用`ping`3件へのACKを観察した。`PeerSession`のsession logicのhost testは、simulator test
（`tests/serial_simulator.rs`）と、この実行体を擬似端末で走らせた下の表の範囲である。
実portでのlink喪失判定は未確認である。記録では**「行が通った」と「protocolが成立した」を
書き分ける。**

### host（VM）で確認済みの挙動（link監視追加前の実行記録）

**擬似端末を相手に実走させた。実serial portではない。**下の表の「実行A」「実行B」「実行C1」「実行C2」は、このmoduleの`serial_link`（#12の受信の配線を入れた版。実行C1・C2は`--ping-count`を入れた版）を、fixtureの行で応える偽のESP32（repositoryに置いていないscript）と擬似端末で繋いだ別々の実行である。

| 確認 | 結果 |
|---|---|
| 存在しないportを指定 | openの失敗が`Fatal`にならず、backoffが100→200→400→800→1600 msと伸びて上限5回で`Stopped(ReconnectExhausted)` |
| 行の往復 | `hello`を123 byte書き出して相手が受信。相手の`ping`行を受信して`sid`／`id`／型まで復元 |
| idle | 4秒で`retries=80`、**`timeouts=0`**。「dataが無いだけ」をtimeoutとして数えていない |
| 相手を落とす | 切断を観測（`disconnects=1`）し、再接続へ入って上限で停止 |
| 未承認の`sid`の`hello`のACK（実行A。相手は`hello`を受けると、`boot`と同じ`sid`でACKを返す。`boot`はまだ送っていない） | `hello`の結果として受理せず、`unapproved_hello_acks=1`、`unmatched_acks=0` |
| `boot`を受信（実行A。相手は上のACKの0.2秒後に`crates/deskcat-core/tests/fixtures/valid.json`の`boot_minimal`を送り、`get_status`を受けるとACKと同じfileの`status_snapshot`を続けて返す） | `Established`へ移り、`boot`のACKと`get_status`を送出。`get_status`のACKを相関させ（logの`ackを相関した: request=GetStatus`）、続く`status`を応答として扱う（`solicited=true`） |
| `get_status`にACKが来ない（実行B。相手は実行Aと同じだが、`get_status`に応答しない） | ACK timeout（`SerialConfig::new`の既定の`RetryPolicy::provisional`。500 ms、`max_retries`は1）の後に同じ`id`で1回送り直し（偽のESP32が`id=3`の`get_status`を2回受信した）、予算を使い切って取り下げる（logの`応答待ちを取り下げた`） |
| `--ping-count 3`（実行C1。相手は実行Aと同じだが、`ping`にもACKを返す） | `pings_sent=3 ping_acks=3 ping_rejected=0 ping_retries=0 ping_gave_up=0`。logの順は、`ping`をqueueへ入れる→そのACKを相関→次の`ping`、の繰り返し。偽のESP32は`ping`の`id`4・5・6を各1回受信した |
| `--ping-count 3`（実行C2。相手は実行C1と同じだが、1件目の`ping`にだけACKを返す） | `pings_sent=3 ping_acks=1 ping_rejected=0 ping_retries=2 ping_gave_up=2`。偽のESP32が`ping`の`id`5・6を各2回受信し（同じ`id`で1回再送）、予算を使い切って取り下げる（logの`応答待ちを取り下げた`）。ESP32側のlogとの突き合わせは、偽のESP32のため行っていない |

## 実機に残っていること

**このmoduleの自動testはhost（VM）上である。**testは`SerialPort::pair()`の擬似端末を使い、
実のfile descriptor越しに行の復元、切断（`EIO`）、idle、送出を確認している。
**`SerialDevice::open()`は、lockを拒む経路（普通のfileの上）だけを自動testで呼んでいる。**実機でのopenと往復は
[EXP-029](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-029-piのserial_linkで実portgpio-uartdevserial0を開き行の往復とprotocolの往復と信号線を外したときの観察を行った)に記録した。

[Issue #11](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/11)の後半に残るもの:

- 実portでのlink喪失判定とpartial I/Oの確認（openと行の往復は`EXP-029`で観察済み）
- **`HUPCL`の判断。**既定ではcloseでDTRが落ちる。**本projectのESP32 boardでDTR／RTSが
  自動resetへ繋がっているかは確認していない。**繋がっていれば再接続のたびにESP32が
  再起動することになり、`boot`／`hello`のhandshakeに効く。現物の確認と判断はprotocol側の
  話であり、**このmoduleでは触っていない**。**Pi linkはGPIOのUART（TX／RX／GNDだけ。[gpio-assignment.md](../../../../docs/hardware/gpio-assignment.md)の
  `Pi–ESP32間のtransport`節）であり、PiのDTRはESP32へつながらないため、Pi linkではこの再起動は起きない。**
  当てはまるのは、hostがESP32 board上のUSB-UARTブリッジ（USB）を開く場合だけである（Pi linkの試験中に、
  PCのserial monitorでESP32のdebug logを読む場合もこれに当たる。再起動が起きるかは確かめていない）
- Pi上で変更後のcrateをbuildできるか（変更前の`serial_link`は`EXP-029`でbuild済み）

## 既定値は暫定である

再接続の回数上限とbackoff、送信queueの容量は**設定parameterとして受け取る。**
`ReconnectPolicy::provisional()`と`SerialConfig::DEFAULT_OUTBOX_CAPACITY`が返す値は
**暫定であり、確定値ではない。**

正本は`PROTO-TBD-012`（単位時間あたりの受理上限、送出上限、cooldown）と
`PROTO-TBD-017`（再送契約のparameter）であり、**いずれも負荷試験・reconnect試験待ち**である。
これらが確定したら、暫定値を置き換えたうえでこの節を更新する。

`SerialConfig`は`Default`を実装していない。device名とbaudに既定値を持たせると、
確認していない値が設定の既定として固定される。§2の`115200`も`Candidate`であり、
確定値は`PROTO-TBD-001`である。

**不正な設定はpanicではなく`ConfigError`で返す。**port名が空、baudが0、queue容量が0、
backoffの初期値が0、backoffの上下が逆、のそれぞれに変種がある。これらは呼び出し側から
渡る値であり、`assert!`で落とすとhost processごと終わる。分類して返し、初期化側が
logとcounterへ落とせるようにする。**とくにbackoffの初期値0は、`backoff()`が常に0を返して
rate limitを実質的に無効化するため受け付けない。**

## `id`の上限に達したときの動作

仕様§3の`PROTO-TBD-003`をそのまま実装する。

- `id`をwrapさせない
- 次に割り当てる新規`id`が`u32`の上限値そのものになった時点で、その上限値を
  終端報告のために予約し、それ以外の新しい`(sid, id)`を要する送出をすべて止める
- 予約と払い出しは`&mut self`で直列化する。採番点を複数持たない
- 上限値そのものは正当な`id`である。受信側に予約値の判定を足さない
- 既に送出したmessageの再送は同じ`(sid, id)`で行うため、上限到達後も実行できる

**`sid`は自動で選び直さない。**復帰はprocessの再起動、または運用者の明示的な
session resetによる（§3.1）。

## 設定を将来どこへ移すか

`config`（型付き設定と検証。`src/config/`）へは、まだ移していない。`SerialConfig`は当面ここに置くが、
`config`へ移す前提とする。移すときも「**既定値を持たないfieldがどれか**」という
性質は保つ。

## 検証

**commandの正本は[検証済みコマンド](../../../../docs/toolchains/verified-commands.md)である。**
repository rootで実行する。**ここへcommandを写さない**（[#911](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/911)）。

lint levelはroot `Cargo.toml`の`[workspace.lints]`が持つため、`-D warnings`は要らない。

`Cargo.toml`の`[lints] workspace = true`を消さない。workspace lintはmemberへ
自動継承されず、消すと`unsafe_code = "forbid"`、`missing_docs = "warn"`、
`clippy::all = deny`がすべて無効になる。**しかもbuildは通るため気づかない。**
