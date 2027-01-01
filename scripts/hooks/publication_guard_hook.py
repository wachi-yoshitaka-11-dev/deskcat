#!/usr/bin/env python3
"""Claude Code PreToolUse guard for GitHub text supplied to the gh CLI.

The hook inspects literal CLI arguments and readable body files. Shell expansion,
interactive editors, browser posts, and other clients need the manual command.
Text to be sent is also denied when it has the form of a personal absolute path
(`publish_guards.personal_path`, shared with the Pages checks).
Only gh calls found by `command_line.invocations` are parsed; the spelling "gh" is not an
early exit. When "gh" appears in the command, the whole command string is scanned as well.
A segment that the hook cannot read is denied, to be rewritten, when
`command_line.unreadable_command_reason` returns a reason.
Every argument word of every gh call is scanned. The contents of files passed to calls outside
`POST_COMMANDS` and `gh api` are not scanned.
For `POST_COMMANDS` and `gh api`, the user is asked only about the spellings listed in
`_uncheckable`.
"""

import itertools
import json
import os
from pathlib import Path
import re
import sys

import command_line

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from lib.publication_guard import ScanError, load_config, read_text, scan_text  # noqa: E402
from lib.publish_guards import personal_path  # noqa: E402


ROOT = Path(__file__).resolve().parent.parent.parent
# 文を渡さなくても走る command。option を読み解かず、引数の語の走査だけで見る。
OPTIONAL_TEXT_COMMANDS = {
    ("pr", "merge"),
    ("issue", "close"), ("issue", "reopen"), ("pr", "close"), ("pr", "reopen"),
    ("pr", "revert"),
}
# file の中身や tag から取る文を送る command。いつも人に聞く。
FILE_COMMANDS = {("release", "create"), ("release", "edit"), ("release", "upload"),
                 ("gist", "create"), ("gist", "edit")}
OPTIONAL_TEXT_COMMANDS |= FILE_COMMANDS
# `OPTIONAL_TEXT_COMMANDS` のうち本文を file で渡せるものと、その option（短い形はどれも `-F`）。
TEXT_FILE_OPTIONS = {("pr", "merge"): "--body-file", ("pr", "revert"): "--body-file",
                     ("release", "create"): "--notes-file", ("release", "edit"): "--notes-file"}
POST_COMMANDS = OPTIONAL_TEXT_COMMANDS | {
    ("issue", "create"), ("pr", "create"),
    ("issue", "comment"), ("pr", "comment"), ("pr", "review"),
    ("issue", "edit"), ("pr", "edit"),
}
# `OPTIONAL_TEXT_COMMANDS` のうち、引数で送る文を渡す option。
TEXT_OPTIONS = (("--body", "-b"), ("--comment", "-c"), ("--subject", "-t"), ("--title", "-t"),
                ("--notes", "-n"))
# 仮の名前の例示（`/home/user` など）も止める。
PERSONAL_PATH_REASON = ("送る文に、個人の絶対 path の形がある。home directory までを `<home>` に置き換える。"
                        "それで直らない形（`file://`、Windows の共有の path、github.com の付かない `/users/…`、"
                        "名前だけを替えた path）は、相対 path か言葉に直す。")
# 投稿の file の path の直前に来る、option と `<名前>=@`。
_FILE_OPTION = r"(?:(?:--body-file|--notes-file|--input|-F)[\s=]*|=@)"
# heredoc の本文を command として読む shell の語。
_SHELL_WORD = re.compile(r"(?<![\w.-])(?:ba|da|k|s|z)?sh(?![\w./-])")
_BODY_FILE = re.compile(r"""(?<![\w-])(?:--body-file|--notes-file)(?:=|\s+)["']?[^\s;|&()<>]""")
# 短い option と `gh api` で、送る file を渡す`gh`の操作。1つの呼び出しを1つと数える。改行の先は読まない。
_GAP = r"(?:[ \t]|\\\n)+"
_REST = r"(?:(?!gh\s)[^;|&\n]|\\\n){0,2000}?(?<![\w-])"
_SENT_FILE = re.compile(
    rf"(?<![\w.-])gh{_GAP}(?:[^\s;|&]+{_GAP}){{0,6}}?(?:"
    rf"api[ \t]{_REST}(?:--input[\s=]|(?:-F|--field)(?:[ \t=]|\\\n)+(?![\s=])[^\s;|&]*=@)"
    rf"|(?:create|new|comment|review|edit|merge|revert)[ \t]{_REST}-F\s)")
