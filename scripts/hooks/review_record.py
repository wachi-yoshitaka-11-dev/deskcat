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
3. **レビューの間、subagent に作業ツリーを変えさせない**（#828 の作業リストの4）。subagent の中の
   Skill（`code-review`）の前の hook で、git の共通の dir の `REVIEW_WINDOW_DIR` に、Skill の
   `tool_use_id` ごとの印の file（session、時刻、Skill を呼んだ cwd の worktree の状態の写し）を作る。
   写しは、HEAD、追跡の外も含む `git status --porcelain`、追跡している file の変更の中身の hash、
   index の中身（次の commit に入る中身）の hash、ref と stash の名前、worktree の path の一覧。`--fix` の実行（直しを書く）では窓を開かない。一時の名前に書いてから
   置き換え、作る・消すだけにする（同時に書いても、書きかけを読んでも、印が壊れない）。切れた印は、
   新しい印を置くときに消す。
   - **止める：**印がある間（`REVIEW_WINDOW_SECONDS`、30分）、同じ session の subagent（`agent_id`
     がある）からの Write／Edit／MultiEdit／NotebookEdit で、path（realpath で比べる）がこの
     repository の worktree のどれか、または git の共通の dir の中にあるもの。scratchpad や `/tmp`
     など、作業ツリーの外への書き込みは止めない（レビュー役が、commit の写しや指摘の JSON を置くため）。
     worktree の一覧は、窓が開いているときだけ取る。main の文脈は止めない。log の保護（2）を先に
     走らせ、この検査で例外が出ても log の保護は抜けない。
   - **知らせる：**後の hook で写しを取り直して比べ、違えば exit 2（`CHANGED_NOTICE`）で、変わった
     ものを stderr に出す。PostToolUse の exit 2 の stderr は Claude に届く。tool はもう走った後なので
     止めはせず、変えたものは残る（#828 の2件、file の書き換えと一時の worktree は、どちらも後から
     気付けば戻せる形だった）。
   - Bash は見ない。字句で git を見分けて止める形は、止める一覧でも許す一覧でも穴が出た（#834 の
     後の PR のレビューの1巡目と2巡目。`git branch -v foo`、`git apply --check --apply`、
     `git diff --output=x`、作業ツリーの外の repository の git まで止める、など）。前後の比べなら、
     redirect や `python -c` での変化も見つかる。
   - 見分けずに時間の窓で止める理由：hook の入力には、Skill が起こした subagent を指す値が無い
     （2026-11-29 に確かめた。SubagentStart にも起こした側の値は無く、`prompt_id` は session の中で
     時とともに替わる値で、レビューでない subagent も同じ値を持ちうる）。レビューの skill は、
     fork の下の general-purpose の subagent の中で走る。そのため、窓の間は、同じ session の
     どの subagent の Write 系も止める。今の手順に、レビュー中に並べて書き込む作業は無い。
   - **限界：**止めるのは、レビュー役がふだん作業ツリーを変えるのを防ぐためで、悪意のある書き込み
     を防ぐものではない。
     - `git config` の変化と、ref の値の動き（`git branch -f`、`git update-ref` で名前を変えずに動かす）は
       比べない。ref は名前の一覧だけを比べる（ほかの worktree の commit で知らせないため）。
     - 比べるのは、Skill を呼んだ cwd の worktree と worktree の一覧（と、共通の ref と stash の名前）だけ
       である。ref と stash は repository の全体で共通なので、ほかの worktree の作業でも知らせが出うる。ほかの worktree の
       中の file を Bash で変えても見つからない（Write 系は、どの worktree でも止める）。
     - 誤って知らせることがある。同じ worktree で別の session か main の会話が、レビューの間に
       作業すれば、その変化も知らせる（例：確かめ専用のセッション D は #824 の worktree でレビューを
       走らせ、同じ worktree で B が作業している）。止めないので、害は読み違えだけである。知らせの文に
       そのことを書く。
     - 印は30分で切れたものとして扱う（2026-11-29 のレビューは長くて約9分だった）。切れた後は止め
       ない側に倒れ、30分を超えるレビューは途中から守られない。Esc での中断や Skill の失敗で後の
       hook が来ないと、印が最長30分残り、その間は同じ session の subagent の Write 系が止まる
       （main の文脈は止まらない。deny の文に印の file の場所を書く）。知らせもその場合は出ない。
     - 窓の検査の git は、1回ごとに `WINDOW_GIT_TIMEOUT_SECONDS`（5秒）、hook ごとの合計を
       `WINDOW_TOTAL_SECONDS`（15秒）で切り、index の lock を取らない（`GIT_OPTIONAL_LOCKS=0`）。切れたら止めない
       側に倒れる（hook ごとの時間切れも同じ）。cwd が repository の外の subagent は見ない。
     - `.gitignore` で無視された file（`.claude/settings.local.json`、`.env` など）は、Bash で変えても
       見つけない（status に出ない）。Write 系での書き込みは、path で止める。
     - 追跡の外の file は、できた・消えたは見つけるが（status の行）、前から在る file の中身の書き換え
       は見つけない。中身まで比べる形は、file の数や大きさ、symlink で時間切れや見逃しが続いたので外した
       （#828 の作業リストの4の PR のレビューの3〜5巡目）。
     - 写しの git が時間切れになると、その実行では止めも知らせもしない（黙らず、時間切れと stderr に
       出す）。
     - background で走った skill は後の hook がすぐ来るので、窓がすぐ閉じ、比べても変化は出ない
       （ターミナルで範囲を渡した実行は、上の1で止める）。
     - 印を読めない・書けないとき、写しを取れないときは止めないが、黙らず stderr に出す。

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
import hashlib
import json
import os
import subprocess
import sys
import time
from pathlib import Path

