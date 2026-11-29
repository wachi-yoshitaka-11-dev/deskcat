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
   `tool_use_id` ごとの印の file（session と時刻）を作り、後の hook で消す。作る・消すだけにして、
   読み直して書き戻すことはしない（worktree の session が同時に書いても、印が消えない）。
   印がある間、同じ session の subagent（`agent_id` がある）からの次の呼び出しを拒否する。
   - Write／Edit／MultiEdit／NotebookEdit で、path（realpath で比べる）がこの repository の worktree
     のどれか、または git の共通の dir の中にあるもの。scratchpad や `/tmp` など、作業ツリーの外への
     書き込みは止めない（レビュー役が、commit の写しや指摘の JSON を置くため）。worktree の一覧は、
     窓が開いているときだけ取る。
   - Bash／PowerShell で、読むだけでない git を呼ぶもの。**許す一覧で見る**（`READ_ONLY_GIT_COMMANDS`、
     `READ_ONLY_GIT_FORMS`、一覧を出すだけの `branch`／`tag`、`config --get` など）。一覧に無い
     subcommand は止める。書き換える subcommand を列挙すると抜けが尽きないため（1巡目のレビュー）。
     global option（`-C`、`-c`、`--git-dir`、`--work-tree`）は飛ばしてから見る。
   - main の文脈（`agent_id` が無い）は止めない。log の保護（2）を先に走らせ、この検査で例外が
     出ても log の保護は抜けない。
   - 見分けずに時間の窓で止める理由：hook の入力には、Skill が起こした subagent を指す値が無い
     （2026-11-29 に確かめた。SubagentStart にも起こした側の値は無く、`prompt_id` は session の中で
     時とともに替わる値で、レビューでない subagent も同じ値を持ちうる）。レビューの skill は、
     fork の下の general-purpose の subagent の中で走る。そのため、窓の間は、同じ session の
     どの subagent の書き込みも止める。今の手順に、レビュー中に並べて書き込む作業は無い。
   - **限界：**止めるのは、レビュー役がふだん作業ツリーを変えるのを防ぐためで、悪意のある書き込み
     を防ぐものではない。Bash は git の呼び出しの字句だけを見るので、`>` の redirect、`python -c` の
     書き込み、`sed -i` などは抜ける。印は `REVIEW_WINDOW_SECONDS`（30分）で切れたものとして扱う
     （2026-11-29 のレビューは長くて約9分だった）。切れた後は止めない側に倒れ、30分を超えるレビューは
     途中から守られない。Esc での中断や Skill の失敗で後の hook が来ないと、印が最長30分残り、その間は
     同じ session の subagent の書き込みが止まる（main の文脈は止まらない。deny の文に印の file の
     場所を書く）。窓の検査の git は `WINDOW_GIT_TIMEOUT_SECONDS`（5秒）で切り、切れたら止めない側に
     倒れる（hook ごとの時間切れも、止めない側に倒れる）。cwd が repository の外の subagent は見ない。
     background で走った skill は後の hook がすぐ来るので、窓がすぐ閉じる（ターミナルで範囲を渡した
     実行は、上の1で止める）。印を読めない・書けないとき、worktree の一覧を取れないときは止めないが、
     黙らず stderr に出す。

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
import time
from pathlib import Path

import command_line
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
# 窓の検査で呼ぶ git の1回の上限。hook の上限（30秒）より十分に短くする。切れたら止めない側に倒れる。
WINDOW_GIT_TIMEOUT_SECONDS = 5
# 窓の間に subagent に許す git（読むだけのもの）。ここに無い subcommand は止める（許す一覧）。
READ_ONLY_GIT_COMMANDS = frozenset((
    "blame", "cat-file", "describe", "diff", "for-each-ref", "grep", "log", "ls-files", "ls-tree",
    "merge-base", "name-rev", "range-diff", "rev-list", "rev-parse", "shortlog", "show", "show-ref",
    "status", "whatchanged",
))
# 形を見て許す subcommand：(subcommand, その次の字句) が読むだけの形。
READ_ONLY_GIT_FORMS = frozenset((
    ("worktree", "list"), ("stash", "list"), ("stash", "show"), ("notes", "show"), ("notes", "list"),
    ("reflog", "show"),
))
# `branch` と `tag` は、名前を位置引数で渡すと作る形になる。次の option だけで、位置引数が無いか、
# 位置引数が `LISTING_OPTIONS` の後の pattern だけのときに限り許す。
LISTING_OPTIONS = frozenset((
    "-l", "--list", "-a", "--all", "-r", "--remotes", "-v", "-vv", "--verbose", "--show-current",
    "--contains", "--no-contains", "--merged", "--no-merged", "--points-at", "--sort", "--format",
    "--column", "--no-column", "--color", "--no-color", "-n", "--ignore-case", "--omit-empty",
))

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


def _window_dir(cwd):
    log = review_coverage.log_path(cwd)
    return None if log is None else log.parent / REVIEW_WINDOW_DIR


def _marker_name(tool_use_id):
    # tool_use_id は Claude Code が付ける字句（英数字と `_`）。それ以外の字は file 名に使わない。
    return "".join(ch for ch in tool_use_id if ch.isalnum() or ch in "_-") + ".json"


