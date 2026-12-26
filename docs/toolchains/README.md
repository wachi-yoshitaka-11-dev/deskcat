# 開発Toolchain

このディレクトリは、開発端末の要件と検証の記録の正本である。採用した toolchain は、下の表のセットアップの runbook が持つ。

## 文書

| 文書 | 役割 |
|---|---|
| [検証済みコマンド](verified-commands.md) | build／lint／test／flash の実行コマンドと来歴の正本 |
| [Machine Profiles](machine-profiles.md) | 端末の役割と、役割ごとの最小要件 |
| [ESP32 開発端末セットアップ](../runbooks/esp32-development-machine-setup.md) | ESP32 の target と構成の決定 |
| [Raspberry Pi 開発端末セットアップ](../runbooks/raspberry-pi-development-machine-setup.md) | Pi Zero W の target と build の方法の決定 |

## Version Record

実際の開発端末で確かめた環境の記録である。対象の Issue のコメントに残し、[検証済みコマンド](verified-commands.md)の「検証」の行から指す。

- 1つの記録は、1台の端末と、その端末が担う profile に対応させる。ある端末の記録を、別の端末の根拠にしない。
- log はコメントの本文へ埋め込む。証拠の file を Markdown 以外の拡張子で `docs/` の下に置かない（Markdown だけが公開の対象である）。
- file だったときの記録の全文は、[2026-12-01 までの分](https://github.com/wachi-yoshitaka-11-dev/deskcat/tree/720f4076df62763260bf48d6b9b5552f361210e3/docs/toolchains/version-records)と、[2026-12-07 と 2026-12-15 の分](https://github.com/wachi-yoshitaka-11-dev/deskcat/tree/ee1a62ceabc0fd525f1a97927c0585f61f41714e/docs/toolchains/version-records)にある。

## Version Record Template

次の項目を書く。

- 端末：Record ID、Date、Machine profile、Operator role、Repository commit、Working tree clean（yes / no）、OS name / version、CPU architecture / userspace、Container / VM / native
- Rust：Rustup、Rust channel / compiler、Rust host / target、Cargo、rustfmt / Clippy、Linker
- ESP32 だけ：Physical board、Module marking、Board revision、espup version、cargo-generate version、ldproxy version、espflash version、ESP-IDF version、ESP-IDF source/commit、ESP-IDF tools location mode、`IDF_PATH present`（yes / no）、`IDF_TOOLS_PATH present`（yes / no）、Template repository、Template commit、sdkconfig/defaults identity、USB-UART identity
- Raspberry Pi だけ：Board model / revision、Kernel architecture、libc、Memory / storage before build
- 結果：Commands run、Expected result、Actual result、Build duration / peak memory / storage delta、Generated artifact identity、Log or evidence path、Known differences from documented profile、Conclusion、Next action

### 記録してはいけないもの

コメントは、出した時点で公開になる。投稿の前の検査（`scripts/check_publication.py`）が止めるのは一部だけなので、次のどれも無いことを、貼る前に目で確かめる。

- access token、password、秘密鍵
- Wi-Fi SSID と credential
- private repository URL に含まれる credential
- 個人名、端末名、ユーザー名
- IP address、MAC address、machine ID
- 個人の絶対 path（log の home directory の path は `<home>` などへ置き換える）
- USB serial number
- `.env` の内容

### 判定

結果は次の4つのどれかで結論づける。

- `Verified`: 記録した profile の必須 command が成功した
- `Partial`: 一部だけ成功し、未実行の項目がある
- `Failed`: 再現できる失敗の証拠がある
- `Incompatible`: support の条件または target が一致しない

未実行の項目が1つでも残るなら `Partial` にし、何が未達かを記録に書く。範囲は `Conclusion` へ書いてよいが、判定語は4つのどれかにする。
失敗を手での回避で通したときは、元の失敗と回避の両方を記録する。
