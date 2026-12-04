//! linkの一生の1周ぶん（[`Daemon::step`]）。受信、再送、感情の時間進行、送信を順に行う。
//! **portを開くのは呼び出し側であり、linkの断は再接続せずに終了で扱う。**
//!
//! # 1 process = 1 `Session` + 1 `PeerSession`
//!
//! **`Session`と`PeerSession`を作り直さない。**`sid`は[process起動ごとに乱数から選ぶ](crate::sid)
//! ため、Pi側でsessionをやり直す必要が出たら、[`Step::Exit`]で終了し、supervisor（systemdの
//! `Restart=`）に新しい`sid`で起動し直してもらう（[#491の決定]、§10.1）。
//! これで、停止した後の再開、sessionが替わったときの状態の初期化、`id`の使い回し、
//! sessionをまたいで残った`set_expression`の追跡、という問題が起きない。
//! **作り直しの代わりに終了する**ので、状態は1つのsessionの分しか持たない。
//!
//! # linkの断は扱わない
//!
//! **serial linkの断（EOF、切断のI/O error、致命的なI/O error）は、すべてprocessの終了（75）で扱う。**
//! 再接続も、`port_reopen`の`hello`も持たない。supervisorが新しい`sid`でprocessを起動し直し、
//! §10.2の手順に入る（§3は「protocolはその再起動の自動化を禁じない」とする）。
//! §10.1は、serial linkが繋がり直しただけでESP32 processが再起動していない場合を、ESP32の再起動の
//! 手順に入れず、Piは現在のESP32 sessionとduplicate履歴を保持する、と定める。その理由は
//! 「link断を再起動と誤って扱うと、動作中のmotionを不要に停止し、retryを二重実行に変える。」である。
//! **この戒めの対象は、link断を「ESP32の再起動」と誤って扱うこと**であり、このprocessの設計は
//! link断をESP32の再起動とは扱わない（ESP32 sessionは、process終了とともにPiの側で捨てる。ESP32は
//! 再起動していないので、新しいPi processの`hello`の後に`boot`を再送する。§10.2手順5）。
//! **Pi自身のprocessの再起動**は、§10.2の手順（Piが再起動した場合）であり、§3は「protocolはその再起動の
//! 自動化を禁じない」とする。ただし**再起動のたびに、ESP32はPiの旧sessionをretiredにし、実行中の
//! relative motionを安全に停止する**（§10.2手順2〜3）。このprocessはmotionを送らないので失うものは
//! 表情の同期だけだが、linkが切れるたびにそうなる。この代償と引き換えに、再接続と`hello`と再開の
//! 待ちの状態が重なる組み合わせを持たない（2b-iの自己レビューで、この組み合わせから欠陥が続けて出た）。
//!
//! # 終了する場合（[`ExitReason`]）
//!
//! | 条件 | 終了コード | 根拠 |
//! |---|---|---|
//! | linkが切れた、または致命的なI/O errorで`Session`が停止した | 75 | 上の「linkの断は扱わない」 |
//! | 確立済みのESP32 sessionから、別の`sid`の`boot`で遷移した | 75 | §10.1。ESP32が再起動した |
//! | Piの`hello`が`stale_session`で拒否された | 75 | §3.1。`sid`の衝突。processの再起動で選び直す |
//! | `hello`の同じ`(sid, id)`の再送（`rate_limited`の拒否の後、またはACKが無いとき）の回数が、上限（[`HELLO_RETRY_LIMIT`]）を超えた | 75 | §5.1。有限のbudgetを使い切った。**ESP32が起動していないと、約2秒でここに至る**（下の「ESP32が応答しないとき」） |
//! | 再開の回数が上限（[`RESUME_LIMIT`]）を超えた | 75 | 下の「再開」 |
//! | `get_status`が無応答で取り下げられた連続の回数が上限（[`STATUS_RETRY_LIMIT`]）を超えた | 75 | 下の「応答が無いとき」 |
//! | `Session`が停止した（`id`空間の枯渇） | 75 | §3。新しいsessionが要る。再起動が復帰の経路である |
//! | Piの`hello`が上の以外の理由で拒否された、`get_status`が決まった拒否（下の表）を受けた、または`hello`をencodeできない | 1 | 設定か実装の誤り。決まった拒否は再送でも変わらない |
//!
//! **再起動の回数の上限はsupervisor（systemdの`StartLimitBurst`）が持つ。**このcrateは持たない。
//! 選び直しの回数の上限は`PROTO-TBD-011`が未確定である。unit（`deploy/systemd/deskcatd.service`）の
//! `StartLimitBurst`（暫定。根拠は無い）に達するかどうかは、起動の周期による。
//!
//! # 要求の結果と振る舞いの表
//!
//! Piが送る要求（`hello`（`startup`だけ）、`get_status`、`set_expression`）と、返りうる結果の
//! **全数**である。`port_reopen`・`resync`の`hello`は送らない。`ping`は表の外で、下の「`ping`」に書く。[`crate::disposition::disposition`]が
//! この表を関数にしたもので、`tests/disposition.rs`が`ErrorCode::ALL`の全codeを走査して表と一致することを、
//! `tests/daemon.rs`の`cell_*`が振る舞いを固定している（固定していない組み合わせは、`disposition`単体の
//! testだけが固定する）。**表を直すときは関数とtestを一緒に直す。**
//!
//! 「再要求」「再送」はcooldown（ACK timeoutと同じ長さ。**根拠は無い**。`PROTO-TBD-012`が未確定である）の後に行う。
//!
//! | 結果 | `hello` | `get_status` | `set_expression` |
//! |---|---|---|---|
//! | `ok` | 確立を確かめた。stateを取り直す（§10.1手順4、§10.2手順6） | `status`を待つ。**待ちにtimeoutを持たない**（§5.6）。`status`がまだ要るあいだ、ACK timeoutと同じ間隔で、新しい`id`の`get_status`を送る（§5.6が許す。上限は置かない） | 反映済みとする |
//! | `stale_session` | 終了75。`sid`の衝突（§3.1） | 再開（下記。§3.1、§10.2） | 再開。表情の内容は拒否されていない |
//! | `rate_limited` | cooldownの後、**同じ`(sid, id)`**で再送。[`HELLO_RETRY_LIMIT`]の後は終了75（§5.1の拒否code表） | cooldownの後、新しい`id`で再要求（上限は置かない） | cooldownの後、新しい`id`で再送（§9）。[`crate::expression_sync::TRANSIENT_RETRY_LIMIT`]の後は停止 |
//! | `busy` | 終了1（仕様が`hello`の再送を定めない） | cooldownの後、新しい`id`で再要求（上限は置かない。§7「待てば受け付けられる」） | cooldownの後、新しい`id`で再送（§7「待てば受け付けられる」）。`rate_limited`と同じ`TRANSIENT_RETRY_LIMIT`（3つのcodeで共有）の後は停止 |
//! | `duplicate_expired` | 終了1 | cooldownの後、新しい`id`で再要求（結果が不明なだけで、状態を読むだけのcommand。§5.6） | cooldownの後、新しい`id`で再送。結果が不明なだけで、idempotent（§9）。上と同じ上限の後は停止 |
//! | `invalid_payload` | 終了1（§5.1の拒否code表。終端で、同じ`sid`のままcommandを送らない）。再起動すれば新しい`sid`の`startup`になる（§3） | 終了1（決まった拒否。繰り返しても結果は変わらない） | 停止。内容の拒否 |
//! | `unsupported_version`、`unknown_type`、`invalid_envelope`、`out_of_range`、`line_too_long`、`hardware_unavailable` | 終了1（`unsupported_version`は§5.1が終端。他は再評価しても変わらない拒否） | 終了1（同上） | 停止。`hardware_unavailable`は待っても受け付けられない（§7）。`unknown_type`のACKは、現行のfirmwareからは返らない（`firmware/esp32/src/pi_link.rs`の`other`腕は`set_expression`に応答しない。処理を足すのは#21）。応答なしの行を参照 |
//! | `code`が無い拒否 | 終了1 | 終了1（仕様は`code`を必須とする。違反は安全側に倒す） | 停止（仕様は`code`を必須とする。違反は安全側に倒す） |
//! | 応答なし（ACK timeoutまでACKが無い） | **同じ`(sid, id)`**で再送。`rate_limited`と同じ予算（[`HELLO_RETRY_LIMIT`]）を使い切れば終了75（§5.1。ACKの喪失で`sid`を選び直さない） | 新しい`id`で再要求。連続が[`STATUS_RETRY_LIMIT`]を超えたら終了75 | 新しい`id`で送り直す。結果は不明だが、状態設定commandはidempotent（§9）。**連続が[`crate::expression_sync::SILENT_RETRY_LIMIT`]を超えたら、欲しい表情が変わるまで送らない**（終了しない。表情だけで、再起動しても直らない）。止めたときは`log::error!`と`set_expression_stopped_silent`で報告する（§9「診断を報告する」） |
//! | 相関できず落ちる（`UnapprovedHelloAck`。§6） | 拒否のcodeは**届かない**（下記）。ESP32が応答したので、結果は不明のまま`hello`を済んだものとして扱い、再送しない | 該当しない | 該当しない |
//!
//! `get_status`の再要求が新しい`id`なのは、状態を読むだけで二重実行の問題が無いため（§5.6）。
//! `set_expression`の再送が新しい`id`なのは、通常commandの`rate_limited`は最終的な拒否であり、改めて要求する
//! 場合は新しい`id`を使うため（§9）。`hello`の`rate_limited`の再送とACKが無いときの再送だけが、同じ`(sid, id)`を扱う。
//! `stale_session`の再開の`hello`は、新しい`id`である。
//!
//! # `ping`（生きている印。`PROTO-TBD-010`の案）
//!
//! ESP32は、現在のPi sessionのdecodeできたframeを受けるたびに通信の生存を記録する（Protocol §5.7）。Piは、
//! 最後にframeを書き出してから[`PING_INTERVAL_MS`]（1000 ms。EXP-066）が空いたら`ping`を1つ送る。**間隔が`None`なら送らない**
//! （testが差し替える場合）。`startup`の`hello`が済むまでは送らない。
//! 結果は[`crate::disposition::disposition`]の`Request::Ping`に従う。`ok`は何もせず、`stale_session`は再開、
//! 他の拒否と無応答（再送の予算は`deskcat-serial`が同じ`(sid, id)`で使う）は数えて次の間隔に任せる。
//! 終了はしない。`ping`の結果で、表情や`get_status`の流れは変わらない。
//!
//! # 再開（通常commandが`stale_session`で拒否された場合）
//!
//! §3.1は、`sid`の選び直しの規則について次のように定める。
//! 「この規則は`hello`／`boot`自身が拒否された場合にだけ適用する。通常commandが`stale_session`で
//! 拒否されたのは、そのsessionがまだ確立されていないという意味であり、衝突ではない。この場合は
//! 現在の`sid`のまま`hello`から再開する（§10.2）。」
//! **このときは終了しない。**同じ`sid`の`hello`を、**新しい`id`で**送り直す。
//!
//! **`reason`は`startup`である。`resync`と`port_reopen`は使えない。**
//! 通常commandが`stale_session`になるのは、`sid`がESP32にとって未知か`retired`なときである。
//! §5.1の整合規則は、`port_reopen`／`resync`なのに`sid`が現在のPi sessionと異なる
//! `hello`を`invalid_payload`で拒否し（§5.1は「`resync`はstateの再取得を要求するものであって、
//! sessionをresetしない」とも書く）、`firmware/esp32/src/protocol.rs`の`handle_hello`も、
//! 未知の`sid`は`startup`だけを遷移の候補にする。`resync`ではsessionを確立できない。
//! `startup`は、§5.1がPiのprocessを起動した直後に送るものとして定める`reason`である。
//! このprocessは実際に起動していて、`sid`もこのprocessのものであり、ESP32が一度も受けていない
//! だけなので、意味は事実と一致する。`sid`を選び直していないので、processが動き続けたまま
//! 新しい`sid`を名乗ることを禁じる§3.1にも当たらない。**§3.1の「`startup`で再開してよいのは、
//! processを再起動したとき、または運用者が明示的にsession resetを指示したときだけ」は、`reason`を`startup`へ
//! 切り替えて新しい`sid`を名乗る経路を塞ぐ文脈にある。この再開の`hello`は、起動時に選んだ`sid`のまま送る。
//! ただし、同じ`sid`の`startup`を新しい`id`でもう一度送る形は、仕様が例として挙げていない。通常commandの
//! `stale_session`に「現在の`sid`のまま`hello`から再開する」（§3.1、§10.2）と、未知の`sid`は`startup`だけが
//! 遷移の候補になる（§5.1、`firmware/esp32/src/protocol.rs`の`handle_hello`）ことの2つを、両方満たす形として採った解釈であり、仕様が明示的に許すと書いた形ではない。**
//!
//! **前の`hello`のACKが届かなかったとき**は、仕様どおり同じ`(sid, id)`で再送する
//! （§5.1が、処理済みの`startup`の`hello`を現在の`sid`で再送した場合は手順8で保持ACKを返すと定める。§12のfixture表「同一sessionでの`hello`再送」）。
//! 「**拒否ACKが抑制または喪失した場合**も、送信側は`sid`を選び直さない（§3.1）。現在の`sid`のまま同じ`(sid, id)`で
//! 有限のrecovery budget内で再送する。」に従い、ACK timeoutを待って再送し、`rate_limited`の再送と
//! 同じ予算（[`HELLO_RETRY_LIMIT`]。暫定値で、`PROTO-TBD-011`の確定値ではない）を使い切れば終了する。
//! **新しい`id`の`startup`は、ACKの喪失では送らない。**`hello`が既に処理済みで、ACKだけが失われていた場合に、
//! 「`startup`なのに`sid`が現在のPi sessionと同じ」（§5.1の整合規則）で`invalid_payload`になるためである。
//! `deskcat-serial`の`PeerSession::note_hello_sent`は`hello`を自動再送の対象にしないが、それは
//! `deskcat-serial`の側の取り決めであり、`deskcatd`が自分で`Session::resend`で同じ`(sid, id)`を再送することと
//! 矛盾しない。
//!
//! **`hello`は同時に1つだけである（不変条件）。**新しい`hello`を送ってよいかは`Daemon::hello_gate`だけが決め、
//! 起動時の`hello`も再開の`hello`も`queue_startup_hello`を通る。結果待ちの`hello`、または`rate_limited`の
//! 再送待ちの`hello`があるあいだ（結果が確定するか、再送の予算を使い切るまで）は、再開が要ると
//! 分かっても`resume_wanted`で見送る。その`hello`の結果が、`ok`なら見送りを解き（`status`を取り直す）、
//! `stale_session`なら終了し、再送の予算（`rate_limited`とACKの喪失で共有）を使い切れば終了する。
//! 新しい`id`の`startup`を出してよいのは、結果待ちの`hello`が無い状態で再開が要ったときだけである。
//! `tests/daemon.rs`の`invariant_*`が、再開の要求と`hello`の各結果（`ok`、`rate_limited`、`stale_session`、
//! 無応答）の交差を固定している。
//!
//! **起動直後の`hello`は、他のcommandより先に送る**（§5.1。「Piがprocessを起動した直後、およびserial portを開き直した
//! 直後に、他のcommandより先に一度送信する」。このdaemonは再接続しないので、後者は無い）。**§5.1が求めるのは
//! この2つの場合だけであり、再開の`hello`は先であることを保証しない**（同じ周に積まれた`get_status`などの
//! 再送が先に出ることがある。ESP32が余分に`stale_session`で拒否するだけで、`resume_wanted`が吸収する）。
//! `Pi`が起動する前に`ESP32`が出した`boot`がportに残っていても、
//! `step`は最初に`hello`を積み、その後で`boot`を処理する。`boot`へのACK（commandではない）と、確立に続く
//! `get_status`は`hello`の後に出る。`hello`のACKは`boot`の後に届くが、最初の確立では`PeerSession`が`hello`の
//! 待ちを残す（`deskcat-serial`の`pending_hello`のdoc）ので、相関する。
//! 先に`get_status`を送ると、ESP32が`stale_session`で拒否する往復が毎回起こる。
//! `hello`のACKが続けて届く間に再開を重ねると、ESP32が既に現在のPi sessionとした`sid`への`startup`になり、
//! §5.1の整合規則（`startup`なのに`sid`が現在のPi sessionと同じ）で`invalid_payload`になる。
//!
//! **再開に期限は持たない。**再開の`hello`のACKまでは、同じ`(sid, id)`の再送と[`HELLO_RETRY_LIMIT`]で既に有限である。
//! `ok`のACKの後の`status`の待ちは、§5.6の「Piは、応答の`status`を待つtimeoutを持たない」がそのまま当たる区間
//! であり、ここに例外のtimeoutを持ち込まない。`status`の行だけが失われ続けた場合は、通常の`status`の再要求
//! （下の「応答が無いとき」）が続く。外から見えるようにするのは、`DaemonCounters::status_reasked`と`log`である。
//! 起動からの期限（[`crate::watchdog::StartupWatchdog`]）は、sessionの確立と`hello`の結果がそろった時点で解除されるため、この待ち（確立の後）には当たらない。
//! **再開の回数には上限を置く**（[`RESUME_LIMIT`]）。**暫定値であり、根拠は無い**。
//! `PROTO-TBD-011`（「`stale_session`を契機とする選び直し回数の上限」「同一identityの最大retry回数」）の
//! 確定値ではなく、その2つとは別の数である。回数を数える単位は「`status`を受けるまでの連続した再開」である。
//!
//! # 起動直後の`hello`の拒否は届かない
//!
//! Piの起動直後は、ESP32の`sid`が未承認である。`hello`へのACKは、`ok`でも拒否でも
//! `deskcat-serial`が`UnapprovedHelloAck`として受理しない（§6）ので、**拒否のcode（`stale_session`の
//! 衝突を含む）はこのcrateに届かない。**ESP32が`boot`を再送すれば確立する（§10.2手順5）が、
//! `hello`が拒否されていて`boot`も再送されなければ、確立しないまま動き続ける。この経路は
//! 起動からの期限（[`crate::watchdog::StartupWatchdog`]）で受け持つ。確立と`hello`の結果がそろわないまま期限を
//! 過ぎると、終了75にする（[`crate::runner::RunEnd::StartupDeadline`]）。期限の値は引数で与え、**根拠は無い**（`ESP32`の起動時間は未測定）。
//!
//! # ESP32が応答しないとき（起動の順は保証されない）
//!
//! **`ESP32`と`Pi`の起動の順は保証されない。**`ESP32`が未起動、起動中、未接続のあいだは、`hello`にACKが無い。
//! `hello`を同じ`(sid, id)`で[`HELLO_RETRY_LIMIT`]回再送し、さらにACK timeoutを待っても無ければ、終了する（75）。
//! **この待ちの長さは、`HELLO_RETRY_LIMIT`とACK timeoutの積（暫定値の組で、約2秒）であり、根拠は無い。**
//! その後はsupervisor（systemdの`Restart=`）が新しい`sid`で起動し直すが、再起動の回数が`StartLimitBurst`に
//! 達すると、ESP32が後から起動しても復帰しない。unit（`deploy/systemd/deskcatd.service`）の再起動の間隔と上限、
//! および起動を待つ間隔は、unitが受け持つ。**起動の期限（引数）は、この待ちを延ばさない。**期限が約2秒より長ければ、`hello`に応答が無い場合は
//! 上の約2秒で終わり、期限が効くのは、`hello`に応答があり（`UnapprovedHelloAck`を含む）、`boot`が来ない場合である。
//! 期限が約2秒より短ければ、`hello`に応答が無い場合も、期限が先に終わらせる。
//! 起動の期限の値は、`deploy/systemd/deskcatd.service`の1か所に置く（このcrateとbinaryは、その値を持たない）。
//!
//! # 応答が無いとき
//!
//! `get_status`が`stale_session`でも`ok`でもなく、ACK timeoutと再送の予算を使い切って取り下げられた
//! 場合は、`hello`を送り直さない（再開の根拠は`stale_session`であり、無応答ではない。ESP32が既に
//! `hello`を処理していれば`invalid_payload`になる）。`get_status`を新しい`id`で送り直し、
//! 連続した回数が[`STATUS_RETRY_LIMIT`]を超えたら終了する。**この値は暫定であり、根拠は無い。**
//!
//! `ok`のACKの後に`status`が届かない場合は、**待ちにtimeoutを持たない**（§5.6の「Piは、応答の`status`を
//! 待つtimeoutを持たない。待ちは、次に届いた`status`か、ESP32 sessionの遷移で解ける」に従う）。§5.6が
//! 許すのは、応答の`status`を得られないまま実stateが要るときに、新しい`id`で`get_status`を送ることである。
//! このprocessは、欲しい表情と表示を比べる必要が残っているあいだ（`status`を受けるまで）、ACK timeoutと
//! 同じ間隔（根拠は無い）で、新しい`id`の`get_status`を送る。**失敗として数えず、終了もしない。**
//!
//! # 認証の境界
//!
//! **`serial link`に送り手の認証は無い。**`UART`は配線で結んだ1対1の物理linkであり、
//! protocolも認証を持たない。`sid`の一致は**sessionの新しさ**であって、認可ではない。
//! このprocessがeventから起こすのは表情の変更と、サーボを動かす`play_motion`である。**サーボを動かす
//! 経路は繋いだが、[`crate::motion::MOTION_CONFIG`]が`None`の間は送らない**（`PROTO-TBD-008`が未確定である。
//! `Some`にする前に満たす条件は[`crate::motion`]の「値を入れる前に」にある）。繰り返し届くeventは、
//! [`deskcat_domain::Mind`]の同種eventの抑制と、`set_expression`を同時に1件しか応答待ちにしない
//! こと（[`crate::expression_sync`]）の2段で抑える。**eventには`(sid, id)`のduplicate判定を
//! 適用しない**（`deskcat-serial`の`PeerSession::accept_event`が、eventの再送とduplicateの扱いを
//! §9で未確定としている）。
//! **eventに特権的な動作（サーボ、電源、設定の変更）を繋ぐ前に（サーボは、送り始める前。
//! `MOTION_CONFIG`を`Some`にする前）、送り手の認証の境界と、
//! 繰り返し届くeventの扱いを決めること。**サーボは[`crate::motion`]の「値を入れる前に」が
//! この条件を持つ。
//!
//! [#491の決定]: https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/491#issuecomment-5965360345