import hook_input

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import review_coverage  # noqa: E402

SKILL_NAME = "code-review"
# background で走ることを確かめた entrypoint（#828）。ここに無いものは止めない（確かめていない）。
BACKGROUND_ENTRYPOINTS = ("cli",)
FOREGROUND_ENV = "CLAUDE_CODE_DISABLE_BACKGROUND_TASKS"
# レビューの間の印（#828 の作業リストの4）。log と同じく git の共通の dir の下に、Skill の tool_use_id
# ごとの file として置く。作る・消すだけにして、読み直して書き戻すことをしない（同時に書いても消えない）。
REVIEW_WINDOW_DIR = "deskcat-review-window"
REVIEW_WINDOW_SECONDS = 30 * 60
# 窓の検査で呼ぶ git の1回の上限と、1回の hook の中の窓の検査の git の合計の上限。hook の上限（30秒）
# より十分に短くする。切れたら止めない側に倒れる（理由は stderr に出す）。
WINDOW_GIT_TIMEOUT_SECONDS = 5
WINDOW_TOTAL_SECONDS = 15
# 窓の検査の git は index の lock を取らない（main の会話の `git add` などを失敗させない）。
WINDOW_GIT_ENV = {"GIT_OPTIONAL_LOCKS": "0"}
_window_deadline = None
# 後の hook で、前の hook の写しと違うと知らせるときの exit code。PostToolUse の exit 2 の stderr は
# Claude に届く（Claude Code の hooks の文書）。tool はもう走った後なので、止めはしない。
CHANGED_NOTICE = 2
# 知らせに並べる、変わった status の行の数の上限。
CHANGED_LINES_SHOWN = 20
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


def _window_dir(common):
    return Path(common) / REVIEW_WINDOW_DIR


def _start_window_clock():
    global _window_deadline
    _window_deadline = time.monotonic() + WINDOW_TOTAL_SECONDS


def _window_timeout(args):
    """この呼び出しに使える秒数。合計の期限を過ぎていれば `TimeoutExpired` を上げる。"""
    remaining = WINDOW_GIT_TIMEOUT_SECONDS
    if _window_deadline is not None:
        remaining = min(remaining, _window_deadline - time.monotonic())
    if remaining <= 0:
        raise subprocess.TimeoutExpired(["git", *args], 0)
    return remaining


_common_dir_error = ""
# 後の hook が印を消したか。窓の検査が時間切れになったとき、印が残るかを知らせ分ける（#868）。
_window_marker_removed = False


