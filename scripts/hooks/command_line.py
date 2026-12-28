#!/usr/bin/env python3
"""hookが受け取ったcommand文字列から、目的のprogramの呼び出しを取り出す。

`hooks/`配下の他のhookが使う。**同じ判定を各hookへ複製しない。**
`invocations`や語の切り方（`tokenize`）を変えると、使うhookすべての判定が動く。

**hookの入力からcommandを取り出す`command_from`も持つ。**payloadの形の検査を
各hookへ複製しないためである（#242）。

**global optionの読み飛ばし（`skip_global_options`／`global_option_value`）も持つ。**
subcommandを位置で読む hook は、
`gh --repo o/r pr create`のように**global optionを1語足すだけで検査が抜ける**
（2026-09-17に`gh_metadata_guard.py`で実測。#325）。

**語がcommand位置にあるかを見る。**単に`gh`という語を探すと、`echo gh pr merge`のような
引数を呼び出しと読んでしまう。
`gh_metadata_guard.py`なら誤って拒否する（偽陽性でhookごと無効化される側の失敗である）。

**判定は字句だけで行う。**shellの意味論は再現しない。次は取れない。

- alias、shell function、変数展開経由の呼び出し
- 引数としてcommandを受け取るcommand（`env`・`sudo`・`timeout`・`xargs`・`nice`・`nohup`・`command`・`exec`など）の
  後ろの呼び出し。`TRANSPARENT_PREFIXES`の語の直後は拾うが、optionや引数を挟むと拾わない
- 別のshellへ渡したcommandの内側（`sh -c`・`bash -c`・`pwsh -Command`・`cmd /c`など）と、`eval`の内側
- 1行に収めた`$(...)`と、引用の中の`$(...)`。引用の外で改行を挟む`$( )`の中の行は拾う
- 記号とつながって1語になる呼び出し（前後に空白の無い`(`／`)`／`&`など）
- `GH`や`gh.exe`と書いた呼び出し。大文字と小文字を区別しないfile systemやWSL2では`gh`が走りうる
- 前置したredirect（`2>/dev/null gh ...`など）の後ろの呼び出し

**予約語（`if`・`do`など）の後ろは、止める側だけがcommand位置として拾う**（`invocations`）。

**改行もcommandの区切りである。**bashは改行で区切った両方をcommandとして読むが、`shlex`は
改行を空白へ潰すため、**そのままでは2行目以降の`git`／`gh`がcommand位置から消える**（#389）。
`segments`で区切ってから語へ分ける。**語の切り方（`tokenize`）は変えていない。**
前の語に付いた`;`／`&&`／`||`／`|`は、`invocations`が別に分けて、見つかった呼び出しを足す（#833）。

**同じ走査で、改行以外にも3つ揃える。**bashが落とす語頭の`#`以降、bashが繋ぐ`\\`改行、
bashが実行しないheredocのbodyである。**`segments`が
引用とheredocを追う以上、この3つは同じ走査の中で決まる。**分けて別の走査にすると、
同じ文字列を2回別の規則で読むことになる。
**残る取り落ちは`_split_glued_separators`・`segments`・`_skip_heredoc_bodies`のdocstringにある。**

**`\r`は区切りにしない。**bashも区切りにせず、語の一部として扱う。CRLFの改行は`\n`の側で
切れるため、2行目のcommandは検出する。**ただし`shlex`は`\r`を空白として落とすため、
`git push origin develop\r`を`develop`へのpushとして読む。**bashに渡せば
`git push origin $'develop\\r'`が`fatal: invalid refspec`で落ちる形である
（実測。**この失敗そのものはtestで固定していない。**shimで`git`を置き換えているためである）。
**止める門では厳しい側に出るが、
向きは呼び出し側で変わる。**`stop_claim_guard.py`は`git push`を「やった証拠」として読むため、
**bashでは失敗するpushを証拠として数える。**これは`shlex`が`\r`を落とす性質による。

**取れないものは取れないままにする。**推測で拾うと誤検知になり、誤検知はhookそのものを
無効化される側の失敗である。

**このfileが「実測」と書いた挙動は、2026-09-12と2026-09-14に
bash 5.1.16(1)-release／python3 3.10.12／git 2.34.1（Linux x86_64）で取得した。**
**2026-09-14の分には日付を付けてある。このfileの中では、日付の無い「実測」は
2026-09-12の分である。**
**この規則をこのfileの外へ当てない。**`scripts/test_hooks.py`の「実測」は、
日付の無いものが同じ日の測定だとは限らない。
`shlex`とbashの挙動はどちらも実装依存である。**版が変われば測り直す。**
"""

import os
import re
import shlex

# commandの区切り。ここより後ろは新しいcommandとして読む。
SEPARATORS = frozenset({"&&", "||", "|", ";", "&", "(", ")", "{", "}", "!"})

# 後ろのcommandへ透過する前置語。`env FOO=1 gh ...`や`sudo gh ...`を拾うため。
TRANSPARENT_PREFIXES = frozenset({"env", "sudo", "nohup", "time", "command", "exec"})

# 後ろにcommandが来る予約語。bash の manual（Bash Reference Manual、bash 5.2 の版）の
# 「Reserved Words」のうち、次の語をcommandとして読むもの。`!`と`{`は`SEPARATORS`が持つ。
# `time`は`-p`を取れる。
RESERVED_BEFORE_COMMAND = frozenset({"if", "then", "elif", "else", "while", "until", "do", "time", "coproc"})


def tokenize(command):
    """command文字列を語へ分ける。分けられなければ空を返す。

    `shlex`が読めない段の扱いは`unreadable_command_reason`が決める（#983）。
    """
    return _words(command) or []


def _words(command):
    """`tokenize`と同じに分ける。分けられなければ`None`を返す（空と区別する。#983）。"""
    try:
        return shlex.split(command)
    except ValueError:
        return None


# shell が書き換えない字と、展開の無い引用だけでできた、1つの command。許す字だけを数える。
_PLAIN_COMMAND = re.compile(r"""(?:[\w@%+=:,./ -]|'[^']*'|"[^"$`\\]*")+""")


def plain_words(command):
    """command の全体が、展開・区切り・redirect・引用の外の改行の無い1つの command なら、語を返す。無ければ`None`。

    確認なしで通す側の判定だけが使う。
    """
    command = command.strip(" \t\n")  # ほかの空白の字は、bash が語の一部として渡す。
    return _words(command) if _PLAIN_COMMAND.fullmatch(command) else None


REPOSITORY = "wachi-yoshitaka-11-dev/deskcat"
# `plain_squash_merge`が1つずつ求める、値を取る option と値の形。
_SQUASH_MERGE_VALUES = {"--subject": "[^-].*", "--body-file": "/.+", "--match-head-commit": "[0-9a-fA-F]{40}"}


