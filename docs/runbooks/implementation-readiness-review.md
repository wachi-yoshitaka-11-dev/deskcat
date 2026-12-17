# Implementation Readiness Review

> Review日: 2026-07-27
> 最終更新: 2026-08-20（[#6](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/6)のflashと起動記録、chip識別の達成を反映）
> 結果: Hardware driver実装のgateは未通過

## 結論

Repository基盤は、管理された開発作業を開始できる状態にある。正確なmodule、GPIO割り当て、電源設計、サーボ制限が不明なため、ハードウェア固有firmwareはまだ着手できない。

公式資料に基づくtoolchain調査は完了している。ESP32 Build profile端末でのRust／ESP-IDF生成と
clean buildも#5（PR #40）で完了し、#86でCIから再現した。**このstreamは終了した。**

本節が挙げた作業streamのうち、いまも独立に開始できるのは、人間が主導するハードウェア現物
inventory（#1）である。最初のperipheral driverまたは統合通電までは、これを独立して進められる。

**`HW-TBD-001`（公式pin表と現物pin表記の照合）は2026-08-13に照合が完了し、2026-08-15にcloseした。**
flashの前提条件のうちこの1件は解消した。**#6の可否はflash側の残条件で別途判断する。**

## Repository gate

| 確認項目 | 結果 | 根拠 |
|---|---|---|
| Commit範囲を分類済み | Pass | `repository-safety-baseline.md` |
| `.env`がignore対象で履歴に存在しない | Pass | `repository-safety-baseline.md` |
| 一時参考fileを削除済み | Pass | Repository検証 |
| Governanceが有効 | Pass | `AGENTS.md`、`docs/governance/` |
| Repository境界を決定済み | Pass | [当時のmonorepo構成の決定の文書](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/44ec171c36b1175e6308465663268004876c1fe8/docs/decisions/0001-monorepo-layout.md) |
| READMEから必要な正本へlink済み | Pass | Root `README.md` |

## Hardware gate

| 確認項目 | 結果 | 次に必要な根拠 |
|---|---|---|
| 正確なESP32 board revision | Fail／TBD | Board現物確認 |
| 正確なLCDとtouch | Fail／TBD | 現物表示と公式文書 |
| 正確なaccelerometerとenvironment sensor | Fail／TBD | 現物表示と公式文書 |
| 正確なservoと電流 | Fail／TBD | 現物表示、データシート、測定 |
| GPIO割り当て | Fail／TBD | 部品inventoryの完成と回路図review |
| 電源予算 | Fail／TBD | 正確な負荷、電源、配線、測定 |
| サーボ安全制限 | Fail／TBD | 電気的・機械的calibration |

Peripheral driverまたはservo出力は、いずれもこのgateを通過していない。

## Software gate

| 確認項目 | 結果 | 次に必要な作業 |
|---|---|---|
| Rustを主要言語とする | Pass | 既存project decision |
| ESP32 workspaceを分離する | ArchitectureとしてPass | [当時のmonorepo構成の決定の文書](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/44ec171c36b1175e6308465663268004876c1fe8/docs/decisions/0001-monorepo-layout.md) |
| 公式情報による互換性調査 | Pass | `docs/toolchains/esp32-rust-toolchain.md` |
| 互換性のあるRust／ESP-IDF version | build検証済み | 追加作業なし。#5（PR #40）で確定し、#86でCIの`ubuntu-24.04`から再現した。証拠は[開発端末の記録](../toolchains/version-records/2026-08-06-esp32-build-linux.md)と[CIの記録](../toolchains/version-records/2026-08-10-esp32-build-ci.md)の2件 |
| 再現可能なbuild／flash／monitor command | Partial | **buildは検証済み。**確定commandは[検証済みコマンド](../toolchains/verified-commands.md)にある（[当時の指示fileの構成の決定の文書](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/44ec171c36b1175e6308465663268004876c1fe8/docs/decisions/0018-instruction-file-structure.md)で`AGENTS.md`とroot READMEから移した）。**flashとserial monitorは2026-08-20に#6で検証した**（`espflash flash --monitor`。記録は[Version Record](../toolchains/version-records/2026-08-20-esp32-flash-boot-native.md)）。**Piのbuild・lint・testは2026-08-26に検証済みであり、[検証済みコマンド](../toolchains/verified-commands.md)へ反映済みである。残るのはPiの実機試験（実serial port、ESP32との通信）とHILである** |
| Draft protocolが存在する | Review用としてPass | #4 |
| 承認済みprotocol制限とfixture | Partial | #9でschema群のfixtureとhost実装の合格を確認済み。session判定・duplicate replay・budgetの3群は#12、firmware側の合格は#10（追記 2026-12-07：#12は2026-11-29にclose。3群の扱いは[protocol §12.1](../protocol/esp32-pi-protocol.md#121-fixtureの所在)） |
| Host／firmware workspaceが存在する | Pass | firmware workspaceは#5／#40、host workspaceは#9で作成した |

**`build検証済み`という状態語の正本は[ESP32 Rust Toolchain](../toolchains/esp32-rust-toolchain.md)である。**
同文書は**2026-08-20に確定条件をすべて達成し、状態を`Verified`へ上げた**（最後の1項目だったchipの識別を#6のflash時に満たした）
**buildに加えて、flashと実機起動を2026-08-20に#6で検証した**（[Version Record](../toolchains/version-records/2026-08-20-esp32-flash-boot-native.md)）。
**検証済みとして扱えるのはそこまでである。**周辺回路、servo、Protocol session、共有fixtureへの合格は含まない。

Toolchainのbuild-only spikeはperipheral pinの選定なしで進められる。Docs / Review端末にtoolchainを導入する必要はない。

## Project management gate

| 確認項目 | 結果 | 次に必要な作業 |
|---|---|---|
| Issue／PR template | ローカルでPass | Repository更新後に公開 |
| Labelとmilestone | Remoteへ適用済み | 2026-07-28検証済み |
| 初期Issue定義 | ローカルでPass | [初期Issue定義](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/bfab51efa86da977e2a355c9345aea9dd6f5da66/docs/backlog/initial-issues.md) |
| GitHub Issue作成 | Pending | 基盤文書を公開後、依存順に作成 |
| Private vulnerability reporting | Enabled | 2026-07-28検証済み |
| Branch protection | 最小保護を適用済み | Force pushと削除を無効化。PR／status要件は保留 |

## 承認済みの次作業

### #1: ハードウェア現物inventoryの確認

現物部品から次が必要である。

- 各module両面の鮮明な表示
- Connector labelとpin headerの方向
- Servo label
- 電源label
- ESP32 moduleとboard revision
- Raspberry PiとmicroSDの識別情報

次を更新する。

- `docs/hardware/hardware-bom.md`
- `docs/hardware/sensor-datasheet-notes.md`
- `docs/hardware/tbd-register.md`

### #5: Rust／ESP-IDF toolchainの検証と固定

> **完了した。**#5はPR #40でcloseし（2026-08-10）、#86でCIの`ubuntu-24.04`から再現した。
> 本節は着手時の範囲の記録として残す。**次作業として扱わない。**

完了済みの調査:

- 現在の公式Rust on ESPとtemplateのreview
- 候補target、ESP-IDF version、生成時dependency baseline
- Role-based machine policyとversion record
- Draft setup手順

完了した検証:

- ESP32 board現物の機種と搭載moduleを確認した
- ESP32 Build profile端末でsetupを実行した
- Review済みtemplate commitから生成した
- Clean buildとdependency lockfileを記録した

**確定条件の正本は[ESP32 Rust Toolchain](../toolchains/esp32-rust-toolchain.md)であり、
checkboxをここで二重管理しない。****2026-08-20に最後の1項目（chipの識別）を満たし、同文書の確定条件はすべて達成した。**
そのため同文書の状態は`検証済み`へ昇格した。**未達の項目は無い。**次に記すのは、直近に達成した2項目の経緯である。

- **chipの識別**: **非破壊では刻印を読めないことが2026-08-15に確定した**（シールド内側）。**撮り直しても解決しない。**
  module刻印は読了し、搭載moduleはmodule自身の刻印で確定した。そのdatasheetが中核chipを示すため、
  **buildへの影響は無い**。**要件は2026-08-15に再定義した**（`esptool`が報告するchip名で確認する。正本は
  [ESP32 Rust Toolchain](../toolchains/esp32-rust-toolchain.md#chip-識別の満たし方)）。**2026-08-20に#6のflash時に実施し、この項目を満たした**（`esptool` 4.12.0が`ESP32-D0WD`を報告した。記録は [Version Record](../toolchains/version-records/2026-08-20-esp32-flash-boot-native.md)）。**`HW-TBD-031`の行は、close手順を通すまで台帳に残る**
- **公式pin表と現物pin表記の照合**: **2026-08-13に照合が完了して一致し、2026-08-15にcloseした**（`HW-TBD-001`）

許可した範囲:

- 現在の公式文書の調査
- Toolchain互換性の判断
- 最小firmware project
- Build-only検証
- Setupとversionの文書化

このIssueで禁止したこと:

- Peripheral GPIO
- LCD／sensor driver
- Servo PWM
- 推測したハードウェア値

### GitHub設定の適用

2026-07-28に完了した。Repositoryへtokenを保存せずGitHub認証を復旧した。Label、milestone、private vulnerability reporting、`main`の最小保護を適用し、read-back確認した。

## Gate判断

```text
Foundation work: READY
Toolchain spike: READY
Physical inventory: READY for human inspection
Protocol document review: READY
Hardware drivers: NOT READY
Servo output: NOT READY
Full implementation: NOT READY
Remote GitHub configuration: BASE SETTINGS APPLIED
GitHub Issue migration: PENDING foundation document publication
```

上のgateが`Fail`／`TBD`／`Partial`としているIssueすべてに根拠が揃った後、このreviewを再実行する。
対象は#1、#2、#3、#6、#10、#12である。

**#5を対象へ戻さない。**PR #40でcloseし、#86でCIから再現した。Software gateの
「互換性のあるRust／ESP-IDF version」は`build検証済み`である。公式pin表と現物pin表記の照合は`HW-TBD-001`（#1）が担い、**2026-08-15にcloseした。**
flashとserial monitorは#6が担う。

`#6`（flashとserial monitor）は**2026-08-20に実施した**（記録は [Version Record](../toolchains/version-records/2026-08-20-esp32-flash-boot-native.md)）。
Software gateの「再現可能なbuild／flash／monitor command」が`Partial`にとどまる理由は
**Pi側とHILへ移った。**あわせて**USB抜き差しによる電源再投入後の起動出力は未検証で残る**
（host側のserial portがUSB enumerate後にしか存在しないため。詳細は同記録）。

「承認済みprotocol制限とfixture」は#9で`Partial`まで進んだ。**残りをblockerとして扱うのは
Issue #9ではなく#10と#12である。**#9はschema群のfixtureとhost実装の合格までを担当し、
firmware側の合格は#10、session判定・duplicate replay・budget群のfixtureは#12が担う。
再実行時に#9を対象へ戻さない。