use deskcat_core::protocol::{
    AckStatus, ErrorCode, Frame, Hello, HelloReason, Message, Outcome, SetExpression, ShowText,
};
use deskcat_domain::Output as CompanionOutput;
use deskcat_domain::{
    Ambient, Companion, ContactEvent, Expression, Face, LocalMinutes, Millis, Mind, MotionIntent,
    NeckRequest, Reaction,
};
use deskcat_serial::{
    BootOutcome, ConnectionState, CorrelatedAck, OutstandingKind, PeerCounters, PeerRejection,
    PeerSession, Pump, Received, RetryOutcome, SendError, Session, SessionCounters, StopReason,
    Transport, handle_frame, retry_due_requests,
};
use std::num::NonZeroU64;

use crate::disposition::{Answer, Disposition, Request, disposition};
use crate::expression_sync::{ExpressionSync, SILENT_RETRY_LIMIT, from_status_name, to_wire};
use crate::motion::{MOTION_CONFIG, MotionConfig, play_motion};

/// 通常commandが`stale_session`で拒否されてから再開してよい回数。**暫定値。**
///
/// 根拠は無い。`PROTO-TBD-011`が未確定であり、同じ規則の別の数でもない（module docの「再開」）。
/// 「有限である」という性質だけを満たす。確定したら値だけを置き換える。
pub const RESUME_LIMIT: u32 = 3;

