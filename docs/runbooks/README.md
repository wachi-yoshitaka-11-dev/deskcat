# Runbook

このディレクトリには、再現可能な運用・開発手順を置く。

利用可能なrunbook:

- [Repository安全基準](repository-safety-baseline.md)
- [ESP32開発端末セットアップ](esp32-development-machine-setup.md)
- [Raspberry Pi開発端末セットアップ](raspberry-pi-development-machine-setup.md)
- [GitHub Pages公開](github-pages-publishing.md)
- [GitHub metadataの操作と読み戻し](github-metadata.md)
- [CodeRabbitのreview状態の観測記録](coderabbit-review-observations.md)
- [Issue #22: tap から表情描画までの実機確認](issue-22-tap-expression.md)
- [Issue #24: サーボを使わないfaultの窓とrecovery runbook](issue-24-fault-window.md)

runbookには、前提条件、正確なcommand、期待する証拠、失敗時の扱い、安全上の注意を記載する。

検証済みのcommandは[検証済みコマンド](../toolchains/verified-commands.md)にあるものだけである。runbookのcommandは、そこへ載るまで未確認として扱う。