def plain_squash_merge(command):
    """command の全体が、決めた形の`gh pr merge`1つだけかを返す。

    決めた形は、番号・`--squash`・`--subject`・絶対 path の`--body-file`・40桁の`--match-head-commit`が1つずつで、
    ほかの語が無い形である。この repository を書いた`--repo`（`-R`）は、1つだけ付けてよい。
    `-`で始まる件名は、`--subject=-ab`の形だけを認める（別の語だと、ほかの検査が option と読み違える）。
    確認の画面を省く側の判定だけが使う。merge 先は見ない。
    """
    words = plain_words(command) or []
    if words[:3] != ["gh", "pr", "merge"]:
        return False
    seen = []
    rest = iter(words[3:])
    for word in rest:
        if word in _SQUASH_MERGE_VALUES:
            if not re.fullmatch(_SQUASH_MERGE_VALUES[word], next(rest, ""), re.DOTALL):
                return False
        elif re.match("--subject=.", word, re.DOTALL):
            word = "--subject"
        elif word in ("--repo", "-R") and next(rest, "") == REPOSITORY:
            word = "--repo"
        elif re.fullmatch("[1-9][0-9]*", word):
            word = "number"
        elif word != "--squash":
            return False
        seen.append(word)
    needed = ["number", "--squash", *_SQUASH_MERGE_VALUES]
    return sorted(seen) in (sorted(needed), sorted([*needed, "--repo"]))


# command の語の位置にある、`gh`か`git`を並べた中括弧。
_BRACED_PROGRAM = re.compile(r"(?<![^\s;|&(`])\{(?:[^{}\s]*,)?(?:gh|git)(?:,[^{}\s]*)?\}(?=\s)")

# 引用された文字列。閉じていなければ最後まで。
_QUOTED = re.compile(r"""'[^']*(?:'|\Z)|"(?:[^"\\]|\\.)*(?:"|\\?\Z)""", re.DOTALL)


def _hide_quoted(command):
    """heredoc の本文を落とし、空白を含む引用を1字に替えた字を返す。"""
    def hide(quoted):
        text = quoted[0]
        return "Q" if re.search(r"\s", text) and len(text) > 1 and text[-1] == text[0] else text

    return "\n".join(_QUOTED.sub(hide, segment) for segment in segments(command))


def plain_command_reason(command, program, pattern):
    """`pattern`に当たる数が、command の全体と、読めた`program`の引数とで合わなければ、止める理由を返す。

    拒否して書き直させる側の判定だけが使う。引用の中の文、字を表示するだけの`echo`・`printf`の引数、
    `program`の語が無い別の command の引数は、止める理由に数えない。shell の文法は読み解かない。
    """
    text = _hide_quoted(command) if pattern.search(command) else ""
    named = re.compile(rf"(?<![\w.-]){program}(?![\w-])")
    if not named.search(text):
        return None

    def joined(args):
        # 空白を含む語は、最初の空白から後ろを隠す（`--body-file=/a b`の option は残す）。
        return " ".join(re.sub(r"\s.*", "Q", word, flags=re.DOTALL) for word in args)

    calls = [f"{program} {joined(args)}" for args in split_invocations(command, program)]
    for segment in segments(command):
        for head, args, _ in _stages(tokenize(_split_glued_separators(segment)), program, reserved=True):
            words = joined(args)
            shown = head in ("echo", "printf") and not re.search(r"[$<>]\(|`", " ".join(args))
            other = re.fullmatch(r"[\w./+-]+", head) and not re.search(r"[][(){}`]", words) and not named.search(words)
            if not is_program(head, program) and (shown or other):
                calls.append(words)
    if len(pattern.findall(text)) <= sum(len(pattern.findall(call)) for call in calls):
        return None
    return (f"`{program}`の操作を、hook が読める形で確かめられないので止める。"
            f"`{program}`を単独の command にし、値は先に調べて字のまま書く。")


def merge_in_unread_place(command):
    """`invocations`が拾わない位置（`timeout 5 gh pr merge 5`、`$(…)`の中など）の`gh pr merge`があるかを返す。

    確認の画面を出す側の判定だけが使う。引用の中の文は見ない。引用の読みを間違えうる command だけは、引用を
    読まずに見て、見本の字に当たることを受け入れる。**shell の文法は読み解かない。**見る形を足さない（#947）。
    """
    if _starts_with_merge(_hide_quoted(command)):
        return True
    unsure = "<<" in command and "((" in command
    if not re.search(r"(?<!<)<<(?!<)", command):  # heredoc が無い。`<<<`は本文を持たない。
        unsure = unsure or "$'" in command or re.search(r'"[^"]*(?:\$\(|`)', command)
    return bool(unsure) and _starts_with_merge(command)


def merge_beside_heredoc(command):
    """heredoc と、字のままの`$(gh pr merge`が同じ command にあるかを返す。

    拒否して書き直させる側の判定だけが使う。引用と heredoc の本文を区別しないので、見本の字にも当たる。
    """
    return bool(re.search(r"(?<!<)<<(?!<)", command) and re.search(r"\$\(\s*gh\s+pr\s+merge(?![\w-])", command))


def _starts_with_merge(command):
    """区切りの字で切った片の最初の`gh`の後ろに、option とその値だけを挟んで`pr`、`merge`と続くかを返す。

    引用、コメント、heredoc を読まない。
    """
    text = re.sub(r"\\\n", "", command)
    text = re.sub(r"&?[0-9]?[<>]&?[ \t]*[^\s;&|()<>`]+", " ", text)  # redirect
    # `)`で切る片と切らない片の両方を見る。切ると、値に`)`がある option の後ろを見落とす。
    for part in (*re.split(r"[\n;&|(`]", text), *re.split(r"[\n;&|()`]", text)):
        # 対になる引用符は、語の途中でも外す。片方だけの引用符は残す（見本の文に当てない）。
        words = [re.sub(r"""(['"])(.*?)\1""", r"\2", word).replace("\\", "") for word in part.split()]
        # `gh`の前の語（`timeout 5`、`env -i`、`A=1`など）は、字も数も見ない。
        start = next((n for n, word in enumerate(words) if re.fullmatch(r"(?:[\w./-]*/)?gh", word)), None)
        if start is None:
            continue
        targets = ["pr", "merge"]
        value = False  # 直前の語が option で、この語がその値かもしれない。
        for word in words[start + 1:]:
            if re.match(rf"{targets[0]}(?![\w-])", word):
                targets.pop(0)
                value = False
                if not targets:
                    return True
            elif word.startswith("-"):
                value = True
            elif value:
                value = False
            else:
                break
    return False


def _split_glued_separators(command):
    """引用と`\\`の外の`;`、`&&`、`||`、`|`の前後に空白を入れる（#833）。

    `shlex.split`は空白でしか分けないので、`cd x; gh issue close 12`の`x;`が1語になり、
    後ろの`gh`を呼び出しとして拾わず、closeの検査が掛からずに通る（2026-11-29に確認）。
    **置換の中かどうかは見ない。**この分け方で取った呼び出しは、`invocations`が前の分け方の
    呼び出しに**足すだけ**なので、置換の中で切って引数が欠けても、前の呼び出しは残る。
    `>|`（redirect）の`|`には入れない。`\\`で消した`>`もredirectと読むので、`echo \\>|git push`の`git`は拾わない。
    """
    out = []
    quote = None
    index = 0
    length = len(command)
    while index < length:
        char = command[index]
        pair = command[index:index + 2]
        if quote is None and char == "\\" and index + 1 < length:
            out.append(pair)
            index += 2
            continue
        if quote is not None:
            if char == quote:
                quote = None
            elif quote == '"' and char == "\\" and index + 1 < length:
                out.append(pair)
                index += 2
                continue
            out.append(char)
            index += 1
            continue
        if char in "'\"":
            quote = char
        elif pair in ("&&", "||"):
            out.append(f" {pair} ")
            index += 2
            continue
        elif char == ";" or (char == "|" and command[index - 1:index] != ">"):
            out.append(f" {char} ")
            index += 1
            continue
        out.append(char)
        index += 1
    return "".join(out)


