#!/usr/bin/env python3
"""Claude Code PreToolUse guard for GitHub text supplied to the gh CLI.

The hook inspects literal CLI arguments and readable body files. Shell expansion,
interactive editors, browser posts, and other clients need the manual command.
Only gh calls found by `command_line.invocations` are scanned; the spelling "gh" is not an
early exit. A segment where the hook cannot tell whether gh runs is asked (#983; the forms are
in `command_line.unreadable_command_reason`).
Every argument word of every gh call is scanned. Calls outside `POST_COMMANDS` and `gh api` are
checked by their argument words only; the contents of files passed to them are not scanned.
For commands that also run without text, the user is asked about spellings that cannot be checked
(`_uncheckable`).
"""

import json
from pathlib import Path
import re
import sys

import command_line

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from lib.publication_guard import ScanError, load_config, read_text, scan_text  # noqa: E402


ROOT = Path(__file__).resolve().parent.parent.parent
# 文を渡さなくても走る command。option を読み解かず、引数の語の走査だけで見る。
OPTIONAL_TEXT_COMMANDS = {
    ("pr", "merge"),
    ("issue", "close"), ("issue", "reopen"), ("pr", "close"), ("pr", "reopen"),
}
POST_COMMANDS = OPTIONAL_TEXT_COMMANDS | {
    ("issue", "create"), ("pr", "create"),
    ("issue", "comment"), ("pr", "comment"), ("pr", "review"),
    ("issue", "edit"), ("pr", "edit"),
}
# shell が展開しうる字。引用の有無は語に残らないので、展開されない字も当たる。
_EXPANDABLE = re.compile(r"[$`{~*?\[]")


def deny(reason: str) -> None:
    decide(reason, "deny")


def decide(reason: str, decision: str) -> None:
    print(json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse",
        "permissionDecision": decision, "permissionDecisionReason": reason}}))
    raise SystemExit(0)


def _option(args: list[str], long: str, short: str | None = None) -> str | None:
    value = None
    for index, arg in enumerate(args):
        if arg == long or (short and arg == short):
            value = args[index + 1] if index + 1 < len(args) else None
        elif arg.startswith(long + "="):
            value = arg[len(long) + 1:]
        elif short and arg.startswith(short) and arg != short:
            value = arg[len(short):]
    return value


def _literal(value: str) -> str:
    if "$(" in value or re.search(r"\$[A-Za-z_{]", value):
        raise ScanError("expanded text cannot be inspected by the hook")
    return value


def _body_file(args: list[str]) -> str | None:
    path = _option(args, "--body-file", "-F")
    if path is None:
        return None
    if path == "-":
        raise ScanError("stdin body cannot be read by the hook")
    return read_text(Path(path))


def _body(args: list[str]) -> str | None:
    text = _body_file(args)
    if text is not None:
        return text
    value = _option(args, "--body", "-b")
    return _literal(value) if value is not None else None


def _api_payloads(args: list[str]) -> list[str]:
    parts = []
    path = _option(args, "--input")
    if path is not None:
        if path == "-":
            raise ScanError("stdin API input cannot be read by the hook")
        parts.append(read_text(Path(path)))
    for index, arg in enumerate(args):
        if arg in ("-f", "-F", "--field", "--raw-field"):
            if index + 1 >= len(args):
                raise ScanError("API field value is missing")
            value = args[index + 1]
            typed = arg in ("-F", "--field")
        elif any(arg.startswith(prefix) for prefix in ("--field=", "--raw-field=", "-f", "-F")):
            value = arg.split("=", 1)[1] if arg.startswith("--") else arg[2:]
            typed = arg.startswith(("--field=", "-F"))
        else:
            continue
        if "=" not in value:
            raise ScanError("API field cannot be inspected")
        field_name, field_value = value.split("=", 1)
        if typed and field_value.startswith("@"):
            parts.append(read_text(Path(field_value[1:])))
        else:
            # GraphQL variables use '$' in a literal query. shlex has already
            # removed shell quotes, so treating them as expansion would reject
            # normal read-only and write queries alike.
            parts.append(field_value if field_name == "query" else _literal(field_value))
    return parts


HELP_OPTIONS = ("-h", "--help")
# help と並べてよい語。英数字で始まり、shell が書き換えない字だけでできた語（Issue・PR の番号、
# URL、branch 名）。**拒む字を数えず、許す字を数える。**拒む字の一覧（redirect・展開・glob・
# tilde など）は、別の字で外れうる。
_PLAIN_WORD = re.compile(r"[A-Za-z0-9][A-Za-z0-9_./:@%+,=-]*")


def _is_help(args: list[str]) -> bool:
    """help の表示だけを求める呼び出しかを返す（#977）。

    gh の option を読み解かず、**怪しければ走査を掛ける側に倒す**（#947 の判断）。
    `--help`／`-h` のほかの語が1つでも `_PLAIN_WORD` に合わなければ help と見なさない。
    `-` で始まる語（値を取る option の直後の `--help` は値として読まれる。後の `--help=false`）と、
    shell が書き換えうる語（redirect の先、展開、glob、tilde）は、どれもこれで help から外れる。
    本当の help でも `gh pr create --fill --help` は走査に回る（`--help` だけで引けば済む）。
    """
    if not any(arg in HELP_OPTIONS for arg in args):
        return False
    return all(arg in HELP_OPTIONS or _PLAIN_WORD.fullmatch(arg) for arg in args)


