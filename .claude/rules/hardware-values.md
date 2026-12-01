---
paths:
  - "docs/hardware/**"
  - "docs/protocol/**"
  - "hardware/**"
  - "tests/hil/**"
---

# ハードウェアの値と安全に触れるとき

**推測禁止とハードウェア安全の規則は `AGENTS.md` が常時持っている。ここへ写さない。**
この rule が足すのは、この path でだけ要る次の2点である。

1. **[Hardware Safety Policy](../../docs/governance/hardware-safety-policy.md)を開く。**
   安全要件の5項目と値の決め方は、
   **同 policy が正本である。**
2. **[TBD台帳](../../docs/hardware/tbd-register.md)で対象項目の状態と Owner を確認する。**
   **gate を開くのは人間の承認である。**AI の判断で開かない。