def is_program(token, name):
    """語が`name`の呼び出しかを判定する。`/usr/local/bin/gh`のような絶対pathも拾う。"""
    return token == name or token.rsplit("/", 1)[-1] == name


# heredocのbodyはcommandではない。**bashは実行しない。**`segments`が読み飛ばす。
# `<<<`はherestringであり、bodyを持たない。
HEREDOC_OPERATOR = "<<"
HERESTRING_OPERATOR = "<<<"

# heredocのdelimiter語が終わる文字。空白と、command区切りになりうる記号である。
# **`\r`は入れない。**bashは`\r`を語の一部として扱うため、CRLFのfileでは
# delimiterも終端行も`EOF\r`になり、そのまま照合が成立する。
DELIMITER_END = frozenset(" \t\n;&|<>()")


def _closing_quote(command, index):
    """引用符の開きから、閉じた次のindexを返す。閉じていなければ末尾を返す。

    単一引用符の中にescapeは無い。二重引用符の中では`\\`が次の1文字をescapeする。

    **閉じていない場合は末尾まで引用の中として扱う。**引用の中の改行で切らないため、
    その段は`tokenize`が語に分けられない段になる（扱いは`unreadable_command_reason`が決める）。
    """
    quote = command[index]
    index += 1
    length = len(command)
    while index < length:
        char = command[index]
        if quote == '"' and char == "\\" and index + 1 < length:
            index += 2
            continue
        if char == quote:
            return index + 1
        index += 1
    return length


def _heredoc_delimiter(command, index):
    """`<<`（と続く`-`）の直後からdelimiter語を読み、`(語, 次のindex)`を返す。

    `<<EOF`／`<<'EOF'`／`<<"EOF"`／`<<\\EOF`／`<< EOF`を読む。
    **引用符とbackslashを外した値が、終端行と照合する語である。**

    delimiter自身が引用符やbackslashを含む形（bashは許す）は読み違える。
    その場合は終端行が見つからないため、`_skip_heredoc_bodies`が**1文字も捨てない。**

    **空のdelimiter（`<<''`／`<<""`）はheredocとして扱わない。**bashは空行を終端として
    bodyを読むが、こちらはbodyを落とさず**commandとして検査する。**過検出の側であり、
    取り落としにはならない。
    """
    length = len(command)
    while index < length and command[index] in " \t":
        index += 1
    word = []
    while index < length and command[index] not in DELIMITER_END:
        char = command[index]
        if char in "'\"":
            end = _closing_quote(command, index)
            closed = end - 1 > index and command[end - 1] == char
            word.append(
                command[index + 1:end - 1] if closed else command[index + 1:end]
            )
            index = end
            continue
        if char == "\\" and index + 1 < length:
            word.append(command[index + 1])
            index += 2
            continue
        word.append(char)
        index += 1
    return "".join(word), index


def _skip_heredoc_bodies(command, index, pending):
    """開いているheredocのbodyを読み飛ばし、次のcommandが始まるindexを返す。

    `pending`は開いた順のdelimiterと、`<<-`かどうか（終端行の先頭tabを無視する）。

    **1つでも終端行が見つからなければ、1文字も捨てずに元の位置を返す。**bashはEOFまで
    bodyとして読むため、捨てる方がbashに近い。それでも捨てないのは、**`<<`をheredocと
    読み違えた場合に残りの行すべてが検査から消えるためである**（`echo $((1 << 2))`の`<<`は
    delimiterを`2`と読み、終端行は現れない。`(( i <<= 1 ))`ではdelimiterが`=`になる）。
    読み違えたときに門が黙るより、**終端行の無い壊れたcommandで、実行されない行を検査する側へ
    倒す。**`cat <<A <<B`でAだけ終端している場合も、**Aのbodyごと検査する**（途中まで捨てると、
    どこまで捨てたかで判定が変わる）。

    **倒し切れてはいない。**読み違えたdelimiterと同じ行が後に現れると、そこまでを落とす。
    `echo $((1 << 2))`改行`git push origin develop`改行`2`では、delimiterを`2`と読み、
    3行目の`2`が終端行に見えるため、**bashが実行するpushが検査から消える**
    （2026-09-14に実測。bashは`git push`を起動し、`2: command not found`で終わる）。
    **門が黙る側の乖離である。**
    """
    length = len(command)
    cursor = index
    for delimiter, strip_tabs in pending:
        found = False
        while cursor < length:
            end = command.find("\n", cursor)
            line = command[cursor:length if end == -1 else end]
            cursor = length if end == -1 else end + 1
            if (line.lstrip("\t") if strip_tabs else line) == delimiter:
                found = True
                break
        if not found:
            return index
    return cursor


# 語頭とみなす直前の文字。bashは**語頭の**`#`だけをコメントの開始として読む
# （`sed -e s/a/b/#x`の`#`は語の中であり、コメントにならない）。
# **語の区切りだと確かめた文字だけを入れる。**入れ過ぎると、コメントでない`#`から行末までを
# 捨てて**呼び出しを取り落とす**（門が黙る側である）。入れ足りない場合は、コメントの中の語を
# commandとして数える（過検出の側である）。**迷う文字は入れない。**
#
# - `{`／`}`／`!`は語の区切りではない。入れると`test ${#x} -gt 0 && git push origin develop`と
#   `echo ${x}#1 && git push …`の`push`を取り落とす
# - `)`は形で意味が変わる。`echo $(date)#x`の`#`はコメントにならないが、
#   `(echo hi)#x`の`#`はコメントになる（どちらも実測）。**字句では区別できないため入れない**
# - `(`／`<`／`>`も同じ理由で入れない
#
# **`SEPARATORS`は`shlex`の語単位の区切りであって文字単位の語境界ではない。同じ集合を使わない。**
WORD_BREAKS = frozenset(" \t;&|")


def _at_word_start(current):
    """これまで積んだ segment の末尾から、次の文字が語頭かを判定する。

    **escapeした文字の直後は語頭にしない。**`echo a\\ #b`の`a #b`は1語であり、
    bashはこの`#`をコメントにしない。
    """
    if not current:
        return True
    chunk = current[-1]
    if len(chunk) == 2 and chunk[0] == "\\":
        return False
    return chunk[-1] in WORD_BREAKS