def _every_word(args: list[str]) -> list[str]:
    """引数の語をすべて返す。option の字とつながった値は、option の字を外した形も返す。

    `-` で始まる語は、先頭の4字までを順に外した形と、最初の `=` の後ろも返す。
    """
    words = []
    for word in args:
        words.append(word)
        if word.startswith("-"):
            words += [word[start:] for start in range(1, min(5, len(word)))]
            words += word.split("=", 1)[1:]
    return words


def _texts(args: list[str]) -> list[str] | None:
    """引数の語のほかに走査する文を返す。help の表示だけなら `None`。"""
    args = list(command_line.skip_global_options(args, "gh"))
    hidden = command_line.gh_misplaced_option_hides(args, tuple(sorted(POST_COMMANDS)) + (("api",),))
    if hidden:
        # 読めない形は、秘密を読まずに通さない（#874。判断：TL）。
        raise ScanError(command_line.gh_misplaced_option_reason(hidden))
    head = command_line.gh_command_head(args)
    if head in POST_COMMANDS:
        if _is_help(args[2:]):
            return None
        if head in OPTIONAL_TEXT_COMMANDS:
            text = _body_file(args[2:]) if head[1] == "merge" else None
            return [text] if text is not None else []
        body = _body(args[2:])
        title = _option(args[2:], "--title", "-t") if head[1] in ("create", "edit") else None
        if title is not None:
            title = _literal(title)
        if head == ("pr", "review") and body is None and "--approve" in args[2:]:
            return []
        if body is None and (head[1] != "edit" or title is None):
            if head[1] == "edit":
                return []  # Metadata-only edit; no text is supplied.
            if any(value in HELP_OPTIONS for value in args[2:]):
                raise ScanError("--help/-h was not read as help because other options or shell "
                                "syntax are present; run `gh " + " ".join(head) + " --help` alone")
            raise ScanError("GitHub text was not supplied in readable arguments")
        return [value for value in (title, body) if value is not None]
    if args[:1] == ["api"]:
        payloads = _api_payloads(args[1:])
        if payloads:
            return payloads
        method = _option(args[1:], "--method", "-X")
        if method and method.upper() in ("POST", "PUT", "PATCH"):
            raise ScanError("API write payload cannot be inspected")
    return []


def _uncheckable(args: list[str]) -> str | None:
    """`OPTIONAL_TEXT_COMMANDS` の呼び出しに、確かめられない書き方があれば、人に聞く理由を返す。"""
    args = command_line.skip_global_options(args, "gh")
    head = command_line.gh_command_head(args)
    if head not in OPTIONAL_TEXT_COMMANDS:
        return None
    if any(_EXPANDABLE.search(arg) for arg in args[2:]):
        return ("展開される字があり、走査できない。展開された後の字は検査していない。"
                "展開を使わずに書くか、本文を file で渡す。")
    if any(re.match(r"-[A-Za-z].", arg, re.DOTALL) for arg in args[2:]):
        return ("`-` と英字で始まる3字以上の語があり、確かめられない。"
                "短い option は1字ずつ分け、値との間に空白を置いて書く。")
    if head[1] == "merge" and any(arg == "-F" or arg.split("=", 1)[0] == "--body-file"
                                  for arg in args[2:]):
        return "本文の file が、送られる本文と同じ物かは確かめていない。送る本文を人が確かめる。"
    return None


def main() -> int:
    try:
        payload = json.load(sys.stdin)
    except (json.JSONDecodeError, UnicodeDecodeError):
        deny("Publication scan hook input cannot be read")
    command = command_line.command_from(payload)
    if command is None:
        deny("Publication scan hook command cannot be read")
    uncheckable = None
    # Only gh calls found by `invocations` are scanned; no early exit on the spelling "gh" (#983).
    try:
        for args in command_line.invocations(command, "gh"):
            texts = _texts(args)
            if texts is None:
                continue
            # すべての gh を走査してから ask にする。先に ask で終えると、後ろの gh の値を見落とす。
            uncheckable = uncheckable or _uncheckable(args)
            config = load_config(ROOT)
            print("Publication scan: generic patterns checked; " +
                  (f"{len(config.entries)} local entries checked."
                   if config.present else "local names, emails, SSIDs and identifiers NOT checked (local configuration absent)."),
                  file=sys.stderr)
            for value in texts + _every_word(args):
                findings = scan_text(value, config)
                if findings:
                    deny("Publication scan blocked GitHub text: " + findings[0].category +
                         ". The detected value is hidden; run scripts/check_publication.py on the body.")
    except ScanError as exc:
        deny("Publication scan could not inspect GitHub text: " + str(exc))
    reason = command_line.unreadable_command_reason(command) or uncheckable
    if reason:
        decide(reason, "ask")
    return 0


if __name__ == "__main__":
    sys.exit(main())