/// `get_status`が無応答で取り下げられてから、送り直してよい連続の回数。**暫定値。**
///
/// 根拠は無い。「有限である」という性質だけを満たす。`PROTO-TBD-011`の数ではない。
pub const STATUS_RETRY_LIMIT: u32 = 3;

/// `hello`が`rate_limited`で拒否されてから、同じ`(sid, id)`で再送してよい回数。**暫定値。**
///
/// §5.1は有限のbudgetを求め、値を`PROTO-TBD-012`に委ねる。根拠は無い。
pub const HELLO_RETRY_LIMIT: u32 = 3;

/// `ping`（§5.7）を送る間隔（ms）。**`None`の間は`ping`を送らない。**
///
/// 1000 msは、EXP-066で到着の間隔を測った条件（Piが1000 msごとに送る）と同じ値である。別の間隔の分布は測っていない。
/// ESP32の`loss timeout`（7000 ms、`HW-TBD-017`）より十分短い（`PROTO-TBD-010`）。値はこの1か所だけが持つ。
/// 最後に送ったframe（`ping`に限らない）からこの間隔が空いたら、`ping`を1つ送る。
pub const PING_INTERVAL_MS: Option<NonZeroU64> = NonZeroU64::new(1_000);

/// 終了コード: sessionをやり直すための再起動を求める（`EX_TEMPFAIL`）。
pub const EXIT_SESSION_REDO: u8 = 75;

/// 終了コード: 再起動で直るとは限らない失敗。
pub const EXIT_FATAL: u8 = 1;

/// 終了する理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExitReason {
    /// linkが切れた（EOF、切断のI/O error）。再接続しない。
    LinkLost,
    /// `get_status`が、決まった拒否（`stale_session`と一時的な拒否以外）を受けた。
    GetStatusRejected(Option<ErrorCode>),
    /// 確立済みのESP32 sessionから、別の`sid`の`boot`で遷移した（§10.1）。
    EspRebooted,
    /// Piの`hello`が`stale_session`で拒否された。`sid`の衝突（§3.1）。
    HelloCollided,
    /// 再開の回数が[`RESUME_LIMIT`]を超えた。
    ResumeExhausted,
    /// `hello`の再送（`rate_limited`の拒否、またはACKの喪失）の回数が[`HELLO_RETRY_LIMIT`]を超えた。
    HelloRetryExhausted,
    /// `get_status`が無応答で取り下げられた連続の回数が[`STATUS_RETRY_LIMIT`]を超えた。
    StatusUnanswered,
    /// `hello`が`stale_session`以外の理由で拒否された。
    HelloRejected(Option<ErrorCode>),
    /// `hello`をmessageにできなかった。
    HelloUnsendable,
    /// `Session`が停止した（致命的なI/O error、`id`空間の枯渇）。
    SessionStopped(StopReason),
}

impl ExitReason {
    /// 終了コード。75はsessionをやり直すための再起動、1はそれ以外。
    #[must_use]
    pub const fn exit_code(self) -> u8 {
        match self {
            Self::LinkLost
            | Self::EspRebooted
            | Self::HelloCollided
            | Self::ResumeExhausted
            | Self::StatusUnanswered
            | Self::HelloRetryExhausted
            | Self::SessionStopped(_) => EXIT_SESSION_REDO,
            Self::HelloRejected(_) | Self::GetStatusRejected(_) | Self::HelloUnsendable => {
                EXIT_FATAL
            }
        }
    }
}