# 1つの呼び出しの終わり（引用の外の区切りと改行）まで。
_CALL = re.compile(r"(?:\"(?:[^\"\\]|\\.)*\"|'[^']*'|\\.|[<>]&|[^;|&\n\"'\\])*", re.DOTALL)
# 送る文を渡す option とその値。値は、引用した所とほかの字が続く限り1つに読む。
_SENT_VALUE = re.compile(
    r"(?<![\w-])(?:(?P<option>-[bcdnt]|--(?:body|title|comment|subject|notes|desc|description|text|readme))[\s=]+"
    r"|(?:-[fF]|--(?:raw-)?field)[\s=]+(?=[\"']?[\w\[\].-]+=(?!@)))"
    r"(?P<value>(?:\"(?:[^\"\\]|\\.)*\"|'[^']*'|\\.|[^\s\"'\\])+)", re.DOTALL)
# `-d` が説明文、`-t` が題名になる操作。ほかの操作では、下書きや表示の形の option である。
_SHORT_TEXT = {"-d": re.compile(r"\s+(?:\S+\s+){0,2}?(?:label|repo|project|gist)\s"),
               "-t": re.compile(r"\s+(?:\S+\s+){1,3}?(?:create|new|edit|merge|revert)\s")}
# 二重引用符の中で始まる`gh`の呼び出し。
_QUOTED_CALL = re.compile(r"(?<!\\)(?:\$\(|`)[^)`]{0,200}?(?<![\w.-])gh\s")
_FAR_QUOTED_CALL = re.compile(r"(?<!\\)(?:\$\(|`)(?:(?!(?<!\\)\$\()[^)`])*?(?<![\w.-])gh\s")
_GH_WORD = re.compile(r"(?<![\w.-])gh(?![\w-])")
# shell が展開しうる字。引用の有無は語に残らないので、展開されない字も当たる。
_EXPANDABLE = re.compile(r"[$`{~*?\[]")
# shell が別の command の結果で置き換える所の始まり。
_SUBSTITUTION = re.compile(r"[$<>]\(")
# 引用でひと続きになる所と、`\` で消した字。
_QUOTED = re.compile(r"""'[^']*'|"(?:[^"\\]|\\.)*"|\\.""", re.DOTALL)
_ESCAPE = re.compile(r"\\(?:u([0-9A-Fa-f]{4})|(.))", re.DOTALL)
_CONTROL = {"n": "\n", "r": "\n", "t": "\t"}
_TOKEN_NAME = re.compile(r"(?i)(?<![\w-])(?=token\s*[:=])")
# 行の途中の `token` の語のうち、後ろ（囲みの字は飛ばす）が8字以上続き、英字と数字の両方を含むもの。
# 字数の上限は、長い文で hook が時間切れにならないためである。
_VALUE_CHAR = r"[A-Za-z0-9_+/.~%-]"
_TOKEN_VALUE = re.compile(
    r"(?<![A-Za-z0-9_-])(?=(?i:token)\s*[:=]\s*" + r"""["'`*(\[{\\<「『“]{0,4}"""
    rf"(?={_VALUE_CHAR}{{0,199}}[0-9])(?={_VALUE_CHAR}{{0,199}}[A-Za-z]){_VALUE_CHAR}{{8}})")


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


def _literal(value: str, file_option: str = "`--body-file` に絶対 path の file で") -> str:
    if "$" in value:
        raise ScanError(f"`$` のある文は、展開の後の字を検査できない。本文は {file_option}渡し、"
                        "題名は `$` を使わずに書く")
    return value


def _read_file(path: str) -> str:
    """通常の file だけを読む。ほかの物は、読まずに止める。"""
    if os.path.exists(path) and not os.path.isfile(path):
        raise ScanError("input is not a regular file")
    return read_text(Path(path))


