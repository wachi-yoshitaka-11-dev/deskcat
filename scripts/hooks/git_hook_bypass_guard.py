#!/usr/bin/env python3
"""git の hook（`.githooks/`）を飛ばす操作を止める。

Claude Code の PreToolUse hook として、Bash の tool の command の前に走る（#814 の作業リストの10）。
`.githooks/pre-commit` と `.githooks/commit-msg` は、commit の前に公開前の検査を走らせる。
2026-11-28 に、AI が使い捨ての worktree での試しの commit に `--no-verify` を付け、git の hook を
飛ばした。止める hook は無かった。

止める形（どれも deny。解除の手段は置かない）：

1. `git commit` の `--no-verify` と、`-n` を含む短い option（`-n`、`-nm` など）。
2. `git push --no-verify`。push の `-n` は dry run なので止めない。
3. `git -c core.hooksPath=<値>` の値が `.githooks` でない形と、`git --config-env core.hooksPath=…`。
   `.githooks` は `scripts/README.md` が勧める形なので通す。`./.githooks` などの書き方の違いは
   止める側に倒れる。
4. `GIT_CONFIG_` で始まる変数への代入で、値に `hooksPath` が入る形（`GIT_CONFIG_PARAMETERS`、
   `GIT_CONFIG_KEY_n` など）。command の文字列の全体から字句で探すので、`echo` や `grep` の
   引数の中の同じ文字列でも止める（止めすぎ）。値が `.githooks` でも止める。
5. `core.hooksPath` を含む `git config` のうち、読む形（`--get`、`get` など）が key より前に無いもの。
   書き換えの形を1つずつ見分けずに止める。読む形の無い読み出し（`git config core.hooksPath`）も
   止める（止めすぎ。`--get` を付ければ通る）。項目10の本文に無い形だが、目的が同じなので足した
   （判断：TL）。

`--no-verify` は、git が受ける短縮（`--no-veri` まで）も止める。key の名前は大文字と小文字を
区別しない（git と同じ）。

**止めない形（限界）**：git の alias、`bash -c` などに渡した command、Write の tool で
`.git/config` を書き換えること、`(`／`)`／`&` の前後に空白が無い形（`command_line` の限界）、
Bash の tool を通らない git（Python の subprocess の中など）、`git merge`／`git rebase` などの
`--no-verify`（項目10の本文は commit と push を名指しする）、`git config --remove-section core`、
`include.path` や `GIT_CONFIG_GLOBAL` で別の設定 file を読ませること、`git -C <別の tree> -c
core.hooksPath=.githooks`（別の tree の `.githooks` を走らせる）。この hook は、うっかり hook を
飛ばすことを止めるもので、意図した回避は前提にしない。
"""

import json
import re
import sys

import command_line
import hook_input

HOOKS_PATH_KEY = "core.hookspath"
ALLOWED_HOOKS_PATH = ".githooks"
NO_VERIFY_PREFIX = "--no-veri"
CONFIG_READ_FORMS = ("--get", "--get-all", "--get-regexp", "--get-urlmatch", "--list", "-l", "get", "list")
ENV_ASSIGNMENT_RE = re.compile(r"GIT_CONFIG_[A-Za-z0-9_]*=(?:\"[^\"]*\"|'[^']*'|\S*)")
# `git commit` の短い option のうち値を取るもの。`-u` と `-S` は値を同じ語に付けるときだけ取る。
COMMIT_VALUE_LETTERS = "mFCctuS"
COMMIT_SEPARATE_VALUE_LETTERS = "mFCct"



def _deny(reason):
    json.dump(
        {
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": reason,
            }
        },
        sys.stdout,
        ensure_ascii=False,
    )
    sys.stdout.write("\n")
    raise SystemExit(0)


def _options(args):
    """subcommand の後ろの語のうち、`--` より前のものを返す。"""
    if "--" in args:
        return args[: args.index("--")]
    return args


def _skips_verify(token):
    return token.startswith(NO_VERIFY_PREFIX) and "--no-verify".startswith(token.split("=", 1)[0])


def _commit_skips_hooks(args):
    """`--no-verify` か、短い option のまとまりの中の `-n` があるかを見る。

    まとまりは、値を取る文字（`COMMIT_VALUE_LETTERS`）の手前までを見る。その文字より後ろは値である
    （`-uno`、`-mAdd`）。値を取る文字でまとまりが終わるときは、次の語も値として飛ばす（`-m "-n flag"`）。

    **語がちょうど `-n` か `--no-verify` なら、位置を見ずに止める。**`--` の後ろでも、値の位置でも
    止める。`-m -- -n` は、`--` を `-m` の値として読ませて `-n` を通す形だった（2巡目のレビュー）。
    そのため、本文がちょうど `-n` の commit（`-m -n`）と、`-n` という名前の path（`-- -n`）も止める
    （止めすぎ）。
    """
    if any(word in ("-n", "--no-verify") for word in args):
        return True
    options = _options(args)
    index = 0
    while index < len(options):
        word = options[index]
        index += 1
        if _skips_verify(word):
            return True
        if not word.startswith("-") or word.startswith("--"):
            continue
        for position, letter in enumerate(word[1:], start=1):
            if letter == "n":
                return True
            if letter in COMMIT_VALUE_LETTERS:
                if position == len(word) - 1 and letter in COMMIT_SEPARATE_VALUE_LETTERS:
                    index += 1
                break
    return False