/// [`Daemon::step`]の結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use = "Exitを捨てると、終了すべきprocessが動き続ける"]
#[non_exhaustive]
pub enum Step {
    /// 続ける。
    Continue,
    /// processを終了する。
    Exit(ExitReason),
}

/// 観測用のcounter。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct DaemonCounters {
    /// 現在のESP32 sessionから受理した`tapped` event。Mindで抑えたeventも含む。
    pub tapped_received: u64,
    /// 現在のESP32 sessionから受理した`shaken` event。`Companion`を使わないときも数える。
    pub shaken_received: u64,
    /// 送信queueへ入れた`show_text`（再送を除く）。
    pub show_text_sent: u64,
    /// `show_text`の受理ACK。
    pub show_text_accepted: u64,
    /// 一時的な拒否（`busy`、`rate_limited`、`duplicate_expired`）。
    pub show_text_transient_rejections: u64,
    /// `stale_session`で拒否された`show_text`。
    pub show_text_stale_sessions: u64,
    /// `hardware_unavailable`などの固定的な拒否。
    pub show_text_fixed_rejections: u64,
    /// `show_text`に応答が無く、再送予算を使い切った回数。
    pub show_text_no_response: u64,
    /// 送信前検査またはencodeに失敗した回数。
    pub show_text_input_faults: u64,
    /// 送った`set_expression`（再送を除く）。
    pub set_expression_sent: u64,
    /// 拒否された`set_expression`。
    pub set_expression_rejected: u64,
    /// 一時的な拒否（`busy`、`rate_limited`、`duplicate_expired`）を受けた`set_expression`。
    pub set_expression_retried_later: u64,
    /// ACK待ちを取り下げた`set_expression`。
    pub set_expression_gave_up: u64,
    /// ACKが無いまま[`SILENT_RETRY_LIMIT`]を超えて、送るのを止めた回数。欲しい表情が変わるまで送らない。
    pub set_expression_stopped_silent: u64,
    /// messageにできなかった`set_expression`。
    pub input_faults: u64,
    /// 反応が首の動きを求めたが、送らなかった回数（`PROTO-TBD-008`。値が未決の間は常にここへ数える）。
    pub motions_not_sent: u64,
    /// 送信queueへ入れた`play_motion`。
    pub motions_sent: u64,
    /// 送信queueへ入れた`ping`（再送を除く）。間隔が`None`の間は0のまま。
    pub ping_sent: u64,
    /// 拒否された`ping`。再送も終了もせず、次の間隔の`ping`に任せる。
    pub ping_rejected: u64,
    /// ACK timeoutと再送の予算を使い切っても、ACKが無かった`ping`。
    pub ping_no_response: u64,
    /// 送る前の検査（[`crate::motion::play_motion`]、`check_bounds`）またはencodeに失敗し、送らなかった回数。
    pub motion_input_faults: u64,
    /// 受け取った`environment`。
    pub environment_events: u64,
    /// 3つの量がそろわず、`Companion`へ渡さなかった`environment`。
    pub environment_incomplete: u64,
    /// `Companion`が吹き出しを決めたが、表示時間の設定が無く送らなかった回数。
    pub companion_bubbles_unsent: u64,
    /// 送る前に、次の`Companion`の吹き出しで置き換えられた吹き出しの数。
    pub speech_replaced: u64,
    /// `stale_session`の後に始めた再開。
    pub resumes: u64,
    /// `status`が届かない（または`get_status`が拒否された）ために、新しい`id`で送り直した回数。
    /// 失敗としては数えず、終了もしない（§5.6）。
    pub status_reasked: u64,
}

/// `hello`が名乗るprocessの識別。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    /// Host process identity。
    pub host: String,
    /// Host version／build identity。
    pub version: String,
}

/// 新しい`hello`を送ってよいか（[`Daemon::hello_gate`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HelloGate {
    /// 送る予定の`hello`がある。
    Queued,
    /// 結果待ちの`hello`、または`rate_limited`の再送待ちの`hello`がある。
    Busy,
    /// 送ってよい。
    Free,
}

/// `Companion`とdaemonの境目の状態。
#[derive(Debug)]
struct CompanionLink {
    companion: Companion,
    /// 吹き出しの`duration_ms`。無ければ吹き出しを送らない。
    bubble_duration_ms: Option<u32>,
    /// Piの時計の分。時計が有効でないあいだは`None`で、`tick`しない。
    local: Option<LocalMinutes>,
}

/// 実機確認用の表情の送信（Issue #514。`--probe-expression`／`--probe-interval-ms`）。
///
/// `set_expression`だけを送る。**`play_motion`は送らない。**欲しい表情を`expression`と`Neutral`で交互に
/// 切り替える（同じ表情は`ExpressionSync`が送り直さないため、`Neutral`を挟まないと2回目が出ない）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExpressionProbe {
    /// 送る表情。`Neutral`は交互の相手と同じで意味が無いので、CLIが拒否する。
    pub expression: Expression,
    /// 切り替えの間隔（ms）。値の根拠は無い。実機確認の観察のための値である。
    pub interval_ms: NonZeroU64,
}

#[derive(Debug)]
struct ProbeState {
    config: ExpressionProbe,
    /// 次に切り替える時刻。`status`が届いて送れる状態になるまでは`None`（時計を始めない）。
    next_ms: Option<u64>,
    /// 今の欲しい表情が`config.expression`か。
    showing: bool,
}

/// 最後にframeを書き出した周（`ping`の間隔の起点）。
#[derive(Debug, Clone, Copy)]
struct LastTx {
    /// その周の時刻。
    at: Millis,
    /// その周の後の`SessionCounters::bytes_out`。増えたら書き出しがあった。
    bytes_out: u64,
}

/// linkの一生。
#[derive(Debug)]
pub struct Daemon {
    session: Session,
    peer: PeerSession,
    mind: Mind,
    /// 無ければ`Companion`を使わない（`with_companion`）。
    companion: Option<CompanionLink>,
    sync: ExpressionSync,
    /// 無ければ表情の試験送信をしない（`with_expression_probe`）。
    probe: Option<ProbeState>,
    identity: Identity,
    counters: DaemonCounters,
    speech_pending: Option<(String, u32, NonZeroU64)>,
    speech_in_flight: Option<u32>,
    last_speech_sent_at: Option<u64>,
    speech_disabled: bool,
    /// 首の動きの値。`None`の間は`play_motion`を送らない（`PROTO-TBD-008`）。
    motion_config: Option<MotionConfig>,
    /// まだ送っていない首の動きの意図。新しい意図が来たら置き換える。
    motion_pending: Option<MotionIntent>,
    /// `ping`を送る間隔。`None`なら送らない（[`PING_INTERVAL_MS`]）。
    ping_interval_ms: Option<NonZeroU64>,
    /// 最後にframeを書き出した周の時刻と、その時の`bytes_out`。`ping`の間隔の起点（再送とACKも含む）。
    last_tx: Option<LastTx>,
    /// まだ送れていない`hello`の`reason`（`startup`だけ）。
    hello_to_send: Option<HelloReason>,
    /// 送ったがまだACKを受けていない`hello`の、送信時刻。
    hello_sent: Option<u64>,
    /// 最後に送った`hello`の`id`とmessage。結果が決まるまで持ち、同じ`(sid, id)`の再送に使う。
    hello_msg: Option<(u32, Message)>,
    /// `rate_limited`で拒否された`hello`を、この時刻に再送する。
    hello_retry_due: Option<u64>,
    hello_retries: u32,
    /// ACK timeout（ms）。送ってあるのにACKを受けていない`hello`を待つ長さ。
    ack_timeout_ms: u64,
    /// `stale_session`を受けたが、先に送った`hello`のACKを待っているため再開を見送った。
    resume_wanted: bool,
    /// 確立したESP32 sessionの数。2回目で終了する。
    esp_sessions_established: u32,
    resume_attempts: u32,
    status_unanswered: u32,
    /// `get_status`の結果を待つ期限。`status`が届かない、または拒否された場合に、送り直す。
    status_watch_until: Option<u64>,
    exit: Option<ExitReason>,
}

impl Daemon {
    /// processの起動ごとに1つ作る。`session`の`sid`は[`crate::sid`]で選んだ値である。
    #[must_use]
    pub fn new(session: Session, peer: PeerSession, mind: Mind, identity: Identity) -> Self {
        let ack_timeout_ms =
            u64::try_from(session.config().retry().ack_timeout().as_millis()).unwrap_or(u64::MAX);
        Self {
            session,
            peer,
            mind,
            companion: None,
            sync: ExpressionSync::new(),
            probe: None,
            identity,
            counters: DaemonCounters::default(),
            speech_pending: None,
            speech_in_flight: None,
            last_speech_sent_at: None,
            speech_disabled: false,
            motion_config: MOTION_CONFIG,
            motion_pending: None,
            ping_interval_ms: PING_INTERVAL_MS,
            last_tx: None,
            hello_to_send: None,
            hello_sent: None,
            hello_msg: None,
            hello_retry_due: None,
            hello_retries: 0,
            ack_timeout_ms,
            resume_wanted: false,
            esp_sessions_established: 0,
            resume_attempts: 0,
            status_unanswered: 0,
            status_watch_until: None,
            exit: None,
        }
    }

