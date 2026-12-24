# 共通Rust crate

このディレクトリには、firmwareとhostが共有するlibraryを置く。

- [`deskcat-core`](deskcat-core/src/lib.rs)：含むmoduleと範囲は`lib.rs`の冒頭が持つ。wire protocolのmoduleは[protocol/README.md](deskcat-core/src/protocol/README.md)。

各Cargo packageは、最初の着手可能なIssueを実装するときに作成する。作成したcrateはroot `Cargo.toml`の`members`へ追加する。ただし、Piだけが使うcodeはcrateにせず、[`apps/deskcatd`](../apps/deskcatd/README.md)のmoduleとして置く（#903）。