def _push_skips_hooks(args):
    return any(_skips_verify(token) for token in _options(args))


def _global_hooks_path(prefix):
    """global option の並びのうち、hook の場所を変えるものを返す。無ければ `None`。"""
    index = 0
    while index < len(prefix):
        word = prefix[index]
        if word == "-c" and index + 1 < len(prefix):
            key, _, value = prefix[index + 1].partition("=")
            if key.lower() == HOOKS_PATH_KEY and value != ALLOWED_HOOKS_PATH:
                return f"-c {prefix[index + 1]}"
            index += 2
            continue
        if word == "--config-env" and index + 1 < len(prefix):
            if prefix[index + 1].partition("=")[0].lower() == HOOKS_PATH_KEY:
                return f"--config-env {prefix[index + 1]}"
            index += 2
            continue
        if word.startswith("--config-env="):
            if word.split("=", 2)[1].lower() == HOOKS_PATH_KEY:
                return word
        index += 1
    return None


def _config_writes_hooks_path(args):
    """`core.hooksPath` を含む `git config` を、読み出しと分かるもの以外は書き換えと読む。

    読み出しと見るのは、読む形（`CONFIG_READ_FORMS`）が key より前にあるときだけである
    （`git config --get core.hooksPath`、`git config get core.hooksPath`）。それ以外は止める側に倒す。
    `git config core.hooksPath`（読む形の無い読み出し）も止める。`--get` を付ければ通る。
    """
    lowered = [word.lower() for word in args]
    if HOOKS_PATH_KEY not in lowered:
        return False
    before_key = lowered[: lowered.index(HOOKS_PATH_KEY)]
    return not any(word in CONFIG_READ_FORMS for word in before_key)


def _env_hooks_path(command):
    """`GIT_CONFIG_` で始まる変数へ、hooksPath を入れる代入を返す。無ければ `None`。

    **command の文字列の全体から字句で探す。**代入が command の位置にあるかは見ない。
    `sudo`、`declare -x`、`if …; then export …` などの書き方を1つずつ追うと、レビューの巡ごとに
    別の形が漏れたためである（#814 の作業リストの10の2巡目）。そのため、`echo` や `grep` の引数の中の
    同じ文字列でも止める（止めすぎ）。
    """
    for match in ENV_ASSIGNMENT_RE.finditer(command):
        if "hookspath" in match.group(0).lower():
            return match.group(0)
    return None


def _check(command):
    assignment = _env_hooks_path(command)
    if assignment is not None:
        _deny(f"環境変数で git の hook の場所を変えている（`{assignment}`）。値によっては `.githooks` の"
              "検査を飛ばすので、値を見ずに止める（#814 の作業リストの10。解除の手段は無い）。"
              "使うなら `git -c core.hooksPath=.githooks …` にする。")
    for args in command_line.invocations(command, "git"):
        rest = command_line.skip_global_options(args, "git")
        prefix = args[: len(args) - len(rest)]
        changed = _global_hooks_path(prefix)
        if changed is not None:
            _deny(f"`git {changed}` で hook の場所を変えている。`.githooks` 以外を指すと検査を飛ばす。"
                  "使うなら `-c core.hooksPath=.githooks` にする（#814 の作業リストの10。解除の手段は無い）。")
        if not rest:
            continue
        subcommand, options = rest[0], rest[1:]
        if subcommand == "commit" and _commit_skips_hooks(options):
            _deny("`git commit` の `--no-verify`／`-n` は、`.githooks` の公開前の検査を飛ばすので止める。"
                  "外して commit する。検査に止められたら、理由を直す（#814 の作業リストの10。解除の手段は無い）。")
        if subcommand == "push" and _push_skips_hooks(options):
            _deny("`git push --no-verify` は git の hook を飛ばすので止める。外して push する"
                  "（#814 の作業リストの10。解除の手段は無い）。")
        if subcommand == "config" and _config_writes_hooks_path(options):
            _deny("`git config` の `core.hooksPath` を、key より前に読む形（`--get`／`get`）が無いので、"
                  "書き換えとみなして止める。書き換えると、後の commit がすべて `.githooks` の検査を"
                  "飛ばしうる。読むだけなら `git config --get core.hooksPath` にする。変える必要があるなら"
                  "所有者に頼む（`scripts/README.md`、#814 の作業リストの10。解除の手段は無い）。")


def main():
    try:
        payload = hook_input.read_payload()
    except hook_input.HookInputError as error:
        hook_input.report(f"git_hook_bypass_guard: hook の入力を読めないので止める（{error}）")
        return hook_input.BLOCK
    command = command_line.command_from(payload)
    if command is None:
        return 0
    try:
        _check(command)
    except Exception as error:
        # exit 1 では Claude Code は tool を止めない。予想しない例外でも止める側に倒す。
        # `_deny` の `SystemExit` は `Exception` ではないので受けない。
        hook_input.report("git_hook_bypass_guard: 検査の途中で予想しない例外が出たので止める"
                          f"（{type(error).__name__}: {error}）")
        return hook_input.BLOCK
    return 0


if __name__ == "__main__":
    sys.exit(main())
