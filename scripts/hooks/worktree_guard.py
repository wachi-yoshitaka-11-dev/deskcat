#!/usr/bin/env python3
"""未commitの変更を失うgit操作の前に、人間の判断を求める。

Claude CodeのPreToolUse hookとして、Bash tool呼び出しの前に走る。stdinからhookの
入力JSONを読み、`tool_input.command`と、必要なら`git status`だけを見る。
**破棄そのものは実行しない。**

**なぜ作るか。**`AGENTS.md`「Gitと公開」は「ユーザーの既存変更を破棄、整形、
移動しない。**`git reset --hard`と強制checkoutはこの規則で扱う**（履歴書き換えでは
なく、未commitの変更を失う操作である）。実行前にworking treeを確認する」と定めて
いるが、**強制する仕組みが無く、モデルが規則を守ることだけに依存していた**
（[#325](https://github.com/wachi-yoshitaka-11-dev/deskcat/issues/325)の候補1）。
**`.claude/settings.json`が起動するhookに、捨てる側を見るものが無かった**
（2026-09-16に`.claude/settings.json`と`scripts/hooks/`を読んで確認した）。
見ているのは、作る側（`branch_base_guard.py`）、
申告する側（`gh_metadata_guard.py`／`coderabbit_gate.py`）、主張する側
（`stop_claim_guard.py`）である。

**失った未commitの変更は戻らない。**commit済みのものはreflogから戻せるが、
未commitの変更はどこにも残らない。**この検査が守るのはその差である。**

**対象は3系統である。**`git reset --hard`／checkout系による破棄
（`git checkout`／`git switch`／`git restore`）／`git clean`。
**checkout系は強制optionだけではない。**pathを指した`git restore <path>`や
`git checkout -- <path>`、hunk単位の`-p`も、そのpathの変更を捨てる。
**強制optionが無ければ見ない、ではない。**
`git stash drop`／`git stash clear`／`git rm -f`／`git worktree remove --force`／
`git checkout-index -f`も未commitの変更を失いうるが、対象にしていない。

**working treeが汚れていなければ通す**（#325の「working treeが汚れていない場合の
扱いを決め、記録する」への決定である）。失うものが無い呼び出しまで毎回askすると、
`git checkout <branch>`のような日常の操作が止まり、**hookそのものが無視される側の
失敗になる**。

**この決定には範囲がある。**次の2つは対象にしていない。

- **clean なtreeでの`git reset --hard <ref>`が落とす未pushのcommit。**この検査が
  守るのは未commitの変更である。**commitはreflogから戻せる。**
- **`git clean`。**こちらは`-n`／`--dry-run`を除き、treeの状態を見ずにaskする。
  理由は`_is_clean_tree`のdocstringが持つ。**「常に」ではない。**消える対象を
  確かめるための`git clean -n`まで止めると、診断文が案内する手順を塞ぐ。

**判定は`ask`であり`deny`ではない。**人が明示的に頼んだ破棄と、モデルが勝手に行う
破棄は**commandの字句としては同じである。**規則が要求しているのも禁止ではなく
「実行前にworking treeを確認する」であり、askはその確認そのものである。

**判定は字句と`git status`だけで行う。**shellの意味論は再現しない。
`command_line.py`が取れない範囲（alias、`xargs`経由等）はここでも取れない。
**同じcommandに`cd`か`pushd`という語があれば、treeの状態を見ずにaskする。**
移動先も順番も、その語がcommandとして走るかも読み解かない。
**`GIT_`で始まる変数の代入の語（`GIT_…=`）があるときも、同じに扱う。**

**`git status`には`--no-optional-locks`を付ける。**素の`git status`は既定で
indexをrefreshし、`.git/index`を書く（2026-09-16実測。mtimeを変えたfileがある
状態で`git status --porcelain -uno`を実行するとindexのhashが変わり、
`--no-optional-locks`では変わらない。git 2.43.0／Linux x86_64）。
**hookはtool呼び出しのたびに走るため、書き込みとlock競合を持ち込まない。**

`DESKCAT_SKIP_WORKTREE_GUARD=1`で丸ごと無効化できる。**誤検知で作業が止まった
ときの逃げ道であり、常用するものではない。**使ったら理由をPull Request本文へ書く。
"""

import json
import os
import posixpath
import re
import subprocess
import sys
import time

import command_line

SKIP_ENV = "DESKCAT_SKIP_WORKTREE_GUARD"

