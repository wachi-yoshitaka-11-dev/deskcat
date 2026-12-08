# Workflow

**CI が何を実行するかの正本は、この節の表と、各 workflow の file である。**この文書は概要だけを持つ。
step、起動条件、権限の全部は workflow の file を見る。開発者が手元で実行する command の正本は
[検証済みコマンド](../../docs/toolchains/verified-commands.md)である。

## 現在のworkflow

| file | job（check の名前） | 概要 |
|---|---|---|
| [`host.yml`](host.yml) | `Format, lint, and test` | host workspace の format、lint、test（protocol fixture test を含む）。ESP32 と実機は触らない |
| [`firmware.yml`](firmware.yml) | `Format, lint, and build` | `firmware/esp32` の format、lint、build。flash と serial monitor はしない |
| [`python-lint.yml`](python-lint.yml) | `Ruff check` | Python の lint |
| [`scripts-checks.yml`](scripts-checks.yml) | `Check hardware and stress scripts` | GND の star point の検査と、hardware・stress の script の test |
| [`pages.yml`](pages.yml) | `Build and validate`、`Deploy` | 文書の検査（link、`CLAUDE.md` の import、表の列の数）、`scripts/` と hook の test、Pages の生成と検査。deploy は `main` だけ |
| [`review-coverage.yml`](review-coverage.yml) | `Verify review ranges reach the head` | Pull Request 本文の自己レビューの範囲が merge-base から head までつながるか（[CONTRIBUTING](../../CONTRIBUTING.md) の自己レビュー） |
| [`wiring-figure-sync.yml`](wiring-figure-sync.yml) | `Verify wiring figure is updated with wiring records` | 配線の記録を変えたときに配線図も変わっているか |
| [`metadata-audit.yml`](metadata-audit.yml) | `Verify repository metadata (Projects excluded)` | Issue と Pull Request の metadata（[GitHub metadata](../../docs/runbooks/github-metadata.md)） |
| [`promotion-closing-keywords.yml`](promotion-closing-keywords.yml) | `Report closing keywords in the promotion range` | `main` への昇格の範囲の closing keyword を報告する。merge は止めない |

Raspberry Pi 上の build と実行、flash、実機の試験は CI では行わない。

## required にする check

どの check を `develop` と `main` で required にしているか、その理由は [Repository設定](../REPOSITORY_SETTINGS.md)が正本である。
required の job の `name` を変えるときは、branch protection も直す。