def segments(command):
    """commandを、**引用の外の改行**で粗く分ける。

    **改行はcommandの区切りである。**`shlex`は改行を空白へ潰すため、分けずに渡すと
    2行目以降の語がcommand位置から消える（#389）。

    **1要素が1 commandだとは限らない。**`;`／`&&`／`||`／`|`では分けない。
    それらは語の側で`SEPARATORS`が見る（`_invocations_in`）。
    `cat x && git push origin develop`は1つのsegmentのままである。

    **実行されるかは判定しない。**`if false; then`改行`git push origin develop`改行`fi`は、
    条件が偽なら走らないが呼び出しとして返す。`cat x && git push`の短絡と同じ扱いであり、
    **字句だけで見る側の過検出である。止める門としては安全側に出る。**
    **証拠として読む側では安全側ではない。**`stop_claim_guard.py`は`git push`を
    「やった証拠」として読むため、**走らなかったpushを証拠として数える。向きは呼び出し側で決まる。**
    **回数も判定しない。**`for i in 1 2; do`改行`git push origin develop`改行`done`を
    bashは2回実行するが、返すのは1件である（2026-09-14に実測）。
    **呼び出し側は「何回走るか」をこの戻り値から読めない。**現在の呼び出し側はいずれも
    有無だけを見ている。
    1行で書いた`if false; then git push origin develop; fi`は、止める側だけが拾う（`invocations`）。

    切るのは**引用の外の改行だけ**である。`\\`による行継続は、bashと同じく
    `\\`と改行を消して繋ぐ（**残すと`shlex`が改行を1語として返し、引数の位置がずれる**）。
    **二重引用符の中の`\\`改行は残す。**bashは消して1行へ繋ぐ。**command位置の判定は変わらないが、
    引数の文字列は違う**（`shlex`は引用の中では`\\`を残すため、`\\`と改行の2文字になる。実測）。
    **本文を読む判定は取り落とす側へ出る**（`--body "@coderabbitai \\`改行`full review"`は
    bashでは1行に繋がるが、`coderabbit_gate.py`は拾わない）。合わせないのは、**引用の中の展開を
    再現しないという方針による。**
    **引用の外で開いたheredocのbodyは落とす。**bashが実行しないものを呼び出しとして
    数えないためであり、body の中の引用符で`tokenize`が失敗して**後続のcommandまで
    検査できなくなるのを避けるためでもある**（`<<'EOF'`のbodyに`'`が1つあるだけで起きる）。
    **引用の中へ入ったbodyは落とさない**（`--body "$(cat <<'EOF' … EOF)"`）。引用ごと1語として
    残るため、**本文を読む判定（`coderabbit_gate.py`の語の照合）はそこを見る。**
    終端行が無い場合の扱いは`_skip_heredoc_bodies`が持つ。

    **「bashが実行しない」が成り立つのは、bodyを受け取る側がそれをcommandとして実行しない
    場合だけである。**`bash <<'EOF' … EOF`／`sh <<EOF`／`ssh host <<EOF`のbodyは実行される。
    **この形では落とした側が正しくない。**`bash <<'EOF'`改行`cd x ; git push origin develop`改行`EOF`は、
    bashがpushを実行するのに呼び出しとして返さない（2026-09-14に実測）。
    **落とす対象をcommandの綴りで絞ってはいない。**`cat`だけを落とす形にすると、
    別名や絶対pathで書いた`cat`を落とし損ね、bodyの引用符で`tokenize`が失敗する側へ戻る。
    **門が黙る側の乖離である。**

    **語頭の`#`から行末までは落とす。**bashと同じ扱いである（残すと
    `git push origin main # develop`の`develop`をrefspecとして数える）。

    採らなかった案:

    - **各hookで`\\n`で切る**。同じ判定を
      **`invocations`を使うhookの数だけ複製することになる。**加えて素朴に切ると、`git commit -m "題\\n\\n本文" && git push`の
      引用符が途中で切れて`tokenize`が失敗し、**同じcommandのpushを取り落とす。**
      `cat > doc.md <<'EOF'`のbodyに書いた`git push origin develop`は、
      **bashが実行しないのに呼び出しとして数える。**誤検知はhookそのものを
      無効化される側の失敗である
    - **`shlex`の設定で改行を語として出す**（`punctuation_chars="\\n"`かつ
      `whitespace=" \\t"`）。実測し、`['cat', 'x', '\\n', 'git', ...]`が
      得られることは確かめた（**採らなかった案であり、testは持たない**）。採らないのは、**`tokenize`をhookが共有しており**、区切りの定義が変わると
      それらの判定まで動くためである。**heredocのbodyもtokenizeの前に落とせない。**
    """
    found = []
    current = []
    pending = []
    index = 0
    length = len(command)
    while index < length:
        char = command[index]
        if char == "\\" and index + 1 < length:
            if command[index + 1] == "\n":
                # 行継続。**bashは`\`と改行を消して1行へ繋ぐ。**残すと`shlex`が
                # `\`を次の1文字のescapeとして読み、改行を次の語の中の文字にする。
                # `git push \`改行`origin develop`は`['git', 'push', '\norigin', 'develop']`
                # となり、**`origin`が第1引数の位置から外れる**
                # （2026-09-12に実測。2026-09-14に同じ版で再測した）。
                index += 2
                continue
            current.append(command[index:index + 2])
            index += 2
            continue
        if char in "'\"":
            end = _closing_quote(command, index)
            current.append(command[index:end])
            index = end
            continue
        if command.startswith(HERESTRING_OPERATOR, index):
            current.append(HERESTRING_OPERATOR)
            index += len(HERESTRING_OPERATOR)
            continue
        if command.startswith(HEREDOC_OPERATOR, index):
            start = index
            index += len(HEREDOC_OPERATOR)
            strip_tabs = index < length and command[index] == "-"
            if strip_tabs:
                index += 1
            delimiter, index = _heredoc_delimiter(command, index)
            current.append(command[start:index])
            if delimiter:
                pending.append((delimiter, strip_tabs))
            continue
        if char == "#" and _at_word_start(current):
            # bashは語頭の`#`から行末までをコメントとして落とす。**同じに扱う。**
            # 残すと、`git push origin main # develop`の`develop`をrefspecとして数える
            # （このhookが`main`へのpushを`develop`へのpushとして拒否する）。
            end = command.find("\n", index)
            index = length if end == -1 else end
            continue
        if char == "\n":
            found.append("".join(current))
            current = []
            index = _skip_heredoc_bodies(command, index + 1, pending)
            pending = []
            continue
        current.append(char)
        index += 1
    found.append("".join(current))
    return [segment for segment in found if segment.strip()]


def invocations(command, program, glued_separators=True):
    """`program`の呼び出しごとに、続く引数の並びを返す。

    `cd x && gh pr create ...`は拾い、`echo gh pr create ...`は拾わない。

    **`segments`で分けてから見る。**改行で区切った2行目以降も呼び出しである。

    `glued_separators`が真なら、前の語に付いた`;`／`&&`／`||`／`|`で区切って見つかった
    呼び出しのうち、空白だけで分けたときに無いものを、**全行の前の呼び出しの後ろに足す**（`_split_glued_separators`。
    #833）。**空白だけで分けた呼び出しは、引数も含めてそのまま全部残る。**まったく同じ
    呼び出しは足さない。**置換の中かどうかは見ない。**置換の中の`|`／`;`で切れた呼び出しも足すので、
    欠けたoptionを理由に止めすぎることがある。denyの文は、置換の中で切れたとは書かない。置換の中で
    `|`／`;`を使わない書き方（先に変数へ入れる、`--body-file`にfileを渡す）にすれば通る。
    置換の切れ目は見分けない。見分ける手当ては、置換の書き方ごとに別の形で外れるためである。
    足した分は引数が欠けることがあるので、止める側の hook だけが使う。
    「やった証拠」として数える側（`stop_claim_guard.py`）は偽を渡す。多く数えると、主張を
    通しやすい向きに倒れるためである。
    **予約語（`RESERVED_BEFORE_COMMAND`）を飛ばすのは、足す側の読み方だけである**。止める側は
    1行の`if gh ...; then`の`gh`も拾い、証拠として数える側は`while false ; do gh pr merge 5 ; done`を数えない。
    """
    found = []
    added = []
    after_reserved = []
    for segment in segments(command):
        plain = _invocations_in(segment, program)
        found.extend(plain)
        if glued_separators:
            glued = _split_glued_separators(segment)
            split = [args for args in _invocations_in(glued, program) if args not in plain]
            added.extend(split)
            after_reserved.extend(
                args for args in _invocations_in(glued, program, reserved=True)
                if args not in plain and args not in split
            )
    # 足した分は、全行の前の呼び出しの後ろに置き、予約語の後ろで見つけた分はさらに後ろに置く。
    # 最初に見つかった呼び出しで決める hook（`branch_base_guard.py`）の判断を、足した呼び出しが変えないためである。
    return found + added + after_reserved


