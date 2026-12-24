---
paths:
  - "firmware/esp32/**"
  - "crates/deskcat-core/**"
---

# ESP32 firmware を触るとき

- コマンドは[検証済みコマンド](../../docs/toolchains/verified-commands.md)、build できる端末は [Machine Profiles](../../docs/toolchains/machine-profiles.md) を開く。
- `firmware/esp32` は root workspace に入っていない。`crates/deskcat-core/` を変更したら、host だけでなく ESP32 build も回す。
- build が通ったことを、flash と実機の根拠にしない。