# `git status`1回あたりの制限。**`.claude/settings.json`のhook timeout（30秒）より
# 十分小さく取る**（同値だと、遅い環境でhook自体が先に
# 殺され、`_check`のfail-closedなaskへ到達しないまま素通りする）。
TIMEOUT = 10

# 1回のhook呼び出し全体で`git`へ使ってよい合計時間。**1行に対象commandが複数あると
# `git status`もその数だけ走るため、1回あたりの制限だけでは足りない。**予算を使い切ったら
# 以降の`_git`は失敗として返り、`_check`のfail-closedなaskへ倒れる。
# **hook自体が殺されると、決定をstdoutへ書く前に消える。**そちらは通す側の失敗である。
TOTAL_BUDGET = 20.0

# 予算の起点。`main`が設定する。
_started = None

# 破棄しても失うものが無いpath。**生成物だけを入れる。**
# `pages/assets-manifest.json`は`scripts/prepare_pages.py`が書き換える生成物であり、
# `deskcat-preflight` skillが「`git status`が汚れていたら`git restore`」と
# 指示している経路そのものである。**この経路を止めると、push前の手順が回らない。**
# **広げない。**ここへ入れた分だけ、この検査は効かなくなる。
# pathを取らない形（`git reset --hard`）では効かず、このfileだけが汚れていてもaskになる。
GENERATED_PATHS = ("pages/assets-manifest.json",)

# 作業treeを上書きする強制option。`git switch`の`--force`は`--discard-changes`の
# 別名である。**`-C`（`--force-create`）は入れない。**branchを作り直すoptionであり、
# 作業treeを捨てない。
FORCE_LONG_OPTIONS = ("--force", "--discard-changes")
FORCE_SHORT_LETTER = "f"

# hunk単位で捨てるmode。pathを伴わない`git checkout -p`は作業tree全体が対象になる。
PATCH_LONG_OPTION = "--patch"
PATCH_SHORT_LETTER = "p"

# 値を伴うoption。**値をpathspecとして読まないために要る。**
# `git checkout -b pages`の`pages`をpathspecと読むと、`pages/`が汚れている限り
# branch作成が毎回askになる（誤検知）。
VALUE_OPTIONS = {
    "checkout": (
        "-b", "-B", "--orphan", "-t", "--track", "--conflict",
        "--pathspec-from-file",
    ),
    "restore": ("-s", "--source", "--conflict", "--pathspec-from-file"),
}

# branchを作って移る`git checkout`の短いoption。
BRANCH_LETTERS = ("b", "B")
# branchを作るときも作業treeのfileを書き換える`git checkout`のoption（`-m`・`--merge`・`--conflict`・
# `--force`）。gitは長いoptionを略しても受け、`--m`・`--c`・`--f`で始まるのはこの3つだけである
# （git 2.43.0の`git checkout -h`）。
MERGE_LETTER = "m"
REWRITING_LONG_PREFIXES = ("--m", "--c", "--f")
# `&`か置換の字がある語。別のcommandの引数が混ざりうる。`2>&1`と`&>file`の形の語だけは除く。
OTHER_COMMAND = re.compile(r"(?!(?:\d*[<>]&[\d-]+|&>>?[^&(`]*)\Z).*[&(`]", re.DOTALL)

# pathspecをfileから読むoption。**中身はhookから読めない。**
# 対象が分からないため、作業tree全体を見る側へ倒す。
PATHSPEC_FROM_FILE = "--pathspec-from-file"

# helpの表示だけを求める呼び出し。**何も捨てない。**既存hookと同じ扱いに揃える。
# **位置は見ない。**引数のどこかに`-h`という語があれば検査ごと飛ばす
# （**字句だけで値と区別する手立てが無い。**）
HELP_OPTIONS = ("--help", "-h")

# `GIT_`で始まる変数の代入の語。どの変数か、どのgitに掛かるかは見ない。
GIT_VARIABLE = re.compile(r"(?<!\w)GIT_\w+\+?=")

# `_plan`が見るsubcommand。
CHECKED_SUBCOMMANDS = ("reset", "clean", "switch", "checkout", "restore")

# 作業tree全体を対象にすることを表す。pathspecの空listと区別する。
WHOLE_TREE = ()


def _ask(reason, decision="ask"):
    """PreToolUse hookとして、人間へ許可を求めて終了する。

    **破棄は`deny`にしない。**理由はmodule docstringが持つ。`deny`を渡すのは、
    引数を字句で決められず、書き直させるときだけである（#977）。
    """
    json.dump(
        {
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": decision,
                "permissionDecisionReason": reason,
            }
        },
        sys.stdout,
    )
    sys.stdout.write("\n")
    raise SystemExit(0)


