# 開発Toolchain

このディレクトリは、開発端末の要件、採用した toolchain、検証の記録の正本である。

## 現在の状態

- 開発環境の標準OSは実機の Linux である。Windows は対象外（[#913](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/913)）。USB を使わない作業では Docker 上の Linux も使う。
- ESP32：今の製品 build の検査・build・書き込み・起動を、実機 Linux で確かめた（[ESP32 Rust Toolchain](esp32-rust-toolchain.md)）。
- Raspberry Pi：target `arm-unknown-linux-gnueabihf` と Pi 上の direct build に決めた。今の tree を Pi で build した記録は無い（[Raspberry Pi Rust Toolchain](raspberry-pi-rust-toolchain.md)）。
- 実行した記録が無い版を「検証済み」と扱わない。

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

調べた時点の最新版と、DeskCat が採る版は別である。最新版を自動では採らず、互換性と再現性を確かめる。

## 更新規則

- 端末へ道具を入れる前に、その端末が担う [Machine Profile](machine-profiles.md) を決める。
- 実行した端末では [Version Record Template](version-record-template.md) を埋める。
- ESP32 の application の `Cargo.lock` は追跡する。
- `IDF_PATH` などの環境変数が、選んだ SDK を上書きしていないかを記録する。
- toolchain の変更は1つの Issue にし、生成の設定、lockfile、build の結果を一緒にレビューする。
- 個人名、端末名、ユーザーディレクトリ、資格情報、シリアル番号を公開の文書へ書かない。

## 公式情報

- [The Rust on ESP Book](https://docs.espressif.com/projects/rust/book/)
- [esp-rs/esp-idf-template](https://github.com/esp-rs/esp-idf-template)
- [Rust platform support](https://doc.rust-lang.org/rustc/platform-support.html)
- [rustup](https://rustup.rs/)
- [Raspberry Pi documentation](https://www.raspberrypi.com/documentation/)
