# `deskcatd`の`domain`

`apps/deskcatd`のmoduleである（#903で`crates/deskcat-domain`から移した。Piだけが使うため）。

接触eventから表情と首の動きの意図を決め、時間でneutralへ戻す純粋なdomain logic（[#491](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/491)）。

serial、file、network、GPIO、GUIへ依存させない。時計も読まず、時刻は呼び出し側から受け取る。
**移す前は、crateの`[dependencies]`が空であることでbuildがこれを止めていた。同じcrateのmoduleになった今は、buildでは止まらない。reviewで守る。**

遷移と範囲は`mod.rs`のmodule doc、値は`mind.rs`の`Timing::MVP`を正本とする。ここへ再掲しない。

[#23](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/23)のローカル独り言候補と頻度制限は`local_speech.rs`に置く。頻度の運用値は`TBD`であり、呼び出し側が0でない最短間隔と単調時刻を渡す。`show_text`への変換と実LCDでの表示確認はこのmoduleの範囲外である。