def split_invocations(command, program):
    """区切りをすべて分けた読み方だけで、`program`の呼び出しを1つずつ返す。数えるために使う。

    `invocations`は、同じ呼び出しを2つの形で返すことがある。
    """
    return [args for segment in segments(command)
            for args in _invocations_in(_split_glued_separators(segment), program, reserved=True)]


def _invocations_in(command, program, reserved=False):
    """改行を含まない1つのcommandから、`program`の呼び出しを取り出す。`reserved`は`_stages`へ渡す。"""
    return [args for head, args, _ in _stages(tokenize(command), program, reserved=reserved)
            if is_program(head, program)]


# bash が代入として読む語（名前は英字か`_`で始まり、添字を付けてよい）。`${GH:=gh}`のような展開は
# 代入ではない。決められない段の判定（`unreadable_command_reason`）だけが使う（#983）。
ASSIGNMENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*(\[[^]]*\])?\+?=")


def _loose_assignment(token):
    """`invocations`が代入として読み飛ばす語（`=`を含み、`-`で始まらない語）。"""
    return "=" in token and not token.startswith("-")


def _stages(tokens, program=None, assignment=_loose_assignment, reserved=False):
    """語を`SEPARATORS`で段に分け、各段の`(command位置の語, 後ろの語, 段を切った区切り)`を返す。

    最後の段の区切りは`None`である。
    command位置の語は、前置語（`TRANSPARENT_PREFIXES`）と代入（`assignment`に合う語）の後ろの最初の語
    である。`reserved`が真なら、後ろにcommandが来る予約語（`RESERVED_BEFORE_COMMAND`。`time`の`-p`を含む）も
    続くかぎり飛ばす。`program`に当たる語は、前置語や代入の形でもcommand位置の語とする。
    """
    skipped = RESERVED_BEFORE_COMMAND if reserved else frozenset()
    head = None
    args = []
    previous = None
    for token in tokens:
        if token in SEPARATORS:
            if head is not None:
                yield head, args, token
            head, args = None, []
        elif head is not None:
            args.append(token)
        elif (program is not None and is_program(token, program)) or not (
            token in TRANSPARENT_PREFIXES or token in skipped or assignment(token)
            or (reserved and token == "-p" and previous == "time")
        ):
            head = token
        previous = token
    if head is not None:
        yield head, args, None


# commandの先頭でだけ区切りになる語。引数の位置では、bash はただの字として渡す。
LEADING_SEPARATORS = frozenset({"{", "}", "!"})

# 読めない command を止めるときに、AI へ返す直し方。
REWRITE = ("gh か git の呼び出しを別の command に分け、展開をやめて字のまま書いて打ち直す。"
           "script や別の file に移して通さない。直せなければ、止まって知らせる。")

# 引用と、`\\`で消した字。
_QUOTED_TEXT = re.compile(r"""'[^']*'|"(?:[^"\\]|\\.)*"|\\.""", re.DOTALL)


def doubtful_separator_reason(command, program, subcommands=None):
    """`program`の引数を、区切りでない`SEPARATORS`の語で切ったおそれがあれば、止める理由を返す。

    見るのは、`program`の段を切った`LEADING_SEPARATORS`の語と、その段にある、引用か`\\`で書いた
    `SEPARATORS`の語である。引数だったかは決めない。語に分けられない段は見ない。
    `subcommands`を渡せば、その subcommand の段と、subcommand の前で切れた段だけを見る。
    """
    quoted = "\0"  # 引用で書いた区切りの印。bash の command には入らない字である。
    for segment in segments(command):
        segment = _split_glued_separators(segment)
        tokens = _words(segment)
        if not tokens:
            continue
        written = re.split(r"[ \t\r\n]+", _QUOTED_TEXT.sub("_", segment).strip(" \t\r\n"))
        tokens = [quoted if token in SEPARATORS and token != raw else token
                  for token, raw in zip(tokens, written, strict=True)]
        for head, args, end in _stages(tokens, program, reserved=True):
            if not is_program(head, program) or not (end in LEADING_SEPARATORS or quoted in args):
                continue
            rest = skip_global_options(args, program)
            if subcommands is None or not rest or rest[0] in subcommands:
                return (f"{program} の引数の位置に、区切りにも引数にも読める語（単独の`{{`・`}}`・`!`か、引用した"
                        "区切り）があり、引数がどこまでかを字句で決められないので止める。"
                        "その語を除くか、本文なら file で渡す。" + REWRITE)
    return None


# `gh`の語と、GitHubのAPIの宛先。`_mentions`で当てる。大文字と小文字は区別しない。
# 見落とすより多めに拾う側に倒し、前後が英数字でなければ語と数える。`GIT_WORD`も同じ。
GH_WORD = re.compile(r"(?<![a-z0-9])gh(?![a-z0-9])|api\.github\.com", re.IGNORECASE)

# `git`の語と、git の hook が引数を見る操作の語（各 hook の`CHECKED_SUBCOMMANDS`と、hook の場所の設定）。
GIT_WORD = re.compile(r"(?<![a-z0-9])git(?![a-z0-9])", re.IGNORECASE)
CHECKED_GIT_WORD = re.compile(
    r"(?<![a-z0-9])(?:checkout|clean|commit|config|push|reset|restore|switch)(?![a-z0-9])|core\.hookspath",
    re.IGNORECASE)

# 引数を読むだけの command の置換を、変数に入れる代入（`n=$(basename "$f")`）。ここに無い形は止める側に残す。
# 引用と`\\`で消した字は先に読み飛ばすので、代入に当たるのは引用の外だけである。引数には、置換・区切り・
# redirect・`\\`を認めず、`$`は`$名前`と`${名前}`（英数字と`_`だけ）に限る。代入の後ろは、段の終わりか区切りに限る。
_PLAIN_VARIABLE = r"\$(?:[A-Za-z_]|\{[A-Za-z_][A-Za-z0-9_]*\})"
READING_ASSIGNMENT = re.compile(
    r"""'[^']*'|"(?:[^"\\]|\\.)*"|\\."""
    r"""|(?<![^\s;&|])([A-Za-z_]\w*\+?=\$\()(?:basename|cat|dirname|echo|readlink|realpath)\s"""
    rf"""(?:[^()`&|;<>"'\\$]|{_PLAIN_VARIABLE}|"(?:[^"`\\()$]|{_PLAIN_VARIABLE})*"|'[^']*')*\)"""
    r"""(?=\s*(?:[;|]|&&|\Z))""", re.DOTALL)


