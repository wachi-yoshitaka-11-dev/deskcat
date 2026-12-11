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
| [EXP-002](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-002-内蔵基準電圧の校正比率法) | `HW-TBD-034` 作業2 | [power-budget.md](power-budget.md)の`基準電圧が未解決である（設計上の論点）` |
| [EXP-003](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-003-段階b-1でのgnd-topologyと入力headroom) | `HW-TBD-034` 作業3 | [power-budget.md](power-budget.md)の`GND topology（測定前に必ず確定させる）` |
| [EXP-004](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-004-gnd-offsetを両極性で測る) | `HW-TBD-034` 作業3 | [power-budget.md](power-budget.md)の`GND topology（測定前に必ず確定させる）` |
| [EXP-005](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-005-5v-pinとavcc-pinの差の上限) | `HW-TBD-034` 作業2 | [power-budget.md](power-budget.md)の`基準電圧が未解決である（設計上の論点）` |
| [EXP-006](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-006-ポーリングログの試運転) | [#247](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/247)測定計画3節 | 値の正なし（手順が機能することの検証記録） |
| [EXP-007](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-007-journal永続化と直後のpi再起動) | [Hardware Safety Policy](../governance/hardware-safety-policy.md) §11、[#247](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/247) | 値の正なし（事象記録） |
| [EXP-008](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-008-段階b-1でのpi単体build負荷比較とesp32側基準値) | `HW-TBD-023`（この記録は判定に使っていない） | 値の正なし（`HW-TBD-023`が未確定であり、正本側に置ける確定値がまだ無い） |
| [EXP-009](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-009-案aの再現3回と停止時刻の記録) | [#247](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/247) | 値の正なし（事象記録。原因は未確定） |
| [EXP-010](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-010-pi入力の独立観測系の構築と初回測定) | `HW-TBD-034` 方式1のPi入力への拡張 | [power-budget.md](power-budget.md)の`5 V railをADCへ直結する条件`、`GND topology（測定前に必ず確定させる）` |
| [EXP-011](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-011-en保持での起動時状態の再測定lcd-cslcd-rsttouch-cslcd-bl) | `#2`受け入れchecklist項目6・7 | [gpio-assignment.md](gpio-assignment.md)の`競合check` |
| [EXP-012](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-012-m-12001cableのplug側破片を使ったvbusgnd極性判定) | `HW-TBD-021`／`022`（案Bのingress実装） | [power-budget.md](power-budget.md)の`M-12001のcableを受ける端子台` |
| [EXP-013](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-013-ブレッドボード上でのingress保護回路ptcmosfetの通電検証) | `HW-TBD-030`（`PROT-RP-01`の向き）、`HW-TBD-034`（`この試験から次へ渡すもの`の宛先） | 値の正なし（仮組みでの動作確認。定格表の検証ではない） |
| [EXP-014](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-014-env-01bme280のj3はんだジャンパの実施記録) | `HW-TBD-005`（`J3`のはんだ付け。**closeしていない**） | 値の正なし（**測定値を1つも持たない。**状態の正は[sensor-datasheet-notes.md](sensor-datasheet-notes.md)の`jumper（AE-BME280）`節） |
| [EXP-015](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-015-accel-01adxl345env-01bme280のesp323v3-pin給電による初回通電とdevice-id読み出し) | [#15](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/15)／[#16](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/16)受け入れ条件 | [sensor-datasheet-notes.md](sensor-datasheet-notes.md)のDevice ID行、[gpio-assignment.md](gpio-assignment.md)の`電源pinの短絡・誤配線の確認（非通電）`表 |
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
| [EXP-030](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-030-sg90の測定用buildgo17入りでサーボを接続しない状態と接続した状態のpwmac投入と動作時の5-vと33-vの変化をarduinoで記録した) | [#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の受け入れ条件2・5・6（段1・段1b・段2と再駆動2回） | 値の正なし（観察の記録。条件5の値は`HW-TBD-034`が未解決のため合否を導かない） |
| [EXP-031](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-031-bme280env-01の試験buildenv-sample-16でraw値と変換値を観測しswitchbotの表示と並べた) | [#16](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/16)の実機確認。BME280（`ENV-01`）のraw値と変換値の観測、`MEAS-04`（SwitchBot）の表示との並置 | 値の正なし（観測の記録。確度・気圧・timeout・disconnect・CRC・not-readyは取れていない） |
| [EXP-032](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-032-piのserial_linkで実portgpio-uartを開きlink-probeによる切断の判定と再接続の上限11とplay_motionの拒否の4経路12を観察した) | [#11](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/11)の実port（GPIO UARTの`/dev/serial0`、115200）でのlink probeによる切断の判定と再接続の上限の観察と、[#12](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/12)の`play_motion`の拒否4経路の確認 | 値の正なし（観察の記録。受け入れ条件を満たしたとは書かない。「1回の喪失判定と回復」だけの観察、実motionの非二重実行は取れていない） |
| [EXP-033](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-033-accel-01adxl345の静止sampleaccel-sample-15の初回通電) | [#15](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/15)の静止sample（`accel-sample-15`、ESP32の`3V3` pin給電、LCDは切り離し） | 値の正なし（観察の記録。offset、個体の感度、noiseの下限は確かめていない） |
| [EXP-034](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-034-sg90の90度指令でshuntを戻りに入れた配線ユーザーの申告導通は未確認でac投入時と動作時のarduinoの読みとreset回数を記録した) | [#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の90度指令の測定窓。shunt（`MEAS-01`）をサーボのGNDの戻りに入れた配線（ユーザーの申告。導通は未確認）でのArduinoの読み（AC投入時と動作時。記録Bは欠番1件を含む。位置は動作の約28秒前）と、ESP32のreset回数 | 値の正なし（観測の記録。電流への換算の確度は主張しない。`HW-TBD-034`は未解決） |
| [EXP-035](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-035-サーボを外し既知の負荷で戻りの経路の抵抗を調べa0の読みと電流の関係を記録した) | [#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の案2の窓。サーボを外し、`EXP-034`の戻りの経路へ330 Ωの並列の負荷（10本・20本）をつないだときのArduinoの読み（A0）と、レーン間の電圧。段2bで、負荷20本のまま戻りの経路を6区間に分けた電圧降下（`DT830B`の`200 mV`レンジ）。窓の終わりにサーボ系の線を外した | 値の正なし（観測の記録。サーボの電流は主張しない。`HW-TBD-034`は未解決） |
| [EXP-036](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-036-bme280env-01の変換時間をoversampling-1倍と16倍で観察しその間のheartbeatの間隔を記録したenv-sample-16とenv-sample-16-slow) | [#16](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/16)の受け入れ条件5（遅い変換が上位taskをblockしない）の実機観察。`env-sample-16`（oversampling ×1）と`env-sample-16-slow`（×16）を、起動ごとの`env_conversion`の所要時間と、heartbeat・health snapshotの間隔で比べた。各3回、30秒ずつ | 値の正なし（観測の記録。BME280の確度、受け入れ条件5の判定は主張しない） |
| [EXP-037](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-037-lcdをつないだesp32へmem-probe-23のbuildaと製品buildbを書き込みpiの独り言show_textで描画時間とheapstackを観察した) | [#23](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/23)の実機の窓。LCDをつないだESP32へ、`mem-probe-23`のbuild（A）と製品build（B）を書き込み、Piの独り言（`show_text`）の描画時間（`accept_to_draw_ms`）と、Aの`mem_probe`（空きheap、最小の空きheap、main taskのstack残量）を、固定文（10字・13字）で観察した | 値の正なし（観測の記録。RAMの最大使用量は測っていない。`PROTO-TBD-007`は未解決。BのESP32のログは取れていない） |
| [EXP-038](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-038-touch-sample-14のbuildでlcd-module上のxpt2046touch-01のraw値をtouch用5本を足した配線で観察した) | [#14](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/14)の実機の窓。touch用の5本を足し、`touch-sample-14`のbuildでXPT2046のraw値（X・Y・Z1・Z2、`T_IRQ`のlevel）をidleと操作の間に観察した | 値の正なし（観測の記録。操作の指示35回に対し`irq_low=1`の連続する塊は9個で、原因は調べていない。受け入れ条件の判定は書かない） |
| [EXP-039](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-039-製品buildfeatureなしでadxl345accel-01を叩きtappedがpiへ届いてsurprisedがlcdに出るまでを観察した) | [#22](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/22)の実機の窓。製品build（featureなし）で、ADXL345のmoduleを指で軽く叩いた間の経路（`tap_detected`→`tapped`→Pi→`set_expression Surprised`→`face_drawn`）と、静止区間の`tap_detected`の件数を観察した | 値の正なし（観測の記録。12件の標本で`B − A`は540〜550 ms。静止区間は1回目60秒で0件、取り直しは`deskcatd`が止まっていてPiに届く経路ではない。Pi側のlogに受理の行は無い。受け入れ条件の判定は書かない） |
| [EXP-040](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-040-製品buildfeatureなしを入れ替えたdeskcatddevelop-c9c3d25につないでtapのsurprisedまでをpi側の受信時刻つきで取りpiに届く経路で静止区間を2回取った) | [#22](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/22)の2回目の実機の窓。製品build（featureなし）を、入れ替えた`deskcatd`（develop `c9c3d25`）につなぎ、ADXL345のmoduleを叩いた間の経路をPi側の受信時刻つきで取り、Piに届く経路で静止区間を2回取った | 値の正なし（観測の記録。ESP32の`Send`は9件、Pi側の`tapped_received`は9件、`B − A`は540〜590 ms（8件）、静止区間の`tap_detected`は60秒×2とも0件。受け入れ条件の判定は書かない） |
| [EXP-041](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-041-touch-sample-14とtouch-lcd-14をtouch用5本を足した配線で動かしmarkの時刻つきで見逃しを数えlcdを描きながらtouchを読んだ) | [#14](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/14)の2回目の実機の窓。製品build（書き込みなし）でLCDの描画を目視し、`touch-sample-14`で操作ごとの`MARK`と`T_IRQ`の変化の時刻を突き合わせ、`touch-lcd-14`でLCDを描きながらtouchを読んだ | 値の正なし（観測の記録。受け入れ条件の判定は書かない） |
| [EXP-042](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-042-bme280env-01の試験buildenv-sample-16-repeatで変換を繰り返す間のheartbeatの間隔switchbotとの並置橙の線sdiを抜いた起動を観察した) | [#16](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/16)の受け入れ条件3・4・5の実機観察。変換を繰り返す試験build（`env-sample-16-repeat`）で、heartbeatの間隔とmax_read_gap_msを5回の起動で取り、SwitchBotとBME280の値を3点並べ、橙の線（SDI）を抜いた起動で`env_fault`の分類を見た | 値の正なし（観測の記録。確度、not-ready・`i2c_timeout`の実機での出力、受け入れ条件の判定は書かない） |
| [EXP-043](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-043-accel-01adxl345の静止sampleを5姿勢で取りaccel-sample-15叩く強さを段階づけてtap_detectedを合図の時刻つきで数えたtap-21) | [#15](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/15)の受け入れ条件の実機観察。`accel-sample-15`で5姿勢の静止sampleを取って3軸のoffsetと感度をあてはめ、`tap-21`で叩く強さを段階づけて`tap_detected`を合図の時刻つきで数えた | 値の正なし（観測の記録。受け入れ条件の判定は書かない） |
| [EXP-044](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-044-製品buildfeatureなしdevelop-f3a3a97をesp32に書き込みdeskcatddevelop-c9c3d25につないで撫で長押し軽く触れるのstroke判定の回数とhead_touchedからhappyまで叩く回帰を観察した) | [#21](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/21)の実機の窓。製品build（develop `f3a3a97`）を書き込み、`deskcatd`につないで、撫で・長押し・軽く触れるの`stroke`判定の回数と、`head_touched`から`Happy`まで、叩く回帰を観察した | 値の正なし（観測の記録。受け入れ条件の判定は書かない） |
| [EXP-045](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-045-sg90の90度指令と105度指令で端子台に付けたシャントの両端電圧をarduinoで記録しac投入時と動作時の読みとreset回数を取った) | [#17](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/17)の実機の窓。シャントの足を端子台の穴へ直接入れ、戻りの経路からブレッドボードの接点を外した配線で、90度指令（Run 1）と105度指令（Run 2。取り直し）のAC投入時と動作時のA0（Arduino）の読みとreset回数を記録した | 値の正なし（観測の記録。受け入れ条件の判定は書かない） |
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
| [EXP-057](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-057-段0の3回目の窓704入りの校正buildでthreadphasestopの時刻の列を取り動作が約141-msと約101-msで止まった) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段0の3回目の窓。#704入りの校正buildで、threadとphaseとstopの時刻の列を取った。動作は約141 msと約101 msで止まった | 値の正なし（観測の記録。判定の語を書かない） |
| [EXP-058](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-058-段0の4回目の窓書き直さない校正buildで動作1回ごとのパルスの本数をarduinoで数え同じ回のlogと並べた) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段0の4回目の窓。書き直さない校正buildで、動作1回ごとのパルスの本数をArduinoで数え、同じ回のlogと並べた（4本・4本・2本） | 値の正なし（観測の記録。判定の語を書かない） |
| [EXP-059](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-059-段0の5回目の窓708入りの校正buildで出力を3-tickに1回へ間引いた動作のtickの間隔と出力したtickの時間を取りstopbusyratelimitedmax_commandsの後を観察した) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段0の5回目の窓。[#708](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/708)入りの校正buildで、tickの間隔（18.44〜21.55 ms）と出力したtickの時間（最大632 µs）を取り、STOP・Busy・RateLimited・max_commandsの後を観察した | 値の正なし（観測の記録。判定の語を書かない） |
| [EXP-060](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-060-段1の前の窓と段1task-wdt-の-panic-resetpsu-の負極と-esp32-の-gnd-の読みi_limの平坦部4-countを取り段1で-servo-へ指令を出し発熱の実測は行わなかった) | [#18](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/18)の段1の前の窓と段1。task WDT の panic reset、PSU の−と ESP32 の GND の読み、`I_lim`の平坦部を取り、段1で servo へ指令を出した。発熱の実測は行わなかった | 値の正なし（観測の記録。判定の語を書かない） |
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
| [EXP-072](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-072-514-の残りの測定リセット中の-gpio2gpio5-の電位と赤と白の-led-の電流抵抗の両端の電圧から) | [#514](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/514)。リセット中の GPIO2・GPIO5 の電位と、赤と白の LED の電流 | 値の正なし（観測の記録） |
| [EXP-073](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/720f4076df62763260bf48d6b9b5552f361210e3/docs/hardware/experiment-log.md#exp-073-903-作業リスト9製品-build-の窓の前にpi-との-gnd-の線信号線をつないでよい条件6を一部だけ確かめpi-とつないだ) | [#903](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/903) 作業リスト9。製品 build の窓の前に、Pi との GND の線（信号線をつないでよい条件6）を一部だけ確かめ、Pi とつないだ | [gpio-assignment.md](gpio-assignment.md)の`信号線をつないでよい条件` |

**大容量の生dataはこのrepositoryへ入れていない。**保存場所は
[#991 のコメント](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/991#issuecomment-7488061400)で追う
「実験ログと大容量計測データの正式な保存場所を最初の実験Issueで決める」が未確定であり、
**この文書の新設をもってその決定としてよいかは人間の確認を待つ。**
確定するまで、CSV等は`hardware/measurement/.gitignore`で追跡対象から外している。

---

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

## Revision履歴

[従来のRevision履歴](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/e7ee26ec0ad1ca3fdf9446bbc8cca98c6101bdfa/docs/hardware/experiment-log-history.md#revision履歴)を参照する。
今後は手動連番を追加せず、GitのcommitとIssue／PR・実験ログで版を識別する。