    /// 首の動きの値を差し替える。**testのためである。**製品は[`MOTION_CONFIG`]だけを使う。
    #[must_use]
    pub fn with_motion_config(mut self, config: Option<MotionConfig>) -> Self {
        self.motion_config = config;
        self
    }

    /// `ping`の間隔を差し替える。**testのためである。**製品は[`PING_INTERVAL_MS`]だけを使う。
    #[must_use]
    pub fn with_ping_interval(mut self, interval_ms: Option<NonZeroU64>) -> Self {
        self.ping_interval_ms = interval_ms;
        self
    }

    /// 実機確認のため、`set_expression`を一定の間隔で送る（[`ExpressionProbe`]）。
    ///
    /// **`Companion`と併用しない**（`Companion`も欲しい表情を書き換える。CLIが`--no-companion`を要求する）。
    #[must_use]
    pub fn with_expression_probe(mut self, probe: ExpressionProbe) -> Self {
        self.probe = Some(ProbeState {
            config: probe,
            next_ms: None,
            showing: false,
        });
        self
    }

    /// `Companion`を使う。吹き出しは`bubble_duration_ms`で送り、`None`なら送らずに数える。
    ///
    /// 首振り（揺れと休憩のお知らせ）は`Mind`の首の意図と同じ経路で扱う。値が`None`の間（`PROTO-TBD-008`）は
    /// 送らず数える。寝ている間は出さない。`shaken`（Protocol §4.3a）を受けたら`Companion::on_shake`へ渡す。
    #[must_use]
    pub fn with_companion(mut self, companion: Companion, bubble_duration_ms: Option<u32>) -> Self {
        self.companion = Some(CompanionLink {
            companion,
            bubble_duration_ms,
            local: None,
        });
        self
    }

    /// Piの時計の分を渡す。時計が有効でなければ`None`で、`Companion`は寝起きと休憩を進めない（一時の表情の期限は進める）。
    pub fn set_local_minutes(&mut self, local: Option<LocalMinutes>) {
        if let Some(link) = &mut self.companion {
            link.local = local;
        }
    }

    /// `Companion`が寝ているか。寝ている間は、`Mind`の表情と独り言を出さない。
    #[must_use]
    pub fn companion_asleep(&self) -> bool {
        self.companion
            .as_ref()
            .is_some_and(|link| link.companion.is_asleep())
    }

    /// 今出したい表情が、`Companion`の`Neutral`以外の顔か。`Mind`が後から上書きした後は`false`。
    fn companion_holds_face(&self) -> bool {
        self.companion.as_ref().is_some_and(|link| {
            let face = link.companion.face();
            face != Face::Neutral && self.sync.desired() == face.expression()
        })
    }

    /// portを開けた。`startup`の`hello`を予約する（§5.1。Piのprocessを起動した直後に送る）。
    ///
    /// **1回だけ呼ぶ。**linkが切れたら再接続せずに終了する（module docの「linkの断は扱わない」）。
    pub fn on_connected(&mut self) {
        self.session.note_connected();
        let queued = self.queue_startup_hello();
        debug_assert!(queued, "起動直後は、結果待ちの`hello`は無い");
    }

    /// `Session`の状態。
    #[must_use]
    pub const fn connection_state(&self) -> ConnectionState {
        self.session.state()
    }

    /// `Session`のcounter。
    #[must_use]
    pub const fn session_counters(&self) -> SessionCounters {
        self.session.counters()
    }

    /// `PeerSession`のcounter。
    #[must_use]
    pub const fn peer_counters(&self) -> PeerCounters {
        self.peer.counters()
    }

    /// 起動が済んだか。ESP32のsessionを1つ以上確立し、`hello`の結果（ACK、または相関できないACKの扱い）が出ている。
    ///
    /// 起動からの期限（watchdog）が使う。**時計は持たない**（期限の判断は呼び出し側のものである）。
    #[must_use]
    pub const fn startup_complete(&self) -> bool {
        self.esp_sessions_established >= 1
            && self.hello_msg.is_none()
            && self.hello_to_send.is_none()
    }

    /// このdaemonのcounter。
    #[must_use]
    pub const fn counters(&self) -> DaemonCounters {
        self.counters
    }

    /// 起動と表示同期が済み、前の独り言の結果待ちが無いときだけ候補を求める。
    #[must_use]
    pub fn speech_ready(&self) -> bool {
        self.startup_complete()
            && self.sync.is_ready()
            && self.speech_pending.is_none()
            && self.speech_in_flight.is_none()
            && !self.speech_disabled
            && !self.companion_asleep()
    }

    /// クラウドへ渡せる感情enumだけを返す。入力eventや識別子は渡さない。
    #[must_use]
    pub const fn speech_expression(&self) -> Expression {
        self.mind.expression()
    }

    /// runnerが選んだ候補を次の`step`へ渡す。
    pub fn queue_speech(
        &mut self,
        text: impl Into<String>,
        duration_ms: u32,
        min_interval_ms: NonZeroU64,
    ) {
        if self.speech_ready() {
            self.speech_pending = Some((text.into(), duration_ms, min_interval_ms));
        }
    }

    /// 1周進める。`now_ms`はprocess起動からの経過時間（単調。wall-clock timeではない）。
    pub fn step<T: Transport>(&mut self, transport: &mut T, now_ms: u64) -> Step {
        // **`hello`を、他のcommandより先に送る**（§5.1。「Piがprocessを起動した直後、およびserial portを
        // 開き直した直後に、他のcommandより先に一度送信する」）。`boot`が先に届いていても、`boot`への
        // ACK（commandではない）と、`boot`の確立に続く`get_status`は、この後に積まれる。
        self.send_hello(now_ms);
        let mut frames: Vec<Frame> = Vec::new();
        let read = self.session.pump_read(transport, |outcome| {
            // 拒否した行は`Session`が数えている。
            if let Outcome::Frame(frame) = outcome {
                frames.push(frame);
            }
        });
        for frame in frames {
            let received = handle_frame(&mut self.session, &mut self.peer, frame, now_ms);
            self.on_received(received, now_ms);
            if let Some(reason) = self.exit {
                return Step::Exit(reason);
            }
        }
        if let ConnectionState::Stopped(reason) = self.session.state() {
            return Step::Exit(ExitReason::SessionStopped(reason));
        }
        if matches!(read, Pump::Disconnected) {
            log::error!("linkが切れた。再接続せずに再起動を求める");
            return Step::Exit(ExitReason::LinkLost);
        }

        let outcomes = retry_due_requests(&mut self.session, &mut self.peer, now_ms);
        self.on_retry_outcomes(&outcomes);
        if self.resume_wanted {
            self.request_resume();
        }
        self.retry_hello(now_ms);
        if self.status_watch_until.is_some_and(|until| now_ms >= until) {
            // `status`を待つのにtimeoutは持たない（§5.6）。欲しい表情と比べる`status`がまだ要るので、
            // 新しい`id`で`get_status`を送る。失敗としては数えない。
            self.status_watch_until = None;
            if !self.sync.is_ready() {
                self.counters.status_reasked += 1;
                log::warn!(
                    "statusが届かない。新しいidでget_statusを送り直す（{}回目。失敗としては数えない）",
                    self.counters.status_reasked
                );
                self.peer.mark_status_sync_pending();
            }
        }
        let mut reaction = self.mind.tick(Millis(now_ms));
        // 時間切れの`Neutral`は、`Companion`が顔を持つ間は出さない。`Companion`の顔が終わるときに、
        // `Companion`が`Neutral`を求める。
        if self.companion_holds_face() && reaction.expression == Some(Expression::Neutral) {
            reaction.expression = None;
        }
        self.apply_reaction(reaction);
        self.tick_companion(now_ms);
        self.tick_probe(now_ms);
        self.send_hello(now_ms);
        self.send_expression(now_ms);
        self.send_speech(now_ms);
        self.send_motion(now_ms);
        self.send_ping(now_ms);
        if let Some(reason) = self.exit {
            return Step::Exit(reason);
        }

        let write = self.session.pump_write(transport);
        self.note_tx(now_ms);
        if let ConnectionState::Stopped(reason) = self.session.state() {
            return Step::Exit(ExitReason::SessionStopped(reason));
        }
        if matches!(write, Pump::Disconnected) {
            log::error!("linkが切れた。再接続せずに再起動を求める");
            return Step::Exit(ExitReason::LinkLost);
        }
        Step::Continue
    }