def _remaining_budget():
    """`TOTAL_BUDGET`の残りを返す。起点が無い場合は1回分の制限を返す。"""
    if _started is None:
        return TIMEOUT
    return TOTAL_BUDGET - (time.monotonic() - _started)


def _git(args):
    """gitを実行し`(成否, 出力)`を返す。失敗と例外を区別せず`False`にまとめる。

    **1回あたりの制限と、呼び出し全体の予算の小さい方を使う。**予算が尽きていれば
    実行せずに失敗を返す。**呼び出し側はそれを「確認できなかった」askにする。**
    """
    remaining = _remaining_budget()
    if remaining <= 0:
        return False, ""
    try:
        result = subprocess.run(
            ["git"] + list(args), capture_output=True, text=True,
            encoding="utf-8", errors="replace",
            timeout=min(TIMEOUT, remaining), check=False,
        )
    except (OSError, subprocess.TimeoutExpired):
        return False, ""
    if result.returncode != 0:
        return False, ""
    return True, result.stdout


def _has_long_option(args, names):
    """`--force`のような長いoptionが在るかを見る。`--opt=value`の形も拾う。"""
    for arg in args:
        if arg in names:
            return True
        if "=" in arg and arg.split("=", 1)[0] in names:
            return True
    return False


def _has_short_letter(args, letter):
    """`-f`／`-fd`のように束ねた短いoptionへ、その文字が在るかを見る。

    **`--`で始まる語は見ない。**`--force-create`の`f`を短いoptionと読むと、
    branchを作り直すだけの呼び出しを破棄として扱う。
    """
    for arg in args:
        if arg.startswith("--") or not arg.startswith("-") or arg == "-":
            continue
        if letter in arg[1:]:
            return True
    return False


def _is_forced(args):
    """作業treeを上書きする強制optionが在るかを見る。"""
    return (
        _has_long_option(args, FORCE_LONG_OPTIONS)
        or _has_short_letter(args, FORCE_SHORT_LETTER)
    )


def _pathspecs(args, subcommand):
    """呼び出しの引数から、pathspecになりうる語を取り出す。

    **`--`が在る場合はその後ろだけを見る。**gitと同じ区切りであり、前にある語は
    revisionである（`git checkout HEAD -- path`）。

    **`--`が無い場合は、optionでもoptionの値でもない語をすべて候補にする。**
    `git checkout main`の`main`はbranch名でありpathspecではないが、**字句だけでは
    区別できない。**区別は`git status`へ渡して行う。存在しないpathを渡した
    `git status`は何も出力しないため、branch名は結果として落ちる
    （2026-09-16実測。`git status --porcelain -uno -- <branch名>`は空、exit 0。
    git 2.43.0／python3 3.11.15／Linux x86_64）。

    **逆向きの誤検知は残る。**汚れたdirectoryと同名のbranchへ移動する
    `git checkout pages`はaskになる。**字句では区別できない。**
    `git checkout -b pages`の側は`VALUE_OPTIONS`で落としてあるが、
    位置引数として書かれた同名のbranchは落とせない。
    """
    if "--" in args:
        return [arg for arg in args[args.index("--") + 1:] if arg]
    value_options = VALUE_OPTIONS.get(subcommand, ())
    found = []
    skip_next = False
    for arg in args:
        if skip_next:
            skip_next = False
            continue
        if arg in value_options:
            skip_next = True
            continue
        if arg.startswith("-"):
            continue
        found.append(arg)
    return found


def _is_generated(path):
    """生成物として除外してよいpathかを見る。`./`を付けた書き方も同じに扱う。

    **`GENERATED_PATHS`はrepository root相対である。**pathspecはgitがcwd相対で
    解決するため、**sub directoryで走ると除外は効かない**（`pages/`の中で
    `git restore assets-manifest.json`と書いた形）。効かない側へ倒れるだけであり、
    余分に止まる。**広い側へ倒さないために、前方一致ではなく完全一致で見る。**
    """
    normalized = posixpath.normpath(path)
    return normalized in GENERATED_PATHS