def _common_dir(cwd):
    """git の共通の dir。窓の検査では、hook ごとにこの1回だけを呼ぶ。分からなければ None（理由は
    `_common_dir_error` に残す）。"""
    global _common_dir_error
    _common_dir_error = ""
    result = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], cwd=cwd,
                            capture_output=True, text=True, encoding="utf-8",
                            env=dict(os.environ, **WINDOW_GIT_ENV),
                            timeout=_window_timeout(["rev-parse"]))
    out = result.stdout.strip()
    if result.returncode == 0 and out:
        return Path(out)
    _common_dir_error = f"git rev-parse が exit {result.returncode}：{result.stderr.strip()}"
    return None


def _marker_name(tool_use_id):
    # tool_use_id は Claude Code が付ける字句（英数字と `_`）。それ以外の字は file 名に使わない。
    return "".join(ch for ch in tool_use_id if ch.isalnum() or ch in "_-") + ".json"


def _window_git(args, cwd, stdin=None):
    result = subprocess.run(["git", *args], cwd=cwd, input=stdin, capture_output=True, text=True,
                            encoding="utf-8", env=dict(os.environ, **WINDOW_GIT_ENV),
                            timeout=_window_timeout(args))
    if result.returncode != 0:
        raise subprocess.SubprocessError(f"git {' '.join(args)} が失敗した（{result.stderr.strip()}）")
    return result.stdout


def _digest(text):
    return hashlib.sha256(text.encode("utf-8", "surrogateescape")).hexdigest()


def _snapshot(cwd):
    """Skill を呼んだ cwd の worktree の状態の写し。

    HEAD、追跡の外も含む status の行（追跡の外の file ができた・消えたも見える）、追跡している file の
    変更の中身（`git diff HEAD` の hash）、index の中身（`git ls-files --stage` の hash）、branch・tag・stash・
    notes の ref の名前と stash の一覧、worktree の path の一覧。status の行だけでは、前から変更のあった
    file をさらに書き換えても変わらないので、追跡している file は中身も比べる。`git diff HEAD` は
    HEAD と作業ツリーを比べ、index を見ないので、次の commit に入る中身（index）は別に比べる（`MM` の
    file の staged の版だけを変えても、status の行と `git diff HEAD` は変わらない。#868）。追跡の外の
    file の中身は比べない（限界）。
    """
    # `git diff` と `ls-files` は cwd の下に限られうる（`diff.relative` の設定、`ls-files` の既定）ので、
    # 木の根で走らせる（pathspec は環境の設定で読み方が変わるので使わない。#868 の CodeRabbit の指摘、#897）。
    # 末尾の改行だけを取る（`.strip()` は末尾が空白の dir 名を削り、別の path で走らせる）。
    top = _window_git(["rev-parse", "--show-toplevel"], cwd).rstrip("\n")
    return {
        "head": _window_git(["rev-parse", "HEAD"], cwd).strip(),
        "status": sorted(_window_git(["status", "--porcelain=v1", "-uall"], cwd).splitlines()),
        # 利用者の外部の diff の道具や textconv を動かさない（遅い道具で時間切れ、毎回違う出力で誤って
        # 知らせることを防ぐ）。
        "tracked": _digest(_window_git(["diff", "HEAD", "--binary", "--no-ext-diff", "--no-textconv",
                                        "--no-color"], top)),
        # index の各 file の mode と blob の hash（中身を流さず、diff の道具も通らない）。
        "index": _digest(_window_git(["ls-files", "--stage"], top)),
        # ref の名前と stash の一覧（`git branch -D`、`git tag -d`、`git stash drop` を見つける）。
        # ref の値は比べない（ほかの worktree の commit で知らせない）。
        "refs": _digest(_window_git(["for-each-ref", "--format=%(refname)",
                                     "refs/heads", "refs/tags", "refs/stash", "refs/notes"], cwd)
                        + _window_git(["stash", "list"], cwd)),
        "worktrees": sorted(line for line in _window_git(["worktree", "list", "--porcelain"], cwd)
                            .splitlines() if line.startswith("worktree ")),
    }


