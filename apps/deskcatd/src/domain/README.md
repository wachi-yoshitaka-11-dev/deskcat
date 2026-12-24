# `deskcatd`の`domain`

`apps/deskcatd`のmoduleである。

接触eventから表情と首の動きの意図を決め、時間でneutralへ戻す純粋なdomain logic（[#491](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/491)）。

serial、file、network、GPIO、GUIへ依存させない。時計も読まず、時刻は呼び出し側から受け取る。
`crate::serial`などへの依存も、`std`経由のfile・network・時計も、buildでは止まらない。**reviewで守る。**

遷移と範囲は`mod.rs`のmodule doc、値は`mind.rs`の`Timing::MVP`を正本とする。ここへ再掲しない。

[#23](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/23)のローカル独り言候補と頻度制限は`local_speech.rs`に置く。