def _without_reading_assignments(segment):
    """`READING_ASSIGNMENT`の代入を、何もしない`true`に替えた段を返す。

    残りはそのまま見る。確認が消えるのは、代入を`true`と書いても確認なしで通る段だけである。
    """
    return READING_ASSIGNMENT.sub(lambda match: "true" if match[1] else match[0], segment)


def unreadable_command_reason(command):
    """gh の呼び出しか、その引数がどこまでかを字句で決められない段があれば、止める理由を返す（#983）。

    **読めないだけでは止めない。**`gh`の語かGitHubのAPIの宛先（`GH_WORD`）か、`git`の語と git の hook が見る
    操作の語（`CHECKED_GIT_WORD`）の両方が、commandのどこかに在るときだけ理由を返す。

    段の読み方は`invocations`と同じである（`segments`と、前の語に付いた区切りを分けた形）。
    `gh`か`git`を並べた中括弧（`_BRACED_PROGRAM`）があれば止める。
    **ほかに理由を返すのは3つの段だけである。**command位置の語に`$`かbacktickがある段（展開で決まる語）、
    `shlex`が語に分けられない段、gh の引数を区切りと読み違えたおそれのある段
    （`doubtful_separator_reason`）である。引用符と`\\`で崩した語は`shlex`が外し、`invocations`が拾う。
    展開として見るのは、command位置の語のうち`$`かbacktickを含むものだけである（ほかの字による展開と
    aliasは見ない）。command位置の語のほか（引数、別のcommandへ文字列で渡す呼び出し）も見ない。
    command位置の語は、引用の外の改行と`SEPARATORS`の語（`;`・`&&`・
    `||`・`|`は前の語に付いていても）で分けた各段で、前置語（`TRANSPARENT_PREFIXES`の語そのもの）と
    代入（`ASSIGNMENT`）を除いた最初の語である。区切りを分けた形では予約語も除く（`invocations`と同じ）。
    そこに前置したredirectや前置語のoptionが来ると、それをcommand位置の語と読み、後ろの語は見ない。
    commandのどこにも`gh`の語（`GH_WORD`）が無ければ、引数を読むだけのcommandの置換を入れる代入は、
    `true`と読む（`_without_reading_assignments`）。
    """
    has_gh = _mentions(command, GH_WORD)
    if not has_gh and not (_mentions(command, GIT_WORD) and _mentions(command, CHECKED_GIT_WORD)):
        return None
    if _BRACED_PROGRAM.search(_hide_quoted(command)):
        return "gh か git の語が中括弧の中にあり、呼び出しかを字句で決められないので止める。" + REWRITE
    for segment in segments(command):
        if not has_gh:
            segment = _without_reading_assignments(segment)
        for part, reserved in ((segment, False), (_split_glued_separators(segment), True)):
            tokens = _words(part)
            if tokens is None:
                return ("語に分けられない段があり（`$'…'`の中の`\\'`など）、gh か git の呼び出しかを字句で"
                        "決められないので止める（#983）。" + REWRITE)
            heads = [head for head, _, _ in _stages(tokens, assignment=ASSIGNMENT.match, reserved=reserved)
                     if "$" in head or "`" in head]
            if heads:
                return (f"command の位置の語 `{heads[0]}` が展開（`$`・backtick）で決まり、gh か git の呼び出しかを"
                        "字句で決められないので止める（#983）。" + REWRITE)
    return doubtful_separator_reason(command, "gh")


# `git`／`gh`は、subcommandの前にglobal optionを取れる（`git -C <path> log`／
# `git -c key=value reset`／`gh --repo <owner/repo> pr list`）。**値を伴うものと
# 伴わないものを分ける。**取り違えると、値の方をsubcommandの語として読む。
GLOBAL_VALUE_OPTIONS = {
    # `--git-dir`／`--work-tree`／`--namespace`／`--config-env`／`--super-prefix`は値を次の語で
    # 取れる（`--git-dir=X`の形も取れる。git 2.34.1で確認）。**1語として飛ばすと値の方をsubcommandとして読み、
    # `git --git-dir X push`のsubcommandを読み落とす**。
    # `--attr-source`と`--shallow-file`も値を次の語で取れる（git 2.43.0で確認）。無いと
    # `git --attr-source HEAD commit --no-verify`の`HEAD`をsubcommandと読み、commitの検査を飛ばす。
    # git のすべての版の option を網羅したとは確かめていない。
    "git": ("-C", "-c", "--git-dir", "--work-tree", "--namespace", "--config-env", "--super-prefix",
            "--attr-source", "--shallow-file"),
    "gh": ("--repo", "-R"),
}

# 値を取らないglobal option。**`-p`は`git`では`--paginate`である**（subcommandの
# `-p`とは別物であり、subcommandより前に現れたものだけをここで読む）。
GLOBAL_FLAGS = {
    "git": ("-p", "-P", "--paginate", "--no-pager", "--bare"),
    "gh": (),
}


# 知らない`--`始まりの語を飛ばさず、そこで止める program（#874）。**gh は`--method POST`の
# ように値を取る長い option を subcommand より前でも受け付け、実行する**（gh 2.106.0 で
# `gh --method GET api …`を実測、2026-12-01）。1語として飛ばすと値の`POST`を先頭の語として
# 読み、`gh_misplaced_option_hides`が隠れた`api`を見つけず、秘密の検査が抜ける。
# 止めると先頭が`-`で始まる語のまま残り、隠れた組として止まる（止めすぎの側）。
STOP_AT_UNKNOWN_LONG = frozenset({"gh"})


def _global_prefix(tokens, program):
    """global optionの並びを読み、`(subcommandが始まるindex, 値の対応)`を返す。

    **`-C`は重ねるとつなぐ。**gitは相対pathの`-C`を前の`-C`からの相対で解決するため、
    `git -C a -C b`は`a/b`を指す（絶対pathならそこから始め直す。空の`-C ""`は何も変えない）。
    **最後の値だけを残すと、別のtreeを検査する**（#472）。それ以外のoptionは、
    複数回現れたら最後の値を残す。

    `--git-dir=X`のように値を`=`でつないだ1語も、値として読む。
    """
    value_options = GLOBAL_VALUE_OPTIONS.get(program, ())
    flags = GLOBAL_FLAGS.get(program, ())
    values = {}
    index = 0
    while index < len(tokens):
        token = tokens[index]
        if token in value_options:
            if index + 1 < len(tokens):
                _record_value(values, token, tokens[index + 1])
            index += 2
            continue
        name, separator, value = token.partition("=")
        if separator and name.startswith("--") and name in value_options:
            _record_value(values, name, value)
            index += 1
            continue
        if token in flags or (token.startswith("--") and program not in STOP_AT_UNKNOWN_LONG):
            index += 1
            continue
        break
    return index, values


def _record_value(values, option, value):
    """global optionの値を`values`へ入れる。`-C`だけは前の値とつなぐ。"""
    if option == "-C":
        if value == "":
            return
        previous = values.get(option)
        values[option] = os.path.join(previous, value) if previous else value
        return
    values[option] = value


