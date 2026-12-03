# `deskcatd`の`config`

`apps/deskcatd`のmoduleである（#903で`crates/deskcat-config`から移した。Piだけが使うため）。
型付き設定のparseと検証の基盤を持つ。**`deskcatd`のほかのmoduleは、まだこれを使っていない。**

責務:

- TOMLのparse
- 値の検証
- 秘密情報を含まない安全なdefault
- 秘密情報に対する明示的な環境変数override
- 強制安全上限を外れる値の拒否
