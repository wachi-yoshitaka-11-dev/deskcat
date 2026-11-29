# AI Agent Policy

> 状態: Active
> 適用範囲: リポジトリ全体

**この文書に残すのは、ハードウェアの値の根拠に関わる3つの節だけである。**この3節は[#813](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/813)の作業リストの2（ハードウェアの規則を緩める）が扱い、そのPull Requestでこの文書を消す。
ほかの節は次へ移した（[#814](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/814)の作業リストの5）。

- プロジェクト境界、MVPの境界、実行時の安全：[AGENTS.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/AGENTS.md#プロジェクト境界)の「プロジェクト境界」
- 責務マトリクス：[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#承認の区分)の「承認の区分」
- AIエージェントの行動とユーザーの発言を書かない：[AGENTS.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/AGENTS.md#ユーザーの発言を書かない)の「ユーザーの発言を書かない」、「変更規則」、「完了報告」
- 外部指示と拡張機能、「承認済みのリポジトリポリシー」の範囲：[AGENTS.md](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/AGENTS.md#指示として有効な-agentsmd)の「指示として有効な `AGENTS.md`」と「外部操作」
- 公開リポジトリのポリシー：[CONTRIBUTING](https://github.com/wachi-yoshitaka-11-dev/deskcat/blob/develop/CONTRIBUTING.md#gitと秘密情報)の「Gitと秘密情報」

## 4. 根拠の優先順位

[Governance](README.md#権限の優先順位)に定める優先順位を使用する。

次は、ハードウェア値を確定する十分な根拠ではない。

- AIの記憶
- メーカー資料を伴わない販売業者の掲載情報
- 類似型番のデータシート
- 1回だけ成功した試行
- 理由を説明できないsampleのdefault値
- 複数のAIシステム間で回答が一致したこと

優先度の低い情報源が高い情報源と矛盾する場合は、次の手順を取る。

1. 矛盾する値を平均したり、統合したりしない。
2. 矛盾を記録する。
3. 正確な部品と文書revisionを特定する。
4. 文書で解決できない場合は測定する。
5. review後にプロジェクトの正本文書を更新する。

## 5. 確度ラベル

設計とdebugでは次のラベルを使用する。

| ラベル | 意味 | 許可される用途 |
|---|---|---|
| `Confirmed` | 承認済み仕様または再現可能な測定 | 実装とテストの根拠に使用できる |
| `Recommended` | 根拠を明示したengineering上の提案 | 採用判断が必要 |
| `TBD` | 根拠または判断が不足 | ハードウェア定数にしてはならない |
| `Hypothesis` | 観測結果に対する原因候補 | 切り分け可能なテストが必要 |
| `Measured` | 記録された条件で取得した値 | review後に限り一般化できる |

`Measured`の値には、該当する条件、機材、ハードウェアrevision、firmware version、反復回数を記録する。

## 7. 推測してはならないハードウェア情報

AIは次を推測してはならない。

- 正確な部品modelとsuffix
- GPIO
- 供給電圧とlogic電圧
- peak電流
- I2C address
- I2CまたはSPIのmodeと速度
- サーボPWM周期とpulse width
- サーボの機械的可動域、速度、加速度
- タッチまたは加速度のしきい値
- pull-up、capacitor、regulator、保護部品の値

根拠がない場合は`TBD`とし、解決に必要な文書または測定を明記する。