def _changes(before, after):
    """2つの写しの違いを、人が読める行にする。違いが無ければ空の list。"""
    lines = []
    if before.get("head") != after.get("head"):
        lines.append(f"HEAD：{str(before.get('head'))[:7]} → {str(after.get('head'))[:7]}")
    old, new = set(before.get("status") or []), set(after.get("status") or [])
    changed = [f"status：消えた行 {line!r}" for line in sorted(old - new)]
    changed += [f"status：増えた行 {line!r}" for line in sorted(new - old)]
    lines.extend(changed[:CHANGED_LINES_SHOWN])
    if len(changed) > CHANGED_LINES_SHOWN:
        lines.append(f"status：ほか {len(changed) - CHANGED_LINES_SHOWN} 行")
    if before.get("refs") != after.get("refs"):
        lines.append("branch、tag、stash、notes のどれかが変わった（`git branch -a`、`git stash list` で確かめる。"
                     "ほかの worktree の作業のせいのこともある）")
    # status の行が変わっても、追跡している file の中身の変化は別に示す（前から ` M` の file の書き換えが、
    # 新しい `??` の行に隠れないように）。
    if before.get("tracked") != after.get("tracked"):
        lines.append("追跡している file の中身が変わった（`git diff` で確かめる）")
    # 前の写しに index が無い印（この比べを足す前の版が置いた印）では比べない（無い値との違いで知らせない）。
    if "index" in before and before.get("index") != after.get("index"):
        lines.append("次の commit に入る中身（index）が変わった（`git diff --cached` で確かめる）")
    if before.get("worktrees") != after.get("worktrees"):
        lines.append("worktree の一覧が変わった（`git worktree list` で確かめる）")
    return lines


def _sweep(directory, now):
    """切れた印と、読めずに古い印、残った一時の file を消す（後の hook が来なかった印を残し続けない）。"""
    for temporary in directory.glob("*.tmp"):
        try:
            if now - temporary.stat().st_mtime >= REVIEW_WINDOW_SECONDS:
                temporary.unlink(missing_ok=True)
        except OSError:
            continue
    for marker in directory.glob("*.json"):
        try:
            data = json.loads(marker.read_text(encoding="utf-8"))
            if not isinstance(data, dict):
                raise ValueError("印の形が object でない")
            expired = now - float(data.get("at", 0)) >= REVIEW_WINDOW_SECONDS
        except (OSError, ValueError, TypeError, AttributeError):
            try:
                expired = now - marker.stat().st_mtime >= REVIEW_WINDOW_SECONDS
            except OSError:
                continue
        if expired:
            marker.unlink(missing_ok=True)