    fn on_received(&mut self, received: Received, now_ms: u64) {
        match received {
            Received::Boot(handled) => {
                if matches!(handled.outcome, BootOutcome::Established { .. }) {
                    self.esp_sessions_established += 1;
                    if self.esp_sessions_established > 1 {
                        log::warn!(
                            "確立済みのESP32 sessionから別のsidへ遷移した。再起動を求める（§10.1）"
                        );
                        self.exit = Some(ExitReason::EspRebooted);
                    }
                }
            }
            Received::Ack(correlated) => self.on_ack(&correlated, now_ms),
            Received::Status(accepted) => {
                let reported = from_status_name(&accepted.status.display.expression);
                if accepted.solicited {
                    self.resume_attempts = 0;
                    self.status_unanswered = 0;
                    self.status_watch_until = None;
                }
                self.sync.status_reported(reported, accepted.solicited);
            }
            Received::Event(frame) => {
                if matches!(frame.message, Message::Tapped) {
                    self.counters.tapped_received = self.counters.tapped_received.saturating_add(1);
                    log::info!(
                        "tapped_received sid={} id={} esp_ts_ms={} pi_uptime_ms={} total={}",
                        frame.envelope.sid,
                        frame.envelope.id,
                        frame.envelope.ts_ms,
                        now_ms,
                        self.counters.tapped_received
                    );
                }
                self.on_event(&frame.message, now_ms);
            }
            // ESP32のsidが未承認のため`hello`の結果としては受理されなかったが、ESP32は
            // 応答した。ACKを待つ理由は無い（起動直後の通常の順序である）。
            Received::Rejected {
                rejection: PeerRejection::UnapprovedHelloAck,
                ..
            } => {
                self.hello_sent = None;
                self.hello_msg = None;
                self.hello_retry_due = None;
            }
            // 拒否と未定義のtypeは、`deskcat-serial`がlogとcounterへ残している。
            _ => {}
        }
    }

    /// 要求への結果を、[`disposition`]（module docの表）に従って処理する。
    fn on_ack(&mut self, correlated: &CorrelatedAck, now_ms: u64) {
        let ack = &correlated.ack;
        let answer = if ack.status == AckStatus::Ok {
            Answer::Ok
        } else {
            Answer::Rejected(ack.code)
        };
        match correlated.request {
            OutstandingKind::Hello => self.on_hello_answer(answer, ack.code, now_ms),
            OutstandingKind::GetStatus => {
                // 応答があった（無応答の連続ではない）。
                self.status_unanswered = 0;
                let cooldown_ends = now_ms.saturating_add(self.ack_timeout_ms);
                match disposition(Request::GetStatus, answer) {
                    // ACKの直後に`status`が届く（§5.6）。届かなければ送り直す。
                    Disposition::Proceed => self.status_watch_until = Some(cooldown_ends),
                    Disposition::Resume => self.request_resume(),
                    // 待てば受け付けられる拒否。理由が解ける時間を待ってから、新しい`id`で送り直す。
                    Disposition::AskAgain => {
                        log::warn!("get_statusが拒否された。送り直す: code={:?}", ack.code);
                        self.status_watch_until = Some(cooldown_ends);
                    }
                    // 決まった拒否。繰り返さずに終了する。
                    _ => {
                        log::error!("get_statusが決まった拒否を受けた: code={:?}", ack.code);
                        self.exit = Some(ExitReason::GetStatusRejected(ack.code));
                    }
                }
            }
            OutstandingKind::SetExpression => {
                match disposition(Request::SetExpression, answer) {
                    Disposition::Proceed => self.sync.acked_ok(ack.reply_to),
                    // sessionが未確立なだけで、表情の内容は拒否されていない。再開の後に送り直す。
                    Disposition::Resume => {
                        self.sync.acked_stale(ack.reply_to);
                        self.request_resume();
                    }
                    Disposition::RetryLater => {
                        self.counters.set_expression_retried_later += 1;
                        let retry_at = now_ms.saturating_add(self.ack_timeout_ms);
                        self.sync.acked_retry_later(ack.reply_to, retry_at);
                    }
                    _ => {
                        self.counters.set_expression_rejected += 1;
                        self.sync.acked_rejected(ack.reply_to);
                    }
                }
            }
            OutstandingKind::ShowText => {
                self.speech_in_flight = None;
                match answer {
                    Answer::Ok => {
                        self.counters.show_text_accepted += 1;
                        log::debug!("show_textが受理された: id={}", ack.reply_to);
                    }
                    Answer::Rejected(Some(ErrorCode::StaleSession)) => {
                        self.counters.show_text_stale_sessions += 1;
                        log::warn!("show_textがstale_sessionで拒否された。sessionを再開する");
                        self.request_resume();
                    }
                    Answer::Rejected(Some(
                        code @ (ErrorCode::Busy
                        | ErrorCode::RateLimited
                        | ErrorCode::DuplicateExpired),
                    )) => {
                        self.counters.show_text_transient_rejections += 1;
                        log::warn!("show_textが一時的に拒否された: code={code:?}");
                    }
                    Answer::Rejected(code) => {
                        self.counters.show_text_fixed_rejections += 1;
                        self.speech_disabled = true;
                        log::error!("show_textが固定的に拒否された。独り言を止める: code={code:?}");
                    }
                    Answer::NoResponse => unreachable!("ACKから無応答は作らない"),
                }
            }
            OutstandingKind::Ping => match disposition(Request::Ping, answer) {
                Disposition::Resume => self.request_resume(),
                Disposition::NextInterval => {
                    self.counters.ping_rejected += 1;
                    log::warn!("pingが拒否された。次の間隔で送る: code={:?}", ack.code);
                }
                // 受理された。印はESP32が受け取った時点で成立している。
                _ => {}
            },
            // `OutstandingKind`は拡張されうるため、未知の種別も何もしない。
            _ => {}
        }
    }

    fn on_hello_answer(&mut self, answer: Answer, code: Option<ErrorCode>, now_ms: u64) {
        self.hello_sent = None;
        match disposition(Request::Hello, answer) {
            Disposition::Proceed => {
                // 確立（または維持）を確かめた。現在の表示を取り直す（§10.1手順4、§10.2手順6）。
                self.resume_wanted = false;
                self.hello_msg = None;
                self.hello_retries = 0;
                self.hello_retry_due = None;
                self.sync.not_ready();
                self.peer.mark_status_sync_pending();
            }
            Disposition::RestartCollision => {
                log::error!(
                    "helloがstale_sessionで拒否された。sidの衝突として再起動を求める（§3.1）"
                );
                self.exit = Some(ExitReason::HelloCollided);
            }
            Disposition::RetryHelloSameId => {
                if self.hello_retries >= HELLO_RETRY_LIMIT {
                    log::error!(
                        "helloのrate_limitedによる再送が上限（{HELLO_RETRY_LIMIT}）に達した。再起動を求める"
                    );
                    self.exit = Some(ExitReason::HelloRetryExhausted);
                } else {
                    self.hello_retries += 1;
                    self.hello_retry_due = Some(now_ms.saturating_add(self.ack_timeout_ms));
                }
            }
            // `hello`について、表の他の振る舞いは返らない（testが固定している）。
            _ => {
                log::error!("helloが拒否された: code={code:?}");
                self.exit = Some(ExitReason::HelloRejected(code));
            }
        }
    }

    /// `rate_limited`で拒否された`hello`を、cooldownの後に同じ`(sid, id)`で再送する（§5.1）。
    fn retry_hello(&mut self, now_ms: u64) {
        let Some((id, message)) = self.hello_msg.clone() else {
            return;
        };
        // `rate_limited`の拒否の後はcooldown、ACKが無い場合はACK timeoutを待つ。
        let after_rejection = self.hello_retry_due.is_some_and(|due| now_ms >= due);
        let after_silence = self.hello_retry_due.is_none()
            && self.hello_sent.is_some_and(|sent_at| {
                now_ms.saturating_sub(sent_at) >= self.ack_timeout_ms
                    && disposition(Request::Hello, Answer::NoResponse)
                        == Disposition::RetryHelloSameId
            });
        if !(after_rejection || after_silence) {
            return;
        }
        if after_silence && self.hello_retries >= HELLO_RETRY_LIMIT {
            log::error!(
                "helloのACKが無いまま、再送が上限（{HELLO_RETRY_LIMIT}）に達した。再起動を求める"
            );
            self.exit = Some(ExitReason::HelloRetryExhausted);
            return;
        }
        match self.session.resend(id, message, now_ms) {
            Ok(()) => {
                if after_silence {
                    self.hello_retries += 1;
                }
                self.peer.note_hello_sent(id);
                self.hello_sent = Some(now_ms);
                self.hello_retry_due = None;
                log::info!("helloを同じ(sid, id)で再送した: id={id}");
            }
            Err(SendError::Dropped) => log::debug!("helloを再送できなかった。次の周で再試行する"),
            Err(err) if err.is_input_fault() => {
                log::error!("helloをmessageにできない: {err}");
                self.exit = Some(ExitReason::HelloUnsendable);
            }
            // 停止は`step`が`Session`の状態から見る。
            Err(SendError::Stopped(_) | SendError::IdSpaceExhausted) => {}
            // 分類していない失敗は、毎周再試行せず、致命として扱う（`SendError`は拡張されうる）。
            Err(err) => {
                log::error!("helloを送れない（未分類の失敗）: {err}");
                self.exit = Some(ExitReason::HelloUnsendable);
            }
        }
    }

    fn on_event(&mut self, message: &Message, now_ms: u64) {
        let event = match message {
            Message::HeadTouched(_) => Some(ContactEvent::HeadTouched),
            Message::Tapped => Some(ContactEvent::Tapped),
            Message::Lifted(_) => Some(ContactEvent::Lifted),
            Message::Shaken => {
                self.counters.shaken_received = self.counters.shaken_received.saturating_add(1);
                self.on_shake(now_ms);
                None
            }
            Message::Environment(environment) => {
                self.counters.environment_events += 1;
                self.on_environment(environment, now_ms);
                None
            }
            _ => None,
        };
        if let Some(event) = event {
            let reaction = self.mind.on_event(event, Millis(now_ms));
            self.apply_reaction(reaction);
        }
    }

