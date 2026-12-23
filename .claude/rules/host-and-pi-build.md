---
paths:
  - "crates/**"
  - "apps/**"
  - "simulator/**"
  - "Cargo.toml"
  - "Cargo.lock"
---

# host workspace と Raspberry Pi の build

- コマンドと、Raspberry Pi で確かめた範囲は[検証済みコマンド](../../docs/toolchains/verified-commands.md)を開く。
- host の clippy に `-D warnings` を付けない。水準は root `Cargo.toml` の `[workspace.lints]` が持つ。
- Raspberry Pi では `-p` で 1 crate ずつ絞る。Pi 上の build と実行は CI では担保されない。
