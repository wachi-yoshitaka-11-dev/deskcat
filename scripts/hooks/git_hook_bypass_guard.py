#!/usr/bin/env python3
"""git の hook（`.githooks/`）を飛ばす操作を止める。

Claude Code の PreToolUse hook として、Bash の tool の command の前に走る（#814 の作業リストの10）。
`.githooks/pre-commit` と `.githooks/commit-msg` は、commit の前に公開前の検査を走らせる。
`--no-verify` などで git の hook を飛ばすと、この検査が抜ける。

止める形（どれも deny。解除の手段は置かない）：

1. `git commit` の後ろの語のどこかに、`--no-verify`（git が受ける短縮の `--no-veri` まで）か、
   `-n` を含む短い option のまとまり（`-n`、`-nm`、`-an`、`-nmfix1` など）がある形。まとまりは
   `-` 1つで始まる語とし、先頭から、値を取る文字（`m`、`F`、`C`、`c`、`t`、`u`、`S`）か英字でない
   文字の手前までを見る（`-uno`、`-mAdd` は通す）。**語の位置は見ない。**`--` の後ろでも、`-m` の
   値でも止める。そのため、本文が `-n` で始まる commit（`-m -n`、`-m "-n flag"`）と、`-n` という
   名前の path（`-- -n`）も止める（止めすぎ）。
2. `git push` の後ろの語のどこかに `--no-verify`（短縮を含む）がある形。push の `-n` は dry run なので
   止めない。
3. `git -c core.hooksPath=<値>` の値が `.githooks` でない形と、`git --config-env core.hooksPath=…`。
   `.githooks` は `scripts/README.md` が勧める形なので通す。`./.githooks` などの書き方の違いは
   止める側に倒れる。
4. `core.hooksPath` を含む `git config` のうち、`config` の直後の語が読む形（`--get`、`get`、`--list`
   など）でないもの。書き換えの形を見分けずに止める。読む形の無い読み出し
   （`git config core.hooksPath`）と、読む形の前に別の option がある読み出し
   （`git config --local --get core.hooksPath`）も止める（止めすぎ。`git config --get core.hooksPath`
   にすれば通る）。git の hook を飛ばす目的は同じなので止める（判断：TL）。

key の名前は大文字と小文字を区別しない（git と同じ）。

commit・push・config の引数がどこまでかを字句で決められなければ、deny にして書き直させる
（`command_line.doubtful_separator_reason`）。

**環境変数で hook の場所を変える形（`GIT_CONFIG_PARAMETERS`、`GIT_CONFIG_KEY_n` など）は止めない。**
字句で見分けると別の形が漏れ（command の位置、
`sudo`、`if … then`、`+=`、引用で割った値）、字句の全体を見ると commit の本文や heredoc まで
止めるので、限界とする（判断：TL）。

**止めない形（限界）**：上の環境変数、git の alias、`bash -c` などに渡した command、Write の tool で
`.git/config` を書き換えること、`(`／`)`／`&` の前後に空白が無い形（`command_line` の限界）、
Bash の tool を通らない git（Python の subprocess の中など）、`git merge`／`git rebase` などの
`--no-verify`（項目10の本文は commit と push を名指しする）、`git config --remove-section core`／
`--rename-section core …`／`remove-section`／`rename-section`（key の名前を書かずに消す・移す）、`include.path` や `GIT_CONFIG_GLOBAL`
で別の設定 file を読ませること、`git -C <別の tree> -c core.hooksPath=.githooks`（別の tree の
`.githooks` を走らせる）、値を次の語で取る git の global option のうち `command_line.GLOBAL_VALUE_OPTIONS`
に無いものの後ろの command（値を subcommand と読む。表に足したのは git 2.43.0 で確かめたものだけで、
git のすべての版の option を網羅したとは確かめていない）。この hook は、うっかり hook を飛ばすことを止めるもので、意図した回避は
前提にしない。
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
# `git commit` の短い option のうち値を取るもの。まとまりの中で、この文字より後ろは値である。
COMMIT_VALUE_LETTERS = "mFCctuS"


# この hook が引数を見る subcommand。
CHECKED_SUBCOMMANDS = ("commit", "push", "config")
_NO_VERIFY = re.compile(r"(?<![\w-])--no-verify(?![\w-])")
_SHORT_NO_VERIFY = re.compile(r"(?<![\w-])--no-veri(?:f(?:y)?)?(?![\w-])")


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


def _skips_verify(word):
    return word.startswith(NO_VERIFY_PREFIX) and "--no-verify".startswith(word.split("=", 1)[0])


def _cluster_has_n(word):
    """`-` 1つで始まる語で、値を取る文字か英字でない文字より前に `n` があるか。"""
    if not word.startswith("-") or word.startswith("--"):
        return False
    for letter in word[1:]:
        if letter == "n":
            return True
        if letter in COMMIT_VALUE_LETTERS or not ("a" <= letter.lower() <= "z"):
            return False
    return False


def _commit_skips_hooks(args):
    """後ろの語のどこかに、hook を飛ばす option があるか（位置は見ない。docstring の1）。"""
    return any(_skips_verify(word) or _cluster_has_n(word) for word in args)


def _push_skips_hooks(args):
    return any(_skips_verify(word) for word in args)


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
    """`core.hooksPath` を含む `git config` で、`config` の直後の語が読む形でないか（docstring の4）。"""
    lowered = [word.lower() for word in args]
    if HOOKS_PATH_KEY not in lowered:
        return False
    return lowered[0] not in CONFIG_READ_FORMS


def _check(command):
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
            _deny("`git config` の `core.hooksPath` を、`config` の直後に読む形（`--get`／`get`）が無いので、"
                  "書き換えとみなして止める。書き換えると、後の commit がすべて `.githooks` の検査を"
                  "飛ばしうる。読むだけなら `git config --get core.hooksPath` にする。変える必要があるなら"
                  "所有者に頼む（`scripts/README.md`、#814 の作業リストの10。解除の手段は無い）。")
    reason = (command_line.doubtful_separator_reason(command, "git", CHECKED_SUBCOMMANDS)
              or command_line.plain_command_reason(command, "git", _NO_VERIFY)
              or command_line.plain_command_reason(command, "git", _SHORT_NO_VERIFY))
    if reason:
        _deny(reason)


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