def _decoded(text: str) -> list[str]:
    """元の文と、`\\` の escape を0〜2回戻して `token` の語を行の先頭に置いた文を返す。"""
    texts = [text]
    for _ in range(3):
        texts.append(_TOKEN_NAME.sub("\n", text))
        text = _ESCAPE.sub(lambda match: chr(int(match[1], 16)) if match[1]
                           else _CONTROL.get(match[2], match[2]), text)
        # 2つに分けて書かれた字を1字に戻す。
        text = text.encode("utf-16", "surrogatepass").decode("utf-16", "replace")
    return texts


def _has_live(marks: str, command: str) -> bool:
    """heredoc の本文と一重引用符の外に、`\\` で消していない `marks` の字があるかを返す。"""
    def visible(match: re.Match) -> str:
        return re.sub(r"\\.", "", match[0], flags=re.DOTALL) if match[0][0] == '"' else ""
    return any(mark in _QUOTED.sub(visible, segment) for segment in command_line.segments(command) for mark in marks)


def _body_file(args: list[str], option: str = "--body-file") -> str | None:
    path = _option(args, option, "-F")
    if path is None:
        return None
    if path == "-":
        raise ScanError("stdin body cannot be read by the hook")
    return _read_file(path)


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
        parts += _decoded(_read_file(path))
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
            field_value = _read_file(field_value[1:])
            parts.append(field_value)
        else:
            # GraphQL variables use '$' in a literal query. shlex has already
            # removed shell quotes, so treating them as expansion would reject
            # normal read-only and write queries alike.
            parts.append(field_value if field_name == "query"
                         else _literal(field_value, "`-F body=@<絶対 path>` で"))
        if field_name == "query":
            parts += _decoded(field_value)
    return parts


HELP_OPTIONS = ("-h", "--help")
# help と並べてよい語。英数字で始まり、shell が書き換えない字だけでできた語（Issue・PR の番号、
# URL、branch 名）。**拒む字を数えず、許す字を数える。**拒む字の一覧（redirect・展開・glob・
# tilde など）は、別の字で外れうる。
_PLAIN_WORD = re.compile(r"[A-Za-z0-9][A-Za-z0-9_./:@%+,=-]*")


def _is_help(args: list[str]) -> bool:
    """help の表示だけを求める呼び出しかを返す。

    gh の option を読み解かず、**怪しければ走査を掛ける側に倒す**。
    `--help`／`-h` のほかの語が1つでも `_PLAIN_WORD` に合わなければ help と見なさない。
    `-` で始まる語（値を取る option の直後の `--help` は値として読まれる。後の `--help=false`）と、
    shell が書き換えうる語（redirect の先、展開、glob、tilde）は、どれもこれで help から外れる。
    本当の help でも `gh pr create --fill --help` は走査に回る（`--help` だけで引けば済む）。
    """
    if not any(arg in HELP_OPTIONS for arg in args):
        return False
    return all(arg in HELP_OPTIONS or _PLAIN_WORD.fullmatch(arg) for arg in args)


def _strings(text: str) -> list[str]:
    """JSON なら復号した文字列をすべて返す。JSON でなければ、文をそのまま返す。"""
    def walk(value: object) -> list[str]:
        if isinstance(value, (list, tuple)):
            return [found for item in value for found in walk(item)]
        return [value] if isinstance(value, str) else []
    try:
        # 同じ key が2つあっても落とさないよう、object は組の list で受ける。
        return walk(json.loads(text, object_pairs_hook=list))
    except (ValueError, RecursionError):
        return [text]


def _sends_personal_path(args: list[str], texts: list[str]) -> bool:
    """GitHub へ送る文に、個人の絶対 path の形があるか。手元の file の path などの語は見ない。"""
    args = list(command_line.skip_global_options(args, "gh"))
    if args[:1] == ["api"]:
        if _option(args[1:], "--input") is not None:
            # `--input` の file（`_api_payloads` が `_decoded` の形で先頭に置く）は、JSON の文字列ごとに見る。
            # 全体を1つの文として見ると、JSON の `\n` や `"` が path の続きに見える。
            texts = [form for string in _strings(texts[0]) for form in _decoded(string)
                     ] + texts[len(_decoded(texts[0])):]
    elif command_line.gh_command_head(args) in OPTIONAL_TEXT_COMMANDS:
        # `-d` は、gist では説明文、release では下書きである。
        options = TEXT_OPTIONS + ((("--desc", "-d"),) if args[0] == "gist" else ())
        values = [_option(args[2:], *names) for names in options]
        texts = texts + [value for value in values if value is not None]
    # 引用した code と GraphQL の中では `\` が二重になるので、1つに直した形も見る。
    return any(personal_path(text) or personal_path(text.replace("\\\\", "\\")) for text in texts)


