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

止め方は次のとおり。どれも、command に `gh` の呼び出しがあるときだけ照らす。`gh` の呼び出しは
`command_line.gh_calls` で拾う（command の位置でない `gh` の語の後ろも含む。#977）。止める理由になった
呼び出しが、どれも command の位置でない `gh` の語から拾ったものなら、理由の後ろに書き直し方の文を足す。
書き込みと見分けた呼び出しが、どれも gh の呼び出しかを決められない印（`command_line.UNSURE`）なら、
下の2の deny を、同じ理由の ask にする。この hook が走れないときの起動の行の動きは、後の「この file が無い」の
段落にある。

1. 上の checkout の HEAD が `origin/develop` と同じなら、何もしない。
2. 違うとき、既存の hook が書き込みとして見分けている組（`gh_metadata_guard.GUARDED_SUBCOMMANDS`
   と `publication_guard_hook.POST_COMMANDS`）か、その組を option の陰に隠した呼び出し
   （`command_line.gh_misplaced_option_hides`）があれば **deny** する。理由の文で、上の
   checkout を進めるよう知らせる。
3. 違うとき、それ以外の `gh` の呼び出し（`gh api`、`gh pr view`、`gh label create` など）は
   **ask** にする。gh の読みと書きの区別を、この hook の中で作り直さない（#947 の方針：怪しければ
   ask）。読むだけの呼び出しも、上の checkout を進めるまでは確認が出る。
4. 照らせないとき（`origin/develop` の ref が無い、git が失敗する、上の checkout が git の作業ツリー
   でない）は、`gh` の呼び出しをすべて **ask** にする。確かめずに通さない。起動の行が ask を返す故障の
   場合は除く（command を読まないので、dontAsk では Bash がすべて止まる）。
5. `gh` の呼び出しと同じ command に、引数のどれかが `fetch`・`pull`・`remote`・`push` の語である
   `git` の呼び出しがあれば、HEAD が `origin/develop` と同じでも **ask** にする（#986）。`git` の呼び出しは、
   `command_line.invocations` で拾う。改行と、`&&`・`||`・`|`・`;`・`&` などの区切りで分けた
   各段の先頭（`env`・`sudo` などの前置語と `VAR=value` の後ろを含む）にある `git` である。hook は fetch の
   前の ref で照らすので、fetch で `origin/develop` が進んでも後ろの `gh` はそのまま走る。git の option は
   読み解かない（#947 の方針）。それ以外の経路（`(git fetch)` のような空白の無い括弧、`$(git pull)` のような
   置換、`sh -c`、alias、script、gh の中の fetch など）は拾わない。

**この hook は fetch しない。**全 Bash 呼び出しの前に走るので速さが要り、network が無いときにも
止まらずに済ませたいからである。比べる `origin/develop` は、手元の ref が最後に fetch された時点の値で
ある。refs は上の checkout と全 worktree で共有なので、どのセッションが fetch しても値は進む。
**誰も fetch していなければ、遅れに気づけない**（上の checkout が古い `origin/develop` と同じなら通す）。
同じ command の中の fetch は、上の5の形だけ ask にする。
`develop` へ merge した直後は、merge したセッションか PM が fetch した時点から止まり始める。

**上の checkout が意図して別の branch にある場合も止める。**そのときに走る hook は、その branch の版
であり、`develop` で review を経た版ではない（AGENTS.md の「指示として有効な `AGENTS.md`」と同じく、
merge されていない版を規則として効かせない）。HEAD が `origin/develop` より進んでいる場合も、同じ理由で
止める。比べるのは commit の SHA の一致だけで、branch の名前は見ない（detached HEAD でも、SHA が
同じなら通す）。この file が無い（#984 より前の branch。fallback で起動した worktree を含む）、`$R` が空、
python3 が無い、この hook が 0 と 2 以外で終わる、のどれかのときは、`.claude/settings.json` の起動の行が
command を読まずに、gh の有無によらずすべての Bash の呼び出しに **ask** を返す（#986）。0 と 2 は、この hook の判定としてそのまま返す。`$R` が空のときと python3 が無いときは、
publication guard の起動の行の exit 2 が先に効く。ask は auto mode でも確認が出て、dontAsk では
拒否になる（Bash がすべて止まる）。bypassPermissions では、資料の例外の一覧に hook の ask が無いので、通ると読む（試していない）。

