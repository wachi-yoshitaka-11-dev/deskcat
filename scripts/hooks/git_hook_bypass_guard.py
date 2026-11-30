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
4. command の位置の代入（`export`／`env` の後ろを含む）で、`GIT_CONFIG_` で始まる変数の値に
   `hooksPath` が入る形（`GIT_CONFIG_PARAMETERS`、`GIT_CONFIG_COUNT`／`GIT_CONFIG_KEY_n`／
   `GIT_CONFIG_VALUE_n`）。値が `.githooks` でも止める。引数の中の文字列（`echo …`）は見ない。
5. `git config` で `core.hooksPath` を書き換える形（key の後ろに値がある形、`--unset`、`unset`、
   `set` など）。読み出し（`git config core.hooksPath`、`--get`、`get`）は通す。項目10の本文に無い形だが、目的が同じなので足した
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
import sys

import command_line
import hook_input

HOOKS_PATH_KEY = "core.hookspath"
ALLOWED_HOOKS_PATH = ".githooks"
NO_VERIFY_PREFIX = "--no-veri"
CONFIG_WRITE_FORMS = ("--unset", "--unset-all", "--replace-all", "--add", "unset", "set")
# `git commit` の短い option のうち値を取るもの。`-u` と `-S` は値を同じ語に付けるときだけ取る。
COMMIT_VALUE_LETTERS = "mFCctuS"
COMMIT_SEPARATE_VALUE_LETTERS = "mFCct"
# 後ろに代入を並べる語。`export GIT_CONFIG_KEY_0=…`、`env GIT_CONFIG_…=… git …`。
ASSIGNING_PREFIXES = frozenset({"export", "env"})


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
    （`-uno`、`-mAdd`）。値を取る文字でまとまりが終わるときは、次の語も値として飛ばす（`-m "-n"`）。
    """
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
    """`core.hooksPath` を書き換えるかを見る。

    key の後ろに値の語があるか、消す・足す形（`CONFIG_WRITE_FORMS`）があれば、書き換えと読む。
    `git config core.hooksPath` と `git config get core.hooksPath` は読み出しなので通す。
    """
    lowered = [word.lower() for word in args]
    if HOOKS_PATH_KEY not in lowered:
        return False
    if any(word in CONFIG_WRITE_FORMS for word in lowered):
        return True
    after_key = lowered[lowered.index(HOOKS_PATH_KEY) + 1:]
    return any(not word.startswith("-") for word in after_key)


def _env_hooks_path(command):
    """`GIT_CONFIG_` で始まる変数へ、hooksPath を入れる代入を返す。無ければ `None`。

    見るのは command の位置の代入（`VAR=… git …`）と、`export`／`env` の後ろの代入だけである。
    `echo GIT_CONFIG_…` のような引数の中の文字列は見ない。前の語に付いた区切り
    （`cd x;GIT_CONFIG_…`）も、`invocations` と同じく分けて見る。
    """
    for segment in command_line.segments(command):
        for text in (segment, command_line._split_glued_separators(segment)):
            at_command_position = True
            for word in command_line.tokenize(text):
                if word in command_line.SEPARATORS:
                    at_command_position = True
                    continue
                if not at_command_position:
                    continue
                if word in ASSIGNING_PREFIXES:
                    continue
                name, separator, value = word.partition("=")
                if separator and not word.startswith("-"):
                    if name.startswith("GIT_CONFIG_") and "hookspath" in value.lower():
                        return word
                    continue
                at_command_position = False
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
            _deny("`git config` で `core.hooksPath` を書き換えている。後の commit がすべて `.githooks` の"
                  "検査を飛ばしうるので止める。変える必要があるなら所有者に頼む"
                  "（`scripts/README.md`、#814 の作業リストの10。解除の手段は無い）。")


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