def _is_staged_only(args):
    """`git restore`がindexだけを戻す形かを見る。

    **短縮形も同じに扱う。**`-S`は`--staged`、`-W`は`--worktree`の短縮形である。
    長い形だけを見ていた版では、`git restore --staged <path>`は通るのに
    `git restore -S <path>`がaskになっていた（2026-09-17実測）。
    **安全側へ倒れる誤りだったが、同じ意味の2つの書き方で向きが違うのは、
    docstringが扱った顔をしている範囲の中の食い違いである。**

    **大文字と小文字を取り違えない。**`-s`は`--source`（値を取る）であり、
    `-S`とは別のoptionである。`_has_short_letter`は文字をそのまま見るため区別できる。
    """
    staged = _has_long_option(args, ("--staged",)) or _has_short_letter(args, "S")
    worktree = (
        _has_long_option(args, ("--worktree",)) or _has_short_letter(args, "W")
    )
    return staged and not worktree


def _plan(subcommand, args):
    """この呼び出しが失いうる範囲を返す。失うものが無ければ`None`。

    返すのは`(commandの形, pathspecの並び)`である。pathspecが`WHOLE_TREE`
    （空）なら作業tree全体を見る。
    """
    if subcommand == "reset":
        if _has_long_option(args, ("--hard",)):
            return "git reset --hard", WHOLE_TREE
        # `--soft`／`--mixed`／`--merge`／`--keep`は対象外である。
        # **`--merge`と`--keep`は、衝突する未commitの変更があると中止する。**
        return None
    if subcommand == "clean":
        if _has_long_option(args, ("--dry-run",)) or _has_short_letter(args, "n"):
            return None
        return "git clean", WHOLE_TREE
    if subcommand == "switch":
        # `git switch`はpathspecを取らない。**強制optionだけが作業treeを捨てる。**
        if _is_forced(args):
            return "git switch --discard-changes", WHOLE_TREE
        return None
    if subcommand in ("checkout", "restore"):
        if subcommand == "restore" and _is_staged_only(args):
            # index だけを戻す。**作業treeのfileは書き換わらない。**
            return None
        if _is_forced(args) \
                or _has_long_option(args, (PATCH_LONG_OPTION,)) \
                or _has_short_letter(args, PATCH_SHORT_LETTER) \
                or _has_long_option(args, (PATHSPEC_FROM_FILE,)):
            return f"git {subcommand}", WHOLE_TREE
        if subcommand == "checkout" and "--" not in args \
                and any(_has_short_letter(args, letter) for letter in BRANCH_LETTERS) \
                and not _has_short_letter(args, MERGE_LETTER) \
                and not any(arg.startswith(REWRITING_LONG_PREFIXES) or OTHER_COMMAND.match(arg) for arg in args):
            # branchを作る形はpathを取らない（gitが拒否する）。
            return None
        paths = _pathspecs(args, subcommand)
        if paths:
            return f"git {subcommand} <path>", paths
        return None
    return None


def _is_clean_tree(prefix, paths):
    """指定範囲に未commitの変更が無いかを`git status`で見る。

    返すのは`(判定できたか, 変更行の並び)`である。

    **`--untracked-files=no`を付ける。**追跡していないfileは`git reset --hard`でも
    `git checkout -- <path>`でも消えない。数えると、捨てないものを理由にaskする
    ことになる。

    **逆に、staged済みで作業treeがindexと一致する変更は数えている。**
    `git status --porcelain -uno`は`M `として出すが、`git checkout -- <path>`は
    indexから戻すため**この変更を失わない**（2026-09-16実測。git 2.43.0）。
    **区別せずaskする。過剰に止める側である。**`git reset --hard`は同じ変更を
    失うため、字句で分かれる両者を`git status`の出力側で分けると、失う側を
    取り落とす。**`git clean`は別の理由でこの関数を通らない**（`-n`／`--dry-run`
    以外は`_plan`が`WHOLE_TREE`を返し、呼び出し側が状態を見ずにaskする）。
    **`git clean -x`は無視fileも消すが、`git status --porcelain`は`--ignored`が
    無い限り無視fileを出さない。**「汚れていない」を確かめられない対象で、
    確かめた顔をしない。

    **`prefix`は、検査対象のcommandでsubcommandより前にあったglobal optionである。**
    `git -C other reset --hard`が見るのはhookのcwdではない。**同じ`-C`を付けずに
    数えると、別のrepositoryのtreeを見て「汚れていない」と読む。**
    **渡すのは`-C`だけである。**ほかのglobal optionが付いた形は確かめられないので、
    `_check`が先にaskする。

    **pathspecはhookのcwdからの相対で解決される。**commandの中で移動する形は、
    `_check`が先にaskする。
    """
    arguments = list(prefix) + [
        "--no-optional-locks", "status", "--porcelain", "--untracked-files=no",
    ]
    if paths:
        arguments.append("--")
        arguments.extend(paths)
    ok, output = _git(arguments)
    if not ok:
        return False, []
    return True, [line for line in output.splitlines() if line.strip()]


