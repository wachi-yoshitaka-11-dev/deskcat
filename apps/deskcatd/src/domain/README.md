# `deskcatd`の`domain`

`mod.rs`の「含まないもの」（serial、file、network、GPIO、GUI、時計など）へ依存しても、buildでは止まらない。**reviewで守る。**

遷移と範囲は`mod.rs`のmodule doc、値は`mind.rs`の`Timing::MVP`を正本とする。ここへ再掲しない。
