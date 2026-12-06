#!/usr/bin/env python3
"""hook を走らせる上の checkout が `origin/develop` と違うときに、`gh` の書き込みを止める（#877）。

Claude Code の PreToolUse hook として、Bash tool 呼び出しの前に走る。stdin から hook の
入力 JSON を読み、`tool_input.command` だけを見る。実行はしない。

**hook は、上の checkout（リポジトリの最上位の作業ツリー）の `scripts/hooks/` の版で走る。**
`.claude/settings.json` は `$CLAUDE_PROJECT_DIR` から hook を起動し、worktree で作業していても
そこは上の checkout を指す。2026-12-01 に、上の checkout が merge 済みの古い branch のままで、
`develop` で直した hook ではなく古い hook が全セッションで効いていたことが分かった。上の checkout は
`develop` の merge ごとに手で進めているが、進め忘れると、直した hook が効かないまま
`gh` の書き込み（merge、コメント、Issue の編集など）が通る。

**照らす checkout は、この file が置かれた checkout である**（`__file__` から辿る）。作業している
worktree の HEAD（cwd の HEAD）は見ない。worktree の HEAD は作業の branch であり、`origin/develop`
と違うのが普通だからである。照らしたいのは「いま走っている hook の版」であり、それはこの file の
置き場所で決まる。

止め方は次のとおり。どれも、command に `gh` の呼び出しがあるときだけ照らす。

1. 上の checkout の HEAD が `origin/develop` と同じなら、何もしない。
2. 違うとき、既存の hook が書き込みとして見分けている組（`gh_metadata_guard.GUARDED_SUBCOMMANDS`
   と `publication_guard_hook.POST_COMMANDS`）か、その組を option の陰に隠した呼び出し
   （`command_line.gh_misplaced_option_hides`）があれば **deny** する。理由の文で、上の
   checkout を進めるよう知らせる。
3. 違うとき、それ以外の `gh` の呼び出し（`gh api`、`gh pr view`、`gh label create` など）は
   **ask** にする。gh の読みと書きの区別を、この hook の中で作り直さない（#947 の方針：怪しければ
   ask）。読むだけの呼び出しも、上の checkout を進めるまでは確認が出る。
4. 照らせないとき（`origin/develop` の ref が無い、git が失敗する、上の checkout が git の作業ツリー
   でない）は、`gh` の呼び出しをすべて **ask** にする。確かめずに通さない。

**この hook は fetch しない。**全 Bash 呼び出しの前に走るので速さが要り、network が無いときにも
止まらずに済ませたいからである。比べる `origin/develop` は、手元の ref が最後に fetch された時点の値で
ある。refs は上の checkout と全 worktree で共有なので、どのセッションが fetch しても値は進む。
**誰も fetch していなければ、遅れに気づけない**（上の checkout が古い `origin/develop` と同じなら通す）。
`develop` へ merge した直後は、merge したセッションか PM が fetch した時点から止まり始める。

**上の checkout が意図して別の branch にある場合も止める。**そのときに走る hook は、その branch の版
であり、`develop` で review を経た版ではない（AGENTS.md の「指示として有効な `AGENTS.md`」と同じく、
merge されていない版を規則として効かせない）。HEAD が `origin/develop` より進んでいる場合も、同じ理由で
止める。比べるのは commit の SHA の一致だけで、branch の名前は見ない（detached HEAD でも、SHA が
同じなら通す）。

**この file が linked worktree に置かれているとき（hook が上の checkout ではなく worktree の版で走って
いるとき）は、照らさずに通す。**`$CLAUDE_PROJECT_DIR` が無く、`git rev-parse --show-toplevel` の
fallback で worktree の hook が起動された場合である。worktree の HEAD は作業の branch なので、照らすと
すべての `gh` の書き込みが止まる。差分の hook が効いてしまうという別の問題であり、この Issue の対象外とする。

**判定は字句だけで行う。**`gh` の呼び出しの拾い方と、拾えない形（`sh -c` の内側、1行の `$(...)`
など）は `command_line.py` と CONTRIBUTING の「取り切れていないもの」が持つ。

**解除の環境変数は持たない。**止まったら、上の checkout を進める
（`git -C <上の checkout> merge --ff-only origin/develop`）。この hook は上の checkout を自動では進めない。
"""

import json
import subprocess
import sys
from pathlib import Path

import command_line
import hook_input
from gh_metadata_guard import GUARDED_SUBCOMMANDS
from publication_guard_hook import POST_COMMANDS