    fn on_shake(&mut self, now_ms: u64) {
        let held = self.companion_holds_face();
        let Some(link) = &mut self.companion else {
            return;
        };
        let output = link.companion.on_shake(Millis(now_ms));
        self.apply_companion(output, held);
    }

    fn on_environment(&mut self, environment: &deskcat_core::protocol::Environment, now_ms: u64) {
        let (Some(temperature), Some(humidity), Some(pressure)) = (
            environment.temperature_c,
            environment.humidity_pct,
            environment.pressure_hpa,
        ) else {
            self.counters.environment_incomplete += 1;
            return;
        };
        let sample = Ambient {
            temperature_c: temperature.get(),
            humidity_pct: humidity.get(),
            pressure_hpa: pressure.get(),
        };
        let held = self.companion_holds_face();
        let Some(link) = &mut self.companion else {
            return;
        };
        let output = link.companion.on_ambient(sample, Millis(now_ms));
        self.apply_companion(output, held);
    }

    fn tick_companion(&mut self, now_ms: u64) {
        let held = self.companion_holds_face();
        let Some(link) = &mut self.companion else {
            return;
        };
        let output = match link.local {
            Some(local) => link.companion.tick(Millis(now_ms), local),
            // 時計が有効でない間は、寝起きと休憩を進めない。一時の表情の期限は経過時間だけで決まるので終わらせる。
            None => CompanionOutput {
                face: link.companion.expire(Millis(now_ms)),
                ..CompanionOutput::NONE
            },
        };
        self.apply_companion(output, held);
    }

    /// `Companion`の出力を、表情の希望と吹き出しの予約にする。首振りは`Mind`の首の意図と同じ経路（`queue_motion`）へ渡す。
    ///
    /// `held`は、この出力を求める前に`Companion`が`Neutral`以外の顔を持ち、それが今の希望だったか。
    /// 持っていなかった（後から`Mind`が上書きした）なら、`Companion`の`Neutral`はその顔を消さない。
    fn apply_companion(&mut self, output: CompanionOutput, held: bool) {
        let Some(link) = &mut self.companion else {
            return;
        };
        if let Some(face) = output.face
            && (held || face != Face::Neutral)
        {
            self.sync.set_desired(face.expression());
        }
        if let Some(bubble) = output.bubble {
            match link.bubble_duration_ms {
                Some(duration_ms) => {
                    if self.speech_pending.is_some() {
                        self.counters.speech_replaced += 1;
                    }
                    // 間隔は`Companion`が持つ。ここでは送信の間隔を足さない。
                    self.speech_pending =
                        Some((bubble.text().to_owned(), duration_ms, NonZeroU64::MIN));
                }
                None => self.counters.companion_bubbles_unsent += 1,
            }
        }
        if let Some(NeckRequest::Sway) = output.neck {
            self.queue_motion(MotionIntent::Sway);
        }
    }

    fn tick_probe(&mut self, now_ms: u64) {
        let ready = self.sync.is_ready();
        let Some(probe) = &mut self.probe else {
            return;
        };
        if !ready || probe.next_ms.is_some_and(|at| now_ms < at) {
            return;
        }
        probe.showing = !probe.showing;
        probe.next_ms = Some(now_ms.saturating_add(probe.config.interval_ms.get()));
        let expression = if probe.showing {
            probe.config.expression
        } else {
            Expression::Neutral
        };
        self.sync.set_desired(expression);
    }

    fn apply_reaction(&mut self, reaction: Reaction) {
        // 寝ている間は`Companion`が表情を専有する。
        if let Some(expression) = reaction.expression
            && !self.companion_asleep()
        {
            self.sync.set_desired(expression);
        }
        if let Some(intent) = reaction.motion {
            self.queue_motion(intent);
        }
    }

    /// 首の動きの意図を、送る予約にする。`Mind`と`Companion`の両方がここを通る。
    ///
    /// 値は`PROTO-TBD-008`で未確定の間`None`であり、その間は送らず数える。
    /// 寝ている間（夜の時間帯）と、probe中も送らず数える。サーボの安全制限はESP32が強制する。
    fn queue_motion(&mut self, intent: MotionIntent) {
        if self.motion_config.is_some() && self.probe.is_none() && !self.companion_asleep() {
            // 送る前に次の意図が来たら、前の意図は捨てる。送らなかったものとして数える。
            if self.motion_pending.replace(intent).is_some() {
                self.counters.motions_not_sent += 1;
            }
        } else {
            self.counters.motions_not_sent += 1;
            log::debug!("首の動きの意図は送らない（値が未確定、寝ている間、またはprobe中）");
        }
    }