def _personal_path_after_gh(parts: list[str]) -> bool:
    """`gh` の字の後ろで option に渡す文に、個人の絶対 path の形があるか。gh の操作と、前に付いた command は読み解かない。"""
    for part in parts:
        end = 0
        # 文として引用した`gh`は、その引用の終わりまでを見る。引用の中の置換は、引用の外と同じに見る。
        quotes = [match.span() for match in _QUOTED.finditer(part)]
        while start := _GH_WORD.search(part, end):
            stop = next((right - 1 for left, right in quotes if left < start.start() < right
                         and not re.search(r"\$\(|`", part[left:start.start()])), len(part))
            call = _CALL.match(part, start.end(), stop)
            end = call.end()
            for match in _SENT_VALUE.finditer(call[0]):
                operation = _SHORT_TEXT.get(match["option"])
                if personal_path(match["value"]) and (operation is None or operation.match(call[0])):
                    return True
    return False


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
        # 読めない形は、秘密を読まずに通さない（判断：TL）。
        raise ScanError(command_line.gh_misplaced_option_reason(hidden))
    head = command_line.gh_command_head(args)
    if head in POST_COMMANDS:
        if _is_help(args[2:]):
            return None
        if head in OPTIONAL_TEXT_COMMANDS:
            option = TEXT_FILE_OPTIONS.get(head)
            text = _body_file(args[2:], option) if option else None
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


def _text_files(args: list[str]) -> list[str]:
    """`POST_COMMANDS` と `gh api` の呼び出しで、文を渡す file の path をすべて返す。"""
    args = command_line.skip_global_options(args, "gh")
    head = command_line.gh_command_head(args)
    api = args[:1] == ["api"]
    if not api and head not in POST_COMMANDS:
        return []
    pairs = list(zip(args, args[1:])) + [arg.split("=", 1) for arg in args if "=" in arg]
    pairs += [("-F", arg[2:]) for arg in args if arg.startswith("-F") and len(arg) > 2]
    options = ("--input",) if api else (TEXT_FILE_OPTIONS.get(head, "--body-file"), "-F")
    paths = [value for option, value in pairs if option in options]
    if api:
        # `<名前>=@<path>` の形だけが file を渡す。
        paths += [value.split("=@", 1)[1] for option, value in pairs
                  if option in ("--field", "-F") and "=@" in value]
    return paths


def _quoted_post_reason(command: str) -> str | None:
    """二重引用符の中の`gh`が、本文の file を渡していれば、止める理由を返す。"""
    for segment in command_line.segments(command):
        for quoted, pattern in itertools.product(_QUOTED.finditer(segment), (_QUOTED_CALL, _FAR_QUOTED_CALL)):
            call = pattern.search(quoted[0]) if quoted[0][0] == '"' else None
            if not call or "<<" in quoted[0][:call.end()]:  # heredoc の本文は見ない。
                continue
            # 引用が中で割れても読めるよう、引用の後ろも、置換の終わりか区切りまで見る（2000字まで）。
            start = quoted.start() + call.end()
            rest = re.split(r"""[)`]"|[;&|]""", segment[start:start + 2000], maxsplit=1)[0]
            if _BODY_FILE.search(quoted[0], call.end()) or _BODY_FILE.search(rest):
                return "本文の file を渡す `gh` を、引用の中に置かず、単独の command にする。"
    return None


