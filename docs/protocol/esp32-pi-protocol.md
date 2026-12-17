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
| 物理／論理link | UART（ESP32のGPIO13／GPIO14 ⇔ PiのGPIO15／GPIO14、3.3 V）。2026-09-28まではUSB serial | Project decision（2026-09-28、[#446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)。pinと接続の条件の正は[GPIO Assignment](../hardware/gpio-assignment.md)の`Pi–ESP32間のtransport`節） |
| Encoding | UTF-8 | Project decision |
| Framing | 1行に一つのJSON object | Project decision |
| 送信時line ending | `\n` | Draft |
| 受信可能なline ending | `\n`。直前の`\r`は除去する | Draft |
| UART framing | 8N1、flow controlなし | Candidate |
| Baud | 115200 bps | Candidate。両端で検証する |
| Encode済み最大line | 改行を含む1024 bytes | Candidate。検証が必要 |

Protocol channelから送信するすべてのbyteは、有効にframe化されたmessageの一部でなければならない。自由形式のfirmware logでJSON lineを分断してはならない。

**Pi linkはUART0を使わない**（[#487](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/487)）。firmwareのPi linkを持つbuild（`bench-servo-test-17`を有効にするbuild以外のすべて。`bench-servo-90-17`も`bench-servo-test-17`を有効にするbuildである。製品buildである既定buildを含む。[#487](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/487)）は、UART0以外のUART（UART1）をGPIO13／GPIO14へ割り当ててPi linkに使い、UART0（board上のUSB-UARTブリッジ）は書き込みとdebug logに使う（例外として、Pi linkを持たない`bench-servo-test-17`を有効にするbuild（`bench-servo-90-17`を含む）は、servoを動かす前に人間が入力する確認の語をstdin〈UART0〉から読む。[#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)、`firmware/esp32/src/main.rs`の`wait_for_bench_confirmation`。このほか`touch-sample-14`の試験buildも、操作の区切りの`MARK`をstdin（UART0）から別threadで読む（[#14](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/14)、`firmware/esp32/src/touch.rs`。Pi linkのUARTではない）。`debug-motion-19`の試験build（Pi linkを持つ。製品buildには入らない）も、`MOTION <name> <target>`の行をstdin（UART0）から別threadで読む（[#19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)、`firmware/esp32/src/debug_motion.rs`。Pi linkのUARTではない））。**firmware applicationがPi linkのUARTへ書くのは、`boot`の送出（`BootSession::send_boot`）と、Pi→ESP32方向のrequestへの応答（`firmware/esp32/src/pi_link.rs`。ACKと、`get_status`への`status`）に加えて、製品buildと`tap-21`試験buildが送るevent `tapped`（§4.3）と、揺れの設定に値が入ったときの`shaken`（§4.3a）と、製品buildが送るevent `head_touched`（§4.2）（いずれも`pi_link::send_event`）だけであり、debug log（`log`／`esp_log`）はESP-IDFのconsoleへ出る。**consoleがUART0であることは、`firmware/esp32`の`cargo build`が生成する`sdkconfig`（`target/xtensa-esp32-espidf/debug/build/esp-idf-sys-*/out/sdkconfig`）の`CONFIG_ESP_CONSOLE_UART_NUM=0`で確かめた（#487、ESP-IDF v5.5.3。debug profileで確かめた。release profileはbuildしていない。#487のPR Aの時点で、既定・`pi-protocol-mode`・`bringup-display-13`の3構成をbuildした後も、`target/xtensa-esp32-espidf/debug/build/`の`esp-idf-sys-*`は1つだけであり、3構成は同じ`sdkconfig`を使う。#487のPR B1の2構成（既定・`bringup-display-13`）のbuildの後も1つだけである。`sdkconfig.defaults`はconsoleのUART番号を指定しておらず、ESP-IDFの既定値である）。GPIO13（`PI-UART-TX`）の起動時の状態は[GPIO Assignment](../hardware/gpio-assignment.md)の`PI-UART-TX`行が持つ。確かめたのはreset中とreset直後の`IO_MUX`の値（出力が無効）だけであり、**resetからUART1のdriverの初期化までの区間（ROM／2nd-stage bootloaderが動く区間）の状態は、一次資料でも実機でも確かめていない**（下の例外）。

**#487より前は、UART0がPi–ESP32 protocol channelとdebug logを兼ねていたため、「firmwareがdebug logを止めるより前に生じる起動時出力」と「panic handlerの出力」の2つをこの規則の既知の例外としていた**（[#446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)。Revision履歴の`Draft 2 uart0 exception`）。Pi linkがUART0から外れたため、debug logを止める前の起動時出力が混ざる仕組みは無くなった。**それでも、次を既知の例外として残す**（ESP32→Pi方向）。

- **UART1のdriverの初期化時のglitchと、ROM／2nd-stage bootloader・panic handlerの出力（未確認）。**初期化時のglitchは、Pi側で不正なbyteとして受けうる。上の区間にROM／bootloaderがGPIO13へ出力を向けるか、panic handlerの出力がUART1（GPIO13）へ出るかは、確かめていない（firmware applicationの制御外である）。旧例外と同じく、確かめないまま例外に含める。

受信側は、改行を含む化けたbyte列の後、改行境界で再同期できる（`apps/deskcatd/tests/serial_simulator.rs`のtest群が手書きfixtureで確認している。どのfixtureも、初期化時のglitchそのものを模したものではない）。**実機では未検証であり、改行を含まない不正byte列が後続frameの先頭へ連結するcase（初期化時のglitchが最初の`boot`行の先頭へ付くcaseを含む）も未検証である。**連結した行は壊れた行として捨てられ、`boot`は§4.1の再送で送り直される見込みである（見込みであり、sourceでも実機でも確かめていない）。

**Pi linkでfirmware application自身が送る行のline endingについて、過去の既知の不一致を記録していた（[#446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)のPR Aまで）。**PR B（`firmware/esp32/src/boot_session.rs`）は、この不一致をsource上は解消した（下記）。Pi linkでapplication levelが送る行は、`boot`と、Pi→ESP32方向のrequestへの応答（ACKと`status`）と、製品buildおよび`tap-21`試験buildが送る`tapped`と`shaken`（揺れの設定に値が入ったときだけ）と、製品buildが送る`head_touched`である。いずれも`encode_line`でencodeし、`firmware/esp32/src/pi_link.rs`の`write_line`（`UartDriver::write`）で書く（`console.rs`の`write_line`はPR Bで削除した）。（ROM／bootloader起動出力とpanic出力はfirmware applicationの制御外であり、この解消の対象外である。出力先は上の段落参照。）

1. 旧経路（`firmware/esp32/src/console.rs`の`write_line`、PR Aまで）は`std::io::stdout()`経由で書いており、本節の規定（`\n`）と実際にwireへ出るbyte（`\r\n`）が違っていた。原因はESP-IDFのconsole出力の既定`CONFIG_LIBC_STDOUT_LINE_ENDING_CRLF`（vendored ESP-IDF`components/newlib/Kconfig`で確認済み）である。
2. PR Bは当時の`pi-protocol-mode`のPi link（当時はUART0、#487からはUART1）を`UartDriver`（interrupt駆動）へ一本化し、送信も`UartDriver::write`（`uart_write_bytes`を直接呼ぶ。esp-idf-hal 0.46.2の`uart.rs`で確認）へ変えた。**`uart_write_bytes`はbyte列をそのまま書き、`CONFIG_LIBC_STDOUT_LINE_ENDING_CRLF`が効くlibc／newlibのstdio層を経由しない。**`encode_line`（`crates/deskcat-core/src/protocol/decode.rs`）が既に`\n`だけを付与している（`pub fn encode_line`参照）ため、これらのcodeを読んで導いた結論としては、wireへ出るbyteは本節の規定どおり`\n`終端になるはずである。**この結論はsourceを読んで導いたものであり、実機でwireのbyteを測ったものではない**（実機確認はまだ無い。状態はIssue #446の追跡を見る）。
3. **したがって、この不一致は、Pi linkでapplication levelが送る行については、source上は解消している。**旧経路（stdio）はPR Bでもう使っていない。実機での確認はまだ無い。

受信側は直前の`\r`を除去する（本節の受信可能なline ending。`deskcat_core::protocol`の
`framing.rs`が単体testを持ち、`apps/deskcatd/tests/serial_simulator.rs`の
`a_crlf_terminated_line_decodes_the_same_as_lf_terminated`が`Session::pump_read`を
通した統合levelでも確認している）。**ただし受信bufferの容量判定
（`limits::MAX_LINE_BODY_BYTES`）は`\r`を除去する前のbody長に対して行われるため、
`\n`終端なら収まる行が`\r\n`終端では`Cause::Oversize`になりうる**
（`crates/deskcat-core/src/protocol/limits.rs`の`MAX_LINE_BODY_BYTES`のdoc
「CRLFの行は`\n`だけの行よりbody予算を1 byte多く使う」参照）。`boot`のpayload
（firmware版・board名・reset reasonの短い文字列のみ）はこの上限に対して大きな余裕が
あるため実際には起きないが、**一般に「`\r\n`は常に壊れずに復元される」とは言えない。**

上の不一致は、Pi linkでapplication levelが送る行に限り、source上は解消している（本節の直前の3項目を参照。実機での確認はまだ無い）。

**もう3つ、Pi linkを持つbuildの既知の逸脱を記録する**（#446のPR Bから。#487のPR B2で範囲を改めた）。受信の振り分けは`firmware/esp32/src/pi_link.rs`のmodule docが持つ。

- (i) decodeで拒否した行（未対応のtype、payloadやenvelopeの不正）には、§8の相関ACKを返さない。`deskcat_core::protocol`の受信は、oversize以外の拒否した行の`(sid, id)`を復元しないためである。oversizeの行で`(sid, id)`と`hello`／`ping`／`get_status`のtypeを復元できた場合は、`line_too_long`の拒否ACKを返す。`show_choices`は`deskcat_core::protocol`のmessageに無く、この(i)に当たる。`play_motion`はfirmwareが処理するが、**どのservoのcodeにも渡さない**（`pi_link.rs`。#19のPR-3b）。現在のPi sessionでない、またはESP32の`boot`がACKされていない間（§4.1の停止状態を含む）は`stale_session`（履歴へは記録しない）、現在のsessionでは、motion catalogが空のまま変更しない（受理する名前は未確定）ため`invalid_payload`の拒否ACKを返し、結果を`deskcat_core::safety::MotionDedup`へ記録して、同じ`(sid, id)`の再送には記録した結果を返し、保持件数と保持期間（暫定値。下記）で履歴から失われた`id`の再送には`duplicate_expired`を返す（履歴は新しいPi sessionの確立で捨てる）。`hardware_unavailable`は返さない。**`busy`は返らない**（firmwareは`LimitedServo`／`Limiter`を作らず、占有を判定しない。接続は[#487](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/487)のPR D）。保持件数と保持期間は根拠のない暫定値であり（`PROTO-TBD-005`。値で、再送へ返すcodeが`invalid_payload`か`duplicate_expired`かが変わる。servoの動きは変えない）、保持した結果の再送の送出上限（§8.2）は実装していない（`PROTO-TBD-012`）。`show_text`はfirmwareが処理する（`pi_link.rs`）。現在のPi sessionでない、またはESP32の`boot`がACKされていない間は`stale_session`、LCDが使えないときは`hardware_unavailable`、bring-up中は`busy`、描画側の仮layout・glyph・durationの範囲外は`out_of_range`で拒否する。受理時は`FaceDrawer`へ渡して`ok`のACKを返す。同じ`(sid, id)`の結果は保持せず、再送時も処理する。`set_expression`はfirmwareが処理する（[Issue #21](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21)）。製品buildと`face-21`試験buildは、session（`stale_session`）→値の範囲（`transition_ms`の上限。`out_of_range`。§12のとおり手順10で適用する）の順に判定して`ok`のACKを返し、LCDへ表情を描く。表情を持たない試験build（`bringup-display-13`単独など）は`hardware_unavailable`、`bringup-display-13`と組み合わせたbuildのbring-upの間は`busy`で拒否する。製品buildと`face-21`試験buildは、Pi commandを受けなくても、描ける状態になった時点で`neutral`を1回描く。`transition_ms`は上限の検査だけに使い、切り替えを補間しない。
- (ii) §7のParser counterによる区別を`log`でだけ行う（UART0のdebug logで見える）。`ProtocolCounters`は増やさず、`get_status`へ返す`status`のcounterは0のままである。
- (iii) `ping`／`get_status`、`set_expression`、`show_text`、`port_reopen`／`resync`の`hello`、拒否した`hello`の処理済みの結果を保持せず、同じ`(sid, id)`の再送をもう一度処理する（§8の手順8・9）。§8.1／§8.2の流量制限、`hello`の拒否ACKの保留table（§5.1）、§5.1の遷移の上限とcooldown（`PROTO-TBD-012`）も実装していない。このため`hello`による`boot`の再開（§4.1）は、firmwareの中では遷移の回数で抑えられない。

## 3. Envelope

```json
{"v":1,"sid":41207,"id":1234,"ts_ms":456789,"type":"head_touched","payload":{"duration_ms":720}}
```

| Field | Type | 必須 | 意味 |
|---|---|---:|---|
| `v` | unsigned integer | Yes | Protocol major version |
| `sid` | unsigned integer | Yes | 送信側のsession ID。起動ごとに新しい値を選ぶ |
| `id` | unsigned integer | Yes | 同一session内で単調増加するmessage ID |
| `ts_ms` | unsigned integer | Yes | 送信側のuptime（milliseconds） |
| `type` | string | Yes | snake_caseのmessage type |
| `payload` | object | Yes | Type固有のfield |

規則:

- Top-level valueのtypeが異なる場合は不正とする。
- 空のpayloadは`null`ではなく`{}`とする。
- `ts_ms`はwall-clock timeではなく、device間で直接比較できない。
- 送信側が再起動したとき、`sid`を新しい値へ変更し、`id`を初期値へ戻す。
- **processが再起動したときは、必ず新しい`sid`を選ぶ。**再起動しても同じ`sid`を名乗ると、受信側は遷移を検知できず、旧sessionのduplicate履歴が新しい`id`空間へそのまま適用される。衝突確率の許容値は`PROTO-TBD-011`とする。**衝突を完全には排除できないため、衝突を検知したあとの再生成を§3.1で規定する。**
- **`sid`が変わるのは、processの再起動、衝突検知による選び直し（§3.1）、運用者の明示的なsession reset（§3.1）の3つだけである。****3つ目は`id`の枯渇や停止状態からの復帰に使う外部からの操作であり、processを動かしたまま新しい`sid`を選ぶ**（§3.1が(1)(2)として定める）。§3.1が禁じているのは**枯渇を理由にした自動の切り替え**であって、この外部操作の経路ではない。選び直しにprocessの再起動は要らない。serial linkの切断と再接続だけでは`sid`を変えない。link断は相手processの終了を意味せず、duplicate履歴を捨てる理由にならない。
- **`id`はwrapさせない。**上限に達した送信側は新しい`(sid, id)`を要する送出を止めて`protocol_fault`で報告し、`sid`を選び直さない。上限到達は`sid`変更の契機ではない（下記の`PROTO-TBD-003`の確定内容）。
- Message同一性は`id`単独ではなく`(sid, id)`の組で判定する。
- `boot` messageによって、新しいESP32 sessionを開始する。
- `hello` messageによって、新しいPi sessionを開始する。
- `boot`／`hello`とも、現在のsessionと同じ`sid`であればsession遷移として扱わない（§5.1）。
- Typeに別の規定がない限り、同じmajor version内では未知の追加payload fieldを無視してよい。
- 未知のmessage typeは`unknown_types`を増加させ、方向ごとに次のとおり扱う。
  - **Pi→ESP32**: `sid`と`id`を復元できる場合は、`status: rejected`、`code: unknown_type`、
    `reply_sid`、`reply_to`を持つ相関ACKを返す。復元できない場合は応答せず計数だけを行う。
    identityを復元できるのに黙って捨てると、Piは実行されたと誤認する。
  - **ESP32→Pi**: 応答せず無視する。Piは新しいevent typeの追加を前方互換に受け入れる。
  - どちらの方向でも、`type`に対応するschemaが解決できない時点で拒否するため、**受理budgetを消費しない**（§8の手順7と同じ扱い）。
  - `unknown_type`の送出は§8.2の送出上限の対象とする。
  - この判定は§8の手順7で行い、**session権限判定（手順8）より先**である。retiredな`sid`や未知の`sid`であっても、typeが未知であれば`stale_session`ではなく`unknown_type`を返す。`unknown_types`だけを増やし、`stale_sessions`は増やさない。§5.1の優先順位は、手順7を通過した既知typeに適用する。

Integer widthは、共有test fixture（§12.1）とあわせて次のとおり確定した。宣言した幅に収まらない値、負数、非整数は、envelopeとして復元できないため`invalid_envelope`で拒否する。

| Field | 型 | 根拠 |
|---|---|---|
| `v` | `u16` | major versionは増加が遅く、幅を広げる意味がない |
| `sid` | `u32` | session ID |
| `id` | `u32` | 同一session内のmessage ID |
| `ts_ms` | `u64` | uptime ms。`u32`は約49.7日でwrapし、長時間動作で`ts_ms`の単調性が崩れる |

§4.2〜§4.5、§5.2、§5.4のtype固有payloadのfieldは次のとおりとする（[Issue #527](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/527)）。§5.3の`play_motion`の3 fieldは[Issue #19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)で足した。必須fieldの欠落と、表の型に収まらない値は、payloadのschemaを満たさないため`invalid_payload`で拒否する。省略可のfieldの`null`は、省略と同じに扱う。

| type固有payloadのfield | 型 | 必須 |
|---|---|---|
| `set_expression.name` | string。§5.2の初期のexpression名のいずれか | 必須 |
| `set_expression.transition_ms`、`show_text.duration_ms`、`head_touched.duration_ms`、`lifted.duration_ms` | `u32`（ms） | 必須 |
| `show_text.text` | UTF-8 string。上限は§5.4、制御文字は§7 | 必須 |
| `play_motion.name` | UTF-8 string。byte長にこの型の上限を置かず、行の最大長（§2）が縛る。受理する名前はfirmwareが持つ（§5.3） | 必須 |
| `play_motion.speed` | 有限の32-bit浮動小数点数。上限を設けることは§5.3が定め、値は`PROTO-TBD-008`（§13）で未決 | 必須 |
| `play_motion.repeat` | `u32`。上限を設けることは§5.3が定め、値は`PROTO-TBD-008`（§13）で未決 | 必須 |
| `environment.temperature_c`、`environment.humidity_pct`、`environment.pressure_hpa` | 有限の32-bit浮動小数点数 | 省略可 |
| `head_touched.strength`、`tapped.magnitude_g`、`shaken`の強さ | 持たない。受けた場合は上の未知の追加fieldとして無視する | — |

**送信側が`id`の上限に達したときの動作を次のとおり確定する**（`PROTO-TBD-003`）。受信側の判定ではなく送信側の運用である。

- **`id`をwrapさせない。**wrapは`(sid, id)`の一意性そのものを壊す。§9は「Duplicate判定は必ず`(sid, id)`の組で行う」と定めており、同じ組が同一session内で二度現れると、受信側は二度目を新しいcommandとして判定できない。§9末尾が挙げる失敗（**新しいcommandを実行せず`ok`を返す**）を、送信側の側から作り込むことになる。
- **次に割り当てる新規`id`が`u32`の上限値そのものになった時点で、その上限値を終端報告のために予約する。**予約した`id`は`protocol_fault`ちょうど1件にだけ使う。それ以外の新しい`(sid, id)`を要する送出は、command、event、`status`、完了event、fault eventのいずれであっても、この時点からすべて止める。この停止状態は、§3.1の`sid`選び直しが上限に達した状態と同じものとして扱う。
- **予約と払い出しは不可分に行う。**`id`の採番点が複数ある実装では、境界で別の送出元が先に上限値を取り、終端報告を送れないまま停止しうる。**採番は単一の点で直列化し、上限値に達した採番要求は「予約済み」として拒否する。**「上限を超えたら止める」という書き方にしないのは、超えた時点では上限値が既に通常のmessageへ払い出されており、`protocol_fault`に使う`id`が残らないためである。
- **上限値そのものは正当な`id`のままとする。**予約は送信側の内部規則であって、受信側に「この値だけ特別」という判定を足さない。§12.1の作成済みfixtureが上限値のenvelopeを有効な行として固定している。
- **既に送出したmessageの再送は、同じ`(sid, id)`で行うため新しい`id`を消費しない**（§4.1、§9）。上限に達した後も、各節の有限budgetが残る範囲では再送してよい。**止まるのは新しい`(sid, id)`を要する送出だけである。**
- **`id`の枯渇を`sid`変更の契機にしない。**上の規則が定める2つの契機（processの再起動と、衝突検知による選び直し）を増やさない。新しいsessionが必要なら、§3.1のとおりprocessを再起動するか、運用者が明示的にsession resetを指示する。**再起動していないprocessが新しい`sid`を名乗る経路を作らないのは、受信側がduplicate履歴を破棄する経路を1つ余分に得るためである**（§3.1、§4.1）。**protocolはその再起動の自動化を禁じない。**再起動していれば`sid`の変更はその2つの契機に合致し、`hello`の`reason: startup`（§5.1）も事実と一致する。

到達時間は`2^32 ÷ 持続送出レート`である。**持続レートの確定値は`PROTO-TBD-001`のbaudと`PROTO-TBD-012`の送出上限を待つ**ため、ここでは条件付きの評価だけを示す。§2のbaud候補115200 bps・8N1（11,520 byte/s）でlinkを飽和させた場合、§6の`ack`例と同じ行長（改行込み115 byte）なら毎秒約100件で**約496日**、§2の最大line 1024 byteなら毎秒約11件で**約12年**である。baudを上げれば反比例で縮み、毎秒1000件なら**49.7日**と、§3が`ts_ms`に`u32`を採らなかった理由と同じ桁になる。**連続運転する機器では到達しうる。到達しない前提で実装しない。**なお**ここで定める動作は、この数値のいずれにも依存しない。**

### 3.1 Session IDが必要な理由

`id`は送信側の再起動でresetされる。一方で受信側は、duplicate抑止のために直近のcommand IDと処理結果を保持する（§9）。ESP32は`boot`によってPiへ再起動を通知できるが、**Piの再起動を検知する経路がなければ**、Piが振り直した`id`が、ESP32に残る旧sessionのduplicate履歴と衝突する。

その結果、次が起こりうる。

- 新規commandが旧sessionのduplicateと誤判定され、実行されずに`ok`が返る。
- 実行していない動作に対して、保持していた過去の結果が返る。

いずれも「Piは成功したと認識し、ESP32は何もしていない」状態を作る。物理動作を伴うcommandでこれを許容できない。`duplicate_expired`は履歴から失われた場合のcodeであり、この「履歴は生きているが別session」のcaseを扱わない。

`sid`と`hello`は、この不一致を構造的に防ぐために導入する。受信側は、**現在のsessionと異なる`sid`の`hello`／`boot`を受理し、session遷移を確定したときだけ**、その相手に関する**現行sessionの**ID追跡とduplicate履歴を破棄する。遷移前の現行`sid`はretired集合へ移し、**保持期間内のretired `sid`集合は残す**（§5.1）。retired sessionの個々の`(sid, id)`と結果は保持しない。同一`sid`の再送では破棄せず、保持した結果のreplay経路へ進む（§5.1）。`hello`／`boot`への保持ACKは、§8.2で定める有限の正規retry quota内では予約容量から送出する。

**`sid`の変化を検知しただけでは切り替えない。**`sid`は乱数を含みうるため、未知の値が新しいsessionなのか遅れて届いた古いmessageなのかを区別できない。切り替えの条件は§5.1で規定する。

`sid`の生成方法は確定済みである（ESP32は不揮発counter、Piはprocessの起動ごとにOSの乱数。§13の`PROTO-TBD-011`の行）。再起動直後に同じ値を選ぶ確率の許容値、retired sessionの保持件数と期間、および`hello`の同一identity最大retry回数は`PROTO-TBD-011`とする。

**保持件数の上限によって、保持期間の満了前にretired sessionを追い出してはならない。**
追い出すと、その`sid`は「未知」に戻る。遅れて届いた`hello`／`boot`が遷移候補として
受理され、現在のduplicate履歴を破棄して実行中motionを停止する。
`stale_session`で拒否されるはずの経路が、逆に副作用を起こす経路になる。

したがって保持件数は、**保持期間内に起こりうる最大のsession遷移回数から決める**。
遷移速度の上限も併せて定め、上限を超える遷移は`rate_limited`で拒否する（§5.1）。

所有は分ける。**保持件数と保持期間は`PROTO-TBD-011`**、**遷移速度の上限と
cooldownは`PROTO-TBD-012`**である。`PROTO-TBD-011`は`sid`の生成、衝突回復、
retired sessionの保持、および`hello`送信側の有限なsession回復上限を扱う。
送出budget、table上限、帯域などlink全体の負荷管理parameterは持たない。
session churnのfixtureを§12へ追加する。

保持件数の下限は単位を含めて導出する。`PROTO-TBD-012`の遷移上限を
任意の連続windowあたり`N_transition`回、window長を`T_window`、`PROTO-TBD-011`の保持期間を
同じ時間単位の`T_retention`としたとき、retired session保持件数は
**`N_transition × ceil(T_retention / T_window)`件以上**とする。保持期間がwindowの
端数を含む場合は切り上げる。各TBDの確定記録には数値だけでなく時間単位も残す。

#### `sid`が衝突した場合

新しく選んだ`sid`が、受信側のretired session集合に残っている値と一致することがある。
この`hello`／`boot`は§5.1の優先順位1によって`stale_session`で拒否され、遷移しない。

**同じ`sid`で再送しても永久に拒否される。**`boot`は同じ`(sid, id)`で再送し、
`hello`も同じ`sid`を保つため、どちらの再送経路も自力では抜けられない。

したがって次を規則とする。

- **`hello`／`boot`に対して`stale_session`を受けた送信側は、再送の前に新しい`sid`を選び直す。**
  `id`も初期値へ戻す。これは衝突以外では起こらない（現在のsessionなら遷移不要、
  未知なら遷移候補になる）ため、`stale_session`はretired衝突の識別子として使える。
- **`sid`を選び直すのは、明示的な`stale_session`を受信したときだけである。**
  ACKが無いだけでは選び直さない。送信側は、ACK喪失と`sid`衝突を区別できない。
  最初の`hello`が処理済みでACKだけが失われていた場合、新しい`sid`で送り直すと
  **2回目のsession遷移**が確定し、duplicate履歴の破棄と実行中motionの停止が
  もう一度起きる。link損失のたびに履歴が消える経路を、送信側の推測で作らない。
- `hello`が無応答の場合は、`reason`によらず**現在の`sid`のまま**、同じ`(sid, id)`で
  有限のrecovery budget内で再送する。使い切ったら`protocol_fault`で報告して停止する。
  ESP32側の保留tableへ受け付けたidentityには、保持ACKを§8.2の予約容量から返し、
  `stale_session`を含む拒否ACKにもTTL内で少なくとも1回の送出機会を与える（§5.1）。
  専用budgetが無ければ即時応答を延期する。table上限で
  新規identityを受け付けられない場合は応答せずlocal counterへ記録する。したがって
  無応答は応答経路の障害または有界な過負荷を表し、`sid`を変えても直らない。
- **`reason`が`port_reopen`／`resync`の`hello`では、`sid`を選び直さない。**
  §7はこの2つに現在の`sid`を要求しており、選び直すと`reason`と`sid`の組が矛盾して
  `invalid_payload`で拒否される。link再接続とresyncが、無応答をきっかけに
  永久に成立しなくなる。無応答が続く場合は、**同じ`(sid, id)`で有限のrecovery budget内で
  再送し、使い切ったら`protocol_fault`で報告して停止する。**
  **停止状態から自動で`startup`へ切り替えない。**budget満了を契機に`reason`を
  `startup`へ変えると、processが動き続けたまま新しい`sid`を名乗ることになり、
  link断だけでduplicate履歴の破棄と実行中motionの停止を起こせる。§3が
  `sid`の変更をprocess再起動と衝突回復に限っているのは、この経路を塞ぐためである。
  `startup`で再開してよいのは、**processを再起動したとき**、または
  **運用者が明示的にsession resetを指示したとき**だけとする。後者は
  protocol内の自動遷移ではなく、外部からの操作として扱う。
- 選び直しの回数には上限を設ける。上限に達したら`protocol_fault`で報告し、
  session確立messageの自動送出を停止する。運用者の明示的なsession resetまたはprocess再起動まで
  再開せず、motion commandを送らない。上限後も自動試行を続けると、上限が実質的に無くなる。
- **停止状態からの復帰に使う「運用者の明示的なsession reset」とは、次のいずれかを指す。**
  (1) processを再起動する。(2) processを動かしたまま、`id`を初期値へ戻し、
  新しい`sid`を選び、`hello`（Pi）／`boot`（ESP32）で§5.1の遷移確定まで完了させる。
  **送信側は受信側のretired集合を知らないため、衝突しない`sid`を事前には選べない。**
  衝突した場合は上の`stale_session`による選び直しに従い、その回数上限も同じく適用する。
  **どちらも外部からの操作であり、protocol内の自動遷移ではない。**
  **(2)で`reason: startup`を使ってよいのは、これが外部からの操作だからである。**
  processは起動していないが、運用者の指示というprotocolの外側の事象が`sid`の変更を正当化する。
  **同じ扱いをprotocol内の自動的な契機へ広げない。(2)を自動化してはならない。**
  budget満了やlink断を契機に自動で行うと、`sid`の変更が送信側の判断だけで
  起こせるようになり、上で塞いだ経路が戻る。
  **受信側の扱いは(1)(2)で変わらない。**`sid`の変化を見ただけでは遷移せず、
  `hello`／`boot`による遷移確定を要する（§5.1）。運用者のresetのために受信側へ
  新しい判定を足さない。
- **この規則は`hello`／`boot`自身が拒否された場合にだけ適用する。**通常commandが
  `stale_session`で拒否されたのは、そのsessionがまだ確立されていないという意味であり、
  衝突ではない。この場合は現在の`sid`のまま`hello`から再開する（§10.2）。
  区別せずに選び直すと、正常な`sid`を捨てて確立をやり直し続ける。
- **`id`が上限に達して停止した場合も、上の停止状態と同じ復帰経路による**（§3）。
  **`id`の枯渇を理由に`reason`を`startup`へ切り替えて新しい`sid`を名乗ってはならない。**
  processが動き続けたまま新しい`sid`を名乗る点で、上で塞いだ経路と同じである。
  加えて`startup`の意味は「Piのprocessを起動した」（§5.1）であり、起動していないのに送ると
  必須fieldが事実と異なる値を運ぶ。§11は必須fieldの意味の変更に新しいmajor versionを要求している。
- **retired sessionの保持期間は、遅延messageの最大生存時間と再送windowの合計を
  下回ってはならない。**短すぎると、retiredから外れた旧sessionのmessageが
  現在のsessionとして受理される。

ACK timeoutは`PROTO-TBD-004`、`stale_session`を契機とする選び直し回数の上限、無応答時のrecovery budget、同一identityの最大retry回数、およびretired session保持期間の下限は
`PROTO-TBD-011`に含める。`boot`の無応答時はこの`hello`規則ではなく§4.1に従う。

## 4. ESP32からPiへのmessage

### 4.1 `boot`

Protocol taskの準備完了後に一度送信する。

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

Piは`boot`を受信したとき、`sid`が現在のESP32 sessionと**異なる場合にだけ**session遷移として扱い、旧sessionのID追跡を破棄する。

`boot`も再送されうる（ESP32のretry、Pi側の取りこぼし後の再読み出し、新しいPi `sid`の`hello`を受けた後の再送。下の表）。現在のsessionと同じ`sid`の`boot`でID追跡を破棄すると、`hello`と同じ理由で、直後のretryが「未処理」と判定され二重実行を招く。§5.1の`hello`と同じ規則を適用する。

#### `boot`の受理確認と再送

**`boot`は`hello`と同じくACKを必要とする。**Piは、その`boot`の`(sid, id)`を`(reply_sid, reply_to)`へ写したACKを返す。

現在のsessionを前提とする任意のcommandを受理確認にしてはならない。commandはPi側のsessionを識別するだけで、ESP32の新しい`(sid, id)`を参照しない。Piが`boot`を取りこぼしたまま`get_status`を送ることはありうる。それを確認とみなすと、Piが承認していないsessionをESP32が「承認済み」として扱う。

確認を得るまで、ESP32は**同じ`(sid, id)`で**`boot`を再送する。再送間隔と上限回数は`PROTO-TBD-017`とする。ただし`stale_session`を受けた場合は例外で、`sid`がretired sessionと衝突している。同じ`(sid, id)`で再送せず、新しい`sid`を選び直して`id`を初期値へ戻す（§3.1）。

終了条件を次の一つの契約として定める。`PROTO-TBD-017`はこの契約のparameter（初期間隔、backoff係数、通常再送の回数、recovery間隔、recovery budget）だけを決める。

| 事象 | ESP32の動作 |
|---|---|
| ACKが返らない（通常再送の回数以内） | 初期間隔でbackoffしながら再送する |
| 通常再送の回数を超えた | **直ちには止めない。**recovery間隔まで延ばし、有限のrecovery budget内で再送を続ける |
| ACKが無いままrecovery budgetを使い切った | `boot`の送出を止め、サーボ出力を有効にせず`protocol_fault`で報告する。Piの`hello`を受理したら、下の「`hello`による再開」に従って再開する。**`sid`は選び直さない。** |
| `status: ok`のACKを受信 | 再送を終了する。ただし下の行の場合は再開する |
| `status: ok`のACKを受けた後に、**現在と異なる（新しい）Pi `sid`の`hello`**を受理した（§5.1の手順1〜4を終えた） | 下の「`hello`による再開」に従って再開する。`reason`が`port_reopen`／`resync`の`hello`（Piの`sid`が同じ）では再開しない |
| `status: rejected`かつ`code`が`stale_session`のACKを受信 | **終端ではない。**`sid`がretired sessionと衝突している。新しい`sid`を選び直し`id`を初期値へ戻して再送する（§3.1） |
| `status: rejected`かつ`code`が`rate_limited`のACKを受信 | **終端ではない。**一時的な流量制限であり、再送で解消しうる。cooldown経過後に**同じ`(sid, id)`で**再送する。`PROTO-TBD-017`の有限budget内に収め、使い切ったら`protocol_fault`で報告して停止する。停止の後は、Piの`hello`を受理したら下の「`hello`による再開」に従って再開する |
| `status: rejected`（`stale_session`／`rate_limited`以外）のACKを受信 | **終端応答として再送を終了する。**`code`を`protocol_fault`で報告する。`hello`では再開しない。再開はprocessの再起動、または運用者の明示的なsession reset（§3.1）による |
| `sid`／`id`を復元できず、Piが相関ACKを構成できない | 有限budgetまで再送し、使い切ったら送出を止める。サーボ出力を有効にせず`protocol_fault`で報告する（下記） |

**`hello`による再開。**この規則の正本はここであり、§5.1の手順5はここを参照する。ESP32は、`hello`を受理してそのACKを返した後に、次の場合に限り、自分の現在の`boot`を**同じ`(sid, id)`のまま**、新しい有限budgetで再送する。

| `boot`の状態 | 再開する`hello` |
|---|---|
| `status: ok`のACKを受けた後 | 現在と異なる（新しい）Pi `sid`の`hello`（§5.1の手順1〜4。Pi sessionの遷移） |
| recovery budget、または`rate_limited`のbudgetを使い切って止めた後 | 受理した`hello`（Pi sessionの遷移、または現在のPi `sid`の`port_reopen`／`resync`の受理。§5.1「現在sessionで未処理のsession確立message」） |

- 再開は**1つのPi sessionにつき1回まで**とする。再開したかどうかをPi sessionごとに記録し、記録は`hello`によるPi session遷移が確定したときにだけ解除する。
- **`sid`は選び直さない**（下の「この再開で`sid`を選び直してはならない」）。
- 再開しないのは、終端として拒否された`boot`（`stale_session`／`rate_limited`以外の`rejected`）と、`sid`の選び直しの上限（§3.1）で止めた場合である。

**`status: ok`のACK済みの`boot`を、新しいPi `sid`の`hello`で再送する理由。**Piが再起動すると、新しいPi processはESP32の`sid`を知らない。PiがESP32の`sid`を承認する経路は`boot`だけであり（§5.1「Session切り替えは`hello`／`boot`だけが起こす」、§8の手順8）、Piは、envelopeの`sid`が現在承認している応答送信側のsessionでないACKを、`hello`の結果として受理しない（§6）。そのためESP32が`boot`を再送しない限り、Piは新しいsessionでESP32の`sid`を承認できず、§10.2の手順が成り立たない。再開の回数は、Pi session遷移（`hello`による）1回につき1回に限る。Pi session遷移そのものは§5.1の遷移上限（`PROTO-TBD-012`）で有界であり、`boot`の再送が際限なく続く経路は作らない。

**budgetを使い切って止めた`boot`を、同じPi sessionの`port_reopen`／`resync`の`hello`でも再開する理由。**Piが`boot`を取りこぼしたままbudgetを使い切ると、PiはESP32の`sid`を承認できない。新しいPi `sid`の`hello`でだけ再開すると、Piがserial portを開き直すだけでは回復できず、Pi processの再起動が要る。再開はPi sessionごとに1回であり、有界である。

通常再送の上限で**直ちに**止めないのは、Piが一時的に`boot`またはACKを取りこぼしただけでsessionを承認する経路が消えるためである。一方、無応答のまま無期限に送出するとlink帯域を占有する。有限のrecovery期間を確保し、満了後は物理出力を無効に保ったまま外部から観測可能な停止状態へ移る。

一方、**Piが明示的に拒否した`boot`を再送し続けてはならない。**不正なenvelope、未対応version、payload不正は再送で解決しない。**`rate_limited`だけは例外**で、一時的な流量制限であり再送で解消しうる（上表）。予約容量が枯渇しうる以上、これを終端にすると有効な`boot`がsession確立前に停止する。Piは`sid`と`id`を復元できる`boot`を拒否するとき、`status: rejected`のACKを下記の専用budgetと**Piが所有するESP32→Pi方向の保留table**による送出対象にする。復元できない場合は相関ACKを構成せず、ESP32が上記の有限budgetで再送を終える。

抑制対象外とするのは、**`boot`の送出と、受理時に返す最初の`status: ok`のACKだけ**である。
duplicateへ返す保持ACKは§8.2の有限な正規retry quotaと予約容量に従う。
recovery間隔まで延びた再送も対象外だが、間隔が延びているため帯域への影響は通常再送より小さい。

**拒否ACK（`status: rejected`）は§8.2の送出上限の対象とする。**不正な`boot`は
schema検証で拒否されて受理budgetを消費しないため、対象外にすると、
異なる`id`の不正な`boot`を送り続けるだけで1入力ごとにACKを強制でき、
Pi→ESP32方向のcommand／session確立messageとESP32側の受信処理を圧迫できる。

ただし、`sid`と`id`を復元でき、Pi側の保留tableへ受け付けた`boot`には、**同一`(sender_role: ESP32, sid, id)`につき少なくとも1回は拒否ACKを返す**。返さないと、
送信側はrecovery budgetが満了するまで終端応答を得られない。

**拒否ACKを集約してはならない。**ACKは`reply_to`を1つしか持たず、
1件のACKで複数の`(sid, id)`を終端できない。集約は「少なくとも1回返す」と両立しない。
異なる`id`の不正な`boot`が連続する場合は、**拒否ACK専用の送出budget**で抑える。
budgetを使い切った受信機会では即時応答せず、受け付け済みentryを送出待ちのまま残し、
Pi側のlocal `suppressed_responses`で計数する。budget回復後は下記の公平性規則で再送する。
この値はESP32が送る`status`には含めない。budget値は`PROTO-TBD-012`で扱う。

**「少なくとも1回返す」義務は無制限ではない。**そのままでは、異なる`id`の不正な`boot`を
送り続けるだけで未応答の`(sid, id)`が際限なく積み上がり、受信側は全件を覚え続け、
送信側は全件を再送し続ける。parserとlinkの容量を消費し、`status`とfault eventを枯渇させうる。

次で有界にする。

- 応答を保留しているidentityは**受信側が所有する上限付きのtableで管理する。**`boot`用はPi、
  `hello`用はESP32が所有し、他方のprocessとmemoryを共有しない。entryのkeyは
  `(sender_role, sid, id)`とし、方向をidentityの一部にする。上限に達したら、
  それ以上の新しいidentityを受け付けず、受信側のlocal `suppressed_responses`で計数する。
- 各entryはACKの残り送出回数を保持する。初回の送出機会に加え、送信側へ許可する
  同一identityの最大retry回数分だけを確保する。`hello`の最大retry回数は
  `PROTO-TBD-011`、`boot`は`PROTO-TBD-017`で定める。ACKをwireへ渡すたびに一つ減らし、
  0になった後の反復には応答せず、受信側のlocal `suppressed_responses`を増やす。
- 同じentryに対して同時に保持する未送出ACKは1件までとする。送出待ちの間に同じidentityを
  再受信してもentryや未送出ACKを追加せず、その受信機会で即時応答しなかったことだけを
  受信側のlocal `suppressed_responses`へ記録する。残quotaはwireへ渡すまで減らさない。
- 保留entryにはTTLを設ける。満了したentryは破棄し、以後その`(sid, id)`への
  応答義務を負わない。
- budget回復時の応答は、古いentryから順に行う。特定の送信元が新しい`id`を
  送り続けても、先に保留された分が飢えないようにする。
- TTLは、table上限まで保留されたときの最悪送出待ち時間を下回ってはならない。
  tableへ受け付けたentryが1回も送出機会を得ないまま期限切れになる設定を禁止する。
- 送信側は、`PROTO-TBD-017`のrecovery budgetを使い切ったら`boot`の再送を止め、
  サーボ出力を有効にせず`protocol_fault`で報告する（§4.1）。

上限件数、TTL、公平性の規則は`PROTO-TBD-012`に含める。`PROTO-TBD-017`の
recovery budgetが表す総待ち時間は、ここで決める最悪送出待ち時間を下回ってはならない。

`hello`と`boot`の拒否ACKは異なる受信側が生成するため、一つの実体を共有してはならない。
ESP32はPi→ESP32方向の`hello` table、PiはESP32→Pi方向の`boot` tableを所有する。
`PROTO-TBD-012`では各方向の件数上限と送出budgetを独立に定め、その**和をlink全体の
静的上限**として記録する。片方向の未使用枠を他方向へ貸し出さない。このため、
`hello`と`boot`を交互に送っても、各方向の上限も合計上限も迂回できない。

`rate_limited`だけは一時的な拒否であり、最終の処理済み結果として扱わない。
同じ`(sid, id)`の再送では、保留した拒否を手順8でreplayせず、手順9の現在のbudgetと
cooldownを再評価する。再評価で受理した場合は、同じentryに残る未送出の拒否ACKを
取り消してから`status: ok`を最終結果として保存し、古い`rate_limited`を後から送らない。
保留tableへ入れる場合のretryable区分は§5.1に従う。

**拒否ACKを返せるのは、`sid`と`id`を復元できた場合だけである。**ACKは
`(reply_sid, reply_to)`で要求を参照するため、`sid`または`id`が欠落しているか、
型が不正でidentityとして復元できないmessageには、相関の取れたACKを構成できない。
`type`が未知であること自体は相関不能の理由ではない。identityを復元できる
Pi→ESP32 messageには`unknown_type`の相関ACKを返す。この場合Piはidentityを
復元できないmessageだけ`parse_errors`へ計上して応答しない。

したがってESP32側にも終端規則が要る。**`boot`のenvelope identityは送信側が
生成するものであり、復元できない`boot`を送るのは送信側の実装障害である。**
ESP32は自分が送出した`boot`のidentityを検証してから送る。

それでも応答が得られない場合、**再送では直らない。**identityが復元できない以上、
Piは何度受けても相関ACKを構成できない。通常再送とrecovery再送に**有限のbudget**を設け、
使い切ったら`boot`の送出を止める。

止めたあとは次のとおりとする。

- **サーボ出力を有効にしない。**sessionが確立していない状態で物理動作を許さない。
- `protocol_fault`を送出し、`status`のcounterで観測できるようにする。
- **motion commandを受理しない。**session未確立のまま届いたcommandは`stale_session`で拒否する。
  停止状態を抜けるには、**新しい`boot`のACKでsessionを確立することが必要**である。
- Piの`hello`を受理したら、上の「`hello`による再開」に従って`boot`の再送を再開する。

**この再開で`sid`を選び直してはならない。**`sid`が変わるのはprocessの再起動と衝突検知による
選び直し（§3.1）だけであり（§3）、通常のcommand受信や`reason`が`resync`の`hello`は
どちらにも当たらない。停止状態からの再開を`sid`変更の契機にすると、受信側はduplicate履歴を
破棄する経路を1つ余分に得る。相手は無応答のまま`hello`を送るだけで履歴を捨てさせられ、
非idempotentなcommandの二重実行を防ぐ仕組みが迂回される。
**新しいESP32 sessionが必要な場合は、processを再起動するか§3.1の衝突回復に従う。**
どちらの経路でも、新しい`sid`の`boot`がACKされるまでmotion commandを受理しない。

**`id`の上限到達も`sid`変更の契機にしない**（§3）。ESP32が`id`の上限に達した場合、再起動せずに
新しい`sid`の`boot`を送ってはならない。`boot`は「ESP32が起動した」ことを表し、`reset_reason`は
実際のreset reasonを運ぶ。再起動していないのに送ると、必須fieldが事実と異なる値を運び、
§10.1の再起動手順に該当しないまま同じ手順を相手に起こさせる。**`boot`には`hello`の`reason`に
当たるfieldが無いため、契機の違いを受信側へ伝える手段もない。**停止時の動作は上表の
「ACKが無いままrecovery budgetを使い切った」と同じとし、**送出を止め、実行中のrelative motionを
安全に停止し、サーボ出力を有効にせず**`protocol_fault`で報告する。**ただし復帰は同じではない。**
同表の再開はrecovery budgetを作り直すものであって、`id`空間は戻らない。`boot`の再送は同じ
`(sid, id)`を使うため続けられるが、ACKされた後に新しい`(sid, id)`を要するevent、`status`、
完了eventは送れないままである。**復帰にはprocessの再起動または運用者の明示的なsession resetが要る**（§3、§3.1）。

無限に再送すると、直らない障害のために送出帯域を占有し続ける。
budget値は`PROTO-TBD-017`に含める。

再送に対するPiの動作は、最初の`boot`を処理したかどうかで分かれる。判定基準は同じで、
**受信した`sid`が現在のESP32 sessionと異なるか**である（上記）。

- 最初の`boot`が届いていなかった場合、その`sid`はまだ現在のsessionではない。再送で
  1回だけ遷移を確定し、旧sessionのID追跡を破棄してACKを返す。
- Piが処理済みでACKだけが失われた場合、その`sid`は既に現在のsessionである。遷移は
  起こらず、保持したACKのreplay経路へ進む（§9）。保持ACKは§8.2の正規retry quota内で
  予約容量から送出する。ID追跡は破棄しない。

どちらでも遷移は高々1回であり、再送が二重実行を招かない。

### 4.2 `head_touched`

```json
{"v":1,"sid":41207,"id":22,"ts_ms":8400,"type":"head_touched","payload":{"duration_ms":720,"strength":0.68}}
```

正確なtouch hardwareが確定するまで、`strength`の意味と範囲は`TBD`とする。比較可能なstrengthが存在しない場合、値を捏造せずfieldを省略する。

製品build（構成ごとの動作は`firmware/esp32/README.md`の「build構成と通電」の表）は、`TOUCH-01`（XPT2046）のraw値を状態機械（`deskcat_core::sensor::touch`）へ渡し、撫でと判定した時点で`head_touched`を送る。**送るのは1回の接触につき1回**で、状態機械が撫でを出した時点である（離れるのを待たない）。ただし、接触の途中でSPIの転送が失敗すると、firmwareはその接触の状態を捨て、その後を別の接触として数える。そのため、指を置いたままの1回の操作で2回送りうる。`duration_ms`は、送る時点までの接触の時間（触れたと判定してから撫でと判定するまで、ms）であり、離れるまでの時間ではない。送るのは**`boot`のACKを受けてsessionが確立した後だけ**で、その前の撫では送らず捨てる（捨てた数はfirmwareのlogに数える。`status`のcounterへは出さない）。`strength`は持たず、省略する。判定のしきい値・連続sample数・移動量・pollの間隔の**値は`firmware/esp32/src/touch.rs`の定数とそのdocが持つ**（ここへ再掲しない）。firmwareは`head_touched`のACKを待たず、再送しない（`tapped`と同じ。§4.3）。書き込みに失敗した`head_touched`は失われ、firmwareのlogにだけ残る。

### 4.3 `tapped`

```json
{"v":1,"sid":41207,"id":23,"ts_ms":9300,"type":"tapped","payload":{"magnitude_g":1.84}}
```

正確なevent classifierと報告するmagnitudeの意味は、選定したaccelerometerと実験根拠を必要とする。

製品buildと`tap-21`試験build（構成ごとの動作は`firmware/esp32/README.md`の「build構成と通電」の表）は、ADXL345の単tapを検出し、**空のpayload（`{}`）の`tapped`**を送る（`magnitude_g`は持たない。上の例の`magnitude_g`は§3の表が「持たない」と決めている）。送るのは**`boot`のACKを受けてsessionが確立した後だけ**で、前の`tapped`から最小間隔未満のtapは送らず捨てる。**製品buildは、タッチ（§4.2）が触れている間と、離れてから一定の間のtapも送らず捨てる**（画面を撫でる力が加速度センサーに伝わってtapと判定され、撫でたのに`Surprised`が混ざる、と推定している。`EXP-044`は原因を確かめていない）。**SPIの失敗が続いてタッチの検出が止まった後は、接触を読めないため、離れてから一定の間が過ぎてもtapを送らず捨て続ける。****さらに、tapを見つけてもすぐには送らず、一定の間保留する（送るのは見つけてから`TAP_CONFIRM_MS`（`deskcat_core::sensor::tap`の定数）以上後。超える分はtapを読む周期とmain loopの遅れによる）。保留の間にタッチの接触が始まれば、そのtapは捨てる**（接触が「触れた」と判定されるより前に出るtapがあるため。叩いてから`tapped`が届くまでが保留の分だけ遅れる。保留の間にtap検出が止まったときの1件と、Piとのsessionが入れ替わったとき（新しいPi `sid`の`hello`による遷移を含む。この遷移でESP32の`sid`は変わらない）の1件も捨てて数える（前のsessionのtapを、新しいsessionで送らない））。保留は1件だけで、保留の間に見つけた2件目のtapは、最小間隔未満として捨てる（先の1件を残す）。`tap-21`試験buildはタッチを読まないので、これらの条件を持たず、見つけたらすぐ送る。捨てた数はfirmwareのlogに数える（`status`のcounterへは出さない）。閾値・持続時間・最小間隔・pollの間隔・保留の時間・タッチが離れてから送らない時間は暫定の一般値であり、**保留の時間と離れてから送らない時間の根拠は`EXP-044`の旧buildのlogの机上の再集計であって、実測の窓ではない**。実機の窓で詰める。**値は`deskcat_core::sensor::tap`のmodule docと定数（保留の時間を含む）、離れてから送らない時間は`firmware/esp32/src/touch.rs`の定数が持つ**（ここへ再掲しない。閾値は、tapが重力の約1 gを含む未filterのデータで検出されるため、1 gより十分上に置く）。最小間隔は§8.2の送出の上限（`PROTO-TBD-012`）が決まるまでの置き場であり、決まれば置き換える。firmwareは`tapped`のACKを待たず、再送しない（eventは要求ではない。§8の表。ACKの要否は§9の受け入れ前TBDのままである）。書き込みに失敗した`tapped`は失われ、firmwareのlogにだけ残る。

### 4.3a `shaken`

```json
{"v":1,"sid":41207,"id":28,"ts_ms":9500,"type":"shaken","payload":{}}
```

揺すられたことを、**空のpayload（`{}`）**で知らせる（[Issue #685](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/685)）。強さは持たない。`tapped`の流用ではない（軽い衝撃で驚く反応と、揺れで目を回す反応は別である）。

`ACCEL-01`（ADXL345）のActivity（`INT_SOURCE`のD4）を、`tapped`と同じ`INT_SOURCE`の読みから取り、**窓の中でActivityが一定の回数以上立ったとき**に送る（1回の叩きでもActivityは立ちうるため、回数は2以上である）。送るのは**`boot`のACKを受けてsessionが確立した後だけ**で、前の`shaken`から最小間隔未満の揺れは送らず捨てる。**捨てた数はfirmwareのlogに数える**（`status`のcounterへは出さない）。firmwareは`shaken`のACKを待たず、再送しない（`tapped`と同じ。§4.3）。書き込みに失敗した`shaken`は失われ、firmwareのlogにだけ残る。`tapped`のタッチ・保留の条件（§4.3）は持たない。

**閾値（`THRESH_ACT`）・軸とac／dc結合・窓の長さ・必要な回数・最小間隔は、暫定の値が`deskcat_core::sensor::tap`の`shake`の`SHAKE`にある**（ここへ再掲しない。根拠は同じ場所が持つ）。`SHAKE`が`None`なら、揺れの検出を有効にしない（Activityの設定を書かず、`INT_ENABLE`はtapだけのまま、`shaken`を送らない）。**servoの振動で誤って出ないことは、#15の受け入れ条件（机とサーボの振動の試料）の後に実機で詰める。**最小間隔は§8.2の送出の上限（`PROTO-TBD-012`）が決まるまでの置き場であり、決まれば置き換える。Pi側は`shaken`を`Companion::on_shake`へ渡す。

### 4.4 `lifted`

```json
{"v":1,"sid":41207,"id":24,"ts_ms":11000,"type":"lifted","payload":{"duration_ms":1200}}
```

最初の受け入れsliceではoptionalとする。Accelerometer classifierを検証した後にのみ有効化する。

### 4.5 `environment`

```json
{"v":1,"sid":41207,"id":25,"ts_ms":15000,"type":"environment","payload":{"temperature_c":27.4,"humidity_pct":55.1,"pressure_hpa":1008.3}}
```

選定したsensorが対応する測定量だけを含める。最初のdraftでcompact eventからquality fieldを省略する場合でも、各実装はfreshnessとdevice errorを追跡しなければならない。

製品build（構成ごとの動作は`firmware/esp32/README.md`の「build構成と通電」の表）は、`ENV-01`（BME280）を60 sごとに1回測り、次の条件で`environment`を送る（[Issue #487](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/487)。値は一般値で、安全要件の5項目に効かない）。

- **周期:** 測定の開始から次の開始まで60 s。BME280の設定は、Bosch BME280 Data Sheet BST-BME280-DS001-24 Revision 1.24 §3.5.1 Table 7（weather monitoring）の推奨である（forced mode、1 sample／分、気圧・温度・湿度とも×1、IIR filter off）。
- **送る条件:** `boot`のACKを受けてsessionが確立した後だけ。確立前に測れた値は、最新の1件だけ持ち、確立後の最初の周回で送る（古い1件は捨てて数える）。**送った値は持たず、送り直さない。**
- **欠測:** I2Cの失敗、不正な生値、補償の失敗、変換が終わらなかった周期、**送れる量が1つも無い周期（範囲外を含む）**は、その周期の`environment`を送らない（次の周期にやり直す）。種別ごとにcounterとlogへ残す。**欠測の周期は、持っている未送出の値も捨てる**（前の周期の値を、欠測の後の値として送らない）。
- **範囲:** 温度 -40〜+85 ℃、湿度 0〜100 %、気圧 300〜1100 hPa（`docs/hardware/sensor-datasheet-notes.md`の`測定range`行。端の値は範囲内）の外にある量は省き、数える。範囲内の量だけを送る。送れる量が1つも無ければ送らない。

### 4.6 `status`

`get_status`へのresponseとして送信し、必要に応じてrate limit付きの定期health messageとして送信する。

**`status`は、どの`get_status`への応答かを示すfieldを持たない。**応答かどうかは送信の順序で決める（§5.6の2つの規則）。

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

**`servo.limiter`（[Issue #19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)）。**`servo`は、servo limiterのclampとrejectionの累計を持つ`limiter` objectを省略可で持つ。

```json
"servo":{"state":"disabled","limiter":{"pos":0,"step":0,"vel":0,"brake":0,"acc":0,"conceded":0,"rej_payload":0,"rej_range":0}}
```

**`limiter`の省略と全て0は別の意味である。**省略は「このbuildにlimiter（`LimitedServo`）が無い」ことを表し、全て0は「limiterがあり、作用が1度も無い」ことを表す。limiterを持たないbuildが全て0を出すと「clampが起きていない」と読めてしまうため、持たないbuildは`limiter`を出さない。**現在のfirmwareは`LimitedServo`を作らないため、常に省略する。**

各fieldは`deskcat_core::safety`の`LimiterCounters`と1対1に対応し、`u32`で、飽和加算する（wrapしない）。**`ProtocolCounters`ではない。**`protocol`のcounterはwireの拒否と抑制を数え、こちらはlimiterが作用した回数を数える。意味と飽和の扱いの正本は`LimiterCounters`であり、ここへ再掲しない。

| wireのfield | `LimiterCounters`のfield |
|---|---|
| `pos` | `clamped_position` |
| `step` | `clamped_step` |
| `vel` | `clamped_velocity` |
| `brake` | `clamped_braking` |
| `acc` | `clamped_acceleration` |
| `conceded` | `acceleration_bound_conceded`（clamp counterではない。0以外は実装の前提が破れている） |
| `rej_payload` | `rejected_invalid_payload` |
| `rej_range` | `rejected_out_of_range` |

**field名を短くし、state名のbyte上限を32から16へ下げたのは、`limiter`を足した`status`の行が§2の行の上限（1024 byte、改行込み）に収まるためである。**全string fieldを上限まで、全integerを`u32`の最大値まで詰めた`status`の行は、32のまま`LimiterCounters`のfield名（`clamped_position`など）を使うと1200 byte、16に下げても同じ名前では1104 byte、16に下げて接頭辞を`clamp_`に縮めた名前（`clamp_pos`など）でも1033 byte、16に下げて上の短い名前にして**999 byte**になる（`crates/deskcat-core/tests/protocol_limits.rs`が検査する）。既知のstate名・expression名の最長は`surprised`（9 byte）であり、16に収まる。**この値は`PROTO-TBD-006`（最終status field）で確定するまでDraftである。確定とは書かない。**

`protocol`のcounterは、拒否と抑制の規則が要求する事象をすべて観測可能にする。

| Counter | 対応する規則 |
|---|---|
| `parse_errors` | §8のUTF-8／JSON／envelope不正。**`sid`／`id`を復元できず相関ACKを構成できなかったmessageもここへ計上する**（§4.1、§5.1） |
| `invalid_payloads` | §8の手順7（type固有schema）または手順9（現在stateとの整合）で`invalid_payload`として拒否した件数。`reason`と`sid`が矛盾する未処理の`hello`や、現在の`sid`で新しい`id`を使う`boot`を含む。envelopeは読めており`parse_errors`とは区別する |
| `unsupported_versions` | §8の手順7で`unsupported_version`として拒否した件数。version不整合を、payload不正や解析失敗と混ぜない |
| `oversize_lines` | §8のoverflow |
| `unknown_types` | §3の未知type。方向を問わず計上する |
| `rate_limited` | §8.1の受理上限超過、§5.1のsession遷移budget／cooldown超過、[Servo Safety Limits](../hardware/servo-safety-limits.md)の秒あたり受理command数超過を**合算**する |
| `busy` | `busy`で拒否した件数。resourceの一時的な占有による拒否 |
| `out_of_range` | `out_of_range`で拒否した件数 |
| `stale_sessions` | §5.1の`stale_session`拒否 |
| `hardware_unavailable` | `hardware_unavailable`で拒否した件数。§7のとおり、対象hardwareの初期化が完了していない状態で受けたdisplay／motion commandに返す。**`busy`と合算しない。**`busy`は待てば受け付けられる状態であり、区別できなければ「待てば直る」と「待っても直らない」を外から見分けられない |
| `duplicate_expired` | `duplicate_expired`で拒否した件数。codeの意味は§7が定める（保持履歴から失われたduplicateを安全に再実行できない）。**発火条件そのものは未確定である。**§9の`TBD`「Duplicateが保持履歴より古い場合の動作」と、履歴の保持期間・件数・evict後の扱い（`PROTO-TBD-005`）で決まる。**このcounterはそれらの値を先取りしない** |
| `session_switches` | §5.1の実際に発生したsession遷移 |
| `suppressed_responses` | **ESP32が受信機会に即時送出しなかった応答の総数。**§8.2で集約・抑制した拒否応答、正規retry quotaを超えた保持ACK、duplicateへの**非ACKの**保持結果、ESP32所有のPi→ESP32保留tableで送出待ちの間に重ねて受信した同一identity、およびtable上限で受け付けなかった新規identityを含む。保留後に送出できても、以前の受信機会で即時送出しなかった計数は戻さない。Piが抑制または保留した`boot`への応答はPi側の同名local counterへ記録し、このfieldへ合算しない。内訳が必要になった時点でfieldを分割する（`PROTO-TBD-006`） |

**§7の全error codeが、この表のいずれかのcounterへ対応する。**`rate_limited`だけが複数の規則を
合算し、残るcodeは1対1で対応する。`session_switches`と`suppressed_responses`はerror code由来
ではなく、拒否せずに観測する事象である。この対応が全codeについて成立していることは、
§12.1のfixtureと同じ場所にあるhost workspaceのRust実装が検査する。

`rate_limited`はreceiver層とservo層の拒否を合算する。層ごとの内訳が必要になった時点で
fieldを分割する。合算のままにするか分割するかは`PROTO-TBD-006`（最終status field）で決める。

抑制した応答を計数しなければ、「静かに返していない」状態を外から検出できない。
拘束／過負荷は`rate_limited`ではなくfault eventで報告するため、ここには含まれない。

最終schemaは、意味が安定し、encode後のsizeに上限を設けられるfieldだけに絞る。

### 4.7 完了・fault event

提案中のtype:

- `motion_completed`
- `motion_stopped`
- `sensor_fault`
- `protocol_fault`

長時間commandには直ちに`ack`を返し、完了時には元のcommandの
`(sid, id)`を`reply_sid`と`reply_to`で参照する個別eventを使用する。
`id`だけでは、command送信側の再起動後に別sessionのcommandと区別できない。

## 5. PiからESP32へのcommand

### 5.1 `hello`

Piがprocessを起動した直後、およびserial portを開き直した直後に、他のcommandより先に一度送信する。

```json
{"v":1,"sid":90312,"id":1,"ts_ms":40,"type":"hello","payload":{"host":"deskcatd","version":"0.1.0","reason":"startup"}}
```

必須payload:

| Field | Type | 意味 |
|---|---|---|
| `host` | string | Host process identity |
| `version` | string | Host version／build identity |
| `reason` | string | `startup`、`port_reopen`、`resync`のいずれか |

`reason`が`port_reopen`または`resync`の場合、Piは**現在の`sid`を維持する**。serial linkを開き直しただけではPi processは再起動しておらず、sessionは変わらない。同一`sid`の`hello`はsession遷移として扱われず、duplicate履歴も破棄されない。新しい`sid`を使うのは`startup`のときだけである（§3）。

`resync`はstateの再取得を要求するものであって、sessionをresetしない。
Piがsessionをやり直す手段は、processの再起動と、衝突検知による`sid`の選び直し（§3.1）だけである。`resync`はどちらでもない。
duplicate履歴を任意に破棄できる経路を設けると、二重実行を防ぐ仕組みが迂回できる。

この対応関係は**受信側が検証する**。`reason`の列挙値とtype固有schemaは§8の手順7、
現在のsessionに対する`reason`と`sid`の整合は、duplicate照会後の手順9で検証する。
処理済みの`startup hello`を現在の`sid`で再送した場合は、整合判定より先に手順8で
保持ACKを返す。未処理で`reason`と`sid`が矛盾する`hello`だけを`invalid_payload`で
拒否し、**session stateを変更しない**。受理budget、遷移budget、cooldownも消費しない。

- `startup`なのに`sid`が現在のPi sessionと同じ
- `port_reopen`または`resync`なのに`sid`が現在のPi sessionと異なる

`sid`の不一致だけで遷移を判定すると、schema上は妥当な`port_reopen`が
新しい`sid`を持つだけでduplicate履歴の破棄とmotion停止を起こせる。
逆に`startup`が現在の`sid`を名乗ると、新しいsessionが確立されない。

ESP32は`hello`を受信したとき、`sid`が現在のPi sessionと異なる場合にだけ、次を実行する。

1. 送信元の`sid`を現在のPi sessionとして記録する。
2. 旧sessionのcommand ID追跡とduplicate履歴を、**現行session分として**破棄する。旧`sid`はretired session集合へ移し、保持期間中は`stale_session`判定に使う（§5.1）。
3. 実行中のrelative motionを安全に停止する。
4. ACKを返す。
5. §4.1の「`hello`による再開」に当たる場合は、自分の現在の`boot`を**同じ`(sid, id)`のまま**再送する。新しいPi sessionは、ESP32の`sid`を`boot`でしか承認できないためである。

`hello`はACKを必要とする。ACK後、Piは`get_status`で実stateを取得する。ただし新しい`sid`の`hello`では、Piは手順4のACKを`hello`の結果として受理せず（ESP32の`sid`をまだ承認していない。§6）、手順5の`boot`でESP32 sessionを承認してから`get_status`を送る（§10.2）。

#### 現在sessionで未処理のsession確立message

手順8で現在の`sid`と一致し、まだ処理済みでない`(sid, id)`を見つけた場合の動作を
明示する。処理済みなら、以下へ進まず保持結果をreplayする。

- `hello`: `reason`が`port_reopen`または`resync`であれば、sessionを維持するための
  control messageとして受理する。通常の受理上限だけを適用し、遷移budgetとcooldownは
  消費しない。`status: ok`のACKを最終結果として保存して返すが、session遷移、
  duplicate履歴の破棄、実行中motionの停止は行わない。ESP32は、ACKを返した後に、§4.1の
  「`hello`による再開」に当たる場合は`boot`の再送を再開する。`startup`で現在の`sid`を
  指定した`hello`は上記の整合規則どおり`invalid_payload`で拒否する。
- `boot`: 現在の`sid`で正規の再送なら同じ`(sid, id)`であり、手順8のreplayで終わる。
  **現在の`sid`に未処理の新しい`id`を付けた`boot`は`invalid_payload`で拒否し、
  最終の拒否結果を保存する。**ESP32 processの再起動には新しい`sid`が必須であり、
  これを受理すると旧sessionのduplicate履歴を残したまま新しいID空間を承認してしまう。
  拒否時もsession state、duplicate履歴、実行中motionを変更しない。

#### 遷移は完全な検証を通してから確定する

session遷移は、duplicate履歴の破棄と実行中motionの停止という**取り消せない副作用**を伴う。
検証の途中で副作用を起こしてはならない。

この手順が対象とするのは、**§8の手順7と手順8を通過し、現在sessionのduplicateではないと
確認された遷移候補**である。処理済みの`(sid, id)`の再送は手順8で保持結果を返して終了し、
ここへ到達しない。範囲を限定しないと、飽和時やcooldown中に`hello`／`boot`の再送が
保持ACKではなく`rate_limited`で拒否されうる。

次の順で処理する。副作用は最後のstepでだけ発生する。

1. Envelopeを検証する（`v`、`sid`、`id`、`ts_ms`、`type`、`payload`のtypeと必須性）。
2. `v`が対応するmajor versionか確認する。対応外なら`unsupported_version`を返す。
3. **`type`に対応するschemaで**payloadを検証する。`hello`は`host`、`version`、`reason`（§5.1）。`boot`は`firmware`、`board`、`reset_reason`（§4.1）。相手側のschemaで検証してはならない。
4. Session権限とduplicateを照会する。処理済みなら保持結果を返して終了する。
5. 未処理messageの`reason`と`sid`の整合を検証する。不整合なら`invalid_payload`で拒否する。
6. 受理上限と遷移budgetを判定する（§8.1）。
7. ここまで**すべて通った場合にだけ**遷移を確定し、履歴破棄とmotion停止を行う。

不正なenvelope、未対応version、不正payloadの`hello`／`boot`は、
**session stateを一切変更せずに**拒否する。
検証前に遷移を確定すると、壊れた制御messageだけでretryを無効化し、動作中のmotionを止められる。

#### 遷移自体にも上限を設ける

§8.1で`hello`／`boot`に受理budgetを予約するが、予約は「枯渇させない」ための措置であり、
**遷移を無制限に許す意味ではない**。予約枠があるために、有効な`hello`を`sid`を変えながら
連続送信すると、そのたびに履歴破棄とmotion停止を起こせる。

したがって、受理budgetとは別に**遷移そのものの上限**を設ける。

- 単位時間あたりに確定してよいsession遷移の回数に上限を設ける。
- 上限超過分は`rate_limited`で拒否し、session stateを変更しない。
- 直前の遷移から一定時間はcooldownとし、その間の遷移要求を拒否する。
- 拒否した遷移要求も`stale_sessions`ではなく`rate_limited`として計数する。

上限値とcooldownは`PROTO-TBD-012`で扱う。

#### `hello`の再送は履歴を破棄しない

`hello`もACKを必要とするため、ACKが失われるとPiは同じ`(sid, id)`で再送する（§9）。`stale_session`を受けた場合だけは、`sid`を選び直してから再送する（§3.1）。

**現在のsessionと同じ`sid`の`hello`は、session遷移として扱わない。**
`(sid, id)`が既に処理済みであれば、保持したACKのreplay経路へ進むだけとし、
duplicate履歴の破棄とmotion停止を再実行しない。実際のACK送出は§8.2の正規retry quota内で予約容量から行う。

この規定がない場合、次が起こる。

- `hello`のACK消失による再送のたびに、そのsessionのduplicate履歴が消える。
- 履歴を失った直後に、非idempotentなcommandのretryが「未処理」と判定され、二重実行される。

履歴を破棄してよいのは、**実際にsessionが遷移したとき**だけである。

#### `hello`の拒否は終端応答として扱う

`hello`はACKを必要とする。ACK喪失と`stale_session`衝突は上記と§3.1で扱うが、
**それ以外の拒否codeに対する送信側の動作**を定めないと、送信側は終端結果を得られないまま
再送を続けるか、`sid`を選び直し続ける。§4.1が`boot`に対して定めた契約を`hello`にも対にして置く。

**`sid`と`id`を復元でき、ESP32側の保留tableへ受け付けた`hello`には、
`(reply_sid, reply_to)`で要求を参照する`status: rejected`のACKを返す。**
同一`(sender_role: Pi, sid, id)`につき**少なくとも1回**は返す。
返さないと、送信側は§3.1のtimeoutと選び直しの経路しか持たず、拒否理由に到達できない。

**この義務は無制限ではない。**`boot`側とまったく同じ理由で、そのままでは異なる`id`の
不正な`hello`を送り続けるだけで未応答の`(sid, id)`が際限なく積み上がる。
ESP32は、Pi→ESP32方向の`hello`拒否ACK用tableを所有し、entryを
`(sender_role: Pi, sid, id)`で識別する。上限に達したらそれ以上の新しいidentityを
受け付けずESP32側のlocal `suppressed_responses`で計数し、TTLが満了したentryは破棄して以後その
identityへの応答義務を負わない。上限件数・TTL・公平性規則は§4.1のPi側`boot` tableと
同じ性質を持つが、memoryは共有しない。方向別上限とその和であるlink全体の静的上限は
`PROTO-TBD-012`で扱う。

ただし、**`rate_limited`は最終の処理済み結果としてduplicate履歴へ保存しない。**
送出待ちのため保留tableへ一時登録する実装では、entryをretryableとして区別し、
手順8の最終結果replayには使わない。同じ`(sid, id)`の再送は手順9で現在のbudgetと
cooldownを再評価する。cooldown後に受理できた場合は、`status: ok`の最終結果で置き換える。
同じentryに未送出の`rate_limited` ACKがあれば受理確定前に取り消し、`status: ok`の後から
古い拒否ACKを送らない。
`invalid_payload`、`unsupported_version`など再評価しても変わらない拒否は、従来どおり
最終の拒否結果として保持してよい。

| 拒否code | 送信側の動作 |
|---|---|
| `invalid_payload` | **終端。**再送で直らない。`hello`の送出を止め、`protocol_fault`で報告する。同じ`sid`のままcommandを送らない |
| `unsupported_version` | **終端。**同上。version交渉なしに再送しても結果は変わらない |
| `rate_limited` | **終端ではない。**cooldown経過後に**同じ`(sid, id)`で**再送する。`sid`を選び直さない。ただし**有限のretry budget**を設け、使い切ったら終端として`protocol_fault`で報告する。budgetとcooldownは`PROTO-TBD-012`で扱う |
| `stale_session` | **終端ではない。**retired sessionとの衝突であり、`sid`を選び直して`id`を初期値へ戻す（§3.1） |

`rate_limited`にbudgetを設けるのは、cooldown経過後の再送だけでは終端状態が
定義されないためである。受信側が飽和し続ける限り、送信側は永久に再送しうる。

終端と判定した送信側は、**motion commandを送らない。**sessionが確立していない状態で
物理動作を要求しない。`get_status`のような読み取りも、sessionが未確立なら`stale_session`で拒否される。

**拒否ACKが抑制または喪失した場合**も、送信側は`sid`を選び直さない（§3.1）。
現在の`sid`のまま同じ`(sid, id)`で有限のrecovery budget内で再送する。受信側は
保留tableへ受け付けたidentityにはTTL内で少なくとも1回の送出機会を保証する。
専用budgetが無ければ即時応答を延期し、その受信機会をESP32側のlocal counterへ記録する。
table上限で受け付けなかったidentityには保証せず、同じcounterへ記録する。
どちらの場合もbudgetを使い切ったら`protocol_fault`で報告して停止する。黙って停止しない。ACK喪失を契機に`sid`を
変えると、処理済み`hello`のACKだけが失われていた場合に2回目のsession遷移を作る。

`hello`の拒否ACKも§8.2の対象だが、**保留tableへ受け付けたidentityには、初回送出機会と
`PROTO-TBD-011`の最大retry回数を合わせた有限quotaを確保する。**専用budgetは`boot`側と
同じ考え方で`PROTO-TBD-012`に含める。quota超過分と、table上限で受け付けなかった
新規identityは抑制し、その分をESP32側のlocal `suppressed_responses`で計数する。

**`sid`または`id`を復元できない`hello`**には相関ACKを構成できない。受信側は
`parse_errors`を増やして応答しない。送信側は自分が送出した`hello`のidentityを
送出前に検証する。それでも応答が無い場合、§3.1の有限budgetで送出を止め、
`protocol_fault`で報告して**sessionを確立しないままmotion commandを送らない**。

#### Session切り替えは`hello`／`boot`だけが起こす

`sid`は乱数を含みうるため、受信側は未知の`sid`を見ただけでは、それが新しいsessionなのか、切り替え前のsessionから遅れて届いたmessageなのかを値だけでは判別できない。

したがって次を守る。

この優先順位は、§8の**手順7（envelopeと`type`に対応するschemaの検証）を通過したmessageに適用する。**未知typeは手順7で`unknown_type`として拒否され、ここへ到達しない（§3）。

**判定の優先順位**（§8の手順8の内側で、duplicate照会より前に適用する）:

1. 送信元`sid`がretired sessionに含まれる場合、`type`にかかわらず`stale_session`で拒否する（手順7を通過した既知typeが対象）。**duplicate照会より先に判定し、保持した結果を返さない。**
2. 送信元`sid`が現在のsessionの場合、duplicate照会の対象とする。処理済みなら保持した結果のreplay経路へ進む。保持ACKは§8.2の正規retry quota内で予約容量から送出し、非ACKの保持結果には§8.2の送出上限を適用する。
3. 送信元`sid`が未知で`hello`／`boot`の場合、遷移の候補とする。
4. 送信元`sid`が未知でそれ以外の場合、`stale_session`で拒否する。

**duplicate照会が対象とするのは現在のsessionだけである。**retired sessionの
`(sid, id)`が履歴に残っていても、それを再生してはならない。遷移を確定できるのは、
retiredでない未知の`sid`による`hello`／`boot`だけである。

- **session切り替えを起こすのは`hello`（Pi側）と`boot`（ESP32側）だけとする。**
- `hello`／`boot`以外のmessageで未知の`sid`を受信した場合、session切り替えを行わず、`stale_session`を返して計数する。
- 直前まで有効だった`sid`を、上限付きの「retired session」集合として保持する。retired sessionからのmessageは`stale_session`で拒否し、duplicate履歴を破棄しない。
- 流量制限のbudgetはsessionではなくlinkに対して持つ。`sid`を変えても受理上限をresetできない。

この規則がない場合、`A → B`へ切り替えた後にsession Aから遅れて届いたmessageが「新しいsession」と誤認され、Bのduplicate履歴を破棄したうえで古い物理commandを再実行しうる。物理動作を伴うprotocolでこれを許容できない。

`hello`が失われた場合、Piのcommandは`stale_session`で拒否される。Piは`stale_session`を受けたら`hello`から再開する。**正しさを`hello`の到達に依存させてよい。到達しなければ、危険側ではなく拒否側へ倒れるためである。**

retired sessionの保持件数と保持期間は`PROTO-TBD-011`とする。保持期間の下限（遅延messageの最大生存時間＋再送window）と、衝突時の`sid`選び直しについては§3.1を参照する。

### 5.2 `set_expression`

```json
{"v":1,"sid":90312,"id":901,"ts_ms":52000,"type":"set_expression","payload":{"name":"happy","transition_ms":300}}
```

初期のexpression名:

- `neutral`
- `happy`
- `surprised`
- `dizzy`
- `sleeping`
- `hot`
- `cold`
- `worried`

Firmwareは未知の名前をrejectする。Transition durationにはdisplay実装で定義する上限を設ける。

### 5.3 `play_motion`

```json
{"v":1,"sid":90312,"id":902,"ts_ms":52200,"type":"play_motion","payload":{"name":"sway","speed":0.45,"repeat":1}}
```

Piはraw pulse widthではなく、名前付きの高水準motionを送信する。

Firmwareは次を実行する。

- Motion名を検証する
- 有限の数値入力であることを検証する
- 正規化されたspeedに上限を設ける
- Repeat countに上限を設ける
- Hard angle、velocity、acceleration limitを適用する
- 単位時間あたりの受理数と連続動作時間の上限を適用する
- 要求をrejectするか、clampしたことを報告する

初期に受け入れるmotion名は、サーボ機構のcalibrationが完了するまで`TBD`とする。

**`play_motion`の型（[Issue #19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)）。**`name`、`speed`、`repeat`の3つはすべて必須である（§3の型表）。`name`は閉じた列挙にせず、有界でない文字列とする。受理する名前はfirmwareが持つmotion catalogが決め、motion名はprotocolの型に書かない。未知の`name`と、catalogが空の間の`name`は、`invalid_payload`で拒否する（§7の「列挙外の値」。`out_of_range`は型が正しい値の上限超過に使う。firmwareは現在のsessionの`play_motion`に拒否ACKを返す。§2の既知の逸脱(i)）。`hardware_unavailable`は、サーボ出力の有効化条件が決まってから扱う。**型があることは、motionを実行してよいことを意味しない。**`speed`と`repeat`の上限値は`TBD`のままであり（記録先は§13の`PROTO-TBD-008`）、**catalogが空でなくなる（motionを受理し始める）前に、この上限が決まっていることを、有効化の条件とする。**これはサーボ出力の有効化条件（[Servo Safety Limits](../hardware/servo-safety-limits.md)）を置き換えず、それとは別に要る条件である。

上限を超えた場合は、制限の種類に応じたcodeを返し、新しいtrajectoryを開始しない。

**(a) commandを受理しない場合** — 実行中の動作は継続する。

| 超過した制限 | 返すcode |
|---|---|
| 単位時間あたりの受理数 | `rate_limited` |
| 実行中trajectoryによるresourceの一時的な占有 | `busy` |
| 値そのものが許容範囲外 | `out_of_range` |

**`play_motion`の`busy`は、そのrequestの最終拒否結果として保存する。**同じ`(sid, id)`の再送は、占有を再評価せず、保存した`busy`のACKのreplayになる（§9）。

- **占有の判定は、§8の手順8のduplicate照会で未処理と判定された`(sid, id)`にだけ行う。**

**(b) 実行時の安全制限を超過した場合** — 実行中のtrajectoryを中止する。

連続動作時間とduty cycleの超過、および拘束・過負荷の検知は、
`busy`で新規commandを断る事象ではない。**実行中の動作そのものが危険源**であり、
[Servo Safety Limits](../hardware/servo-safety-limits.md#拘束stallと過負荷)は
trajectory中止またはPWM disableを要求する。

これらは専用のfault eventで報告する。event名とpayload schemaは`PROTO-TBD-014`で確定する。
schemaは、拘束／過負荷、最大連続動作時間の超過、duty cycle上限の超過を**区別できなければならない**。
原因が判別できないと、Piは再試行してよいのか冷却まで待つのかを決められない。
`busy`へ対応づけてはならない。`busy`は「資源が塞がっているので今は受けられない」であり、
「今動いていること自体が危険」を表さない。

安全要件（何を満たすべきか、検知したら何をするか）は[Servo Safety Limits](../hardware/servo-safety-limits.md)、実測値は[TBD台帳](../hardware/tbd-register.md)を正本とする。Protocolはこの制限が存在することだけを規定し、値は保持しない。

### 5.4 `show_text`

```json
{"v":1,"sid":90312,"id":903,"ts_ms":52300,"type":"show_text","payload":{"text":"なでてくれて、ありがと。","duration_ms":5000}}
```

Firmwareは次に上限を設ける。

- UTF-8 byte length
- Display duration
- Control character
- Line countまたはlayout処理量

`text`のUTF-8 byte長の上限は884 byte（暫定）とする。§2の1024 byteの行に、envelopeの全integerを宣言した幅の最大値に、`duration_ms`を`u32`の最大値にした`show_text`が、escapeが起きない文字で収まる最大である。`"`や`\`、および`\uXXXX`で書いた文字はJSONで広がるため、これらを含む`text`は上限内でも`line_too_long`になりうる。

**実機の計測（`PROTO-TBD-007`。[EXP-046](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-046-mem-probe-23のbuildへshow_textの最悪入力を送りackと描画時間とheapとstackを取りキー無しのcloud-speechの起動を観察した)。事実の記録であり、上限値の妥当性の判定ではない）。**`mem-probe-23,face-21,tap-21`のbuildへ、拒否の4入力（duration 0、duration 30001、21字、884 byte）と、受理の入力（20字、duration 30000 ms）5件を送った。拒否はいずれも`out_of_range`で、受理はいずれも`ok`のACKと`text_drawn`だった。`accept_to_draw_ms`は612〜709 msで、10字〜20字の間で字数による差は小さかった（描画の時間は上限の根拠に使わない）。基線からの`min_free_heap`の下がりは1976 byte、main taskのstackの残量の下がりは656 byte（21字と884 byteの拒否の区間では動かなかった）。**測っていないこと：**製品build（撫で付き）の絶対のメモリの余裕と、link確立と最悪入力による下がりの切り分け。20字・884 byte・30000 msは、この計測の後も暫定値である。

Textとface描画の優先順位はUI state machineで定義する。

### 5.5 `show_choices`

```json
{"v":1,"sid":90312,"id":904,"ts_ms":53000,"type":"show_choices","payload":{"prompt":"少し休憩する？","choices":[{"id":"yes","label":"する"},{"id":"later","label":"あとで"}],"timeout_ms":15000}}
```

Choice count、ID、label、prompt length、timeoutに上限を設ける。正確なinteraction eventは、touch hardwareとlayoutの選定まで保留する。`PROTO-TBD-007`の実機の窓（EXP-046）は`choice`を扱っておらず、`choice`の制限は未着手である。

### 5.6 `get_status`

```json
{"v":1,"sid":90312,"id":906,"ts_ms":53500,"type":"get_status","payload":{}}
```

ESP32はcommandへacknowledgeし、`status` snapshotを送信する。

`status`（§4.6）は応答先を示すfieldを持たないため、応答の対応は次の2つの規則で決める。**wire formatにfieldを足さない。**

1. **送信側（ESP32）:** `get_status`への応答の`status`は、その`get_status`への`status: ok`のACKの**直後**に送る。ACKと応答の`status`の間に、ほかの`status`（定期のhealth message）を挟まない。
2. **受信側（Pi）:** 現在のESP32 sessionから`get_status`への`status: ok`のACKを受けた後に、同じsessionから最初に届いた`status`を、その`get_status`への応答とみなす。

1が守られ、応答の`status`がlinkで失われなければ、2の判定はその応答を指す。応答の`status`の行が失われた場合（§8の手順5・6で破棄された場合など）は、次に届いた定期の`status`を応答とみなしうる。**`status: ok`のACKを受けていない間に届いた`status`は、応答とみなさない**（定期のhealth message、またはACKが失われた`get_status`への応答）。ACKを受けないまま`get_status`がtimeoutした場合は§9に従い同じ`(sid, id)`で再送する。**取り違えても、Piが受け取るのはESP32の実際の状態のsnapshotであり、安全の制限はESP32が強制する**ため、動作の安全には影響しない。

**Piは、応答の`status`を待つtimeoutを持たない。**待ちは、次に届いた`status`か、ESP32 sessionの遷移で解ける。応答の`status`を得られないまま実stateが要る場合は、Piは**新しい`id`**で`get_status`を送る。`get_status`は状態を読むだけのcommandであり、新しい`id`で送り直しても二重実行の問題は起きない。**同じ`(sid, id)`の再送は、duplicateとして§9の保持したresultのreplayになる。**応答の`status`がreplayに含まれるかは、ESP32が何を保持しているかによる（保持件数と期間は未確定。`PROTO-TBD-005`）。応答の`status`を得るには、新しい`id`で`get_status`を送る。

### 5.7 `ping`

```json
{"v":1,"sid":90312,"id":907,"ts_ms":54000,"type":"ping","payload":{}}
```

ESP32はACKを返し、ACK payloadにuptimeを含めてよい。

**Heartbeatの方式（`PROTO-TBD-010`の案。確定ではない）:**

- **生きている印は、現在のPi sessionの、decodeできたframeすべてとする。**`ping`に限らない。ESP32は、envelopeの`sid`が現在のPi sessionのframeをdecodeできるたびに、受信を記録する。現在のfirmwareの仮置き（`firmware/esp32/src/pi_link.rs`の`note_rx_gated`。`hello`・`ack`・commandのいずれも、現在のPi sessionのframeなら記録する。見張りの開始は下の項目）と同じである。decodeできなかった行、別の`sid`のframeは印にならない。
- **Piは、ほかに送るものが無い間、決まった間隔で`ping`を送る。**最後にframeを書き出してから、その間隔が空いたら`ping`を1つ送る。起点は最後の書き出しであり、`ping`に限らない。ほかのcommand、ACK、再送を送った直後は送らない。`startup`の`hello`が済むまでは送らない。
- **`ping`のACKは、生きている印の判定に使わない。**`ping`の結果が拒否や無応答でも、Piは再送の予算を使い切った後に終了せず、次の間隔で新しい`id`の`ping`を送る。`stale_session`は通常commandと同じく`hello`から再開する（§3.1、§10.2）。
- **`ping`の間隔は1000 msとする**（`apps/deskcatd`の`PING_INTERVAL_MS`）。ESP32のloss timeout（`firmware/esp32`の`LINK_LOSS_TIMEOUT_MS`）の値は[HW-TBD-017](../hardware/tbd-register.md)が持つ。根拠は[EXP-066](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-066-受信の間隔の-log-を足した製品-buildlink-gap-20no-touch-487でpi-が送る-frame-の到着の間隔をlcd-の描画センサーの読み出しpi-の負荷と同時に測った)（2026-11-20）で測ったPi→ESP32のframeの到着の間隔である。Piが1000 msごとに送る条件で、定常の最大は3380 ms（Piの負荷あり）だった。loss timeoutはその約2倍とした。1000 ms以外の間隔の分布は測っていない。servo出力の有効化の前に残る確かめ（`HW-TBD-020`の連続動作時間の上限との比較）は[HW-TBD-017](../hardware/tbd-register.md)が持つ。
- **ESP32は、`boot`のACKでsessionが確立してから見張りを始める**（§4.1）。起動直後の、`boot`の送り直しを待つ間の間隔（EXP-066では最大4893 ms。recoveryの間隔は`PROTO-TBD-017`の暫定値）は判定に入れない。見張りを始めた後は、確立が外れても（`hello`による遷移で`boot`を送り直す間も）、現在のPi sessionのframeを受信として記録する。この間はmotion commandを`stale_session`で拒否する。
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

ACKは、要求messageの`(sid, id)`を`(reply_sid, reply_to)`へそのまま写す。
ACKを受信した側は、次をすべて確認する。

- Envelopeの`sid`が、現在承認している応答送信側のsessionである。
- `reply_sid`が、自分の現在の送信sessionである。
- `reply_to`が、そのsessionで未完了の要求message IDである。

いずれかが一致しないACKを、現在の要求message（command、`hello`、`boot`）の結果として受理してはならない。
session切り替え後は旧sessionの未ACK commandをtimeout扱いにする。

`reply_sid`がない場合、Pi再起動後に`id`が再利用されると、同じESP32 sessionから
遅れて届いた旧commandのACKを、新しいPi sessionのcommandに対応するACKと誤認できる。
Envelopeの`sid`はACK送信側のsessionであり、要求送信側のsessionを識別しないため、
`reply_to`だけではこのcaseを防げない。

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
| `line_too_long` | 受信lineが設定した最大長を超過 |
| `busy` | 上限のあるresourceがcommandを受け入れられない |
| `hardware_unavailable` | 必要なhardwareの準備が未完了 |
| `duplicate_expired` | 保持履歴から失われたduplicateを安全に再実行できない |
| `rate_limited` | 単位時間あたりの受理上限、session遷移budget／cooldown、または[Servo Safety Limits](../hardware/servo-safety-limits.md)の秒あたり受理motion command数を超過した |
| `stale_session` | 現在のsessionとして承認されていない`sid`のmessageを受信した（retired sessionおよび`hello`／`boot`を経ていない未知の`sid`を含む） |

次の2 codeは、返す条件を個別に定める。

- `line_too_long`は、overflowを検知した行について**`(sid, id)`を復元できた場合にだけ**返す。
  復元は、手順6で保持した上限付きprefixに対して行う。envelope fieldがprefixへ収まらなければ
  復元できない。prefix長は`PROTO-TBD-002`で決め、少なくとも`v`、`type`、`sid`、`id`を
  含みうる大きさとする。
  復元できない場合は`oversize_lines`の計数だけを行い、応答しない。相関できない拒否応答は
  送信側が対応付けられず、§8.2の送出帯域だけを消費する。
  その行が`boot`である場合は、通常のerrorとしてではなく
  **`status: rejected`のACKの`code`として**`line_too_long`を返す。§4.1はACKの
  `status: rejected`だけを終端条件としているため、通常のerrorで返すとESP32は
  終端を判定できずrecovery再送を続ける。復元できない場合は相関ACKを構成できないため、
  §4.1の「復元できない`boot`」の規則に従う。
- `hardware_unavailable`は、対象hardwareの初期化が完了していない状態で受けた
  display／motion commandに返す。`busy`と混同しない。`busy`は初期化済みのresourceが
  一時的に塞がっている状態であり、待てば受け付けられる。`hardware_unavailable`は
  待っても受け付けられない。

Parser counterでは、invalid UTF-8、invalid JSON、invalid envelope、unknown type、oversize line、rate limit超過、session不一致を区別する。

### 単一lineの検証で決まるcodeの対応付け

同じ「不正」でも、どの段階で落ちたかによってcodeが変わる。§12.1のconformance fixtureが次の対応を固定している。

**この表が定めるのは「どのcodeに分類するか」だけである。****そのcodeを実際に相手へ返すかどうかは、この表では決まらない。**送出の可否は方向（§8の拒否時の動作）と、下記`line_too_long`の個別条件、および§8.2の送出上限に従う。とくに次の2つは、分類できても応答しない場合がある。

- `line_too_long`は、下記のとおり`(sid, id)`を復元できた場合にだけ返す。復元できなければ`oversize_lines`の計数だけを行う。
- `unknown_type`は、§3のとおりPi→ESP32でidentityを復元できる場合に相関ACKを返し、ESP32→Piでは応答せず計数だけを行う。

分類と送出を混同すると、応答してはならない場合に拒否応答を送り、§8.2の送出帯域を消費する。

| 事象 | Code |
|---|---|
| top-level typeが不正、envelope必須fieldの欠落、envelope数値が宣言幅・符号・整数性を満たさない、`payload`がobjectでない | `invalid_envelope` |
| `v`が未対応 | `unsupported_version` |
| `type`が未知 | `unknown_type` |
| type固有payloadの必須field欠落・型違い・列挙外の値（例: `reason`が`startup`／`port_reopen`／`resync`以外） | `invalid_payload` |
| 上限のある値が範囲外（string byte長の超過など） | `out_of_range` |
| 改行を含むlineが最大長を超過 | `line_too_long`（送出条件は上記の個別規定に従う） |

**string byte長の超過を`out_of_range`とするのは、この節で新たに決めた分類である。**§5.3は「値そのものが許容範囲外」を`out_of_range`としているが、§5.4のtext byte長のように、上限の存在だけを定めて超過時のcodeを書いていない箇所がある。`invalid_payload`（型と必須fieldの問題）と`out_of_range`（型は正しいが値が上限を超える）を分けることで、送信側は「payloadを直す」のか「値を縮める」のかを区別できる。分けない選択もありえたため、変更する場合は§12.1のfixtureも同時に変える。

**`show_text`の`text`は制御文字を1文字も含めない。含む場合は`out_of_range`とする。**制御文字はUnicodeの一般カテゴリ`Cc`（U+0000〜U+001F、U+007F〜U+009F）であり、改行とtabも含む。§5.4は制御文字を、UTF-8 byte長やdisplay durationと並べて「上限を設ける」対象に挙げるが、上限の値は書いていない。**上限を0とした（全部拒否する）のは[Issue #527](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/527)の選択である。**理由は、LCDで制御文字をどう描くかが決まっておらず、改行の扱いは行数とlayoutの上限（`PROTO-TBD-007`）とともに決まるためである。分類は、上限のある値の範囲外として上の`out_of_range`に当てはめた

判定は§8の手順どおりこの表の上から順に行う。**先に落ちたものが返るcodeを決める。**たとえば未対応`v`と未知`type`を同時に持つlineは`unsupported_version`であり、`unknown_type`ではない（§5.1の手順2が手順3より先である）。

`sid`は乱数を含みうるため、受信側は未知の`sid`が「古い」のか「新しい」のかを値の大小で判定できない。したがって`stale_session`は時系列ではなく、**現在のsessionとして承認されていない**ことを意味する。

## 8. 受信動作

この節と、そこから参照する[§5.1のsession判定規則](#session切り替えはhellobootだけが起こす)は、**受信側がどちらであっても適用する**。§5.1が「PiからESP32へのcommand」の下にあるのは`hello`の説明と一体で書いたためであり、ESP32だけの規則ではない。Piも、ESP32から受け取ったmessageに同じ判定を行う。

拒否したときの**応答方法だけが方向で異なる**。

| 方向 | 拒否時の動作 |
|---|---|
| Pi→ESP32 | `sid`と`id`を復元できるACK-required request（`hello`、command、未知typeを含む）は、`status: rejected`、対応する`code`、`reply_sid`、`reply_to`を持つ相関ACKを返し、`status`のcounterへ計上する。identityを復元できないenvelopeはcounterだけを増やして応答しない。明示的に一方向と定義されたeventも応答しない |
| ESP32→Pi（event） | 応答を返さず、Pi自身のlogへ記録する。eventは要求ではないため、返す先の要求が存在しない |
| ESP32→Pi（`boot`） | **`sid`と`id`を復元できる場合は、拒否するときも`status: rejected`、対応する`code`、`reply_sid`、`reply_to`を持つ相関ACKを返す。**`boot`はACKを要する要求であり、応答しないとESP32が終端を判定できず再送を続ける。**復元できない場合は相関ACKを構成できないため、Pi側の`parse_errors`へ計上して応答しない。**送信側は§4.1のbounded recoveryに従う |
| 方向が逆のsession確立message | ESP32が受けた`boot`、Piが受けた`hello`は`unknown_type`で拒否する。identityを復元できるPi→ESP32の`boot`には上のPi→ESP32規則で相関ACKを返し、ESP32→Piの`hello`には応答しない。**どちらもduplicate照会とsession遷移を行わない**（§8の手順8） |

`status`の`protocol` counterはESP32の観測値である。Pi側の拒否件数はそこに現れない。
Pi側で計数しないと、ESP32の再起動が検知されないまま拒否が続く状態を観測できない。
Piも`parse_errors`、`unknown_types`、`suppressed_responses`をlocal metricとlogへ保持する。
特に、Pi所有のESP32→Pi `boot`保留tableで抑制した応答はPi側の
`suppressed_responses`だけを増やし、ESP32の`status`へ合算しない。

Receiverは次の手順で動作する。

1. 固定上限を持つbufferへbyteを蓄積する。
2. 任意の回数のreadに分割された一つのmessageを処理する。
3. 1回のreadに含まれる複数messageを処理する。
4. 改行受信時に、直前にある任意のcarriage returnを除去する。
5. そのlineの不正なUTF-8またはJSONをrejectする。
6. Overflow時は次の改行まで破棄する。**ただし破棄の前に、上限付きのprefixから`sid`と`id`の復元を試みる。**
   行全体を無条件に捨てると、`line_too_long`を`(sid, id)`付きで返す規則（下記）が成立せず、`boot`が終端応答を得られない。
   prefixの長さは有界とし、`PROTO-TBD-002`に含める。復元できたらその`(sid, id)`で応答し、
   できなければ`oversize_lines`の計数だけを行う。**prefixを保持しても、行の残りは破棄する。**
7. Envelopeと、`type`に対応するpayload schemaを検証する。不正なら**受理budgetを消費せず**に拒否する。応答するかどうかは方向による。Pi→ESP32のACK-required requestと未知typeは、identityを復元できる場合に`(reply_sid, reply_to)`付きの拒否ACKを返し、復元できない場合は計数だけを行う。ESP32→Piでは、未知typeとeventは応答せず計数だけを行い、identityを復元できる`boot`のschema不正には相関ACKを返す（§3、§4.1）。
8. **session権限を判定し、そのうえでduplicate履歴を非破壊で照会する。**未知typeは手順7で`unknown_type`として拒否済みであり、この手順へ到達しない（§3）。
   - 送信元`sid`がretired sessionなら`stale_session`で拒否する。**保持した結果を返さない。**
   - 送信元`sid`が現在のsessionなら、`(sid, id)`が処理済みかを照会する。処理済みなら保持した結果のreplay経路へ進んで終了する。受理budgetもcooldownも消費しない。ただし**非ACKの保持結果を送出すること自体は§8.2の送出上限の対象**とする。保持ACKは§8.2の正規retry quota内で予約容量から送出し、quota超過分は抑制する。
   - 送信元`sid`が未知の場合、`hello`／`boot`は手順9へ進める。それ以外は`stale_session`で拒否する。
   - ただし**方向が逆のsession確立messageは、この判定より前に拒否する。**`hello`はPi→ESP32、`boot`はESP32→Piに限る。ESP32が受けた`boot`、Piが受けた`hello`は、typeとしては既知でもその方向では定義されていない。`unknown_type`で拒否し`unknown_types`を増加させる。**duplicate照会もsession遷移も行わない。**`stale_session`で扱うと、遷移候補として手順9以降へ進み、duplicate履歴の破棄とmotion停止を起こしうる。

   優先順位の詳細は§5.1に記す。**duplicate照会は現在のsessionだけを対象とする。**
9. **未処理のsession確立messageの状態依存条件を検証してから、受理上限を適用する。遷移候補には遷移上限も適用する。**
   - `hello`の`reason`と`sid`の整合を検証する。現在の`sid`なら`port_reopen`／`resync`、異なる未知の`sid`なら`startup`だけを許す。不整合は`invalid_payload`で拒否して最終の拒否結果を保存し、どのbudgetも消費しない。処理済みの`startup hello`再送は手順8で終了しているため、この判定へ到達しない。
   - 現在の`sid`で未処理の新しい`id`を持つ`boot`は`invalid_payload`で拒否し、最終の拒否結果を保存する。正規の`boot`再送は手順8で終了している。
   - 単位時間あたりの受理上限（§8.1）は、上記の検証を通った未処理messageすべてへ適用する。`hello`／`boot`はこの判定に予約枠を使う。
   - **session遷移の上限とcooldown（§5.1）**は、現在のsessionと異なる`sid`の`hello`／`boot`、すなわち遷移候補だけに適用する。受理上限とは別のbudgetであり、予約枠では免除されない。現在の`sid`を維持する`port_reopen`／`resync`は遷移ではないため、このbudgetを消費しない。
   - いずれかの上限超過は`rate_limited`で拒否し、**session state、duplicate履歴、実行中motionのいずれも変更しない。`hello`／`boot`への`rate_limited`は最終結果として保存せず、同じ`(sid, id)`の再送でこの手順を再評価する。**通常commandへの`rate_limited`はそのrequestの最終拒否結果として保存し、再要求する場合はcooldown後に新しい`id`を使う。
10. 上限内であれば、`sid`と`type`に応じて処理する。現在の`sid`で未処理の`port_reopen`／`resync`の`hello`は、sessionを変更せず受理してACKを最終結果として保存する。`hello`／`boot`で`sid`が現在のsessionと異なる場合だけ遷移を確定する。それ以外の未知・retiredな`sid`は`stale_session`で拒否する（§5.1）。
    `play_motion`で占有があれば、`busy`で拒否して最終拒否結果として保存する（§5.3）。
11. 該当counterを増加させる。
12. Resetせず後続lineのparseを続ける。
13. Protocol出力によってsensor、motion safety、watchdogの進行をblockしない。

手順7から10の順序を入れ替えてはならない。それぞれ別の失敗を防いでいる。

| 順序 | 入れ替えると起きること |
|---|---|
| 検証（7）を後回しにする | 不正なmessageが受理budgetを消費する |
| duplicate照会（8）を上限判定より後にする | **飽和時やcooldown中に、処理済みretryが`rate_limited`で拒否される。**処理済み結果のreplay経路へ到達できず、送信側は新規拒否とduplicateを区別できない |
| `reason`と`sid`の状態依存整合（9）をduplicate照会（8）より先にする | 受理済み`startup hello`のACKが失われた再送を「現在sidのstartup」として`invalid_payload`で拒否し、保持ACKをreplayできない |
| session判定（10）を上限判定（9）より先にする | 上限超過で拒否されるはずの`hello`が、拒否前にduplicate履歴の破棄とmotion停止という副作用を残す |
| 遷移budgetを手順9で見ず、手順10で確定してから見る | **予約枠を通った`hello`／`boot`が、遷移上限とcooldownを迂回して遷移を確定できる。**確定後に拒否しても、duplicate履歴の破棄とmotion停止は済んでいる |

手順8の照会は**非破壊**である。履歴を読むだけで、更新も破棄もしない。
同一`(sid, id)`の`hello`／`boot`再送もここで保持したACKのreplay経路へ進むため、
受理budget、遷移budget、cooldownの影響を受けない。実際の送出は§8.2の予約容量から行う。

**受理側を素通りすることと、送出側も無制限であることは別である。**
この経路は受理budgetを消費しないため、処理済みの`(sid, id)`を送り続けられると
非ACKの保持結果が上限なく送出される。送出側の上限は§8.2で規定する。
保持ACKは正規retry quotaと有界な予約容量の両方で制限する（§8.2）。

候補の1024-byte制限には、encode済みobjectと改行を含む。正確なbuffer計算をtestで確認する。

### 8.1 流量制限

Protocolはline長とparse errorに上限を設けているが、それだけではmessage**数**を制限できない。誤動作したhost、あるいはserial lineへ物理accessした第三者が、有効なcommandを高頻度で送り続ける状況を想定する。

Receiverは次を満たす。

- 受理するmessage数に、単位時間あたりの上限を設ける。
- 上限超過時にbufferを無制限に伸ばさず、拒否して計数する。
- 物理動作を起こすcommandには、§5.3の連続動作制限を併用する。
- 上限超過が継続する場合も、parse stateをresetせず、`status`への応答能力を維持する。

#### 適用順序

**受理上限は、session stateを変更する前に適用する。**

`hello`／`boot`はsession遷移を起こし、duplicate履歴の破棄と実行中motionの停止を伴う。上限判定より先に遷移を確定させると、`sid`を変えた`hello`を高頻度で送るだけで、履歴破棄とmotion停止を繰り返し起こせる。上限超過で拒否されるはずのmessageが、拒否される前に副作用を残す。

したがって遷移は次の順で行う。

1. envelopeとtype固有payloadを検証する。不正なら対応するcodeを返し、**session stateを変更しない**。
2. Session権限とduplicateを照会し、処理済みなら保持結果を返して終了する。
3. 未処理messageの`reason`と`sid`など、現在stateに依存する整合を検証する。
4. 受理上限を判定し、遷移候補には遷移budgetとcooldownも判定する。超過していれば
   `rate_limited`を返し、**session stateを変更しない。`hello`／`boot`では拒否を
   最終結果として保存せず、通常commandでは最終拒否結果として保存する**。
   現在の`sid`を維持する`port_reopen`／`resync`は遷移候補ではない。
5. 上記をすべて通った場合にだけ遷移を確定し、履歴破棄とmotion停止を行う。
6. counterを更新する。

Schema検証（1）、duplicate照会（2）、state依存の整合検証（3）、上限判定（4）は
いずれも遷移確定（5）より前に行う。順序を入れ替えると、保持結果を返すべきretryを
拒否するか、拒否されるはずのmessageが拒否前に副作用を残す。

#### 制御messageの帯域確保

link単位のbudgetをすべて通常commandが消費すると、再接続に必要な`hello`／`boot`自身がrate limitされる。その状態では後続commandが`stale_session`で拒否され続け、**session確立と拒否が互いを維持する膠着**に陥る。

`hello`と`boot`のために、受理budgetの一部を予約するか、優先度を与える。予約分は通常commandが消費できない。予約割合は`PROTO-TBD-012`で扱う。

予約割合と受理上限はlinkの負荷管理parameterであり、protocolの負荷試験で決める。温度／電流試験では決まらない。`PROTO-TBD-012`で追跡する。

servoの秒あたり受理motion command数の値は[TBD台帳](../hardware/tbd-register.md)を正本とする（要件は[Servo Safety Limits](../hardware/servo-safety-limits.md)）。link全体のbudgetは、その値を下回ってはならない。

### 8.2 送出応答の流量制限

受信側の上限だけでは不十分である。すべての超過messageへ`busy`／`rate_limited`／`stale_session`を返すと、**1行の入力が1行の応答を強制する**。有効な行を高頻度で送り続けられた場合、拒否応答自体がlinkを占有し、`status`やeventの送出を枯渇させる。

同じことがduplicateへの応答でも起きる。手順8の照会は受理budgetもcooldownも消費しないため、処理済みの`(sid, id)`を送り続けられれば、保持結果が上限なく送出される。**拒否応答だけを絞っても、この経路が残れば枯渇は防げない。**

送信側にも次の上限を設ける。

- 単位時間あたりに送出する応答の総数に上限を設ける。初回応答と正規retryへの応答を
  優先するが、同じidentityへの応答を無制限に上限外へ置かない。
- **受理済みcommandへの最初のACK、完了event、fault event、およびsession確立message
  （`hello`／`boot`）の送出と、その最初の`status: ok`のACKは抑制しない。**送出順序で
  これらを最優先とし、必要な容量を予約する。物理動作を実行したあとに最初のACKを
  抑制すると、送信側はtimeoutして同じcommandをretryする。
- 保持ACKにはidentityごとの**正規retry quota**を設ける。通常commandは§9で許可する
  1回、`hello`は`PROTO-TBD-011`で定める同一identityの最大retry回数、`boot`は
  `PROTO-TBD-017`の同一identity最大retry回数をquotaとする。
- quotaが残るduplicateには、送出総数上限と通常のper-identity上限に優先する予約容量から
  保持ACKを返す。送達確認は無いため、wireへ渡した時点でquotaを一つ減らす。
  予約容量不足などでwireへ渡せなかった試行では減らさない。quotaを使い切った後の反復は抑制し、受信側のlocal
  `suppressed_responses`を増やす。
- `hello`／`boot`への`status: rejected`は、方向別保留tableのentryへ、初回送出機会と
  上記session messageの正規retry回数を合わせた有限の送出quotaを持たせる。tableへ
  受け付けたentryはquota内で専用budgetから個別に返す。table上限で受け付けなかった
  identityとquota超過分には応答しない。
- 抑制または喪失した場合、送信側は現在の`sid`のまま有限budget内で再送し、満了で
  `protocol_fault`として停止する（§3.1）。`sid`を選び直すのは明示的な
  `stale_session`を受けたときだけであり、ACKの不在は契機にならない。
- 要求identityを参照しない同一codeの連続した**非ACK拒否**は、受信側とcodeが同じ場合に限り、個別に返さず1件へ集約してよい。
- **ACK-required requestへの`status: rejected`は、`hello`／command／未知type／`boot`のいずれも集約しない。**ACKは`reply_to`を1つしか持たず、1件で複数の`(sid, id)`を終端できない。session確立messageは方向別保留tableと専用budget、その他は一般の送出上限で抑え、送出しなかった受信機会は受信側のlocal `suppressed_responses`で計数する。
- 同一`(sid, id)`へ**非ACKの**保持結果をreplayする回数には、**時間窓ごとの上限**を設ける。per-identity上限は§9の正規retry 1回を下回らない。応答の送出総数上限を優先し、いずれかの上限超過分は抑制して`suppressed_responses`を増やす。
- 予約容量は、保持中の各identityに残る正規retry quotaと、各方向で同じ時間窓に到着しうる
  正規retry数から算出する。保持件数、quota、時間窓をすべて有限にし、予約容量だけを
  無制限にしない。`boot`分は`PROTO-TBD-017`、`hello`分は`PROTO-TBD-011`の最大retry回数を
  使い、通常commandの1回分と混同しない。
- quota内のACKを優先する理由は、抑制がそのままduplicateを生むためである。一方、quotaを
  超えた反復は正規senderの契約外であり、応答し続けると一つのidentityで帯域を枯渇できる。
  正規retryにもACKが無ければ、通常commandは結果を**終端的に不明**として扱い、session
  messageは各有限recovery budgetの終了規則に従う。
- **非ACKの保持結果（完了eventのreplayなど）と拒否応答には、従来どおり上限を適用する。**超過分は抑制して`suppressed_responses`を増やす。
- 上限を超えたduplicateは応答を抑制するだけとし、**受理budget、遷移budget、cooldownのいずれも消費しない**。手順8の非破壊性、session stateを変えない性質、非idempotentな動作を再実行しない性質を変えない。
- ESP32が抑制した件数は`status`のcounter、Piが抑制した件数はPi側のlocal metricとlogで報告し、黙って捨てたことが分からない状態にしない。
- `status`と安全に関わるeventのために、送出帯域の一部を確保する。
- 応答の抑制によって、sensor処理、motion safety、watchdogの進行をblockしない。

上限値、集約window、duplicateへ非ACKの保持結果をreplayする時間窓と回数の上限、
**正規retry quota内の保持ACK replay予約容量**、ACK・完了event・fault event・`status`へ
確保する帯域の割合は`PROTO-TBD-012`で扱う。

なおserial linkには認証がない。物理accessを得た相手はPiと同等のcommandを送れる。**安全境界はprotocolではなくESP32側のhard limitで担保する**という前提を、実装で崩さない。

## 9. Retryとduplicate処理

Draft 2のpolicy:

- ACKが必要なcommandはtimeout後に1回retryする。
- retry後もACKが無ければ実行結果を**不明**として扱う。同じ非idempotent commandを新しい`id`で再実行せず、linkを安全側へ倒して診断を報告する。sessionが有効なら`get_status`で実stateを再取得してよい。
- `boot`はこの1回制限の対象外とする。session確立の唯一の経路であり、諦めると復旧できない。再送方針は§4.1に従う。
- `hello`／`boot`が明示的な`rate_limited`を受けた場合は、ACK timeoutではなく各節の
  retryable rejection規則に従い、cooldown後に同じ`(sid, id)`で再送する。
- 通常commandが明示的な`rate_limited`を受けた場合、そのrequestは最終的に拒否された
  ものとして扱う。同じ`(sid, id)`をretryせず、cooldown後に改めて要求する場合は
  新しい`id`を割り当てる。ACKが無い場合の1回retryとは区別する。
- `play_motion`が`busy`を受けた場合、同じ`(sid, id)`をretryしても、保存した`busy`のACKがreplayされるだけである。ACKが無い場合の1回retryとは区別する。改めて要求するときは新しい`id`を割り当てる。
- 同じ`(sid, id)`を再利用する。
- `id`が上限に達した送信側は、新しい`(sid, id)`を作らない（§3）。**未ACK messageの再送は同じ
  `(sid, id)`で行うため、上限到達後もこのretryは実行できる。**止まるのは新しい`(sid, id)`を要する送出だけである。
  停止時に未ACKで残るcommandの扱いは`PROTO-TBD-013`に従う。
- ESP32は直近に処理した`(sid, id)`とresultを保持する。
- Duplicateには、要求の`(sid, id)`を`(reply_sid, reply_to)`に保持したresultのreplay経路を使い、
  非idempotentな動作を再実行しない。実際の送出には§8.2の上限を適用する。
  **保持ACKは§8.2の正規retry quotaが残る間、予約容量から送出する。**通常commandの
  quotaは1回であり、そのretryにも無応答なら上の規則どおり不明として停止する。
  quotaを超える反復には応答せず、動作も再実行しない。
- **Duplicate判定は必ず`(sid, id)`の組で行う。`id`だけで判定してはならない。**
- duplicate履歴を破棄するのは、**異なる`sid`の`hello`／`boot`によるsession遷移を確定したときだけ**とする（§5.1）。破棄の対象は**現行session分だけ**であり、保持期間内のretired session分は残す。同一`sid`の`hello`／`boot`再送では破棄せず、保持したACKのreplay経路へ進む（§8.2の正規retry quota内で予約容量から送出する）。`sid`の変化を見ただけでも破棄しない。
- retired sessionからのmessageは`stale_session`で拒否し、履歴を破棄しない。

受け入れ前の`TBD`:

- ACK timeout
- 保持件数と期間
- ~~Integer wrapの処理~~（envelopeの`id`は§3で確定した。wrapさせず、上限で新しい`(sid, id)`を要する送出を止める。**残るのは`status.payload.protocol`のcounterの幅と飽和時の扱いである。**§3の型表はenvelope fieldだけを対象とし、§4.6もcounterの幅とoverflow時の動作を規定していない。連続運転では`id`と同じ桁で到達するため、「最終status field」を扱う`PROTO-TBD-006`の範囲とする）
- Duplicateが保持履歴より古い場合の動作
- ACKを必要とするmessage
- ~~`sid`の生成方法~~と衝突許容確率（生成方法はESP32側とPi側の両方を§13の`PROTO-TBD-011`の行で確定した。**残るのは衝突許容確率である。**）

状態設定commandはidempotentにする。Relativeまたは名前付きの物理motionにはduplicate suppressionが必要である。

`id`だけでduplicateを判定する実装は、送信側の再起動後に**新しいcommandを実行せず`ok`を返す**。この失敗はACKが正常に返るため、host側からは成功と区別できない。conformance fixtureで必ず検出する（§12）。

## 10. Reconnect

### 10.1 ESP32が再起動した場合

1. ESP32が**再起動**し、新しい`sid`で`boot`を送信する。
2. Piが`boot`の`sid`を新しいESP32 sessionとして記録し、旧sessionのID追跡を破棄する。
3. Piが`(reply_sid, reply_to)`にその`boot`の`(sid, id)`を写したACKを返す（§4.1）。
4. Piが`get_status`を送信する。
5. ESP32がACKと`status`を送信する。
6. Piが実際のdisplay／motion stateとdesired stateを比較する。
7. Piが安全な状態設定commandを送信する。
8. どちらも古いrelative motionを自動再実行しない。

**再起動したESP32はPiの`sid`を失っている。**手順4の`get_status`は§5.1の優先順位4で`stale_session`になる。そのためPiは、確立していたESP32 sessionから別の`sid`の`boot`で遷移を確定したら、processを終了してsupervisorに再起動させ、新しい`sid`の`startup`の`hello`から§10.2の手順に従う（§3の「protocolはその再起動の自動化を禁じない」。[#491の決定](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/491#issuecomment-5965360345)）。手順4〜8は、§10.2の手順6から行う。

serial linkが切れて繋がり直しただけで、ESP32 processが再起動していない場合はこの手順に入らない。`sid`を変えず、`boot`も送らない（§3）。Piは現在のESP32 sessionとduplicate履歴をそのまま保持する。link断を再起動と誤って扱うと、動作中のmotionを不要に停止し、retryを二重実行に変える。

### 10.2 Piが再起動した場合

1. Piがserial portを開き、新しい`sid`で`hello`を送信する（processの再起動なので`sid`を変える。link再接続だけの場合は`sid`を維持する。§3）。
2. ESP32が旧Pi sessionのcommand ID追跡とduplicate履歴を破棄し、旧`sid`をretired session集合へ移す。retired分は保持期間中は捨てない（§5.1）。
3. ESP32が実行中のrelative motionを安全に停止する。
4. ESP32がACKを返す。**新しいPi processはESP32の`sid`をまだ承認していないため、このACKを`hello`の結果として受理しない（§6）。これは異常ではない。**
5. ESP32が現在の`boot`を、同じ`(sid, id)`のまま再送する（§4.1の表、§5.1の手順5）。
6. PiがそのbootでESP32 sessionを承認し（§10.1の手順2）、§10.1の手順3〜8（`boot`へのACK、`get_status`、実stateとdesired stateの比較、安全な状態設定command、古いrelative motionを再実行しないこと）へ進む。

`hello`が失われた場合、ESP32は後続commandを`stale_session`で拒否する。Piは`stale_session`を受けたら`hello`から再開する。未知の`sid`を見ただけで切り替えてはならない（§5.1）。

### 10.3 通信断

物理linkの断とPiの停止を、ESP32はprotocol上区別できない。いずれの場合も、承認済みのサーボfail-safe動作へ移行する。検知方式（heartbeat sourceとloss timeout）は`PROTO-TBD-010`および[HW-TBD-017](../hardware/tbd-register.md)で確定する。断を検知した後に取る動作（fail-safe sequence）は[HW-TBD-018](../hardware/tbd-register.md)で確定する。**検知だけでは足りない。**検知できても取るべき動作が未定なら、断のあとサーボは制御されない状態で残る。

サーボ出力の有効化条件の正本は[Servo Safety Limits](../hardware/servo-safety-limits.md#サーボ出力を有効化してよい条件)であり、ここに挙げた条件はその一部である。Protocolは条件の全体を再掲しない。

## 11. Versioning

- `v`はwire protocolのmajor versionである。
- Backward-compatibleなoptional fieldの追加では`v`を変更しない。
- 必須fieldの削除、改名、意味またはtypeの変更には新しいmajor versionが必要である。
- 両側は未対応のmajor versionを明示的にrejectする。
- Firmwareとhostのrelease noteに対応protocol versionを記載する。

最初の実装は`v: 1`を使用するが、fixtureと両側のparserがconformance testに合格するまでschemaは`Draft`とする。

## 12. 必須fixtureとtest

次の共有fixture fileを作成する。

- 受け入れるすべてのmessage type
- 最小・最大の境界値
- すべてのbyte境界で分割したmessage
- 1回のreadに含まれる複数message
- CRLF入力
- Invalid UTF-8
- Invalid JSON
- Field不足
- 不正なfield type
- 未知のversion
- 未知のtype
- 最大値と同じ長さのline
- 最大値を1 byte超えるline
- Duplicate command
- 同じ`(sid, id)`によるretry

type固有payloadの値について、共有fixtureが固定するのは§8の手順7で受理・拒否する範囲である。手順7が持たない上限（§5.2の`transition_ms`、§5.4の`duration_ms`と、行数またはlayout処理量）は手順10の処理で適用する。

Session境界のfixtureは、遷移の有無で期待結果が逆になる。setupと期待値を分けて記述する。

| Fixture setup | 期待する結果 |
|---|---|
| 有効な`hello`で遷移した後、新`sid`で`id`が旧sessionと重複するcommand | 新規commandとして実行する |
| `hello`／`boot`を経ずに`sid`だけが変化したcommand | `stale_session`で拒否し、履歴を破棄しない |
| retired sessionの`sid`からのmessage | `stale_session`で拒否する |
| retired sessionで**以前処理済みだった**`(sid, id)` | retired `sid`との一致だけで`stale_session`として拒否する。以前の個別結果を保持・返却しない |
| 同一sessionでの`hello`再送 | 履歴を破棄せず、保持したACKのreplay経路へ進む。保持ACKは`PROTO-TBD-011`の正規retry quota内で§8.2の予約容量から送出する |
| 同一sessionでの`boot`再送 | Pi側のID追跡を破棄せず、保持したACKのreplay経路へ進む。保持ACKは`PROTO-TBD-017`の正規retry quota内で§8.2の予約容量から送出する |
| `hello`再送直後の非idempotent commandのretry | 二重実行しない |
| ACK必須の非idempotent commandがtimeoutした（`boot`以外） | 同一payload・同一`(sid, id)`で**1回だけ**再送する。2回目の再送を行わない（§9） |
| その1回の再送にもACKが無い | 結果を**終端的に不明**として扱い、そこで停止する。安全側へ倒して診断を報告する |
| 不明と判定した後に送信側が`get_status`を送る | 実stateの照会は行えるが、**その応答を根拠に自動再送しない**。新しい`(sid, id)`での自動再実行を発生させない |
| 不明と判定した非idempotent commandを、別の明示的な要求として再発行 | 新しい`(sid, id)`の新規commandとして扱う。retryではないため1回制限を引き継がない |
| 通常枠と予約枠を**どちらも**使い切った状態での`hello` | `rate_limited`で拒否し、session stateを変更しない |
| 未対応`v`の`hello` | `unsupported_version`で拒否し、履歴を破棄しない |
| payloadが不正な`hello`（`reason`が列挙外） | `invalid_payload`で拒否し、履歴を破棄しない。保留tableに空きがあれば受け付け、`(reply_sid, reply_to)`付きの`status: rejected`を少なくとも1回返す |
| `invalid_payload`／`unsupported_version`で拒否された`hello` | 送信側は**終端**として`hello`の送出を止め、`protocol_fault`で報告する。`sid`を選び直さず、motion commandも送らない（§5.1） |
| `rate_limited`で拒否された`hello` | 終端ではない。cooldown経過後に**同じ`(sid, id)`で**再送する。`sid`を選び直さない |
| `hello`／`boot`が飽和中に`rate_limited`で拒否され、同じ`(sid, id)`でcooldown後に再送 | 最初の拒否を最終結果としてreplayせず、手順9でbudgetを再評価する。上限内なら同じentryの未送出拒否ACKを取り消して受理し、`status: ok`を最終結果として保存する。古い`rate_limited`を後から送らない |
| `play_motion`が`busy`で拒否された後に、占有が解けてから同じ`(sid, id)`を再送 | 占有を再評価せず、保存した`busy`のACKをreplayする。motionを開始しない。改めて要求する場合は新しい`id`を割り当てる |
| 通常commandが`rate_limited`で拒否された後に同じ`(sid, id)`を再送 | 最終の拒否結果をreplayし、commandを実行しない。cooldown後に再要求する場合は新しい`id`を割り当てる |
| 保留済み`hello`の拒否ACKが抑制または喪失した | 送信側は`sid`を選び直さず、同じ`(sid, id)`で有限budget内に再送する。受信側は保留tableから拒否理由を返す。budget満了で`protocol_fault`として停止する |
| ESP32側の保留tableが満杯のときに新しいidentityの不正`hello`を受信 | 新規entryを受け付けず応答しない。`suppressed_responses`を増やす。送信側は有限budget満了で停止し、`sid`を選び直さない |
| 保留tableへ受け付けた同一`(sid, id)`の不正な`hello`を反復 | 初回送出機会と`PROTO-TBD-011`の最大retry回数を合わせたquota内は拒否ACKを返す。quota超過分は抑制して`suppressed_responses`を増やす |
| 異なる`id`の不正な`hello`を送り続ける | ESP32が所有するPi→ESP32方向の保留table上限で新規identityの受け付けを止め、`suppressed_responses`を増やす。Pi側の`boot` tableへ枠を借りない |
| 不正な`hello`と`boot`を両方向で交互に送り続ける | 各受信側が方向別の件数上限と送出budgetを独立に強制し、保持entryの合計が`PROTO-TBD-012`で定める二つの上限の和を超えない。どちらかの未使用枠で他方向の超過を受理しない |
| `rate_limited`で拒否された`hello`をretry budgetまで再送 | budget満了後は終端として`protocol_fault`で報告する。cooldown経過を理由に無期限へ再送しない |
| `sid`または`id`を復元できない`hello` | 相関ACKを構成せず`parse_errors`を増やす。送信側は§3.1の有限budgetで送出を止め、`protocol_fault`で報告し、sessionを確立しないままmotion commandを送らない |
| `sid`を変えた`hello`の連続送信 | 遷移上限とcooldownにより`rate_limited`で拒否される |
| 通常枠だけを使い切り、予約枠が残っている状態での`hello` | 予約分により受理される |
| 受理上限に達した状態での処理済みcommandの正規retry | `rate_limited`にせず保持結果のreplay経路へ進む。保持ACKは残る正規retry quota内で§8.2の予約容量から送出し、非ACKの保持結果は§8.2の上限に従う |
| 遷移cooldown中の同一`(sid, id)`の`hello`正規retry | cooldownを消費せず保持ACKのreplay経路へ進む。保持ACKは残る`hello` retry quota内で§8.2の予約容量から送出する |
| 現在のcommandと`reply_to`は同じだが、`reply_sid`が旧sessionのACK | 現在のcommandのACKとして受理せず、現在のcommandは正しいACKを待つかtimeoutする |
| `reply_sid`と`reply_to`が現在の未完了commandに一致し、envelopeの`sid`も現在の相手sessionであるACK | 対応するcommandのACKとして受理する |
| retiredな`sid`かつ未知typeのmessage | `unknown_type`で拒否する（手順7が先）。`stale_sessions`は増やさず`unknown_types`を増やす |
| 新しい`sid`がretired sessionと衝突した`hello`／`boot` | `stale_session`で拒否する。送信側は新しい`sid`を選び直し、`id`を初期値へ戻して再送する。同じ`sid`で再送しない |
| `hello`への`stale_session`が送出上限で抑制されるか喪失する | 送信側は同じ`(sid, id)`で再送し、受信側は保存された`stale_session`を保留tableから返す。**明示的に`stale_session`を受信してから**`sid`を選び直す。無応答のままなら選び直さず、budget満了で停止する |
| 処理済みの`reason: startup`の`hello`のACKだけが失われ、送信側が現在の`sid`と同一`(sid, id)`で正規retry | `reason`／`sid`の不整合判定より先にduplicateを照会し、残るquota内で保持ACKを§8.2の予約容量から返す。2回目の遷移、duplicate履歴の再破棄、motion停止は起きない |
| `sid`選び直しが上限に達した状態 | `protocol_fault`で報告し、session確立messageの自動送出を停止する。運用者の明示的なsession resetまたはprocess再起動まで再開せず、motion commandを送らない |
| 送信側の`id`が上限に達した状態 | 新しい`(sid, id)`を要する送出を止め、**予約しておいた上限値の`id`で`protocol_fault`をちょうど1件**報告する。**wrapさせず、`sid`も選び直さない。**未ACK messageの再送は同じ`(sid, id)`で継続してよい。復帰はprocess再起動または運用者の明示的なsession resetによる（§3、§3.1） |
| 上限値の`id`が通常のmessageへ払い出された状態 | 送信側の採番が直列化されていない実装の誤りである。終端報告に使う`id`が残らない。§3の予約規則で防ぐ |
| 保持件数の上限に達するまでsession遷移を繰り返した状態での、保持期間内の旧`sid`からの遅延message | `stale_session`で拒否する。保持期間の満了前に追い出さない |
| 保持期間内に上限を超える速度でsession遷移を要求 | `rate_limited`で拒否する。retired sessionを追い出して枠を空けない |
| retired保持期間**内**に届いた旧sessionからの遅延message | `stale_session`で拒否する。保持期間は遅延messageの最大生存時間＋再送windowを下回らないため、この期間を過ぎた遅延messageは前提上存在しない |
| Piが受信した`boot`／ESP32が受信した`hello`（方向が逆） | `unknown_type`で拒否する。duplicate照会もsession遷移も行わず、duplicate履歴を破棄しない |
| `reason`が`port_reopen`／`resync`で`sid`が現在と同じ、未処理の`hello` | 通常の受理上限内なら受理し、`status: ok`のACKを最終結果として保存する。session遷移budgetとcooldownを消費せず、duplicate履歴の破棄とmotion停止を行わない |
| 現在の`sid`で未処理の新しい`id`を持つ`boot` | `invalid_payload`のACKで拒否し、最終の拒否結果を保存する。session state、duplicate履歴、motionを変更しない。正規の`boot`再送は同じ`(sid, id)`なのでこのcaseには入らない |
| 最初の`boot`がPiへ届かず、ESP32が同一`(sid, id)`で再送 | Piは未処理のため、**この再送で1回だけsession遷移を確定**し、旧ESP32 sessionのID追跡を破棄してACKを返す |
| Piが`boot`を処理した後にACKが失われ、ESP32が同一`(sid, id)`で正規retry | **2回目の遷移を行わず**、残る`boot` retry quota内で§8.2の予約容量から保持したACKを返す |
| `boot`再送が通常回数に達した状態 | 直ちには止めず、recovery間隔まで延ばして有限のrecovery budget内で継続する |
| `boot`が無応答のままrecovery budgetに達した状態 | 送出を止め、サーボ出力を有効にせず`protocol_fault`を報告し、motion commandを`stale_session`で拒否する。有効な`hello`を受信したら**同じ`(sid, id)`のまま**有限budgetを再生成する。**`sid`は選び直さない**（§3、§4.1） |
| 停止後に同一Pi sessionから`hello`を反復 | budgetの再生成は**1つのPi sessionにつき1回**まで。2通目以降では再生成せず、`boot`の送出も再開しない |
| `rate_limited`で拒否された`boot` | 終端ではない。cooldown経過後に同じ`(sid, id)`で再送し、`PROTO-TBD-017`の有限budget内に収める。使い切ったら`protocol_fault`で報告して停止する。停止の後は§4.1の「`hello`による再開」に従う |
| 同一`(sid, id)`の`boot`が最大再送回数まで再送され、そのつど保持ACKを要求する | `PROTO-TBD-017`のquota内は予約容量から返す。quotaを超える反復は抑制し、Pi側のlocal `suppressed_responses`を増やす |
| `reason`が`port_reopen`／`resync`の`hello`が無応答 | `sid`を選び直さず、同じ`(sid, id)`で有限budget内に再送する。使い切ったら`protocol_fault`で報告する。`reason`と`sid`が矛盾する`hello`を作らない |
| `port_reopen`／`resync`のbudgetが満了した後 | `reason`を`startup`へ自動で切り替えない。`sid`を保ったまま停止状態に留まる。`startup`での再開はprocess再起動または運用者の明示的なsession reset指示に限る（§3.1） |
| 停止状態でPiが`resync`の`hello`または通常のcommandを送る | `sid`を変えず、duplicate履歴も破棄しない。`resync`はstate再取得の要求であってsession resetではない（§7）。新しいESP32 sessionが要るならprocess再起動か§3.1の衝突回復による |
| 不正payloadの`boot` | Piは`status: rejected`のACKを返す。ESP32は再送を終了し`protocol_fault`で報告する |
| `sid`または`id`を復元できない`boot` | Piは`parse_errors`を増やして応答しない。ESP32は有限のrecovery budgetで再送を止め、サーボ出力を有効にせず`protocol_fault`で報告する |
| 異なる`id`の不正な`boot`が連続 | 拒否ACKは集約せず、Pi側の専用budgetの範囲で個別に返す。budget超過分は応答せずPi側のlocal `suppressed_responses`を増やす。Pi→ESP32方向のcommand／session確立messageとESP32側の受信処理を保護する |
| budgetを使い切った状態での同一`(sid, id)`の不正`boot`再送 | **保留entryがTTL内である限り**、budget回復後に少なくとも1回は拒否ACKを返す。TTL満了後は下の規則どおり応答義務を終える |
| 拒否budgetを使い切った状態で、異なる`id`の不正な`boot`を送り続ける | Piが所有するESP32→Pi方向の保留table上限で新規identityの受け付けを止め、`suppressed_responses`を増やす。保留件数が無制限に増えない |
| 保留entryのTTL満了 | 最悪送出待ち時間の範囲で少なくとも1回の送出機会を与えた後にentryを破棄し、その`(sid, id)`への応答義務を終える。送信側は`PROTO-TBD-017`のbudget満了で再送を止める |
| 未対応`v`の`boot` | 同上（`unsupported_version`）。無応答で放置しない |
| 処理済みの同一`(sid, id)`へ**非ACK**の保持結果を上限より多く反復 | §9の正規retry分は返し、同じ時間窓の超過分は抑制して`suppressed_responses`を増やす |
| 処理済みの同一`(sid, id)`へ正規retry quotaを超えて保持ACKを要求 | quota超過分を抑制して受信側のlocal `suppressed_responses`を増やす。動作とsession遷移は再実行しない |
| `hello`／`boot`の保持ACK replayが通常の時間窓上限に達した状態で、quota内の正規retry | 予約容量から保持ACKを返す。通常上限の超過だけを理由にquota内応答を抑制しない |
| 応答の送出総数上限に達した状態での処理済みcommandの正規retry | 動作を再実行せず、残るquota内で**保持ACKを予約容量から返す**。quota超過分と非ACKの保持結果は抑制し、その分を`suppressed_responses`へ計上する |
| 保持ACKを返せないまま送信側が1回のretryを終えた場合 | 送信側は結果を終端的に不明として扱い、安全側へ倒して診断を報告する。**この状態を上限の運用で作らない**ことが上の予約容量の目的である |

`sid`は乱数を含みうるため、fixtureでも「古い`sid`」ではなく「retiredまたは未承認の`sid`」として記述する。値の大小に新旧の意味はない。

- 拒否応答が連続する状況での`status`送出
- 受理上限を超える連続command
- Reconnectとstatus同期

環境が許す範囲で、hostとfirmwareの両実装が同じfixtureを使用しなければならない。

### 12.1 fixtureの所在

fixture fileは次にある。

```text
crates/deskcat-core/tests/fixtures/
```

形式と追加規則はそのdirectoryのREADMEを参照する。**期待値をRust側のtest codeへ埋め込まず、
言語に依存しないJSON fileとして持つ。**[#915](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/915)が固定URLで指す元のmonorepo構成の決定（Protocolの所有の節）が
「コードを共有するかどうかにかかわらず、両側が共通JSON fixtureとprotocol conformance testに
合格しなければならない」と定めているためである。同じdirectoryをfirmware側からpath参照するか
複製するかは、同じIssueのcrate共有方針の決定に従う。

上の一覧と表は5つの群に分かれる。**共有fixtureとして持つのはSchema、Framing／parse、Duplicate replayの3群である。**
Session判定とBudgetと応答の2群は、下の理由で共有fixtureにせず、どこで確かめるかを表に書く。

| 群 | 対象 | 状態 |
|---|---|---|
| Schema | envelope、type固有payload、上限の境界、未知version／type | **共有fixture、作成済み**（#9。`set_expression`、`show_text`、`head_touched`、`tapped`、`lifted`、`environment`は#527。`shaken`は#685。`play_motion`は#19。envelopeの整数の最小値は[#999](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/999)） |
| Framing／parse | 分割受信、CRLF、invalid UTF-8／JSON、line長境界 | **共有fixture、作成済み。**line長境界・CRLF・invalid JSONは#9、byte単位の分割受信とinvalid UTF-8は#10 |
| Duplicate replay | 同一`(sid, id)`のretry、保持結果の返却、保持件数・保持期間で失われた結果、session遷移での破棄 | **共有fixture、作成済み**（[#999](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/999)。`duplicate.json`）。固定するのは`deskcat_core::protocol::DuplicateHistory`の判定である。保持件数と保持期間はcaseごとにfixtureが持ち、`PROTO-TBD-005`の値を先取りしない。非idempotent動作の二重実行防止のうち、motionを二度始めない層（`deskcat_core::safety::MotionDedup`）は`crates/deskcat-core/tests/safety_dedup.rs`が確かめる |
| Session判定 | 遷移の成否、`stale_session`、retired session、`hello`／`boot`再送、`sid`衝突時の選び直し、retired保持期間、方向が逆のsession確立messageの拒否 | **共有fixtureにしない。各側のtestが持つ。**Pi側は`apps/deskcatd/src/serial/peer.rs`と`apps/deskcatd/src/serial/ids.rs`のunit test、`apps/deskcatd/tests/serial_simulator.rs`、`apps/deskcatd/tests/daemon.rs`。**ESP32側（`firmware/esp32/src/protocol.rs`の`PiSession`、`firmware/esp32/src/boot_session.rs`の`BootSession`）にはtestが無い**（firmware crateはhostで動かせない。`firmware/esp32/README.md`） |
| Budgetと応答 | 受理上限、遷移budget／cooldown、予約枠、送出上限、ACKの優先 | **値が決まるまで作らない。**値は`PROTO-TBD-011`／`012`／`017`（§13）で未確定である |

**Session判定を共有fixtureにしない理由。**この群はsession間にまたがる受信側のstateを要る。Duplicate replayと違い、
PiとESP32が同じ実装を共有していない（Pi側は`apps/deskcatd`の`PeerSession`、ESP32側は`PiSession`と`BootSession`）。
共有fixtureは両側が同じfileを読んで合格することを求めるが、両側で同じ形のstateを駆動する入口が無いため、1つのfileを両側で走らせる形を作れない。

**Budgetと応答を作らない理由。**期待する結果がparameterの数値で決まり、その数値が未確定である。値が決まった時点で、
共有fixtureにするか各側のtestにするかを決める。

したがって**この節はまだ「両側が検証済み」の根拠にならない。**現時点で確定したのは、共有fixtureの3群について、
**host workspaceのRust実装**が合格することである。#10が実装した受信器と`DuplicateHistory`はfirmwareからもpath dependencyで使うが
（[#915](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/915)）、根拠はcross compileが通ることまでであり、
**実機上でのfixture実行はまだ行っていない。**`v: 1`が確定版を意味するのは、共有fixtureの3群に両側のparserが合格し、
Session判定を両側のtestが確かめ、Budgetと応答の群を値の確定後に作って合格した時点である（[§11](#11-versioning)）。

作成作業は[初期Issue](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/bfab51efa86da977e2a355c9345aea9dd6f5da66/docs/backlog/initial-issues.md)の#9が着手し、Framing／parse群は#10が完了させた。
`PROTO-TBD-016`はprotocol側の未決事項としての追跡であり、
実施Issueを別に立てるものではない。

## 13. 未決定事項

| ID | 判断 | 必要な根拠 |
|---|---|---|
| PROTO-TBD-001 | 最終baud | Pi／ESP32のthroughput・安定性test。[HW-TBD-014](../hardware/tbd-register.md)と対で確定する。値はProtocol側、実機transport testの実施責任はhardware台帳 |
| PROTO-TBD-002 | 最終最大line byte数、および**overflow時にidentity復元のため保持するprefixのbyte数**（`v`、`type`、`sid`、`id`を含みうる大きさ。行長上限より十分小さいこと） | Worst-caseの上限付きpayloadとmemory test。[HW-TBD-014](../hardware/tbd-register.md)と対で確定する。値はProtocol側、実機transport testの実施責任はhardware台帳 |
| PROTO-TBD-003 | ~~Integer width~~（§3で確定。`v`=`u16`、`sid`／`id`=`u32`、`ts_ms`=`u64`）と、~~送信側が`id`の上限に達したときの動作~~（§3で確定。wrapさせず、上限で新しい`(sid, id)`を要する送出を止め`protocol_fault`で報告する。復帰は§3.1の停止状態と同じ経路、すなわちprocessの再起動または運用者の明示的なsession resetに限り、`sid`変更の契機を増やさない） | **解決済み。**受信側の判定規則、`hello`の`reason`の値集合、error code、counterのいずれも増やしておらず、§12の未作成fixture群も増やさない。到達時間の見積りは`PROTO-TBD-001`と`PROTO-TBD-012`に依存するが、**動作の定義はそれらの数値に依存しない。**`status`のcounterの幅と飽和時の扱いは`PROTO-TBD-006`が引き取る |
| PROTO-TBD-004 | ACK timeout | 測定latencyとrecovery test |
| PROTO-TBD-005 | **現在のsession**のduplicate履歴の保持期間とretry window、および**保持件数の上限と超過時の動作**。期間の下限は遅延messageの最大生存時間＋再送windowを下回らない。件数上限は受理budget（§8.2）と保持する結果の最大sizeから導出する。上限超過時は最も古いentryをevictしてよいが、evictしたentryへの再送は新規commandとして実行しない（`duplicate_expired`で拒否する。§9参照）。`PROTO-TBD-011`のretired session保持期間から導出しない（目的の異なる別モデル。§5.1） | Memory予算とretry window。[HW-TBD-020](../hardware/tbd-register.md)と対で確定する。サーボ出力の有効化条件に含まれる |
| PROTO-TBD-006 | 最終status field | 診断要件とencode size test |
| PROTO-TBD-007 | Textとchoiceの制限。**`text`：実機の窓（[EXP-046](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-046-mem-probe-23のbuildへshow_textの最悪入力を送りackと描画時間とheapとstackを取りキー無しのcloud-speechの起動を観察した)）で、最悪入力の拒否と受理、描画時間、heapとstackを計測した（§5.4）。上限値（20字、884 byte、30000 ms）の妥当性は判定しておらず、行は未解決のままである。`choice`：未着手。EXP-046は扱っていない** | `text`：行数・改行・layout処理量の上限（LCD layout）、製品build（撫で付き）での絶対のメモリの余裕の測定、link確立と最悪入力によるheapとstackの下がりの切り分け、上限値の判定。`choice`：LCD layoutとmemory測定 |
| PROTO-TBD-008 | Motion名と範囲（`play_motion`の`speed`と`repeat`の上限を含む） | Servo calibrationと動作設計。**`speed`と`repeat`の上限は、catalogが空でなくなる（motionを受理し始める）前に決める**（§5.3の有効化の条件。[Servo Safety Limits](../hardware/servo-safety-limits.md)の有効化条件の一覧には、まだ載せていない） |
| PROTO-TBD-009 | Touch strengthの意味 | **touch controllerは`XPT2046`と確定した**（2026-08-13の現物確認。[HW-TBD-003](../hardware/tbd-register.md)はclose）。残るのは同ICのdatasheetでの意味づけと実験である |
| PROTO-TBD-010 | Heartbeat方式とlink-loss判定 | **案あり（§5.7。未確定）:** 現在のPi sessionのdecodeできたframeすべてを生きている印とし、Piはほかに送るものが無い間`ping`を送る。間隔とloss timeoutを決め、見張りは`boot`の確立から始める（§5.7。根拠はEXP-066）。方式は案のままである。測定latencyとfail-safe試験。[HW-TBD-017](../hardware/tbd-register.md)と対で確定する。**サーボ出力の有効化条件に含まれる**（[servo-safety-limits](../hardware/servo-safety-limits.md#サーボ出力を有効化してよい条件)） |
| PROTO-TBD-011 | ~~`sid`の生成方法~~（ESP32側は[#446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)のPR Aで確定。NVSの不揮発counterを使う。詳細は`firmware/esp32/src/main.rs`の`generate_sid`のdoc。Pi側は[#491の決定](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/491#issuecomment-5965350355)で確定。processの起動ごとにOSの乱数（`/dev/urandom`の4 byte）から選ぶ。実装は`apps/deskcatd/src/sid.rs`の`sid_from_os`（#491の段階2b-iで実装済み。Pi実機では未確認））、`sid`の**衝突許容確率**（未確定。ESP32側の実装が衝突しうる経路は`generate_sid`のdoc「衝突許容確率」節。回復は§3.1の`stale_session`経路に委ね、`#446`のPR Bで実装する）、**retired session**の保持件数と期間（下限は遅延messageの最大生存時間＋再送window。期間は`T_retention`と時間単位を一組で記録する。保持件数は`PROTO-TBD-012`の`N_transition`回／`T_window`から`N_transition × ceil(T_retention / T_window)`件以上とし、端数windowを切り上げる。retired `sid`を`stale_session`で遮蔽するためのものであり、`PROTO-TBD-005`とは目的が異なる）、`stale_session`受信による`sid`選び直し回数の上限、`hello`無応答時のrecovery budgetと同一identityの最大retry回数（`boot`のrecovery再開は`sid`を選び直さない。§4.1） | 再起動試験とRust実装の検討。[HW-TBD-020](../hardware/tbd-register.md)と対で確定する。**サーボ出力の有効化条件に含まれる**（残る項目がある限り、この行はgateを開けない） |
| PROTO-TBD-012 | 単位時間あたりの受理上限、応答の送出上限と集約window、**`boot`への拒否ACK専用budget**、**`hello`への拒否ACK専用budget**、**受信側が所有する方向別応答保留table**（ESP32所有のPi→ESP32 `hello` tableと、Pi所有のESP32→Pi `boot` table）の件数上限・TTL・公平性規則、二つの件数上限の和として定義するlink全体の静的上限（entry keyは`(sender_role, sid, id)`。方向間で未使用枠を貸し出さない。TTLは最悪送出待ち時間以上。`rate_limited`は最終結果としてreplayしない）、各保留entryの初回送出機会とsession messageの最大retry回数を合わせた有限送出quota、**`rate_limited`で拒否された`hello`のretry budget**、duplicateへ非ACKの保持結果をreplayする時間窓と回数の上限、**正規retry quota内の保持ACK replay予約容量**（送出総数上限と通常のper-identity上限に優先。通常commandは1回、`hello`は`PROTO-TBD-011`、`boot`は`PROTO-TBD-017`の最大retry回数を使い、各identityの残quotaと同一windowの最大retry到着数から有限容量を算出する）、`hello`／`boot`の受理予約枠割合、session遷移の上限（任意の連続`T_window`あたり`N_transition`回。数値と時間単位を一組で記録し、固定window境界で上限を迂回できない方式にしてPROTO-TBD-011の保持件数式へ渡す）、cooldown、ACK・完了event・fault event・`status`用に確保する帯域 | protocolの負荷試験（throughput、応答遅延、buffer占有、枯渇の有無）。これらはlinkの負荷管理parameterであり、温度／電流試験では決まらない。[HW-TBD-020](../hardware/tbd-register.md)のservoの秒あたり受理command数と対で確定する。その値はhardware台帳が正本であり、ここではlink全体のbudgetへ組み込む条件だけを扱う。**サーボ出力の有効化条件に含まれる**（[servo-safety-limits](../hardware/servo-safety-limits.md#サーボ出力を有効化してよい条件)） |
| PROTO-TBD-013 | Stale commandの拒否条件（command age、session遷移後の未ACK commandの扱い） | Reconnect試験とfail-safe試験。[HW-TBD-018](../hardware/tbd-register.md)の通信断時fail-safe／reconnect条件、および[HW-TBD-020](../hardware/tbd-register.md)のCommand timeout fieldと対で確定する。Command timeoutの実測値はhardware側、stale commandの拒否条件はProtocol側を正とする。**サーボ出力の有効化条件に含まれる**（[servo-safety-limits](../hardware/servo-safety-limits.md#サーボ出力を有効化してよい条件)） |
| PROTO-TBD-014 | 実行時安全制限の超過を報告するfault eventの名前とpayload schema。拘束／過負荷、最大連続動作時間の超過、duty cycle上限の超過を、payload fieldまたはcodeで**区別できる**こと | [Servo Safety Limits](../hardware/servo-safety-limits.md#拘束stallと過負荷)の検知手段確定後。[HW-TBD-020](../hardware/tbd-register.md)と対で確定する。**サーボ出力の有効化条件に含まれる**（[servo-safety-limits](../hardware/servo-safety-limits.md#サーボ出力を有効化してよい条件)） |
| PROTO-TBD-015 | Draft schema revisionの表明方法（envelope fieldかout-of-band照合か） | Draft間の相互接続が必要になった時点。fixture一致で足りるなら追加しない |
| PROTO-TBD-016 | §12のconformance fixtureの実体作成と配置。**schema群とframing／parse群は`crates/deskcat-core/tests/fixtures/`へ配置済み**（schema群と行長境界・CRLF・invalid JSONは[#9](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/9)、byte単位の分割受信とinvalid UTF-8は[#10](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/10)）。duplicate replay群も同じ場所へ配置済み（[#999](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/999)）。session判定群は共有fixtureにせず各側のtestが持ち、budgetと応答の群は値の確定まで作らない（§12.1）。残るのはESP32側のsession判定のtestと、実機上でのfirmware側の合格確認 | ESP32側のsession判定はfirmware crateがhostで動かず、testが無い。firmware側はhost workspaceのRust実装をpath dependencyで再利用しており（[#915](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/915)）、cross compileまでは確認済みで実機実行は[#6](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/6)を待つ。budget群は`PROTO-TBD-011`／`012`／`017`の確定を待つ |
| PROTO-TBD-017 | `boot`再送契約のparameter（初期間隔、backoff係数、通常再送の回数、recovery間隔、**無応答時に送出を止めるまでの有限recovery budget**、**同一`(sid, id)`の最大再送回数**、**`rate_limited`で拒否されたときのcooldown後再送を含む上限**）。recovery budgetの総待ち時間は`PROTO-TBD-012`の拒否ACK最悪送出待ち時間以上とする。終了条件そのものは§4.1で確定済み | 起動時のlink確立latency測定とreconnect試験 |
| PROTO-TBD-018 | **`protocol_fault`のwire表現**（message type名とpayload schema）。本文は終端報告を`protocol_fault`で行うと複数箇所で定めているが、**`deskcat_core::protocol`の`Message`にそれを表す variant が無く、現状の実装では符号化できない。**`PROTO-TBD-014`は実行時安全制限のfault eventであり、**これとは別物である**（畳まないこと） | 終端報告を実装する時点で確定する。**§3の`id`枯渇の終端報告は、予約した上限値の`id`でちょうど1件送ると定めているため、payloadに`id`と枯渇の区別を持たせるかを併せて決める。**wire formatの追加になるため、§11のversion規則に従う |

## Revision履歴

| 日付 | Version | 変更 |
|---|---|---|
| 2026-07-27 | Draft 1 | 引継ぎprotocolを統合し、検証・recovery要件を追加 |
| 2026-07-28 | Draft 2 | Envelopeへ`sid`を追加。`hello`、`rate_limited`、`stale_session`を追加。Piの再起動でduplicate判定が誤るcaseを修正し、流量制限とlink-loss検知の未決事項を登録 |
| 2026-07-31 | Draft 2 review | ACKと完了eventへ`reply_sid`を追加し、要求送信側の再起動後に旧sessionの応答を誤認するcaseを修正 |
| 2026-08-10 | Draft 2 fixture | §3のinteger widthを確定し、§7へ単一lineの検証で決まるcodeの対応付けを追加（分類と送出の判断を分ける）。§12.1をschema群のfixture作成済みの状態へ更新。wire formatは変更していない |
| 2026-08-15 | Draft 2 sync | [PR #122](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/122)。`PROTO-TBD-009`の解決方法が`正確なtouch controllerと実験`のままだったため、**touch controllerが`XPT2046`と確定した**ことを反映した（[HW-TBD-003](../hardware/tbd-register.md)はclose）。**protocolの仕様は変えていない。**残る作業は同ICのdatasheetでのtouch strengthの意味づけと実験である |
| 2026-08-15 | Draft 2 framing | [Issue #10](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/10)。§12.1のFraming／parse群を**作成済み**へ更新した。byte単位の分割受信とinvalid UTF-8のfixtureが揃い、host workspaceのRust実装が合格する。firmwareは同じ実装をpath dependencyで使う（[#915](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/915)）が、**実機上でのfixture実行は未実施**である。**wire formatは変更していない。** |
| 2026-08-16 | Draft 2 counters | [Issue #132](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/132)。§4.6の`protocol` counterへ`hardware_unavailable`と`duplicate_expired`を追加し、§7の全error codeがcounterへ対応する状態にした。**これは`status`のwire format変更である。**過去のentryと違い「変更していない」ではない。`status.payload.protocol`に必須fieldが2本増え、旧schemaの`status`は新schemaで`invalid_payload`になる。**Draft schemaは互換性の対象外であり**（下の「Draft schemaの互換性」）、互換の根拠はconformance fixtureの一致であるため`v`は上げない。**`status`を送出する実装はまだ存在しない**（firmwareはcross compileまでで、`src/main.rs`はprotocol crateを呼び出していない）。counterの発火条件と保持parameterは`PROTO-TBD-005`／`PROTO-TBD-006`のままであり、確定させていない |
| 2026-08-17 | Draft 2 id exhaustion | [Issue #141](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/141)。`PROTO-TBD-003`の残り（送信側が`id`の上限に達したときの動作）を確定した。**wrapさせず、上限で新しい`(sid, id)`を要する送出を止め`protocol_fault`で報告する。**復帰は§3.1が既に定めた停止状態の経路（processの再起動、運用者の明示的なsession reset）に限り、**`sid`変更の契機を増やさない。**wrapを退けたのは、`(sid, id)`の一意性が失われ、§9が挙げる「`id`だけで判定する実装」と同型の失敗を送信側から作り込むためである。`id`枯渇でsessionを張り直す案は退けた。新しい`sid`の`hello`には`reason: startup`が要り（§5.1）、その意味は「Piのprocessを起動した」であって、再起動していないprocessが名乗ると§11の「必須fieldの意味の変更」に当たる。`boot`には`reason`に当たるfieldが無く、同じ問題を`reset_reason`で抱える。**wire formatは変更していない。**envelope field、`hello`の`reason`の値集合、error code、counterのいずれも増やしていない。§5.1のsession遷移契機も増やしていない。`status`のcounterの幅と飽和時の扱いは`PROTO-TBD-006`へ移した。あわせて[PR #142](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/142)のreview指摘により、終端報告用の`id`の予約を採番の直列化として明示し、既存語だった「運用者の明示的なsession reset」の定義を§3.1へ置いた。**どちらも受信側の判定規則を増やしていない** |
| 2026-08-18 | Draft 2 recovery sync | [PR #146](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/146)のreview指摘。**§4.1の`boot`再送が枯渇した場合の復帰を「processの再起動が要る」としており、§3.1と§12のfixture表の「process再起動または運用者の明示的なsession reset」と食い違っていた。**狭い側だけが§4.1にあり、hostとfirmwareが違う復帰条件を実装しうる。**§3.1とfixture表へ揃えた。**`sid`選び直し上限の行も同じ文言であり、id枯渇だけを狭くする根拠は無い。**あわせて`PROTO-TBD-018`を新設し、`protocol_fault`のwire表現が未定義であることを登録した。**本文は終端報告を`protocol_fault`で行うと定めるが、`Message`に対応するvariantが無く符号化できない。**`PROTO-TBD-014`は実行時安全制限のfault eventであって別物であり、そこへ畳んでいない。****wire formatは変更していない。規則の追加も数値の変更もしていない** |
| 2026-08-18 | Draft 2 sid paths | [PR #146](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/146)のreview指摘。**§3が「`sid`が変わるのはprocessの再起動と衝突検知による選び直しのときだけである」と言い切っていたが、§3.1が定める`運用者の明示的なsession reset`の(2)は、processを動かしたまま新しい`sid`を選ぶ。**言い切りに当てはまらない経路が存在し、hostとfirmwareが違う実装をしうる。§3を3経路（process再起動／衝突検知による選び直し／運用者の明示的なsession reset）へ揃え、**§3.1が禁じているのは枯渇を理由にした自動の切り替えであって外部操作の経路ではない**ことを明記した。**wire formatは変更していない。規則を増やしてもいない**（既に§3.1にある経路を§3の一覧へ入れただけである） |
| 2026-09-22 | Draft 2 uart0 exception | [Issue #446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)。ESP32のUART0がdebug logとPi–ESP32 protocol channelを兼ねる（USB-UARTブリッジが両方を同じ物理lineへ内部接続する）ことに対応するため、§2へ2つの既知の例外を追記した。**`silence_logging`（`firmware/esp32/src/console.rs`）の呼び出しが完了するまでに生じる起動時出力**（ESP32のROM／2nd-stage bootloader出力、ESP-IDF自身の起動log）と、**panic handlerの出力（ESP-IDFの経路が`esp_log`を通すかどうか未確認）**の2つである。firmware側はbuild時のfeature（`pi-protocol-mode`）で、debug logとprotocol streamを同時に出さない設計にした（同fileのdoc参照）。**§2の主規則（自由形式logでJSON lineを分断してはならない）自体は変更していない。**wire formatも§3の数値・規則も変更していない |
| 2026-09-25 | Draft 2 esp32 sid | [Issue #446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)のPR A。`PROTO-TBD-011`のうち`sid`の生成方法をESP32側だけ確定した（§13参照。**Pi側は未確定のまま残る。衝突許容確率も未確定のまま残る**）。理由と制約は`firmware/esp32/src/main.rs`の`generate_sid`のdoc comment（**ここへ再掲しない**）。**wire formatは変更していない。**envelope field、integer width、error code、counterのいずれも増やしていない。`sid`の値の選び方という送信側の実装であり、受信側の判定規則（§3.1、§5.1）は変えていない |
| 2026-09-25 | Draft 2 esp32 boot retry | [Issue #446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)のPR B。§4.1の`boot`受理確認・再送の終了条件の表をESP32側（`firmware/esp32/src/boot_session.rs`）へ実装した。`stale_session`受信時の`sid`選び直しも実装した（§3.1）。再送間隔・backoff係数・通常再送の回数・recovery間隔・recovery budget（`PROTO-TBD-017`）と、`sid`選び直し回数の上限（`PROTO-TBD-011`の残り）は暫定値のまま。`protocol_fault`はwireへ出さない（`PROTO-TBD-018`未確定。「送出を止める」という動作面だけ実装）。§2の`pi-protocol-mode`送信line ending不一致（PR Aまで既知の逸脱として記録していたもの）は、`boot`送出経路に限りsource上は解消した（実機でのbyte実測はまだ無い。同節参照）。**wire formatは変更していない。**envelope field、integer width、error codeのいずれも増やしていない。受信側（Pi）の判定規則は変えていない |
| 2026-09-28 | Draft 2 uart transport | [Issue #446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)。ユーザーの決定により、§2の物理linkをUSB serialからUART（ESP32のGPIO13／GPIO14 ⇔ PiのGPIO15／GPIO14）へ変えた。最終構成でもUARTを使い、USBは書き込みとdebug専用にする。§2のUART0共有の例外は、firmwareの移行（#487）までの現状として残した。§8.1と§8.2の「USB」を「serial」へ直した。wire format（framing、baud候補、line長）は変えていない |
| 2026-09-29 | Draft 2 boot resend on new pi session | [Issue #12](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/12)。Piの再起動後、新しいPi processがESP32の`sid`を承認する手段が無く§10.2が成り立たない仕様の穴を塞いだ。§4.1の`boot`の再送の表へ、`status: ok`のACK済みでも新しいPi `sid`の`hello`を受理したら同じ`(sid, id)`で1回だけ再送を再開する行を足し、§5.1のESP32の手順へ手順5（`boot`の再送）を、§10.2へ「`hello`のACKは受理せず、再送された`boot`でESP32 sessionを承認してから§10.1の手順3〜8へ進む」手順を書いた。承認の経路は`boot`だけのままであり、§6と「Session切り替えは`hello`／`boot`だけが起こす」に例外は作らない。**wire formatは変更していない。**`firmware/esp32`の実装は未実施（#12の残作業） |
| 2026-09-29 | Draft 2 status reply order | [Issue #12](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/12)。`status`が`get_status`への応答かどうかを、wire formatを変えずに送信の順序で決める規則を§5.6に書いた（送信側は`status: ok`のACKの直後に応答の`status`を送り、間に別の`status`を挟まない。受信側はそのACKの後に最初に届いた現在sessionの`status`を応答とみなす）。応答の`status`を得られないまま実stateが要る場合は、Piは新しい`id`で`get_status`を送る（同じ`(sid, id)`の再送は§9の保持したresultのreplayになる）。§4.6に、`status`が応答先のfieldを持たないことと§5.6への参照を足した。**wire formatは変更していない。**`firmware/esp32`はまだ`get_status`への応答をwireへ送っていない（`pi-protocol-mode`は確立後のbyteを読み捨てる）ため、送信側の規則はwireへの送出を実装する変更が守る |
| 2026-09-29 | Draft 2 uart migration | [Issue #487](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/487)。firmwareの`pi-protocol-mode`をUART0からUART1（GPIO13／GPIO14）へ移し、UART0をdebug log専用にしたことに合わせて、§2のUART0共有の既知の例外2つ（debug logを止めるより前の起動時出力、panic handlerの出力）を、移行後の例外1つ（UART1のdriverの初期化時のglitchと、未確認のROM／bootloader・panic handlerの出力）へ置き換えた。改行を含まない不正byte列が後続frameへ連結するcaseが未検証であることは残した。Baud（115200、`Candidate`）とUART framing（8N1、`Candidate`）は変えていない。あわせて、§4.1の「`status: ok`のACK済みの`boot`を、新しいPi `sid`の`hello`で再送する理由」の説明で、firmwareへの実装先を[Issue #12](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/12)の残作業から[Issue #487](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/487)の残りの作業へ移した（`hello`の処理を受信の経路へつなぐ変更と一緒に行うため）。上の`Draft 2 boot resend on new pi session`の行は、その時点の記録として残す |
| 2026-09-30 | Draft 2 integrated build | [Issue #487](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/487)のPR B1。firmwareの`pi-protocol-mode` featureを廃止し、Pi linkを製品build（既定build）へ入れた。§2の記述を「Pi linkを持つbuild（`bench-servo-test-17`以外のすべて）」へ改めた。**wire formatとprotocolの規則は変えていない** |
| 2026-10-02 | Draft 2 boot resume by hello | [Issue #487](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/487)のPR B2。§4.1と§5.1で食い違っていた`boot`の再送の再開を、§4.1の「`hello`による再開」に1つにまとめ、§5.1の手順5と「現在sessionで未処理のsession確立message」はそこを参照する形にした。(1) recovery budgetを使い切った後の再開を「してよい」から「する」へ改めた。(2) 再開を起こす`hello`を、`status: ok`のACKの後は新しいPi `sid`の`hello`、budgetを使い切った後は受理した`hello`（同じPi `sid`の`port_reopen`／`resync`を含む）とした。(3) `rate_limited`のbudgetを使い切った停止も再開の対象とした。(4) 回数の単位を「Pi sessionにつき1回」に揃えた。(5) 終端として拒否された`boot`の「Piの介入を待つ」を、processの再起動または運用者の明示的なsession reset（§3.1）に改めた。§2の既知の逸脱を、`firmware/esp32/src/pi_link.rs`がPi→ESP32方向のrequestを処理するようになった後の範囲へ改めた。**wire formatは変更していない** |
| 2026-10-02 | Draft 2 event and display types | [Issue #527](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/527)。§4.2〜§4.5の`head_touched`、`tapped`、`lifted`、`environment`と、§5.2の`set_expression`、§5.4の`show_text`を、`crates/deskcat-protocol`の型と§12.1のSchema群のfixtureへ入れた。仕様の文は次を足した: §3にtype固有payloadのfieldの型と必須（省略可のfieldの`null`は省略と同じ）、§5.4に`text`のbyte上限（884 byte、暫定）、§7に`text`の制御文字の規則、§12に共有fixtureが固定する範囲と、displayとfirmwareの上限を適用する手順。§2の既知の逸脱(i)を、`set_expression`と`show_text`がdecodeを通る事実に合わせた。`head_touched.strength`と`tapped.magnitude_g`は型に持たない（受けた場合は§3により無視する）。§13のTBD行は外していない。`play_motion`、§4.7の完了・fault event、`show_choices`、`protocol_fault`は入れていない |
| 2026-10-03 | Draft 2 Pi sid and ESP32 restart | [Issue #491](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/491)の決定2件を写した。§13の`PROTO-TBD-011`の行に、Pi側の`sid`の生成方法（processの起動ごとにOSの乱数から選ぶ）を記録した。§10.1の手順の後に、再起動したESP32がPiの`sid`を失っているため手順4の`get_status`が`stale_session`になること、Piが`boot`で遷移を確定したらprocessを再起動して§10.2に従うことを書いた（[決定](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/491#issuecomment-5965360345)）。§9の受け入れ前の`TBD`の`sid`の生成方法に取り消し線を付けた。**wire formatは変更していない。**§5.1の整合規則とfirmwareも変えていない |
| 2026-10-05 | Draft 2 Pi sid implemented | [Issue #491](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/491)の段階2b-iii。§13の`PROTO-TBD-011`の行にある、Pi側の`sid`の生成方法の「実装は#491の段階2b（`apps/deskcatd`。未実装）」を、`apps/deskcatd/src/sid.rs`の`sid_from_os`で実装済みの記述へ直した。**wire formatは変えていない。**`PROTO-TBD-011`の値は決めていない |
| 2026-10-05 | Draft 2 busy | [Issue #19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)。`play_motion`の`busy`を、そのrequestの最終拒否結果として保存し、同じ`(sid, id)`の再送を保存したACKのreplayとすることを、§5.3、§8手順10、§9へ明記した。**wire formatは変えていない。** |
| 2026-10-07 | Draft 2 set_expression | [Issue #21](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21)。§2の既知の逸脱(i)から`set_expression`を外し、(iii)へ足した（処理済みの結果を保持しない）。firmwareが受信して判定し、ACKを返す |
| 2026-10-09 | Draft 2 tapped | [Issue #21](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21)のF1。§4.3へ、`tap-21` feature付きfirmwareが`tapped`を送る条件（`boot`のACK後だけ、最小間隔未満は捨てる、空のpayload（`{}`））を足し、§2へ`tapped`を書き手として加えた |
| 2026-10-10 | Draft 2 play_motion type | [Issue #19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)。`play_motion`の型を`crates/deskcat-protocol`と§12.1のSchema群のfixtureへ入れた。`name`は有界でない文字列、`speed`は有限の32-bit浮動小数点数、`repeat`は`u32`で、3つとも必須とした（§3）。受理する名前はfirmwareのmotion catalogが持ち、未知の名前とcatalogが空の間は`invalid_payload`で拒否する（§5.3）。**`speed`と`repeat`の上限は`TBD`のままで、catalogが空でなくなる前に決めることを有効化の条件とした。**§13の`PROTO-TBD-008`の項目名に、この上限を含めた。§2の既知の逸脱(i)を、`play_motion`がdecodeを通る事実に合わせた。motionの実行と拒否ACKは入れていない。§4.7の完了・fault eventは入れていない |
| 2026-10-11 | Draft 2 busy type | [Issue #19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)。§9へ、`busy`の後に改めて要求するときは新しい`id`を割り当てる旨を足し、§12のfixture表へ`busy`の再送の行を足した。`crates/deskcat-servo`に`Rejection::Busy`の型を足した。**wire formatは変えていない。** |
| 2026-10-12 | Draft 2 play_motion firmware | [Issue #19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)のPR-3b。firmwareが現在のsessionの`play_motion`を`MotionDedup`経由で扱い、`invalid_payload`／`stale_session`／`duplicate_expired`の拒否ACKを返すようにした。§2の既知の逸脱(i)と§5.3の記述を事実に合わせた。**wire formatは変えていない。** |
| 2026-10-17 | Draft 2 bench console input | [Issue #17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)。§2の「UART0はどのbuildでも書き込みとdebug logだけに使う」が、`bench-servo-test-17`のbuildが確認の語をUART0のstdinから読む変更と食い違うため、その例外を書き足した。wire format、Pi link、Pi linkを持つbuildのUART0の扱いは変えない |
| 2026-10-25 | Draft 2 head_touched firmware | [Issue #21](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21)。§4.2へ、製品buildが`head_touched`を送る条件（撫でと判定した時点で1回の接触につき1回、`boot`のACK後だけ、`strength`は省略、ACKを待たず再送しない、値は`firmware/esp32/src/touch.rs`の定数が持つ）を足した。fieldと型は変えていない。`duration_ms`は、送る時点までの接触の時間であることを書いた（§3の表は`u32`（ms）とだけ定め、測る区間を決めていなかった）。 |
| 2026-10-26 | Draft 2 tapped touch holdoff | [Issue #21](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21)。§4.3へ、製品buildがタッチの接触中と離れた直後のtapを送らないことを足した（`Happy`が`Surprised`に上書きされた`EXP-044`の2件への対応。原因は画面を撫でる力が加速度に伝わることと推定しており、確かめていない。離れてからの時間は暫定で、実機の窓で詰める） |
| 2026-10-27 | Draft 2 PROTO-TBD-007 measured | [Issue #23](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/23)。§5.4へ、実機の窓（`EXP-046`）で計測した`show_text`の事実（拒否4件、20字・30000 msの受理5件、`accept_to_draw_ms`、heapとstackの下がり）と、測っていないことを書いた。§5.5へ、`choice`は未着手であることを書いた。§13の`PROTO-TBD-007`を、`text`と`choice`に分けて書き直した。上限値（20字、884 byte、30000 ms）と、その妥当性の判定は変えていない。行は解決済みにしていない |
| 2026-10-27 | Draft 2 tapped touch hold | [Issue #21](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21)。§4.3の製品buildの記述を、離れてから送らない時間を広げることと、tapを見つけてもすぐには送らず保留し、保留の間に接触が始まれば捨てることへ改めた（`EXP-044`の旧buildのlogの机上の再集計で、離れてから600・820 msと、接触の判定の前10〜260 msにtapが出ていたため。実測の窓ではない。値は暫定で、実機の窓で詰める）。「接触の始まりの約40 msは捨てない既知の穴」の記述を除いた |
| 2026-10-27 | Draft 2 tapped hold session | [Issue #21](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21)。§4.3へ、保留中のtapを、Piとのsessionが入れ替わったとき（新しいPi `sid`の`hello`による遷移を含む。この遷移でESP32の`sid`は変わらない）に捨てて数えることを足した（前のsessionのtapを新しいsessionで送らないため） |
| 2026-10-28 | Draft 2 servo.limiter | [Issue #19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)。§4.6の`status.payload.servo`へ、省略可の`limiter`（`LimiterCounters`の8 counter）を足した。省略は「limiterが無い」、全て0は「limiterがあり作用が1度も無い」である。**これは`status`のwire format変更である。**旧schemaの`status`は`limiter`を持たず、新schemaでも省略として受理される（旧→新は互換。**ただし、state名が16 byte以下の旧形に限る。**17〜32 byteのstate名は新schemaで拒否される。そのような名前を出す実装は、本repositoryに無い）。新schemaの`limiter`を持つ`status`を、`limiter`を知らない旧実装がdecodeすると未知fieldとして無視される（§3）。行の上限に収めるため、`status`のstate名のbyte上限を32から16へ下げた（`limits::MAX_STATE_NAME_BYTES`）。既知のstate名の最長は9 byteで、既存のfixtureとfirmwareが出す名前は影響を受けない。Draft schemaは互換性の対象外であり`v`は上げない。`PROTO-TBD-006`は確定していない |
| 2026-10-28 | Draft 2 debug motion console input | [Issue #19](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/19)。§2の、Pi linkを持つbuildでUART0のstdinを読む例外へ、`debug-motion-19`の試験buildを足した。**wire formatは変えていない**（Pi linkのUARTではなく、UART0のconsoleである）。製品buildには入らない |
| 2026-11-01 | Draft 2 tap touch stopped | [Issue #679](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/679)。§4の`tapped`の送出条件へ、SPIの失敗が続いてタッチの検出が止まった後は、tapを送らず捨て続けることを足した（firmwareの実装が、検出の停止中に離れてから一定の間が過ぎるとtapを送りうる誤りを直した）。**wire formatは変えていない** |
| 2026-11-11 | Draft 2 shaken | [Issue #685](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/685)。§4.3aへ`shaken`（ESP32→Pi。空のpayload）を足した。ADXL345のActivityを窓の中で数えて判定し、値は`TBD`（`None`）の間は検出を有効にせず送らない。`deskcat-protocol`に型とfixture（`shaken_empty`）を足した。**新しいtypeであり、既存のwire formatは変えていない** |
| 2026-11-21 | Draft 2 link loss timeout | [Issue #20](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/20)。§5.7の`ping`の間隔とESP32のloss timeoutを、[EXP-066](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-066-受信の間隔の-log-を足した製品-buildlink-gap-20no-touch-487でpi-が送る-frame-の到着の間隔をlcd-の描画センサーの読み出しpi-の負荷と同時に測った)の実測から決めて書いた（loss timeoutの値は[HW-TBD-017](../hardware/tbd-register.md)）。ESP32が見張りを始めるのを、`hello`による確立から`boot`の確立へ移した。§13の`PROTO-TBD-010`の行を合わせた。heartbeatの方式は案のままである。**wire formatは変えていない** |
| 2026-12-07 | Draft 2 shared fixture scope | [Issue #999](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/999)。§12.1の5群のうち、共有fixtureとして持つのをSchema、Framing／parse、Duplicate replayの3群とし、Duplicate replay群（`duplicate.json`）とenvelopeの整数の最小値のcaseを足した。Session判定群は各側のtestが持ち、Budgetと応答の群は値の確定まで作らないとした（担当としていた#12はclose済み）。`v: 1`を確定版とする条件をこれに合わせた。`PROTO-TBD-016`の行も合わせた。**wire formatは変えていない。**送信側の`encode_line`が、受信側が`unsupported_version`で拒む`v`のframeを送らなくなった（受信側の動作は変えていない） |

### Draft schemaの互換性

Draft 1とDraft 2はどちらも`v: 1`を名乗るが、`sid`の必須化により互換性がない。
`v`だけを見るpeerは、互換性がないschemaを「対応するmajor version」と誤認し、
`unsupported_version`ではなく`invalid_envelope`として遅れて失敗する。

このため次を明記する。

- **Draft schemaは互換性の対象ではない。**Draft同士、およびDraftと将来のv1確定版の間で、wire互換を仮定してはならない。
- `v: 1`は、conformance fixtureが確定し両側のparserが合格した時点で初めて「確定したv1」を意味する。
- 確定前にDraft schemaで相互接続する場合、両側が同じDraft revisionのfixtureでbuildされていることを、**conformance fixtureの一致で**確認する。`boot.payload.version`はfirmware版、`hello.payload.version`はhost版であり、いずれもwire schemaの一致を証明しない。build識別子をschema互換の根拠に転用しない。
- Draft間の相互接続を実際に行う必要が生じた時点で、schema revisionを表すenvelope fieldを追加するか、out-of-bandの照合手順を定める。どちらにするかは`PROTO-TBD-015`とする。
- 確定後にwire formatを変更する場合は`v`を上げる。

実装着手前の変更であり、影響を受ける実装は存在しない。