def _review_window(payload, event):
    """subagent の中の Skill（`code-review`）の前で印を置き、後で消す（#828 の作業リストの4）。"""
    if not _is_review_skill(payload.get("tool_input")):
        return
    agent_id = payload.get("agent_id")
    tool_use_id = payload.get("tool_use_id")
    session = payload.get("session_id")
    if not all(isinstance(value, str) and value for value in (agent_id, tool_use_id, session)):
        return
    directory = _window_dir(payload.get("cwd") or None)
    if directory is None:
        raise OSError("git の共通の dir が分からないので、レビューの間の印を置けない")
    marker = directory / _marker_name(tool_use_id)
    if event == "PreToolUse":
        directory.mkdir(parents=True, exist_ok=True)
        marker.write_text(json.dumps({"session": session, "at": time.time()}), encoding="utf-8")
    else:
        marker.unlink(missing_ok=True)


def _review_running(payload, cwd):
    """同じ session の、切れていない印があるか。印を読めないものは、理由を stderr に出して飛ばす。"""
    session = payload.get("session_id")
    if not isinstance(session, str) or not session:
        return None
    directory = _window_dir(cwd)
    if directory is None or not directory.is_dir():
        return None
    now = time.time()
    for marker in sorted(directory.glob("*.json")):
        try:
            data = json.loads(marker.read_text(encoding="utf-8"))
        except (OSError, ValueError) as error:
            hook_input.report(f"review_record: レビューの間の印 {marker} を読めない（{error}）")
            continue
        if isinstance(data, dict) and data.get("session") == session \
                and now - float(data.get("at", 0)) < REVIEW_WINDOW_SECONDS:
            return marker
    return None


def _repository_roots(cwd):
    """この repository の worktree の path と、git の共通の dir。"""
    result = subprocess.run(["git", "worktree", "list", "--porcelain"], cwd=cwd, capture_output=True,
                            text=True, encoding="utf-8", timeout=WINDOW_GIT_TIMEOUT_SECONDS)
    if result.returncode != 0:
        raise subprocess.SubprocessError(f"git worktree list が失敗した（{result.stderr.strip()}）")
    roots = [line[len("worktree "):] for line in result.stdout.splitlines()
             if line.startswith("worktree ")]
    log = review_coverage.log_path(cwd)
    if log is not None:
        roots.append(str(log.parent))
    return [os.path.normcase(os.path.realpath(root)) for root in roots]


def _inside(candidate, roots, cwd):
    raw = Path(candidate)
    if not raw.is_absolute() and cwd:
        raw = Path(cwd) / raw
    target = os.path.normcase(os.path.realpath(raw))
    return any(target == root or target.startswith(root.rstrip(os.sep) + os.sep) for root in roots)


def _listing_only(args):
    """`branch`／`tag` の引数が、一覧を出すだけの形か。位置引数は一覧の option の後の pattern だけ許す。"""
    listing = False
    for arg in args:
        if arg.startswith("-"):
            if arg.split("=", 1)[0] not in LISTING_OPTIONS:
                return False
            listing = True
        elif not listing:
            return False
    return True


def _read_only_git(args):
    if not args:
        return True
    name = args[0]
    if name in READ_ONLY_GIT_COMMANDS:
        return True
    if len(args) > 1 and (name, args[1]) in READ_ONLY_GIT_FORMS:
        return True
    if name in ("branch", "tag"):
        return _listing_only(args[1:])
    if name == "config":
        return any(arg in ("--get", "--get-all", "--get-regexp", "--list", "-l") for arg in args[1:])
    if name == "remote":
        return all(arg in ("-v", "--verbose") for arg in args[1:])
    if name == "apply":
        return "--check" in args[1:]
    return False


def _changes_with_git(command):
    """command の git の呼び出しに、読むだけでないものがあるか（許す一覧の外の subcommand）。"""
    for args in command_line.invocations(command, "git"):
        if not _read_only_git(command_line.skip_global_options(args, "git")):
            return True
    return False


def _guard_review_window(payload, tool, tool_input):
    """レビューの間、同じ session の subagent に作業ツリーと Git の状態を変えさせない（#828）。"""
    agent_id = payload.get("agent_id")
    if not isinstance(agent_id, str) or not agent_id:
        return
    cwd = payload.get("cwd") or None
    if tool in SHELL_TOOLS:
        command = tool_input.get("command")
        if not (isinstance(command, str) and _changes_with_git(command)):
            return
        marker = _review_running(payload, cwd)
        if marker is None:
            return
    elif tool in WRITE_TOOLS:
        paths = [tool_input.get(key) for key in ("file_path", "notebook_path", "path")]
        paths = [value for value in paths if isinstance(value, str) and value]
        if not paths:
            return
        # 窓が開いているときだけ worktree の一覧を取る（ふだんの書き込みで git を増やさない）。
        marker = _review_running(payload, cwd)
        if marker is None:
            return
        roots = _repository_roots(cwd)
        if not any(_inside(value, roots, cwd) for value in paths):
            return
    else:
        return
    _deny(
        "レビューの skill（`code-review`）が走っている間は、subagent から作業ツリーと Git の状態を"
        "変えられない（#828 の作業リストの4）。レビュー役は file を変えない。scratchpad など"
        "作業ツリーの外への書き込みと、読むだけの git は止めない。レビューを中断したなどで印が残って"
        f"いるなら、main の会話から `{marker}` を消す（印は {REVIEW_WINDOW_SECONDS // 60} 分で切れる）。"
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
            try:
                _review_window(payload, event)
            except (OSError, ValueError, TypeError) as error:
                # 印の失敗で、記録の理由を消さない。両方を出す。
                hook_input.report(f"review_record: レビューの間の印を置けなかった"
                                  f"（{type(error).__name__}: {error}）")
                if failure is None:
                    return hook_input.NOTICE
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