def _reason(form, changes):
    """askの理由文を組み立てる。**件数は数えたものをそのまま書く。**"""
    listed = ", ".join(line.strip() for line in changes[:5])
    if len(changes) > 5:
        listed += f", ほか{len(changes) - 5}件"
    return (
        f"`{form}`は未commitの変更を捨てる。"
        f" 対象範囲に未commitの変更が{len(changes)}件ある（{listed}）。"
        " 失った未commitの変更は戻らない（commitはreflogから戻せるが、"
        "未commitの変更はどこにも残らない）。"
        " 捨ててよいかを確かめる。残すなら先にcommitまたはstashする。"
        f" 誤検知で頻発する場合は{SKIP_ENV}=1で無効化し、理由を残す。"
    )


def _check(prefix, subcommand, args, moved, assigned):
    plan = _plan(subcommand, args)
    if plan is None:
        return
    form, paths = plan
    if subcommand == "clean":
        # **treeの状態を見ない。**理由は`_is_clean_tree`のdocstringが持つ。
        _ask(
            "`git clean`は追跡していないfileを消す。"
            " `-x`を付けると無視fileも消える。"
            " **`git status`では消える対象を数え切れないため、この検査は"
            "作業treeの状態を見ていない。**消してよいかを`git clean -n`で"
            "確かめてから実行する。"
            f" 誤検知で頻発する場合は{SKIP_ENV}=1で無効化し、理由を残す。"
        )
    if moved:
        _ask(
            f"`{form}`は未commitの変更を捨てうるが、同じcommandに`cd`か`pushd`があり、"
            "移った先の作業treeは確かめていない。"
            " 捨ててよいかを人が確かめる。移動せずに`git -C <path>`で書けば、"
            "その作業treeの状態を見て判定する。branchを移るだけなら`git switch`を使う。"
        )
    # `-C`は値を取るので、`-C`だけなら1つおきの語がすべて`-C`になる。
    if assigned or any(word != "-C" for word in prefix[::2]):
        _ask(
            f"`{form}`は未commitの変更を捨てうるが、同じcommandに`-C`のほかのglobal optionか"
            "`GIT_`で始まる変数の代入があり、作業treeの状態は確かめていない。"
            " 捨ててよいかを人が確かめる。それを外し、別の作業treeを指すなら`git -C <path>`で書けば、"
            "作業treeの状態を見て判定する。"
        )
    targets = [path for path in paths if not _is_generated(path)]
    if paths and not targets:
        # 生成物だけが対象である。**失うものが無い。**
        return
    determined, changes = _is_clean_tree(prefix, targets)
    if not determined:
        _ask(
            f"`{form}`は未commitの変更を捨てるが、"
            "作業treeの状態を確認できなかった（`git status`が実行できない）。"
            " 捨ててよいかを人が確かめる。"
            f" 誤検知で頻発する場合は{SKIP_ENV}=1で無効化し、理由を残す。"
        )
    if changes:
        _ask(_reason(form, changes))


def main():
    global _started
    _started = time.monotonic()
    if os.environ.get(SKIP_ENV) == "1":
        return 0
    try:
        payload = json.load(sys.stdin)
    except (json.JSONDecodeError, UnicodeDecodeError):
        return 0
    command = command_line.command_from(payload)
    if command is None:
        return 0
    # 引数がどこまでかを字句で決められなければ、treeの状態を見る前に止めて書き直させる（#977）。
    reason = command_line.doubtful_separator_reason(command, "git", CHECKED_SUBCOMMANDS)
    if reason:
        _ask(reason, "deny")
    moved = command_line.changes_directory(command)
    assigned = GIT_VARIABLE.search(command) is not None
    for args in command_line.invocations(command, "git"):
        remaining = command_line.skip_global_options(args, "git")
        if not remaining:
            continue
        if any(option in remaining for option in HELP_OPTIONS):
            continue
        # 読み飛ばしたglobal option（`git -C <path>`）は、状態を見るときにも要る。
        prefix = args[:len(args) - len(remaining)]
        # 閉じ括弧が最後の語に付いた形（`(cd x && git reset --hard)`）は、外した形でも見る。
        for words in (remaining, remaining[:-1] + [remaining[-1].rstrip(")")]):
            _check(prefix, words[0], words[1:], moved, assigned)
    return 0


if __name__ == "__main__":
    sys.exit(main())
