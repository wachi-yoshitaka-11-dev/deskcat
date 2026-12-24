# `deskcatd`の`domain`

`apps/deskcatd`のmoduleである。

接触eventから表情と首の動きの意図を決め、時間でneutralへ戻す純粋なdomain logic（[#491](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/491)）。

`mod.rs`の「含まないもの」（serial、file、network、GPIO、GUI、時計など）へ依存しても、buildでは止まらない。**reviewで守る。**

遷移と範囲は`mod.rs`のmodule doc、値は`mind.rs`の`Timing::MVP`を正本とする。ここへ再掲しない。
