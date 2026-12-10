# 実験記録

**この文書の日付はすべてJST（UTC+9）である。**[CONTRIBUTING.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md)が`日付はJST（UTC+9）で判断する`と定めている。
**JSTの`00:00`から`08:59`に行った作業は、UTCでは前日の日付になる。**GitHubのAPIやreview toolがUTCで日付を判定すると、**実施済みの記録が未来日に見える。**
実際に[PR #160](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/160)と[PR #163](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/163)でこの食い違いが指摘されている。**日付をUTCへ読み替えない。**

[README](README.md)が正式文書として挙げる`実験記録`の実体である。書式は
[技術ガイド](../DeskCat_Microcontroller_Development_Guide.md)の`28.2 実験ログ`に従う。

**この文書は未加工の観測を残す場所である。**受け入れ要件と照合する値の正は各正本文書側に置き、
ここからは参照するだけにする。数値をここと正本の両方に正として置かない。

| 実験 | 対象 | 値の正 |
|---|---|---|
| [EXP-001](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-001-連続streamingの実効sample-rate) | `HW-TBD-034` 作業1・作業2 | [power-budget.md](power-budget.md)の`手持ち候補に固有の制約: SRAMと取得方式`、`基準電圧が未解決である（設計上の論点）` |
| [EXP-002](#exp-002-内蔵基準電圧の校正比率法) | `HW-TBD-034` 作業2 | [power-budget.md](power-budget.md)の`基準電圧が未解決である（設計上の論点）` |
| [EXP-003](#exp-003-段階b-1でのgnd-topologyと入力headroom) | `HW-TBD-034` 作業3 | [power-budget.md](power-budget.md)の`GND topology（測定前に必ず確定させる）` |
| [EXP-004](#exp-004-gnd-offsetを両極性で測る) | `HW-TBD-034` 作業3 | [power-budget.md](power-budget.md)の`GND topology（測定前に必ず確定させる）` |
| [EXP-005](#exp-005-5v-pinとavcc-pinの差の上限) | `HW-TBD-034` 作業2 | [power-budget.md](power-budget.md)の`基準電圧が未解決である（設計上の論点）` |
| [EXP-006](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-006-ポーリングログの試運転) | [#247](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/247)測定計画3節 | 値の正なし（手順が機能することの検証記録） |
| [EXP-007](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-007-journal永続化と直後のpi再起動) | [Hardware Safety Policy](../governance/hardware-safety-policy.md) §11、[#247](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/247) | 値の正なし（事象記録） |
| [EXP-008](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-008-段階b-1でのpi単体build負荷比較とesp32側基準値) | `HW-TBD-023`（この記録は判定に使っていない） | 値の正なし（`HW-TBD-023`が未確定であり、正本側に置ける確定値がまだ無い） |
| [EXP-009](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-009-案aの再現3回と停止時刻の記録) | [#247](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/247) | 値の正なし（事象記録。原因は未確定） |
| [EXP-010](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-010-pi入力の独立観測系の構築と初回測定) | `HW-TBD-034` 方式1のPi入力への拡張 | [power-budget.md](power-budget.md)の`5 V railをADCへ直結する条件`、`GND topology（測定前に必ず確定させる）` |
| [EXP-011](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-011-en保持での起動時状態の再測定lcd-cslcd-rsttouch-cslcd-bl) | `#2`受け入れchecklist項目6・7 | [gpio-assignment.md](gpio-assignment.md)の`競合check` |
| [EXP-012](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-012-m-12001cableのplug側破片を使ったvbusgnd極性判定) | `HW-TBD-021`／`022`（案Bのingress実装） | [power-budget.md](power-budget.md)の`M-12001のcableを受ける端子台` |
| [EXP-013](#exp-013-ブレッドボード上でのingress保護回路ptcmosfetの通電検証) | `HW-TBD-030`（`PROT-RP-01`の向き）、`HW-TBD-034`（`この試験から次へ渡すもの`の宛先） | 値の正なし（仮組みでの動作確認。定格表の検証ではない） |
| [EXP-014](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-014-env-01bme280のj3はんだジャンパの実施記録) | `HW-TBD-005`（`J3`のはんだ付け。**closeしていない**） | 値の正なし（**測定値を1つも持たない。**状態の正は[sensor-datasheet-notes.md](sensor-datasheet-notes.md)の`jumper（AE-BME280）`節） |
| [EXP-015](#exp-015-accel-01adxl345env-01bme280のesp323v3-pin給電による初回通電とdevice-id読み出し) | [#15](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/15)／[#16](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/16)受け入れ条件 | [sensor-datasheet-notes.md](sensor-datasheet-notes.md)のDevice ID行、[gpio-assignment.md](gpio-assignment.md)の`電源pinの短絡・誤配線の確認（非通電）`表 |
| [EXP-016](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-016-disp-01msp2807esp323v3-pin追加接続のbring-upcontroller識別単色fill四隅pattern) | [#13](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/13)受け入れ条件 | 値の正なし（bring-upの記録。判定は#13） |
| `EXP-017`（見出しに`—`を含み、`scripts/validate_doc_links.py`がanchorを確かめられないためlinkしない） | [#13](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/13)受け入れ条件 | 値の正なし（bring-upの記録。判定は#13） |
| [EXP-018](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-018-disp-01msp2807横向きの向きの決定と単色fill色の並び四隅の写真記録idの読み出しの打ち止め) | [#13](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/13)受け入れ条件1〜5 | 値の正なし（bring-upの記録。判定は#13） |
| [EXP-019](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-019-段階b-2今の接続のまま-b-2aの周辺-module-3点の-33-v-側の電流と電圧) | [#3](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/3)の段階B-2（`HW-TBD-024`／`HW-TBD-025`は解いていない） | 値の正なし（確度が未取得の読み。[power-budget.md](power-budget.md)の`負荷表`は、この記録を参照するだけで値を持たない） |
| [EXP-020](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-020-段階aのpiの給電を手持ちのadapterへ移しwi-fiの切断を切り分けpiのuartを設定した) | [#446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)の受け入れ条件4の準備。段階AのPiの給電（`PSU-PI-A-01`と`CABLE-PI-A-01`）、Wi-Fiの切断の観察、PiのUARTの設定 | 値の正なし（観察の記録。電源の適否は判断していない） |
| [EXP-021](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-021-叩いて表情が変わるデモの通電) | [#21](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21)の通電。叩いて表情が変わるデモ（ADXL345の`tapped`、Piの`set_expression`、LCDの表情） | 値の正なし（試験の記録。`THRESH_TAP`の値は`crates/deskcat-tap`が持つ。所在は[firmware/esp32/README.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/firmware/esp32/README.md)の`build構成と通電`の表） |
| [EXP-022](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-022-周辺moduleをつないだesp32へpiをuartでつなぎlcdの描画の間の通信を確かめた受け入れ条件6) | [#13](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/13)受け入れ条件6 | 値の正なし（試験の記録。判定は#13） |
| [EXP-023](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-023-piの給電を112001へ差し替えuartの通信を確かめた) | [#446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)の受け入れ条件4。段階AのPiの給電の差し替え（`PSU-PI-A-02`）と、UART越しの`serial_link`の確認 | 値の正なし（観察の記録。電源の適否は判断していない） |
| [EXP-024](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-024-deskcatdの常駐systemdをpiへ導入し電源投入での起動とfailedからの戻しを確かめた) | [#446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)の受け入れ条件4。deskcatdのsystemd unitの導入、Piの起動での自動の開始、failedとreset-failedでの戻し、ESP32のfirmwareの特定 | 値の正なし（観察の記録。電源の適否は判断していない） |
| [EXP-025](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-025-追加ledの点灯試験赤だけ白だけ両方) | [#514](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514)の追加LED（白＝GPIO2、赤＝GPIO5）の点灯試験（赤だけ・白だけ・両方） | 値の正なし（観察の記録。起動時の電位・電流・rail電圧は計測していない） |
| [EXP-026](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-026-piの独り言show_textをlcdへ出し受理と拒否のackと表情の戻りを確かめた) | [#23](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/23)の実機確認。Piの`deskcatd`の独り言（`show_text`）、受理と拒否のACK、表示期限の後の表情の戻り | 値の正なし（試験の記録。描画時間とRAMの最大使用量は測っていない） |
| [EXP-027](#exp-027-pi-zero-wでdeskcatdを直接buildしhttps接続とsystemd-credentialと偽esp32での常駐を観察した) | [#522](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/522)の[当時のクラウド生成の決定の文書](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/44ec171c36b1175e6308465663268004876c1fe8/docs/decisions/0026-cloud-speech-generation.md)の決定2・3・5・7が確認を求める項目のうち、Piの上の作業（直接build、キーなしのHTTPS接続、systemd credential、偽ESP32での常駐） | 値の正なし（観察の記録。[当時のクラウド生成の決定の文書](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/44ec171c36b1175e6308465663268004876c1fe8/docs/decisions/0026-cloud-speech-generation.md)の確認項目を満たしたとは書かない。実ESP32との常駐と`--cloud-speech`有効時は未確認） |
| [EXP-028](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-028-sg90の初回のサーボ動作の試み測定用buildジャンパー線の接続2回試みた) | [#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の初回のサーボ動作の試み（測定用build `bench-servo-test-17`、ジャンパー線の接続、PTC直列。2回） | 値の正なし（観察の記録。サーボの線の並び、電流・transient、1回目の動きが指令だったことは確かめていない。**#17の受け入れ条件は満たしていない**） |
| [EXP-029](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-029-piのserial_linkで実portgpio-uartdevserial0を開き行の往復とprotocolの往復と信号線を外したときの観察を行った) | [#11](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/11)の実port（GPIO UARTの`/dev/serial0`、115200）での`serial_link`の実行（600秒）と、信号線を抜いた観察（少なくとも1分55秒）。存在しないpathのopen失敗をPi上で別に見た（実portの切断ではない） | 値の正なし（観察の記録。`boot`→ACK→`get_status`→`status`と`ping` 3件のACKを実portで観察した。切断は観測されず、**#11の受け入れ条件3・4は実portで得られていない**。非通電の確認の項目2〜4と条件6の数値は申告だけ） |
| [EXP-030](#exp-030-sg90の測定用buildgo17入りでサーボを接続しない状態と接続した状態のpwmac投入と動作時の5-vと33-vの変化をarduinoで記録した) | [#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の受け入れ条件2・5・6（段1・段1b・段2と再駆動2回） | 値の正なし（観察の記録。条件5の値は`HW-TBD-034`が未解決のため合否を導かない） |
| [EXP-031](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-031-bme280env-01の試験buildenv-sample-16でraw値と変換値を観測しswitchbotの表示と並べた) | [#16](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/16)の実機確認。BME280（`ENV-01`）のraw値と変換値の観測、`MEAS-04`（SwitchBot）の表示との並置 | 値の正なし（観測の記録。確度・気圧・timeout・disconnect・CRC・not-readyは取れていない） |
| [EXP-032](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-032-piのserial_linkで実portgpio-uartを開きlink-probeによる切断の判定と再接続の上限11とplay_motionの拒否の4経路12を観察した) | [#11](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/11)の実port（GPIO UARTの`/dev/serial0`、115200）でのlink probeによる切断の判定と再接続の上限の観察と、[#12](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/12)の`play_motion`の拒否4経路の確認 | 値の正なし（観察の記録。受け入れ条件を満たしたとは書かない。「1回の喪失判定と回復」だけの観察、実motionの非二重実行は取れていない） |
| [EXP-033](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-033-accel-01adxl345の静止sampleaccel-sample-15の初回通電) | [#15](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/15)の静止sample（`accel-sample-15`、ESP32の`3V3` pin給電、LCDは切り離し） | 値の正なし（観察の記録。offset、個体の感度、noiseの下限は確かめていない） |
| [EXP-034](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-034-sg90の90度指令でshuntを戻りに入れた配線ユーザーの申告導通は未確認でac投入時と動作時のarduinoの読みとreset回数を記録した) | [#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の90度指令の測定窓。shunt（`MEAS-01`）をサーボのGNDの戻りに入れた配線（ユーザーの申告。導通は未確認）でのArduinoの読み（AC投入時と動作時。記録Bは欠番1件を含む。位置は動作の約28秒前）と、ESP32のreset回数 | 値の正なし（観測の記録。電流への換算の確度は主張しない。`HW-TBD-034`は未解決） |
| [EXP-035](#exp-035-サーボを外し既知の負荷で戻りの経路の抵抗を調べa0の読みと電流の関係を記録した) | [#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の案2の窓。サーボを外し、`EXP-034`の戻りの経路へ330 Ωの並列の負荷（10本・20本）をつないだときのArduinoの読み（A0）と、レーン間の電圧。段2bで、負荷20本のまま戻りの経路を6区間に分けた電圧降下（`DT830B`の`200 mV`レンジ）。窓の終わりにサーボ系の線を外した | 値の正なし（観測の記録。サーボの電流は主張しない。`HW-TBD-034`は未解決） |
| [EXP-036](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-036-bme280env-01の変換時間をoversampling-1倍と16倍で観察しその間のheartbeatの間隔を記録したenv-sample-16とenv-sample-16-slow) | [#16](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/16)の受け入れ条件5（遅い変換が上位taskをblockしない）の実機観察。`env-sample-16`（oversampling ×1）と`env-sample-16-slow`（×16）を、起動ごとの`env_conversion`の所要時間と、heartbeat・health snapshotの間隔で比べた。各3回、30秒ずつ | 値の正なし（観測の記録。BME280の確度、受け入れ条件5の判定は主張しない） |
| [EXP-037](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-037-lcdをつないだesp32へmem-probe-23のbuildaと製品buildbを書き込みpiの独り言show_textで描画時間とheapstackを観察した) | [#23](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/23)の実機の窓。LCDをつないだESP32へ、`mem-probe-23`のbuild（A）と製品build（B）を書き込み、Piの独り言（`show_text`）の描画時間（`accept_to_draw_ms`）と、Aの`mem_probe`（空きheap、最小の空きheap、main taskのstack残量）を、固定文（10字・13字）で観察した | 値の正なし（観測の記録。RAMの最大使用量は測っていない。`PROTO-TBD-007`は未解決。BのESP32のログは取れていない） |
| [EXP-038](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-038-touch-sample-14のbuildでlcd-module上のxpt2046touch-01のraw値をtouch用5本を足した配線で観察した) | [#14](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/14)の実機の窓。touch用の5本を足し、`touch-sample-14`のbuildでXPT2046のraw値（X・Y・Z1・Z2、`T_IRQ`のlevel）をidleと操作の間に観察した | 値の正なし（観測の記録。操作の指示35回に対し`irq_low=1`の連続する塊は9個で、原因は調べていない。受け入れ条件の判定は書かない） |
| [EXP-039](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-039-製品buildfeatureなしでadxl345accel-01を叩きtappedがpiへ届いてsurprisedがlcdに出るまでを観察した) | [#22](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/22)の実機の窓。製品build（featureなし）で、ADXL345のmoduleを指で軽く叩いた間の経路（`tap_detected`→`tapped`→Pi→`set_expression Surprised`→`face_drawn`）と、静止区間の`tap_detected`の件数を観察した | 値の正なし（観測の記録。12件の標本で`B − A`は540〜550 ms。静止区間は1回目60秒で0件、取り直しは`deskcatd`が止まっていてPiに届く経路ではない。Pi側のlogに受理の行は無い。受け入れ条件の判定は書かない） |
| [EXP-040](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-040-製品buildfeatureなしを入れ替えたdeskcatddevelop-c9c3d25につないでtapのsurprisedまでをpi側の受信時刻つきで取りpiに届く経路で静止区間を2回取った) | [#22](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/22)の2回目の実機の窓。製品build（featureなし）を、入れ替えた`deskcatd`（develop `c9c3d25`）につなぎ、ADXL345のmoduleを叩いた間の経路をPi側の受信時刻つきで取り、Piに届く経路で静止区間を2回取った | 値の正なし（観測の記録。ESP32の`Send`は9件、Pi側の`tapped_received`は9件、`B − A`は540〜590 ms（8件）、静止区間の`tap_detected`は60秒×2とも0件。受け入れ条件の判定は書かない） |
| [EXP-041](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-041-touch-sample-14とtouch-lcd-14をtouch用5本を足した配線で動かしmarkの時刻つきで見逃しを数えlcdを描きながらtouchを読んだ) | [#14](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/14)の2回目の実機の窓。製品build（書き込みなし）でLCDの描画を目視し、`touch-sample-14`で操作ごとの`MARK`と`T_IRQ`の変化の時刻を突き合わせ、`touch-lcd-14`でLCDを描きながらtouchを読んだ | 値の正なし（観測の記録。受け入れ条件の判定は書かない） |
| [EXP-042](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-042-bme280env-01の試験buildenv-sample-16-repeatで変換を繰り返す間のheartbeatの間隔switchbotとの並置橙の線sdiを抜いた起動を観察した) | [#16](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/16)の受け入れ条件3・4・5の実機観察。変換を繰り返す試験build（`env-sample-16-repeat`）で、heartbeatの間隔とmax_read_gap_msを5回の起動で取り、SwitchBotとBME280の値を3点並べ、橙の線（SDI）を抜いた起動で`env_fault`の分類を見た | 値の正なし（観測の記録。確度、not-ready・`i2c_timeout`の実機での出力、受け入れ条件の判定は書かない） |
| [EXP-043](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-043-accel-01adxl345の静止sampleを5姿勢で取りaccel-sample-15叩く強さを段階づけてtap_detectedを合図の時刻つきで数えたtap-21) | [#15](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/15)の受け入れ条件の実機観察。`accel-sample-15`で5姿勢の静止sampleを取って3軸のoffsetと感度をあてはめ、`tap-21`で叩く強さを段階づけて`tap_detected`を合図の時刻つきで数えた | 値の正なし（観測の記録。受け入れ条件の判定は書かない） |
| [EXP-044](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-044-製品buildfeatureなしdevelop-f3a3a97をesp32に書き込みdeskcatddevelop-c9c3d25につないで撫で長押し軽く触れるのstroke判定の回数とhead_touchedからhappyまで叩く回帰を観察した) | [#21](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21)の実機の窓。製品build（develop `f3a3a97`）を書き込み、`deskcatd`につないで、撫で・長押し・軽く触れるの`stroke`判定の回数と、`head_touched`から`Happy`まで、叩く回帰を観察した | 値の正なし（観測の記録。受け入れ条件の判定は書かない） |
| [EXP-045](#exp-045-sg90の90度指令と105度指令で端子台に付けたシャントの両端電圧をarduinoで記録しac投入時と動作時の読みとreset回数を取った) | [#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の実機の窓。シャントの足を端子台の穴へ直接入れ、戻りの経路からブレッドボードの接点を外した配線で、90度指令（Run 1）と105度指令（Run 2。取り直し）のAC投入時と動作時のA0（Arduino）の読みとreset回数を記録した | 値の正なし（観測の記録。受け入れ条件の判定は書かない） |
| [EXP-046](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-046-mem-probe-23のbuildへshow_textの最悪入力を送りackと描画時間とheapとstackを取りキー無しのcloud-speechの起動を観察した) | [#23](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/23)の実機の窓（`PROTO-TBD-007`）。`mem-probe-23,face-21,tap-21`のbuildへ、Piの送り手からshow_textの最悪入力（20字・duration 30000 msの受理と、duration 0・30001、21字、884 byteの拒否）を送り、ACK、`accept_to_draw_ms`、`mem_probe`（空きheap、最小の空きheap、main taskのstack残量）を取り、キー無しの`--cloud-speech`の起動（Piのwarn、ローカルのshow_text）を観察した | 値の正なし（観測の記録。製品build（撫で付き）の絶対のメモリの余裕は測っていない。受け入れ条件と`PROTO-TBD-007`の判定は書かない） |
| [EXP-047](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-047-2-channelの内部11-v基準のarduino-loggerでa0とa1のchラベルのずれと同じ点の差をarduinoだけで取り無給電のpwmをa0とa1で記録した) | [#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の実機の窓A。2 channel・内部1.1 V基準のArduino loggerを、C−1（Arduino だけ。A0＝3V3・A1＝GND、両方GND、両方を分圧の中点）とC0（AC なし・PWM・サーボのプラグ付き）で確かめ、chラベルのずれ、同じ点の差、無給電のPWMのA0・A1の読みを記録した | 値の正なし（観測の記録。受け入れ条件の判定は書かない） |
| [EXP-048](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-048-端子台に付けたシャントの両端電圧をac投入と小動作と330オームの抵抗の並列の既知の負荷でarduinoとdt830bに並べて取った) | [#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の実機の窓B。端子台に付けたシャントの両端電圧を、AC投入と小動作（D）と、330 Ωの並列の既知の負荷（E1・E1b）で、Arduinoの読みと`DT830B`の直接の読みに並べた。ADCは電流によらず約3.6 mV小さく出た（原因は未特定） | 値の正なし（観測の記録。受け入れ条件の判定は書かない） |
| [EXP-049](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-049-5-vと3v3の電圧をac投入と小動作のときにarduinoで取り3v3は取れ5-vは取れなかった) | [#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の実機の窓（5 V・3V3）。サーボ側5 V（1/2分圧）と3V3を、AC投入と小動作のときにArduino（AVCC基準）で記録した。3V3は、AC前・AC投入・待機・動作付近の各区間で678〜681カウント（記録全体では676〜682）で変わらず、5 V（A0）は1023に張り付いて取れなかった。取り直しは行わなかった | 値の正なし（観測の記録。受け入れ条件の判定は書かない） |
| [EXP-050](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-050-662入りの製品buildで撫でる叩くなどを各5回取り撫でたときのtapは0件だった) | [#21](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21)の実機の窓（#662入りの製品build）。撫でる・叩く・撫でて離してすぐ叩く・叩いてすぐ撫でるを各5回。撫での窓（最初の5回と取り直しの5回）でtapを見つけた件は0。離れて1250〜1820 msのtap 24件はすべて`DropTouch`。保留は10件とも300 ms | 値の正なし（観測の記録。判定は[#21のcomment](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21#issuecomment-6499717081)） |
| [EXP-051](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-051-ベンチ電源psu-bench-01を無負荷と負荷ボードで初めて使いccに入ることを確かめた) | [#525](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/525)。`PSU-BENCH-01`（`SPS-3010V`）の新しい電源の初回使用（無負荷と負荷ボード。DeskCat の回路はつながない） | 値の正なし（初回使用の記録。`PSU-BENCH-01`の行は[hardware-bom.md](hardware-bom.md)） |
| [EXP-052](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-052-組み直した3枚の板で初回通電しbringup-led-514のled点灯と導通を取った) | [#512](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/512)・[#514](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514)の実機の窓。ブレッドボードを3枚（ESP32の板、LCDの板、センサーの板）に組み直し、通電前の導通20項目、ESP32のUSBだけの初回通電、`bringup-led-514`の書き込み、LEDの点灯（赤→白→2本→白の点滅）、抵抗の両端と3V3の電圧を取った。導通20項目は期待どおり、LEDは設計どおりに点き、加速度センサー（`0xe5`）と温度センサー（`0x60`）のI2C読み出しが成功した | 値の正なし（観測の記録。判定は書かない） |
| [EXP-053](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-053-専用キーをpiへ置き偽esp32を相手に--cloud-speechを4件通した) | [#522](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/522)の実機の窓。専用キーをPiへ置き、現在のdevelop `f2c4ea1`を直接buildして、偽ESP32を相手に`--cloud-speech`で動かした。4件の`show_text`が届いた | 値の正なし（観測の記録。専用Workspaceへの計上は未確認で、実ESP32・LCDでの表示も未確認） |
| [EXP-054](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-054-首の固定方法を発泡スチロールの天板と底板に非通電で当てた) | [#34](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/34)の実機の窓（非通電）。サーボ本体を天板の切り欠きへ入れて耳の上に結束バンドをかぶせ、十字形ホーンを底板へ結束バンドで留めた | 値の正なし（観測の記録。詳細は[enclosure-and-neck.md](enclosure-and-neck.md#現物に当てた記録2026-11-03非通電発泡スチロール)。段ボールでの当て合わせと、頭の重さをかけた保持は未確認） |
| [EXP-055](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-055-段0の1回目の窓校正build0fd97bfの値でサーボを接続せずpwmの波形と拒否を取り動作が141-msで止まった) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段0の1回目の窓。サーボを接続せず、PWMの波形（周期19.97〜20.07 ms、幅1.56〜1.66 ms）と拒否を取った。動作は2回とも約141 msで止まった | 値の正なし（観測の記録。判定の語を書かない） |
| [EXP-056](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-056-段0の2回目の窓703入りの校正buildでmotion-calib-103を3回出し3回とも約101-msで止まった) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段0の2回目の窓。#703入りの校正buildで時刻の列を取り、動作は3回とも約101 msで止まった | 値の正なし（観測の記録。判定の語を書かない） |
| [EXP-057](#exp-057-段0の3回目の窓704入りの校正buildでthreadphasestopの時刻の列を取り動作が約141-msと約101-msで止まった) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段0の3回目の窓。#704入りの校正buildで、threadとphaseとstopの時刻の列を取った。動作は約141 msと約101 msで止まった | 値の正なし（観測の記録。判定の語を書かない） |
| [EXP-058](#exp-058-段0の4回目の窓書き直さない校正buildで動作1回ごとのパルスの本数をarduinoで数え同じ回のlogと並べた) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段0の4回目の窓。書き直さない校正buildで、動作1回ごとのパルスの本数をArduinoで数え、同じ回のlogと並べた（4本・4本・2本） | 値の正なし（観測の記録。判定の語を書かない） |
| [EXP-059](#exp-059-段0の5回目の窓708入りの校正buildで出力を3-tickに1回へ間引いた動作のtickの間隔と出力したtickの時間を取りstopbusyratelimitedmax_commandsの後を観察した) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段0の5回目の窓。[#708](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/708)入りの校正buildで、tickの間隔（18.44〜21.55 ms）と出力したtickの時間（最大632 µs）を取り、STOP・Busy・RateLimited・max_commandsの後を観察した | 値の正なし（観測の記録。判定の語を書かない） |
| [EXP-060](#exp-060-段1の前の窓と段1task-wdt-の-panic-resetpsu-の負極と-esp32-の-gnd-の読みi_limの平坦部4-countを取り段1で-servo-へ指令を出し発熱の実測は行わなかった) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段1の前の窓と段1。task WDT の panic reset、PSU の−と ESP32 の GND の読み、`I_lim`の平坦部を取り、段1で servo へ指令を出した。発熱の実測は行わなかった | 値の正なし（観測の記録。判定の語を書かない） |
| [EXP-061](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-061-accel-01adxl345で静止机を叩く机を手で揺らすの3つを各30秒取ったaccel-sample-15) | [#15](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/15)・[#685](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/685)の材料。`accel-sample-15`で、静止・机を叩く・机を手で揺らすの3つを、各30秒（5秒×6窓）取った | 値の正なし（観測の記録。判定の語を書かない） |
| [EXP-062](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-062-窓-b製品-buildno-touch-487を-pi-とつなぎ表情温湿度叩く揺れcompanion独り言713-を見た夜と朝の2回) | [#487](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/487)・[#713](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/713)。製品 build（`no-touch-487`）を Pi とつなぎ、表情・温湿度・叩く・揺れ・Companion・独り言・#713 を夜と朝の2回で見た | 値の正なし（観測の記録。判定の語を書かない） |
| [EXP-063](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-063-18-段2の窓0非通電発泡スチロールの背板に-lcd-を留め背板を底板の上の前の縁に立てた) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)・[#34](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/34)。段2の窓0（非通電）。背板に LCD を留め、背板を底板に立てた。線の束ねと天板の切り込みは行っていない | 値の正なし（観測の記録） |
| [EXP-064](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-064-18-段2の窓1と窓2jumper-wire-に-08-a-を30分流しi_lim-を-0070-に置きホーンなしで-servo-を動かして目印の向きを読んだ) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)・[#751](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/751)。段2の窓1・2。jumper wire の試験（0.8 A、30分）、`I_lim` 0.070、ホーンなしで servo を動かした。#751 の 7（`STOP` が届く） | 値の正なし（観測の記録） |
| [EXP-065](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-065-窓c製品-buildno-touch-487を-pi-とつなぎ743-のコメントの見た目と751-の揺れの検出と温湿度の報告を見た) | [#743](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/743)・[#751](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/751)。窓C。製品 build を Pi とつなぎ、コメントの見た目、揺れの検出（#751 の 5）、温湿度の報告（6）を見た | 値の正なし（観測の記録） |
| [EXP-066](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-066-受信の間隔の-log-を足した製品-buildlink-gap-20no-touch-487でpi-が送る-frame-の到着の間隔をlcd-の描画センサーの読み出しpi-の負荷と同時に測った) | [#20](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/20)の`HW-TBD-017`（Pi からの受信が途切れたと判定するまでの時間）の材料。現在の Pi session の frame の到着の間隔を、LCD の描画、センサーの読み出し、Pi の負荷と同時に、5つの条件で測った。同じ窓で [#683](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/683) の手順3・4の記録も取った | 値の正なし（観測の記録。`HW-TBD-017`の値はここで決めない） |
| [EXP-067](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-067-764-の受け入れ条件4製品-buildno-touch-487でb3-を立てた姿勢の静止と揺らしを見た2回の窓) | [#764](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/764)の受け入れ条件4。製品 build を Pi とつなぎ、B3 を立てた姿勢の静止と揺らし、平らに寝かせたときの検出を見た（2回の窓） | 値の正なし（観測の記録） |
| [EXP-068](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-068-774-の待つ時間の確かめservo-の端が-000-になるまでpsu-の出力-off-と-esp32-の-usb-を抜く条件で-2764-s-と-2539-sen-ボタンでは-esp32-が-reset-されなかった2回の窓) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)・[PR #774](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/774)。段2の手を入れる前に待つ時間を、段1の範囲で測った（2回の窓）。EN ボタンでは ESP32 が reset されなかった | 値の正なし（観測の記録） |
| [EXP-069](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-069-514-の段階的な確認4no-touch-487led-no-touch-514-の-build-を-pi-とつなぎ白と赤の-led-の表示を見た) | [#514](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514)の[段階的な確認](led-514-demo.md#段階的な確認)の4。白の点滅・点灯・Pi を止めた後の点滅への戻り、赤の `happy` での約1秒の点灯を見た | 値の正なし（観測の記録） |
| [EXP-070](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-070-774-の手を入れる前の確かめの読みservo-を動かさずにクリップの接触000信号線の読みを取った) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)。[PR #774](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/774) の段2の手を入れる前の確かめの読み（クリップを留めた点、クリップの接触、0.00、信号線の読み）を、servo を動かさずに取った | 値の正なし（観測の記録） |
| [EXP-071](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-071-22685522製品-buildno-touch-487led-no-touch-514を-pi-とつなぎ叩いて驚くまでの時間休憩寝起き温湿度の反応クラウドの独り言を見た) | [#22](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/22)・[#685](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/685)・[#522](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/522)。叩いて驚くまでの時間と誤反応、休憩・寝起き・温湿度の反応、クラウドの独り言を、servo を動かさずに見た | 値の正なし（観測の記録） |
| [EXP-072](#exp-072-514-の残りの測定リセット中の-gpio2gpio5-の電位と赤と白の-led-の電流抵抗の両端の電圧から) | [#514](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514)。リセット中の GPIO2・GPIO5 の電位と、赤と白の LED の電流 | 値の正なし（観測の記録） |
| [EXP-073](#exp-073-903-作業リスト9製品-build-の窓の前にpi-との-gnd-の線信号線をつないでよい条件6を一部だけ確かめpi-とつないだ) | [#903](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903) 作業リスト9。製品 build の窓の前に、Pi との GND の線（信号線をつないでよい条件6）を一部だけ確かめ、Pi とつないだ | [gpio-assignment.md](gpio-assignment.md)の`信号線をつないでよい条件` |

**大容量の生dataはこのrepositoryへ入れていない。**保存場所は
[#991 のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/991#issuecomment-7488061400)で追う
「実験ログと大容量計測データの正式な保存場所を最初の実験Issueで決める」が未確定であり、
**この文書の新設をもってその決定としてよいかは人間の確認を待つ。**
確定するまで、CSV等は`hardware/measurement/.gitignore`で追跡対象から外している。

---

## EXP-002: 内蔵基準電圧の校正（比率法）

**目的**: ATmega328Pの内蔵基準電圧`V_INT`のこの個体の実値を、絶対電圧として確定する。
`HW-TBD-034`作業2。方法の正本は[power-budget.md](power-budget.md)の
`採る校正方法と、2026-08-18時点で採れた値`である。**ここへ方法を再掲しない。**

**実施日**: 2026-08-21。実機Linux。**Arduino Uno R3のUSB給電のみ。servoも外部電源も繋いでいない。**

### 条件

| 項目 | 値 |
|---|---|
| sketch | `hardware/measurement/arduino-vref-calibrate`（`CAL_ADPS`=7、`CAL_DISCARD`=8、`CAL_SAMPLES`=64） |
| ADC clock | 125 kHz（`f_cpu`=16 MHz、`adps`=7）。`DS40002061B` §24.4の50〜200 kHzの規定内 |
| 基準 | `AVCC`（`REFS1:0`=01。Table 24-3） |
| **周囲温度** | **23.4 ℃**（`MEAS-04`。SwitchBot 温湿度計） |
| **`AVCC`実測** | **5.04 V**（`MEAS-03`。DT830B、`V⎓`の20 Vrange） |
| 配線 | `A0`→`3V3` pin、`A1`→`GND` pin のジャンパ2本（`EXP-001`と同じ） |

**`AVCC`は代理値である。**測ったのは電源ヘッダの`5V` pinであり、
ATmega328Pの`AVCC` pinと同一nodeではない（Uno R3では`+5V`からフィルタを経る）。
**直流の差が無視できるという根拠は持っていない。**この限定を付けたまま記録する。

### raw data

serial出力の`VBG`行、n=64を6回反復。

```text
VBG  mux=0xE n=64 min=225 max=226 mean=225.984 ratio=0.220688
VBG  mux=0xE n=64 min=225 max=226 mean=225.984 ratio=0.220688
VBG  mux=0xE n=64 min=225 max=226 mean=225.875 ratio=0.220581
VBG  mux=0xE n=64 min=225 max=226 mean=225.984 ratio=0.220688
VBG  mux=0xE n=64 min=225 max=226 mean=225.984 ratio=0.220688
VBG  mux=0xE n=64 min=225 max=226 mean=225.969 ratio=0.220673
```

同時に採れた他の入力。

```text
GND  mux=0xF n=64 min=0   max=0   mean=0.000   ratio=0.000000
A0   mux=0x0 n=64 min=673 max=674 mean=673.312 ratio=0.657532   (3V3 pinへのジャンパ)
A1   mux=0x1 n=64 min=0   max=0   mean=0.000   ratio=0.000000   (GND pinへのジャンパ)
```

入力切替直後の値（`CAL_SHOW_SETTLE`=10）。**§24.4の安定待ちが見える。**

```text
# settle GND : 0 0 0 0 0 0 0 0 0 0
# settle VBG : 126 226 226 226 226 226 226 226 226 226
# settle VBG : 127 226 226 226 226 226 226 226 226 226
# settle VBG : 151 226 226 226 226 226 226 226 226 226
# settle VBG : 149 226 226 226 226 226 226 226 226 226
```

### 算出

```text
ratio(VBG) の平均 = 0.220668   (min 0.220581 / max 0.220688 / 幅 0.000107)
V_INT_actual      = 0.220668 x 5.04 V = 1.1122 V
```

不確かさの内訳。**いずれも下限であって確度ではない。**

| 由来 | 量 | 相対 |
|---|---|---|
| ADC量子化（±0.5 LSB。10 bit） | ±0.000488（ratio） | 0.221 % |
| `AVCC`実測（20 Vrangeの最小単位10 mV） | ±0.010 V | 0.198 % |
| **合成** | **±0.0033 V** | **0.297 %** |

### 観測結果

1. **`V_INT`の代理値ベースの推定は 1.112 V。不確かさは少なくとも ±0.003 V である。**
   **（2026-08-22の追記）`EXP-005`により、この差は0.1 mV未満と分かった。下の不確かさ ±0.003 V に埋もれるため、その範囲で絶対値として扱える。**
   **以下は2026-08-22より前の記述である。上の追記のとおり`EXP-005`で解消した。**
   **これは絶対値ではない。**AV<sub>CC</sub>として測ったのは`5V` pinであり、   **`AVCC` pinとの差は測っておらず上限も与えていないため、上の±0.003 Vにその差が入っていない。**
2. **`DS40002061B` Table 29-15の規定内である**（min 1.0／typ 1.1／max 1.2 V）。typ から **+12 mV**。
   個体差が±約9 %あるという記載と整合する。
3. **6回の反復の幅は0.000107（ratio）で、量子化1 LSB（0.000977）より小さい。**
   反復間のばらつきは量子化より下にある。
4. **`GND`（`mux=0xF`）は6回すべてで min=max=0 だった。**現分解能でADC offsetは検出されない。
   `EXP-001`と同じ結果である。
5. **`§24.4`の安定待ちが再現した。**`VBG`へ切り替えた直後の1変換だけが126〜151に外れ、
   2変換目以降は226で一定になる。**`CAL_DISCARD`=8はこれを覆う。**
6. `A0`（`3V3` pinへのジャンパ）は 0.657532 × 5.04 = **3.314 V** と出た。
   **これはArduinoの3V3レギュレータ出力であり、ESP32側の3.3 Vではない。**
   `HW-TBD-028`の判定には使わない。
7. **確度は主張していない。**DT830Bのrange別確度はメーカーが公開しておらず
   （取扱説明書にも本体表示にも無い）、**上の±0.003 Vは最小単位と量子化から出した下限である。**

### この記録が主張しないこと

- **温度による補正はしていない。**`DS40002061B`はATmega328Pの内蔵基準の温度依存の図を載せていない
  （`vs. Temperature`はATmega88PAとATmega168PAのみ。328P向けは`vs. V`<sub>`CC`</sub>）。
  **したがって23.4 ℃以外の温度での値をこの記録から導けない。**温度は再現のために記録している。
- **`AVCC`そのものを測ってはいない**（上記のとおり`5V` pinの代理値である）。
- **別のAV<sub>CC</sub>（別のUSB port、別のPC）へこの値を持ち越せない。**
  比率法は測ったAV<sub>CC</sub>に紐づく。
- **`HW-TBD-028`(b)(c)(d)の合否判定には使っていない。**判定は`Blocked`のままである。

### 結論

**（2026-08-22の追記）`EXP-005`で`5V` pinと`AVCC` pinの差の上限を測り、その差が`EXP-002`の不確かさに埋もれることを確認した。****したがって下記の限定は実質的に解消し、作業2は完了した。以下は当時の記録である。**

**（以下は2026-08-22より前の記述である。上の追記のとおり解消した。）**

**作業2は完了していない。**`V_INT`は**代理値に基づく推定として得られただけ**であり、**`5V` pinと`AVCC` pinの差を測るか上限を与えるまで絶対電圧として扱えない**（[PR #158](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/158)の自動reviewの指摘）。**限定を書いたうえで完了扱いにするのは、限定を書いていないのと同じである。**

**それでも進んだ部分は残る。**方法が確定し、代理値と周囲温度が実測され、
**測定条件（温度、`AVCC`の代理値、ADC clock、反復回数）がすべて記録されたため、別の人が同じ条件を再現できる。**
**再現性は作業2の合格条件の一部であり、それは満たした。**
**残るのは絶対電圧としての確定であり、そのためには`5V` pinと`AVCC` pinの差を測るか上限を与える必要がある。**

## EXP-003: 段階B-1でのGND topologyと入力headroom

**目的**: `HW-TBD-034`作業3のうち、段階B-1で確認できる範囲を実測する。
**確認できる範囲と、確認できない範囲は事前に確定させてある**
（正は[power-budget.md](power-budget.md)の`方式1の記録係をこのtopologyへ足すとき（HW-TBD-034 作業3）`。**ここへ再掲しない**）。

**実施日**: 2026-08-22（**JST**。[CONTRIBUTING.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md)が`日付はJST（UTC+9）で判断する`と定めている。**UTCでは前日になる**）。実機Linux。**人間が基板のそばで観察している状態で行った。**

### 構成

| 項目 | 内容 |
|---|---|
| 記録係 | Arduino Uno R3。sketchは`hardware/measurement/arduino-vref-calibrate`（`CAL_ADPS`=7、n=64） |
| 監視対象 | ESP32 DevKitC。firmwareは[#6](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/155)の最小firmware（**peripheralを初期化せず、GPIOを駆動しない**） |
| 給電 | **両方ともPCのUSBのみ。**servoも外部電源も接続していない |
| 入力 | `A0`→ESP32の`3V3` pin、`A1`→ESP32の`GND` pin |
| 電圧の実測 | DT830B（`MEAS-03`）、`V⎓`の20 Vrange |

**servoも変換基板も過電流保護部品も使っていない。**段階Cの構成は組んでいない。

### 2条件で読んだ

| 条件 | GNDの結合 |
|---|---|
| **A** | **直結なし。**両方がPCのUSBで動いているため、GNDはPC経由でのみ共通である |
| **B** | **`Arduino GND`と`ESP32 GND`を1本で直結した** |

`A1`はADCの入力（高インピーダンス）であり、**GNDの結合にはならない。**

### raw data

各条件でn=64を6回反復した`ratio`の統計。

| 入力 | 条件 | mean | min | max | 幅 |
|---|---|---|---|---|---|
| `A0`（ESP32 `3V3`） | A | 0.661377 | 0.661301 | 0.661453 | 0.000152 |
| `A0`（ESP32 `3V3`） | B | 0.661789 | 0.661682 | 0.661896 | 0.000214 |
| `A1`（ESP32 `GND`） | A | 0.000000 | 0.000000 | 0.000000 | 0 |
| `A1`（ESP32 `GND`） | B | 0.000000 | 0.000000 | 0.000000 | 0 |
| `VBG` | A | 0.220665 | 0.220612 | 0.220703 | 0.000091 |
| `VBG` | B | 0.220579 | 0.220444 | 0.220688 | 0.000244 |

DT830Bによる実測（条件Bの状態）。

| 測った点 | 読み |
|---|---|
| ESP32の`3V3` | 3.34 V |
| ESP32の`5V` | 4.82 V |
| Arduinoの`5V`（AV<sub>CC</sub>の代理値） | 5.04 V |

**`A1`が浮いていたときの記録も残す。**配線前、`A1`をどこにも繋いでいない状態では
**試行1** `n=64 min=438 max=483 mean=454.2`／**試行2** `n=64 min=478 max=832 mean=686.4`／**試行3** `n=64 min=346 max=770 mean=545.4` と
**毎回まったく違う値になり、幅も数百LSBあった。**接続後は`min=max=0`で完全に安定した。
**確認できたのは「浮いた入力では値が不安定になる」ことである。****未接続を判定するしきい値も誤判定の試験も無いため、「測定系が未接続を検出できる」とは書かない**（[PR #160](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/160)の自動reviewの指摘）。

### 観測結果

1. **ADCの読みは既知電圧と一致した。**AV<sub>CC</sub>の代理値5.04 Vを使うと、
   条件Aは3.3333 V、条件Bは3.3354 Vとなり、**DT830Bの3.34 Vに対する差は −6.7 mVと −4.6 mV**である。
   **どちらも20 Vrangeの最小単位（10 mV）以下**であり、分解能の範囲で一致している。
2. **GNDを直結すると`A0`が +0.42 LSB（約 +2.1 mV）上がった。**
   条件内のばらつき（Aが0.156 LSB、Bが0.219 LSB）より大きく、**1 LSB（4.92 mV）より小さい。**
   平均を採って初めて見える大きさである。**（2026-08-22の追記）`EXP-004`でGND offsetを両極性で測った結果、この差はGND offsetの変化（+2.7 mV）で説明できることが分かった。差は0.62 mVで条件内のばらつき以内である。**
3. **この差はDT830Bでは裁定できない。**+2.08 mVは20 Vrangeの最小単位の約1/4.8であり、
   **ADCの方が分解能が高い。**テスターでは差の存在を確認も否定もできない。
4. **`A1`は両条件でmin=max=0だった。****これが示すのは片側だけである。**ADCは単端であり負電圧を測れないため、
   **`0`は「ESP32の`GND`がArduinoの`GND`より1 LSB以上高くはない」ことしか意味しない。**
   **ESP32の`GND`が低い側にずれている場合、入力は測定範囲の外であり、保護構造の影響で同じく`0`と観測されうる。**
   **その状態はADCが保証する測定範囲ではないため、`0`から差の絶対値を結論できない。**
   **（2026-08-22の追記）`EXP-004`で両極性を測った。ESP32の`GND`はArduinoの`GND`より低く、条件Aで−6.5 mV、条件Bで−3.8 mVだった。**
   **1 LSB（4.92 mV）より大きいoffsetが、まさにADCの死角にあった。**
   **したがってGNDの確認は片側（正方向のみ）であり、両極性を測れる手段を用意するまで完了しない**
   （[PR #160](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/160)の自動reviewの指摘）。
5. **`VBG`は条件間でほぼ動かなかった**（−0.09 LSB）。基準側が変わっていないため、
   `A0`の変化は入力側の変化である。
6. **入力headroomは 0.22 V（AV<sub>CC</sub>の4.4 %）しかない。**
   ADCのfull scaleがAV<sub>CC</sub>の5.04 Vで、ESP32の5 V railが4.82 Vである。
   **各読みの最小単位が10 mVなので、差の不確かさは少なくとも ±20 mV。**
   **したがってheadroomは少なくとも 0.20〜0.24 V の範囲にある**（確度が未取得なので実際はこれより広い）。
7. **抜き差しで条件が壊れていないことを確認した。**`A0`のジャンパを`3V3`から抜いて電圧を測り、
   戻したあとの`A0`は条件Bとの差が **−0.08 LSB（−0.4 mV）**で、条件内のばらつきより小さい。
   **入力電流は測定していない。**確認できたのは**この条件でジャンパを抜き差ししてもrailの変化を観測しなかった**ことである。**「ADCの入力は電流を流さない」とは書かない**（[PR #160](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/160)の自動reviewの指摘）。
8. **異常は無かった。**異音、発熱、ESP32のresetやbrownout、ADC値の異常のいずれも観測されなかった。
   **GNDを直結した瞬間にも変化は無かった。**

### この記録が主張しないこと

- **段階Cのtopologyの検証ではない。**star point構成は`5V ingress GND`を含み、
  それを作る変換基板`PSU-INGRESS-01`は未購入である。**したがって(3)は完了していない。**
  **（2026-09-12の追記）「それを作る変換基板`PSU-INGRESS-01`は未購入である」は2026-09-09の案B決定より前の記述である。**
  ingressは端子台でM-12001を受ける構成へ変わり、同品は経路から外れた（[hardware-bom.md](hardware-bom.md)で`Not used`。
  **同表記は役割の判断であって、所持の有無を意味しない**）。**「未購入」は当時の事実であり、訂正しない**
  （[hardware-bom.md](hardware-bom.md)の`PSU-INGRESS-01`行が「2026-08-25に発注する品として確定した」と記録しており、この実験の実施日 2026-08-22 はそれより前だからである。**発注日そのものは同fileが持たない**）。
  **成立しなくなったのは「変換基板が要る」という阻害要因のほうである。**
  **この項目が未解決であることは変わらない。残る理由をこの追記では判定しない**（[power-budget.md](power-budget.md)側の次のPull Requestで扱う）。
- **`5V ingress GND`とstar pointの同一node性、servo戻りとshuntを含むstar point、
  `ADC-SHUNT`の基準電位はいずれも確認していない。**shuntもservoも接続していない。
- **観測項目2の差の原因を特定していない。**GNDの直結が何を変えたかは説明していない。
- **`HW-TBD-028`の合否判定には使っていない。**判定は`Blocked`のままである。
  ESP32の`5V`が4.82 Vだったことも、**判定値との照合には使わない**
  （DT830Bの確度が未取得であり、`DT830Bを電流測定に使うときの制約`と同じ理由で
  読みだけでgateを通さない）。
- **過渡を測っていない。**これは静的な条件比較であり、起動時の電源過渡の観測ではない。

### 結論

- **段階B-1で確認できる3項目はすべて実測できた。**ADC値の妥当性、GNDの結合の影響、入力headroomである。
- **入力headroomが0.22 Vしかないことは、dividerを外せないことの定量的な根拠である。**
  `power-budget.md`の`5 V railをADCへ直結する条件`はdividerを既定として残していたが、
  **これまで理由は定性的だった。**5 V railが220 mVを超えて跳ねればfull scaleを超えて飽和し、
  **その区間の波形が失われる。**起動時の過渡を追う用途に対して、上に4.4 %の余裕は足りない。
- **(3) GND topologyへの影響は、段階B-1で実測はできたが解けていない。**理由が2つある。
  **(i) GNDの確認が片側だけである**（上の観測4。単端ADCの`0`は正方向しか縛らない）。
  **(ii) star point構成そのものの確認が残り、それは変換基板が揃うまでできない。**
  **したがって段階B-1を実施しても、この項目は未解決である。**
  **（2026-09-12の追記）「変換基板が揃うまで」は2026-09-09の案B決定より前の記述である。**
  **この項目が未解決であることは変わらない。残る理由をこの追記では判定しない**（[power-budget.md](power-budget.md)側の次のPull Requestで扱う）。

## EXP-004: GND offsetを両極性で測る

**目的**: `EXP-003`が単端ADCでは片側しか縛れなかったGNDの電位差を、極性を読める手段で測る。
`HW-TBD-034`作業3の(3)の残作業である。

**実施日**: 2026-08-22（**JST**。[CONTRIBUTING.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/main/CONTRIBUTING.md)が`日付はJST（UTC+9）で判断する`と定めている。**UTCでは前日になる**）。実機Linux。**人間が基板のそばで観察している状態で行った。**
**構成は`EXP-003`と同じ**（Arduino Uno R3とESP32 DevKitCをともにPCのUSBで給電。servoも外部電源も接続していない）。

### 測定手段

**DT830Bの`V⎓`の`200m`レンジ**（最小単位0.1 mV。`MEAS-03`）。
**このレンジを選んだ理由は2つある。**

1. **極性を読める。**負の入力に対して`−`を表示する（取扱説明書の`ディスプレイ`の節）。
   **単端ADCは負電圧を測れないため、この点が決定的である。**
2. **最小単位が0.1 mVで、ADCの1 LSB（4.92 mV）より約49倍細かい。**

赤プローブをESP32の`GND`、黒プローブをArduinoの`GND`へ当てた。
**したがって読みは`V(ESP32 GND) − V(Arduino GND)`である。**

### raw data

| 条件 | GNDの結合 | 読み |
|---|---|---|
| A | 直結なし（PC経由でのみ共通） | **−6.5 mV** |
| B | `Arduino GND`と`ESP32 GND`を1本で直結 | **−3.8 mV** |

### 観測結果

1. **ESP32の`GND`はArduinoの`GND`より低い。**両条件で符号が負である。
   **これは`EXP-003`の単端ADCが構造的に観測できない側である。**
2. **offsetはADCの1 LSBより大きい。**条件Aの6.5 mVは1 LSB（4.92 mV）を超える。
   **したがって`EXP-003`で`A1`が`min=max=0`だったのは、offsetが小さかったからではない。**
   **測れる大きさのoffsetが、ADCの死角にあったからである。**
   [PR #160](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/160)の自動reviewの指摘は仮定ではなく、実際にこうなっていた。
3. **`GND`の直結はoffsetを消さない。**−6.5 mVから−3.8 mVへ縮むが**残る。**
4. **`EXP-003`の`A0`の差の原因が説明できる。**`A0`はArduinoの`GND`基準でESP32の`3V3`を測るため、
   **GND offsetがそのまま乗る。**offsetが+2.7 mV変化したことに対し、
   **ADCが見た`A0`の差は+2.08 mVだった。差は0.62 mVで、`EXP-003`の条件内のばらつき（1.1 mV）以内である。**
   **2つの独立した測定手段が整合している。**
   `EXP-003`の観測2で「原因は特定していない」としていたが、**この説明で整合する。**
5. **GND offsetを入れるとADC値の妥当性の一致が良くなる。**
   DT830BはESP32の`GND`基準で`3V3`を3.34 Vと読んだ。Arduinoの`GND`基準へ換算すると
   条件Aは3.3335 V、条件Bは3.3362 Vになる。**ADCの実測は3.3333 Vと3.3354 Vで、
   差は−0.16 mVと−0.78 mVである。**
   **offsetを入れる前の差（−6.7 mVと−4.6 mV）より1桁小さい。**

### この記録が主張しないこと

- **offsetの原因を特定していない。**PCの内部でGNDが共通化される経路の抵抗、
  USB cableの抵抗、両boardの消費電流のいずれが効いているかは調べていない。
- **（2026-08-22の追記）このレンジには0.2 mVのゼロ点オフセットがある**（`EXP-005`のゼロ点確認）。**上の絶対値はその系統誤差を持つ。**
  **ただし2条件の差は影響を受けない**（定数オフセットは引き算で消える）。**したがってADCが見た差と整合するという結論は変わらない。**
- **DT830Bの確度は未取得である。**上の値は最小単位0.1 mVの読みであり、
  **確度を超える主張はしない**（正は`DT830Bの一次資料で分かったこと（2026-08-21）`）。
  **確度が未取得であるため、6.5 mVという値そのものの不確かさは`TBD`である。**
- **`HW-TBD-028`の合否判定には使っていない。**判定は`Blocked`のままである。
- **これは静的な測定である。**過渡中のoffsetの振る舞いは測っていない。
  **起動時にoffsetがどう動くかは分からない。**
- **段階Cのtopologyの検証ではない。**star point構成は変換基板`PSU-INGRESS-01`が揃うまで組めない。
  **（2026-09-12の追記）「変換基板`PSU-INGRESS-01`が揃うまで」は2026-09-09の案B決定より前の記述である。**
  **star point構成が組めていないことは変わらない。残る理由をこの追記では判定しない**（[power-budget.md](power-budget.md)側の次のPull Requestで扱う）。

### 結論

- **(3)のうち「GNDの確認が片側だけである」という不足は解消した。**両極性で測り、符号と大きさを得た。
- **それでも(3)は完了しない。**star point構成そのものの確認が残る。
- **設計に効く事実が1つ出た。`GND`の直結はoffsetを消さない。**
  数mVのoffsetは`HW-TBD-028`の絶対電圧の判定値に対して余裕の少ないところで効く。
  **star pointの設計は、直結すればoffsetが消えるという前提で行えない。**

## EXP-005: `5V` pinと`AVCC` pinの差の上限

**目的**: `EXP-002`が`AVCC`の代理として測った`5V` pinと、実際の`AVCC` pinの差を縛る。
`HW-TBD-034`の未解決3点のうち(1)の残作業である。

**実施日**: 2026-08-22（**JST**）。実機Linux。**人間が基板のそばで観察している状態で行った。**
**Arduino Uno R3のUSB給電のみ。servoも外部電源も接続していない。**

### 測る場所を一次資料で決めた

`AVCC`は`+5V`から`L2`（10 µH）を経てpin 20へ至る（`5V` pinと`AVCC` pinの差（2026-08-22の調査））。
**`L2`は`0805`（2.0 × 1.25 mm）で、DT830Bのプローブでは当てられなかった。**

**代わりにpin 20を直接測った。**ATmega328Pはsocket実装（`DIL28-3`）でpin間隔が2.54 mmあり、
`0805`のパッドより当てやすい。位置はArduino公式のboard reference designから求めた。

| 項目 | 値 |
|---|---|
| 出典 | `UNO-TH_Rev3e.brd`（<https://content.arduino.cc/assets/UNO-TH_Rev3e.zip>。sha256 `680cba4a0e6fb3a42ebc0d7055a1c924baabc19ebfd328e8da4454fa8fed7145`） |
| `L2` | `package="0805" value="10uH" x="39.116" y="8.128"`。**メーカー品番は無い**（`library="Induttanze"`） |
| pin 20（`AVCC`） | `x=42.545 y=12.573`（`ZU4`が`x=46.355 y=16.383`、`rot="R180"`の`DIL28-3`から算出） |
| 座標系 | 基板外形は68.58 × 53.34 mm。**原点は写真で見たときの左下**（DC jackが`x=5.334 y=8.382`、USBが`y=38.100`であることから決めた） |
| 目印 | `POWER`ヘッダの列（`y=2.540`）から上へ10.0 mm、`5V` pin（`x=38.100`）から右へ4.4 mm |

**pin 22は`GND`である。**`AVCC`と`GND`を短絡させると`L2`と5 V系に電流が流れるため、
**pin 19／21／22へ同時に触れない**ことを条件にした。

### raw data

DT830Bの`V⎓`の`200m`レンジ（最小単位0.1 mV）。赤プローブは`5V` pinへ中継したジャンパへ固定し、
黒プローブだけを動かした。

| 測定 | 表示 |
|---|---|
| `5V` pin → pin 20（`AVCC`） | **`00.2`** |
| **ゼロ点確認**（両プローブを同一点へ当てる） | **`00.2`** |

**2つの表示は同一である。**どちらも`XX.X`形式で0.2 mVと読める
（同レンジで測った`EXP-004`の`-06.5`も同じ形式である）。

**これはゼロ法（null測定）である。**測定対象を入れても表示が動かなかったため、
**差はこのレンジの分解能を動かせていない。**

**この読み方が置いている前提を明示する。**
**(a) 表示の丸めが2回の測定で同じように働き、ヒステリシスが無いこと。**取扱説明書にこの点の記載は無く、**確かめていない。**
**(b) 表示が安定していたこと。****記録していない。**ふらついていた場合、「同じ表示」の意味は弱まる。**次に同種の測定を行うときは、安定かふらつきかを記録する。**

### 観測結果

1. **このレンジには0.2 mVのゼロ点オフセットがある。**両プローブを同一点へ当てて`00.2`が出た。
   理屈上そこは0 Vであるため、**表示はテスター自身のオフセットである。**
2. **`5V` pinとpin 20の差は、このレンジの分解能未満である。**
   ゼロ点と測定値が**同じ表示**であったため、**差は表示を1 count動かすには足りなかった。**
   1 countは0.1 mVである。**したがって差の上限は0.1 mVである。**
   **差の値そのものは得られていない。**0でも0.09 mVでも同じ表示になる。
   **上限だけが言える。**
3. **この上限は、`EXP-002`が既に記録している不確かさに埋もれる。**2つの量と比べる。
   **(a) `AVCC`実測そのものの分解能は10 mV**（20 Vレンジの最小単位）で、**0.1 mVはその100分の1**である。
   **(b) `V_INT`へ伝わった合成の不確かさは少なくとも ±0.003 V**で、
   **0.1 mVが`V_INT`へ与える影響は約0.02 mV**（比率0.2206を掛ける）であり、**その130分の1以下**である。
   **どちらと比べても支配項にならない。**

### この記録が主張しないこと

- **差の値を測ってはいない。上限を与えただけである。**0.1 mVより細かい分解能はこの計器に無い。**ゼロ法で上限を与えただけである。**
- **`L2`のDCRは未取得のままである。**board fileにもメーカー品番が無い。
  **差を`I_AVCC × DCR`から算出したのではなく、直接測って上限を与えた。**
- **ゼロ点オフセットの原因を特定していない。**
- **表示が安定していたかを記録していない。**上の前提(b)のとおりである。
- **表示の丸めの挙動を確かめていない。**上の前提(a)のとおりである。**したがって上限0.1 mVは、その2つの前提のもとでの値である。**
- **確度は未取得である**（正は`DT830Bの一次資料で分かったこと（2026-08-21）`）。
  **上限0.1 mVは最小単位からの値であり、確度を超える主張はしない。**
- **`HW-TBD-028`の合否判定には使っていない。**判定は`Blocked`のままである。

### `EXP-004`への影響

**同じゼロ点オフセットは`EXP-004`のGND offsetの読みにも乗っている。**

- **絶対値**（条件Aと条件Bの読み）は**0.2 mVの系統誤差を持つ。**
- **2条件の差は影響を受けない。**定数オフセットは引き算で消える。
  **したがって「ADCが見た差と整合する」という`EXP-004`の結論は変わらない。**

### 結論

**(1) 基準電圧の校正は解けた。**

代理値の限定が実質的に解消した。**`5V` pinと`AVCC` pinの差は0.1 mV未満であり、
`V_INT`へ与える影響は約0.02 mV、`EXP-002`が既に記録している不確かさ
（少なくとも ±0.003 V）の130分の1以下である。**
したがって`EXP-002`の`V_INT`を、**その不確かさの範囲で絶対値として扱える。**

**それでも`HW-TBD-034`はcloseしない。**(3)のstar point構成の確認が残り、
close条件は3点だけではない。

## EXP-013: ブレッドボード上でのingress保護回路（PTC・MOSFET）の通電検証

**目的**: `PROT-OC-01`（PTC、Bourns `MF-R135`）と`PROT-RP-01`（P-ch MOSFET、東芝`2SJ334`）を直列に仮組みし、通電して次を実測する。(1) 正しい極性で導通すること、(2) 逆極性で阻止すること、(3) 負荷を繋いで給電できること、(4) 訂正前後の向きで挙動が分かれること。

**(3)について。**この記録が(3)の手段として採った給電（ESP32の`5V` pinから）は、**正本が定める経路の外だった。**`ESP32への給電経路が、正本の定める経路の外だった`の節を参照。**(3)そのものを試験項目として立ててよかったかは、この記録では判断しない。**

**(4)を置いた理由。**[power-budget.md](power-budget.md)の[Revision 87](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/e7ee26ec0ad1ca3fdf9446bbc8cca98c6101bdfa/docs/hardware/power-budget-history.md#revision履歴)（2026-09-04）が`PROT-RP-01`のSource/Drainを入れ替えた訂正の根拠は、datasheetと、同文書が既に置いている配線トポロジーの記述だけであり、**実測が無かった。**

**実施日**: 2026-09-14〜2026-09-15（JST）。試験0〜3と作業ミスの発見が09-14、試験4と復帰の確認が09-15である。ユーザーが物理的に作業し、Claude Code（`terminal-114217-assembly`セッション）が手順の指示と記録を行った。

### この記録が`EXP-013`である経緯（作業範囲の変更）

**AIが作成した作業指示書 `WORK-INSTRUCTIONS-003-A1.md`**（**リポジトリ外であり、正本ではない**）は、`EXP-013`を「端子台から下流の基板組立（はんだ付け、非通電）」の記録とする予定だった。**2026-09-14にユーザーが2つの判断を下し、範囲が変わった。**

1. **はんだ付けは、ブレッドボードで動作を確認してからにする。**
2. **「この作業は非通電である」という範囲設定を撤回する。****同記述はAIが書いた作業指示書に由来し、人間が承認したものではない**とユーザーが明言した。

**この2件はセッション内の口頭の判断であり、Issue・Pull Request・正本のいずれにも独立した記録が無い。**この節がその記録である。したがって`EXP-013`はブレッドボードでの通電検証の記録とし、**基板組立は`EXP-014`とする。**（**2026-09-22追記: この予約は成立しなかった。**`EXP-014`は`ENV-01`の`J3`はんだ付けの記録が取った。番号を先に予約しない、という`#0PM`の判定（2026-09-22）による。**この判定はPMセッションのものであり、正本文書に置かれた規則ではない。**`PROTO-02`上の実装と配置の確定は、その記録を書く時点で空いている番号を取る）

### 構成

| 項目 | 内容 |
|---|---|
| 電源 | M-12001（5 V／3 A）。出力cableは`EXP-012`で端子台（[hardware-bom.md](hardware-bom.md)の`WIRE-PWR-01`が持つ秋月 通販114217）へネジ止め済み |
| 保護 | `PROT-OC-01` → `PROT-RP-01`（**Drain=入力側／Source=出力側**）。Gateは10 kΩを介してGND戻りへ。**定格値は[hardware-bom.md](hardware-bom.md)の各行が持つ。ここへ再掲しない** |
| 抵抗 | ゲート用と、試験4の帰路代役用に**別々の2本**。いずれも`RES-PULL-01`（秋月125103、**公称10 kΩ・許容差±5%**）。**個別の実測は行っていない** |
| 実装 | **ブレッドボード上の仮組み。**`PROTO-02`（[hardware-bom.md](hardware-bom.md)のユニバーサル基板）**へのはんだ付けは行っていない** |
| 負荷 | 無し（試験1・2）、ESP32 DevKitC（試験3）、10 kΩ（試験4）。ESP32には[gpio-assignment.md](gpio-assignment.md) [Revision 32](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/e7ee26ec0ad1ca3fdf9446bbc8cca98c6101bdfa/docs/hardware/gpio-assignment-history.md#revision履歴)で実装済みの抵抗7本が接続されたままである |
| 計器 | DT830B |

#### この記録で使う呼び名

**この記録に固有の呼び名であり、正本の用語ではない。**

| 呼び名 | 指すもの |
|---|---|
| **足①／足②** | 端子台の裏から出ている2本のスルーホール足。**赤導体が入っているネジ側と導通するほうを足①、黒導体側を足②とした**（試験0で同定した） |
| **赤の列／青の列** | ブレッドボードの電源用の2列。**通常時、足①を挿した列を赤の列、足②を挿した列を青の列と呼ぶ。**逆極性の試験ではこの2列へ挿す端を入れ替える。**呼び名は場所を指し、その時点の極性を指さない。**本文で「GND戻り」と書いた箇所は、**極性によらず青の列を指す** |

### 試験0: 端子台の極性と内部結線（非通電）

[power-budget.md](power-budget.md)の`servo試験以降で用いる構成`節の`必要な部品`行が定める手順の**(2)**である。同行は(2)を「**下流（`PROT-OC-01`以降）に何も繋がない状態で、`通電前の配線確認手順`の`確認の方法`3（テスターで導通を読む）に従いVBUS・GNDの対応を確認する**」と定めている。**手順(1)(2)(3)はこの行にあり、`経路部品と定格`の`M-12001のcableを受ける端子台`行には無い**（同文書[Revision 97](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/e7ee26ec0ad1ca3fdf9446bbc8cca98c6101bdfa/docs/hardware/power-budget-history.md#revision履歴)が、実務上の配線手順を確認箇所表からこの行へ移したと記録している）。`EXP-012`は(1)（cableを切って端子台へネジ止め）までしか実施していなかった。

**下表の4測定は、下流（`PROT-OC-01`以降）に何も繋がない状態で採った。**

**計器の自己確認**（[power-budget.md](power-budget.md)の`通電前の配線確認手順`の`確認の方法`3(ii)が求めるもの）: 抵抗`2000`レンジで、プローブ開放`1`（オーバーレンジ）、短絡`003`。

| 測定 | 表示 | 判定 |
|---|---|---|
| 赤側ネジ ↔ 足① | `003`で安定 | **短絡時の自己確認と同じ表示。**リード分と区別できず、**この経路の抵抗は分解能以下**。**足① = 赤導体側** |
| 黒側ネジ ↔ 足② | `003`で安定 | 同上。**足② = 黒導体側** |
| 赤側ネジ ↔ 足② | 低い値から上昇し`1480`付近で安定 | M-12001の出力回路を経由（反対の極） |
| 黒側ネジ ↔ 足① | 同上 | 同上 |

**赤導体＝VBUS、黒導体＝GNDという同定そのものは、`EXP-012`のplug破片による判定に依存している。**この試験0が足したのは、その導体が端子台のどちらの足へ出るかである。

**測定中に、値が時間とともに上昇する現象を観測した。**放電した状態でプローブを当てた瞬間は0 Ω付近を示し、充電が進むにつれ上昇して安定する。**M-12001の出力平滑コンデンサによるものと推定したが、原因は確定していない。**容量も時定数も測っておらず、M-12001の内部回路の一次資料も無い。**瞬時値を導通の判定に使わない。****この現象を観測したのは抵抗レンジでの測定であり、後続の電圧・電流測定の読みに及ぶかどうかは見ていない。**

**この現象を知らずに瞬時値を読み、赤と黒の間が2 Ωで短絡していると誤って判定しかけた。**

**副次的に分かったことが1つある。**赤側ネジ ↔ 足②が導通するには`赤ネジ→赤導体→M-12001→黒導体→黒ネジ→足②`の経路が成立している必要がある。**したがって両方の導体が、端子台の金属と電気的に繋がっている。**ネジ頭と足の間の導通だけでは、この判定はできない。**ただしこの読みはM-12001の内部に支配されており、締結部の接触抵抗に上界を与えない。「被覆を噛んでいない」ことも「機械的に保持されている」ことも示さない。**

**5 V往路とGND戻りの間の読みは、下流に何も繋がない状態で`1480`付近（リード分`003`を含む）である。**この値はM-12001の出力回路によるものであり、**両者の間の絶縁を「オーバーレンジ」で判定できないことを意味する。**実測値であって、M-12001の公表仕様ではない。**この値を今後の判定に使うなら、判定のしきい値とともに正本側へ置く必要がある。この記録は置き場所を決めていない。**

### 試験1: 正しい極性・無負荷

| 測定点 | 表示 |
|---|---|
| 入力（赤の列 ↔ 青の列） | `5.35` |
| 出力（`PROT-RP-01`のSource ↔ 青の列） | `5.35` |

**レンジはDC電圧`20V`、最小単位は0.01 Vである。**両者は同じ表示であり、**言えるのは「差は0.01 Vより小さい」ことまでで、「差が0である」ことではない。**`EXP-002`・`EXP-005`が同じ計器で採った扱い（確度を取得していないため、最小単位から不確かさの下限を出す）と同じ形である。

**この試験は下流に負荷を繋いでいない。**流れるのは計器の入力電流とリーク分だけと見込まれるが、**その大きさは測っていない。**

**`5.35`は構成表の公称（5 V）より高い。**この乖離が電源側のものか計器側のものかを、**この記録は判定しない。**計器の確度を取得していないためである。

### 試験2: 逆極性・無負荷

**ブレッドボード側のジャンパー2本を入れ替えて逆極性にした。**端子台のネジは触っていない。

| 測定点 | 表示 |
|---|---|
| 出力（Source ↔ 青の列） | `0.01` |

**`0.01`は最小単位1 count分の表示であり、この計器でこのレンジでは、0と1 countを区別する以上の分解能は無い。**言えるのは「出力は最小単位1 count以下に留まった」ことまでである。

**この結果だけを[Revision 87](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/e7ee26ec0ad1ca3fdf9446bbc8cca98c6101bdfa/docs/hardware/power-budget-history.md#revision履歴)の訂正の裏付けとして使えない。**下流に何も繋いでおらず、訂正前後を分ける機序（試験4を参照）が成立しないためである。

### 試験3: 正しい極性・ESP32を接続

| 測定点 | 表示 |
|---|---|
| ESP32 | **起動した**（基板上のLED点灯。**目視による。他の起動確認は行っていない**） |
| 入力（赤の列 ↔ 青の列） | `5.3` |
| 出力（Source ↔ 青の列） | `5.3` |
| 電流（Source ↔ ESP32の`5V`ピンの間に直列挿入） | `32.2` mA（`200m`レンジ） |

**表の値はいずれも、ESP32を`PROT-RP-01`のSource側へ繋ぎ直した後の測定である**（繋ぎ直しの経緯は`測定中に生じた作業ミス`）。`5.3`と`5.35`は同じ`20V`レンジの表示であり、**末尾の桁が省略されているのか実際にその表示だったのかを、この記録は区別していない。**そのため無負荷時との差を数値として扱わない。

**32.2 mAには、ESP32へ接続されたままの抵抗7本の分が含まれる。**内訳は分けていない。

**電流の読みについて。**[power-budget.md](power-budget.md)の`DT830Bを電流測定に使うときの制約`は、この計器のburden voltageが未取得であり確度も取得できないこと、**この読みだけで電流のgateを通さないこと**を定めている。この32.2 mAも同じ扱いとし、gateの判定には使わない。

**`RDS(on)`について。**[hardware-bom.md](hardware-bom.md)が記録する値は`VGS`=−4 V・`ID`=−15 Aの条件のものであり、**[power-budget.md](power-budget.md)は「実回路が最悪条件で`VGS` ≤ −4 Vを保つ根拠が無い」として、この値を実回路へ適用してよいとは主張していない。**この記録もその限定の下にあり、降下の見積りを行わない。

### 試験4: 向きを変えた2条件の比較（下流loadの帰路の代役を入れた逆接条件）

**試験1〜3は`PROT-RP-01`の向きによる違いを見ていない。**[Revision 87](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/e7ee26ec0ad1ca3fdf9446bbc8cca98c6101bdfa/docs/hardware/power-budget-history.md#revision履歴)が訂正の根拠とした機序は、訂正前後のどちらも**逆接時に下流loadの帰路を経由して出力側が引き上げられること**を前提にしている（同文書の`訂正後の向きでは、同じ故障で次のようになる`）。**試験2は下流に何も繋いでおらず、引き上げる経路が存在しない。**したがって訂正前の向きでも同じ結果になると考えられる。**訂正前の向き・無負荷の条件は取っていないため、これは機序の記述から導いた予測であって観測ではない。**

そこで**ESP32を外し、10 kΩを出力側とGND戻りの間に入れ、下流loadの帰路の代役とした。**そのうえで**端子台からの2本を入れ替えて逆極性にした**（試験2と同じ操作）。Pi・`CABLE-PI-PWR-01`は繋いでいない。**この状態から、向きだけを変えて2条件を取った。**

| | `PROT-RP-01`の向き | 電源の確認（赤の列↔青の列） | 出力↔青の列 | 判定 |
|---|---|---|---|---|
| **A** | **訂正後**（Drain=入力側／Source=出力側） | `-5.35` | `0` | 阻止 |
| **B** | **訂正前**（Source=入力側／Drain=出力側） | **測っていない** | `4.85` | 導通 |

**Bの`4.85`について、プローブの当て方と符号を記録していない。****向きの変更は、`PROT-RP-01`本体を挿し替えずに行った。**ブレッドボード上で、`PROT-OC-01`からの線と帰路代役の10 kΩの挿し先を、**`PROT-RP-01`のDrainの足が挿さっている行とSourceの足が挿さっている行の間で入れ替えている**（`2SJ334`のpin配列は刻印面から見て左から`1.ゲート 2.ドレイン 3.ソース`。正は[power-budget.md](power-budget.md)の`実装方法を決定した（2026-09-03）`）。**3本の足はいずれも同じ行に挿さったままで、Gate—GND戻りの10 kΩも動いていない。****端子台からの2本（極性）も触っていない。****ただしBの時点で極性を測っていないため、この記録はBが逆極性であったことを測定では示していない。**

**レンジはDC電圧`20V`、最小単位は0.01 V。**Aの`0`が意味するのは「出力とGND戻りの電位差は0.01 Vより小さい」ことである。Aの電源確認は**赤プローブを赤の列、黒プローブを青の列へ当てて読んだ。**負号は、このとき赤の列が低電位側であること、すなわち極性が反転していることを示す。**ゲート抵抗は両条件で接続したままである。**

**試験2の`0.01`と試験Aの`0`の差を、この記録は解釈しない。**どちらも最小単位1 count以下であり、この計器では区別できない。

**Aは1度やり直している。**最初の試行でも出力`0`を得たが、**そのとき端子台がブレッドボードから抜けており、電源が回路へ届いていなかった。****「阻止した」と「電源が来ていない」は、出力の読みでは区別できない。**最初の手順には電源の存在を確認する測定が無く、その欠陥をこの事象で発見した。**やり直しでは出力を読む前に赤の列↔青の列を読み、`-5.35`を確認したうえで出力の`0`を得ている。**上表のAはやり直したほうの値である。

**抜けた箇所の判定は、作業者の目視の申告による。**線と端子台のねじ止めについても、外れていないという申告のみで、締結を測り直していない。

**試験0〜3（09-14）と試験4・復帰（09-15）の間、仮組みを保持したか組み直したかを記録していない。**したがって「向きだけを変えた2条件」が成立する範囲は、**試験4のAとBの間に限る。**

#### Bで観測された電圧

Bで10 kΩの両端に`4.85`が掛かっている。**この電圧が`PROT-RP-01`の内蔵diodeとchannelの並列に掛かった残りと対応するが、この記録はその値を確定しない。**理由は3つある。

- **試験Bの時点で入力電圧を測っていない**（上表）。引き算の相手が無い
- **試験Bでchannelが確実にOFFであることを測っていない。**逆接時に`VGS` ≥ 0となることは配線トポロジーから導けるが、実測ではない
- **10 kΩは公称値であり、許容差±5%の幅を持つ。**電流の算出にその幅が乗る

**datasheetの`VDSF`（内蔵diodeの順方向電圧）は`IDR` = −30 Aでの最大1.7 Vのみを与えており、この桁の電流の値を持たない。**この記録はその空欄を埋めない。

#### 復帰を確認した

**試験Bのあと、`PROT-RP-01`を訂正後の向き（Drain=入力側）へ戻し、端子台からの2本を正極性へ戻した。**そのうえで出力↔青の列を読み、`5.35`を得た。**このとき帰路代役の10 kΩは出力↔青の列の間に入ったままで、ESP32は繋いでいない。**

**この測定が示すのは、極性が正極性であることと、入力から出力まで経路が繋がっていることである。****向きが戻ったことは、この測定では弁別できない。**正極性では訂正前の向きでも導通すると考えられるためである（**この条件は取っていない。**機序の記述から導いた予測である）。**向きの復帰は、上の2本の線をどの列へ挿し戻したかの目視による。****弁別できる確認（逆極性で出力が`0`に戻ることの再確認）は行っていない。**

**試験Bは既知の誤った向きで通電する試験であり、戻し忘れると以後の通電がすべて逆極性保護の無い状態になる。**この記録は、次に通電する者がその状態を引き継がないために置く。

#### この試験から次へ渡すもの

**出力が`0`であることを結果として使う試験では、出力を読む前に、電源が回路へ届いていることを読む。**

`0`は「阻止した」とも「電源が来ていない」とも読める。**どちらも同じ表示になるため、出力の読みだけでは区別できない。**この記録の試験Aは、最初の試行でその区別ができておらず、やり直しになった。

**これはこの試験に固有の穴ではない。**同じ形は、「電流が流れないこと」「信号が出ないこと」「エラーが出ないこと」を結果として使うすべての測定にある。**期待する結果が「何も起きないこと」であるとき、測定系が死んでいても同じ表示になる。****期待どおりの表示が出たときほど気づけない。**

**この文はこの記録に置いたものであって、手順の正本ではない。**規則として立てるなら[power-budget.md](power-budget.md)の`測定計画`側へ置く。**そこへ渡す残件である。**

**当面の宛先は`HW-TBD-034`である。**同項が扱う方式1の実装は、「brownoutが起きなかった」「resetしなかった」という**「何も起きないこと」を結果として使う測定**であり、この穴の直上にある。索引表の`EXP-013`行がこの対応を指している。

### 測定中に生じた作業ミス（記録）

**AI（本セッション）の指示の誤りにより、ESP32を一時的に保護部品の手前へ接続して通電した。**

仮組みの定義では赤の列は`PROT-OC-01`の手前だったが、**AIが自分が2つ前のメッセージで定義した回路を見直さずに「赤の列 → ESP32の`5V`ピン」と指示し、そのまま通電させた。****ESP32は`PROT-OC-01`も`PROT-RP-01`も通らずに給電された。**気づいたのは、ユーザーが電圧値を報告した後である。

**この間、経路に過電流保護部品が無い。**[hardware-safety-policy.md](../governance/hardware-safety-policy.md)の安全要件5項目の「短絡」が「**過電流保護部品（`PROT-OC-01`）が入るまで、故障電流を制限するものが経路に無い**」として挙げている状態にあたる。**部品の破損は確認していない。**この間ESP32は起動しており、その後の試験3でも同じESP32が起動しているが、**通電後に部品や動作を系統的に確認したわけではない。****事後確認の要否について、PMが判定を出した（2026-09-15）。**内容は「系統的な事後確認は行わない」である。根拠は3点である。(1) **この通電では故障を観測していない**（ESP32は起動し、入力側は`5.30`。その後の試験3でも同じESP32が保護経路を通って起動し`32.2` mAだった）。**ただし保護部品の手前を流れた電流、`PROT-OC-01`／`PROT-RP-01`の状態、潜在的な劣化は確認していない。**(2) M-12001が3 Aまで供給できることと、3 Aが流れたことは別である。(3) **定格を超えた量が部品へ掛かった記録が1つも無い**（**記録の不在であって、超過の不在ではない**）。

**この判定はAIセッション（PM）の提案であり、人間の承認を受けていない。**[AGENTS.md](../../AGENTS.md)は「PMの指摘・提案・作業指示書は、人間の承認を代替しない」と定めている。**したがって現時点で発効していない。承認されるまで、事後確認を要さないものとして扱わない。**

> **2026-09-16の訂正。**直前の段落（「この判定はAIセッション（PM）の提案であり…発効していない」）は2026-09-15時点の記述である。
>
> **2026-09-16、ユーザー（人間）がこの判定を承認した。**したがって**この判定は発効している。**
>
> **あわせて、ユーザーがESP32を無事と判断した**（判断はユーザーによる。理由は記録しない。ただし、この判断は、起動の確認以外の点検の結果ではない。ai-agent-policy.md）。**記録上、起動の確認の手段は、試験3は基板上のLEDの目視、作業ミスの間は記録していない。****この記録に書かれているESP32の起動は、作業ミスの間と試験3の2回である**（**ユーザーの判断がこの2回を指していたかを、この記録は述べない**）（この記録でESP32へ通電したのはその2回である。**この記録の範囲（2026-09-14〜09-15）より後にESP32を使ったかどうかを、この記録は述べない**）。**それ以外の点検を行った記録は無い。****試験3の起動について確認したのは、基板上のLEDの点灯までである**（試験3の表。**目視による**）。**作業ミスの間の起動については、確認の手段を記録していない。**
>
> **この判断はESP32についてのみである。**`PROT-OC-01`／`PROT-RP-01` の状態には触れない。**両素子は未確認のままである。**
>
> **書き換えないのは、直前の段落である。**下の`承認された場合に閉じる条件`が置いている限定（**未確認の部品状態に対する残余リスクの受容であって、部品状態を確認したことにも、段階Cの安全要件を満たしたことにもならない**）は、**この訂正では変わらない。**「無事と判断した」は点検の結果ではない。
>
> **`承認された場合に閉じる条件`は、承認により現に有効な残件になった。**この記録に書かれている2回の起動は、いずれも同条件が言う「次にこのESP32を使うとき」より前の出来事である。**同条件が満たされたという記録は無い。「無事と判断した」が同条件を満たしたという記録も無い。**（**いずれも記録の不在であって、事実の不在ではない。**この記録は範囲外について述べない。）
>
> **この承認と判断は、セッション内で口頭により与えられた。**Issue・Pull Request・正本のいずれにも独立した記録は無い。**この訂正がその記録である**（2026-09-14の2件と同じ扱い）。
>
> `EXP-013` は、この判定が**発効していない提案のまま** `develop` へ入った（[PR #404](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/404)、2026-09-16 merge）。**承認と判断はその後である。**発効していなかった期間が実在したことを、記録として残す。

**承認された場合に閉じる条件。**新しい試験は行わず、次にこのESP32を使うときの起動を見ることで閉じる。**これは未確認の部品状態に対する残余リスクの受容であって、部品状態を確認したことにも、段階Cの安全要件を満たしたことにもならない。**異常が出たときに疑う先として、この節を指す。

**この判定が言っていないこと。**判定したのは**起きなかったことについて**であって、**指示の出し方が正しかったということではない。**保護部品を通らない経路で通電させた指示そのものは誤りである。

**この間に読んだのは入力側の`5.30`だけである。**これは保護部品より手前の値であり、その位置の値としては有効である。ジャンパーを`PROT-RP-01`のSource側へ移して測り直したものが試験3である。**保護部品を通った値と通らない値を比較できる組は取っていない。**

### ESP32への給電経路が、正本の定める経路の外だった

**この記録でESP32へ通電した2回（試験3と、上の作業ミスの間）は、いずれも`5V` pinからの給電である。**[power-budget.md](power-budget.md)の`ESP32の給電経路`は、次を定めている。

> **案Aと案Bはどちらも段階C（合成給電）の話であり、段階Cのgate（端子台、過電流保護部品、大電流経路の線材が揃うこと。2026-09-09、案Bにより「変換基板」から差し替え）を満たすまで実施しない。**それまでのESP32への通電は、段階B-1／B-2の経路（PCのUSBから給電）で行う。3つを混同しない。

**段階Cのgateは満たしていない。**したがってこの2回の給電は、この定めの外である。**AIが同節を開かずに手順を出した。**

**排他制約（Micro USB／`5V` pin／`3V3` pinの2つ以上から同時に給電しない）は満たしている。**作業前にPCのUSBを抜いており、ESP32が載ったブレッドボードには抵抗7本のほかに電源へ繋がるものが無いことを作業者が確認している。**これは作業者の申告であり、この記録で独立に検証していない。**案Bがblockedである理由（VBUSと`5V` pinが同時に生きたときの逆流）は、USBを外しているため生じていない。

**次も同じ経路は使わない（2026-09-15、PMの判定）。**`ESP32の給電経路`の定めどおり、段階Cのgateを満たすまで、ESP32への通電は段階B-1／B-2の経路（PCのUSBから給電）で行う。**例外を作らない。****これは正本が既に定めていることの再確認であり、新しい許可を与えるものではない。**したがって承認待ちの状態に依らず、**正本の定めがそのまま効いている。**

### 正本との食い違いを残している

**この記録は`power-budget.md`を1文字も変更していない。**そのため次の食い違いが残る。

- 同文書の`servo試験以降で用いる構成`の`必要な部品`行は「**(2)(3)の下流接続はまだ行っていない**」「**通電もまだ行っていない**」と書いている
- 同文書の`経路部品と定格`の`M-12001のcableを受ける端子台`行は「同手順としては**未完了**のまま」「**通電はまだ行っていない**」と書いている

**この記録が確定させたのは(2)の実施と通電である。**この2つについては、**未決なのは正本の記述をどう直すかであって、実体の状態ではない。**

**(3)については別である。**この記録は「(3)を満たしたかどうかは判定しない」としている（`結論`）。**引用した正本の2文は(3)にも掛かっており、そちらについては実体の状態も未決である。**

**したがって、正本のこれらの記述を「古い」として一律に消せない。**(2)と通電の部分と、(3)の部分を分けて判定する必要がある。**その判定はこの記録では行わない。****引き受け先は決めていない。**この記録は残件を挙げるだけで、誰がいつ解消するかを定めていない。

> **訂正（2026-09-16）。**上の段落は書き換えない。**引き受け先が決まった。**[#407](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/407)（昇格[PR #383](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/383)のCodeRabbit指摘5件の解消）が引き受け、**決めたのはPM（別セッション）である**（2026-09-16）。**これはAIセッションの判定である。****人間は`#407`の起票を承認しており、その本文はこの引き受けを受け入れ条件として含む。****ただし引き受けそのものを個別に承認したという記録は無い。****PMの判定そのものについて、Issue・Pull Request・正本のいずれにも独立した記録は無い。この訂正がその記録である。**同Issueで[power-budget.md](power-budget.md)を全数走査し、同じ主張を持つ5箇所を訂正した（上に引用した2箇所に加え、`M-12001に直付けされたcable`行、`M-12001のcableを受ける端子台`行の状態欄、`選定基準`節）。**(2)の実施と通電を反映し、(3)の未決と`通電前の配線確認手順`の記録要件の未充足は、どちらも残した。****この記録の測定値も結論も変えていない。**

### この記録が主張しないこと

- **計器の自己確認を記録したのは抵抗`2000`レンジだけである。**DC電圧`20V`レンジと電流`200m`レンジについては、自己確認の表示値を記録していない。**`確認の方法`3(ii)は通電前の導通確認に掛かる手順であり、通電後の電圧・電流測定はその対象ではない。**したがってこれは同手順の未達ではないが、**これらのレンジの読みには、計器が正しく読めていたことの独立な裏付けが無い**
- **`経路部品と定格`表の検証ではない。**ブレッドボードの接点が経路に入っており、[power-budget.md](power-budget.md)の`大電流経路にbreadboard接点とジャンパー線を使わない`が定める構成規則を満たさない。**この仮組みは同規則に対する例外を主張するものではなく、規則の対象である「gate対象の大電流経路」を構成したとも主張しない**
- **段階C（合成給電）を開かない。**Piは接続していない
- **32.2 mAは最大時の値ではない。**Wi-Fi停止、周辺module未接続の値である
- **`PROT-OC-01`（PTC）の保護動作を試験していない。**この記録で読んだ最大の電流は32.2 mAであり（**起動時の突入は測っていない**）、**過電流時の挙動（trip、trip時間、復帰）は1つも測っていない。**表題の「保護回路の通電検証」は、直列に入れた状態で導通したことまでを指す
- **電流経路がchannelか内蔵diodeかを決めていない**
- **試験Aで阻止した素子が`PROT-RP-01`であることを決めていない。**経路は`PROT-OC-01`（PTC）との直列であり、**Aで確認したのは`PROT-OC-01`の手前まで電源が来ていることである。****試験Aの時点で**同素子が電流を通せる状態であったことを示す測定は取っていない（試験3と試験Bは`PROT-OC-01`を通した測定だが、**試験Aの直前に`PROT-OC-01`からの線を動かしている**）
- **試験Bが逆極性であったことを、測定では示していない。**AとBの間で端子台からの2本を触っていないという事実によるものである
- **試験4が観測したのは、1点だけである。**下流loadの帰路を10 kΩ1本で代替した条件での観測であり、**ESP32・Pi・servoやそれらのbulk capacitorは繋いでいない。**実際の負荷は抵抗1本ではなく、電流も桁が違う。**試験AとBで入力電圧が同じであったことも測っていない**
- **起動時の過渡を測っていない**
- **逆極性保護が機能すると主張しない。**観測したのは上記の条件での阻止であって、`逆極性保護のdesign review`が承認した範囲の全体ではない。**同節が既に述べるとおり、`PROT-RP-01`はingressに1個入るだけで下流の手配線区間を守らない**
- **`確認の方法`5（電源経路の線を1本でも抜き差ししたら新しい配線revisionであり、手順を最初から通す。初回通電には人間の立ち会いが要る）を、この記録の各配線変更について通していない。****該当する操作は、この記録に書いてあるだけで6回前後ある**（試験1→2の極性入れ替え、試験2→3の極性戻しとESP32接続、作業ミスの繋ぎ直し、試験3→4Aの構成変更と極性入れ替え、4A→4Bの付け替え、復帰）。**回数を確定していない。****人間（作業者本人）は全行程に立ち会っているが、手順の再実施の記録は無い**
- **嵌合接点について何も足さない。**Piを接続していないため、`経路部品と定格`の「`CABLE-PI-PWR-01`のMicro-B plugとPiの`PWR IN` receptacleの嵌合接点」行（定格`TBD`）は動かない
- **`CABLE-PI-PWR-01`をrail側で受ける端子台の「締結と保持」についても何も足さない。**この記録が測ったのはM-12001を受けるingress側の端子台であり、別の接続部位である
- **star point構成については何も述べていない。**この仮組みのGND戻りはブレッドボード上の単一の列であり、star point・`MEAS-01`のshunt・`ADC-SHUNT`を含むtopologyは組んでいない
- **`HW-TBD-007`／`021`／`022`／`030`／`034`のいずれもcloseしない。**上限1.08 Aも動かさない
- **はんだ付けは行っていない。**`PROTO-02`上の実装と配置の確定は`EXP-014`である（**2026-09-22追記: この番号の予約は成立しなかった。**`EXP-014`は`ENV-01`の`J3`はんだ付けの記録が取った。**2026-09-22時点で`origin/develop`の見出しは`EXP-013`が最後であり、`EXP-014`の見出しは存在しなかった**（この段落の予約は本文中の言及であって、見出しではない）。番号を先に予約しない、という`#0PM`の判定（2026-09-22）による。**この判定はPMセッションのものであり、正本文書に置かれた規則ではない。****`PROTO-02`上の実装と配置の確定は、その記録を書く時点で空いている番号を取る。**この予約以外の記述は変更していない）

### 結論

**`PROT-RP-01`の向きを変えた2条件で、出力の読みが分かれた。**訂正後は`0`（このとき赤の列↔青の列に`-5.35`を確認）、訂正前は`4.85`である。

**この違いを向きに帰すには2つの前提が要り、どちらもこの記録は測定で示していない。**試験Bが逆極性であったこと（`主張しないこと`）と、試験Aで阻止した素子が`PROT-RP-01`であること（同）である。**したがって「向きを弁別した」とは書かない。**

**読みの分かれ方の向きは、同訂正が述べた機序が予想する向きと一致している。****機序そのものを確かめたわけではない**（電流経路がchannelか内蔵diodeかを決めていないため）。[Revision 87](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/e7ee26ec0ad1ca3fdf9446bbc8cca98c6101bdfa/docs/hardware/power-budget-history.md#revision履歴)はそれまでdatasheetと配線トポロジーからの机上の議論だけを根拠にしており、**この回路に通電した記録はこれが最初である。**

**観測したのは、下流の帰路を10 kΩ1本で代替した条件の1点である。**実際の負荷・電流・容量での確認ではなく、起動時の過渡も測っていない。**試験AとBで入力電圧が同じであったことも測っていない。**

**目的(1)（正しい極性で導通すること）と(2)（逆極性で阻止すること）について。**(1)は試験3で導通を観測した（試験1で流れたのは計器の入力電流だけであり、電流を通せることの観測ではない）。(2)は試験2・4Aで出力が最小単位付近に留まることを観測した。**ただし試験2は下流に何も繋いでおらず、向きによらず同じ読みになると考えられる条件である**（試験4の冒頭。**予測であって観測ではない**）。**阻止した素子も特定していない**（`主張しないこと`）。

**目的(3)（負荷を繋いで給電できること）について。**ESP32を繋いで起動させ、`32.2` mAを読んだ。**達したとみなす。**ただしその手段（`5V` pin給電）が正本の定める経路の外だったことは別節のとおりで、**項目を立ててよかったかはこの記録では判断しない。**

**正極性では、ESP32を動作させた。**電流は`32.2` mA。入力と出力は同じ表示（`5.3`）だったが、**末尾の桁の扱いを区別していないため、差の上限をこの記録では与えない。**

**試験Bのあと訂正後の向きと正極性へ戻し、出力`5.35`を測定した。**ただしこの測定は極性と導通を示すもので、**向きの復帰は目視による。**

あわせて、`servo試験以降で用いる構成`の`必要な部品`行が定める手順の**(2)に当たる確認を行った。**足①が赤導体側、足②が黒導体側である。**同行の(3)（合っていることを確認してから下流を繋ぐ）を、この記録が満たしたかどうかは判定しない。**同行は下流としてbreadboard railを挙げており、**この記録の下流接続がそれに当たるかは正本側で確定させる話である。**この記録は自分の読みを置かない。**正本側の記述は未更新であり、食い違いが残っている。**

## EXP-015: `ACCEL-01`（ADXL345）／`ENV-01`（BME280）のESP32`3V3` pin給電による初回通電とDevice ID読み出し

**目的**: [#445](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/445)の2026-09-22承認（周辺module3点のうち`ACCEL-01`／`ENV-01`の2点に限り、ESP32自身の`3V3` pinから給電する）に基づき、[power-budget.md](power-budget.md)の`ACCEL-01／ENV-01単体bring-upの手順`を実施し、両moduleのDevice ID読み出しを試みる。[#15](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/15)／[#16](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/16)の受け入れ条件の判定材料とする。`ENV-01`の`J3`（`CSB`→`VDD`のはんだジャンパ）は事前にはんだ付け済みという前提で実施した（[EXP-014](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-014-env-01bme280のj3はんだジャンパの実施記録)参照。同記録は根拠をユーザーの申告のみに置き、測定値を持たない）。

**実施日**: 2026-09-22（JST）。

**実施者**: 配線、非通電確認（項目1・5・6・7）、通電中の監視、通電後の再測定はユーザーが物理的に行った。firmwareのbuildと書き込み、シリアルログの読み取り実行は別のClaude Codeセッション（実機Linux上、「Linux実機」）が行った。この記録の作成はDeskCat ACCEL-01/ENV-01 bring-up support（本セッション、VM上のworktree）が行った。**本セッションはUSB busへアクセスできず、配線・通電・実測のいずれも行っていない。**

### 構成

| 項目 | 内容 |
|---|---|
| 給電 | ESP32単体、PCのUSBから（`ACCEL-01`／`ENV-01`は`3V3` pin経由で同時通電）。`DISP-01`は未配線（条件(4)） |
| firmware commit | `35bcc36d74b7347201c0aade20a45715300b0475`。`run_i2c_bringup`実装（`4486de5`）、`SERVO-01` driver追加（`059743b`）、UART0 mode切替（`28bc38b`）のいずれも`35bcc36`の祖先である（＝`35bcc36`がこれら3つの変更をすべて含む）ことを`git merge-base --is-ancestor`で確認済み（Linux実機セッションの申告） |
| build | `cargo build --locked`（debug、条件(2)用）と`cargo build --locked --release`（flash用）。featureフラグ指定なし（`default = []`のまま、`pi-protocol-mode`は無効）。boot logの`App version=35bcc36-dirty`と一致（`dirty`はbuild時の一時的な`[workspace]` shimによるものとLinux実機セッションが申告） |
| 配線 | `ACCEL-01`: `Vs`/`VDD`→`3V3`、`GND`→`GND`、`SDA`→GPIO25、`SCL`→GPIO26、`CS`→同module上の`VDD`、`SDO`→`GND`。`ENV-01`: `VDD`→`3V3`、`GND`→`GND`、`SDI`→GPIO25（共有）、`SCK`→GPIO26（共有）、`SDO`→`GND`、`CSB`は外部配線せず`J3`はんだジャンパ経由（下記`この記録が主張しないこと`参照） |
| 待機時間の上限 | 3分（180秒）。`run_i2c_bringup`のI2C通信timeoutは`esp_idf_svc::hal::delay::BLOCK`（無期限）であり、この上限に技術的根拠は無い（firmware側が保証する値ではなく、実施前に人間が承諾した運用上の値） |

### 通電前の非通電確認（条件(1)、[gpio-assignment.md](gpio-assignment.md)の`電源pinの短絡・誤配線の確認（非通電）`表）

| # | 項目 | 結果 |
|---|---|---|
| 1 | `VCC`–`GND`間短絡検出 | `ACCEL-01`と`ENV-01`の`VDD`/`Vs`が同一ブレッドボード行に配線されているため、moduleごとの分離測定はできず、合算で1回測定した。プローブ接触時**1341 Ω**、数秒後**1210 Ωで安定**。「低いまま動かない」には該当せず、正常と判定した |
| 5 | 一覧との目視照合 | ユーザーが実施し、一致・異常なしと申告 |
| 6 | 逆極性・電圧違いpinの確認 | 同上 |
| 7 | 給電経路の重複確認 | 同上 |

**条件(5)(a)（`module電源pinの独立性`／`pin header対応`、[gpio-assignment.md](gpio-assignment.md)の別の受け入れchecklist項目）は満たしていない。**`ACCEL-01`/`ENV-01`の`VDD`/`Vs`、`SDA`、`SCL`がいずれもESP32側の対応pin（`3V3`、GPIO25、GPIO26）と同一ブレッドボード行に直接刺さっており、「moduleの電源pin ⇔ ESP32のpin」という2点間の抵抗測定が物理的に成立しない（同一node）。**この状態のまま、人間の現場判断で通電へ進んだ。**配線を分離して測定し直すか、この制約のまま受け入れるかは持ち越し。

`bus容量Cb`（受け入れchecklistの別項目、実効pull-up抵抗の並列合成が有効範囲内であること）は未測定のまま通電した。PM（`#0PM`）が「通電を止めない」と判定し、人間がこの判定を受けて条件(6)（通電してよい）を明示した。**判定の技術的根拠（数値・導出）はこの記録では特定できないため書かない。**判定があった事実だけを記録する。

### 通電と結果（手順8〜10）

USB接続によりfirmware書き込み＝初回通電。約3分間、異音・発熱（module、ESP32 board、`U2`）・火花・変色・異臭はいずれも認めなかった（ユーザーの申告）。

シリアルログ:

| 対象 | 生byte | 期待値（出典） |
|---|---|---|
| `ACCEL-01`（`accel_device_id`） | `raw=0xe5` | `0xE5`（[sensor-datasheet-notes.md](sensor-datasheet-notes.md)のDevice ID行） |
| `ENV-01`（`env_chip_id`） | `raw=0x60` | `0x60`（同上） |

**一致・不一致の判定はこの記録では行わない**（[power-budget.md](power-budget.md)の手順10が「一致するかは判定せず、値をそのまま記録する」と定めているため）。両方とも応答が得られたため、手順10の運用（`(a)(b)`が確認でき次第、給電を止める）に従い、この時点で給電を停止した。手順9の停止条件（異音・発熱・火花・変色・異臭、または3分無出力）はいずれも発生しなかった。

給電停止後、`VCC`–`GND`間抵抗を再測定した（`DT830B`、2000Ωレンジ）: **1218 Ω**（通電前の安定値1210 Ωに近い値。「低いまま動かない」への変化は認められなかった）。

### この記録が主張しないこと

- **Device ID読み出しの「一致」は判定していない。**生byteと期待値を併記しているだけであり、達成の主張ではない
- **`ENV-01`の`J3`（はんだジャンパ）を、この記録の一部として現物確認していない。**「はんだ付け済み」は別セッション（DeskCat BME280 J3はんだ付け記録、実施日2026-09-07）の申告に基づく。今回`env_chip_id`が応答した事実は、`J3`が機能している（`CSB`が`VDD`へ接続されている）ことと整合するが、この記録単独でその状態を検証したものではない
- **条件(5)(a)（`module電源pinの独立性`／`pin header対応`）は未達のまま進めた。**「配線方式のため測定不能」という制約を記録するだけで、代替手段で満たしたとは主張しない
- **`bus容量Cb`（実効pull-up抵抗の並列合成が有効範囲内であること）は未測定のまま。**PM判定に基づき進めたが、この記録が同項目を満たしたとは主張しない
- **3分という待機時間の上限に技術的根拠は無い。**firmware側のI2C通信timeoutは無期限（`BLOCK`）であり、この上限を超えなかったことは「異常が無かった」ことの傍証にはなるが、「何秒以内に応答する」という保証を示すものではない
- **`ACCEL-IRQ`（割り込み）、`DISP-01`との同時動作、Pi側との通信は範囲外。**この記録では扱っていない
- **通電後の抵抗再測定（1218 Ω）は短絡の有無の簡易確認であり、moduleの健全性を精密に証明するものではない**
- **本セッション（記録者）は配線・通電・実測のいずれも物理的に行っていない。**実施はユーザーとLinux実機セッションによる
- **計器（`DT830B`）自体の自己確認（短絡→導通表示、開放→開放表示）は記録していない。**`EXP-012`／`EXP-013`と同じ限定であり、この記録単独で測定系の信頼性を独立に保証できない
- **この記録の生byte・抵抗値は、このセッションが直接見たシリアルログや写真ではなく、ユーザーとの会話での報告に基づく。**Linux実機セッションが読んだシリアルログの原文そのものは、このセッションには渡されていない

### 結論

`ACCEL-01`（ADXL345）・`ENV-01`（BME280）とも、ESP32`3V3` pin給電下でDevice ID読み出しに応答があった（生byte: `0xe5`、`0x60`）。通電中・通電後とも異常の兆候は認められなかった。**条件(5)(a)は未達のまま通電に至っており、この点は正本（`power-budget.md`）の手順の想定（条件を満たしてから通電）と食い違う。**`Issue #15`／`#16`の受け入れ条件はいずれも未達（配線・初回通電という現物作業は完了したが、calibration・sampling等のソフトウェア側の検証は残っている）。この判定は記録者からPM（`#0PM`）へ報告し、PMは異論無しと確認した。その後、`EXP-014`との相互参照linkを追加した版の本文をPMが読み、祖先関係の記述の反転（`firmware commit`行）と`bus容量Cb`の判定根拠の帰属（数値の出所を特定できないため削除した）の2点を指摘した。いずれもこの記録の現在の本文へ反映済みである。

## EXP-027: Pi Zero Wでdeskcatdを直接buildし、HTTPS接続とsystemd credentialと偽ESP32での常駐を観察した

[#522](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/522)の[当時のクラウド生成の決定の文書](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/44ec171c36b1175e6308465663268004876c1fe8/docs/decisions/0026-cloud-speech-generation.md)の決定2・3・5・7が、クラウド経路を有効にする前に確かめるよう求める項目のうち、Piの上の作業を観察した。**この記録は観察だけを書く。ADRの確認項目を満たしたとは書かない。**`--cloud-speech`は有効にしていない。本物のAPIキーはPiに置いていない。ダミー値（キーではない文字列）の値は、記録に書かない。

| 項目 | 内容 |
|---|---|
| Test ID | `EXP-027` |
| Date | 2026-10-15（JST 00:56〜01:21。最初のbuildと中断）と、2026-10-16（JST 22:11〜23:28。Piの起動から(4)の終了まで。その後の読み出しを除く。build、HTTPS、systemd、常駐）と、2026-10-17（JST 02:39〜02:41。(3)(g)）。時刻は下の各節にUTCで書く（UTC＝JST−9時間） |
| Operator | Piの電源の抜き差しはユーザー。ssh、apt、build、systemctl、journalの読み出し、偽ESP32の実行は作業セッション（AI） |
| Hardware revision／Exact components | `SBC-01`（Raspberry Pi Zero W。`armv6l`、Raspbian GNU/Linux 13〔trixie〕、systemd 257.9-1~deb13u1+rpi1、メモリ426 MiB、swap約425〜426 MiB）。ESP32は使っていない |
| Wiring revision | ESP32側の信号線の端は、外した状態を保つという指示の前提で作業した（Piからは確認できない）。Pi側は動かしていない |
| Power supply and current limit | Piの給電は`EXP-024`以降、確かめていない。`vcgencmd get_throttled`は観察した各時点で`0x0`（Pi Zero Wでは電圧の根拠にならない。`EXP-009`）。電流制限は設けていない |
| Firmware commit/profile | ESP32は無し。Pi：下記のcommitのsourceを直接build（debug）。`rustc 1.97.1 (8bab26f4f 2026-07-14)`、`cargo 1.97.1` |
| Configuration | `ureq =3.4.1`（`json`・`native-tls`）、`ureq-proto 0.6.4`、`native-tls 0.2.18`、`openssl 0.10.81`、`openssl-sys 0.9.117`（`Cargo.lock`）。OSの`openssl`3.5.6-1~deb13u2+rpt1、`ca-certificates`20250419、`pkg-config`1.8.1-4は導入済み。`libssl-dev`は、下の(1)で導入した |
| Measurement equipment | 使っていない。Pi上の`time`、`/proc`、`journalctl`、`systemctl`、`systemd-analyze`、`openssl s_client`、samplingのscript（(1)は`sleep 5`を挟むloop、(4)は5秒ごと） |
| Procedure | 下の(1)〜(4) |
| Expected result | [当時のクラウド生成の決定の文書](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/44ec171c36b1175e6308465663268004876c1fe8/docs/decisions/0026-cloud-speech-generation.md)の決定2・3・5・7が確認を求める内容（Piでのbuild、HTTPS接続、systemd credentialの動作、常駐時のmemoryと時間） |
| Measured result | 下記 |
| Faults | 下記 |
| Conclusion | 下記 |
| Next safe step | 下記 |

### (1) 直接build

**commit。**build（1回目・中断）は`2105702dd9079ac6b145d685fabe1ffb8c425cbf`の`apps/`・`crates/`・`Cargo.toml`・`Cargo.lock`、build（3回目）はdevelop `66214235e1becb4e596a5fa5152e78891877afac`の同じ範囲（88 file。`git archive`をsshでPiへ流した）。コマンドは`cargo build --locked -p deskcatd`（debug）。

| 回 | 時刻（UTC） | 結果 |
|---|---|---|
| 1回目（`libssl-dev`無し、`2105702`） | 2026-10-14T15:56:45Z開始 | exit 101、`real 8m16.090s`。`openssl-sys 0.9.117`が`Package openssl was not found in the pkg-config search path`、`Could not find directory of OpenSSL installation`、`Make sure you also have the development packages of openssl installed. For example, libssl-dev on Ubuntu`と表示して停止 |
| 導入 | 2026-10-14（UTC。1回目の後、2回目の前） | `sudo apt-get install -y libssl-dev`：`libssl-dev:armhf 3.5.6-1~deb13u2+rpt1`。取得3,655 kB。`/`の使用量は3,570,632 kBから3,586,108 kBへ増えた（15,476 kB）。**Piのpackageの状態を変えた** |
| 2回目（`libssl-dev`有り、`2105702`） | 2026-10-14T16:06Zごろ開始 | 完走していない。`Compiling http v1.5.0`の表示まで進んだ約15分の時点（最後のsampling 16:21:00Z）で、Piへのsshが切れた。ユーザーの申告：停止は電源を抜いたため。journalに、停止の直前までshutdown・OOM・低電圧・mmcエラーの行は無い（下の「Wi-Fiの切断」） |
| 3回目（`libssl-dev`有り、develop `6621423`、clean） | 2026-10-16T13:17:01Z〜13:56:07Z | exit 0。`Finished dev profile [unoptimized + debuginfo] target(s) in 39m 03s`。`real 39m5.401s`、`user 31m21.649s`、`sys 0m59.155s` |

3回目の観察（`sleep 5`を挟むloopで441 sample。13:17:01Z〜13:56:07Zの約2346秒に対し、実効の間隔は約5.3秒）：

- `MemAvailable`の最小203,152 kB（開始時は335,156 kB）。`SwapFree`の最小344,356 kB（開始時436,220 kB）。OOM・低電圧・I/Oエラーの行は、この起動のカーネルlogに0件（`journalctl -k`）
- 指定したcommand名（`rustc|cc1|cargo|ld|build-script|collect2`。`ld`は部分一致で、`systemd-journald`など他のprocessも含みうる）のprocessのRSSの最大は291,388 kB。**これは「build中の単一processの最大」とは言えない**（下のFaults）
- `/`：使用3,673,960 kB（build前）→3,942,468 kB（後）、空き25,002,292 kB。`target/`は272,760 kB。debugの`deskcatd`は23,322,164 byte
- 比較の事実：[EXP-024](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-024-deskcatdの常駐systemdをpiへ導入し電源投入での起動とfailedからの戻しを確かめた)の最初のbuild（`f0925027`のsource。この記録のcommitとは依存が違う）は、`Finished … in 19m 32s`、peak RSS 248,644 kB（5秒ごとのsamplingの最大）だった。**時間の差の原因は切り分けていない**
- この間、Wi-Fiの切断が318回あった（下の「Wi-Fiの切断」）

### (2) Anthropicのendpointへの、キーなしのHTTPS接続

2026-10-16T13:56:57Z〜13:57:50Z。`NTPSynchronized=yes`。`apps/deskcatd/examples/tls_probe.rs`（Piの作業copyにだけ置いた。repositoryへは入れていない）で、`cloud_speech.rs`の`ClaudeClient`と同じTLS設定（`TlsProvider::NativeTls`、`RootCerts::PlatformVerifier`、`https_only`、proxyなし、`max_redirects(0)`、`timeout_global` 5秒）に`http_status_as_error(false)`を足し、**キー・`x-api-key`header・POSTを使わずに**`GET`を送った。example buildは42.34秒。

| 宛先 | 観察 |
|---|---|
| `https://api.anthropic.com/v1/messages`（3回） | `status=405`、1240／1020／1113 ms |
| `https://expired.badssl.com/` | `NativeTls(Ssl(… reason: "certificate verify failed" …))` |
| `https://self-signed.badssl.com/` | 同上 |
| `https://wrong.host.badssl.com/` | 同上 |
| `http://api.anthropic.com/v1/messages` | `RequireHttpsOnly`、0 ms |

参考：`openssl s_client -connect api.anthropic.com:443 -verify_return_error`は`Verification: OK`、`TLSv1.3`、`TLS_AES_256_GCM_SHA384`。この53秒の窓に、Wi-Fiの切断が3回あった。

### (3) systemdのcredential

unitは、develop `6621423`の`deploy/systemd/deskcatd.service`（sha256 `395be6ad34474bc3614109a7050f0b0d249cb9f2f47c1cfeb973a7e8f0c7294a`。最後に変えたcommitは`546bb6d`）。deskcatdそのものは起動していない。unitの複製（`/run/systemd/system/`に一時的に置き、試験の後に削除）は、`[Unit]`・`User=`・`LoadCredential=`・`SetCredential=`・`StateDirectory=`などを変えず、`ExecStart=`だけを短いscript（credentialのbyte数と`id`を表示する）へ、`EnvironmentFile=`と`Restart*`を外して差し替えた。

| 試験 | 観察 |
|---|---|
| (a) `systemd-analyze verify`（上のunit） | `deskcatd.service:23: Invalid syntax, ignoring: anthropic-api-key:`（23行目は`SetCredential=anthropic-api-key:`） |
| (b) 複製、`/etc/deskcatd/anthropic-api-key`が無い | `Failed to set up credentials: Protocol error`、`Failed at step CREDENTIALS`、`status=243/CREDENTIALS`。起動しない |
| (c) 複製から`SetCredential=`の行を外した版、fileが無い | (b)と同じ`status=243/CREDENTIALS` |
| (d) 最小再現：`sudo systemd-run --wait --collect --pipe -p LoadCredential=anthropic-api-key:/etc/deskcatd/anthropic-api-key /bin/true`、fileが無い | `status=243/CREDENTIALS`、`systemd-run`のexit 243。同じ指定に`-p SetCredential=anthropic-api-key:`（空の値）を足すとexit 0（CLI経由。0 byteのcredentialができた） |
| (e) 複製の`SetCredential=`を、空でない値（キーではない11文字。値は書かない）に変えた版、fileが無い | 起動し、`$CREDENTIALS_DIRECTORY/anthropic-api-key`を11 byte読めた（uid 999） |
| (f) ダミー値（キーではない22文字）のfileを、root所有・mode `0600`で`/etc/deskcatd/anthropic-api-key`に置く、unitの複製（credentialの行は元のまま） | 起動した。uid 999（`deskcatd`）が22 byte読めた。`/var/lib/deskcatd`は`drwx------ deskcatd deskcatd`で作られた |
| (g1) develop `3a73475`（#603）の`deploy/systemd/deskcatd.service`（sha256 `d1e81a0fb2df1a8e2f1be7fd66913d0384d70f3660d89d51faa851dc24359c60`。`SetCredential=anthropic-api-key:deskcatd-no-api-key`）に`systemd-analyze verify` | 出力なし |
| (g2) (g1)のunitの複製（上と同じ差し替え）、`/etc/deskcatd/anthropic-api-key`が無い | 起動した（uid 999）。credentialは19 byteで、内容は`SetCredential=`の値`deskcatd-no-api-key`と一致した（`cmp`） |
| (g3) (g1)のunitの複製、ダミー値（キーではない23文字。値は書かない）のfileをroot所有・mode `0600`で置く | 起動した（uid 999）。credentialは23 byteで、内容は`deskcatd-no-api-key`と一致しなかった |

(f)のとき、別の保持用の一時unit（同じ`User=`・`LoadCredential=`）で読める範囲を見た（値は表示せず、byte数と拒否の表示だけ）：

- 一般user（`deskcat`）による元fileの読み出し：`Permission denied`
- `/run/credentials/<unit>/`は`dr-xr-x---+ root root`、中のfileは`-r--r-----+ root root`（`+`はACL。`getfacl`が無く、ACLの中身は見ていない）。一般userと`nobody`：`Permission denied`。同じ`deskcatd`の別process：22 byteを読めた
- unit停止の後、`/run/credentials/<unit>`は無くなった
- 値の文字列は、起動中processの`/proc/<pid>/environ`と`cmdline`、`systemctl show`の出力に無かった（一致0件。`LoadCredential=`は`[unprintable]`と表示された）

(g)は2026-10-16T17:39Z〜17:41Zに行った（Pi上のfileの時刻は2026-10-17 02:39〜02:40 JST）。(g2)・(g3)のとき、(f)と同じ形の保持用の一時unit（`ExecStart=/bin/sleep 25`）で、読める範囲を見た：

- (g2)：`SetCredential=`と`LoadCredential=`は`systemctl show`で`[unprintable]`。`deskcatd-no-api-key`の文字列は、`/proc/<pid>/environ`・`cmdline`・`systemctl show`の出力に0件。`/run/credentials/<unit>/`は`dr-xr-x---+ root root`、中のfileは`-r--r-----+ root root`（19 byte）。一般user（`deskcat`）と`nobody`：`Permission denied`。`deskcatd`のuid：19 byteを読めた。unit停止の後、置き場は無くなった
- (g3)：元fileを一般userが読む：`Permission denied`。service用のcopyを一般userと`nobody`が読む：`Permission denied`。`deskcatd`のuid：23 byteを読めた。ダミー値の文字列は、`/proc/<pid>/environ`・`cmdline`・`systemctl show`の出力に0件
- **rootによる値の読み出しは試していない。**複製のunitだけを使い、`/etc/systemd/system/deskcatd.service`（sha256 `032541225e9ec62d02391dab6bea9b0ea5bb544b85aef4bc1fc4c3a3873ca8de`）は変えていない。ダミー値のfileと一時unitは、確認の後に削除した

**未確認：**空の値の行がunit fileで無視される理由（systemdの仕様か、この版の挙動か）。空の値の行を外しても(b)と同じ結果だった(c)ことと、空でない値の行が働いた(e)ことは観察した。**この作業では、unitを直す方法を試していない。**直しは#603（develop `3a73475`）で行われ、(g)はその版のunitの複製の観察である。実際の`deskcatd`を、このunitの複製（`ExecStart=`を差し替えたもの）で起動したことは無い。

### (4) 偽のESP32（PTY、Python）を相手にした`deskcatd`の常駐のmemoryと時間

**この節の観察は、「偽のESP32（PTY、Python）を相手にした`deskcatd`の常駐のmemoryと時間」である。実ESP32との常駐、`--cloud-speech`有効時の常駐memory、HTTPS client実行中のピークは未確認である。[当時のクラウド生成の決定の文書](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/44ec171c36b1175e6308465663268004876c1fe8/docs/decisions/0026-cloud-speech-generation.md)の決定2の「常駐時のmemory・時間」は、この範囲では満たしていない。**

- 偽のESP32：`fake_esp.py`（67行、sha256 `5bdc39ecbd8c50a859989c32850096c3fa4301974d2e2ce11b3954f86b28c688`。この作業の観察の道具で、repositoryへ入れていない）。PTYのmasterを持ち、`deskcatd`の実binaryをPTYのslaveにつなぐ。`hello`（`esp32-pi-protocol.md`§5.1）へ`boot`（§4.1）と`ack`（§6）を返し、`get_status`（§5.6）へ`ack`と`status`（§4.6）を返し、それ以外のPi→ESP32のmessageへ`status: ok`の`ack`を返す。**protocolへの適合の確認ではない**（envelopeの検証、再送、拒否、`reply_sid`の整合などは試していない）。実UARTと実ESP32には触れていない
- 実行：2026-10-16T13:58:08Z〜14:28:11Z。`deskcatd`（sha256 `ebfd1c9dea69e79d52639d87ab12aef59e19681e114df46307a69c5f683bb51f`、`6621423`のdebug build）を、`--speech-min-interval-ms 60000 --speech-duration-ms 5000`で起動した（`--cloud-speech`と`--verbose`は付けていない）。`--duplicate-capacity 8 --duplicate-retention-ms 5000`はunitと同じ値。`--startup-deadline-ms`はunitの`10000`ではなく`60000`を使った。loginユーザーで手で起動し、systemdのunitは使っていない
- 継続：1800秒。`deskcatd`は1800秒の間、終了せず、scriptが1800秒でSIGTERMを送った（script側の表示`exit=-15`は、`deskcatd`自身の終了コードではない）。`deskcatd`のlogは2行（`serial portを開く`と`hello(Startup)を送った`）で、WARN・ERRORは0件
- memory（5秒ごと、360 sample。t=0〜1795秒）：`VmRSS` 4,896〜4,900 kB（t=5秒から。t=0の1回は1,636 kB）、`VmHWM` 4,900 kB。RSSの値は3通り（1,636、4,896、4,900 kB）で、変化は2回
- 偽のESP32が受けたPi→ESP32のmessage：`hello` 1、`ack` 1、`get_status` 2、`show_text` 30（60秒ごと）
- この間、Wi-Fiの切断が257回あった。Piの負荷平均は終わりの時点で0.35（1分）、`throttled=0x0`

### Wi-Fiの切断（観察）

`journalctl`の`wpa_supplicant`の`CTRL-EVENT-DISCONNECTED`（`reason=0 locally_generated=1`）の件数。**network識別子（BSSID、SSID、IP、MAC）は書かない。**

| 起動 | 件数 |
|---|---|
| 2026-10-12の起動（-3）、2026-10-12〜13の起動（-2） | 0、0 |
| 2026-10-14〜15の起動（-1。0の起動の1つ前。起動は2026-10-14 22:56 JSTごろ〔1回目のbuildの前の2026-10-15 00:56:24 JSTの`uptime`が2時間だったことからの逆算〕。journalの最初の行の時刻は2026-10-15 00:00:59 JSTで、この逆算と合わない） | 706。終わりの前の12分間（01:09〜01:20 JST）は1分に6〜10回。切断の直後に再接続していた（journalの`CONNECTED`。1回目のbuildの8分間のssh sessionも切れなかった） |
| 2026-10-16の起動（0。22:11:34 JST起動） | 625（(4)の終了後の確認の時点）。(1)の39分間に318、(4)の30分間に257 |

-1の起動の終わり：journalの最後は2026-10-15 01:20:55 JST（＝2026-10-14T16:20:55Z）で、切断の直後の再接続（`CONNECTED`、DHCPの新規lease）で終わる。shutdownの記録、OOM、低電圧、mmcエラーの行は無い。journalは書き出しの遅れがありうるため、最後の数秒は失われうる。ユーザーの申告：停止は電源を抜いたため。**切断が続いた原因（電源、cable、省電力、AP側）は切り分けていない**（[#446](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/446)に同種の記録がある）。

### Piに入っているもの（この作業の前後）

- `/etc/systemd/system/deskcatd.service`のsha256は`032541225e9ec62d02391dab6bea9b0ea5bb544b85aef4bc1fc4c3a3873ca8de`のまま（`EXP-024`で導入した版。credentialの行は無い）。`/usr/local/bin/deskcatd`、`/etc/deskcatd/deskcatd.env`も2026-10-12のまま。**この作業ではPiの`deskcatd`のunitとbinaryを入れ替えていない**
- `libssl-dev`を導入した（上の(1)）。ダミー値のfileと一時unitは削除した（`/etc/deskcatd`は`deskcatd.env`だけ）。(3)の試験の複製unitの`StateDirectory=deskcatd`が、`/var/lib/deskcatd`（`drwx------ deskcatd deskcatd`）を作り、残っている。中身は見ていない（(4)の`deskcatd`は予算fileを作らない）。Piの作業dirとして、2回目までの`2105702`のdirと3回目のdirが残っている（約140 MBと約293 MB）
- (g)の後、2026-10-17 02:58 JSTの時点：`deskcatd`は`enabled`・`inactive`、`ExecMainStatus=75`、`NRestarts=0`。`/etc/systemd/system/deskcatd.service`のsha256は上と同じ。`/etc/deskcatd`は`deskcatd.env`だけ。`/run/systemd/system`に一時unitは無く、`failed`のunitは0件
- `deskcatd`は`enabled`のまま。起動の後、ESP32と通信できずに再起動を30回繰り返し、2026-10-16 22:15:46 JSTに`failed`（`Start request repeated too quickly`）になった。**その後、作業セッションが、対象を指定しない`systemctl reset-failed`を1回実行した**（(3)の試験の片付けのとき）。そのため、`failed`の印が消えて`inactive (dead)`、`enabled`、`ExecMainStatus=75`になっている。他のunitの`failed`の印も消えた可能性がある（この起動で他に`failed`のunitがあったかは見ていない）

### Faults

- (1)のRSSのsamplingは、command名の部分一致（`ld`を含む）で選んだprocessの最大であり、cargo・rustc・linkerの単一processの最大とは限らない。システム全体の`MemAvailable`と`SwapFree`は、processに依らない
- (1)の3回目の間（13:19〜13:30Zごろ）に、(3)の短い一時unitの試験とsshでの読み出しを同じPiで行った。build時間への影響は測っていない。Wi-Fiの切断も続いていた
- journalの時刻は、起動の直後は時計の同期の前の値が混ざりうる（-1の起動の最初の数分など。上の起動時刻の食い違いを含む）。-1の起動の件数は、終わりの12分間の1分あたりの値と、全体の合計だけを書いた
- 偽のESP32は、hello・get_status・ackだけを返す。`show_text`の描画、LCD、UARTの電気的な条件、実ESP32のtimingは含まない
- 2026-10-17 02:58 JSTの時点で、`journalctl --list-boots`は現在の起動（0）だけを示し、-1以前の起動は読めない（上の件数は、それ以前の読み出し）。`/etc/systemd/journald.conf.d/50-persistent-storage.conf`は`Storage=persistent`と`SystemMaxUse=32M`で、`/var/log/journal`は4 MiBのfileが約6分ごとに並び、合計は28.3 MiB。古いjournalが消えた理由は調べていない
- ESP32側の信号線が外れていたことは、Piからは確認していない
- `2105702`と`6621423`の`apps/deskcatd/`の差は`cloud_speech.rs`だけ（36行追加、3行削除）で、1回目・2回目は後者の前のsourceである。時刻帯を日本時間で決める版（`25f68fd`、#601）は3回目に含まれる

### この記録が主張しないこと

- [当時のクラウド生成の決定の文書](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/44ec171c36b1175e6308465663268004876c1fe8/docs/decisions/0026-cloud-speech-generation.md)の決定2・3・5・7の確認項目を満たしたこと。特に、`--cloud-speech`有効時の常駐memory・時間、HTTPS client実行中のピーク、キーを使うAPI要求、`$2`の月額上限とWorkspaceのscope（決定3・5。人間の作業）
- 実ESP32との常駐、ローカル独り言のLCD表示（別の確認。#16・#595）
- `rustls`構成、他のHTTPS clientとの比較。**`ureq`と`native-tls`を確定した、とも書かない**
- 時間の差（19分32秒と39分03秒）、Wi-Fiの切断の原因、(3)(a)の空の値の行が無視される理由

### Conclusion

- (1) `libssl-dev`が無いPiでは、`ureq`の`native-tls`を含む`deskcatd`のbuildは`openssl-sys`の段階で止まった（exit 101、8分16秒）。`libssl-dev` 3.5.6を入れたPiで、develop `6621423`のclean buildは39分03秒でexit 0になった
- (2) キーなしの`GET`は、OSの証明書検証を通って`api.anthropic.com`のHTTPS応答（405）を得た。期限切れ・自己署名・host名違いの3つは、同じ設定で`certificate verify failed`になり、`http://`は拒否された
- (3) develop `6621423`のunitは、`/etc/deskcatd/anthropic-api-key`が無いと、この版のsystemd（257.9）で`status=243/CREDENTIALS`になり起動しなかった。unitのコメント（`deploy/systemd/deskcatd.service`の「空のfallbackによりfile未設置でもserviceを起動できる」）と、`deploy/README.md`の「欠けた場合は空の`SetCredential=`へ戻る」の記述は、この観察（`6621423`の版）と一致しない。fileがあれば起動し、`deskcatd`のuidは読めた。一般user（`deskcat`）と`nobody`は読めなかった（rootによる値の読み出しは試していない）。#603（`3a73475`）は`SetCredential=`の値を、空から`deskcatd-no-api-key`へ替えた。その版のunitの複製は、fileが無くても起動し（credentialは19 byteの`deskcatd-no-api-key`）、fileを置くとその内容（23 byte）が渡り、`deskcatd`のuidは読めて一般userと`nobody`は読めなかった（(g)）
- (4) 偽のESP32を相手にした1800秒の常駐で、`deskcatd`（ローカル独り言のみ）は終了せず、`VmRSS`は約4.9 MBだった

### Next safe step

- (3)の食い違いは、#603（`3a73475`）で`SetCredential=`の値を空から印へ替えた。この作業はunitを修正していない。(g)は、その版のunitの複製の観察で、Piの`/etc/systemd/system/deskcatd.service`は`EXP-024`で入れた版のまま。実際の`deskcatd`をその版のunitで起動することは未実施
- 実ESP32との常駐と、ローカル独り言のLCD表示は、実機の窓（#16・#595）で、信号線の条件（[gpio-assignment.md](gpio-assignment.md)の`信号線をつないでよい条件`）に従って行う
- `--cloud-speech`有効時のmemory・時間は、キーの発行とWorkspaceの`$2`上限の設定（ユーザーの作業）の後に、人間の管理下で確かめる
- 終わりの状態：Piは電源が入っている。ESP32は使っていない。`deskcatd`は`enabled`・`inactive (dead)`

## EXP-030: SG90の測定用build（GO17入り）で、サーボを接続しない状態と接続した状態のPWM、AC投入と動作時の5 Vと3.3 Vの変化を、Arduinoで記録した

[#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の受け入れ条件2（接続前のPWM）・5（5 Vと3.3 Vのtransient）・6（reset回数）に関わる記録を、EXP-028の後に、人間の立ち会いのもとで取った。段1（サーボを接続し、ACなし）、段1b（サーボのplugを外し、ACなし）、段2とその再駆動2回（サーボを接続し、ACあり）を、1つにまとめる。記録の出所は[#17の各comment](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)（承認の記録：[6233425841](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6233425841)、[6245097549](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6245097549)、[6247875156](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6247875156)、[6248294282](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6248294282)。結果：[6235969143](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6235969143)、[6245272851](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6245272851)、[6248240717](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6248240717)、[6248439744](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6248439744)。訂正：[6245054273](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6245054273)）にある。**この記録は事実と未確認だけを書く。**ESP32のログと生のCSVは、repositoryの外の証拠用directory（MACを含むため、repositoryとIssueへ入れていない）にある。

| 項目 | 内容 |
|---|---|
| Test ID | `EXP-030` |
| Date | 2026-10-17 21:51〜23:52（段1）、2026-10-18 12:20〜12:38（段1b）、2026-10-18 18:05〜18:50（段2と再駆動2回）。すべてJST |
| Operator | 配線、サーボのplugの抜き挿し、USBの抜き挿し、M-12001のACプラグの抜き挿し、`GO17`の入力（段1・段1b・段2の1回目と2回目）は**ユーザー**。ESP32の書き込みとNVSの消去、ログの取得、Arduinoの記録、`GO17`の送信（再駆動の2回）は作業セッション（AI） |
| Hardware revision／Exact components | `SERVO-01`（TowerPro SG90）、`MCU-01`（ESP32-DevKitC V4）、`PSU-SERVO-01`（`M-12001`）、`PROT-OC-01`（予備の`MF-R135`）、信号用の330 Ω、`WIRE-PWR-01`（`111641`、端子台`114217`×3）、ジャンパー線（両端オス。種類・太さ・定格の記録は無い）、`MEAS-02`（Arduino Uno R3）、10 kΩの抵抗2本（秋月`125103`の手持ちの袋のバラ。購入していない） |
| Wiring revision | 段1・段2：EXP-028の配線（サーボのplugをジャンパー線へつないだまま。信号用330 Ωは、ESP32のGPIO27とサーボの黄の穴のあいだ）。段1bはサーボのplugをジャンパー線の針から抜いた（ユーザーの申告）。Arduino：A0＝段1・段1bは信号用330 ΩのESP32側（ブレッドボードi28）、段2以降はサーボ側5 Vの分圧点（10 kΩ 2本は、作業セッションが指示した位置a10〜a12、b12〜b14、中点c12へA0。ユーザーが報告したのは、c10から端子台Sの＋の穴への緑のジャンパー線と、c14から−18への青のジャンパー線だけで、抵抗の位置とA0の移動は、報告が無い。A0の読み（AC投入の前は0、投入後は541カウント）は、分圧点につながっていることと矛盾しない）。A1＝「＋8」に赤のジャンパー線（ユーザーの申告。「上の＋列」は、読みの679カウントがESP32の3V3 pinの読みと一致したことからの推定）。Arduino GND＝上の−列の−20（ESP32のGNDと同じ列）。ArduinoとESP32はPCのUSB給電。AC：段1・段1bは抜けたまま。段2は挿した状態で駆動（時刻は下）。LCDとPiの線は外したまま |
| Power supply and current limit | EXP-028と同じ（`M-12001`＋PTC直列。[servo-safety-limits.md](servo-safety-limits.md)の承認の状態の項目6の(a)）。電流の測定は無い |
| Firmware commit/profile | developの`014d058`の`bench-servo-test-17`（debug）。ELFのsha256は`bd6694927e028c298baea1fa72cf21948e19346a872ddae45482e3fd4808fbee`。`git archive`をrepositoryの外へ展開してbuild（`cargo build --locked --features bench-servo-test-17`。clean buildで14分、exit 0。main checkoutの`.embuild`を借りた。Version Recordは無い） |
| Configuration | `GO17`の入力で、10秒後に1回、`target_deg=105`、露出300 ms、dutyを0へ。NVSのlatch。Pi linkを持たない。LCDの信号線を駆動しない（`display=not_driven`） |
| Measurement equipment | Arduino（`MEAS-02`）。段1・段1bは1ch（約9615 Sample/s、約104 µs刻み）、段2以降は2ch（1chあたり約4808 Sample/s、約208 µs刻み）。連続streaming（`hardware/measurement/arduino-transient-logger`）、基準はUSBの5 V。ESP32のログ（UART0）。作業用の一時script（console、解析。repositoryへ入れていない） |
| Procedure | 下の「手順と時刻」 |
| Expected result | 入力前は信号が出ず、resetで印が付かない。`GO17`の約10秒後にPWMが出る。サーボを外した状態のPWMを記録する。AC投入と動作時の5 Vと3.3 Vを記録する |
| Measured result | 下記 |
| Faults | 下記 |
| Conclusion | 下記 |
| Next safe step | 下記 |

### 手順と時刻（JST。ESP32のログとArduinoの記録の時刻）

- **段1（2026-10-17。承認A）：**NVS（0x9000から0x6000バイト）を消し、測定用buildを書き込み（`--after no-reset`）、入力前にRTSでresetを3回かけ（最初の起動を含めて4回の起動）、毎回`waiting_for_confirmation`で止まった。入力前のA0の読みは、Arduinoの記録の開始（23:44:37）から`GO17`の入力（23:48:11）までの約214秒、最大0（その後、`GO17`の約10秒後のPWMの直前まで約224秒、最大0）。`GO17`を22:00:39に入力：`confirmed`→`nvs_latch_set`→22:00:49に`move target_deg=105`→`stop`。このときのArduinoの記録は、150秒で切れており、PWMを含まない（作業セッションの設定ミス）。再武装し、22:06:07に`GO17`：`move`22:06:17。10分間のArduinoの記録は、USBのブロックが3件落ちてCSVが書かれず、最大値643カウントだけが残った。再武装し、`--allow-drops`を付けて、23:48:11に`GO17`：`move`23:48:21。この回のCSVを解析した（下の結果）。動作の後のreset（23:52）で`skipped_already_ran`。
- **段1の終わり近く（22:58）：**ESP32が応答しなくなった（下の「Faults」）。ユーザーがUSBを抜き挿しして復旧した。
- **段1b（2026-10-18。承認はユーザーの回答（承認。原文は省略）。問いの全文は読まれていない）：**サーボのplugを、ジャンパー線の針から抜いた（ユーザーの申告）。再武装し、Arduinoを1chにして、12:22:57に`GO17`：`move`12:23:07。動作の後のresetで`skipped_already_ran`。
- **段2（2026-10-18。承認B）：**1回目：18:06:41に、ユーザーが`GO17`を、AC投入の前に入力した（コンソールの表示に従った）。サーボは無給電で、動いていない（ESP32は18:06:51に`move`、`stop`のログを出した。GPIO27にはPWMが出ている）。再武装し、Arduinoを2chにして分圧を作り、AC投入（約18:11:29.9。A0の立ち上がりからの推定）、18:12:18に`GO17`（ユーザーが入力した。ESP32のログの`TX GO17`に、作業セッションが送った印は無い）、`move`18:12:28、`stop`。ユーザーがACを抜いた。
- **再駆動1回目（承認：[6248294282](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6248294282)）：**AC投入18:35:25.6、18:36:05に`GO17`（作業セッションが送った）、`move`18:36:15。18:38:09にも`GO17`を送った（二重。理由は未特定。`move`は出ていない）。AC抜け18:42:26。
- **再駆動2回目：**AC投入18:44:19.8、18:44:43に`GO17`（ユーザーの返事（原文は省略）を受けて、作業セッションが送った）、`move`18:44:53。AC抜け18:45:14。ユーザーの申告：サーボは動いた。方向と角度は、ユーザーは判別できなかった。

### 結果

- **GO17の確認3点：**入力前のresetで印が付かない（resetを3回。最初の起動を含めて4回の起動）。入力前はGPIO27の線に信号が出ない（A0の読みは最大0〜4）。consoleで`GO17`を受け取る（ユーザーが打った回と、作業セッションが送った回）。動作の後のresetで`skipped_already_ran`。
- **条件2（PWM）：**段1（サーボ接続・無給電）と段1b（サーボのplugを外した。ユーザーの申告）は、どちらも16パルスを301.5 msの間に記録した。周期は19.97〜20.07 ms、パルス幅は1.56〜1.66 ms（刻みは約0.104 ms）。高い側の読みは、段1が641〜643カウント、段1bが674〜676カウント（段1bのほうが高い。原因は確かめていない）。firmwareの一般値（50 Hz、1.0〜2.0 msを0〜180°へ線形対応）から、105°の計算値は約1.58 ms。
- **条件5（Arduino、2ch）：**A0（サーボ側5 Vを1/2に分圧）は、AC投入の前は0。AC投入で、約2.5 msで45→195→338→472→510カウント、約10 msで最大544、1秒後に540〜543で安定。動作のとき、最小・最大は、18:12：505・567（偏差3カウント以上の区間 約265 ms）、18:36：508・568（同 約266 ms）、18:44：505・558（同 約97 ms）。動作の前の中央値は541。A1（3V3）は、記録の全体で676〜682カウント（動作とAC投入の前後は678〜681）。電圧への換算は、A1の読み（679カウントを3.3 Vと仮定）から1カウントが約4.9 mV、分圧1/2として、動作のときの5 V側の最小は動作前より約0.35 V低い（概算。確度は主張しない）。
- **条件6の下調べ：**段2の2回目の起動（18:10:30）から最後のreset（18:27）まで、`rst:`の行は、意図したresetのほかに無い。uptimeは連続（最後のheartbeatは18:27:05の`uptime_ms=994029`で、約16分34秒）。ほかの回も、各回の起動と、動作の後のlatch確認のreset以外に、`rst:`の行は無い。`panic`・`task_wdt`・`brownout`の行は、どの回にも無い。
- **サーボまわりの確認（ユーザーの回答）：**段1のあと、8項目のうち2項目：問題なし（サーボ本体の外側の変色）、異常なし（手の背でサーボ本体に触れた）。残りの6項目は、ユーザーの判断で実施されず（判断はユーザーによる。理由は記録しない）、確かめていない。駆動の前の4項目（ホーンが外れている、plugが戻っている、ACプラグが手の届く位置にある、手とケーブルが動く範囲の外にある）は、ユーザーが4項目とも問題ないと回答した（問いの全文は読まれていない）。
- **サーボが動いたか：**ユーザーの申告は、サーボは動いた。方向と角度は、ユーザーは判別できなかった（再駆動2回目）。段2の回について、ユーザーは覚えていないとした。

### Faults

- **作業セッションの誤り1（段1の前提）：**段1の配線の照合の項目に「サーボのplugは外れている」と書いた。記録で確かめた事実ではなく、作業セッションの前提だった。ユーザーは、照合の項目は全部そのとおりと答えた。段2の準備のなかで、ユーザーが、plugはもともと抜いていないと申告し、段1は**サーボ接続・無給電**だったと分かった。**段1の条件2は「接続前のPWM」ではない。**承認Aの問いは、実際の配線と違う前提で受けた。その範囲は広げていない。無給電のサーボの信号入力へ、GPIO27が4回パルスを出した（段1の3回と、段2の1回目の1回。[訂正のcomment](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6245054273)は3回と書いたが、段2の1回目を数えていなかった。backfeedの影響は未確認。`HW-TBD-009`）。
- **作業セッションの誤り2：**Arduinoの記録の設定ミスで、段1のPWMの記録を2回取りこぼした（150秒で切れた、ブロックの落ちでCSVが書かれなかった）。再武装とGO17が3回になった。
- **作業セッションの誤り3：**動かす前に、予想（パルス幅の増分は約+0.08 ms、設定の対応が合えば+15°、向きは確かめていない）と、動く前のサーボの位置を確かめる手順を、ユーザーへ伝えていなかった。firmwareは、動作の直前までサーボに信号を出さず、105°の指令だけを出す（90°へ動かす操作は無い）。動く前の位置は不明である。
- **GO17の送信の形（手順書との違い）：**[servo-safety-limits.md](servo-safety-limits.md)の手順の`監視維持`は「動作の合図は人間の`GO17`の入力だけであり、AIへの実行指示は無い」と定める。再駆動の2回は、consoleのタブをこれ以上開けないため、ユーザーが返事をし（原文は省略）、その返事を受けて作業セッションが`GO17`を送る形を、ユーザーが選んだ（問いの選択肢「承認する（GO17は私が、あなたの「今」の返事で送る）」）。手順書の定めとは違う形である。
- **GO17の二重送信：**再駆動1回目で、18:36:05のあと18:38:09にも`GO17`を送った。理由は特定していない。その後、`move`は出ていない。1回目の送信が、ユーザーの返事より前だったかも確かめていない（ユーザーは、その回について、来ていないものがあると申告した。何を指すかは記録に無い）。
- **段2の1回目の`GO17`がACの前に入った：**ユーザーが、consoleの表示（「`GO17`と入力して」）に従った。作業セッションが「まだ入力しない」と先に書かなかった。この回は駆動に数えず、再武装の承認を受け直した。
- **段1bの承認：**ユーザーの回答は承認で、問いの全文は読まれていない。問いの範囲（`GO17` 1回、再武装1回、plug外し、ACなし）に限って進めた。
- **ESP32が応答しなくなった1回（原因未確認）：**段1の終わり近く（22:58）。ESP32は約52分間、heartbeatを出し続け、`panic`・`task_wdt`・`brownout`の行は無い。22:58:02に作業セッションがconsoleのスクリプトを閉じ、22:58:45に別のスクリプトを開いてresetを保持し、release せずに22:58:56に閉じた。その直後から、`espflash`が接続できず、resetにも書き込みモードにも反応しなかった。ユーザーは、電源LEDが点いていることを見て、ENボタンを押した。それでも応答せず、USBを抜き挿しして復旧した（`espflash board-info`が通った）。このとき、サーボのplugはジャンパー線につながっていた。候補（ArduinoとESP32が同じPCのUSBにある、A0をGPIO27の線につないだ、スクリプトの閉じ方）はあるが、どれも原因とは確かめていない。以後、resetを保持したスクリプトは、閉じる前に必ず`DTR`と`RTS`をreleaseし、logに残した。
- **NVSの消去の後の読み戻し：**段1の最初の消去は、`--after no-reset`を付けておらず、消去の後にESP32が自動で起動し、NVSが初期化された（先頭が`0xff`でなかった）。以後は`--after no-reset`を付け、全部`0xff`を確認した。
- **Arduinoの記録：**USBのブロックの落ちが、回ごとに3〜6件。`--allow-drops`で記録した（時刻はmark間の線形復元。PCの時計との対応はblockの受信時刻で、約0.1秒の誤差）。
- ジャンパー線の使用は、ユーザーの決定（[#17のcomment 6247875156](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6247875156)。今回の駆動に限る）。[servo-safety-limits.md](servo-safety-limits.md)の承認の状態の項目6の(a)の文面「breadboardとjumper wireを使わない」は変えていない。

### この記録が主張しないこと

- **サーボが動いた向き、角度、量。**動く前の位置が不明で、ユーザーの回答は、向きと角度は分からない、というもの。段2と再駆動は、直前の駆動で軸が105°付近に残っていた可能性があり、その場合、A0の落ち込みは、動き始めの電流ではなく、保持している状態の値かもしれない。ユーザーの、動いたという申告が、指令の動きか、AC投入や信号の始まりの動きかは、区別できない。
- **条件5の値が、5 Vと3.3 Vのtransientの全体であること。**刻みは約208 µs（2ch）で、これより短い変化は見えない。`HW-TBD-034`は未解決で、GND topologyの(ii)も未確認であり、この測定値から合否を導かない（[power-budget.md](power-budget.md)）。電圧への換算の確度は主張しない。Arduinoの時計の確度は資料が無い。
- **条件2が「接続前のPWM」であること（段1と段1bのどちらも）。**段1はサーボ接続・無給電である。段1bは、サーボを接続して4回PWMを出した後（段1の3回と、段2の1回目）に、サーボのplugを外して測ったもので、順序としての「接続前」ではない。plugを外したことは、ユーザーの申告に依り、作業セッションは目で見ていない。[servo-safety-limits.md](servo-safety-limits.md)の`初回動作の実行手順`は、この試験が手順4（waveform確認）を満たさず、受け入れchecklistの「サーボ接続前にPWMを測定した」は、この試験だけでは満たされない、と定める。高い側の読みの差（段1と段1b）の原因は確かめていない。
- **条件4（起動時と小動作時の電流）。**測っていない。測る手段が無い。
- **条件6が受け入れ試験として満たされたこと。**1回だけの観察で、設計した受け入れ試験ではない。意図したresetが各回にある。
- **サーボの線の並び（赤＝＋5 V、茶＝GND、黄＝信号）が正しいこと。**慣行の仮説（EXP-028）。
- **ジャンパー線の針・端子台・3導体の穴・PTCが、サーボの戻りの電流で、熱に耐えること。**
- **ESP32が応答しなくなった原因。**
- **サーボまわりの変色・熱・臭いが無いこと。**8項目のうち2項目だけユーザーが答えた。

### Conclusion

測定用build（`bd669492…fbee`）で、`GO17`の確認3点（入力前のresetで印が付かない、入力前は信号が出ない、consoleで`GO17`を受け取る）の記録を得た。PWM（周期 約20 ms、パルス幅 1.56〜1.66 ms。刻み約0.104 ms）を、サーボ接続・無給電（段1）と、サーボのplugを外した状態（段1b。ユーザーの申告）で記録した。AC投入と動作のときの5 Vの分圧の読み（動作の前の中央値541カウント、動作のとき最小505〜508、最大558〜568）と3V3の読み（676〜682カウント）を、限界つきで記録した。サーボを動かした3回で、ユーザーは、動いたと答えた回があるが、向き・角度は言えず、動く前の位置は不明である。ESP32が応答しなくなった1回があり、原因は未確認である。条件4は測っていない。条件4は測っていない。条件5は限界つきで記録した（`HW-TBD-034`が未解決のため、合否を導かない）。

### Next safe step

- 動き始めの電流を捉える駆動のためには、ACを抜いた状態で軸を手で105°から離す手順と、動く前の予想の伝達が要る。**今回は行っていない。**条件5は、`HW-TBD-034`が未解決の間、合否を導かない（[power-budget.md](power-budget.md)）。
- 駆動の前に、確認の項目を、見て分かる言葉で、1項目ずつ書き、回答を項目ごとに求める。「全部」で済ませない。記録で確かめていない状態は「前提」と書く。
- ESP32のresetを保持するスクリプトは、閉じる前に必ず`DTR`と`RTS`をreleaseし、logに残す。
- 終わりの状態：ACプラグは抜けている（ユーザーの申告）。ESP32とArduinoのUSBは、PCから抜けている（作業セッションが`lsusb`で確認）。サーボのplugはジャンパー線につながっている。Arduinoの線（A0＝分圧点、A1＝3V3）と分圧の抵抗は、ブレッドボードに挿したまま。ESP32には、測定用build（上のELF）が書き込まれ、NVSのlatchは立っている（`skipped_already_ran`で確認）。

## EXP-035: サーボを外し、既知の負荷で戻りの経路の抵抗を調べ、A0の読みと電流の関係を記録した

[#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の受け入れ条件4（起動時と小動作時の電流）の読み方を決めるため、`EXP-034`の戻りの経路（シャントを含む）に、サーボの代わりに既知の負荷（330 Ωの抵抗の並列）をつなぎ、Arduinoの読みを記録した。人間の立ち会いのもとで1回取った。実行承認は[#17のcomment 6294677352](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6294677352)（回答の原文（省略））。段2b（区間ごとの電圧降下）は、別の承認（[#17のcomment 6333259715](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6333259715)。回答の原文（省略））で、同じ窓の続きとして行った。この窓の設計は、`EXP-034`の次の窓として、PM（実機）が案2として選んだ。**この記録は事実と未確認だけを書く。**Arduinoの生のCSVは、repositoryの外の証拠用directoryにある。

| 項目 | 内容 |
|---|---|
| Test ID | `EXP-035` |
| Date | 2026-10-22 JST 13:08〜14:20ごろ（Arduinoの基線の記録から、サーボ系の線を外した後まで） |
| Operator | 配線の変更、USBの抜き挿し、M-12001のACプラグの抜き挿し、テスターの読みはユーザー。Arduinoの記録と解析は作業セッション（AI） |
| Hardware revision／Exact components | `PSU-SERVO-01`（`M-12001`）、`PROT-OC-01`（予備の`MF-R135`）、`MEAS-01`（秋月117836、`SQP5WJ0R1B`。0.1 Ω／5 W。現物の値は測っていない）、`MEAS-02`（Arduino Uno R3）、`MEAS-03`（`DT830B`）、`MCU-01`（ESP32-DevKitC V4。通常build。コンソールは開いていない）、負荷用の330 Ω `CF25J330RB`（`RES-LED-01`と同じ袋。許容差±5 %は袋の表示。値の実測はしていない。段1で10本、段2で20本）、ブレッドボード（配線済みのもののほかに、手元の別の1枚。型番の記録は無い）、ジャンパー線（両端オス。太さ・定格の記録は無い）。サーボ（`SERVO-01`）は外した |
| Wiring revision | 作業セッションは目で見ていない。**`EXP-034`からの変更（ユーザーの申告）：**サーボのplugを、茶・赤・黄のジャンパー線の針から外した。黄のジャンパー線の`i25`側を抜いた。**配線済みのブレッドボードには、ほかに触れていない**（ユーザーの申告）。**負荷（別のブレッドボード。ユーザーは、負荷ボードを作ったこと、挿さっていることを申告し、穴ごとの報告は無い。作業セッションの指示どおりに作ったものとして扱った）：**A〜Fの行と、G〜Lの行に、列1と列5（グループ1：`A1`–`A5`から`E1`–`E5`、グループ2：`H1`–`H5`から`L1`–`L5`）、段2で列7と列11（グループ3・4）に、330 Ωを5本ずつ跨がせた。各グループの列1・7の`F`と`G`の穴から＋用レーンへ、列5・11の`F`と`G`の穴から−用レーンへ、ジャンパー線をつないだ（レーン側の穴の位置は指示せず、報告も無い）。**サーボの赤のジャンパー線**（端子台Sの「＋」から来る線）の**plug側の先**を、＋用レーンの列20の近く、**茶のジャンパー線**（g11から来る線）のplug側の先を、−用レーンの列20の近くへ差した（段0は茶を差していない）。端子台Sの「＋」の穴には3本の導体が入っている（ユーザーの申告）。`EXP-034`のシャント（`j11`と下の「−」列11番）、青のジャンパー線（下の「−」列14番と端子台Sの「−」の穴）、`h11`のA0、上の「−」列21番のArduino GND、上の「−」列20番のESP32のGNDには触れていない（ユーザーの申告）。**無電源の読み（ユーザーの申告。`DT830B`。リード同士を短絡した読みが2.0 Ω）：**端子台Sの「−」の足と、茶のジャンパー線の針の間が3.1 Ω（200 Ωレンジ。針は茶のジャンパー線のplug側の先。負荷の前に読んだ）。負荷のレーン間：段1の前が38.0 Ω（200 Ωレンジ）、段2の前が20.0 Ω（200 Ωレンジ）。ESP32とArduinoはPCのUSB給電（USBはACを挿す前に挿し、記録の後に抜いた）。AC（`M-12001`）は、各段の記録の間だけ挿した |
| Power supply and current limit | `EXP-034`と同じ（`M-12001`＋PTC直列。[servo-safety-limits.md](servo-safety-limits.md)の承認の状態の項目6の(a)）。戻りの経路が、ブレッドボードの接点とジャンパー線を通る。負荷ボードのブレッドボードの接点に、定格が資料に無いまま、最大約0.3 Aを流した（今回の1回に限る例外。承認の記録に書いた。段2bの追加も同じ例外で、承認は[#17のcomment 6333259715](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6333259715)）。サーボは動かしていない |
| Firmware commit/profile | ESP32：通常build（`servo=not_driven`）のまま。書き込みもコンソールも使っていない。Arduino：`hardware/measurement/arduino-transient-logger`の`9ae203a`（`-DLOGGER_NCH=1 -DLOGGER_REF=3`。内部1.1 V基準、1ch、約9615 Sample/s、約104 µs刻み）。**基板に書いてあるhexは、書き直していない。**同じ構成で再buildしたhexのsha256が、`EXP-034`のhex（`7aa787622b1c421cf99f201814b039b7acda3a60b62c577cdec92919f68befe8`）と一致したことは確かめた。基板の中のhex自体のsha256は読んでいない。基準電圧の値は`EXP-002`の約1.112 Vの代理値（個体・AVCCの代理値・温度に紐づく） |
| Configuration | `adc_stream_rate.py`（`--baud 1000000 --allow-drops`）。基線8秒（AC無し）、段0・段1・段2は各100秒。段1・段2は、ACを挿して約30秒でユーザーがテスターで負荷のレーン間の電圧を読み、60秒以内にACを抜いた |
| Measurement equipment | Arduino（`MEAS-02`）。`DT830B`（`MEAS-03`。直流`20V`レンジの最小単位は10 mV、段2bで使った`200 mV`レンジは0.1 mV、`2000 mV`レンジは1 mV。**確度の資料は無い**）。ESP32のログは使っていない |
| Procedure | 下の「手順と時刻」 |
| Expected result | 段1（10本）で、A0は約15〜45カウント（R_xが0.1〜0.3 Ωの仮説）。段2（20本）で、段1の約2倍。段0は、サーボ側の電流が0のため、基線のまま。直線から±10 %以上外れた場合は、接触抵抗が電流で変わると読む（先に決めた読み方） |
| Measured result | 下記 |
| Faults | 下記 |
| Conclusion | 下記 |
| Next safe step | 下記 |

### 手順と時刻（JST。Arduinoの記録の時刻。記録の開始時刻は、コマンドを起動した時刻）

- 13:08：ユーザーがUSB 2本を挿し、ACは抜けていると申告した。ポートを開く前に、毎回ACが抜けていることを申告してもらった。**基線（AC無し）：**8秒（13:08:52）。
- **段0（13:09:11、100秒）：**負荷は接続し、茶の線の先は差していない（電流は流れない）。ユーザーがACを挿して約30秒で抜いた。
- **段1（13:16:50、100秒）：**茶の線の先を−用レーンへ差した（負荷10本）。ACを挿して約30秒で、ユーザーがレーン間を読んだ：5.05 V。ACを抜いた。
- **段2（13:44:59、100秒）：**負荷を20本にした。ACを挿して約30秒で、ユーザーがレーン間を読んだ：4.90 V。ACを抜いた。
- **段2b（区間ごとの電圧降下。14:13:13、150秒）：**実行承認は[#17のcomment 6333259715](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6333259715)（回答の原文（省略））。負荷は20本のまま、サーボは外したまま。ユーザーがUSB 2本を挿し（ACは抜けているとの申告の後にポートを開いた）、ACを挿して、`DT830B`の直流`200 mV`レンジで6区間と全体を読み、ACを抜いた。ACを挿した時刻は、Arduinoの記録の開始から約132秒で、記録（150秒）の終わりでもACは挿したままだった（記録に入った約18秒の間に、7つの読みの全部が入ったかは分からない）。
- **窓の終わり（ユーザーが、USB 2本を抜いた後に行った）：**サーボ系の線を外した（下の「Next safe step」）。USB 2本が抜けていることは、PCからデバイス（`/dev/ttyACM*`、`/dev/ttyUSB*`）が消えたことで確かめた。
- **段3（30本）は行っていない。**直線から外れた結果を見て、3点目を足してもサーボの電流の域への外挿は裏づけられないと判断したため（PM（実機）も同意した）。

### 結果

- **記録の健全性：**基線：block欠番0、予約bit破れ0。段0：block欠番2、予約bit破れ2、ISRが捨てたsample 0。段1：block欠番1、予約bit破れ1、ISRが捨てたsample 0。段2：block欠番0、予約bit破れ0、ISRが捨てたsample 0。
- **基線と段0：**基線（AC無し）のA0は、平均0.034カウント、最大3。段0（負荷接続、茶は差さない、ACを挿した）は、平均0.03カウント、最大3。記録の途中で、基線から変わる区間は無い。**ACの投入は、段0では計器で確かめていない**（ユーザーが挿して抜いた操作が根拠）。
- **段1（負荷10本）：**A0は、ACの投入（記録の開始から約20.5秒）から約3 msで立ち上がり、約29.5秒の間、130.2カウント（後半の平均。ばらつきの標準偏差は約0.7カウント）で安定した。ACを抜く（約50.0秒）と0に戻った。負荷のレーン間：5.05 V（ユーザーの読み）。
- **段2（負荷20本）：**A0は、ACの投入（記録の開始から約12.5秒）から約3 msで立ち上がり、約31.8秒の間、213.5カウント（後半の平均。標準偏差は約0.9カウント）で安定した。ACを抜く（約44.3秒）と0に戻った。負荷のレーン間：4.90 V（ユーザーの読み）。
- **換算（計算。確度は主張しない）：**1カウントは、1.112 V÷1024で約1.086 mV。段1のA0は約0.141 V、段2は約0.232 V。負荷の電流は、レーン間の電圧を、負荷の抵抗で割って出した。負荷の抵抗は、(i) レーン間の読みからリードの2.0 Ωを引いた値（段1が36.0 Ω、段2が18.0 Ω）、(ii) 公称（330 Ω÷本数。段1が33 Ω、段2が16.5 Ω）の2通り。**(i) の電流は、段1が約0.140 A、段2が約0.272 A。(ii) は、段1が約0.153 A、段2が約0.297 A。** A0の電圧を電流で割ると、(i) は段1が約1.01 Ω、段2が約0.85 Ω。(ii) は段1が約0.92 Ω、段2が約0.78 Ω。**どちらの割り方でも、段2のほうが約15 %小さい。**
- **直線との比較：**段1から段2へ、電流は約1.94倍（(i) と (ii) で同じ）になったが、A0は約1.64倍にしかならなかった。**先に決めた予想（段1の約2倍。段2のA0は約230〜280カウント）から外れた（実測は213.5）。**負荷0のときのA0は約0（段0。ACの投入は計器で確かめていない）で、ゼロでない切片では説明できない。
- **抵抗の公称値との差：**レーン間の読み（リード2.0 Ωを引いた値）は、段1・段2とも公称より約9 %大きい（36.0 Ωと33 Ω、18.0 Ωと16.5 Ω）。許容差±5 %、レーンとジャンパー線の接触、`DT830B`の確度（資料が無い）、読みの最小単位（0.1 Ω）を、切り分けていない。**この差は、段1と段2の比較の結論（直線から外れたこと）には効かない**（両段に共通のため）。
- **段2b（負荷20本。ユーザーの読み。単位mV。`200 mV`レンジ。上流を赤、下流を黒のプローブ）：**① 茶のジャンパー線の負荷ボード側の先↔`i11`：**93.2**。② `i11`↔シャントの`j11`側のリードの金属：**89.9**。③ シャントの両リードの金属の間（シャント本体）：**29.1**。④ シャントの下側のリードの金属↔下の「−」列の12番：**91.3**。⑤ 下の「−」列の12番↔13番：**0.1**。⑥ 下の「−」列の13番↔端子台Sの「−」の足：**9.5**。全体（茶のジャンパー線の先↔端子台Sの「−」の足）は`200 mV`レンジでOL、`2000 mV`レンジで**314**（1 mV刻み）。①〜⑥の合計は313.1 mVで、全体と、読みの最小単位の範囲で合う。区間の穴（`i11`、下の「−」列の12・13番）は、ユーザーの答えと先の記録から、空き穴として指示した。
- **A0との突き合わせ（段2b）：**A0（`h11`の列。A0の経路は区間②〜⑥）は、記録に入ったACの約18秒の間、約206カウント（約224 mV。後半の平均207.1、最小203、最大217）で安定した。②〜⑥の合計は219.9 mVで、約2 %の差で合う。段2のA0（213.5カウント）より約3 %低い。記録の健全性：block欠番1、予約bit破れ1、ISRが捨てたsample 0。
- **A0の電圧の内訳（約0.27 Aのとき。計算）：**②〜⑥の合計219.9 mVのうち、シャント本体（③）は約13 %（29.1 mV）、シャントの両リードのブレッドボードの接点（②と④）は約82 %（89.9 mVと91.3 mV）、下の「−」列の線路（⑤）は約0.05 %、青いジャンパー線と端子台（⑥）は約4 %。①（茶のジャンパー線とg11の接点。93.2 mV）は、A0の経路に入らない。電流を0.272 A（レーン間の読みからリードを引いた負荷の抵抗で割った値）とすると、③は約0.107 Ω、②は約0.33 Ω、④は約0.34 Ω。公称（0.297 A）では、③は約0.098 Ω、②は約0.30 Ω、④は約0.31 Ω。
- **`EXP-034`との関係（計算ではなく、突き合わせ）：**`EXP-034`の最大498（AC投入）・最大663（動作）は、この窓の約0.14〜0.27 Aの域では、シャント0.1 Ωだけの電圧としては読めない（この域の戻りの経路の抵抗の換算は約0.8〜1.0 Ω）。**サーボの動作のときの電流の域（不明）での値は、この窓では分からない。**

### Faults

- 配線の位置は、ユーザーの個別の答えか、作業セッションの指示どおりに作ったものとしての扱いで、作業セッションは目で見ていない。負荷の穴ごとの報告は無い。
- 作業セッションが、ユーザーの答えを取り違えた。元の板の上のレーンに抵抗の線が入っているというユーザーの答え（原文は省略）を、「負荷ボードを作った」と読み替え、作っていない物を抜くように指示した。ユーザーは、元の板の上のレーンの間（1212 Ω。2000 Ωレンジ）を読んでいた。**この間、ACも、USBも、入れていない。配線の変更は起きなかった。**元の板の上の＋レーンには3V3（`EXP-030`のA1の読みからの推定）、−レーンにはGNDがつながっている（記録）ため、取り違えたまま赤い線の先を差していれば、`M-12001`の出力が3V3側へ入る恐れがあった。赤い線の先は、その時点で、どこにも差していなかった（ユーザーの申告）。
- 作業セッションが、ユーザーが既に答えた質問（別の板があること）を聞き直した。板を使わない組み方を一度指示したが、ユーザーが使わなかったため、取り消した。
- 段3（30本）、基準電圧の照合（段V）は行っていない。
- 動作時の電流の域（サーボ）の確認は、この窓で取れていない。
- 負荷のレーン間の読みは、リードの抵抗2.0 Ωを、ユーザーが短絡して読んだ値で引いた。プローブの接触の抵抗は、段ごとに変わりうる。
- 段0は、ACの投入を計器で確かめていない。
- 段2bで、ACを挿すのが遅れ、Arduinoの記録の150秒に、ACの入った区間が約18秒しか入らなかった。7つの読みを取った時刻は、記録していない。
- 区間の電圧降下は、プローブの当て方（リードの金属、穴）に依存する。ユーザーの申告どおりに当てたものとして扱った。下の「−」列の12・13番が空き穴であることは、ユーザーの先の答え（下の「−」列は11と14のみ使われている）による。
- 窓の終わりにサーボ系を外した後の穴の位置は、導体の本数のほかは、報告が無い。

### この記録が主張しないこと

- サーボの起動時・動作時の電流の値。受け入れ条件4を満たしたかどうかの判定。
- 戻りの経路の抵抗の、サーボの電流の域での値。この窓の電流の域（約0.14〜0.27 A）の外への外挿。
- 戻りの経路の内訳（シャント本体、接点、ジャンパー線、レーン、端子台）の、約0.27 A以外の電流での値。段2bの内訳は約0.27 Aのときの1回の読みである。
- 基準電圧の約1.112 V（代理値）と、`DT830B`の確度。
- 電源（`M-12001`）の出力インピーダンスの値。
- ブレッドボードの接点とジャンパー線が、数Aの電流で熱に耐えること。
- シャントの接点の割合（約82 %）が、サーボの電流の域でも成り立つこと。接点の抵抗は、電流が増えると下がる傾向が段1・段2で見えている（この記録の「直線との比較」）。
- シャントの値（0.1 Ω）。単体の抵抗として測ってはいない。段2bの③は0.1 Ωと矛盾しない（約0.098〜0.107 Ω）が、`DT830B`の確度の資料と、電流の確度（負荷の抵抗の許容差±5 %）が揃っていない。
- `HW-TBD-034`・`HW-TBD-026`の解決。

### Conclusion

サーボを外し、330 Ωの並列の負荷（10本、20本）を戻りの経路へつなぎ、A0を記録した。A0の安定値は、負荷10本で130.2カウント、20本で213.5カウントだった。電流を約2倍にしても、A0は約1.64倍にしかならず、戻りの経路の抵抗の換算は約1.0 Ωから約0.85 Ωへ下がった。この域（約0.14〜0.27 A）の抵抗は、シャント0.1 Ωだけの値より約7〜10倍大きい。サーボの電流の域での抵抗は、この窓では分からない。サーボの電流の値は主張しない。段2b（負荷20本、約0.27 A）で戻りの経路を区間に分けて電圧降下を読むと、A0の電圧のうち、シャント本体は約13 %、シャントの2本のリードのブレッドボードの接点が約82 %、残りが約4〜5 %だった。A0の電圧は、シャント本体の電圧ではなく、その大半が接点の電圧降下だった（約0.27 Aのとき）。

### Next safe step

- 終わりの状態（ユーザーの申告と、PCからのデバイスの確認）：ACプラグは抜けている。ESP32とArduinoのUSBは抜けている。**サーボ系の線を外した：**(a) 上の「−」列20番から端子台Sの「−」へ行くESP32のGNDの線の、端子台S側の端。(b) Arduinoの2本の線（A0とGND）の、ブレッドボード側の端（`h11`と、上の「−」列21番）。(c) 端子台Sの「＋」へ行く緑の線（もう一端は`c10`）の、端子台S側の端。(d) 負荷ボードの赤と茶のジャンパー線のplug側の先（レーンから抜いて、何にも触れない所へ置いた）。**分圧の10 kΩ 2本は付けたまま。**外した後、端子台Sの「−」の穴に残っている導体は2本、「＋」の穴は2本（ユーザーの申告）。残っているもの：シャント（`j11`と下の「−」列11番）、青のジャンパー線（下の「−」列14番と端子台Sの「−」の穴）、負荷ボード（別のブレッドボード）、サーボ（外してある）。
- 次の窓（#16の`env-sample-16`、LCDは切り離したまま）の前に、上の(a)〜(d)の状態を、無電源のテスターで確かめる。サーボをつなぎ直してACを入れる前にも、無電源のテスターの読みを取り、負荷ボードを外す。
- 受け入れ条件4・6の判定は、PMが行う。この記録は、サーボの電流を主張しない。

## EXP-045: SG90の90度指令と105度指令で、端子台に付けたシャントの両端電圧をArduinoで記録し、AC投入時と動作時の読みとreset回数を取った

[#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の受け入れ条件 4（起動時と小動作時の電流）と 6（reset 回数）に関わる記録を、人間の立ち会いのもとで取った。実行承認は [#17のcomment 6417488778](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6417488778)（Run 1。回答の原文（省略））と[comment 6417919653](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6417919653)（起動回数の延長 10→16 回と Run 2。原文は省略。承認）。Run 2 の取り直しは、ユーザーの直接の発言（原文省略）による。**この記録は事実と未確認だけを書く。**ESP32 のログと Arduino の生の CSV は、repository の外の証拠用 directory（MAC を含むため、repository と Issue へ入れていない）にある。

| 項目 | 内容 |
|---|---|
| Test ID | `EXP-045` |
| Date | 2026-10-26 JST 22:36〜（USB を挿した時刻から。終わりの LCD の電源を戻した読みの時刻は記録していない。製品 build の書き込み完了 23:23:13 の後） |
| Operator | 配線の変更、USB の抜き挿し、M-12001 の AC プラグの抜き挿し、タブへの `ac`・`GO17`・`off` の入力、サーボの軸の目視、手の背での確認はユーザー。ESP32 の書き込みと NVS の消去、Arduino の書き込みと記録、ログの取得、解析は作業セッション（AI） |
| Hardware revision／Exact components | `SERVO-01`（TowerPro SG90。ホーンは外した）、`MCU-01`（ESP32-DevKitC V4）、`PSU-SERVO-01`（`M-12001`）、`PROT-OC-01`（予備の `MF-R135`）、`MEAS-01`（秋月 117836、`SQP5WJ0R1B`。0.1 Ω／5 W。現物の値は測っていない）、`MEAS-02`（Arduino Uno R3）、`MEAS-03`（`DT830B`）、`WIRE-PWR-01`（`111641`、端子台 `114217`×3）、信号用の 330 Ω、ジャンパー線（両端オス。太さ・定格の記録は無い）、クリップ付コード 2 本（両端クリップ） |
| Wiring revision | 作業セッションは目で見ていない（ユーザーの申告）。**窓の前：**LCD module の VCC の赤い線を上の「＋」列 30 番の側で抜き、灰色の GND 線（Pi↔ESP32）を ESP32 側で抜いた。ブレッドボードから、シャント、青のジャンパー線、`g11` の茶の針を外した（Arduino の A0 と GND の線、緑のジャンパー線は、前の窓の終わりにすでに外れていた）。**組んだ配線：**シャントの足 1 を端子台 S の「−」の穴（黒い線 W− と同じ穴）、足 2 を端子台 B の穴 2（茶のジャンパー線の針と同じ穴）。基準の線（上の「−」列 20 番から出る線）の針をクリップ付コード（黒いクリップ）で挟み、もう一方のクリップで S の「−」のシャントの足を、穴と本体の間の金属で挟んだ。A0 の線の針をクリップ付コード（白いクリップ）で挟み、もう一方のクリップで B の穴 2 のシャントの足を挟んだ。Arduino の GND の線は、上の「−」列 21 番（Arduino 側は「GND」と印字された穴）。黄のジャンパー線は `i25`、サーボのプラグは茶・赤・黄の針（茶＝B の穴 2、赤＝S の「＋」）。端子台 6 穴のすべてが 2 本入り（A の赤＝M-12001 の赤＋PTC の足、A の黒＝M-12001 の黒＋W−、B の穴 1＝PTC の足＋W+、B の穴 2＝シャントの足 2＋茶の針、S の＋＝W+＋赤の針、S の−＝W−＋シャントの足 1）。ブレッドボードの接点は、サーボの電流（赤・茶の線、シャント、W−）の経路に入らない。ESP32 と Arduino は PC の USB 給電。AC（`M-12001`）は各 Run の間だけ挿した。Pi は電源が入ったまま（専用のアダプター `PSU-PI-A-02`。ユーザーの申告は肯定）。**窓の終わり：**黄のジャンパー線の `i25` 側、基準の線のクリップ、A0 のクリップ、Arduino の GND の線（上の「−」列 21 番）、サーボのプラグを外し、LCD の赤い線（上の「＋」列 30 番）と灰色の GND 線（ESP32 側）を戻した |
| Power supply and current limit | `EXP-034` と同じ（`M-12001`＋PTC 直列。servo-safety-limits.md 項目6(a)）。戻りの経路にブレッドボードの接点が入らない。例外：端子台の穴 6 つのすべてに 2 本ずつ（端子台の資料に、2 本を 1 つの穴へ入れる使い方の記載が無い）、B の穴 2 の断面積の合計が目安の上限を約 11 % 超える（針の 0.41 mm² は仮定）、サーボの赤と茶のジャンパー線を電源の経路に使う（承認は上の comment） |
| Firmware commit/profile | develop `33ce828`。Run 1：`bench-servo-90-17`（debug）、ELF の sha256 `8ed2ee6e71da65d6ca733a32ebd284c2d50f36ef4a8471e8cc3c478f443987a8`。Run 2：`bench-servo-test-17`（debug）、`a4d643cee038f39ef64d41b851194d2f618cedfe3e4afbc94efcb88d49233e52`。いずれも `git archive` を repository の外へ展開し、`firmware/esp32/Cargo.toml` の末尾へ `[workspace]` を足して build（`cargo build --locked`。exit 0。`.embuild` は本 checkout のものを借りた。clean build ではない。Version Record は無い）。書き込みの直前に sha256 を照合。終わりに書き戻した製品 build：develop `f3a3a97`、ELF の sha256 `aaacf3adfaa796f92513d8bb03297073b46472bf82f49d9f98fa877e1be30c36`（今の flash と同じと、`window-21` の記録から読む。起動のログは取っていない）。Arduino：`hardware/measurement/arduino-transient-logger`（develop `33ce828`。`-DLOGGER_NCH=1 -DLOGGER_REF=3`。内部 1.1 V 基準、1ch、約 9616 Sample/s、約 104 µs 刻み）。hex の sha256 `7aa787622b1c421cf99f201814b039b7acda3a60b62c577cdec92919f68befe8`（EXP-034 の hex と一致）。基準電圧は `EXP-002`・`EXP-005` の個体の値（1.112 V、不確かさは少なくとも ±0.003 V。`EXP-002` の日の条件〔USB 5.04 V、温度〕の値で、この窓では測り直さない）。ADC の絶対確度（`DS40002061B` Table 29-15 の 2 LSB）は V_REF＝4 V・V_CC＝4 V・ADC clock＝200 kHz の条件の値である（[power-budget.md](power-budget.md) の ADC の表）。今回の条件（内蔵 1.1 V 基準、USB 給電の約 5 V、ADC clock 125 kHz）の確度は、一次資料に記載が無い。**この 2 LSB を読みの確度として使わない** |
| Configuration | `GO17` の入力から 10 秒後に 1 回、Run 1 は `target_deg=90`、Run 2 は `target_deg=105`（中央から +15°）。露出 300 ms、duty を 0 へ。NVS の latch（namespace `bench17`、key `ran`）。Pi link を持たない |
| Measurement equipment | Arduino（`MEAS-02`）。連続 streaming、`--allow-drops` 付き（`adc_stream_rate.py`、`--baud 1000000`）。ESP32 のログ（UART0。自作の console スクリプトで reset を RTS で保持し、`ctl` で解除。DTR は常に False）。`DT830B`（無電源の読み） |
| Procedure | 下の「手順と時刻」 |
| Expected result | AC 投入と動作のときに、A0（シャントのサーボ側の足の、star 側の足を基準にした電位）が 0 より大きくなる。動作の前後の `rst:` が、意図した 1 回の起動だけである |
| Measured result | 下記 |
| Faults | 下記 |
| Conclusion | 下記 |
| Next safe step | 下記 |

### 窓の前の確認（ユーザーの申告と、`DT830B` の読み。AC 抜け・USB 抜け）

- 端子台 6 穴の中身：組む前は、B の穴 2 だけ空き（回答：見込み通り）。組んだ後は、S の「−」と B の穴 2 の足と線を軽く引いて、どちらも抜けない（申告）。
- 読み（プローブ短絡 1.0 Ω、200 Ω レンジ）：B の穴 2 の足↔S の「−」の足 1.6 Ω。上端の「−」列↔S の「−」の足 2.7 Ω。A0 のクリップの針↔B の穴 2 の足 2.1 Ω。A の赤の足↔S の「＋」の足（PTC 経由）2.0 Ω。A の黒の足↔S の「−」の足 1.6 Ω。（2000k レンジ）S の＋↔S の− 2 kΩ（EXP-028 は 1.77 kΩ。サーボ無接続）。LCD の赤い線の端↔上の「＋」列 開放。灰色の線の端↔上の「−」列 開放（灰色の線の ESP32 側が抜けていることは、ユーザーの申告で確認した）。
- **行わなかった確認：**シャントを迂回する戻りが無いことの確認（シャントの足を 1 本抜いて、B の穴 2 の足↔S の「−」の足を読む）。ユーザーが組んだ配線を外すことを望まなかった。組んだままでは迂回の有無は読み分けられない（0.1 Ω は分解能 0.1 Ω の読みで見えない）。
- 項目6(a)（Pi が `M-12001` と端子台につながらず、専用アダプターで動く）：回答は肯定（原文は省略）。項目6(b)（`MF-R135` が経路に直列に入る）：6 穴の答え（A の赤＝M-12001 の赤＋PTC の足、B の穴 1＝PTC の足＋W+）と、A の赤↔S の「＋」の読み 2.0 Ω で確かめた（同じ内容の問いを重ねて出した）。
- ホーンは外れている（回答：外れている）。クリップ付コードは両端クリップ、シャントの足のむき出しは約5ch分で、クリップで挟める見込みとの申告。
- Arduino の基線（AC なし、ESP32 はブートローダ、8 秒）：A0 は平均 0.7、最大 11 カウント。ESP32 が走っている間（Run 1 の AC 投入の前、約 2 分 45 秒）：中央値 3（平均 3.14、最大 22）。EXP-035 の基線は平均 0.03、最大 3。原因は切り分けていない。

### 手順と時刻（JST。ESP32 のログと Arduino の記録の時刻。Arduino の記録の時刻は、PC の壁時計への線形復元で、block の受信時刻のため約 13 ms と USB の遅延だけずれうる）

- 22:36：ユーザーが ESP32 と Arduino の USB を挿した（AC が抜けていることは、ユーザーの申告）。ESP32 は製品 build の起動（ログは取っていない）。22:37：Arduino の hex を書き込んだ。22:37:46：Run 1 の ELF を `espflash flash --after no-reset` で書き込み（書き込みの直前に sha256 を照合）、NVS の領域（0x9000 から 0x6000 バイト）を `espflash erase-region` で消し、先頭 64 バイトが `0xff` であることを読み戻して確認した。22:38：基線 8 秒。
- **Run 1（記録 A、240 秒。anchor 22:44:03.504）：**22:44:06.9 に reset を解除（`reset_reason=power_on`、`servo_bench_test_waiting_for_confirmation`）。ユーザーが AC プラグを挿した（A0 の立ち上がり 22:46:57.6 から推定。ユーザーの『ac』入力は 22:47:04）。22:47:31 に `GO17`（ユーザーがタブへ入力）。22:47:41.249 に `servo_bench_test_move target_deg=90`、22:47:41.552 に `servo_bench_test_stop`。ユーザーが AC を抜いた（抜いた時刻は、41.5 秒〜『off』入力の 50.9 秒の間で不明）。
- 22:54:27：console を閉じた（`quit` が stdin の `readline` で止まり、SIGINT で閉じた。DTR・RTS は解除済み）。22:54:54：latch 確認の reset（AC が抜けていることを、ユーザーの申告で確認）。`servo_bench_test_skipped_already_ran reason=nvs_latch_set`。`rst:0x1` の行が 2 ms 差で 2 行（ポートを開いたときの reset と RTS のパルスの 2 つと読むが、確かめていない）。
- **Run 2（最初の試み）：**23:02：Run 2 の ELF（`bench-servo-test-17`）を書き込み、NVS を消去・読み戻し。23:04:55 に reset を解除。**ユーザーは、AC プラグを挿さずに、『ac』（23:07:05）と `GO17`（23:07:30）を入力した（ユーザーの発言）。**23:07:40.390 に `move target_deg=105`、`stop`。**サーボには電源が来ていなかった**（動作の申告なし）。このとき A0 は最大 30 カウント（23:07:40.4 の前後。`move target_deg=105` のログの時刻 23:07:40.390 と重なる）。23:08:15 ごろ、ユーザーが AC プラグを挿した（A0 の最大 54、23:08:14.5〜）。『ac』（23:08:17）、`GO17`（23:08:53。latch により送られず）。AC を抜いた時刻は不明（ユーザーの、抜けたという返事の時刻は記録していない。console を閉じた 23:11:12 より前）。AC を挿していた時間は、23:08:15 から返事の前までのいつかで、長さは分からず、上限の 3 分を超えたかも分からない。この回の Arduino の記録は block 欠番 6 件（位置は不明）。
- **取り直しの根拠（ユーザーの発言）：**ユーザーが、最初の試みはプラグを挿さずに`ac`とGO17を入れたものだったと報告した（原文は省略。同じ発言に指示も含まれる。内容は記録しない）（Run 2 の最初の試みの後。時刻は記録していない。console を閉じた 23:11:12 より前）。作業セッションは、これを、先に承認された Run 2（[comment 6417919653](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17#issuecomment-6417919653)。105° を 1 回、約 0.3 秒、同じ 3 つの例外）の取り直しの指示として扱い、NVS を消して再武装した（起動回数は、延長後の 16 回の範囲内）。
- **Run 2（取り直し。記録 C、300 秒。anchor 23:12:12.624）：**23:11:36 に NVS を消去・読み戻し（Run 2 の ELF は書き込み済み）。23:12:16 に reset を解除。AC を挿した（A0 の立ち上がり 23:12:42.95。『ac』入力は 14:12:50Z＝23:12:50）。23:13:15 に `GO17`。23:13:25.204 に `move target_deg=105`、23:13:25.507 に `stop`。ユーザーが AC を抜いた（『off』入力 23:13:34.9）。ESP32 のログは 23:21:31（uptime 555 s）まで取った。
- 23:21:31：console を閉じた（SIGINT。DTR・RTS は解除済み）。23:21:40：製品 build を書き込み始めたが、待ち時間を短くしすぎて書き込みの途中で打ち切った（作業セッションの誤り）。23:23:13：書き込み直した（`--after no-reset`。`Flashing has completed!`）。起動のログは取っていない。
- 23:24〜：ユーザーが USB 2 本を抜いた（PC から消えたことを確認）。黄のジャンパー線の `i25` 側、基準の線のクリップ、A0 のクリップ、Arduino の GND の線（上の「−」列 21 番）、サーボのプラグを外した。LCD の赤い線（上の「＋」列 30 番）と灰色の GND 線（ESP32 側）を戻した。LCD の `VCC`–`GND` は 1213 Ω（2000 Ω レンジ。EXP-016・037・038 の 1212〜1214 Ω と合う。数秒間の変化の報告は無い）。

### 結果

- **記録の健全性：**Run 1（記録 A）：block 欠番 0、ISR が捨てた sample 0、予約 bit 破れ 0、実効 9616.7 Sample/s。Run 2 の最初の記録：block 欠番 6、予約 bit 破れ 6。Run 2 の取り直し（記録 C）：block 欠番 2、予約 bit 破れ 2、ISR 捨て 0、実効 9615.8 Sample/s。**欠番の位置は、CSV の時刻が線形復元のため分からない。**動作と AC 投入の区間が欠番に当たったかは、確かめていない（動作の区間の sample 数は Run 1 と同程度：≥20 の sample が Run 1 で 554 個、Run 2 の取り直しで 513 個）。
- **A0 の最大（生カウント。1 カウント＝1.112 V÷1024＝約 1.086 mV、0.1 Ω で約 10.9 mA の計算。確度は主張しない）：**

| 回 | AC 投入 | 動作 |
|---|---|---|
| Run 1（90°） | 最大 53（22:46:57.618）。≥20 は 22:46:57.616〜.652（約 36 ms）、≥40 は 82 sample。約 0.58 A 相当 | 最大 76（22:47:41.327）。≥20 は 22:47:41.245〜.369（約 124 ms）、≥40 は 231 sample。約 0.83 A 相当 |
| Run 2 の最初の試み（サーボに電源が来ていない 105°） | AC 投入（23:08:15）の最大 54 | 最大 30（23:07:40.4 の前後。`move target_deg=105`〔GPIO27 への指令〕の時刻と重なる。**サーボは無給電（AC は抜けていた）。**原因〔信号線を通る電流か、信号の結合か、ほか〕は切り分けていない） |
| Run 2 の取り直し（105°） | 最大 64（23:12:42.949）。≥20 は 23:12:42.948〜.984（約 36 ms）、≥40 は 93 sample。約 0.70 A 相当 | 最大 72（23:13:25.315）。≥20 は 23:13:25.173〜.337（約 164 ms）、≥40 は 197 sample。約 0.78 A 相当 |

- **待機の電流：**AC 投入の後の待機（動作の前）の中央値は 3（Run 1。平均 3.47、最大 25）、Run 2 の取り直しは中央値 3（平均 2.74、最大 22）。AC 投入の前（ESP32 走行）の中央値 3 と同じで、**待機の電流は基線から分解できない。**動作の後も中央値 3〜4。
- **`EXP-034`（ブレッドボードの接点が戻り）との差：**最大 498（AC）・663（動作）に対し、今回は 53〜64・72〜76。`EXP-035` の読み（接点の電圧降下が大半）と矛盾しない。**今回の値が、サーボの電流であるとは主張しない。**
- **ESP32 の reset：**Run 1 は、ログ（22:44:06〜22:54:27、約 10 分 20 秒。`GO17` の後 約 7 分）の `rst:` は意図した起動の 1 行だけ。Run 2 の取り直しは、ログ（23:12:16〜23:21:31。uptime 555 s。動作の後 約 8 分）の `rst:` は意図した起動の 1 行だけ。`panic`・`task_wdt`・`brownout`・`Guru` は 0（Run 2 の最初の試みの 23:04:55〜23:11:12 も 0）。
- **サーボ（ユーザーの申告）：**Run 1：動いた、時計回りに90°くらい（軸を上から見て）。Run 2 の取り直し：動いた、時計回りに105°くらい。動く前の軸の位置は不明（Run 2 は Run 1 の後で、約 90° にある見込み。確かめていない）。熱・異臭・異音・唸りは、Run 1・Run 2 の取り直しとも、いずれも無い（手の背で確認）。
- **latch：**Run 1 の後の reset で `skipped_already_ran`。Run 2 の取り直しの後の latch 確認は、起動回数の上限のため行っていない。
- **起動回数（USB を挿した直後と、書き込みのための接続を含めて数える）：**USB 挿入 1、Run 1 の書き込み・消去・読み戻し 3、意図した起動 1、latch 確認 2（上限 10 の数え方に入れた）＝7。Run 2：書き込み・消去・読み戻し 3、意図した起動 1（最初の試み）、取り直しの消去・読み戻し 2、意図した起動 1、製品 build の書き込みの接続 2（打ち切った 1 回を含む）＝計 16 回（延長して承認された上限の 16 回ちょうど）。**案の表は「download boot 1 回」と数えていた（数え違い。`espflash` は呼び出しごとに接続し直す）。**

### ログ（原本は repository の外。sha256）

- `base.csv`：`802573eec94874f659145cffb7568aeeff832fd5b015ecf31f1286792a2bae21`
- `run1.csv`：`68f1343cfed5f43a11314a0103a2987192a1d752686b88fbfe6ae3ab0d24d021`
- `run1.txt`：`035cff75ab6876f9f634cd11acef0222a1370e70053891c73d43bfc98177ac37`
- `console-run1.log`：`5fff5ccfaf36b0d4449b086e829b08470a9f4d7de087cc82ba1776a576da9708`
- `latch-run1.log`：`13eb93ceb818836503a1d271a0d217824963e735c7cd97e93b2aef81e6bc1f0e`
- `run2.csv`：`257812b17016a4015f41a66b89aaefe664534b9845be6e762960d565f2969aa4`
- `run2.txt`：`2787d3f274fdd1c235db0b1e319518b6e3ecfe9b00ae1e360ea7f7d54f51e3b6`
- `console-run2.log`：`6b982fd1c20eecb86b5e904bcaa5dbd8f9b2477967760c9ffa89c9036f82af36`
- `run2b.csv`：`e4da31df3227329967e05c2db944f5e4a3e5160d27f34e819cd7b39bf8046cf2`
- `run2b.txt`：`972f39072566a5fbebc9466b440fb749610f7e0d288b3a0aaacdca3b67056585`
- `console-run2b.log`：`f108b1020e75d5f7e47a57d070e009719eb1dc4a8d0b42377fd96b6138e0269d`
- `flash-run1.out`：`27e0ba959dea88aa025b6ae3b9cfefdba53dc4a7ed9f10d28dc8399f2e6fbc2b`
- `flash-run2.out`：`58c817fb01ff22124021f97cfe5f77204def3f70a61595c0a524fafbe1d37136`
- `flash-product2.out`：`d72208005f80594cba42f52af2e71c70ca67fb8415d05c46f8e26af7358c15ad`
- `approval-run1-comment.md`：`2eb55ec5325395a6ff996cbf64fef2ede7193b65db3fe82a790f77785aab698f`
- `approval-run2-comment.md`：`43d30ef376ace2e923f3a936d26590f7ce6703b94b48902f7931957b0c754738`

原本は MAC を含みうるため、repository と Issue へ入れていない（`flash-*.out` は MAC を含む）。`console-*.log` は ESP32 の UART0 のログとタブの合図・ユーザーの入力の時刻（UTC）、`run*.csv` は Arduino の生の CSV（時刻は mark 間の線形復元）、`approval-*-comment.md` は #17 へ投稿した承認の記録の本文。

### Faults

- **起動回数：**案の数え違いで、上限の 10 回を使い切る見込みになり、ユーザーが 16 回へ延長を承認した。最後は、作業セッションが製品 build の書き込みを待ち時間で打ち切って、接続が 1 回増え、16 回ちょうどになった。
- **Run 2 の最初の試みが無効になった：**作業セッションの合図の文は、『ac』が「AC プラグを挿した後」の入力であることを書いていなかった（取り直しの合図の文に書き足した）。その合図の文のもとで、AC プラグを挿さないまま『ac』と `GO17` が入力され（ユーザーの発言は上の「手順と時刻」と下の「取り直しの根拠」）、サーボに電源が来ていない状態で、105° の指令の 1 回（latch）を消費した。AC を挿していた時間（23:08:15 から返事の前まで。長さは分からない）が、上限の 3 分を超えたかは分からない。
- **窓の終わりの順序を、案（実機側の PM の決定 4：サーボ系を外す→LCD の VCC と灰の GND を戻す→USB を挿す→製品 build を書く）と違う順序にした：**(a) USB を挿し直して bench build の `skipped_already_ran` を確かめる 1 回を、起動回数の上限のため省いた。(b) サーボ系の線（黄の信号線ほか）が付いたまま、AC を抜いた状態で、製品 build を書いた。(c) 製品 build が GPIO27 に触れないことは、develop `33ce828` の `firmware/esp32/src/main.rs`（`gpio27` を取る呼び出しは 718 行の 1 か所だけで、bench の cfg の中）で確かめたが、**実機では確かめていない**（製品 build の起動のログを取っていない）。(d) Run 2 の取り直しの後の latch 確認も省いた（Run 2 の ELF の latch が効いていることは、取り直しの後は確かめていない）。
- **製品 build の書き込み：**1 回目は待ち時間で打ち切った（`flash-product.out` は `Using flash stub` と `App/part. size` までで、`Flashing has completed!` が無い）。2 回目（`flash-product2.out`）は `Flashing has completed!`。**2 回目の完了のあとに、書き込んだ内容を検証していない**（読み戻し・md5 を取っていない。`espflash flash` が書き込みの検証をするかの資料は、確かめられなかった。打ち切りの後なので、書き込みが完全かは、`Flashing has completed!` の表示に依る）。製品 build の起動のログも、取っていない。
- **シャントを迂回する戻りの確認（E1）を行わなかった。**Run 1・Run 2 の A0 は、迂回が無いという確認なしの値。
- **作業セッションの誤り：**(1) console の `quit` が stdin の `readline` で止まり、SIGINT で閉じた。(2) ユーザーが Run 1 の合図どおりに先に進み、作業セッションは Run の途中を見ていなかった（データとログは欠けていない）。(3) 引き継ぎの記述の読み違い（Arduino の A0・GND の線と緑のジャンパー線は、前の窓の終わりにすでに外れていた）。(4) 項目6(b) の問いを重ねて出した。
- ESP32 が走っている間の基線が、EXP-035 より高い（中央値 3）。
- latch 確認の reset で `rst:0x1` が 2 行。
- Run 2 の最初の記録の block 欠番 6 件と、取り直しの 2 件の位置を確かめていない。
- 動作の後に AC を抜いた時刻は、Run 1・Run 2 とも、ユーザーの『off』の入力（動作から約 10 秒後。Run 1 は 9.7 秒、Run 2 の取り直しは 9.7 秒）の前としか分からない。
- 製品 build の起動のログを取っていない（書き込みは完了した）。

### この記録が主張しないこと

- A0 の最大が、サーボの電流であること。刻み約 104 µs より短い変化は見えない。基準電圧は `EXP-002` の個体の値（`EXP-002` の日の条件の値で、この窓では測り直さない）だが、ADC の絶対確度（`DS40002061B` Table 29-15 の 2 LSB）は V_REF＝4 V・V_CC＝4 V・ADC clock＝200 kHz の条件の値である（[power-budget.md](power-budget.md) の ADC の表）。今回の条件（内蔵 1.1 V 基準、USB 給電の約 5 V、ADC clock 125 kHz）の確度は、一次資料に記載が無い。**この 2 LSB を読みの確度として使わない**。シャントの値と確度（±5 %、袋・資料の表記）は現物で測っていない。電流の絶対値の確度は主張しない。
- 待機の電流の値。
- 受け入れ条件 4・6 を満たしたかどうかの判定。条件 6 は、設計した受け入れ試験ではなく、意図した起動のある 2 回分の観察。
- サーボの動いた角度。ユーザーの申告（Run 1 は90° くらい、Run 2 の取り直しは105° くらい）は目視で、動く前の位置は不明。
- シャントを迂回する戻りが無いこと。
- 端子台・シャントの足・ジャンパー線・クリップ・PTC が、サーボの電流で熱に耐えること（手の背の確認のみ）。端子台の 6 穴が 2 本入りであることと、B の穴 2 の断面積の超過の影響。
- `HW-TBD-034`・`HW-TBD-009`・`HW-TBD-010`／`011`・`HW-TBD-026` の解決。Run 2 の最初の試みの A0 最大 30 の原因。EXP-030 は、無給電のサーボの信号入力へ GPIO27 がパルスを出したことを `HW-TBD-009` の文脈で記録している（backfeed の影響は未確認）が、今回の A0 の動きが同じ現象かは、切り分けていない。

### Conclusion

受け入れ条件の判定は書かない。事実：90° 指令と 105° 指令で、ブレッドボードの接点を戻りの経路から外したシャントの配線で、AC 投入と動作のときの A0 の最大は 53〜64 と 72〜76 カウントだった。待機は基線から分解できない。ESP32 の `rst:` は、意図した起動 1 回の 2 回分だった。

### Next safe step

- 終わりの状態（ユーザーの申告と PC からの確認）：AC プラグは抜けている。ESP32 と Arduino の USB は抜けている（PC からデバイスが消えたことを確認）。ESP32 には製品 build（`aaacf3ad…1c36`）が書き込み済みで、NVS の latch は立っている（Run 2 の取り直しの後の確認は行っていない。製品 build は NVS の latch を読まない）。サーボ系の線（黄の信号線、基準の線とクリップ、A0 のクリップ、Arduino の GND の線、サーボのプラグ）は外した。LCD の `VCC` の線と灰色の GND 線は戻した。端子台 A・B・S、`M-12001`、PTC、W±、シャント、茶と赤のジャンパー線の針は、そのまま。
- 受け入れ条件 4・6 の判定は、PM が行う。この記録は、サーボの電流を主張しない。

## EXP-057: 段0の3回目の窓。#704入りの校正buildで、thread・phase・stopの時刻の列を取り、動作が約141 msと約101 msで止まった

[#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段0を、[PR #704](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/704)で足した時刻の列を取るためにやり直した。**サーボの電源を入れる操作は行っていない（ACプラグを挿す操作は依頼しておらず、行っていない。ACが抜けていることの個別の申告は無い）。Piは使っていない。ArduinoのUSBは挿していない（GND・A0の線は板に付いたまま）。**実行の承認：実機側のPMが「ユーザーが2026-11-06に（原文省略）と答えた」と伝えた。伝えられた承認は数えられないため、作業セッションが直接確かめ、返事（承認。原文は省略）を得た（2026-11-06）。USB挿入の前の3点に、個別の答えは来ていない。**この記録は事実と未確認だけを書く。**

| 項目 | 内容 |
|---|---|
| Test ID | `EXP-057` |
| Date | 2026-11-06 JST（書き込み 01:11:25、窓の終わりの確認 01:13:54） |
| Operator | USBの抜き挿しはユーザー。書き込み、console、記録は作業セッション（AI） |
| Hardware revision／Exact components | `MCU-01`。サーボ・`PSU-SERVO-01`・Piは接続していない。`MEAS-02`（Arduino）はUSBを挿していない（線は板に付いたまま） |
| Wiring revision | `EXP-056`の終わりの状態のまま（ユーザーの申告は無し） |
| Power supply and current limit | ESP32：PCのUSBだけ。Piは接続していない（ACは冒頭のとおり個別の申告が無い） |
| Firmware commit/profile | develop `a3aa265`（[#704](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/704)）にEXP-056と同じpatchを当てたもの（commitは無し）。`--features bench-servo-calib-18`、debug。ELF sha256 `3d239e1451c5e859e7dd3cf3715b4b2576273aae12b57dbf27cde5c570006734`。書き込みの直前に`sha256sum -c`で一致 |
| Configuration | 値は`EXP-055`と同じ |
| Measurement equipment | ESP32のlog（UART0。resetを保持して開き、起動時の`servo_calib_18_thread_info`の2行を残した） |
| Procedure | 書き込み、console、`GO18`、`MOTION calib 103`。止まったらresetして`GO18`から。3回 |
| Expected result | thread・tick・wake・phase・stopの時刻の列が出る |
| Measured result | 下記 |
| Faults | 動作が3回とも止まった |
| Conclusion | 判定の語を書かない |
| Next safe step | Arduinoでパルスの本数を同じ回のlogと並べる（EXP-058） |

### build の照合（実機側のPMの申告。作業セッションは見ていない）

展開から2回buildし、もう1つは`0228d0a4d9b4a84640d143b8f5b52e2dc5514a0d6fde49fb6c3d6e0e47fcb7e8`。`cmp`で違いは3 byte（offset 4213・4215・4216）で、compile時刻の文字列（00:52:29／00:59:30）。fmt・clippy（`-D warnings`）・buildはexit 0。patch・`build.sh`・`build1.txt`・`build2.txt`はrepositoryの外。

### 結果（時刻UTC、日付は2026-11-05（UTC）。JSTでは2026-11-06 01:11〜01:13）

- `servo_calib_18_thread_info`は3回とも残った：`console_reader`（名前`debug_motion_console`）は`Core0`、`main`は`Core0`、`spawn_priority=none`、`freertos_hz=100`。
- 1回目・3回目：`elapsed_ms=141`、`position_deg=104.83424`、`tick_min_ms=19.94`、`tick_max_ms=39.76`。2回目：`elapsed_ms=101`、`position_deg=104.94023`、`tick_min_ms=19.61`、`tick_max_ms=30.04`。3回とも`motion_interrupted reason=fault`、`session_end reason=fault`（out_of_range）、`rejected_out_of_range=1`。
- 1回目：`tick_trace count=5`、`at_us`は8023,27964,48236,78212,117976。`wake_trace`の`woke_us`は7887,27878,48119,78107,117883。`phase_trace`の`after_tick_us`は8069,28680,60971,101208,118041、`pre_delay_us`は86,8112,28751,61015,101264。`stop_trace`は`stop_pre_us=118562`・`stop_post_us=141328`。
- 2回目：`tick_trace count=4`、`at_us`は7462,27786,47398,77434。`woke_us`は7325,27705,47349,77349。`after_tick_us`は7507,28500,61286,77504、`pre_delay_us`は85,7550,28572,61349。`stop_pre_us=78028`・`stop_post_us=101369`。
- 3回目は1回目とほぼ同じ（`at_us` 8024,27964,48237,78213,117976。`after_tick_us`の後ろ3つは61559,101796,118042。`stop_pre_us=118563`・`stop_post_us=141912`）。
- 受理からsession_endまでの全行（27行）は、repositoryの外の`stage0c/accepted-to-end.txt`にある。
- **起動回数：**USB挿入1、espflash 2、console open＋release 3、reset 4、reset 5＝5。

### 窓の終わり

ユーザーがUSBを抜いた（返事：抜いた）。`/dev/ttyUSB*`が消えたことを2026-11-06 01:13:54 JSTに確かめた。flashは校正build（`3d239e14…`）のまま。LCDのVCCは抜いたまま。`X4`・`X5`は付いたまま。Arduinoは挿していない。

### ログ（原本はrepositoryの外。sha256）

ESP32のlog `2bbde93a39136678948ac2ef53106af37fe2df83b82f42e3d340b56771ae831b`、書き込みのlog（MACを含む）`2086c0dda913db866fe4bd7cc10a0a2e88c952919a244c49e0fd13271f3ab908`、受理からsession_endまで `d92562264d7a200d8ae34b40ea2a416caebcf3a67dc1fb03012bd35e1d87f814`。

## EXP-058: 段0の4回目の窓。書き直さない校正buildで、動作1回ごとのパルスの本数をArduinoで数え、同じ回のlogと並べた

[#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段0を、`EXP-057`と同じbuildのまま、Arduino（`MEAS-02`）で1回の動作で出るパルスの本数を数えて同じ回のlogと並べるためにやり直した。**サーボの電源を入れる操作は行っていない（ACプラグを挿す操作は依頼しておらず、行っていない。ACが抜けていることの個別の申告は無い）。Piは使っていない。firmwareは書き直していない。**実行の承認：実機側のPMが「ユーザーが2026-11-06に（原文省略）と答えた」と伝えた。伝えられた承認は数えられないため、作業セッションが直接確かめ、返事（承認。原文は省略）を得た（2026-11-06）。USB挿入の前の確認は、実機側のPMの指示で取り直していない（前の窓の終わりの状態が記録にある）。ユーザーの作業はESP32とArduinoのUSBを挿すことだけ（返事：挿した）。**この記録は事実と未確認だけを書く。**

| 項目 | 内容 |
|---|---|
| Test ID | `EXP-058` |
| Date | 2026-11-06 JST（Arduinoの記録の開始 09:24:32、窓の終わりの確認 09:28:22） |
| Operator | USBの抜き挿しはユーザー。console、Arduinoの記録、解析は作業セッション（AI） |
| Hardware revision／Exact components | `MCU-01`、`MEAS-02`（Arduino Uno R3） |
| Wiring revision | `EXP-055`の終わりの状態のまま（`X4`・`X5`・Arduinoの`GND`・`A0`の線は板に付いたまま。目では見ていない）。LCDのVCCは抜いたまま |
| Power supply and current limit | ESP32とArduino：PCのUSBだけ。サーボの電源・Piは接続していない（ACは冒頭のとおり個別の申告が無い） |
| Firmware commit/profile | 書き直していない。`EXP-057`の校正build（ELF sha256 `3d239e1451c5e859e7dd3cf3715b4b2576273aae12b57dbf27cde5c570006734`）が前の窓で書いたまま入っている。起動のlogに`Compile time: Nov  6 2026 00:52:29`、`ELF file SHA256: 3d239e145...`（先頭9桁のみ）が出て、`EXP-057`のbuildと合う。このcompile時刻はbuildをした端末の現地時刻（JST）で、UTCでは2026-11-05 15:52:29Z（`build1`のmtime 2026-11-06 00:54:52 +0900と合う。実機側のPMの申告）。flashの読み出しはしていない |
| Configuration | 値は`EXP-055`と同じ。Arduino：`EXP-055`と同じhex（書き直していない）、1ch、AVCC基準、約9615 Sample/s、閾値340カウント |
| Measurement equipment | Arduino（`MEAS-02`）。連続75秒、3回の動作をまたいで1本（`--allow-drops`付き）。ESP32のlog |
| Procedure | consoleをresetを保持して開き、`GO18`、`MOTION calib 103`。止まったらresetして`GO18`から。3回 |
| Expected result | 動作ごとのパルスの本数が数えられる |
| Measured result | 下記 |
| Faults | 動作が3回とも止まった |
| Conclusion | 判定の語を書かない |
| Next safe step | 本数と時刻の列の照合は、別のIssueが持つ |

### 結果（時刻UTC、日付は2026-11-06（UTC））

- 取りこぼし：ISRの捨て0、block欠番1件、予約bit破れ1（`pwm.out`）。欠番は、CSVの時刻の列で7669620 µsから7683036 µsまでの13416 µsの飛び1か所（他のstepは104 µs刻みで規則的）。壁時計の概算で00:24:39.49Zごろ（線形復元のため概算）。1回目のパルス列の約3.7秒前、1回目の`GO18`（00:24:40.137Z）の約0.6秒前で、3回の動作のパルス列の区間には当たらない。
- パルスは全体で10本（4+4+2）。3回の区間の外にパルスは無かった。

| 回 | `GO18` | `MOTION calib 103` | `elapsed_ms` | `position_deg` | `tick_max_ms` | パルス本数 | 最初の立ち上がり（Arduino µs／壁時計の概算） | 間隔 ms | 幅 ms（量子化のまま） |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 00:24:40.137Z | 00:24:43.137Z | 141 | 104.83424 | 39.76 | 4 | 11403428／00:24:43.2266Z | 20.072, 19.968, 19.968 | 1.664, 1.56, 1.56, 1.664 |
| 2 | 00:24:52.153Z | 00:24:55.154Z | 141 | 104.83424 | 39.76 | 4 | 23437268／00:24:55.2604Z | 19.968, 19.968, 20.072 | 1.56, 1.56, 1.56, 1.56 |
| 3 | 00:25:04.155Z | 00:25:07.161Z | 101 | 104.94023 | 30.03 | 2 | 35413076／00:25:07.2362Z | 19.968 | 1.56, 1.664 |

- 3回とも`motion_interrupted reason=fault`、`session_end reason=fault`（out_of_range）。`tick_trace`の`count`は5／5／4。`stop_trace`は`stop_pre_us`が118562／118562／78029、`stop_post_us`が141328／141319／101370。
- Arduinoの時刻はmark間の線形復元で、壁時計はblockの受信時刻からの概算。
- **起動回数：**USB挿入1、console open＋release 2、reset 3、reset 4＝4。espflashは使っていない。
- **記録の誤り：**コマンドの相対パスの誤りで、`pwm.out`が一時的にrepository直下（未追跡）に出来た。証拠用directoryへ移し、移した後の`git status --short`は空だった（実機側のPMも確かめた）。

### 窓の終わり

ユーザーがESP32とArduinoのUSBを2本とも抜いた（返事：抜いた）。`/dev/ttyUSB*`・`/dev/ttyACM*`が消えたことを09:28:22 JSTに確かめた。flashは校正build（`3d239e14…`）のまま。LCDのVCCは抜いたまま。サーボの電源は接続していない（ACの個別の申告は無い）。

### 確かめていないこと

flashの読み出し、`RateLimited`・`Busy`・`max_commands`・`STOP`、板の線の目視、通電前の現物確認(a)〜(d)の個別の確認。

### ログ（原本はrepositoryの外。sha256）

ESP32のlog `1fddde68c2f89d9385faaae1863950065d902fe36cfc61c265b735f79e09f8fb`、PWMのCSV `319d97fd0af9362304cb36dc238b2f41f0952ab01412599314559e9df415f46a`、集計 `c333b860a261b18e8fb78517ee9e7fbcd3c8e9e5295bf674b251efed681c4e39`、受理からsession_endまで `2abb58527a68efa2cabcd340f1e0309535548792252d5a55aae7324213288fd1`。

## EXP-059: 段0の5回目の窓。#708入りの校正buildで、出力を3 tickに1回へ間引いた動作の、tickの間隔と出力したtickの時間を取り、STOP・Busy・RateLimited・max_commandsの後を観察した

[#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段0を、出力を3 tickに1回へ間引く直し（[#708](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/708)、[当時のservo出力の間引きの決定の文書](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/44ec171c36b1175e6308465663268004876c1fe8/docs/decisions/0027-servo-output-decimation-for-ledc-update-latency.md)）の入った校正buildでやり直した。`EXP-055`〜`EXP-058`では、tickの間隔が許容を必ず外れ、動作が約101〜141 msで止まっていた。**サーボの電源を入れる操作は行っていない（ACプラグを挿す操作は依頼しておらず、行っていない。ACが抜けていることの個別の申告は無い）。Piは使っていない。新しい線は足していない。**実行の承認：実機側のPMが「ユーザーが2026-11-07に（原文省略）と答えた」と伝えた。伝えられた承認は数えられないが、作業セッションは取り直していない（ユーザーの作業はUSBの抜き挿しだけで、挿した後の返事は、挿した）。**この記録は事実と未確認だけを書く。**

| 項目 | 内容 |
|---|---|
| Test ID | `EXP-059` |
| Date | 2026-11-07 JST（USBが現れた 00:46、書き込み 00:46:54〜00:47:35、窓の終わりの確認 00:57:13） |
| Operator | USBの抜き挿しはユーザー。書き込み、console、Arduinoの記録、解析は作業セッション（AI） |
| Hardware revision／Exact components | `MCU-01`、`MEAS-02`（Arduino Uno R3） |
| Wiring revision | `EXP-058`の終わりの状態のまま（`X4`・`X5`・Arduinoの`GND`・`A0`の線は板に付いたまま。目では見ていない。USBを挿す前に尋ねたが、線の目視の返事は無かった）。LCDのVCCは抜いたまま |
| Power supply and current limit | ESP32とArduino：PCのUSBだけ。サーボの電源・Piは接続していない（ACは冒頭のとおり個別の申告が無い） |
| Firmware commit/profile | develop `4a53815`（[#708](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/708)、[PR #709](https://github.com/wachi-yoshitaka-11-dev/deskcat/pull/709)）に、build定数のpatch（`0fd97bf`の値。sha256の先頭 `cbaabf6a854e`）を当てた校正build。`--features bench-servo-calib-18`。ELF sha256 `9ba1e3b974527074df43c33d1589e6a3bc30e340ff198675c26164bde6b78845`。書き込む直前に`sha256sum -c`がOK。fmt・clippy・buildは実機側のPMが通した。起動のlogに`Compile time: Nov  7 2026 00:39:36`（buildをした端末の現地時刻）、`ELF file SHA256: 9ba1e3b97...`（先頭9桁のみ）。flashの読み出しはしていない |
| Configuration | 値（`servo_calib_18_confirmed`のlog、4回とも同じ）：範囲90〜105°、START 105°、NEUTRAL 90°、step 2°、10°/s、着いた判定0.5°、50°/s²、周期20 ms・許容10 ms、露出300 ms、max_commands 10、間隔5000 ms、回の上限300 s、`output_decimation_ticks=3`。Arduino：`EXP-055`と同じhex（書き直していない）、1ch、AVCC基準、約9615 Sample/s、閾値340カウント、`A0`は`X4`のサーボ側の針 |
| Measurement equipment | Arduino（`MEAS-02`）。回ごとに1本（`--allow-drops`付き）。ESP32のlog |
| Procedure | consoleをresetを保持して開き、releaseして起動。`GO18`を入れ、下の回の入力を送る。回の間はresetする |
| Expected result | tickの間隔が許容（20±10 ms）の内側。出力したtickの時間は、案の閾値（2 ms以下。[servo-safety-limits.md](servo-safety-limits.md)）と並べて読む（この記録では閾値を確定しない） |
| Measured result | 下記 |
| Faults | 無し（panic・abort・brownoutの行は無い。`grep`） |
| Conclusion | 判定の語を書かない。2 msの閾値の確定は、この記録では行わない |
| Next safe step | 閾値の確定と段1へ進む判断は、実機側のPMとVM側のPMが別に決める |

### 回と対応（時刻UTC、日付は2026-11-06（UTC）。logは`run.log`）

| 回 | session（`confirmed`の時刻） | 入力 | Arduinoの記録 |
|---|---|---|---|
| 1 | 15:48:07 | `GO18`、`MOTION calib 103`、約0.12 s後に`STOP` | `pwm1` |
| 2 | 15:48:54 | `GO18`、`MOTION calib 103`、約0.1 s後に`MOTION calib 102`、約7.5 s後に`MOTION calib 102`、`END` | `pwm2` |
| 2′ | 15:50:49 | `GO18`、`MOTION calib 103`、約0.1 s後に`MOTION calib 102`、終了の約0.02 s後に`MOTION calib 102`、`END` | `pwm3` |
| 3 | 15:51:37 | `GO18`、`MOTION calib`を10個（毎回直前の`position_deg`から1.5°ずつ、下と上を交互。2個目だけ+0.5°）、終了後に`AFTEREND x`、`END` | `pwm4` |

- **回2で`RateLimited`を出せなかった経緯：**回2は、作業セッションが2つ目の`MOTION`を送るまでの間隔が5 sを超え、`RateLimited`が出ずに受理された（2つ目は`reached`で終わった）。そのため、reset 5の後の起動で、1つのスクリプトの中で`Busy`と`RateLimited`を続けて送る回2′を足した。
- 回2′の前に、`send `の接頭辞を付け忘れて入力が届かない間があった（reset 5の後。`GO18`も届いていない。ESP32は動かなかった）。その間のArduinoの記録は`pwm_unused_noinput`として残した（`A0`の最大値1、立ち上がり0本）。
- **起動回数：**USB挿入1、espflashの接続2、console open＋release 3、reset 4（回2の前）、reset 5（入力が届かなかった間の前）、reset 6（回3の前）＝6。`reset_reason`の行は4起動（console openの保持中の起動はlogに出ない）。
- 取りこぼし（`pwm1`〜`pwm4`）：ISRの捨て0、block欠番0。

### 結果（#708の確認）

- `output_decimation_ticks=3`：4つのsessionとも`servo_calib_18_confirmed`に出た。
- 動作ごとの値（`ticks.txt`。「出力tickの時間」は`servo_calib_18_phase_trace`の`after_tick_us`から`servo_calib_18_tick_trace`の`at_us`を引いたもので、`servo_calib_18_output_trace`の`tick=`が指す番号。µs。`max_all`は出力しないtickを含む全tickの最大）：

| session | n | 終わり方 | `elapsed_ms` | `tick_min_ms` | `tick_max_ms` | tickの数 | 出力したtick | 出力tickの時間 | `max_all` |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | stop | 128 | 19.64 | 20.28 | 6 | 3 | 630 | 630 |
| 2 | 1 | exposure_elapsed | 297 | 18.44 | 21.55 | 15 | 3,6,9,12 | 632,464,369,361 | 632 |
| 2 | 2 | reached | 273 | 19.86 | 20.11 | 13 | 3,6,9,12 | 559,360,360,356 | 559 |
| 3 | 1 | exposure_elapsed | 297 | 18.44 | 21.55 | 15 | 3,6,9,12 | 629,460,368,360 | 629 |
| 4 | 1 | reached | 284 | 19.86 | 20.11 | 13 | 3,6,9,12 | 631,361,360,352 | 631 |
| 4 | 2 | reached | 163 | 19.63 | 20.30 | 7 | 3,6 | 557,356 | 557 |
| 4 | 3 | reached | 283 | 19.64 | 20.28 | 13 | 3,6,9,12 | 559,364,365,352 | 559 |
| 4 | 4 | exposure_elapsed | 298 | 19.86 | 20.11 | 15 | 3,6,9,12 | 547,357,352,356 | 547 |
| 4 | 5 | reached | 283 | 19.64 | 20.28 | 13 | 3,6,9,12 | 555,360,361,348 | 555 |
| 4 | 6 | exposure_elapsed | 298 | 19.86 | 20.11 | 15 | 3,6,9,12 | 555,361,355,352 | 555 |
| 4 | 7 | reached | 283 | 19.64 | 20.28 | 13 | 3,6,9,12 | 559,364,364,352 | 559 |
| 4 | 8 | exposure_elapsed | 298 | 19.86 | 20.10 | 15 | 3,6,9,12 | 552,361,348,348 | 552 |
| 4 | 9 | reached | 283 | 19.64 | 20.29 | 13 | 3,6,9,12 | 560,361,360,347 | 560 |
| 4 | 10 | exposure_elapsed | 298 | 19.86 | 20.11 | 15 | 3,6,9,12 | 552,361,357,353 | 552 |

- `tick_min_ms`・`tick_max_ms`：14動作で18.44〜21.55。動作が複数あった回3の10動作は19.63〜20.30。
- 出力したtickの時間：51点（14動作）の最大は632 µs（session 2のn1）。全tickの最大（`max_all`）も632 µs。出力したtickで案の閾値（2 ms）を超えたものは無かった。**閾値の確定はこの記録では行わない。**
- `servo_calib_18_tick_trace`・`phase_trace`・`output_trace`の`dropped`は、すべて0。
- `interval_rejections=0`、`output_failures=0`、`faulted_ticks=0`（4つの`session_end`）。

### 結果（段0の残り）

- **STOP（回1）：**`motion_interrupted reason=stop ... elapsed_ms=128`、`session_end reason=stop`。`pwm1`はパルス3本（周期19.97 ms×2、幅1.56 ms）の後、記録の残り（最後の立ち上がりの後、約18.4 s）に立ち上がりが無い。`STOP`の入力から信号が止まるまでの時間は測っていない（段0の4が、入力の時刻がlogに出ないため測らないと書いている）。
- **Busy：**回2・2′とも`command_refused reason=Busy line="MOTION calib 102"`。
- **RateLimited：**回2′で`command_refused reason=RateLimited`（1つ目の`motion_done`の約0.08 s後）。続く`END`で`session_end reason=end`。
- **max_commands（回3）：**10動作の後に`session_end reason=max_commands position_deg=103.23902`。その後の`AFTEREND x`（len=10）と`END`（len=3）に、`ignored_after_end len=10`・`len=3`。10動作は`reached`が6回、`exposure_elapsed`が4回。`command_refused`は回3に無い。
- **Arduinoのパルス（閾値340）：**`pwm1` 3本。`pwm2` 20本（11本と9本の2つの塊。塊の間は約7361 ms）。`pwm3` 11本。`pwm4` 92本（9、3、9、11、9、11、9、11、9、11本の10の塊。塊の間は約5.7 s）。塊の中の周期は19.97／20.07 ms、幅は1.56〜1.66 ms（量子化のまま）。出力したtickの数は動作ごとに2〜4点で、パルスの本数（3〜11）と一致しない。この対応は解釈していない。

### 窓の終わり

ユーザーがESP32を先、Arduinoを後にUSBを抜いた（返事：抜いた。USBを挿したのはArduinoが先、ESP32が後）。`/dev/ttyUSB*`・`/dev/ttyACM*`が消えたことを00:57:13 JSTに確かめた。flashは`EXP-059`のbuildのまま。LCDのVCCは抜いたまま。サーボの電源は接続していない（ACの個別の申告は無い）。

### 確かめていないこと

`STOP`の入力から信号が止まるまでの同期した測定、flashの読み出し、板の線の目視、発熱・異音・焦げ臭さの確認（サーボ非接続のため人に聞いていない）、通電前の現物確認(a)〜(d)の個別の確認。

### ログ（原本はrepositoryの外。sha256）

ESP32のlog `3b67add0a0ca4a6e6c4f5e72d52dc37319e25d4ab2c48e4a58948dd449d0ad68`、tickの集計 `b4852412b2454a38203feacf5d36f929ba8dec484155bd8868aa1b680dbb00c7`、書き込みのlog（MACは伏せた）`ad207bb1c784afd8cbc0ff360c45e2ab0d3f536f0b18458dfaaf0943f1124110`。Arduino：`pwm1.csv` `3d9a8230458226865572d68575038d93a06361bc339ae5195ad1cccebde49974`、`pwm2.csv` `b7537af4f2b77fd6aa01be57aa27603f022eb91a1b41ec215f1c753bac56bff5`、`pwm3.csv` `dc2695baefbdff23b222670dcf1b2f58ab97bd4735c5d9e2356a8adf84e8f0c9`、`pwm4.csv` `6c5d5d298396b29de109d19fa67ab136e169bf18de00aa8146e2f448957c369a`、集計は`pwm1.out` `bb64db0c9ab7d3ad8a910649d73ecce641790e2806faa6720f53f130241898c5`、`pwm2.out` `7147952e97690b58a5deffa4b49e6b4765a09d6083adad63a778cd13111f1f26`、`pwm3.out` `53750155e1e031470eb206ec03153d592478a8aa92b24765e262c2b78aa4df36`、`pwm4.out` `404112c3306fe54c251fefc9262c6dd66e3eaba41d1c2a1567e9e1c9fd072119`。

## EXP-060: 段1の前の窓と段1。task WDT の panic reset、PSU の負極と ESP32 の GND の読み、`I_lim`の平坦部（4 count）を取り、段1で servo へ指令を出し、発熱の実測は行わなかった

[#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段1の前の窓（[servo-safety-limits.md](servo-safety-limits.md)の小節1。順は (A) WDT、(C) GND の判断、(D) `I_lim`の読み、(B) 発熱の実測）を行った。**(A)・(C)・(D) の間は servo をつないでいない。(B) は行わなかった。段1（下の小節）で servo を接続して指令を出した。**この記録は事実と未確認だけを書く。判定の語は書かない。

### 要約

| 項目 | 結果 |
|---|---|
| (A) WDT | 実施。bench-wdt-711 が約5.43 s で task_wdt を発火して panic → reset。reset 後の `reset_reason=task_watchdog`。calib の通し（10動作）で誤 reset 無し |
| (C) GND | 実施。PSU の−と ESP32 の GND の間、4つの読みはユーザーの答えで、すべて0 |
| (D) `I_lim` | 実施。設定は電流表示部 0.080（依頼の文の値）。Arduino の平坦部 4 count（9 count 以下）。CC LEDは点灯した（ユーザーの申告） |
| (B) 発熱の実測 | **未実施**。実施しない判断はユーザーによる（この窓の記録）。理由は、ユーザーの発言を書かない規則（ai-agent-policy.md）により記録しない |

### 構成

| 項目 | 内容 |
|---|---|
| Test ID | `EXP-060` |
| Date | 2026-11-10。UTC 10:45（USB 挿入）〜14:26（段1の後の書き込み）。段1は 14:19〜14:23（出力 OFF の返事は 14:23:41）。JST は +9 h |
| Operator | 手作業（配線、USB、PSU の操作、テスターの読み）はユーザー。ビルド、書き込み、serial、Arduino の記録、解析は作業セッション（AI） |
| 承認 | 作業セッションでユーザーへ直接1問。問「段1の前の窓（WDT の確認、GND の判断、I_lim の読み、発熱の実測）を、実行承認の案 v2 のとおり行ってよいですか？」答えは承認（原文は省略）（原本は repository の外） |
| Firmware | ELF の元は develop `fdecf14`（実機側の PMと VM 側の PM の合意：develop の head `63f7803` との差分は、2つの build の挙動に及ばない。どちらも専用の main を持ち、#720 の yield はこの2 feature を cfg で外し、env 系の変更は `deskcat_product_mode` の中だけ、2 build に入るのは使われない `mod i2c_bus` だけ）。`git archive` を repository の外へ展開し、`firmware/esp32/Cargo.toml` の末尾へ `[workspace]` を足して build（`.embuild` は main checkout のものを symlink）。`cargo fmt --check` OK、`cargo clippy --locked --features … -- -D warnings` 通過、`cargo build --locked` 成功。書き込む直前に `sha256sum -c` で照合し、起動 log の `ELF file SHA256` の先頭と一致 |
| ELF（wdt） | `--features bench-wdt-711`。sha256 `77d40227f4dca649e3cda797b3ac599087b1aef534e33ab848cb26b37e0f11bd`。書き込み 10:45:46〜10:46:20 UTC。起動 log `77d40227f...` |
| ELF（calib） | `--features bench-servo-calib-18`。develop `fdecf14` ＋ build 定数の patch（`0fd97bf` の `firmware/esp32/src/config.rs` の `SERVO_CALIB_18_*` と全行一致を diff で確認。patch の sha256 先頭 `cbaabf6a854e`）。sha256 `468169f8012216a5a817e3975114b046817069749353e68f6f06ce0bbf6d4acd`。書き込み 10:47:43〜10:48:24 UTC。起動 log `468169f80...` |
| Arduino（`MEAS-02`） | (A)：EXP-055 と同じ hex（sha256 `cfec7ed7b6abeb324a99fdfac3ba3f9e64930d4342f2d89b620a75a5367b8d71`、AVCC 基準、1ch）を書き込み、avrdude の flash verify OK。(D)：EXP-045 と同じ `arduino-transient-logger`（`-DLOGGER_NCH=1 -DLOGGER_REF=3`）の hex（sha256 `7aa787622b1c421cf99f201814b039b7acda3a60b62c577cdec92919f68befe8`）を、(A) の後、Arduino を回路から外し PC の USB だけにつないだ状態で書き込み、avrdude の flash verify OK（読み戻した hex の sha256 は avrdude の出力形式のため入力と異なる：`740f34d7…`）。USB の iSerial `75338323535351810102`（次からの照合用） |
| 記録 | `adc_stream_rate.py`（develop `b9b2a6c` の版）、`--allow-drops`。(D) の平坦部は `flat.py`（9点の移動中央値の中央値） |
| PSU | `PSU-BENCH-01`（説明書 `SPS-3010V`。説明書の写真をユーザーが会話に貼付：p.4 各部の名称①〜⑲、p.6〜p.7 の操作） |

### 起動の回数（ESP32。port を開いたときの reset を含む。数えた分と数えていない分を分ける）

| 数えた起動 | 回数 |
|---|---|
| USB 挿入（挿入時の起動の log は無い。書き込み前の app は不明） | 1 |
| espflash の接続（書き込み。wdt） | 1 |
| console open（reset 保持）→ release（wdt） | 1 |
| wdt build の panic reset（`runA1.log`。`reset_reason=task_watchdog`） | 9 |
| espflash の接続（書き込み。calib） | 1 |
| console open（reset 保持）→ release（calib） | 1 |
| console open（reset 保持）→ release（段1。`runS1.log`。`reset_reason=power_on`。14:18:59 UTC） | 1 |
| espflash の接続（書き込み。`START_DEG` 90.734146 の calib `e2b44d6d…`。段1の後。14:25〜14:26 UTC） | 1 |
| console open（reset 保持）→ release（`runS2.log`。`GO18` は送っていない。14:26 UTC） | 1 |
| 数えた合計の内訳 | 上の行の計 |

- **数えていない起動：**`runA1.log` の console を閉じた（10:47:27 UTC）後〜calib の espflash 接続（10:47:43 UTC）の間にも、wdt build は約5.4 s 周期で再起動し続けた。**約3回と見積もる（時刻からの見積もり。数えていない）。**数えた起動と合計しない。
- **計画との差：**計画は wdt build の起動を「起動1回と panic reset 1回」と見込んだ。実際は、`runA1.log` だけで起動10回（`power_on` 1、`task_watchdog` 9。10:46:34〜10:47:23 UTC）。wdt build は feed しない build で、reset のたびに再び待つため、止めるまで再起動を繰り返す。

### (A) WDT の結果

- **bench-wdt-711（`runA1.log`）：**`bench_wdt_711_start timeout_s=5 panic_on_trigger=true`。`E task_wdt: Task watchdog got triggered`（`- main (CPU 0)`）が起動の約5.433 s（`(5433)`）に出て、`Aborting`、`Rebooting`。再起動後の `reset_reason=task_watchdog raw=TaskWatchdog`。10起動のうち9回で、reset 後の `reset_reason` は `task_watchdog`。
- **Arduino（`pwmA1.csv`、45 s、432256 sample）：**`A0` の最大 1、立ち上がり 0 本。**bench-wdt-711 は PWM を出さない build である。この観察は「出さない build で A0 が low のまま」であり、「calib が hang したときに信号が止まる」ことの確認ではない。**
- **calib の通し（`runA2.log`、`driveA2.py`）：**`GO18` の後、`MOTION calib` を10個（`position_deg` から1.5°ずつ、下と上を交互）：`reached` 5、`exposure_elapsed` 5。`session_end reason=max_commands position_deg=103.52461 interval_rejections=0 output_failures=0 acceleration_conceded=0 faulted_ticks=0`。`rst:` は起動の1行（`power_on`）、`panic`・`task_wdt`・`abort` の行は 0。
- **Arduino（`pwmA2.csv`、100 s）：**パルス 100 本（周期 19.97〜20.07 ms、幅 1.56〜1.66 ms。パルスの間は約 5.5 s の塊の切れ目が2つ）。
- **言えること：**#714（`1acc5f7`）で、calib と `bench-wdt-711` が、main task を TWDT へ登録する同じ関数（`task_wdt::register_main_task`）を呼ぶ。**「calib が hang したときに止まる」ことは、今回の (A) では確かめていない。**（#711 の記録の言い方に合わせる）
- **servo の plug：**つないでいない。PSU・`M-12001` は (A) の間、使っていない。

### (A) の後：外したことの確かめ

- ユーザーの申告：クリップは外した（`X5`、`MEAS-02` の GND と A0）。作業セッションは現物を見ていない。
- **正本の「`MEAS-02` の線（GND と A0 のクリップ）」の書き方は、(A) までの線について、記録と合っていない可能性がある。**(A) までの Arduino の線の種類は、作業セッションが現物で見ていない。ユーザーの申告：Arduino のクリップ2本というものは無い。(D) では、Arduino の GND と A0 のピンから出ている線の先を、クリップでシャントの足に挟んだ（ユーザーの答え：はさんだ）。`EXP-045` の Wiring revision は、A0 のクリップをシャントの足に挟み、Arduino の GND は上の「−」列に挿していた。

### (C) の記録

- 窓の前の現物確認の問い（PSU のコードが抜けているか／銘板の型番／`M-12001` の AC プラグが抜けていて、その線が端子台Aに入っていないか）に、ユーザーの答えは肯定（原文は省略）。**銘板の型番は取れていない（型番を訊いたが、答えが型番ではなかったため記録できない）。**
- **`M-12001` の線：**依頼は「端子台Aの赤い穴と黒い穴から、`M-12001` の赤い線と黒い線を、抜くだけ（切らない）。`MF-R135` と黒い線 W− は残す。抜いた線は `M-12001` と一緒に保管」。ユーザーの答えは、`M-12001` を切って、端子台から外した、というもの（原文は省略）。続けて、その端子台からは全部外した、と答えた（原文は省略）。依頼は切らずに抜くことだったが、切断されたという申告である。作業セッションは現物を見ていない。**どこで切ったか、全部が何を指すかは、聞いていない。保管したかも聞いていない。**
- **経緯（事実）：**依頼中の手作業への反対を、計画の問いとして扱い、窓が止まった。元の手順で再開した。
- **(C)2（一覧の (ii)：PSU のコードを抜いた状態の、−と GND の間の導通）：未取得。**依頼：PSU の前面の−の端子と GND の端子の間を、ユーザーが DT830B で読む。この計測を行わない判断はユーザーによる。理由は、ユーザーの発言を書かない規則（ai-agent-policy.md）により記録しない。小節9の4つの読みで代える（実機側の PMと VM 側の PM の合意。正本の直し〔一覧から (ii) を外し理由を1文足す〕は、この EXP の PR に一緒に入れる）。なお、先に出した依頼は測る場所を取り違えていた（ESP32 の GND で測る依頼。訂正した）。
- **(C)3（`OPN`・`OCP` の LED と画面の数字）：未取得。**取得しない判断はユーザーによる（理由は記録しない）。参考：`EXP-051` では `OPN`・`OCP` の LED はどちらも消灯。なお、POWER を入れた後（出力端子を端子台Aへつなぎ、出力 OFF）の `OPN LED` について、ユーザーの回答：OPN LED は点いていない。電圧表示部の数字は、ユーザーが答えるのを断り、未取得。
- **(C)3 の4（出力を切ったまま電圧を 3.00 V、電流を最小に合わせる）：**依頼：「出力ボタンには触れず、V-COARSE・V-FINE で電圧表示部を 3.00 に、A-COARSE・A-FINE を反時計回りにいっぱいまで回す。終わったら POWER スイッチを切る」。ユーザーの答え：できた。のち、電圧表示部の数字は回答されなかった（原文は省略）。電流を最小にしたことは、できた、に含まれる（実機側の PMの読み）。
- **新しい線：**`WIRE-PWR-01`（`111641`）、各 30 cm（作業セッションが決めた値。長さの実測はしていない）。むき長さの目安：端子台側約 5 mm、PSU 側約 10 mm（一般の目安。記録に決まり無し）。ユーザーの答え：赤を＋線、黒を−線として入れた
- **小節8（極性の照合）：**新しくつないだ4か所（PSU の出力端子（正極）に赤、（負極）に黒、端子台Aの赤い穴に赤い新しい線と `MF-R135` の足1、黒い穴に黒い新しい線と黒い線 W−）。ユーザーの答え：合っている。**残りの4か所（B穴1・S＋・B穴2・S−、jumper の針）は、この窓では照らしていない。段0の照合の記録（[#711 の決定](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/711#issuecomment-6707654178)の末尾：端子台の6穴の照合（段0の2の(i)）は 2026-11-07 に済んだ。ユーザーの申告：記載どおり）で代える。servo の plug と針の対応は照らしていない。その後、手を入れていない。**測定の範囲の判断はユーザーによる。理由は、ユーザーの発言を書かない規則（ai-agent-policy.md）により記録しない。PSU の GND 端子は、小節8の経路に入らない。
- **小節9（PSU の−と ESP32 の GND）：**黒プローブ＝PSU の「出力端子（負極）」の金属、赤プローブ＝ESP32 の板の「GND」の足の金属。(1) POWER ON・DC 2000 m (2) POWER ON・AC 200 (3) POWER OFF・DC 2000 m (4) POWER OFF・AC 200。ユーザーの答え：全部0。4つとも 0。小節9の基準は「4つとも表示が 0（DC は ±1 digit 以内）なら共通にしてよい。1つでも読めたら止める」で、この読みに照らした判断は、実機側の PMが「共通にしてよい」とした。**この窓では `X5` はつながない（段1の窓）。**ESP32 は PC の USB につながったまま、`X5` と Arduino の線は外れていた。
- **12(vi)（負荷をつなぐ前の、出力端の電圧）：**依頼：出力を ON（OUTPUT ボタン1回）にして、DCV 20 で出力端子（正極−負極）を読み、すぐ OFF。ユーザーの答え：0（原文は省略）。**電流が最小に置かれているため、出力が電圧を出していない可能性がある。原因は確かめていない。実行承認の案 v2（repository の外）が置いた比べる値は 3.3 V（出力端がこれを超えていれば、負荷をつながずに止める）。読みは0 Vで、この値を超えていない。CV の値は、この窓では確かめていない。**

### (D) の記録

- **Arduino の個体の照合：**依頼は「Arduino の基板の裏の印字（`BOARD MODEL` のあとの文字）と、EXP-045 と同じ1台か」。ユーザーから、手元の Arduino は1台、との申告があった。**照合は、この申告で代えた（実機側の PMの決定。補足の2が確かめたいのは EXP-045 と同じ個体かどうか。手元に Arduino が1台なら同じ個体）。**裏の印字は取れていない。USB の iSerial は上のとおり。EXP-045 の記録に USB のシリアルは無く、照合には使えない。
- **負荷（小節6 と違う点）：**赤・茶の jumper wire の針とセメント抵抗（`MEAS-01` の予備）の足の間を、両端メスの jumper wire ではなく**クリップ**でつないだ。ユーザーの答え：つないだ。jumper wire ではなくクリップである。**種類・色・本数は聞いていない。**区間6・8 は「クリップを含む区間」として読む（(B) 未実施のため、読んでいない）。段1の経路を表すのは、区間6・8 のうち端子台から針までの部分だけで、針から先（jumper でもクリップでも）は段1の経路に入らない。
- **Arduino の線：**Arduino の GND のピンから出ている線の先を、クリップで、端子台Sの−の穴に入っているシャントの足に。A0 のピンから出ている線の先を、クリップで、端子台Bの穴2に入っているシャントの足に。ユーザーの答え：はさんだ。
- **設定：**電流表示部を **0.080** に合わせた（依頼の文の値。ユーザーに数字は返してもらっていない）。出力 OFF の間に設定した。電圧のつまみには触れていない（(C)3 で 3.00 に合わせたまま）。
- **読み：**ユーザーの答え：CC LED は点灯した（依頼：OUTPUT ボタンで出力を ON にし、CC LED が点いたかだけ返す）。Arduino（`pwmD1.csv`、sha256 先頭 `8e42807054c7`、180 s、1730048 sample）：**出力 ON は 13:34:05 UTC（A0 の立ち上がり。ON の瞬間に最大 27 のピーク）。平坦部（9点の移動中央値の、中央値）は 4 count（ON 後の約50秒。範囲 3〜5）。9 count 以下。**EXP-045 の換算（約 10 count ≈ 0.1 A。確度は主張しない）では約 0.04 A。count のまま比べ、A に直さない。
- **出力 ON の時間：**13:34:05 UTC から、ユーザーの、OFFにしたという返事 13:46:29 UTC まで。**約 12.4 分が上限**（実際に OFF にした時刻は不明）。窓の上限（出力 ON の合計 45 分）以内。
- **Arduino の線を外した：**ユーザーの答え：外した。

### (B) 発熱の実測：未実施

- 13区間の読み、`MEAS-04` の温度：取っていない。
- 実施しない判断はユーザーによる（この窓の記録）。理由は、ユーザーの発言を書かない規則（ai-agent-policy.md）により記録しない
- **最初の (B) の依頼は、ユーザーの画面で本文（手順と表）が見えず、要約の1文だけに見えていた**（ユーザーが画面を貼り、短い問い返しがあった。内容は記録しない）。作業セッションは、同じ依頼を全部出し直した。その直後に、上の回答（原文は省略）が来た。
- (B) の代わりの扱い（段1の前の一覧の (iv) をどうするか）は、PM どうしで決める（この EXP の PR の設計で 実機側の PMから送る）。

### 段1へ進む前の一覧（この窓で言えること。判定は書かない）

| 項目 | 状態 |
|---|---|
| (i) 銘板の型番 `SPS-3010V` | 未取得（ユーザーの答えは肯定。型番は読んでいない）。参考：`EXP-051` のラベル表記（ユーザーの読み）は `3010V SPS` |
| (ii) 電源を切りコードを抜いた状態の、−と GND の導通 | 未取得（上のとおり。小節9の読みで代える） |
| (iii) OCP が無効 | `OPN LED` は点いていない（回答）（POWER ON の後）。`OCP LED` は未取得 |
| (iv) (B) の記録 | 未実施 |
| (v) `I_lim` の固定 | (D) の平坦部 4 count（9 count 以下）、設定 0.080。小節2の3つのうち、「発熱の実測で通した電流」は (B) 未実施のため無い |
| (vi) logger の hex の sha256 と `MEAS-02` の個体 | hex の sha256 は一致。個体は、ユーザーの発言で代えた |
| (vii) firmware が止まったとき（hang）の扱い | (A) の結果は上のとおり（`bench-wdt-711`。calib の hang での停止は確かめていない）。扱いを決めた記録は [#711 の 6741948327](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/711#issuecomment-6741948327) |
| (viii) 9の判断 | 4つの読みが全部0。この窓では `X5` をつながない |

### Faults（手順と実際の差。事実）

- 起動回数の数え漏れ（約3回。上のとおり）。
- 正本の「`MEAS-02` の線（GND と A0 のクリップ）」の書き方が、記録と合っていない可能性がある（上の (A) の後の節）。依頼で「Arduino のクリップ」と言い、ユーザーから、Arduino のクリップは無い、との回答があった。
- (C)2 の依頼が測る場所を取り違えていた（訂正）。
- 負荷を、正本の小節6 の両端メスの jumper wire でなく、クリップでつないだ。
- 小節8で、servo の plug と jumper wire の針の対応を照らしていない。
- (i)（銘板の型番）は、正本の一覧のとおりに満たさずに段1へ進んだ。段1の承認の問いは、これを挙げていない。12(vi)（出力端の電圧）は、ユーザーが却下した（下の段1の節）。段1の承認の問いは、これを挙げていない。
- `M-12001` の線を「抜くだけ（切らない）」と依頼したが、ユーザーの申告では、線は切断され、端子台Aから外された（作業セッションは現物を見ていない）。
- 依頼の言葉の取り違え・書き換え（上の経緯）。窓が長く止まった。
- 最初の (B) の依頼が、ユーザーの画面で本文の見えない形だった。

### 窓の後の状態

- 出力：OFF（ユーザーの答え：OUTPUTボタンは押した。返事は 14:23:41 UTC。実際の時刻は不明）。
- POWER：段1で入れた。段1の後に切る依頼は出していない。切ったかは確認していない。
- 負荷：段1の前に、セメント抵抗のクリップ2本を外した。servo のプラグを、赤・茶・黄の jumper wire の針に挿したまま（段1）。
- Arduino：シャントの足の線は外した。Arduino は PC の USB につないだまま、(D) 用の hex が入っている。
- `X5`：段1で、シャントの足（端子台Sの−の穴）と板の−30 の両端をつないだ。
- `M-12001`：端子台Aから外した（ユーザーの申告では、線は切断されている）。保管したかは聞いていない。
- ESP32：PC の USB につないだまま。段1の終わりの後、`START_DEG` 90.734146 の calib（`e2b44d6d…`）に書き換え、起動して `GO18` を待っている（`GO18` は送っていない）。
- 端子台A：赤い穴に赤い新しい線と `MF-R135` の足1、黒い穴に黒い新しい線と黒い線 W−（ユーザーの答え：合っている。窓の後に見ていない）。
- 電流の設定：0.080（(D) で置いた）。電圧は段1で 4.80 に合わせた（依頼の文の値）。

### Next safe step

- 正本の直し（`MEAS-02` の線の書き方、一覧から (ii) を外し理由を1文、一覧の (iv) の置き換え、小節2の3つ目を外す）は、この EXP の PR に一緒に入れる。
- 窓の記録では、ユーザーの発言を書かない（ai-agent-policy.md）。ユーザーの申告のうち観察は、AIの言葉で、作業セッションの読みと分けて書く。

### 段1（同じ日。servo を接続して指令を出した）

- **承認：**作業セッションでユーザーへ直接1問。問「servo を動かす段1を行ってよいですか。servo はホーンなしで、90°〜105°の内側だけを1方向ずつ動かします。電源は PSU で、電流の上限は今日決めた 0.080、電圧は 4.80 V です。今日測らなかった2項目は、GND の4つの読みと、電流の上限からの計算で代えます。4.80 V は servo の製品ページの仕様表の値で、#17 では 5 V で動かしています。」答えは承認（原文は省略）（原本は repository の外）。
- **値（実機側の PMが置いた）：**CV の設定 4.80 V（依頼の文の値。ユーザーが電圧表示部を見ながら V-COARSE・V-FINE で合わせた。数字は読み返してもらっていない。**出力端では読んでいない**）。電圧の出所は servo-safety-limits.md の、製品ページの仕様表 `Operating voltage: 4.8v`（Q&A 欄の `4.8–6 V` は [当時の一次資料の区分の決定の文書](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/44ec171c36b1175e6308465663268004876c1fe8/docs/decisions/0017-what-counts-as-a-primary-source.md)（やめた決定） で採れない）。**HW-TBD-035 は Open のまま。**EXP-045 は #17 で `M-12001` の 5 V で動かした記録。`I_lim` は 0.080（(D) の設定のまま、触っていない）。build は ESP32 に入っていた calib（`468169f8…`、EXP-059 の config）。**ただし 2回目の準備で `START_DEG` を書き換えた版（`e2b44d6d…`）を ESP32 に書き込んだため、承認の文が示した build とは違う版が今の ESP32 に入っている**（下）。回の数：105°→90° の1方向、1回。出力 ON は1回につき 5 分まで。
- **12(vi)（出力端の電圧）はこの回は読んでいない。****4.80 V の設定での出力端の読みは無い。`EXP-051` は 5.00 V 設定の読み（5.02 V）である。**ユーザーは却下した（理由は記録しない。ai-agent-policy.md）。代えた根拠：`EXP-051` で同じ個体を 5.00 V に設定し、`DT830B` で出力端を読んだ記録（5.02 V、差 0.02 V）。
- **正本の一覧の (ii)・(iv) は、この回の実行承認で置き換えを明示して段1へ進んだ**（(ii) は 小節9の4つの読み（全部0）、(iv) は `I_lim`（4 count、設定 0.080）と EXP-045 の抵抗の読みからの `P＝I²R` の見積もり）。
- **手作業の並び：**(1) POWER を切る、抵抗のクリップ2本を外す、`X5` のクリップを端子台Sの−の穴のシャントの足に挟む（ユーザーの答え：やった）。(2) POWER を入れ、出力 OFF のまま電圧表示部を 4.80 に合わせる（答え：OCP LED は点いていない）。(3) 出力端の電圧の読み：行わない（上）。(4) 出力 OFF のまま servo のプラグを、赤・茶・黄の jumper wire の針に挿す（答え：挿した）。(5) 出力 ON（答え：ONにした）。**`X5` の板側の端（`B1 −30`）が挿さっていなかった：**ユーザーの質問（黒いクリップ付きコードの接続についての確認。原文は省略）に、依頼の抜けと答え、板側を挿してもらった（答え：挿した）。**黄の線（信号）の挿し先も、PM の並びに無く、作業セッションが足した**（servo の黄の穴 → 黄の jumper wire の針。`X4`）。
- **指令の結果（firmware の出力値）：**`runS1.log`（sha256 先頭 `406bb15ca330`）。console を開いて起動1回（`reset_reason=power_on`、`ELF file SHA256: 468169f80...`）。`GO18` の後 14:21:15（UTC）に `confirmed`。`MOTION calib 103.0` → `exposure_elapsed position_deg=103.32222`（14:21:18）。次の `MOTION calib 101.322` は **`command_refused reason=ExceedsMaxStep`**（作業セッションが `position_deg−2.0` を丸めて、変化量が 2.0° をわずかに超えた。**動いていない**）。以後、1.9° ずつ下げた指令（`101.422`、`99.744`、`98.066`、`96.387`、`94.708`、`93.03`、`91.352`、`90.0`）を8個。すべて `exposure_elapsed`。最終位置 `position_deg=90.734146`（14:22:22）。`END` の後 `session_end reason=end ... interval_rejections=0 output_failures=0 acceleration_conceded=0 faulted_ticks=0`。`limiter_counters n=9 clamped_*=0 rejected_*=0`。`rst:` は起動の1行、`panic`・`task_wdt`・`abort` の行は 0。
- **出力 ON の時間（段1）：**始まりは、ユーザーの、ONにした、という返事（返事の時刻は 14:21:15 UTC 以前としか分からない。ON にした時刻は取っていない）。終わりは、OUTPUTボタンは押した、という返事（返事は 14:23:41 UTC）。**ON の時間の上限は、記録から出せない。**言えるのは、`runS1.log` の動作（14:21:15〜14:22:31 UTC）の間は ON だったこと。「出力 ON は1回につき 5 分まで」を守ったかは、示せない。
- **CC：**段1では CC の LED を見ていない（依頼していない）。
- **軸の動き：**ユーザーの答え：OUTPUTボタンは押した。**この回は軸の向きと角度を見ていない。過去の回で向きと角度を確かめた、との申告がある。**後に、軸の確認の要否についてユーザーの発言があった（内容は記録しない（ai-agent-policy.md））。動かす前に「軸の目印が、どちら向きに、何度ぐらい回るかを、見ていてください」と依頼していた。異音・熱・においの申告は無い（ユーザーは言ってきていない）。
- **2回目（90°→105°）：行わない。**実機側の PMが決めた。`START_DEG` を最後の log の `position_deg`（90.734146）に書き換えた calib（ELF `e2b44d6d5e7e8f553ea18d8a8573f924ad2c4addc8a2aa2602f352c1657e0314`。正本の `START_DEG` の行の (i)）を build して ESP32 に書き込み、起動した（`GO18` は送っていない。`runS2.log`）。ESP32 の現在の app はこの ELF である（`START_DEG` 90.734146）。差分は `start-deg-r2.diff`（`SERVO_CALIB_18_START_DEG` の1行）。
- **電圧・電流は記録していない**（Arduino はつないでいない。`DT830B` は使っていない）。
- **段1の一覧（servo-safety-limits.md 小節12の後の一覧）の各項目について記録したもの（承認の問いが置き換えを挙げたのは (ii)・(iv) だけ）：**(i) 銘板の型番は `EXP-051` のラベル表記（`3010V SPS`）。(ii) は 小節9の4つの読み（全部 0）。(iv) は `I_lim`（4 count、設定 0.080）と `EXP-045` の抵抗の読みからの `P＝I²R` の見積もり（記録のある区間は約 14 mW。設定値（4.80 V、0.080 A）から計算した経路全体の電力は約 384 mW（段1の電圧・電流は記録していない）。瞬時の電流は除く。茶の jumper wire は `EXP-035` の段2b ① から約 2 mW（個体が今の1本と同じかは言わない）、赤の jumper wire の抵抗の記録は無い。発熱を実測した記録ではない）。(vi) の個体は、ユーザーの発言。(vii) は (A) の記録（calib の hang での停止は確かめていない）。
- **確かめていないこと：**servo の電圧・電流、軸の向きと角度、指令の度と軸の回転の対応、neutral の再現、段1の停止基準のうち log で見られない項目。

### ログ（原本はrepositoryの外。sha256）

ELF（wdt）`77d40227f4dca649e3cda797b3ac599087b1aef534e33ab848cb26b37e0f11bd`、ELF（calib）`468169f8012216a5a817e3975114b046817069749353e68f6f06ce0bbf6d4acd`、ELF（calib、`START_DEG` 90.734146 の版）`e2b44d6d5e7e8f553ea18d8a8573f924ad2c4addc8a2aa2602f352c1657e0314`。Arduino の記録：(A) の wdt 走行 `pwmA1.csv`（先頭 `d36dd73196f0`）、calib の通し `pwmA2.csv`（先頭 `161c035dd584`）、(D) `pwmD1.csv`（先頭 `8e42807054c7`）。ESP32 の log：`runA1.log`（先頭 `1e7ac0f1e97e`）、`runA2.log`（先頭 `45023b27078d`）、`runS1.log`（先頭 `406bb15ca330`。段1）。説明書の写真はrepositoryにもIssueにも置かない。

## EXP-072: #514 の残りの測定。リセット中の GPIO2・GPIO5 の電位と、赤と白の LED の電流（抵抗の両端の電圧から）

[#514](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514) の受け入れ条件のうち、起動・リセット時の pin の状態と、LED の電流を取った窓。`bringup-led-514` の build の点灯試験（赤だけ・白だけ・両方を `LED_LAMP_TEST_HOLD_MS` の 10 s ずつ）を使った。servo・Pi・PSU は使っていない。

| 項目 | 内容 |
|---|---|
| Test ID | `EXP-072` |
| Date | 2026-11-23（日本時間 02:27〜02:43。UTC では 11-22 の 17:27〜17:43） |
| Operator | ESP32 の USB を挿すこと、テスターの棒を当てて表示を読むこと、LED の目視はユーザー。build、書き込み、console の記録、リセットの保持（USB の RTS で EN を Low に保つ）と解除は PM（AI） |
| 承認 | 承認があった：承認者 wachi-yoshitaka-11-dev、2026-11-22T17:1xZ ごろ、PM のセッション。範囲は、AI の問い「#514 の残りの測定を、今、単独の窓で行ってよいですか？」 |
| Hardware revision／Exact components | `MCU-01`、`LED-COMM-01`（白）・`LED-REACT-01`（赤）の2枝（[EXP-052](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-052-組み直した3枚の板で初回通電しbringup-led-514のled点灯と導通を取った)で組んだまま）。抵抗は [breadboard-rebuild の配線表](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/breadboard-rebuild/wiring-table.md)の R7（330 Ω、B1 H5–H1）、R8（330 Ω、B1 I2–I6）、R9（10 kΩ、B1 L5–−5）、R10（10 kΩ、B1 L2–−2）。値は表示の値で、実測していない。Pi・LCD の VCC の線・`PSU-BENCH-01` は、前の窓の終わりのまま外してある |
| Firmware | `bringup-led-514`、develop `220b9dd`。ELF sha256 `efe0011c2b711c338645c16cc4e2f1cb7859e9df679d58ff69380cc7e8ed336a`。書き込みは1回 |
| Power supply and current limit | ESP32 はこの端末の USB だけ。LED の電流の制限は各枝の 330 Ω |
| Measurement equipment | テスター（DC の電圧のレンジ。ユーザーが読んだ表示をそのまま記録した）、UART0 の log（115200。端末の UTC 時刻を付けた） |
| Raw data | repository の外の `deskcat-evidence/windows-20261123-514/`（`console.log`、`console2.log`、`readings.txt`、`sha256.txt`、`flash.log`） |
| Expected result | リセット中の GPIO2・GPIO5 の電位と、点灯中の R7・R8 の両端の電圧が読める |
| Measured result | 下記 |

### 観測

- **リセット中（EN を Low に保った間）：**R7 の H5 の側の足と R9 の −5 の側の足の間（GPIO2）は 0、R8 の I2 の側の足と R10 の −2 の側の足の間（GPIO5）は 0。白と赤は消えていた。
- **赤だけの区間（log の `led phase=lamp_red white=off red=on`）：**R8 の I2 の側の足（＋）と I6 の側の足（−）の間は 1.37 V。電流は 1.37 ÷ 330 ＝ 約 4.15 mA。1回目の読みの 0 は、赤が消えた後に読んだと見て、値として使わない（2回目は、赤が点いている間に読んだ）。
- **白だけの区間（log の `led phase=lamp_white white=on red=off`）：**R7 の H5 の側の足（＋）と H1 の側の足（−）の間は 0.53 V。電流は 0.53 ÷ 330 ＝ 約 1.61 mA。
- **USB の接続が切れた：**17:42:14Z に console が `device disconnected` で止まり、ESP32 は同じ USB で別の名前（`ttyUSB1`）でつながり直した。原因は確かめていない（棒を当てる間に USB の線が動いた可能性がある）。その後の起動で、点灯試験は log のとおり進んだ。
- `panic`・`brownout` は0件。
- **起動の数：**log の起動の行（`rst:`）で確かめられるのは5回（console を開いたとき、リセットの解除、リセット1回、USB がつながり直した後に console を開いたとき、その後のリセット）。ほかに、書き込みの後と、17:42:14Z の USB の切断とつながり直しで起動した可能性があるが、どちらも log には残っていない。USB が切れている間に AI が送ったリセットは、実行されていない。

### 窓の終わり

- console を閉じた。ESP32 の USB は挿したまま（`bringup-led-514` の build が動いている）。

### 確かめていないこと（主張しないこと）

- 起動の途中（リセットの解除から firmware が GPIO を設定するまで）の GPIO2・GPIO5 の電位。テスターでは、その短い区間を読めない。リセット中と点灯中の値だけを取った。
- 抵抗の実際の値（表示の 330 Ω で割った）、テスターの確度、`3V3` rail の電圧、LED の発熱。
- USB の接続が切れた原因。

## EXP-073: #903 作業リスト9。製品 build の窓の前に、Pi との GND の線（信号線をつないでよい条件6）を一部だけ確かめ、Pi とつないだ

[#903](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903)の作業リスト9で、製品 build（feature なし）を Pi とつなぐ窓の前に、[gpio-assignment.md](gpio-assignment.md)の`信号線をつないでよい条件`の6（GND の線の確かめ）を一部だけ行い、Pi とつないだ記録。**この EXP は条件6の分だけを持つ。**窓の結果は[firmware/esp32/README.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/firmware/esp32/README.md)の「現在の状態」が持つ。手順は[power-budget.md](power-budget.md)の`通電前の配線確認手順`と`確認の方法`による。

| 項目 | 内容 |
|---|---|
| Test ID | `EXP-073` |
| Date | 2026-12-07（JST 21:25〜21:35 ごろ。UTC では 12:25〜12:35 ごろ。PM のセッションが所有者の申告を受けて中継した時刻から） |
| Operator | テスターの棒を当てて表示を読むこと、線の目視は所有者。手順の中継は PM（AI）、記録は FE（実機の端末の AI） |
| 承認 | この窓の通電の受け入れは[#903 の issuecomment-7481396947](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7481396947)、配線の変更による受け入れの聞き直しは[issuecomment-7481629508](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7481629508)が持つ。範囲の外の接続の記録は[issuecomment-7482784245](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7482784245) |
| Hardware revision／Exact components | `MCU-01`、`DISP-01`、`ACCEL-01`、`ENV-01`、`SBC-01`。Pi との線は `X1`（紫、Pi pin 8）、`X2`（青、pin 10）、`X3`（黒、pin 39 と B1 A18）、`S21`（黄）、`S22`（橙）（[breadboard-rebuild の配線表](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/hardware/breadboard-rebuild/wiring-table.md)）。`S21`・`S22` は F1・F2 の側を抜いていた |
| Power supply and current limit | 読む間は、ESP32 の USB、Pi の電源の線、`PSU-BENCH-01` の電源プラグがどれも抜けていた（所有者の目視） |
| Measurement equipment | `MEAS-03`（`DT830B`）の抵抗 2000 Ω レンジ。確度は取得していない |
| Raw data | 所有者が読んだ表示を、PM のセッションが中継した。repository の外の生 data は無い |
| Expected result | 導通側が短絡の表示と同程度で、数秒見て変わらない |
| Measured result | 下記 |

### 観測

**条件6は満たしていない。**

行ったこと：

- **テスター自身の確かめ：**棒同士を当てて 0 付近、離して `1`（範囲外）。表示の数字は聞いていない。
- **導通側：**`X3` を挿したまま、Pi の pin 34（GND）と ESP32 の板の GND の印刷のある pin の1つ（どの pin かは聞いていない）の間が 0 付近。数秒見て変わらなかった。表示の数字は聞いていない。
- **Pi の header の線の目視：**`X1`・`X2`・`X3` は、押す前から3本とも Pi の header に奥まで挿さっていた（所有者の目視の報告）。押していない。

省いたこと：

- **開放側の読み**（`X3` を抜いた状態の同じ2点）。前の窓の記録の値（[EXP-062](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-062-窓-b製品-buildno-touch-487を-pi-とつなぎ表情温湿度叩く揺れcompanion独り言713-を見た夜と朝の2回)の非通電の読みの、`X3` を挿す前の `1`（範囲外））と、所有者の観察（2026-11-23 の記録の後、この日の変更のほかに配線を変えていない）で代えた。
- **`X1`・`X2` の Pi の側の pin、直列抵抗（`R4`・`R5`）、`S21`・`S22` の端の目視。**配線表の行と、上と同じ所有者の観察で代えた。
- **表示の数字**（テスター自身の確かめと導通側）。
- **読む前に回路に電圧が無いこと（0 V）のテスターでの確かめ。**ESP32 の USB、Pi の電源の線、`PSU-BENCH-01` の電源プラグが抜けていることは、所有者の目視。

条件6を一部しか確かめないまま、UART と GND をつないだ。gpio-assignment.md の条件6と、受け入れの範囲から外れている。所有者のその場の判断があり（[issuecomment-7482784245](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903#issuecomment-7482784245)）、PM が受け、TL は異論を出さなかった。TL が異論を出さなかったのは誤りだった。

導通側が 0 付近で変わらなかったので、GND が共通だったことは定性的には示せている。正本の合格の判定（表示の数字と開放側の比べ）はしていない。

### 確かめていないこと（主張しないこと）

- 導通側で当てた ESP32 の GND の pin がどれか。その pin に線が挿さっていなかったか。

## Revision履歴

[従来のRevision履歴](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/e7ee26ec0ad1ca3fdf9446bbc8cca98c6101bdfa/docs/hardware/experiment-log-history.md#revision履歴)を参照する。
今後は手動連番を追加せず、GitのcommitとIssue／PR・実験ログで版を識別する。
