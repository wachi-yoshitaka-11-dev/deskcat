#!/usr/bin/env python3
"""commit の前に、staged の Python と Rust の file を検査する（#814 の作業リストの6）。

`.githooks/pre-commit` が、公開前の検査の後に呼ぶ。

- Python：`ruff check`（既定の規則）を、staged の `.py` に走らせる。
- Rust：`cargo fmt --all -- --check` を、staged の `.rs` を含む workspace で走らせる。
  root の workspace と、`firmware/esp32`（別の workspace で、esp の toolchain が要る）を分ける。

**道具が無い端末では、走らせなかったことを1行出して通す。**Docs / Review の端末には ruff も
Rust も入れられない（docs/toolchains/machine-profiles.md）。止めると、その端末で commit
できなくなる。漏れた分は CI（`.github/workflows/python-lint.yml`、host.yml、firmware.yml）が拾う。

clippy は走らせない。workspace の build が要り、commit のたびに走らせる重さに見合わないため、
CI だけで走らせる（判断：TL）。

**限界**：検査するのは作業ツリーの file であり、staged の内容そのものではない。一部だけを
stage した file は、stage していない変更も含めて検査する。
"""

import os
import shutil
import subprocess
import sys

FIRMWARE_WORKSPACE = "firmware/esp32"


def _staged_files(root):
    """staged で、追加・変更・名前変更された file の path（repository の root からの相対）。"""
    output = subprocess.run(
        ["git", "diff", "--cached", "--name-only", "--diff-filter=ACMR", "-z"],
        cwd=root, check=True, capture_output=True,
    ).stdout
    return [name for name in output.decode("utf-8", "surrogateescape").split("\0") if name]


def _rust_workspaces(paths):
    """staged の `.rs` を含む workspace の dir（root からの相対。root は `.`）。"""
    workspaces = set()
    for path in paths:
        if not path.endswith(".rs"):
            continue
        if path == FIRMWARE_WORKSPACE or path.startswith(FIRMWARE_WORKSPACE + "/"):
            workspaces.add(FIRMWARE_WORKSPACE)
        else:
            workspaces.add(".")
    return sorted(workspaces)


def _skip(tool, what):
    print(f"precommit_lint: {tool} が無いので、{what}を走らせなかった（CI が検査する）。", file=sys.stderr)


def main():
    root = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], check=True, capture_output=True, text=True,
    ).stdout.strip()
    paths = _staged_files(root)
    failed = False

    python_files = [path for path in paths if path.endswith(".py")]
    if python_files:
        ruff = shutil.which("ruff")
        if ruff is None:
            _skip("ruff", "ruff check ")
        elif subprocess.run([ruff, "check", "--force-exclude", "--", *python_files], cwd=root).returncode:
            failed = True

    workspaces = _rust_workspaces(paths)
    if workspaces:
        cargo = shutil.which("cargo")
        if cargo is None:
            _skip("cargo", "cargo fmt ")
        else:
            for workspace in workspaces:
                directory = os.path.join(root, workspace)
                if subprocess.run([cargo, "fmt", "--all", "--", "--check"], cwd=directory).returncode:
                    print(f"precommit_lint: {workspace} の cargo fmt --check が通らなかった。", file=sys.stderr)
                    failed = True

    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