def _named_before_post(command: str) -> bool:
    """投稿に使う file の名前が、その file の最後の投稿より前に、投稿のほかでも出るかを返す。

    path は読み解かず、最後の `/` の後ろの名前だけで比べる。書くのか読むだけなのかは見分けない。
    投稿の数より多く出れば、ほかで出たと見なす。
    """
    text = command_line.without_quotes(command)
    names: dict[str, list[str]] = {}
    for args in command_line.split_invocations(command, "gh"):
        for path in map(command_line.without_quotes, _text_files(args)):
            names.setdefault(os.path.basename(path), []).append(path)
    for name, paths in names.items():
        if not name or text.count(name) <= len(paths):
            continue
        posts = "|".join(re.escape(path) for path in set(paths))
        ends = [match.end() for match in re.finditer(rf"{_FILE_OPTION}(?:{posts})", text)]
        end = max(ends, default=len(text))
        found = re.finditer(rf"(?:(?<![A-Za-z0-9_.-])|(?<=\s-[A-Za-z])){re.escape(name)}"
                            r"(?![A-Za-z0-9_-]|\.[A-Za-z0-9])", text)
        if sum(match.start() < end for match in found) > len(paths):
            return True
    return False


def _cut(args: list[str]) -> str | None:
    """`POST_COMMANDS` と `gh api` の引数に、置換の途中で切れた語があれば、止める理由を返す。

    置換の中は読み解かず、語の中の `(` と `)` の数だけを比べる。引用符で囲まない `$(cat f)` のような、
    空白で切れた語も当たる。
    """
    args = command_line.skip_global_options(args, "gh")
    if args[:1] != ["api"] and command_line.gh_command_head(args) not in POST_COMMANDS:
        return None
    for arg in args:
        start = _SUBSTITUTION.search(arg)
        if start and arg.count("(", start.start()) > arg.count(")", start.start()):
            return ("投稿の command が、置換の途中で切れて読めるので止める。"
                    "値は先に別の command で調べ、投稿の command には字のまま書く。")
    return None


def _expanded(args: list[str], command: str) -> str | None:
    """`POST_COMMANDS` のバッククォートと、`OPTIONAL_TEXT_COMMANDS` の `$` に、止める理由を返す。

    merge の件名は file で渡せないので、展開されない字なら止めず、`_uncheckable` が人に聞く。
    `FILE_COMMANDS` も `_uncheckable` がいつも人に聞くので、ここでは見ない。
    """
    args = command_line.skip_global_options(args, "gh")
    head = command_line.gh_command_head(args)
    if head not in POST_COMMANDS or head in FILE_COMMANDS:
        return None
    marks = [mark for mark in ("$`" if head in OPTIONAL_TEXT_COMMANDS else "`")
             if any(mark in arg for arg in args[2:])]
    if marks and (_has_live("".join(marks), command)
                  or (head in OPTIONAL_TEXT_COMMANDS and head != ("pr", "merge"))):
        return ("`$` かバッククォートがあり、展開された後の字を検査できないので止める。"
                "展開をやめて字のまま書く。これらの字を含む本文は、`--body-file` に絶対 path の file で渡す"
                "（close と reopen の文は、先に `gh issue comment` か `gh pr comment` で投稿する）。"
                "後ろの command に展開があるなら、command を分ける。script や別の file に移して通さない。")
    return None


def _uncheckable(args: list[str], command: str) -> str | None:
    """`POST_COMMANDS` と `gh api` に、下に並べた確かめられない書き方があれば、人に聞く理由を返す。"""
    args = command_line.skip_global_options(args, "gh")
    head = command_line.gh_command_head(args)
    api = args[:1] == ["api"]
    if not api and head not in POST_COMMANDS:
        return None
    rest = args[1 if api else 2:]
    if head in OPTIONAL_TEXT_COMMANDS and any(_EXPANDABLE.search(arg) for arg in rest):
        return ("展開される字があり、走査できない。展開された後の字は検査していない。"
                "展開を使わずに書くか、本文を file で渡す。")
    if any(re.match(r"-[A-Za-z].", arg, re.DOTALL) for arg in rest):
        return ("`-` と英字で始まる3字以上の語があり、確かめられない。"
                "短い option は1字ずつ分け、値との間に空白を置いて書く。")
    if head in FILE_COMMANDS:
        return "送る file の中身と、tag から取る文は検査していない。送る内容を人が確かめる。"
    if any(arg.split("=", 1)[0] == "--attach" for arg in rest):
        return "添付する file の中身は検査していない。送る内容を人が確かめる。"
    if head == ("pr", "create") and _option(rest, "--title", "-t") is None:
        return "題名が引数に無く、送られる題名を検査していない。`--title` で渡す。"
    if api and any("`" in arg for arg in rest) and _has_live("`", command):
        return ("shell が展開するバッククォートがあり、展開された後の字は検査していない。"
                "一重引用符で囲むか、本文を file で渡す。")
    if head in TEXT_FILE_OPTIONS and any(
            arg == "-F" or arg.split("=", 1)[0] == TEXT_FILE_OPTIONS[head] for arg in rest
    ) and not command_line.plain_squash_merge(command):  # merge 先は gh_metadata_guard が見る。
        return "本文の file が、送られる本文と同じ物かは確かめていない。送る本文を人が確かめる。"
    if command_line.changes_directory(command) and any(
            not os.path.isabs(path) for path in _text_files(args)):
        return ("作業 directory を移る語と、相対 path の file が同じ command にあり、"
                "どの file が送られるかを確かめられない。file は絶対 path で書く。")
    return None


