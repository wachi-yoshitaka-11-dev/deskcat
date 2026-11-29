# Development Workflow

> 状態: Active
> 適用範囲: 文書、software、firmware、protocol、ハードウェア関連の変更

**この文書に残すのは、ハードウェアに関わる節（2・4・8）と、7節の検証マトリクスのServoの行だけである。**2・8節は[#813](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/813)の作業リストの2（ハードウェアの規則を緩める）が扱う。4節（1番が電源と静的な電気check）と7節のServoの行は安全要件の電源とサーボに効くので残し、同じ項目で扱う。そのPull Requestでこの文書を消す。
ほかの節は次へ移した（[#814](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/814)の作業リストの5）。

- 作業単位（1節）：[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#issueの範囲)の「Issueの範囲」と「Issueを立てずに直接反映してよい範囲」
- 変更手順（3節）：5・6・9番を[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#実装)の「実装」へ移した。ほかの番号は、既にある文と重なるので落とした（1・2・4番は[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#作業開始前)の「作業開始前」（4番のうち重なるのはハードウェアの`TBD`の確認だけ）、3番は[AGENTS.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/AGENTS.md#セッションの役割)の「セッションの役割」、7番はAGENTS.mdの「変更規則」の「タスクの範囲を黙って広げない」（「依頼された動作だけを実装する」より緩い。告げれば範囲を広げられる）、8番は[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#検証)の「検証」、10番は[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#文書)の「文書」、11番はAGENTS.mdの「完了報告」）。3番の「期待される結果を内部的に言語化する」と、4番の「リスクを特定する」は、どこにも移していない
- コード規則（5節）、依存関係（6節）：[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#実装)の「実装」
- 検証マトリクス（7節）、Definition of Done（12節）：[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#検証)の「検証」
- 文書更新（9節）：[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#文書)の「文書」
- Git workflow（10節）：[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#branches)の「Branches」と「Gitと秘密情報」、[AGENTS.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/AGENTS.md#git-と公開)の「Git と公開」
- Review（11節）：[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#レビューの観点)の「レビューの観点」

## 2. Issueの着手条件

次をすべて満たしたとき、Issueを着手可能とする。

- 目的が一つで、結果を観測できる。
- 依存作業が完了しているか、明示的に利用可能である。
- 必要な部品の識別情報が確定している。
- 関連するGPIO、電源、protocol、安全制限が確定している。
- 受け入れ条件を測定できる。
- 必要なハードウェアと測定器が明確である。
- 許可された変更範囲が明確である。

必要なハードウェア情報が`TBD`のままの場合は、`status:blocked`を付ける。

## 4. 統合順序

ハードウェア作業は、独立した根拠の取得から統合へ進める。

1. 電源と静的な電気check
2. toolchain、build、flash、起動log
3. UARTまたはUSB serial
4. 一つのbusと一つのdevice
5. raw device data
6. 変換後のdataとerror handling
7. hostから観測可能なeventまたはcommand
8. 2 componentの統合
9. 全体統合
10. 長時間試験とfault injection test

最終版のdriverをすべて生成し、一つの変更で統合してはならない。

## 7. 検証マトリクス

ほかの行は[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#検証マトリクス)の「検証マトリクス」へ移した。

| 変更種別 | 最低限のcheck |
|---|---|
| Servo | build、電気check、人間監視下での限定可動域test |

## 8. ハードウェアの根拠

実機試験では次を記録する。

- 日付と作業者
- hardwareとboard revision
- 正確な部品model
- 配線または回路図revision
- 電源と電流制限設定
- firmware commitとbuild profile
- 設定値
- 測定器
- 手順
- raw result
- expected result
- 結論

写真、screenshot、waveformだけでは、試験条件を記した文書の代わりにならない。