def skip_global_options(tokens, program):
    """`program`の引数から、subcommandより前に来るglobal optionを読み飛ばす。

    `invocations`が返す引数の並びは、subcommandから始まるとは限らない。
    `git -C path reset --hard`は`["-C", "path", "reset", "--hard"]`であり、
    **先頭の語だけを見るhookはこの形を取り落とす。**

    **値を伴うoptionは2語、それ以外の`--`始まりと`GLOBAL_FLAGS`は1語として飛ばす。**
    ただし`STOP_AT_UNKNOWN_LONG`の program（gh）では、知らない`--`始まりで止める（#874）。
    値を伴う側を先に見る。逆にすると`gh --repo x pr list`の`x`をsubcommandと読む。

    **2つ目のhookが同じ読み飛ばしを要った時点で、複製ではなくここへ置く**
    （このmoduleの「同じ判定を各hookへ複製しない」）。`-C`だけを知る形では、
    **`git --no-pager reset --hard`と`git -c key=value reset --hard`のsubcommandを取り落とす。**
    **私有の版を残さない。**

    **subcommandを位置で読むhookは、ここを使う**
    （`gh_metadata_guard.py`／`coderabbit_gate.py`／`stop_claim_guard.py`／`branch_base_guard.py`）。使わないと、**`gh --repo o/r pr create`で
    `deny`が素通りする**（2026-09-17に実測）。
    """
    index, _ = _global_prefix(tokens, program)
    return list(tokens[index:])


def global_option_value(tokens, program, option):
    """subcommandより前に指定されたglobal optionの値を返す。無ければ`None`。

    `git -C <path> push`の`<path>`を取る。**`skip_global_options`と同じ走査を使う。**
    別々に書くと、飛ばす語と値を取る語の定義が2つになる。
    """
    _, values = _global_prefix(tokens, program)
    return values.get(option)


def gh_repeated_repo_reason(command, heads):
    """`heads`の組の`gh`の1つに repository の指定が2つ以上あれば、止める理由を返す。無ければ`None`。

    どの指定が効くかは読み解かない。`--repo`と`-R`の形の語は、ほかの option の値の位置にあっても数える
    （止めすぎの側）。前の語に付いた区切りを分けた形だけで数え、後ろの command の指定を合わせない。
    """
    for segment in segments(command):
        for args in _invocations_in(_split_glued_separators(segment), "gh", reserved=True):
            named = [arg for arg in args if arg.split("=", 1)[0] == "--repo" or arg.startswith("-R")]
            if len(named) > 1 and gh_command_head(skip_global_options(args, "gh")) in heads:
                return ("`--repo`／`-R`が2つ以上あり、どの repository への操作かを決められないので止める。"
                        "repository の指定を1つにして打ち直す。")
    return None


# close と merge で、次の語が文になる option。
GH_TEXT_OPTIONS = ("--comment", "-c", "--body", "-b", "--subject", "-t")


def gh_repo_variable_reason(command, heads):
    """`GH_REPO`か`GH_REPO=…`の語と`heads`の組の`gh`が同じ command にあれば、止める理由を返す。

    語は引用を外して見る。文の途中の字、値を読む`$GH_REPO`、`gh`へ渡す文（`GH_TEXT_OPTIONS`の値）は数えない。
    """
    calls = split_invocations(command, "gh")
    words = [word for segment in segments(command) for word in tokenize(_split_glued_separators(segment))]
    texts = [value for call in calls for option, value in zip(call, call[1:]) if option in GH_TEXT_OPTIONS]
    named, given = (sum(bool(re.match(r"[({]*GH_REPO(?:\+?=|$)", word)) for word in part) for part in (words, texts))
    if named > given and any(
            gh_command_head(args) in heads or gh_misplaced_option_hides(args, heads)
            for args in (skip_global_options(call, "gh") for call in calls)):
        return ("`GH_REPO`が同じ command にあり、どの repository への操作かを決められないので止める。"
                "`GH_REPO`をやめ、`--repo`で指定して打ち直す。")
    return None


# gh の subcommand の別名（gh 2.106.0 の、組ごとの `--help` の ALIASES で確かめた。#873・#874）。
# hook が照らす組のうち、別名を持つのは create だけだった。**別名のまま照らすと、
# 元の組の検査が掛からない。**新しく組を照らす hook は、その組の ALIASES を見て、ここへ足す。
GH_SUBCOMMAND_ALIASES = {("pr", "new"): ("pr", "create"), ("issue", "new"): ("issue", "create"),
                         ("release", "new"): ("release", "create"), ("gist", "new"): ("gist", "create")}

# 作業 directory を移る command の語。同じ command にあれば、相対 path の基準を決められない。
MOVE_WORD = re.compile(r"(?<![\w./-])(?:cd|pushd)(?![\w./-])")


def without_quotes(command):
    """引用符、`\\`、行継続を除いた字を返す。語に分けず、字が在るかだけを見る判定に使う。"""
    return re.sub(r"\\\n|[\"'\\]", "", command)


def _mentions(command, word):
    """`word`があるかを返す。書いたままの字、引用符と`\\`を除いた字、escape（`\\n`など）を空白にした字で見る。"""
    spaced = re.sub(r"\\(?:x[0-9a-fA-F]{1,2}|[0-7]{1,4}|.)", " ", command)
    return any(word.search(text) for text in (command, without_quotes(command), spaced))


def changes_directory(command):
    """作業 directory を移る語があるかを返す。書いたままの字と、引用符と`\\`を除いた字の両方で見る。"""
    return any(MOVE_WORD.search(text) for text in (command, without_quotes(command)))


def gh_command_head(args, length=2):
    """global option を外した後の `gh` の `args` から、先頭の組を別名を解いて返す。"""
    head = tuple(args[:length])
    return GH_SUBCOMMAND_ALIASES.get(head, head)


# gh の group と subcommand の名前の形（`pr`、`merge`、`item-edit`）。
SUBCOMMAND_WORD = re.compile(r"[a-z][a-z0-9-]*")


def _hides_subcommand(word):
    """subcommand の位置にあって、hook が subcommand として読めない語かを返す。

    **隠す語を並べず、subcommand の形をしていない語をすべて隠す語と見なす**（#874）。
    並べる形では、`-` で始まる option、空の語（`gh pr "" merge`）、`$''`（`shlex` は `$` の
    1語にするが、bash は空の引数にして gh に渡す）と、見つかるたびに足すことになり、
    抜けが続く。このうち option と空の語以外は、`_unreadable` でその場で止める。hook が照らす組の名前（`pr`、`merge`、`item-edit`、`api` など）は、どれも
    `SUBCOMMAND_WORD` の形をしている。
    """
    return SUBCOMMAND_WORD.fullmatch(word) is None


# `gh_misplaced_option_hides` が、どの組かを決められないまま止めたときに返す値。
UNREADABLE = ("?",)


def _unreadable(word):
    """subcommand の位置にあって、shell の引用や展開で別の語に変わりうる語かを返す（#874）。

    subcommand の形をしていない語のうち、空の語と `-` で始まる option を除いたもの。
    空の語と option は、後ろに照らす組の語を探す（`gh pr "" view`、`gh --version` を通すため）。
    """
    return _hides_subcommand(word) and word != "" and not word.startswith("-")