**この file が linked worktree に置かれているとき（hook が上の checkout ではなく worktree の版で走って
いるとき）は、照らさずに通す。**ただし上の5の fetch は ask にする。この file が無い worktree は、上の段落の
起動の行の ask になる。`$CLAUDE_PROJECT_DIR` が無く、`git rev-parse --show-toplevel` の
fallback で worktree の hook が起動された場合である。worktree の HEAD は作業の branch なので、照らすと
すべての `gh` の書き込みが止まる。差分の hook が効いてしまうという別の問題であり、この Issue の対象外とする。

**判定は字句だけで行う。**`gh` の呼び出しの拾い方と、拾えない形（`sh -c` の内側、1行の `$(...)`
など）は `command_line.py` と CONTRIBUTING の「取り切れていないもの」が持つ。

**git は、受け継いだ読み先の環境変数（`GIT_DIR`、`GIT_WORK_TREE`、`GIT_INDEX_FILE` など。一覧は
`GIT_LOCATION_ENV`）を消して呼ぶ。**残すと、`git -C` で上の checkout を指しても別の repository を読み、
その HEAD と `origin/develop` が同じなら、上の checkout が遅れていても通してしまう。

**比べるのは commit だけで、上の checkout の未 commit の変更は見ない。**SHA が同じでも、
`scripts/hooks/` に手の変更があれば、その版で走る。この Issue の対象外とする。

**`gh` の綴りで先に抜けない。**`"g"h pr merge` や `g""h` は、command の文字列に `gh` の綴りが
無くても、bash は gh として実行し、`command_line.gh_calls` も呼び出しとして拾う。呼び出しの有無は
`gh_calls` で決める。

**照らす途中の失敗で通さない。**git の呼び出しは合わせて `GIT_BUDGET_SECONDS` の中に収め、
`.claude/settings.json` の timeout（30秒）より先に終える。timeout や git の失敗は「照らせない」として
ask にし、理由に git の失敗の文を出す。そろえ方を決める途中で git が失敗したときは、branch の状態を
推して書かず、そろえ方を決められなかったと書く。予想しない例外（書き込みの組を借りる module の import
の失敗を含む）は exit 2 で止める。