# この file が置かれた checkout。hook はこの版で走る。
CHECKOUT_ROOT = Path(__file__).resolve().parent.parent.parent
TRUNK = "origin/develop"
GIT_TIMEOUT_SECONDS = 10

# 既存の hook が書き込みとして見分けている `gh` の組。ここで新しく並べない。
WRITE_SUBCOMMANDS = tuple(sorted(set(GUARDED_SUBCOMMANDS) | set(POST_COMMANDS)))


def _decide(decision, reason):
    json.dump(
        {
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": decision,
                "permissionDecisionReason": reason,
            }
        },
        sys.stdout,
        ensure_ascii=False,
    )
    sys.stdout.write("\n")
    raise SystemExit(0)


def _git(*args):
    """`CHECKOUT_ROOT` で git を走らせ、成功なら標準出力を、失敗なら `None` を返す。"""
    try:
        result = subprocess.run(
            ["git", "-C", str(CHECKOUT_ROOT), *args],
            capture_output=True, text=True, encoding="utf-8", errors="replace",
            timeout=GIT_TIMEOUT_SECONDS, check=False,
        )
    except (OSError, subprocess.TimeoutExpired):
        return None
    if result.returncode != 0:
        return None
    return result.stdout.strip()


def _checkout_state():
    """上の checkout の状態を返す。

    `("same", head, trunk)`、`("differs", head, trunk)`、`("worktree", None, None)`、
    `("unknown", None, None)` のどれか。
    """
    dirs = _git("rev-parse", "--path-format=absolute", "--git-dir", "--git-common-dir")
    if dirs is None or len(dirs.splitlines()) != 2:
        return "unknown", None, None
    git_dir, common_dir = dirs.splitlines()
    if Path(git_dir).resolve() != Path(common_dir).resolve():
        return "worktree", None, None
    head = _git("rev-parse", "--verify", "--quiet", "HEAD^{commit}")
    trunk = _git("rev-parse", "--verify", "--quiet", f"refs/remotes/{TRUNK}^{{commit}}")
    if not head or not trunk:
        return "unknown", head, trunk
    return ("same" if head == trunk else "differs"), head, trunk


def _gh_calls(command):
    """`gh` の呼び出しを、書き込みとして見分けたもの（または隠したもの）があるかで分ける。

    `(呼び出しがあるか, 書き込みがあるか)` を返す。
    """
    found = False
    write = False
    for args in command_line.invocations(command, "gh"):
        found = True
        args = command_line.skip_global_options(args, "gh")
        if command_line.gh_misplaced_option_hides(args, WRITE_SUBCOMMANDS):
            write = True
        elif command_line.gh_command_head(args) in WRITE_SUBCOMMANDS:
            write = True
    return found, write


def main():
    try:
        payload = hook_input.read_payload()
    except hook_input.HookInputError as error:
        hook_input.report(f"top_checkout_guard: hookの入力を読めないので止める（{error}）")
        return hook_input.BLOCK
    command = command_line.command_from(payload)
    if command is None or "gh" not in command:
        # 全 Bash 呼び出しで走る。git を呼ぶ前に安く抜ける。
        return 0
    found, write = _gh_calls(command)
    if not found:
        return 0
    state, head, trunk = _checkout_state()
    if state in ("same", "worktree"):
        return 0
    if state == "unknown":
        _decide(
            "ask",
            f"hook を走らせる上の checkout（{CHECKOUT_ROOT}）の HEAD を `{TRUNK}` と照らせない"
            f"（HEAD={head or '?'}／{TRUNK}={trunk or '?'}）。`git fetch origin` が一度も済んでいないか、"
            "git が失敗している。照らせないまま gh を通さないので確認する（#877）。",
        )
    remedy = (
        f"上の checkout（{CHECKOUT_ROOT}）の HEAD {head[:12]} が `{TRUNK}` {trunk[:12]} と違う。"
        "hook は上の checkout の版で走るので、develop で直した hook が効いていないことがある。"
        f"上の checkout を進めてから再実行する（`git -C {CHECKOUT_ROOT} merge --ff-only {TRUNK}`。"
        "進められないときは止まって PM に知らせる。#877）。"
    )
    if write:
        _decide("deny", remedy)
    _decide("ask", remedy + " この gh の呼び出しは書き込みと見分けていないが、読みと書きを"
            "この hook では区別しないので確認する。")


if __name__ == "__main__":
    sys.exit(main())