def gh_misplaced_option_hides(args, commands):
    """global option を外した後の `gh` の `args` が、照らす組を option の陰に隠しているかを返す。

    `commands` は、hook が照らす組（`("pr", "merge")` のような2語か、`("api",)` のような1語）。
    照らす組の別名（`GH_SUBCOMMAND_ALIASES`）も、ここで足して探す。隠れていれば、
    見つかった組を返す。無ければ `None`。

    **gh の解釈を当てに行かず、止める側に倒す**（#873・#874。判断：TL）。次の形では、
    先頭の語が照らす組にならず、hook が command を見分けられなかった。

    - `gh -Ro/r pr merge`：値を続けた `-Ro/r` を `skip_global_options` が global option と
      読まないので、先頭が `-` で始まる語のまま残る。
    - `gh pr -R o/r merge`：group（`pr`）と subcommand（`merge`）の間に option がある。
    - `gh --method POST api …`：値を取る長い option が前にある（gh は実行する）。
      `_global_prefix` が gh では知らない `--` 始まりで止めるので、先頭の形として捕まる。
    - `gh pr "" merge`：group と subcommand の間に空の引数がある。
      **subcommand の形をしていない語は、すべて option と同じに扱う**（`_hides_subcommand`）。
    - `gh pr $'' merge`、`gh pr $'merge'`、`gh pr {merge,}`：subcommand の位置（先頭の語と、
      照らす group の直後の語）に、shell が展開しうる語がある。後ろを探さずに `UNREADABLE` を
      返す（`_unreadable`）。先頭の語には照らす組かどうかを問わず掛けるので、`gh $'repo' view`、
      `gh Pr list`、`gh 5` のような読むだけの command も止まる（止めすぎの側）。

    gh 2.106.0 は、いずれの形も受け付けて実行する（2026-12-01 に実測。#874。`gh pr -R o/r list`、
    `gh -Ro/r pr list`、`gh --method GET api …`、`gh pr "" view`。最後のものは空の語を
    「今の branch の PR」として読んだ）。`gh -Ro/r api …` と `gh "" pr list` は gh が拒むが、
    止める側に倒して同じく止める。止めすぎの例の `gh Pr list` と `gh 5` も、gh は
    `unknown command` で拒む（2026-12-01 に実測）。

    **後ろの語は値の位置かどうかを区別せず、わざと広く探す。**group の後の最初の option で
    ない語だけを見ると、`gh pr -R o/r merge` の `o/r` を subcommand と読み、また抜ける。
    そのため次も止まる（止めすぎの側）：`gh -h pr merge`、`gh pr --help merge`、
    `gh pr -R o/r list --search merge`、`gh -Ro/r issue list --label close`。**1語の組
    （`api`）は、先頭が option なら後ろのどこにあっても止める**ので、`gh -Ro/r issue list --search api`
    も止まる。`-R` を subcommand の後ろに置けば通る。

    **shell の引用と展開は再現しない**（このmoduleの冒頭の限界と同じ）。subcommand の位置の
    読めない語は止めるが、command の名前の位置の展開（`$'gh' pr merge`）と、option や空の
    引数の後ろに置いた展開の語（`gh pr -R o/r $'merge'`、`gh -Ro/r pr $'merge'`）は取れない。展開の書き方は数え切れないので、ここで追い切らない
    （#874。判断：TL）。

    **git には要らない。**git 2.43.0 は値を続けた `-C/tmp`・`-ccore.pager=cat` を
    `unknown option` で拒み（2026-12-01 に実測）、group と subcommand の間という位置も無い。
    """
    commands = tuple(commands)
    commands += tuple(alias for alias, target in GH_SUBCOMMAND_ALIASES.items()
                      if target in commands and alias not in commands)
    if not args or any(tuple(args[:len(pair)]) == pair for pair in commands):
        return None
    groups = {pair[0] for pair in commands if len(pair) == 2}
    if _unreadable(args[0]) or (len(args) > 1 and args[0] in groups and _unreadable(args[1])):
        # 後ろに照らす組の語を探さず、その場で止める（#874）。bash は `$'merge'`・
        # `{merge,}`・`comment$''` を `merge`／`comment` に展開して gh に渡すが、`shlex` の
        # 語には組の語が残らないので、探すと見つからずに抜ける。
        return UNREADABLE
    leading_option = _hides_subcommand(args[0])
    for pair in commands:
        if len(pair) == 1:
            if leading_option and pair[0] in args:
                return pair
            continue
        group, subcommand = pair
        option_after_group = len(args) > 1 and args[0] == group and _hides_subcommand(args[1])
        if not (leading_option or option_after_group):
            continue
        if group in args and subcommand in args[args.index(group) + 1:]:
            return pair
    return None


def gh_misplaced_option_reason(hidden):
    """`gh_misplaced_option_hides` が見つけた組について、止める理由の文を返す。

    `UNREADABLE` のときは、subcommand の位置の語を読めないことを書く。

    **command の語を理由に書き写さない**（#874）。隠れた組の前には `--body <本文>` のような
    値が来うるので、書き写すと、`publication_guard_hook.py` が隠すはずの秘密が理由の文に出る。
    """
    if hidden == UNREADABLE:
        return (
            "subcommand の位置に、hook が subcommand として読めない語がある（`$'…'`、`$\"…\"`、"
            "`{…}`、`$` や `\\` を含む語、大文字で始まる語など）。shell はこれを別の語に展開しうるが、"
            "hook は展開を再現しないので、検査が抜ける。group と subcommand は、引用や展開を使わずに"
            "そのまま書く（例 `gh pr merge 5`。#874）。"
        )
    where = (
        f"`{hidden[0]}` の前に、値を続けた `-R`（`-Ro/r`）、`-R`／`--repo` 以外の option、"
        "空の引数のいずれかを置く"
        if len(hidden) == 1
        else f"`{hidden[0]}` の前に、値を続けた `-R`（`-Ro/r`）、`-R`／`--repo` 以外の option、"
        f"空の引数のいずれかを置くか、`{hidden[0]}` と `{hidden[1]}` の間に option や空の引数を置く"
    )
    return (
        f"`gh {' '.join(hidden)}` の前に、hook が subcommand として読めない option や空の引数などの語がある。"
        f"{where}と、hook がこの command を見分けられず、検査が抜ける"
        f"（空白で区切った `-R o/r` と `--repo o/r` は `{hidden[0]}` の前でも読める）。"
        "`-R` などの option は、実行したい subcommand の後ろに置く（例 `gh pr list -R owner/repo`。#873・#874）。"
    )


def command_from(payload):
    """hookの入力から`tool_input.command`を返す。取り出せなければ`None`。

    **payloadがmappingであることを先に確かめる。**妥当なJSONでもmappingでないことがある
    （`[]`／`"text"`／`null`）。**`payload.get`は`AttributeError`を出す。**
    hookが例外で落ちると、止めているはずの判定が走らない。**そしてhookは失敗しても
    静かなため、壊れたことに気付けない。**

    `tool_input`も同じ理由で検査する（`{"tool_input": ["x"]}`という入力がありうる）。

    **戻りが`None`のとき、hookは素通りさせる。**入力を解釈できないことを、
    対象commandの問題として扱わない。**この判断は各hookが変えない。**

    **型検査はここに1つだけ置く。**各hookが同じ形を各自で書くと、検査の抜けがhookごとに生まれる。
    """
    if not isinstance(payload, dict):
        return None
    tool_input = payload.get("tool_input")
    if tool_input is None:
        return None
    if not isinstance(tool_input, dict):
        return None
    command = tool_input.get("command")
    return command if isinstance(command, str) else None
