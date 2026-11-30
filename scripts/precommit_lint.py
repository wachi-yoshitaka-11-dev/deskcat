#!/usr/bin/env python3
"""commit の前に、staged の Python と Rust の file を検査し、警告を出す（#814 の作業リストの6）。

`.githooks/pre-commit` が、公開前の検査の後に呼ぶ。

**hook は警告だけで、commit を止めない。止めるのは CI である**（判断：TL）。hook が見るのは
作業ツリーの file なので、止めると、stage していない変更や他人の file で関係の無い commit が
止まり、逃げ道が無い（hook を飛ばす操作は `git_hook_bypass_guard` が止める）。漏れは CI の
Ruff check と rustfmt が止める。

- Python：staged の `.py` に、作業ツリーの file で `ruff check --isolated --select E4,E7,E9,F
  --force-exclude` を走らせる。規則と option は CI（`.github/workflows/python-lint.yml`）と同じに
  する（`RUFF_ARGS`）。広げるかは決めていない。`--isolated` で、端末の利用者の ruff の設定を
  読ませない。
- Rust：`cargo fmt --all -- --check` を、staged の `.rs` を含む workspace で走らせる。
  root の workspace と、`firmware/esp32`（別の workspace で、esp の toolchain が要る）を分ける。

**道具が無い端末では、走らせなかったことを1行出して通す。**Docs / Review の端末には ruff も
Rust も入れられない（docs/toolchains/machine-profiles.md）。止めると、その端末で commit
できなくなる。漏れた分は CI（`.github/workflows/python-lint.yml`、host.yml、firmware.yml）が拾う。

clippy は走らせない。workspace の build が要り、commit のたびに走らせる重さに見合わないため、
CI だけで走らせる（判断：TL）。

`cargo fmt` を走らせられない workspace（toolchain か rustfmt が無い、cargo がその dir を
workspace の root と読まない）も、走らせなかったことを出して通す（`_cargo_fmt_unavailable`）。

**限界**：
- 道具が無い、`cargo fmt` を起動できない、cargo が workspace を取り違える、のどれでも、止めずに
  見送って通す。その端末では形式の誤りが commit を通り、CI（ruff と rustfmt）で初めて見つかる。
- 警告は作業ツリーを見た結果である。staged の内容そのものではなく、stage していない変更でも出る。
  Rust は workspace の全体を見るので、staged でない `.rs` の形式の誤りでも出る。
- 道具が PATH にあっても起動できない（launcher が無い interpreter を指すなど、`OSError`）ときも、
  走らせなかったことを出して通す（`_start`）。git の失敗は受けない。
- この script そのものが壊れて（git が失敗するなど）0 以外で終わると、hook は commit を止める。
- workspace の `members` に入っていない crate の `.rs` は、`cargo fmt --all` が見ない。
- ruff は PATH にある版を使う。CI の版（0.17.6）と違えば、結果が CI と違いうる。`.pyi` と
  `.ipynb` は見ない。
"""

import os
import shutil
import subprocess
import sys

FIRMWARE_WORKSPACE = "firmware/esp32"
# CI の `ruff check` と同じ option にする。片方だけ変えると、commit と CI で結果が食い違う。
RUFF_ARGS = ["--isolated", "--select", "E4,E7,E9,F"]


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


def _cargo_fmt_unavailable(cargo, directory):
    """その workspace で `cargo fmt` を走らせられない理由。走らせられるなら `None`。

    cargo が PATH にあっても走らせられないことがある。止めると、形式の誤りでないのに commit が
    止まり、形式の誤りと読み違える。そのため、走らせる前に2つを確かめる。

    - `cargo fmt --version` が通るか。`firmware/esp32` は toolchain を `esp-1.95.0.0` に固定し、
      その toolchain の無い端末では失敗する。rustfmt の component の無い端末でも失敗する。
    - `cargo locate-project --workspace` が、その dir の `Cargo.toml` を指すか。worktree の下では、
      firmware の cargo が上位の workspace を拾う（docs/toolchains/verified-commands.md）。
    """
    try:
        version = subprocess.run([cargo, "fmt", "--version"], cwd=directory, capture_output=True)
        located = subprocess.run(
            [cargo, "locate-project", "--workspace", "--message-format", "plain"],
            cwd=directory, capture_output=True, text=True,
        )
    except OSError as error:
        return f"cargo を起動できない（{type(error).__name__}）"
    if version.returncode:
        return "cargo fmt を起動できない（toolchain か rustfmt が無い）"
    expected = os.path.realpath(os.path.join(directory, "Cargo.toml"))
    if located.returncode or os.path.realpath(located.stdout.strip()) != expected:
        return "cargo がこの dir を workspace の root と読まない"
    return None


def _skip(tool, what):
    print(f"precommit_lint: {tool} が無いので、{what}を走らせなかった（CI が検査する）。", file=sys.stderr)


def _start(tool, what, command, cwd):
    """道具を走らせ、終了 code を返す。起動できなければ（`OSError`）出して `None` を返す。

    PATH にある launcher が無い interpreter を指すと、`shutil.which` は path を返すが、
    起動で `OSError` になる。受けないと例外が hook の外へ出て commit が止まり、
    「hook は警告だけ」に反する（#858 の CodeRabbit の指摘）。
    """
    try:
        return subprocess.run(command, cwd=cwd).returncode
    except OSError as error:
        print(f"precommit_lint: {tool} を起動できない（{type(error).__name__}）ので、"
              f"{what}を走らせなかった（CI が検査する）。", file=sys.stderr)
        return None


def main():
    root = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], check=True, capture_output=True, text=True,
    ).stdout.strip()
    paths = _staged_files(root)

    python_files = [path for path in paths if path.endswith(".py")]
    if python_files:
        ruff = shutil.which("ruff")
        if ruff is None:
            _skip("ruff", "ruff check ")
        elif _start("ruff", "ruff check ",
                    [ruff, "check", *RUFF_ARGS, "--force-exclude", "--", *python_files], root):
            # 止めない（docstring の「hook は警告だけ」）。
            print("precommit_lint: 警告：ruff check が通らなかった"
                  "（commit は止めない。CI の Ruff check が止める）。", file=sys.stderr)

    workspaces = _rust_workspaces(paths)
    if workspaces:
        cargo = shutil.which("cargo")
        if cargo is None:
            _skip("cargo", "cargo fmt ")
        else:
            for workspace in workspaces:
                directory = os.path.join(root, workspace)
                reason = _cargo_fmt_unavailable(cargo, directory)
                if reason:
                    print(f"precommit_lint: {workspace} では {reason}ので、cargo fmt を走らせなかった"
                          "（CI が検査する）。", file=sys.stderr)
                    continue
                if _start("cargo", f"{workspace} の cargo fmt ",
                          [cargo, "fmt", "--all", "--", "--check"], directory):
                    # 止めない（docstring の「hook は警告だけ」）。
                    print(f"precommit_lint: 警告：{workspace} の cargo fmt --check が通らなかった"
                          "（commit は止めない。CI の rustfmt が検査する）。", file=sys.stderr)

    return 0


if __name__ == "__main__":
    sys.exit(main())
