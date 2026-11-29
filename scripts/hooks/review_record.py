#!/usr/bin/env python3
"""`/code-review` の実行を手元の log に残し、log への書き込みを止める hook（#814 の作業リストの9）。

登録は `.claude/settings.json` の PreToolUse と PostToolUse である。役目は2つある。

1. **記録する。**Skill の前と後の hook のうち、`agent_id` を持つもの（subagent の中の実行）で、
   skill が `code-review` のものだけを記録する。
   - 前の hook：引数から範囲 `A..B` を1つだけ取り、A と B を 40 桁の SHA に直し、
     A が B の祖先であることを確かめて、`started` の行を書く。範囲が無い、2つ以上ある、
     SHA に直せない、A が B の祖先でない、のどれでも記録しない。**範囲を使えないことでは、
     実行を止めない。**Skill の呼び出しを止めるのは、下の「数えられない実行は、前の hook で
     止める」（#828）の場合だけである（log を守る役目2は、別に Write や Bash を止める）。
     記録しない理由は stderr に出し、exit 1 で終える（黙って落とさない）。
   - 後の hook：`completed` の行に、完了の状態（`success`、`report`、`status`）を書く。
     `report` は、報告が指摘の一覧の形だったか（`review_coverage.is_findings_report`）。
   - 前と後は `tool_use_id` で組にする。判定は `scripts/review_coverage.py` が持つ。
   main の文脈での実行（`agent_id` が無い）は記録しない。2026-11-28 の実験で、
   main の文脈の Skill の後の hook には結果が届かず、レビューが終わったかを知る手段が無かった。
   - **数えられない実行は、前の hook で止める**（#828）。ターミナルの対話のセッション
     （`CLAUDE_CODE_ENTRYPOINT` が `cli`）では、`context: fork` の skill は既定で background で走る。
     そのとき Skill の結果はレビューの報告ではなく起動の知らせになり、`report` が偽になる。
     `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` で起動したセッションでは待つ形で走り、数えられる。
     そのため、`cli` でこの env が `1` でないときは、記録と同じ規則（`parse_arg_range`）で範囲を
     取れる subagent の中の `code-review` を deny する。この script の中では git を呼ぶ前に見る（時間切れで止め損ねない。
     `.claude/settings.json` の起動の command は、`CLAUDE_PROJECT_DIR` が無いときだけ git で root を探す）。
     範囲が commit に直せるかは見ない（git が要る）。直せない範囲も止め、env を付けて起動し直した後に、
     今までどおり「記録しない」理由が stderr に出る。範囲を取れない実行（PR 番号での実行、`...`、
     先頭が `..` の path など）は、もともと記録に数えないので止めない。途中に `..` を含む path
     （`scripts/../X`）は、ref の名前（`origin/develop..HEAD`）と見分けられず、範囲として取るので止める。
     レビューを走らせても記録に残らず、merge の前の検査で初めて気付くのを防ぐ。数えられない実行を
     止めるだけなので、検査は緩まない。`cli` 以外（desktop の Code tab など）は止めない（`-p` は下の限界）。
     ほかの entrypoint（VS Code など）で background で走るかは確かめていない。
     - env の値は `1` だけを「background を止めた」と見る。文書（skills.md）は `1` に設定したときと
       書いている。`true` などを受け付けて、Claude Code がそれを on と読まなければ、background で
       走って記録が黙って落ちる。`1` 以外は止める側（止めすぎ）に倒す。
     - subagent の種類（fork か、前で走る agent か）は見ない。文書（sub-agents.md、skills.md）では、
       `context: fork` の skill は fork mode の有無によらず skill の規則に従い、既定で background に
       回る。待つのは、文書では `-p`、Agent SDK、workflow の agent、この env が `1` のときなどである。
       desktop の Code tab が待つことは、実際のセッションで確かめた（2026-11-29）。`-p` の
       entrypoint の値と、待つかどうかは確かめていない。background で走ることを実際に確かめたのは、
       ターミナルの fork の中の1件（2026-11-29）だけである。
     - **限界：**判定は hook の process が受け継いだ `CLAUDE_CODE_ENTRYPOINT` を信じる。すでに値が
       ある shell から `claude` を起動したとき、Claude Code がその値を書き換えるかは確かめていない。
       書き換えなければ、どちらの向きにも外れうる。`cli` でない値を受け継げば、background で走るのに
       止めず、記録から落ちる（merge の前の検査で止まる）。ターミナルのセッションの中から起動した
       `claude -p` が `cli` を受け継げば、待つ形で走るのに止める（目に見えて止まり、env を付ければ
       通る）。
2. **log を守る。**log の path への Write／Edit／MultiEdit／NotebookEdit と、log の file 名を
   含む Bash／PowerShell を拒否する。log を書くのはこの hook だけである。

**限界：**この hook は、fork が範囲の全部を実際に読んだかまでは確かめない。
**止めるのはうっかりの書き込みで、意図的な偽りは前提にしない。**shell の command に log の名前が
そのまま書かれたものだけを止める。名前を組み立てる script を走らせる、この hook に偽の入力を
流す、のどちらでも記録を偽れる（起動の形の列挙では抜けが尽きないので、hook の名前では止めない）。
log は改ざんを防ぐものではなく、レビューの実行を残すための記録である。
hook の入力を読めないとき、git が使えないときは、何も記録せず、何も止めない
（記録が無ければ merge の前の検査で止まるので、記録の側で止める必要が無い）。
**ただし黙らない。**失敗を stderr に出し、exit 1（`hook_input.NOTICE`）で終える。
exit 1 は、Claude Code では tool を止めないエラーとして扱われ、その stderr がモデルへ届くとは
限らない。人が画面で見る前提で書く（モデルに確実に知らせる手段ではない）。
入力は `hook_input.read_payload` で UTF-8 として読む。既定の文字コード（Windows の cp932）で
読んでいたとき、ASCII でない報告の本文を読めず、完了の記録を黙って落としていた（2026-11-28）。
"""

