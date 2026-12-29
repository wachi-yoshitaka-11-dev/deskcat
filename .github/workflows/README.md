# Workflow

開発者が手元で実行する command の正本は[検証済みコマンド](../../docs/development/verified-commands.md)である。

## 現在のworkflow

**CI が何を実行するかの正本は、この directory の各 workflow の file である。**check の名前は job の `name` にある。
Raspberry Pi 上の build と実行、flash、実機の試験は CI では行わない。

## required にする check

どの check を `develop` と `main` で required にしているか、その理由は [Repository設定](../REPOSITORY_SETTINGS.md)が正本である。
required の job の `name` を変えるときは、branch protection も直す。