**解除の環境変数は持たない。**止まったら、上の checkout を `origin/develop` にそろえる。
上の checkout が `develop` の branch にあり、HEAD が `origin/develop` の祖先のときだけ、理由の文に
`git -C <上の checkout> merge --ff-only origin/develop` を示す。進んでいる場合や別の branch に
ある場合は、fast-forward では直らないか、別の branch を動かしてしまうので、command を示さず
PM に知らせるよう書く。示す command の path は `shlex.quote` で引用する。この hook は上の checkout を
自動では進めない。
"""

import json
import os
import shlex
import subprocess
import sys
import time
from pathlib import Path

import command_line
import hook_input

# この file が置かれた checkout。hook はこの版で走る。
CHECKOUT_ROOT = Path(__file__).resolve().parent.parent.parent
TRUNK = "origin/develop"
TRUNK_BRANCH = "develop"
# 同じ command の中にあれば ask にする、`git` の引数の語（#986）。option は読み解かない。
FETCH_WORDS = frozenset({"fetch", "pull", "remote", "push"})
# git の呼び出しの合計の上限（秒）。settings.json の timeout（30秒）より短くする。
GIT_BUDGET_SECONDS = 15
# git の読み先（repository・作業ツリー・index・object・ref・設定）を変える環境変数。hook の process が
# 受け継いでいると、`git -C CHECKOUT_ROOT` でも別の repository を読む。
# 一覧は `git rev-parse --local-env-vars`（git 2.43）の出力に、ref の名前空間と探し方を変える3つを足したもの。
GIT_LOCATION_ENV = (
    "GIT_ALTERNATE_OBJECT_DIRECTORIES", "GIT_CONFIG", "GIT_CONFIG_PARAMETERS", "GIT_CONFIG_COUNT",
    "GIT_OBJECT_DIRECTORY", "GIT_DIR", "GIT_WORK_TREE", "GIT_IMPLICIT_WORK_TREE", "GIT_GRAFT_FILE",
    "GIT_INDEX_FILE", "GIT_NO_REPLACE_OBJECTS", "GIT_REPLACE_REF_BASE", "GIT_PREFIX",
    "GIT_SHALLOW_FILE", "GIT_COMMON_DIR",
    "GIT_NAMESPACE", "GIT_CEILING_DIRECTORIES", "GIT_DISCOVERY_ACROSS_FILESYSTEM",
)


def _write_subcommands():
    """既存の hook が書き込みとして見分けている `gh` の組。ここで新しく並べない。

    `gh` の呼び出しがあるときだけ import する（gh を含まない呼び出しで重い module を読まない）。
    """
    from gh_metadata_guard import GUARDED_SUBCOMMANDS
    from publication_guard_hook import POST_COMMANDS
    return tuple(sorted(set(GUARDED_SUBCOMMANDS) | set(POST_COMMANDS)))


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


class GitError(Exception):
    """上の checkout で git が失敗した。文は失敗の分類と git の出力。"""


class _Git:
    """`CHECKOUT_ROOT` で git を走らせる。呼び出しの合計を `GIT_BUDGET_SECONDS` に収める。"""

    def __init__(self):
        self.deadline = time.monotonic() + GIT_BUDGET_SECONDS
        # 受け継いだ読み先の変数を消し、`CHECKOUT_ROOT` そのものを読む。`GIT_CONFIG_KEY_<n>`／
        # `GIT_CONFIG_VALUE_<n>` は `GIT_CONFIG_COUNT` が無ければ読まれない。
        self.env = {key: value for key, value in os.environ.items() if key not in GIT_LOCATION_ENV}

    def run(self, *args, check=True):
        """標準出力を返す。`check` が偽なら、終了コード 1 で `None` を返す（`--is-ancestor` など）。"""
        remaining = self.deadline - time.monotonic()
        if remaining <= 0:
            raise GitError(f"git {args[0]}: 時間の上限（{GIT_BUDGET_SECONDS}秒）を使い切った")
        try:
            result = subprocess.run(
                ["git", "-C", str(CHECKOUT_ROOT), *args],
                capture_output=True, text=True, encoding="utf-8", errors="replace",
                timeout=remaining, check=False, env=self.env,
            )
        except subprocess.TimeoutExpired:
            raise GitError(f"git {args[0]}: timeout（{GIT_BUDGET_SECONDS}秒の上限）") from None
        except OSError as error:
            raise GitError(f"git {args[0]}: 起動できない（{error}）") from None
        if result.returncode == 1 and not check:
            return None
        if result.returncode != 0:
            detail = (result.stderr or result.stdout).strip().splitlines()
            raise GitError(f"git {args[0]}: 終了コード {result.returncode}"
                           f"（{detail[0] if detail else '出力なし'}）")
        return result.stdout.strip()


def _checkout_state():
    """上の checkout の状態を `(state, head, trunk, git)` で返す。

    state は `"same"`、`"differs"`、`"worktree"` のどれか。照らせなければ `GitError`。
    """
    git = _Git()
    dirs = git.run("rev-parse", "--path-format=absolute", "--git-dir", "--git-common-dir").splitlines()
    if len(dirs) != 2:
        raise GitError("git rev-parse: git の dir を読めない")
    if Path(dirs[0]).resolve() != Path(dirs[1]).resolve():
        return "worktree", None, None, git
    head = git.run("rev-parse", "--verify", "HEAD^{commit}")
    trunk = git.run("rev-parse", "--verify", "--quiet", f"refs/remotes/{TRUNK}^{{commit}}", check=False)
    if not trunk:
        raise GitError(f"`{TRUNK}` の ref が無い（`git fetch origin` が一度も済んでいない）")
    return ("same" if head == trunk else "differs"), head, trunk, git


def _remedy(head, trunk, git):
    """上の checkout をそろえる方法の文。fast-forward で直る場合だけ command を示す。"""
    where = f"上の checkout（{CHECKOUT_ROOT}）の HEAD {head[:12]} が `{TRUNK}` {trunk[:12]} と違う。"
    why = "hook は上の checkout の版で走るので、develop で review を経た hook が効いていないことがある。"
    try:
        branch = git.run("symbolic-ref", "--quiet", "--short", "HEAD", check=False)
        behind = git.run("merge-base", "--is-ancestor", head, trunk, check=False) is not None
    except GitError as error:
        how = f"そろえ方を決められなかった（{error}）。手で戻さず、止まって PM に知らせる。"
        return where + why + how + "（#877）"
    if branch == TRUNK_BRANCH and behind:
        root = shlex.quote(str(CHECKOUT_ROOT))
        how = (f"上の checkout を進めてから再実行する（`git -C {root} merge --ff-only {TRUNK}`）。"
               "進められないときは止まって PM に知らせる。")
    else:
        state = (f"`{branch}` の branch にある" if branch and branch != TRUNK_BRANCH
                 else "detached HEAD である" if not branch
                 else f"`{TRUNK}` の祖先ではない（進んでいるか分かれている）")
        how = (f"上の checkout は {state}ので、fast-forward ではそろわない。"
               "手で戻さず、止まって PM に知らせる。")
    return where + why + how + "（#877）"


def _gh_calls(command):
    """`gh` の呼び出しを拾い、`(呼び出しがあるか, 書き込みの印, 理由に足す文)` を返す。

    書き込みの印は、書き込みと見分けた呼び出しが無ければ `False`、`command_line.UNSURE` の印のものだけなら
    `UNSURE`（止める理由を ask で示す）、それ以外は `True` である。足す文は、止める理由になる呼び出し
    （書き込みがあればそれ、無ければすべて）の印から `command_line.loose_hint` で決める。どれかが
    command の位置の呼び出しなら空、どれかが `True` の印なら `UNSURE` の文を付けない（#977）。
    """
    calls = [(command_line.skip_global_options(args, "gh"), loose)
             for args, loose in command_line.gh_calls(command)]
    if not calls:
        return False, False, ""
    writes = _write_subcommands()
    written = [loose for args, loose in calls
               if command_line.gh_misplaced_option_hides(args, writes)
               or command_line.gh_command_head(args) in writes]
    decisive = written or [loose for _, loose in calls]
    mark = (False if not all(decisive)
            else command_line.UNSURE if all(m == command_line.UNSURE for m in decisive) else True)
    write = (False if not written
             else command_line.UNSURE if all(m == command_line.UNSURE for m in written) else True)
    return True, write, command_line.loose_hint(mark)


def _fetches(command):
    """同じ command の中に、`FETCH_WORDS` の語を含む `git` の呼び出しがあるかを返す。"""
    return any(FETCH_WORDS.intersection(args) for args in command_line.invocations(command, "git"))


def _main():
    try:
        payload = hook_input.read_payload()
    except hook_input.HookInputError as error:
        hook_input.report(f"top_checkout_guard: hookの入力を読めないので止める（{error}）")
        return hook_input.BLOCK
    command = command_line.command_from(payload)
    if command is None:
        return 0
    found, write, hint = _gh_calls(command)
    if not found:
        return 0
    try:
        state, head, trunk, git = _checkout_state()
    except GitError as error:
        _decide(
            "ask",
            f"hook を走らせる上の checkout（{CHECKOUT_ROOT}）の HEAD を `{TRUNK}` と照らせない"
            f"（{error}）。照らせないまま gh を通さないので確認する（#877）。" + hint,
        )
    if state in ("same", "worktree"):
        if _fetches(command):
            _decide("ask", "同じ command の中で git の fetch（`fetch`・`pull`・`remote`・`push` の語）と gh を続けると、"
                    "この hook は fetch の前の `origin/develop` で照らすので、fetch で進んだ分を見落とす。"
                    "fetch と gh を別の Bash の呼び出しに分ける（#986）。" + hint)
        return 0
    remedy = _remedy(head, trunk, git)
    if write:
        _decide("ask" if write == command_line.UNSURE else "deny", remedy + hint)
    _decide("ask", remedy + " この gh の呼び出しは書き込みと見分けていないが、読みと書きを"
            "この hook では区別しないので確認する。" + hint)


def main():
    try:
        return _main()
    except Exception as error:
        # 例外のまま exit 1 で終わると、Claude Code は tool を止めない。`_decide` の
        # `SystemExit` は `Exception` ではないので受けない。
        hook_input.report("top_checkout_guard: 予想しない例外が出たので止める"
                          f"（{type(error).__name__}: {error}）")
        return hook_input.BLOCK


if __name__ == "__main__":
    sys.exit(main())
