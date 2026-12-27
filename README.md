# DeskCat

DeskCat は、机上で静かに振る舞う猫型ペットロボットです。

[公開ドキュメント](https://wachi-yoshitaka-11-dev.github.io/deskcat/)は、repository内の正本からGitHub Pagesへ生成する。

## 初期MVP

- LCD にコード描画した猫の表情を表示する
- 頭を撫でると喜ぶ
- 軽く叩くと驚く
- 首を安全な範囲で動かす
- アイドル時に短い独り言を表示する
- Raspberry Pi と ESP32 が UART で状態と命令を交換する

カメラ、マイク、音声出力、画像アセット中心の表情、ネットワーク OTA は初期 MVP に含めません。

## アーキテクチャ

```mermaid
flowchart LR
    User[User] -->|Touch / tap / choices| ESP[ESP32]
    Sensors[Sensors] --> ESP
    ESP -->|JSON Lines over UART| Pi[Raspberry Pi Zero W]
    Pi -->|Expression / text / motion commands| ESP
    ESP --> LCD[LCD]
    ESP --> Servo[Servo]
```

| 層 | 責務 |
|---|---|
| ESP-WROOM-32D開発ボード（秋月電子 M-13628） | LCD、touch、加速度、環境sensor、サーボ、即時安全制御 |
| Raspberry Pi Zero W（V1.1） | 感情、行動、独り言、log、設定、API |
| Protocol | [ESP32–Pi protocol](docs/protocol/esp32-pi-protocol.md) |

## Repository構成

```text
.github/                   workflow、Issue／PR template、repository設定の記録
apps/deskcatd/             Raspberry Pi service
crates/                    firmwareとhostが共有するRust library
firmware/esp32/            独立したESP-IDF Rust workspace
deploy/                    Raspberry Pi deployment artifact
docs/governance/           安全方針、公開assetの登録、正本の一覧
docs/hardware/             ハードウェア情報の正式な定義元
docs/protocol/             wire protocolの正式な定義元
docs/runbooks/             再現可能な手順
docs/toolchains/           端末の役割と検証済みコマンド
hardware/                  version管理する回路図・CAD source
pages/                     GitHub Pages固有の入口、設定、404
scripts/                   再現可能な開発補助script
```

workspaceの判断は[#915](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/915)を参照する。

## 最初に読むもの

1. [AGENTS.md](AGENTS.md)を読む。
2. [Governance一覧](docs/governance/README.md)を読む。
3. [ハードウェアTBD一覧](docs/hardware/tbd-register.md)を確認する。未確定の物理情報はここが正本である。
4. bring-upの順序とゲートは[マイコン開発技術ガイド](docs/DeskCat_Microcontroller_Development_Guide.md)で読む。
5. [ESP32–Pi protocol draft](docs/protocol/esp32-pi-protocol.md)を読む。
6. 現在の端末の[開発profile](docs/toolchains/machine-profiles.md)を選ぶ。

確定した部品識別情報は[Hardware BOM](docs/hardware/hardware-bom.md)にある。**例の候補値をfirmwareへ転記しない。**

## Buildとtest

[ESP32セットアップrunbook](docs/runbooks/esp32-development-machine-setup.md)または[Raspberry Piセットアップrunbook](docs/runbooks/raspberry-pi-development-machine-setup.md)は、対応profileを割り当てた端末だけで使用し、[version記録template](docs/toolchains/README.md#version-record-template)で環境を記録する。

コマンドと来歴の正本は[検証済みコマンド](docs/toolchains/verified-commands.md)である。この README へ写さない。

## 参考資料と生成data

- 必要な事実は、出典と確認状態を付けてリポジトリ固有の文書へ転記する。
- 確認後に不要となったローカル参考資料は、ユーザーの指示または合意した手順に従って削除する。
- 画像、波形、計測 capture、生成物を永続化する場合は、Issue で出所、ライセンス、容量、保存場所を決める。
- 通常の Git review に適さない大きな versioned binary が必要になった場合だけ、Git LFS または外部 artifact storage を検討する。

## ハードウェア安全

配線や動作testの前に、必須の[ハードウェア安全方針](docs/governance/hardware-safety-policy.md)を読む。

## Contribution方法

[CONTRIBUTING.md](CONTRIBUTING.md)を参照する。security上機微な報告は[SECURITY.md](SECURITY.md)に従う。

## ライセンス

DeskCatは[MIT License](LICENSE)で提供する。