    fn on_retry_outcomes(&mut self, outcomes: &[RetryOutcome]) {
        for outcome in outcomes {
            // 再送と再送の失敗は、`deskcat-serial`がlogへ残している。
            if let RetryOutcome::GaveUp(id, kind) = outcome {
                match kind {
                    // 結果は不明だが、状態設定commandはidempotentである（§9）。新しい`id`で送り直す。
                    OutstandingKind::SetExpression
                        if disposition(Request::SetExpression, Answer::NoResponse)
                            == Disposition::RetryLater =>
                    {
                        self.counters.set_expression_gave_up += 1;
                        if self.sync.gave_up(*id) {
                            // §9: ACKが無ければ結果は不明として扱い、診断を報告する。
                            self.counters.set_expression_stopped_silent += 1;
                            log::error!(
                                "set_expressionにACKが無いまま、上限（{SILENT_RETRY_LIMIT}）を超えた。欲しい表情が変わるまで送らない"
                            );
                        }
                    }
                    // 応答が無いまま取り下げた。**helloは送り直さない**（module docの「応答が無いとき」）。
                    OutstandingKind::GetStatus
                        if disposition(Request::GetStatus, Answer::NoResponse)
                            == Disposition::AskAgain =>
                    {
                        self.status_not_delivered();
                    }
                    // 再送は同じ`(sid, id)`で`deskcat-serial`が済ませた。送り直さず、次の間隔の`ping`に任せる。
                    OutstandingKind::Ping => {
                        debug_assert_eq!(
                            disposition(Request::Ping, Answer::NoResponse),
                            Disposition::NextInterval
                        );
                        self.counters.ping_no_response += 1;
                        log::warn!("pingに応答が無い。次の間隔で送る: id={id}");
                    }
                    OutstandingKind::ShowText if self.speech_in_flight == Some(*id) => {
                        self.speech_in_flight = None;
                        self.speech_disabled = true;
                        self.counters.show_text_no_response += 1;
                        log::error!(
                            "show_textに応答が無い。再送予算を使い切ったため独り言を止める: id={id}"
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    /// `status`を得られなかった。`get_status`を新しい`id`で送り直す。連続が上限を超えたら終了する。
    fn status_not_delivered(&mut self) {
        self.status_unanswered += 1;
        if self.status_unanswered > STATUS_RETRY_LIMIT {
            log::error!(
                "statusを得られない回数が上限（{STATUS_RETRY_LIMIT}）を超えた。再起動を求める"
            );
            self.exit = Some(ExitReason::StatusUnanswered);
        } else {
            self.peer.mark_status_sync_pending();
        }
    }

    /// **`hello`は同時に1つだけである**（不変条件）。新しい`hello`を送ってよいかを、ここだけで決める。
    ///
    /// 起動時の`hello`も再開の`hello`も、[`Self::queue_startup_hello`]を通る。`rate_limited`の
    /// 再送（[`Self::retry_hello`]）は、結果待ちの同じ`hello`の再送であり、新しい`hello`ではない。
    fn hello_gate(&self) -> HelloGate {
        if self.hello_to_send.is_some() {
            HelloGate::Queued
        } else if self.hello_msg.is_some() {
            // 結果が確定していない（ACKを待っている、または再送を待っている）。
            HelloGate::Busy
        } else {
            HelloGate::Free
        }
    }

    /// `startup`の`hello`を予約する。結果待ちの`hello`があれば予約せず、`false`を返す。
    fn queue_startup_hello(&mut self) -> bool {
        if self.hello_gate() != HelloGate::Free {
            return false;
        }
        self.hello_to_send = Some(HelloReason::Startup);
        true
    }

    /// 同じ`sid`の`startup`の`hello`を、新しい`id`で送り直す（module docの「再開」）。
    ///
    /// `hello`が1つ残っているあいだは、`resume_wanted`で見送る。その`hello`の結果が、見送りを解く
    /// （`ok`）か、終了させる（`stale_session`、`rate_limited`の再送を使い切った場合）。
    /// ACKが届かない場合は、`retry_hello`が同じ`(sid, id)`で再送し、予算を使い切れば終了する。
    /// 新しい`id`の`startup`は、結果待ちの`hello`が無い状態になってから出す。
    fn request_resume(&mut self) {
        match self.hello_gate() {
            // 送る予定の`startup`の`hello`が、再開を兼ねる。
            HelloGate::Queued => return,
            HelloGate::Busy => {
                self.resume_wanted = true;
                return;
            }
            HelloGate::Free => {}
        }
        if self.resume_attempts >= RESUME_LIMIT {
            log::error!("再開の回数が上限（{RESUME_LIMIT}）に達した。再起動を求める");
            self.exit = Some(ExitReason::ResumeExhausted);
            return;
        }
        self.resume_attempts += 1;
        self.counters.resumes += 1;
        self.resume_wanted = false;
        self.sync.not_ready();
        let queued = self.queue_startup_hello();
        debug_assert!(queued, "`hello_gate`はFreeである");
        log::warn!(
            "stale_sessionのため、同じsidのhello(startup)を新しいidで送り直す（{}/{RESUME_LIMIT}）",
            self.resume_attempts
        );
    }

    fn send_hello(&mut self, now_ms: u64) {
        let Some(reason) = self.hello_to_send else {
            return;
        };
        let hello = Message::Hello(Hello {
            host: self.identity.host.clone(),
            version: self.identity.version.clone(),
            reason,
        });
        match self.session.send(hello.clone(), now_ms) {
            Ok(id) => {
                self.peer.note_hello_sent(id);
                self.hello_sent = Some(now_ms);
                self.hello_msg = Some((id, hello));
                self.hello_retries = 0;
                self.hello_retry_due = None;
                self.hello_to_send = None;
                log::info!("hello({reason:?})を送った: id={id}");
            }
            Err(SendError::Dropped) => log::debug!("helloを送れなかった。次の周で再試行する"),
            Err(err) if err.is_input_fault() => {
                log::error!("helloをmessageにできない: {err}");
                self.exit = Some(ExitReason::HelloUnsendable);
            }
            // 停止は`step`が`Session`の状態から見る。
            Err(SendError::Stopped(_) | SendError::IdSpaceExhausted) => {}
            // 分類していない失敗は、毎周再試行せず、致命として扱う（`SendError`は拡張されうる）。
            Err(err) => {
                log::error!("helloを送れない（未分類の失敗）: {err}");
                self.exit = Some(ExitReason::HelloUnsendable);
            }
        }
    }

    fn send_expression(&mut self, now_ms: u64) {
        let Some(expression) = self.sync.next_to_send(now_ms) else {
            return;
        };
        let message = Message::SetExpression(SetExpression {
            name: to_wire(expression),
            transition_ms: 0,
        });
        match self.session.send(message.clone(), now_ms) {
            Ok(id) => {
                // `set_expression`は必ず追跡対象に分類される。
                let _ = self.peer.note_sent(id, message, now_ms);
                self.sync.sent(id, expression);
                self.counters.set_expression_sent += 1;
                log::info!(
                    "set_expression_queued id={id} name={expression:?} pi_uptime_ms={now_ms}"
                );
            }
            Err(SendError::Dropped) => {
                log::debug!("set_expressionを送れなかった。次の周で再試行する");
            }
            Err(err) if err.is_input_fault() => {
                log::error!("set_expressionをmessageにできない。送り直さない: {err}");
                self.counters.input_faults += 1;
                self.sync.input_fault();
            }
            // 停止は`step`が`Session`の状態から見る。
            Err(SendError::Stopped(_) | SendError::IdSpaceExhausted) => {}
            // 分類していない失敗は、毎周再試行せず、この表情を送り直さない（`SendError`は拡張されうる）。
            Err(err) => {
                log::error!("set_expressionを送れない（未分類の失敗）。送り直さない: {err}");
                self.counters.input_faults += 1;
                self.sync.input_fault();
            }
        }
    }

    /// 値が決まっているときだけ、意図を`play_motion`にして1回送る。**追跡も再送もしない**（module `motion`の範囲）。
    fn send_motion(&mut self, now_ms: u64) {
        // 積んだ後に寝入った（同じ周の`tick_companion`、または送信queueが満杯で持ち越した間）なら送らない。
        if self.motion_pending.is_some() && self.companion_asleep() {
            self.motion_pending = None;
            self.counters.motions_not_sent += 1;
            return;
        }
        let (Some(intent), Some(config)) = (self.motion_pending, self.motion_config) else {
            return;
        };
        if !self.startup_complete() {
            return;
        }
        let message = match play_motion(intent, &config) {
            Ok(payload) => Message::PlayMotion(payload),
            Err(err) => {
                self.motion_pending = None;
                self.counters.motion_input_faults += 1;
                log::error!("play_motionにできない。送らない: {err}");
                return;
            }
        };
        if let Err(err) = message.check_bounds() {
            self.motion_pending = None;
            self.counters.motion_input_faults += 1;
            log::error!("play_motionの送信前検査に失敗した。送らない: {err}");
            return;
        }
        match self.session.send(message, now_ms) {
            Ok(id) => {
                self.motion_pending = None;
                self.counters.motions_sent += 1;
                log::info!("play_motion_queued id={id} intent={intent:?} pi_uptime_ms={now_ms}");
            }
            Err(SendError::Dropped) => {
                log::debug!("play_motionの送信queueが満杯。次の周で再試行する");
            }
            Err(SendError::Stopped(_) | SendError::IdSpaceExhausted) => {}
            Err(err) => {
                self.motion_pending = None;
                self.counters.motion_input_faults += 1;
                log::error!("play_motionを送れない。送り直さない: {err}");
            }
        }
    }

    /// 書き出しがあった周を、`ping`の間隔の起点として覚える。
    fn note_tx(&mut self, now_ms: u64) {
        let out = self.session.counters().bytes_out;
        if self.last_tx.is_none_or(|last| out != last.bytes_out) {
            self.last_tx = Some(LastTx {
                at: Millis(now_ms),
                bytes_out: out,
            });
        }
    }

    /// 間隔が決まっているときだけ、最後に書き出してから間隔が空いたら`ping`を1つ送る（Protocol §5.7）。
    ///
    /// `startup`の`hello`が済むまでは送らない（`stale_session`で拒否される）。値が`None`の間は何もしない。
    /// 送信queueが満杯なら、次の周で再試行する。ACKは追跡し、結果に依らず再送も終了もしない（[`Disposition::NextInterval`]）。
    fn send_ping(&mut self, now_ms: u64) {
        let Some(interval) = self.ping_interval_ms else {
            return;
        };
        if !self.startup_complete() {
            return;
        }
        // 送信queueに積んだframeがあれば、それが書き出されるまで待つ（書き出しが印になる）。
        if self.session.pending_out() > 0 {
            return;
        }
        if let Some(last) = self.last_tx
            && now_ms.saturating_sub(last.at.0) < interval.get()
        {
            return;
        }
        match self.session.send(Message::Ping, now_ms) {
            Ok(id) => {
                // `ping`は必ず追跡対象に分類される。
                let tracked = self.peer.note_sent(id, Message::Ping, now_ms);
                debug_assert_eq!(tracked, Some(OutstandingKind::Ping));
                self.counters.ping_sent += 1;
                log::debug!("ping_queued id={id} pi_uptime_ms={now_ms}");
            }
            Err(SendError::Dropped) => log::debug!("pingの送信queueが満杯。次の周で再試行する"),
            // 停止は`step`が`Session`の状態から見る。
            Err(SendError::Stopped(_) | SendError::IdSpaceExhausted) => {}
            Err(err) => log::error!("pingを送れない: {err}"),
        }
    }

    fn send_speech(&mut self, now_ms: u64) {
        let Some((ref text, duration_ms, min_interval_ms)) = self.speech_pending else {
            return;
        };
        if !self.startup_complete()
            || !self.sync.is_ready()
            || self.speech_disabled
            || self.speech_in_flight.is_some()
        {
            return;
        }
        // `LocalSpeech`は候補を選んだ時刻を制限する。queue満杯などで送信が
        // 後ろへずれたときは、実際に送信queueへ入れた時刻からも間隔を保つ。
        if self
            .last_speech_sent_at
            .is_some_and(|sent_at| now_ms.saturating_sub(sent_at) < min_interval_ms.get())
        {
            return;
        }
        let message = Message::ShowText(ShowText {
            text: text.to_owned(),
            duration_ms,
        });
        // `deskcat_core::protocol`が§5.4のbyte長と§7の制御文字を一箇所で検査する。
        if let Err(err) = message.check_bounds() {
            self.speech_pending = None;
            self.speech_disabled = true;
            self.counters.show_text_input_faults += 1;
            log::error!("show_textの送信前検査に失敗した。独り言を止める: {err}");
            return;
        }
        match self.session.send(message.clone(), now_ms) {
            Ok(id) => {
                self.speech_pending = None;
                self.speech_in_flight = Some(id);
                self.last_speech_sent_at = Some(now_ms);
                let tracked = self.peer.note_sent(id, message, now_ms);
                debug_assert_eq!(tracked, Some(OutstandingKind::ShowText));
                self.counters.show_text_sent += 1;
            }
            Err(SendError::Dropped) => {
                log::debug!("show_textの送信queueが満杯。次の周で再試行する");
            }
            Err(SendError::Stopped(_) | SendError::IdSpaceExhausted) => {}
            Err(err) => {
                self.speech_pending = None;
                self.speech_disabled = true;
                self.counters.show_text_input_faults += 1;
                log::error!("show_textを送れない。独り言を止める: {err}");
            }
        }
    }
}