import datetime
import json
import os
import subprocess
import sys
from pathlib import Path

import hook_input

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import review_coverage  # noqa: E402

SKILL_NAME = "code-review"
# background で走ることを確かめた entrypoint（#828）。ここに無いものは止めない（確かめていない）。
BACKGROUND_ENTRYPOINTS = ("cli",)
FOREGROUND_ENV = "CLAUDE_CODE_DISABLE_BACKGROUND_TASKS"
WRITE_TOOLS = ("Write", "Edit", "MultiEdit", "NotebookEdit")
SHELL_TOOLS = ("Bash", "PowerShell")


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
    )
    sys.stdout.write("\n")
    raise SystemExit(0)


def _is_review_skill(tool_input):
    name = tool_input.get("skill") if isinstance(tool_input, dict) else None
    return isinstance(name, str) and (name == SKILL_NAME or name.endswith(":" + SKILL_NAME))


def _runs_in_background(environ=None):
    """このセッションで、subagent の中の `code-review` が background で走るか（#828）。"""
    environ = os.environ if environ is None else environ
    return (environ.get("CLAUDE_CODE_ENTRYPOINT") in BACKGROUND_ENTRYPOINTS
            and environ.get(FOREGROUND_ENV) != "1")


def _names_a_range(args):
    """記録するつもりの実行か。記録と同じ規則（`review_coverage.parse_arg_range`）で、git を呼ばずに見る。

    範囲の字句をちょうど1つ取れるときだけ真にする。`...`（3点）、先頭が `..` の path、範囲が
    2つ以上ある、の引数は、記録の側でも範囲として読まないので偽にする（止めない）。
    """
    return review_coverage.parse_arg_range(args) is not None


def _append(path, record):
    path.parent.mkdir(parents=True, exist_ok=True)
    # 1行を1回の write で追記する。書けた長さが足りなければ例外にする（main が分類して出す）。
    # 並行する hook の行が混ざらないことは保証しない（Windows の O_APPEND は不可分でない）。
    # 混ざった行は JSON として読めないので、`review_coverage.read_log` が飛ばし、証拠に数えない。
    # 行の頭にも改行を置く。前の書き込みが途中で切れていても、その断片をこの行の頭で閉じ、
    # この記録まで壊さない（空の行は `read_log` が飛ばす）。
    data = ("\n" + json.dumps(record, ensure_ascii=False) + "\n").encode("utf-8")
    descriptor = os.open(path, os.O_WRONLY | os.O_APPEND | os.O_CREAT | getattr(os, "O_BINARY", 0),
                         0o644)
    try:
        written = os.write(descriptor, data)
    finally:
        os.close(descriptor)
    if written != len(data):
        raise OSError(f"log に {len(data)} byte のうち {written} byte しか書けなかった")


def _now():
    return datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")