def _deny_findings(values: list[str], config, advice: str) -> None:
    """`values` のどれかが走査に当たれば止める。値は出さない。"""
    for value in values:
        findings = scan_text(value, config)
        if findings:
            deny("Publication scan blocked GitHub text: " + findings[0].category +
                 ". The detected value is hidden; " + advice)
        if _TOKEN_VALUE.search(value):
            deny("Publication scan blocked GitHub text: secret or certificate"
                 ". The detected value is hidden; `token` の後ろの値を消すか、言い換える。")


def main() -> int:
    try:
        payload = json.load(sys.stdin)
    except (json.JSONDecodeError, UnicodeDecodeError):
        deny("Publication scan hook input cannot be read")
    command = command_line.command_from(payload)
    if command is None:
        deny("Publication scan hook command cannot be read")
    uncheckable = expanded = None
    # Only gh calls found by `invocations` are parsed; no early exit on the spelling "gh".
    try:
        for args in command_line.invocations(command, "gh"):
            texts = _texts(args)
            if texts is None:
                continue
            if _sends_personal_path(args, texts):
                deny(PERSONAL_PATH_REASON)
            # すべての gh を走査してから判定を出す。先に終えると、後ろの gh の値を見落とす。
            expanded = expanded or _cut(args) or _expanded(args, command)
            uncheckable = uncheckable or _uncheckable(args, command)
            config = load_config(ROOT)
            print("Publication scan: generic patterns checked; " +
                  (f"{len(config.entries)} local entries checked."
                   if config.present else "local names, emails, SSIDs and identifiers NOT checked (local configuration absent)."),
                  file=sys.stderr)
            # 文を file で渡す投稿は、command の字の全体も走査する。
            whole = _decoded(command) if _text_files(args) else []
            _deny_findings(texts + _every_word(args) + whole, config,
                           "run scripts/check_publication.py on the body and check the rest of the command.")
        # gh の位置と操作は読まず、gh の字があれば、command の字の全体を走査する。
        parts = command_line.segments(command)
        shells = [part for part in parts if _SHELL_WORD.search(part)]
        if shells and any("<<" in part and (part in shells or "python" not in part) for part in parts):
            parts = [*parts, command]
        if any(_GH_WORD.search(part) for part in parts):
            if _personal_path_after_gh(parts):
                deny(PERSONAL_PATH_REASON)
            _deny_findings([command], load_config(ROOT),
                           "`gh` と同じ command（heredoc の本文を含む）から、その字を除くか、command を分ける。")
    except ScanError as exc:
        deny("Publication scan could not inspect GitHub text: " + str(exc))
    unreadable = (command_line.unreadable_command_reason(command) or expanded
                  or command_line.plain_command_reason(command, "gh", _BODY_FILE)
                  or command_line.plain_command_reason(command, "gh", _SENT_FILE)
                  or _quoted_post_reason(command))
    if unreadable:
        deny(unreadable)
    if _named_before_post(command):
        deny("本文の file を書く command と、投稿する command を分ける。"
             "同じ名前の別の file なら、名前を変えるか、command を2つに分ける。")
    if uncheckable:
        decide(uncheckable, "ask")
    return 0


if __name__ == "__main__":
    sys.exit(main())
