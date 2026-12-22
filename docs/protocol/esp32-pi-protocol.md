# ESP32–Raspberry Pi Protocol

> 状態: Draft v2 — transport制限、session境界、流量制限の実装fixtureは引き続き検証が必要
> 正本とする情報: serial（UART）／JSON Linesのwire上の動作

## 1. 適用範囲

このprotocolは次を伝送する。

- ESP32からRaspberry Piへのboot、入力、sensor、fault、status event
- Raspberry PiからESP32へのdisplay／motion command
- Acknowledgement、error、health check、reconnect時の同期

任意のbinary asset、firmware update、audio、camera data、secretは伝送しない。

## 2. Transport

| 特性 | 初期値 | 状態 |
|---|---|---|
| 物理／論理link | UART。pinと接続の条件の正は[GPIO Assignment](../hardware/gpio-assignment.md)の`Pi–ESP32間のtransport`節 | Project decision（2026-09-28、[#446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)） |
| Encoding | UTF-8 | Project decision |
| Framing | 1行に一つのJSON object | Project decision |
| 送信時line ending | `\n` | Draft。実機でwireのbyteは測っていない |
| 受信可能なline ending | `\n`。直前の`\r`は除去する | Draft |
| UART framing | 8N1、flow controlなし | Candidate |
| Baud | 115200 bps | Candidate。両端で検証する |
| Encode済み最大line | 改行を含む1024 bytes | Candidate。検証が必要 |

Protocol channelから送信するすべてのbyteは、有効にframe化されたmessageの一部でなければならない。自由形式のfirmware logでJSON lineを分断してはならない。

**Pi linkはUART0を使わない**（[#487](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/487)）。UART0は書き込みとdebug logに使う（stdinを読むbuildは`firmware/esp32/src/console.rs`が持つ）。

次を既知の例外として残す（ESP32→Pi方向）。

- **UART1のdriverの初期化時のglitchと、ROM／2nd-stage bootloader・panic handlerの出力（未確認）。**glitchは、Pi側で不正なbyteとして受けうる。resetからdriverの初期化までの区間にGPIO13へ出力が向くか、panic handlerの出力がUART1へ出るかは、確かめていない（firmware applicationの制御外である）。

受信側は、改行を含む化けたbyte列の後、改行境界で再同期できる。**実機では未検証であり、改行を含まない不正byte列が後続frameの先頭（最初の`boot`行を含む）へ連結するcaseも未検証である。**連結した行は壊れた行として捨てられる。

受信bufferの容量は`\r`を除去する前のbody長で判定する。**`\n`終端なら収まる行が`\r\n`終端では`line_too_long`になりうる。**

**Pi linkを持つbuildの既知の逸脱：**

- (i) decodeで拒否した行（未対応のtype、payloadやenvelopeの不正）には、§8の相関ACKを返さない。拒否した行の`(sid, id)`を取り出さないためである。型の無い`show_choices`もこれに当たる。commandごとの今の扱いは`firmware/esp32/src/pi_link.rs`のmodule docの表が持つ。
- (ii) §7のParser counterによる区別を`log`でだけ行う。`ProtocolCounters`は増やさず、`get_status`へ返す`status`のcounterは0のままである。
- (iii) §8.1／§8.2の流量制限を実装していない。

## 3. Envelope

```json
{"v":1,"sid":41207,"id":1234,"ts_ms":456789,"type":"head_touched","payload":{"duration_ms":720}}
```

| Field | 型 | 必須 | 意味 |
|---|---|---:|---|
| `v` | `u16` | Yes | Protocol major version |
| `sid` | `u32` | Yes | 送信側のsession ID。起動ごとに新しい値を選ぶ |
| `id` | `u32` | Yes | 同一session内で単調増加するmessage ID |
| `ts_ms` | `u64` | Yes | 送信側のuptime（milliseconds）。`u32`は約49.7日でwrapし、長時間動作で`ts_ms`の単調性が崩れる |
| `type` | string | Yes | snake_caseのmessage type |
| `payload` | object | Yes | Type固有のfield |

規則:

- Top-level valueのtypeが異なる場合は不正とする。宣言した幅に収まらない値、負数、非整数は`invalid_envelope`で拒否する。
- 空のpayloadは`null`ではなく`{}`とする。
- `ts_ms`はwall-clock timeではなく、device間で直接比較できない。
- 送信側が再起動したとき、`sid`を新しい値へ変更し、`id`を初期値へ戻す。
- **processが再起動したときは、必ず新しい`sid`を選ぶ。**再起動しても同じ`sid`を名乗ると、受信側は遷移を検知できず、旧sessionの処理済みの`id`の記録（§9）が新しい`id`空間へそのまま適用される。衝突を知った後の扱いは§3.1で規定する。
- **`sid`が変わるのは、processの再起動と、運用者の明示的なsession reset（§3.1）の2つだけである。**ESP32は`stale_session`を受けても`sid`を選び直さない。serial linkの切断と再接続だけでは`sid`を変えない。
- Message同一性は`id`単独ではなく`(sid, id)`の組で判定する。
- Typeに別の規定がない限り、同じmajor version内では未知の追加payload fieldを無視してよい。
- 未知のmessage typeは`unknown_types`を増加させ、方向ごとに次のとおり扱う。
  - **Pi→ESP32**: `sid`と`id`を復元できる場合は、`code: unknown_type`の相関ACK（§8）を返す。復元できない場合は応答せず計数だけを行う。
  - **ESP32→Pi**: 応答せず無視する。Piは新しいevent typeの追加を前方互換に受け入れる。
  - どちらの方向でも**受理budgetを消費しない**。`unknown_type`の送出は§8.2の送出上限の対象とする。
  - この判定は§8の手順7で行い、**session権限判定（手順8）より先**である。直前の1件の`sid`や未知の`sid`であっても、typeが未知であれば`stale_session`ではなく`unknown_type`を返し、`stale_sessions`は増やさない。

type固有payloadのfieldは次のとおりとする。必須fieldの欠落と、表の型に収まらない値は`invalid_payload`で拒否する。省略可のfieldの`null`は、省略と同じに扱う。

| type固有payloadのfield | 型 | 必須 |
|---|---|---|
| `set_expression.name` | string。§5.2の初期のexpression名のいずれか | 必須 |
| `set_expression.transition_ms`、`show_text.duration_ms`、`head_touched.duration_ms`、`lifted.duration_ms` | `u32`（ms） | 必須 |
| `show_text.text` | UTF-8 string。上限は§5.4、制御文字は§7 | 必須 |
| `play_motion.name` | UTF-8 string。byte長にこの型の上限を置かず、行の最大長（§2）が縛る。受理する名前はfirmwareが持つ（§5.3） | 必須 |
| `play_motion.speed` | 有限の32-bit浮動小数点数。上限を設ける（§5.3）。値は`PROTO-TBD-008`で未決 | 必須 |
| `play_motion.repeat` | `u32`。上限を設ける（§5.3）。値は`PROTO-TBD-008`で未決 | 必須 |
| `environment.temperature_c`、`environment.humidity_pct`、`environment.pressure_hpa` | 有限の32-bit浮動小数点数 | 省略可 |
| `head_touched.strength`、`tapped.magnitude_g`、`shaken`の強さ | 持たない。受けた場合は上の未知の追加fieldとして無視する | — |

**送信側が`id`の上限に達したときの動作**（`PROTO-TBD-003`で確定）:

- **`id`はwrapさせない。**wrapは`(sid, id)`の一意性を壊し、新しいcommandが§9のduplicateと判定される。
- **次に割り当てる新規`id`が`u32`の上限値になった時点で、その値を終端報告のために予約する。**予約した`id`は`protocol_fault`ちょうど1件にだけ使う。それ以外の新しい`(sid, id)`を要する送出は、command、event、`status`、完了event、fault eventのいずれも、この時点からすべて止める。
- **予約と払い出しは不可分に行う。採番は単一の点で直列化し、上限値に達した採番要求は「予約済み」として拒否する。**
- **上限値そのものは正当な`id`のままとする。**受信側に特別な判定を足さない。
- **既に送出したmessageの再送は、同じ`(sid, id)`で行うため新しい`id`を消費しない**（§9）。上限に達した後も、各節の有限budgetが残る範囲では再送してよい。
- **`id`の枯渇を`sid`変更の契機にしない。**`reason`を`startup`として新しい`sid`を名乗ってはならない。復帰は、processの再起動か、運用者の明示的なsession reset（§3.1）による。**protocolはその再起動の自動化を禁じない。**

**連続運転する機器では到達しうる。到達しない前提で実装しない。**

### 3.1 Session IDが必要な理由

`id`は送信側の再起動でresetされる。一方で受信側は処理済みの`id`の一部を覚える（§9）。Piの再起動を検知できなければ、新しい`play_motion`が`duplicate_expired`で拒まれ、逆に旧sessionの遅れた再送が新しい`id`として受理されうる。`sid`と`hello`は、この不一致を構造的に防ぐ。

**ESP32がPiの`sid`について覚えるのは、直前の1件だけである。**`hello`で遷移したとき、それまでの`sid`を次の遷移まで覚え、その`sid`の`hello`を`stale_session`で拒否する。保持期間、保持件数、遷移の上限は持たない。2回の遷移をまたいで届く旧`sid`の`hello`は拒否できず、これはPi→ESP32が1本のUARTで、書き手が1つのPi processであることに頼っている。書き手を1つに保つため、Piの実行体はportを排他のlockで開き、取れなければprocessを終える（lockを取らない別のprogramは防げない）。

**PiはESP32の`sid`を1つだけ覚え、旧`sid`を持たない**（§4.1）。

`sid`は乱数を含みうるため、値の大小や変化だけでは、新しいsessionか遅れて届いた古いmessageかを区別できない。**ESP32は、`sid`の変化を検知しただけでは切り替えない**（§5.1）。

`sid`の生成方法は確定済みである。ESP32は不揮発counter（`firmware/esp32/src/main.rs`の`generate_sid`）、Piはprocessの起動ごとにOSの乱数（`apps/deskcatd/src/sid.rs`の`sid_from_os`。[#491の決定](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/491#issuecomment-5965350355)。Pi実機では未確認）から選ぶ。衝突許容確率は`PROTO-TBD-011`とする。

Piが新しく選んだ`sid`が、ESP32の覚えている直前の1件と衝突すると、`hello`は`stale_session`で拒否され続ける。次を規則とする。

- **`hello`に対して`stale_session`を受けたPiは、processを終える。**起動し直したprocessが新しい`sid`を選び、`id`を初期値から始める。`hello`への`stale_session`は衝突以外では起こらない。
- **`sid`を選び直すのは、明示的な`stale_session`を受信したときだけである。**ACKが無いだけでは選び直さない。最初の`hello`が処理済みでACKだけが失われていた場合、新しい`sid`で送り直すと2回目のsession遷移が確定し、（§5.1の手順3の条件のとき）servoの停止がもう一度起きる。
- `hello`が無応答の場合と、`rate_limited`で拒否された場合は、**現在の`sid`のまま**、同じ`(sid, id)`で再送する。間隔はACK timeout（`PROTO-TBD-004`。`rate_limited`の後はcooldown）とし、回数には上限を設ける（`PROTO-TBD-012`）。上限を超えたら、Piはprocessを終え、supervisorが新しい`sid`で起動し直す（§10.2）。
- **processの中で、自動で新しい`sid`の`startup`を送らない。**`startup`で新しい`sid`を名乗ってよいのは、processを再起動したとき、または運用者が明示的にsession resetを指示したときだけとする。
- **「運用者の明示的なsession reset」とは、次のいずれかを指す。**(1) processを再起動する。(2) processを動かしたまま、`id`を初期値へ戻し、新しい`sid`を選び、`hello`で§5.1の遷移確定まで完了させる。**どちらも外部からの操作である。(2)を自動化してはならない。**受信側の扱いは(1)(2)で変わらない。`apps/deskcatd`は(2)を持たず、(1)だけを使う。
- 通常commandが`stale_session`で拒否されたのは衝突ではなく、ESP32がPiの`sid`を知らないという意味である。この場合もPiはprocessを終え、起動し直して新しい`sid`の`hello`から始める（§10.2）。同じ`sid`で`hello`を送り直さない。

`stale_session`を契機とする選び直し（Piのprocessの起動し直し）の回数の上限は`PROTO-TBD-011`に含める。

## 4. ESP32からPiへのmessage

`boot`とeventはACKを待たず、再送しない（eventのACKの要否は§9の受け入れ前の`TBD`のままである）。書き込みに失敗したeventは失われ、firmwareのlogにだけ残る。送らずに捨てたeventの数もfirmwareのlogに数え、`status`のcounterへは出さない。構成ごとの動作は`firmware/esp32/README.md`の「build構成と通電」の表が持つ。

### 4.1 `boot`

ESP32は、Protocol taskの準備完了後に、起動ごとに1回だけ送信する。**ACKを求めず、再送しない。**

```json
{"v":1,"sid":41207,"id":1,"ts_ms":100,"type":"boot","payload":{"firmware":"0.1.0","board":"esp32","reset_reason":"power_on"}}
```

必須payload:

| Field | Type | 意味 |
|---|---|---|
| `firmware` | string | Firmware version／build identity |
| `board` | string | Firmware board-configuration ID |
| `reset_reason` | string | Machine-readableなreset reason |

将来のoptional fieldにはprotocol capabilityとhardware revisionを含められる。Secretまたは生のenvironment dataを公開しない。

- PiはESP32の`sid`を、最初に届いた`boot`のenvelopeか、Piの`hello`へのACKのenvelopeの、どちらか先に届いた方で覚える。**Piは`boot`へACKを返さず**、`boot`で`sid`を覚えただけでは`get_status`を送らない（ESP32がまだ`hello`を処理していなければ`stale_session`になる。送るのは§10.1の手順4）。
- 覚えた`sid`と同じ`sid`の`boot`では、何もしない。
- 覚えた後に別の`sid`を見たら、`boot`でもACK・`status`・eventでも、ESP32が再起動したとみなしてprocessを終える（§10.1）。

**`boot`は確立の条件にならない。**Pi sessionは、ESP32がPiの`hello`を受理したときだけ確立する（§5.1）。**再起動していないのに新しい`sid`の`boot`を送ってはならない。**

### 4.2 `head_touched`

```json
{"v":1,"sid":41207,"id":22,"ts_ms":8400,"type":"head_touched","payload":{"duration_ms":720,"strength":0.68}}
```

正確なtouch hardwareが確定するまで、`strength`の意味と範囲は`TBD`とする。比較可能なstrengthが存在しない場合、値を捏造せずfieldを省略する。

製品buildは、撫でと判定した時点で、離れるのを待たずに送る。送るのは1回の接触につき1回だが、接触の途中でSPIの転送が失敗すると、その後を別の接触として数えるので、1回の操作で2回送りうる。`duration_ms`は、触れたと判定してから撫でと判定するまでの時間（ms）であり、離れるまでの時間ではない。送るのは**`hello`でPi sessionが確立した後だけ**（§5.1）で、その前の撫では捨てる。判定の値は`firmware/esp32/src/touch.rs`が持つ。

### 4.3 `tapped`

```json
{"v":1,"sid":41207,"id":23,"ts_ms":9300,"type":"tapped","payload":{"magnitude_g":1.84}}
```

正確なevent classifierと報告するmagnitudeの意味は、選定したaccelerometerと実験根拠を必要とする。今の実装は**空のpayload（`{}`）**を送る。

送るのは**`hello`でPi sessionが確立した後だけ**（§5.1）で、次のtapは送らず捨てる。値は暫定の一般値で、`deskcat_core::sensor::tap`と`firmware/esp32/src/touch.rs`が持つ。

- 前の`tapped`から最小間隔未満のtap。最小間隔は、§8.2の送出の上限（`PROTO-TBD-012`）が決まれば置き換える。
- **製品buildだけ:** タッチ（§4.2）が触れている間と、離れてから一定の間のtap。SPIの失敗が続いてタッチの検出が止まった後は、すべてのtap。
- **製品buildだけ:** 見つけたtapは一定の間保留してから送る。保留の間にタッチの接触が始まるか、tap検出が止まるか、Pi sessionが入れ替わったら、そのtap。保留の間の2件目は、最小間隔未満として捨てる。

### 4.3a `shaken`

```json
{"v":1,"sid":41207,"id":28,"ts_ms":9500,"type":"shaken","payload":{}}
```

揺すられたことを、**空のpayload（`{}`）**で知らせる（[#685](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/685)）。`ACCEL-01`（ADXL345）のActivityが、窓の中で一定の回数（2以上）立ったときに送る。送るのは**`hello`でPi sessionが確立した後だけ**（§5.1）で、前の`shaken`から最小間隔未満の揺れは捨てる（最小間隔は§4.3と同じく`PROTO-TBD-012`で置き換える）。§4.3のタッチ・保留の条件は持たない。暫定の値と、確かめていないこと（servoの振動での誤検出を含む）は`deskcat_core::sensor::tap::shake`の`SHAKE`が持つ。`SHAKE`が`None`なら検出せず、送らない。

### 4.4 `lifted`

```json
{"v":1,"sid":41207,"id":24,"ts_ms":11000,"type":"lifted","payload":{"duration_ms":1200}}
```

最初の受け入れsliceではoptionalとする。Accelerometer classifierを検証した後にのみ有効化する。

### 4.5 `environment`

```json
{"v":1,"sid":41207,"id":25,"ts_ms":15000,"type":"environment","payload":{"temperature_c":27.4,"humidity_pct":55.1,"pressure_hpa":1008.3}}
```

選定したsensorが対応する測定量だけを含める。各実装はfreshnessとdevice errorを追跡しなければならない。

製品buildは`ENV-01`（BME280）を測り、次の条件で送る（値は一般値で、安全要件の5項目に効かない。BME280の設定は`firmware/esp32/src/env_report.rs`が持つ）。

- **周期:** 測定の開始から次の開始まで60 s。
- **送る条件:** `hello`でPi sessionが確立した後だけ（§5.1）。確立前に測れた値は、最新の1件だけ持ち、確立後の最初の周回で送る。**送った値は持たず、送り直さない。**
- **欠測:** I2Cの失敗、不正な生値、補償の失敗、変換が終わらなかった周期、送れる量が1つも無い周期は送らない（次の周期にやり直す）。種別ごとにcounterとlogへ残す。**欠測の周期は、持っている未送出の値も捨てる。**
- **範囲:** 温度 -40〜+85 ℃、湿度 0〜100 %、気圧 300〜1100 hPa（端の値は範囲内）の外にある量は省き、数える。範囲内の量だけを送る。

### 4.6 `status`

`get_status`へのresponseとして送信し、必要に応じてrate limit付きの定期health messageとして送信する。どの`get_status`への応答かは送信の順序で決める（§5.6）。

初期payload group:

```json
{
  "v":1,
  "sid":41207,
  "id":26,
  "ts_ms":15100,
  "type":"status",
  "payload":{
    "firmware":"0.1.0",
    "reset_reason":"power_on",
    "display":{"state":"ready","expression":"neutral"},
    "servo":{"state":"disabled"},
    "sensors":{"touch":"unknown","acceleration":"unknown","environment":"unknown"},
    "protocol":{"parse_errors":0,"invalid_payloads":0,"unsupported_versions":0,"oversize_lines":0,"unknown_types":0,"rate_limited":0,"busy":0,"out_of_range":0,"stale_sessions":0,"hardware_unavailable":0,"duplicate_expired":0,"session_switches":0,"suppressed_responses":0}
  }
}
```

`servo`は、servo limiterのclampとrejectionの累計を持つ`limiter` objectを省略可で持つ。

```json
"servo":{"state":"disabled","limiter":{"pos":0,"step":0,"vel":0,"brake":0,"acc":0,"conceded":0,"rej_payload":0,"rej_range":0}}
```

**`limiter`の省略と全て0は別の意味である。**省略は「limiterが無い」ことを表し、全て0は「limiterがあり、作用が1度も無い」ことを表す。limiterを持たないbuildが全て0を出すと「clampが起きていない」と読めてしまうため、持たないbuildは`limiter`を出さない。**現在のfirmwareは常に省略する。**

各fieldは`u32`で、飽和加算する。意味の正本は`deskcat_core::safety`の`LimiterCounters`であり、上の並びの順に`clamped_position`、`clamped_step`、`clamped_velocity`、`clamped_braking`、`clamped_acceleration`、`acceleration_bound_conceded`、`rejected_invalid_payload`、`rejected_out_of_range`へ対応する。

state名は16 byte以下とする。全fieldを上限まで詰めた`status`の行を§2の上限に収めるためである（`crates/deskcat-core/tests/protocol_limits.rs`が検査する）。`PROTO-TBD-006`で確定するまでDraftである。

`protocol`のcounterは、拒否と抑制の規則が要求する事象をすべて観測可能にする。

| Counter | 対応する規則 |
|---|---|
| `parse_errors` | §8のUTF-8／JSON／envelope不正。`sid`／`id`を復元できず相関ACKを構成できなかったmessageもここへ計上する |
| `invalid_payloads` | §8の手順7（type固有schema）または手順9（現在stateとの整合）で`invalid_payload`として拒否した件数 |
| `unsupported_versions` | §8の手順7で`unsupported_version`として拒否した件数 |
| `oversize_lines` | §8のoverflow |
| `unknown_types` | §3の未知type。方向を問わず計上する |
| `rate_limited` | §8.1の受理上限超過と、[Servo Safety Limits](../hardware/servo-safety-limits.md)の秒あたり受理command数超過の**合算** |
| `busy` | `busy`で拒否した件数 |
| `out_of_range` | `out_of_range`で拒否した件数 |
| `stale_sessions` | §5.1の`stale_session`拒否 |
| `hardware_unavailable` | `hardware_unavailable`で拒否した件数。**`busy`と合算しない**（§7） |
| `duplicate_expired` | `duplicate_expired`で拒否した件数。§9の`play_motion`の判定でだけ発火する |
| `session_switches` | §5.1の実際に発生したsession遷移 |
| `suppressed_responses` | **ESP32が受信機会に即時送出しなかった応答の総数。**§8.2で集約・抑制した拒否応答と、送出上限を超えた`hello`の保持ACKを含む |

**§7の全error codeが、この表のいずれかのcounterへ対応する。**`rate_limited`と`suppressed_responses`の内訳を分けるかは`PROTO-TBD-006`で決める。拘束／過負荷は`rate_limited`ではなくfault eventで報告する。

最終schemaは、意味が安定し、encode後のsizeに上限を設けられるfieldだけに絞る。

### 4.7 完了・fault event

提案中のtype:

- `motion_completed`
- `motion_stopped`
- `sensor_fault`
- `protocol_fault`

長時間commandには直ちに`ack`を返し、完了時には元のcommandの`(sid, id)`を`reply_sid`と`reply_to`で参照する個別eventを使用する。

## 5. PiからESP32へのcommand

### 5.1 `hello`

Piがprocessを起動した直後に、他のcommandより先に一度送信する。

```json
{"v":1,"sid":90312,"id":1,"ts_ms":40,"type":"hello","payload":{"host":"deskcatd","version":"0.1.0","reason":"startup"}}
```

必須payload:

| Field | Type | 意味 |
|---|---|---|
| `host` | string | Host process identity |
| `version` | string | Host version／build identity |
| `reason` | string | `startup`、`port_reopen`、`resync`のいずれか。ESP32が受理するのは`startup`だけである |

Piは`startup`だけを送る。serial portが切れたら、Piはprocessを終了し、起動し直して新しい`sid`の`startup`を送る。

ESP32は、次の`hello`を`invalid_payload`で拒否し、**session stateを変更しない**。受理budgetも消費しない。

- `port_reopen`または`resync`の`hello`
- 現在のPi sessionと同じ`sid`で、未処理の`id`の`startup`

ただし、処理済みの`hello`と同じ`(sid, id)`なら保持したACKを返し、直前の1件の`sid`なら`stale_session`で拒否する。どちらも`reason`によらず、上の判定より先に行う（§8の手順8）。

ESP32は`startup`の`hello`を受信したとき、`sid`が現在のPi sessionとも直前の1件とも異なる場合にだけ、次を実行する。

1. 送信元の`sid`を現在のPi sessionとして記録する。それまでの`sid`を直前の1件として、次の遷移まで覚える（§3.1）。
2. `play_motion`の受けた最大の`id`を戻す（§9）。この`hello`の`(id, ACK)`を保持し、前のsessionの`hello`の保持を捨てる。
3. 現在のPi sessionが在り（別のsessionを置き換えた）、**かつ出力の口がESP32の起動後に一度でもmotionを受け入れていた（出力の口の`admit`が`Ok`を返した）**ときは、servoの出力を止める（Piとdebugの経路を問わない。`admit`が拒んだmotionは数えない）。止めた後は、ESP32を起動し直すまで新しいmotionを受けない（再開の条件は`HW-TBD-018`）。**起動後の最初の確立では止めない。**一度もmotionを受け入れていなければ止めない。判定は`deskcat_core::safety::stop_on_new_session`が持つ。
4. ACKを返す。

**Pi sessionは`hello`だけで確立する。**ESP32は、`hello`でPi sessionが確立した後にだけ、次を行う。確立の前は、Pi commandを`stale_session`で拒否する。

- `play_motion`と`show_text`を受理する（ほかのcommandも現在のPi sessionからだけ受理する）。
- event（`head_touched`、`tapped`、`shaken`、`environment`）を送る。
- 通信断の見張りを始める（§5.7）。

`hello`はACKを必要とする。ACKが`ok`なら、Piは`get_status`を1回送って実stateを取得する（§10.1の手順4）。

#### 遷移は完全な検証を通してから確定する

session遷移は、最大の`id`の戻しとservoの停止という**取り消せない副作用**を伴う。検証の途中で副作用を起こしてはならない。次の順で処理し、副作用は最後のstepでだけ発生させる。

1. Envelopeを検証する（`v`、`sid`、`id`、`ts_ms`、`type`、`payload`のtypeと必須性）。
2. `v`が対応するmajor versionか確認する。対応外なら`unsupported_version`を返す。
3. **`type`に対応するschemaで**payloadを検証する。
4. Session権限を判定する。処理済みの`hello`の再送なら保持したACKを返して終了する。
5. 未処理messageの`reason`と`sid`の整合を検証する。不整合なら`invalid_payload`で拒否する。
6. 受理上限を判定する（§8.1）。
7. ここまで**すべて通った場合にだけ**遷移を確定し、最大の`id`の戻しと、上の手順3の条件のときのservoの停止を行う。

手順1〜6で拒否するときは、**session stateを一切変更しない**。

**ESP32は`hello`による遷移に上限とcooldownを設けない。**このため、2回の遷移をまたいで遅れて届いた旧`sid`の`startup`を受理すると（§3.1）、その旧sessionの`play_motion`の遅れた再送を、新しいsessionのcommandとしてもう一度処理しうる。

#### `hello`の拒否

**`sid`と`id`を復元できる`hello`を拒否するとき、ESP32は相関ACK（§8）を返す。**拒否した`hello`の結果は保持しない（§9）。

| 拒否code | 送信側の動作 |
|---|---|
| `invalid_payload`、`unsupported_version` | **終端。**再送で直らない。`hello`の送出を止め、`protocol_fault`で報告する。同じ`sid`のままcommandを送らない |
| `rate_limited` | **終端ではない。**cooldown経過後に**同じ`(sid, id)`で**再送する。`sid`を選び直さない。回数の上限はACKが無いときの再送と共有し（§3.1）、超えたらPiはprocessを終える |
| `stale_session` | **終端ではない。**直前の1件の`sid`との衝突である。Piはprocessを終え、起動し直して新しい`sid`を選ぶ（§3.1） |

**拒否ACKが抑制または喪失した場合**は、ACKが無い場合と同じく§3.1に従う。`sid`または`id`を復元できない`hello`には、受信側は`parse_errors`を増やして応答しない。送信側は`hello`のidentityを送出前に検証し、応答が無ければ§3.1に従う。

**sessionを確立しないままmotion commandを送らない。**

#### Session切り替えは`hello`だけが起こす

**ESP32の判定の優先順位**（§8の手順8。手順7を通過した既知typeに適用する）:

1. 送信元`sid`が直前の1件のPi `sid`（§3.1）なら、`type`にかかわらず`stale_session`で拒否する。**保持したACKを返さない。**
2. 送信元`sid`が現在のsessionなら、処理を続ける。処理済みの`hello`の再送には保持したACKを返す。`play_motion`は受けた最大の`id`と照らす（§9）。
3. 送信元`sid`が未知で`hello`なら、遷移の候補とする。
4. 送信元`sid`が未知でそれ以外なら、session切り替えを行わず、`stale_session`で拒否する。

流量制限のbudgetはsessionではなくlinkに対して持つ。`sid`を変えても受理上限をresetできない。

**PiがESP32から受けるmessageの判定**は次のとおりとする。

- ESP32の`sid`を覚える前は、`boot`とPiの`hello`へのACKでだけ覚える。それ以外（`status`、event、ほかのACK）は受けず、数えて捨てる。
- 覚えた後は、同じ`sid`のmessageだけを受ける。別の`sid`を見たら、processを終える（§10.1）。
- Piは、ESP32から受けたmessageに応答を返さない（§8の表）。

### 5.2 `set_expression`

```json
{"v":1,"sid":90312,"id":901,"ts_ms":52000,"type":"set_expression","payload":{"name":"happy","transition_ms":300}}
```

初期のexpression名: `neutral`、`happy`、`surprised`、`dizzy`、`sleeping`、`hot`、`cold`、`worried`

Firmwareは未知の名前をrejectする。Transition durationにはdisplay実装で定義する上限を設ける。

### 5.3 `play_motion`

```json
{"v":1,"sid":90312,"id":902,"ts_ms":52200,"type":"play_motion","payload":{"name":"sway","speed":0.45,"repeat":1}}
```

Piはraw pulse widthではなく、名前付きの高水準motionを送信する。**wireは角度を運ばない。**角度と指令の向きは[Servo Safety Limits](../hardware/servo-safety-limits.md#角度規約)の`角度規約`が持つ。

Firmwareは次を実行する。

- Motion名を検証する
- 有限の数値入力であることを検証する
- 正規化されたspeedに上限を設ける
- Repeat countに上限を設ける
- Hard angle、velocity、acceleration limitを適用する
- 単位時間あたりの受理数と連続動作時間の上限を適用する
- 要求をrejectするか、clampしたことを報告する

初期に受け入れるmotion名は、サーボ機構のcalibrationが完了するまで`TBD`とする。受理する名前はfirmwareが持つmotion catalogが決め、protocolの型に書かない。未知の`name`と、catalogが空の間の`name`は、`invalid_payload`で拒否する。`hardware_unavailable`は、サーボ出力の有効化条件が決まってから扱う。

**型があることは、motionを実行してよいことを意味しない。catalogが空でなくなる（motionを受理し始める）前に、`speed`と`repeat`の上限（`PROTO-TBD-008`）が決まっていることを、有効化の条件とする。**これはサーボ出力の有効化条件（[Servo Safety Limits](../hardware/servo-safety-limits.md)）を置き換えず、それとは別に要る条件である。

上限を超えた場合は、制限の種類に応じたcodeを返し、新しいtrajectoryを開始しない。

**(a) commandを受理しない場合** — 実行中の動作は継続する。

| 超過した制限 | 返すcode |
|---|---|
| 単位時間あたりの受理数 | `rate_limited` |
| 実行中trajectoryによるresourceの一時的な占有 | `busy` |
| 値そのものが許容範囲外 | `out_of_range` |

占有の判定は、受けた最大より大きい`id`の`play_motion`にだけ行う。**`busy`は、そのrequestの最終拒否結果である。**同じ`(sid, id)`の再送は`duplicate_expired`で拒む（§9）。

**(b) 実行時の安全制限を超過した場合** — 実行中のtrajectoryを中止する。

連続動作時間とduty cycleの超過、および拘束・過負荷の検知は、**実行中の動作そのものが危険源**であり、[Servo Safety Limits](../hardware/servo-safety-limits.md#拘束stallと過負荷)はtrajectory中止またはPWM disableを要求する。`busy`へ対応づけてはならず、専用のfault eventで報告する。event名とpayload schemaは`PROTO-TBD-014`で確定する。schemaは、拘束／過負荷、最大連続動作時間の超過、duty cycle上限の超過を**区別できなければならない**。

Protocolはこの制限が存在することだけを規定し、値は保持しない。安全要件は[Servo Safety Limits](../hardware/servo-safety-limits.md)、実測値は[TBD台帳](../hardware/tbd-register.md)を正本とする。

### 5.4 `show_text`

```json
{"v":1,"sid":90312,"id":903,"ts_ms":52300,"type":"show_text","payload":{"text":"なでてくれて、ありがと。","duration_ms":5000}}
```

Firmwareは次に上限を設ける。

- UTF-8 byte length
- Display duration
- Control character（§7）
- Line countまたはlayout処理量

`text`のUTF-8 byte長の上限は884 byte（暫定）とする。escapeが起きない文字で§2の行に収まる最大である。`"`や`\`、および`\uXXXX`で書いた文字はJSONで広がるため、これらを含む`text`は上限内でも`line_too_long`になりうる。

firmwareは20字・30000 msも上限とする。この3つの上限は[EXP-046](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-046-mem-probe-23のbuildへshow_textの最悪入力を送りackと描画時間とheapとstackを取りキー無しのcloud-speechの起動を観察した)で計測した後も暫定値である（`PROTO-TBD-007`）。

Textとface描画の優先順位はUI state machineで定義する。

### 5.5 `show_choices`

```json
{"v":1,"sid":90312,"id":904,"ts_ms":53000,"type":"show_choices","payload":{"prompt":"少し休憩する？","choices":[{"id":"yes","label":"する"},{"id":"later","label":"あとで"}],"timeout_ms":15000}}
```

Choice count、ID、label、prompt length、timeoutに上限を設ける（`PROTO-TBD-007`）。正確なinteraction eventは、touch hardwareとlayoutの選定まで保留する。

### 5.6 `get_status`

```json
{"v":1,"sid":90312,"id":906,"ts_ms":53500,"type":"get_status","payload":{}}
```

ESP32はcommandへacknowledgeし、`status` snapshotを送信する。`status`は応答先を示すfieldを持たないため、応答の対応は次の2つの規則で決める。

1. **送信側（ESP32）:** `get_status`への応答の`status`は、その`get_status`への`status: ok`のACKの**直後**に送る。間に、ほかの`status`（定期のhealth message）を挟まない。
2. **受信側（Pi）:** 現在のESP32 sessionから`get_status`への`status: ok`のACKを受けた後に、同じsessionから最初に届いた`status`を、その`get_status`への応答とみなす。ACKを受けていない間に届いた`status`は、応答とみなさない。

応答の行が失われると、次に届いた定期の`status`を応答とみなしうる。取り違えても、Piが受け取るのはESP32の実際の状態のsnapshotであり、安全の制限はESP32が強制するため、動作の安全には影響しない。

**Piは、応答の`status`を待つtimeoutを持たない。待ちは、次に届いた`status`か、ESP32 sessionの遷移で解ける。**応答を得られないまま実stateが要る場合は、Piは**新しい`id`**で`get_status`を送る。

### 5.7 `ping`

```json
{"v":1,"sid":90312,"id":907,"ts_ms":54000,"type":"ping","payload":{}}
```

ESP32はACKを返し、ACK payloadにuptimeを含めてよい。

**Heartbeatの方式（`PROTO-TBD-010`の案。確定ではない）:**

- **生きている印は、現在のPi sessionの、decodeできたframeすべてとする。**`ping`に限らない。decodeできなかった行、別の`sid`のframeは印にならない。
- **Piは、ほかに送るものが無い間、`ping`を送る。**最後にframe（種類を問わない）を書き出してから間隔が空いたら1つ送る。`startup`の`hello`が済むまでは送らない。
- **`ping`のACKは、生きている印の判定に使わない。**拒否や無応答でも、Piは再送の予算を使い切った後に終了せず、次の間隔で新しい`id`の`ping`を送る。`stale_session`は通常commandと同じく、Piがprocessを終える（§3.1）。
- **`ping`の間隔は1000 msとする**（`apps/deskcatd`の`PING_INTERVAL_MS`）。根拠は[EXP-066](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-066-受信の間隔の-log-を足した製品-buildlink-gap-20no-touch-487でpi-が送る-frame-の到着の間隔をlcd-の描画センサーの読み出しpi-の負荷と同時に測った)で測った、Pi→ESP32のframeの到着の間隔である。この条件で、定常の最大は3380 ms（Piの負荷あり）だった。ESP32のloss timeoutはその約2倍とし、値は[HW-TBD-017](../hardware/tbd-register.md)が持つ。1000 ms以外の間隔の分布は測っていない。servo出力の有効化の前に、`HW-TBD-020`の連続動作時間の上限と比較する（[HW-TBD-017](../hardware/tbd-register.md)）。
- **ESP32は、`hello`でPi sessionが確立してから見張りを始める**（§5.1）。起動直後の、Piの`hello`を待つ間は判定に入れない。`hello`による遷移の後は、新しいPi sessionのframeを記録する。
- ESP32の`HEARTBEAT_PERIOD_MS`（ESP32自身のlogとhealthの周期）は、Piからの受信とは別のものである。

## 6. Acknowledgement

```json
{"v":1,"sid":41207,"id":905,"ts_ms":53100,"type":"ack","payload":{"reply_sid":90312,"reply_to":903,"status":"ok"}}
```

必須payload:

| Field | Type | 意味 |
|---|---|---|
| `reply_sid` | unsigned integer | Acknowledgeする要求messageの送信session ID |
| `reply_to` | unsigned integer | Acknowledgeする要求message ID |
| `status` | string | `ok`または`rejected` |

ACKは、要求messageの`(sid, id)`を`(reply_sid, reply_to)`へそのまま写す。ACKを受信した側は、次をすべて確認する。

- Envelopeの`sid`が、現在承認している応答送信側のsessionである。
- `reply_sid`が、自分の現在の送信sessionである。
- `reply_to`が、そのsessionで未完了の要求message IDである。

いずれかが一致しないACKを、現在の要求message（command、`hello`）の結果として受理してはならない。`reply_to`だけでは、Pi再起動後に遅れて届いた旧commandのACKを見分けられない。ただしPiの`hello`へのACKは、PiがESP32の`sid`をまだ覚えていなければ、そのenvelopeの`sid`をESP32の`sid`として覚えてから確かめる（§4.1）。session切り替え後は旧sessionの未ACK commandをtimeout扱いにする。

`rejected`の場合はmachine-readableな`code`を含める。診断用に短く上限を設けた`detail`を含めてよい。

ACKは、commandが検証され、処理対象として受け入れられたことを意味する。長時間の物理動作が完了したことは意味しない。

## 7. Error code

初期code:

| Code | 意味 |
|---|---|
| `unsupported_version` | Protocol major versionに未対応 |
| `unknown_type` | Message typeが未知 |
| `invalid_envelope` | 必須fieldまたはtop-level typeが不正 |
| `invalid_payload` | Type固有payloadが不正 |
| `out_of_range` | 上限のある値が許容範囲外 |
| `line_too_long` | 受信lineが設定した最大長を超過。**相手へ返さない**（§8の手順6）。送信側は、上限を超える行を送る前に自分で拒む |
| `busy` | 初期化済みのresourceが一時的に塞がっている。待てば受け付けられる |
| `hardware_unavailable` | 対象hardwareの初期化が完了していない状態で受けたdisplay／motion command。待っても受け付けられない |
| `duplicate_expired` | duplicateを安全に再実行できない。`play_motion`の`id`が、このsessionの`play_motion`で受けた最大の`id`以下である（§9） |
| `rate_limited` | 単位時間あたりの受理上限、または[Servo Safety Limits](../hardware/servo-safety-limits.md)の秒あたり受理motion command数を超過した |
| `stale_session` | **現在のsessionとして承認されていない**`sid`のmessageを受信した（直前の1件の`sid`、および`hello`を経ていない未知の`sid`を含む）。時系列の新旧を意味しない |

Parser counterでは、invalid UTF-8、invalid JSON、invalid envelope、unknown type、oversize line、rate limit超過、session不一致を区別する。

### 単一lineの検証で決まるcodeの対応付け

**この表が定めるのは「どのcodeに分類するか」だけである。**相手へ返すかどうかは、方向（§8の表）、上の`line_too_long`の規定、§8.2の送出上限に従う。共有fixture（§12）が次の対応を固定している。変更する場合はfixtureも同時に変える。

| 事象 | Code |
|---|---|
| top-level typeが不正、envelope必須fieldの欠落、envelope数値が宣言幅・符号・整数性を満たさない、`payload`がobjectでない | `invalid_envelope` |
| `v`が未対応 | `unsupported_version` |
| `type`が未知 | `unknown_type` |
| type固有payloadの必須field欠落・型違い・列挙外の値（例: `reason`が`startup`／`port_reopen`／`resync`以外） | `invalid_payload` |
| 上限のある値が範囲外（string byte長の超過など） | `out_of_range` |
| 改行を含むlineが最大長を超過 | `line_too_long` |

判定は§8の手順どおりこの表の上から順に行い、**先に落ちたものが返るcodeを決める。**

**`show_text`の`text`は制御文字を1文字も含めない。含む場合は`out_of_range`とする。**制御文字はUnicodeの一般カテゴリ`Cc`（U+0000〜U+001F、U+007F〜U+009F）であり、改行とtabも含む。

## 8. 受信動作

手順1〜7（framingとschemaの検証）は、**受信側がどちらであっても適用する**。手順8以降は、ESP32がPiから受けるmessageに適用する。PiがESP32から受けるmessageの判定は、[§5.1のsession判定規則](#session切り替えはhelloだけが起こす)の末尾に書く。

拒否したときの**応答方法は方向で異なる**。

| 方向 | 拒否時の動作 |
|---|---|
| Pi→ESP32 | `sid`と`id`を復元できるACK-required request（`hello`、command、未知typeを含む）は、`status: rejected`、対応する`code`、`reply_sid`、`reply_to`を持つ相関ACKを返し、`status`のcounterへ計上する。identityを復元できないenvelopeはcounterだけを増やして応答しない。明示的に一方向と定義されたeventも応答しない |
| ESP32→Pi（event、`boot`） | 応答を返さず、Pi自身のlogとcounterへ記録する |
| 方向が逆のsession確立message | ESP32が受けた`boot`、Piが受けた`hello`は、手順8の判定より前に`unknown_type`で拒否し、`unknown_types`を増加させる。`boot`には上のPi→ESP32規則で相関ACKを返し、`hello`には応答しない。**どちらもsession遷移を行わない** |

`status`の`protocol` counterはESP32の観測値である。Piは、受けずに捨てたmessageの件数をlocal metricとlogへ保持する。

Receiverは次の手順で動作する。

1. 固定上限を持つbufferへbyteを蓄積する。
2. 任意の回数のreadに分割された一つのmessageを処理する。
3. 1回のreadに含まれる複数messageを処理する。
4. 改行受信時に、直前にある任意のcarriage returnを除去する。
5. そのlineの不正なUTF-8またはJSONをrejectする。
6. Overflow時は次の改行まで破棄し、`oversize_lines`の計数だけを行う。行の中身は保持せず、`sid`と`id`も取り出さない。応答しない。
7. Envelopeと、`type`に対応するpayload schemaを検証する。不正なら**受理budgetを消費せず**に拒否し、上の表に従って応答する。
8. **session権限を判定する**（§5.1の優先順位）。処理済みの`hello`の再送には保持したACKを返し、受けた最大以下の`id`の`play_motion`は`duplicate_expired`で拒む（§9）。どちらもここで終了し、受理budgetもcooldownも消費しない。ACKの送出は§8.2の送出上限に従う。拒否しなかったほかのmessageは手順9へ進める。
9. **未処理の`hello`の状態依存条件を検証してから、受理上限を適用する。**
   - `hello`の`reason`と`sid`の整合を検証する。異なる未知の`sid`の`startup`だけを許す。不整合は`invalid_payload`で拒否し、どのbudgetも消費しない。
   - 単位時間あたりの受理上限（§8.1）は、上記の検証を通った未処理messageすべてへ適用する。`hello`はこの判定に予約枠を使う。
   - 上限超過は`rate_limited`で拒否し、**session stateと実行中motionを変更しない。結果は保持せず、同じ`(sid, id)`の再送でこの手順を再評価する。**
10. 上限内であれば、`sid`と`type`に応じて処理する。`hello`で`sid`が現在のsessionと異なる場合だけ遷移を確定する（§5.1）。`play_motion`で占有があれば、`busy`で拒否する（§5.3）。
11. 該当counterを増加させる。
12. Resetせず後続lineのparseを続ける。
13. Protocol出力によってsensor、motion safety、watchdogの進行をblockしない。

**手順7から10の順序を入れ替えてはならない。**拒否されるはずのmessageが、拒否前に副作用（最大の`id`の戻し、servoの停止）を残すためである。

### 8.1 流量制限

Receiverは次を満たす。

- 受理するmessage数に、単位時間あたりの上限を設ける。
- 上限超過時にbufferを無制限に伸ばさず、拒否して計数する。
- 物理動作を起こすcommandには、§5.3の連続動作制限を併用する。
- 上限超過が継続する場合も、parse stateをresetせず、`status`への応答能力を維持する。
- `hello`のために、受理budgetの一部を予約するか、優先度を与える。予約分は通常commandが消費できない。通常commandがbudgetを使い切ると、再接続に必要な`hello`まで拒否されるためである。

予約割合と受理上限は`PROTO-TBD-012`で追跡し、protocolの負荷試験で決める。link全体のbudgetは、servoの秒あたり受理motion command数（値は[TBD台帳](../hardware/tbd-register.md)、要件は[Servo Safety Limits](../hardware/servo-safety-limits.md)が正本）を下回ってはならない。

### 8.2 送出応答の流量制限

1行の入力が1行の応答を強制すると、拒否応答や保持したACKがlinkを占有し、`status`やeventの送出を枯渇させうる。送信側にも次の上限を設ける。

- 単位時間あたりに送出する応答の総数に上限を設ける。初回応答を優先するが、同じidentityへの応答を無制限に上限外へ置かない。
- **受理済みcommandへの最初のACK、完了event、fault event、ESP32の`boot`の1回の送出、および`hello`への最初の`status: ok`のACKは抑制しない。**送出順序でこれらを最優先とし、必要な容量を予約する。
- 処理済みの`hello`の再送へ返す保持したACKと、拒否応答は、送出総数の上限に従う。超過分は抑制して`suppressed_responses`を増やす。
- 要求identityを参照しない同一codeの連続した**非ACK拒否**は、受信側とcodeが同じ場合に限り、個別に返さず1件へ集約してよい。
- **ACK-required requestへの`status: rejected`は、`hello`／command／未知typeのいずれも集約しない。**
- 応答の抑制は、**受理budgetとcooldownのいずれも消費しない**。session stateを変えない性質と、非idempotentな動作を再実行しない性質を変えない。
- `status`と安全に関わるeventのために、送出帯域の一部を確保する。
- 応答の抑制によって、sensor処理、motion safety、watchdogの進行をblockしない。

上限値、集約window、確保する帯域の割合は`PROTO-TBD-012`で扱う。

serial linkには認証がない。物理accessを得た相手はPiと同等のcommandを送れる。**安全境界はprotocolではなくESP32側のhard limitで担保する。**

## 9. Retryとduplicate処理

Draft 2のpolicy:

- ACKが必要なcommandはtimeout後に同じ`(sid, id)`で1回retryする（`hello`と`play_motion`を除く。下記）。
- retry後もACKが無ければ実行結果を**不明**として扱う。同じ非idempotent commandを新しい`id`で自動再実行せず、linkを安全側へ倒して診断を報告する。sessionが有効なら`get_status`で実stateを再取得してよいが、**その応答を根拠に自動再送しない**。
- 不明と判定したcommandを別の明示的な要求として再発行するときは、新しい`(sid, id)`の新規commandとして扱う。retryではないため1回制限を引き継がない。
- `hello`はこの1回制限の対象外とし、§3.1に従って再送する。暫定値は`apps/deskcatd`の`src/serial/config.rs`（`RetryPolicy::provisional`）と`src/daemon.rs`（`HELLO_RETRY_LIMIT`）が持つ。
- 通常commandが明示的な`rate_limited`を受けた場合、そのrequestは最終的に拒否されたものとして扱う。同じ`(sid, id)`をretryせず、cooldown後に改めて要求する場合は新しい`id`を割り当てる。
- **ESP32は`play_motion`の結果を保持せず、現在のsessionの`play_motion`で受けた最大の`id`を1つ持つ。**`id`がそれ以下なら、動かさずに`duplicate_expired`で拒む（同じ`(sid, id)`の再送、`busy`の後の再送を含む）。拒否した`play_motion`でも最大の`id`を進める（`stale_session`で拒否したものを除く）。改めて要求するときは新しい`id`を割り当てる。
- **Piは`play_motion`を追跡も再送もしない。**
- 停止時（§3の`id`の上限）に未ACKで残るcommandの扱いは`PROTO-TBD-013`に従う。
- **ESP32が処理済みの結果を保持するのは`hello`だけである。**現在のsessionを確立した`hello`の`(id, ACK)`を1件持ち、同じ`(sid, id)`の再送に同じACKを返す。session遷移を再実行しない。
- `set_expression`・`show_text`・`ping`・`get_status`の結果は保持しない。同じ`(sid, id)`の再送は、もう一度処理する。状態設定commandはidempotentにする。
- **Duplicate判定は必ず`(sid, id)`の組で行う。`id`だけで判定してはならない。**`id`だけで判定すると、送信側の再起動後に**新しいcommandを実行せず`ok`を返す**。host側からは成功と区別できない。
- `hello`の保持と`play_motion`の受けた最大の`id`を捨てるのは、**異なる`sid`の`hello`によるsession遷移を確定したときだけ**とする（§5.1）。
- Relativeまたは名前付きの物理motionにはduplicate suppressionが必要である。

受け入れ前の`TBD`:

- ACK timeout（`PROTO-TBD-004`）
- `status.payload.protocol`のcounterの幅と飽和時の扱い（`PROTO-TBD-006`）
- ACKを必要とするmessage
- `sid`の衝突許容確率（`PROTO-TBD-011`）

## 10. Reconnect

### 10.1 ESP32が再起動した場合

1. ESP32が**再起動**し、新しい`sid`で`boot`を1回送る（§4.1）。
2. Piが、覚えていたESP32の`sid`と違う`sid`を見る（`boot`、ACK、`status`、eventのどれでもよい）。Piはprocessを終え、supervisorが新しい`sid`で起動し直す。再起動したESP32はPiの`sid`を失っているためである（[#491の決定](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/491#issuecomment-5965360345)）。
3. 起動し直したPiは、§10.2の手順に従う。
4. Piの`hello`が`ok`でACKされたときに、Piが`get_status`を1回送信する。
5. ESP32がACKと`status`を送信する。
6. Piが実際のdisplay／motion stateとdesired stateを比較する。
7. Piが安全な状態設定commandを送信する。
8. どちらも古いrelative motionを自動再実行しない。

serial linkが切れても、ESP32 processが再起動していなければESP32はこの手順に入らない。`sid`を変えず、`boot`も送らない（§3）。Piはlinkが切れたらprocessを終了し、起動し直して§10.2の手順に従う。

Piがprocessを終えるときの終了codeと、起動し直す条件は`apps/deskcatd/src/daemon.rs`の`ExitReason`と`deploy/systemd/deskcatd.service`が持つ。

### 10.2 Piが再起動した場合

1. Piがserial portを開き、新しい`sid`で`hello`を送信する。
2. ESP32が遷移を確定する（§5.1の手順1〜2）。
3. §5.1の手順3の条件のとき、ESP32がservoの出力を止める。ESP32の再起動の後は、ESP32が前のPi sessionを覚えていないので、最初の`hello`では止めない。
4. ESP32がACKを返し、Pi commandの受理とeventの送出、通信断の見張りを始める（§5.1、§5.7）。
5. PiがACKのenvelopeからESP32の`sid`を覚える。`boot`で既に覚えていれば、その`sid`と照らし、違えばprocessを終える（§4.1）。
6. Piが§10.1の手順4〜8へ進む。

`hello`が失われた場合、Piは§3.1に従って再送する。ESP32は`hello`を受けるまでPiの通常commandを`stale_session`で拒否し、Piは通常commandの`stale_session`でもprocessを終える。

### 10.3 通信断

物理linkの断とPiの停止を、ESP32はprotocol上区別できない。いずれの場合も、承認済みのサーボfail-safe動作へ移行する。検知方式（heartbeat sourceとloss timeout）は`PROTO-TBD-010`および[HW-TBD-017](../hardware/tbd-register.md)で、断を検知した後に取る動作（fail-safe sequence）は[HW-TBD-018](../hardware/tbd-register.md)で確定する。**検知だけでは足りない。**

サーボ出力の有効化条件の正本は[Servo Safety Limits](../hardware/servo-safety-limits.md#サーボ出力を有効化してよい条件)であり、ここに挙げた条件はその一部である。

## 11. Versioning

- `v`はwire protocolのmajor versionである。
- Backward-compatibleなoptional fieldの追加では`v`を変更しない。
- 必須fieldの削除、改名、意味またはtypeの変更には新しいmajor versionが必要である。
- 両側は未対応のmajor versionを明示的にrejectする。
- Firmwareとhostのrelease noteに対応protocol versionを記載する。

最初の実装は`v: 1`を使用するが、fixtureと両側のparserがconformance testに合格するまでschemaは`Draft`とする。

## 12. 必須fixtureとtest

環境が許す範囲で、hostとfirmwareの両実装が同じfixtureを使用しなければならない。共有fixtureは`crates/deskcat-core/tests/fixtures/`に置き、形式と追加の規則は[そのREADME](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/crates/deskcat-core/tests/fixtures/README.md)が持つ。

| 群 | 対象 | 置き場 |
|---|---|---|
| Schema | envelope、type固有payload、上限の境界、未知version／type | 共有fixture |
| Framing／parse | 分割受信、CRLF、invalid UTF-8／JSON、line長境界 | 共有fixture |
| Session判定 | 遷移の成否、`stale_session`、再送、衝突、process終了、最大の`id`、方向が逆のmessage | 各側のtest。Pi側は`apps/deskcatd/src/serial/`のunit testと`apps/deskcatd/tests/`、ESP32側は`crates/deskcat-core/tests/`の`protocol_pi_session.rs`・`safety_dedup.rs`・`safety_dispatch.rs`・`safety_new_session.rs`。両側で同じ形のstateを駆動する入口が無いため、共有fixtureにしない。**`firmware/esp32/src/boot_session.rs`の`BootSession`にはtestが無い** |
| Budgetと応答 | 受理上限、`hello`の再送回数の上限とcooldown、予約枠、送出上限、ACKの優先 | **値（`PROTO-TBD-011`／`012`）が決まるまで作らない** |

type固有payloadの値について、共有fixtureが固定するのは§8の手順7で受理・拒否する範囲である。手順7が持たない上限（§5.2の`transition_ms`、§5.4の`duration_ms`と、行数またはlayout処理量）は手順10の処理で適用する。

共有fixtureに合格したのはhost workspaceのRust実装だけであり、**実機上でのfixture実行はまだ行っていない。**`v: 1`が確定版を意味するのは、共有fixtureの2群に両側のparserが合格し、Session判定を両側のtestが確かめ、Budgetと応答の群を値の確定後に作って合格した時点である（[§11](#11-versioning)）。

## 13. 未決定事項

「対」の`HW-TBD-*`は[TBD台帳](../hardware/tbd-register.md)が持つ。**「gate」の行は、サーボ出力の[有効化条件](../hardware/servo-safety-limits.md#サーボ出力を有効化してよい条件)に含まれる。**

| ID | 未決の事項 | 必要な根拠 |
|---|---|---|
| PROTO-TBD-001 | 最終baud | Pi／ESP32のthroughput・安定性test。対: HW-TBD-014（値はProtocol側、実機transport testの実施責任はhardware台帳） |
| PROTO-TBD-002 | 最終最大line byte数 | Worst-caseの上限付きpayloadとmemory test。対: HW-TBD-014（分担は001と同じ） |
| PROTO-TBD-004 | ACK timeout | 測定latencyとrecovery test |
| PROTO-TBD-006 | 最終status field（`protocol`のcounterの幅と飽和時の扱いを含む） | 診断要件とencode size test |
| PROTO-TBD-007 | Textとchoiceの制限。`text`の上限値（20字、884 byte、30000 ms）の妥当性は判定していない。`choice`は未着手 | `text`：行数・改行・layout処理量の上限（LCD layout）、製品build（撫で付き）での絶対のメモリの余裕の測定、link確立と最悪入力によるheapとstackの下がりの切り分け、上限値の判定。`choice`：LCD layoutとmemory測定 |
| PROTO-TBD-008 | Motion名と範囲（`play_motion`の`speed`と`repeat`の上限を含む） | Servo calibrationと動作設計。**`speed`と`repeat`の上限は、catalogが空でなくなる（motionを受理し始める）前に決める**（§5.3。[Servo Safety Limits](../hardware/servo-safety-limits.md)の有効化条件の一覧には、まだ載せていない） |
| PROTO-TBD-009 | Touch strengthの意味 | `XPT2046`のdatasheetでの意味づけと実験 |
| PROTO-TBD-010 | Heartbeat方式とlink-loss判定（案は§5.7） | 測定latencyとfail-safe試験。対: HW-TBD-017。**gate** |
| PROTO-TBD-011 | `sid`の衝突許容確率（生成方法は確定済み。§3.1）、`stale_session`受信による`sid`選び直し（Piのprocessの起動し直し）の回数の上限 | 再起動試験とRust実装の検討。対: HW-TBD-020。**gate**（残る項目がある限り、この行はgateを開けない） |
| PROTO-TBD-012 | 単位時間あたりの受理上限、応答の送出上限と集約window、`hello`の再送回数の上限（ACKが無いときと`rate_limited`のときで共有する）と`rate_limited`の後のcooldown、`hello`の受理予約枠割合、ACK・完了event・fault event・`status`用に確保する帯域 | protocolの負荷試験（throughput、応答遅延、buffer占有、枯渇の有無）。温度／電流試験では決まらない。対: HW-TBD-020のservoの秒あたり受理command数（値はhardware台帳が正本）。**gate** |
| PROTO-TBD-013 | Stale commandの拒否条件（command age、session遷移後の未ACK commandの扱い） | Reconnect試験とfail-safe試験。対: HW-TBD-018の通信断時fail-safe／reconnect条件、HW-TBD-020のCommand timeout（実測値はhardware側、拒否条件はProtocol側を正とする）。**gate** |
| PROTO-TBD-014 | 実行時安全制限の超過を報告するfault eventの名前とpayload schema（§5.3の(b)の区別を含む） | [Servo Safety Limits](../hardware/servo-safety-limits.md#拘束stallと過負荷)の検知手段確定後。対: HW-TBD-020。**gate** |
| PROTO-TBD-015 | Draft schema revisionの表明方法（envelope fieldかout-of-band照合か） | Draft間の相互接続が必要になった時点。fixture一致で足りるなら追加しない |
| PROTO-TBD-016 | ESP32側のsession判定（`BootSession`）のtestと、実機上でのfirmware側のfixtureの合格確認、budgetと応答の群のfixture（§12） | `BootSession`はfirmware crateがhostで動かない。実機実行は[#6](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/6)、budgetと応答の群は`PROTO-TBD-011`／`012`の確定を待つ |
| PROTO-TBD-018 | **`protocol_fault`のwire表現**（message type名とpayload schema）。`deskcat_core::protocol`の`Message`にvariantが無く、今は符号化できない。`PROTO-TBD-014`とは別物である | 終端報告を実装する時点で確定する。§3の`id`枯渇の終端報告で、payloadに`id`と枯渇の区別を持たせるかを併せて決める。§11のversion規則に従う |

## Revision履歴

解決した`TBD`だけを置く。それ以前の版の経緯は[固定した版のRevision履歴](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/6a5a584a06cf1377c2ac539a4fa2e6f0895c3f06/docs/protocol/esp32-pi-protocol.md#revision履歴)にある。

| ID | 解決日 | 根拠 | 解決したfield |
|---|---|---|---|
| PROTO-TBD-003 | 2026-08-10、2026-08-17 | [PR #89](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/89)、[#141](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/141) | envelopeのinteger width（08-10）、`id`が上限に達したときの動作（08-17） |
| PROTO-TBD-005 | 2026-12-16 | [PR #1074](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/1074) | duplicate履歴の保持（履歴を持たない） |
| PROTO-TBD-017 | 2026-12-13 | [PR #1048](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/1048) | `boot`の再送のparameter（再送しない） |
| PROTO-TBD-002の一部 | 2026-12-16 | [PR #1074](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/1074) | identity復元のためのprefixのbyte数（取り出さない） |
| PROTO-TBD-011の一部 | 2026-09-25、2026-10-03 | [#446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)、[#491の決定](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/491#issuecomment-5965350355) | `sid`の生成方法（ESP32側、Pi側） |
| PROTO-TBD-011の一部 | 2026-12-13 | [PR #1048](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/1048) | retired sessionの保持件数と期間（ESP32は直前の1件だけを覚え、Piは旧`sid`を持たない） |
| PROTO-TBD-012の一部 | 2026-12-13 | [PR #1048](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/1048) | `boot`と`hello`への拒否ACK専用budget、方向別応答保留table、保持ACK replayの予約容量、session遷移の上限（いずれも持たない） |

### Draft schemaの互換性

- **Draft schemaは互換性の対象ではない。**Draft同士、およびDraftと将来のv1確定版の間で、同じ`v: 1`でもwire互換を仮定してはならない。
- 確定前にDraft schemaで相互接続する場合、両側が同じDraft revisionのfixtureでbuildされていることを、**conformance fixtureの一致で**確認する。`boot`と`hello`のversionはfirmware版とhost版であり、schema互換の根拠に転用しない。
- 確定後にwire formatを変更する場合は`v`を上げる。