def _review_window(payload, event):
    """subagent の中の Skill（`code-review`）の前で印と写しを置き、後で比べて消す（#828 の作業リストの4）。

    後の hook で写しが違えば、知らせの文を返す（main が exit 2 で stderr に出す）。違わなければ None。
    """
    global _window_marker_removed
    _window_marker_removed = False
    tool_input = payload.get("tool_input")
    if not _is_review_skill(tool_input):
        return None
    args = tool_input.get("args")
    if event == "PreToolUse" and isinstance(args, str) and "--fix" in args.split():
        # `--fix` は直しを作業ツリーに書く実行なので、窓を開かない（止めも知らせもしない）。
        return None
    agent_id = payload.get("agent_id")
    tool_use_id = payload.get("tool_use_id")
    session = payload.get("session_id")
    if not all(isinstance(value, str) and value for value in (agent_id, tool_use_id, session)):
        return None
    cwd = payload.get("cwd") or None
    _start_window_clock()
    common = _common_dir(cwd)
    if common is None:
        if event == "PreToolUse":
            raise OSError(f"git の共通の dir が分からないので、レビューの間の印を置けない（{_common_dir_error}）")
        raise OSError("後の hook の cwd から git の共通の dir が分からないので、レビューの間の印を消せず、"
                      f"前後も比べられない（{_common_dir_error}。印は {REVIEW_WINDOW_SECONDS // 60} 分で切れる）")
    directory = _window_dir(common)
    marker = directory / _marker_name(tool_use_id)
    now = time.time()
    if event == "PreToolUse":
        directory.mkdir(parents=True, exist_ok=True)
        _sweep(directory, now)
        record = {"session": session, "at": now, "cwd": cwd, "snapshot": _snapshot(cwd)}
        # 一時の名前（`.json` で終わらない）に書いてから置き換える。読む側が書きかけを読まない。
        temporary = marker.with_name(marker.name + f".{os.getpid()}.tmp")
        try:
            temporary.write_text(json.dumps(record, ensure_ascii=False), encoding="utf-8")
            os.replace(temporary, marker)
        finally:
            temporary.unlink(missing_ok=True)
        return None
    try:
        data = json.loads(marker.read_text(encoding="utf-8"))
    except FileNotFoundError:
        return None
    finally:
        marker.unlink(missing_ok=True)
        _window_marker_removed = True
    before = data.get("snapshot") if isinstance(data, dict) else None
    if not isinstance(before, dict):
        raise ValueError(f"レビューの間の印 {marker} の形が違うので、前後を比べられない")
    # 前の hook と同じ worktree で比べる（後の hook の cwd が違っても）。
    lines = _changes(before, _snapshot(data.get("cwd") or cwd))
    if not lines:
        return None
    return ("review_record: レビューの skill（`code-review`）が走っている間に、この worktree（か共通の ref）の状態が"
            "変わった（#828 の作業リストの4）。レビュー役は file を変えない。変わったもの：\n- "
            + "\n- ".join(lines)
            + "\n戻すかどうかを確かめる。同じ worktree で別の session か main の会話が作業していれば"
            "（ref と stash は、ほかの worktree の作業でも）、そのせいのこともある。")


def _review_running(payload, directory):
    """同じ session の、切れていない印があるか。印を読めないものは、理由を stderr に出して飛ばす。"""
    session = payload.get("session_id")
    if not isinstance(session, str) or not session or not directory.is_dir():
        return None
    now = time.time()
    for marker in sorted(directory.glob("*.json")):
        try:
            data = json.loads(marker.read_text(encoding="utf-8"))
            if not isinstance(data, dict):
                raise ValueError("印の形が object でない")
            if data.get("session") == session and now - float(data.get("at", 0)) < REVIEW_WINDOW_SECONDS:
                return marker
        except (OSError, ValueError, TypeError) as error:
            hook_input.report(f"review_record: レビューの間の印 {marker} を読めない（{error}）")
    return None


def _repository_roots(cwd, common):
    """この repository の worktree の path と、git の共通の dir。"""
    roots = [line[len("worktree "):] for line in _window_git(["worktree", "list", "--porcelain"], cwd)
             .splitlines() if line.startswith("worktree ")]
    roots.append(str(common))
    return [os.path.normcase(os.path.realpath(root)) for root in roots]


def _inside(candidate, roots, cwd):
    raw = Path(candidate)
    if not raw.is_absolute() and cwd:
        raw = Path(cwd) / raw
    target = os.path.normcase(os.path.realpath(raw))
    return any(target == root or target.startswith(root.rstrip(os.sep) + os.sep) for root in roots)


def _guard_review_window(payload, tool, tool_input):
    """レビューの間、同じ session の subagent に作業ツリーへ Write 系で書かせない（#828）。

    Bash は見ない（字句で git を見分ける形は、止める一覧でも許す一覧でも穴が出た）。Bash での
    変化は、後の hook が写しを比べて知らせる（`_review_window`）。
    """
    agent_id = payload.get("agent_id")
    if not isinstance(agent_id, str) or not agent_id or tool not in WRITE_TOOLS:
        return
    paths = [tool_input.get(key) for key in ("file_path", "notebook_path", "path")]
    paths = [value for value in paths if isinstance(value, str) and value]
    if not paths:
        return
    cwd = payload.get("cwd") or None
    _start_window_clock()
    common = _common_dir(cwd)
    if common is None:
        # repository の外の cwd でも出るので、git が理由を返したときだけ知らせる。
        if "not a git repository" not in _common_dir_error:
            hook_input.report(f"review_record: レビューの間の検査で、git の共通の dir が分からない"
                              f"（{_common_dir_error}）。止めずに通す")
        return
    # 窓が開いているときだけ worktree の一覧を取る（ふだんの書き込みで git を増やさない）。
    marker = _review_running(payload, _window_dir(common))
    if marker is None:
        return
    if not any(_inside(value, _repository_roots(cwd, common), cwd) for value in paths):
        return
    _deny(
        "レビューの skill（`code-review`）が走っている間は、subagent からこの repository の作業ツリー"
        "と git の dir へ書き込めない（#828 の作業リストの4）。レビュー役は file を変えない。scratchpad"
        "など作業ツリーの外への書き込みは止めない。レビューを中断したなどで印が残っているなら、main の"
        f"会話から `{marker}` を消す（印は {REVIEW_WINDOW_SECONDS // 60} 分で切れる）。"
    )