def _record(payload, event):
    tool_input = payload.get("tool_input")
    if not _is_review_skill(tool_input):
        return
    agent_id = payload.get("agent_id")
    tool_use_id = payload.get("tool_use_id")
    if not isinstance(agent_id, str) or not agent_id:
        return
    if not isinstance(tool_use_id, str) or not tool_use_id:
        return
    if event == "PreToolUse" and _runs_in_background() and _names_a_range(tool_input.get("args")):
        # git を呼ぶ前に見る。git が遅くて hook が時間切れになっても、止め損ねない。記録と同じ
        # 規則で範囲を取れる実行は、範囲が commit に直せるかを確かめる前に止める。範囲を取れない
        # 実行（PR 番号での実行、`...` など）は、もともと記録に数えないので止めない。
        _deny(
            "このセッションでは、subagent の中の `/code-review` が background で走る。Skill の結果が"
            " レビューの報告ではなく起動の知らせになるので、記録に数えられない（#828）。"
            f"`{FOREGROUND_ENV}=1` を付けて起動したセッション（または desktop の Code tab の"
            "セッション）で走らせる。"
        )
    cwd = payload.get("cwd") or None
    path = review_coverage.log_path(cwd)
    if path is None:
        return
    base = {"tool_use_id": tool_use_id, "agent_id": agent_id, "at": _now()}
    if event == "PreToolUse":
        # 範囲を使えないときは記録しないが、黙らない。`ValueError` にして、main が stderr に
        # 理由を出す（実行は止めない。stderr は人が画面で見るもので、モデルへ届くとは限らない）。
        # 黙って落とすと、merge の前の検査で止まるまで、人も気付けない。
        args = tool_input.get("args")
        pair = review_coverage.parse_arg_range(args)
        if pair is None:
            raise ValueError(f"引数（{args!r}）から範囲 `A..B` を1つだけ取れないので、記録しない")
        start = review_coverage.resolve(pair[0], cwd)
        end = review_coverage.resolve(pair[1], cwd)
        if not start or not end or start == end:
            raise ValueError(f"範囲 {pair[0]}..{pair[1]} を2つの違う commit に直せないので、記録しない")
        if not review_coverage.is_ancestor(start, end, cwd):
            raise ValueError(f"範囲 {pair[0]}..{pair[1]} の始まりが終わりの祖先でないので、記録しない")
        _append(path, {**base, "event": "started", "from": start, "to": end,
                       "args": tool_input.get("args")})
    else:
        response = payload.get("tool_response")
        response = response if isinstance(response, dict) else {}
        result = response.get("result")
        # 完了と数えるのは、`success` が真で、結果（レビューの報告）が届いたときだけである。
        # 2026-11-28 の実験で、fork の中の実行の後の hook には、レビューの報告が `result` に届いた。
        # `report` は、報告が指摘の一覧の形だったことの印である。利用の上限で止まった実行も
        # `success` は真で届くので、`success` だけでは完了と見分けられない
        # （`review_coverage.is_findings_report`）。
        _append(path, {**base, "event": "completed",
                       "success": response.get("success") is True
                       and isinstance(result, str) and bool(result.strip()),
                       "report": review_coverage.is_findings_report(result),
                       "status": response.get("status")})


def _same_path(candidate, target, cwd):
    try:
        raw = Path(candidate)
        if not raw.is_absolute() and cwd:
            raw = Path(cwd) / raw
        return os.path.normcase(os.path.realpath(raw)) == \
            os.path.normcase(os.path.realpath(target))
    except (OSError, ValueError):
        return False


def _guard(payload):
    tool = payload.get("tool_name")
    tool_input = payload.get("tool_input")
    if not isinstance(tool_input, dict):
        return
    if tool in SHELL_TOOLS:
        command = tool_input.get("command")
        if isinstance(command, str) and review_coverage.LOG_NAME in command:
            _deny(
                f"レビューの記録の log（`{review_coverage.LOG_NAME}`）を含む command は使えない。"
                "記録は Claude Code が起動する hook だけが書く（#814 の作業リストの9）。"
            )
        return
    if tool in WRITE_TOOLS:
        cwd = payload.get("cwd") or None
        target = review_coverage.log_path(cwd)
        if target is None:
            return
        for key in ("file_path", "notebook_path", "path"):
            value = tool_input.get(key)
            if isinstance(value, str) and (
                Path(value).name == review_coverage.LOG_NAME or _same_path(value, target, cwd)
            ):
                _deny(
                    "レビューの記録の log へは書き込めない。log を書くのは"
                    " `scripts/hooks/review_record.py` だけである（#814 の作業リストの9）。"
                )


def main():
    try:
        payload = hook_input.read_payload()
    except hook_input.HookInputError as error:
        hook_input.report(f"review_record: hook の入力を読めないので、記録しなかった（{error}）")
        return hook_input.NOTICE
    if not isinstance(payload, dict):
        return 0
    event = payload.get("hook_event_name")
    tool = payload.get("tool_name")
    try:
        if event == "PreToolUse" and tool != "Skill":
            _guard(payload)
        elif event in ("PreToolUse", "PostToolUse") and tool == "Skill":
            _record(payload, event)
    except (OSError, ValueError, TypeError, subprocess.SubprocessError) as error:
        # 記録できないことは、merge の前の検査（記録が無い）で止まる。ここでは止めないが、
        # 黙らない。stderr に分類を出し、exit 1 で失敗を知らせる。
        hook_input.report(f"review_record: {event}/{tool} を記録できなかった"
                          f"（{type(error).__name__}: {error}）")
        return hook_input.NOTICE
    return 0


if __name__ == "__main__":
    sys.exit(main())
