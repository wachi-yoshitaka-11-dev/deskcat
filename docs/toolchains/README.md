# 開発Toolchain

このディレクトリは、開発端末の要件、採用した toolchain、検証の記録の正本である。

## 文書

| 文書 | 役割 |
|---|---|
| [検証済みコマンド](verified-commands.md) | build／lint／test／flash の実行コマンドと来歴の正本 |
| [Machine Profiles](machine-profiles.md) | 端末の役割と、役割ごとの最小要件 |
| [ESP32 Rust Toolchain](esp32-rust-toolchain.md) | ESP32 の target と構成の決定 |
| [Raspberry Pi Rust Toolchain](raspberry-pi-rust-toolchain.md) | Pi Zero W の target と build の方法の決定 |
| [Version Record Template](version-record-template.md) | 環境の記録の様式と判定語 |
| [Version Records](version-records/README.md) | 実際の端末で確かめた環境の記録 |

端末を用意する手順は [ESP32 開発端末セットアップ](../runbooks/esp32-development-machine-setup.md) と [Raspberry Pi 開発端末セットアップ](../runbooks/raspberry-pi-development-machine-setup.md) が持つ。

## 状態ラベル

| 状態 | 意味 |
|---|---|
| 調査済み | 公式資料または公式リポジトリで、存在と用途を確かめた |
| 採用候補 | DeskCat に合うと判断したが、対象の端末で確かめていない |
| build検証済み | 記録した1台で build だけが通った。実機の確認か別の端末での再現がまだ |
| 検証済み | 記録した端末と手順で、必要なコマンドが通った |
| 確定 | 検証の結果をレビューし、リポジトリの設定と lockfile に入れた |
| TBD | 公式の情報、実機の確認、または判断が要る |