def _guard(payload):
    tool = payload.get("tool_name")
    tool_input = payload.get("tool_input")
    if not isinstance(tool_input, dict):
        return
    _guard_log(payload, tool, tool_input)
    # log の保護を先に走らせる。窓の検査で例外が出ても、log の保護は抜けない。
    try:
        _guard_review_window(payload, tool, tool_input)
    except (OSError, ValueError, TypeError, subprocess.SubprocessError) as error:
        hook_input.report(f"review_record: レビューの間の検査を確かめられなかった"
                          f"（{type(error).__name__}: {error}）。止めずに通す")


def _guard_log(payload, tool, tool_input):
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
            # 記録できない実行（範囲の無い実行など）でもレビューは走るので、印は記録の成否によらず
            # 置く。記録の側が止めた（deny の SystemExit）ときは、レビューが走らないので置かない。
            failure = None
            try:
                _record(payload, event)
            except (OSError, ValueError, TypeError, subprocess.SubprocessError) as error:
                failure = error
            notice = None
            try:
                notice = _review_window(payload, event)
            except (OSError, ValueError, TypeError, subprocess.SubprocessError) as error:
                # 印の失敗で、記録の理由を消さない。両方を出す。
                hint = ""
                if isinstance(error, subprocess.TimeoutExpired):
                    hint = ("。窓の検査の git が時間切れになった（大きな worktree や遅い disk で、前後の写しに"
                            "時間がかかることがある）。この実行では前後を比べない")
                    # 後の hook は印を消してから2つ目の写しを取る。印が残りうるのは、消す前に時間切れに
                    # なったときだけである（前の hook では、写しの後に印を置くので残らない。#868）。
                    # そこでは git の共通の dir が分からず、前の hook が印を置いたか（`--fix` や前の hook の
                    # 失敗では置かない）を確かめられないので、「置いていれば」と書く。
                    if event == "PostToolUse" and not _window_marker_removed:
                        hint += (f"。前の hook が印を置いていれば、それが残り、{REVIEW_WINDOW_SECONDS // 60}分で"
                                 "切れるまで同じ session の subagent の Write 系を止める")
                hook_input.report(f"review_record: レビューの間の印を扱えなかった"
                                  f"（{type(error).__name__}: {error}）{hint}")
                if failure is None:
                    return hook_input.NOTICE
            if notice is not None:
                # 変化の知らせはモデルに届けたいので、記録の失敗と重なっても exit 2 で返す。
                hook_input.report(notice)
                if failure is not None:
                    hook_input.report(f"review_record: {event}/{tool} を記録できなかった"
                                      f"（{type(failure).__name__}: {failure}）")
                return CHANGED_NOTICE
            if failure is not None:
                raise failure
    except (OSError, ValueError, TypeError, subprocess.SubprocessError) as error:
        # 記録できないことは、merge の前の検査（記録が無い）で止まる。ここでは止めないが、
        # 黙らない。stderr に分類を出し、exit 1 で失敗を知らせる。
        hook_input.report(f"review_record: {event}/{tool} を記録できなかった"
                          f"（{type(error).__name__}: {error}）")
        return hook_input.NOTICE
    return 0


if __name__ == "__main__":
    sys.exit(main())
