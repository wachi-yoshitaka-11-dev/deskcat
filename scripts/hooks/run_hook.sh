#!/bin/sh
# hook を起動し、hook が走れなかったときに黙って通さない（#977 作業リスト8）。
#
# 使い方：sh run_hook.sh <event> <hook の名前>
#   event：pre（PreToolUse）・post（PostToolUse）・stop（Stop）
#   hook の名前：scripts/hooks/ の下の .py を除いた名前（英小字と _ だけ）
#
# Claude Code は、hook が 0 と 2 以外で終わると、止めない誤りとして扱い、tool をそのまま走らせる。
# そのため hook の import の失敗や例外は、検査を黙って外す。この script は、hook の 0 と 2 だけを
# hook の判定としてそのまま返し（標準出力・標準エラー・標準入力に手を加えない）、それ以外では
# 止める側に倒す：
#   - hook が無い、python3 が無い、hook が 0 と 2 以外で終わった、引数が正しくない
#   - pre：ask の JSON を返して exit 0。command を読まない。
#   - post：理由を標準エラーへ出して exit 2（tool は戻らないが、理由が Claude に返る）。
#   - stop：理由を標準エラーへ出して exit 2。入力の stop_hook_active が true のとき（同じ停止で
#     2回目以降）は exit 0 で通し、止まり続けない。
# この script が無いときは、.claude/settings.json の起動の行が同じ側に倒す。
#
# sh の組み込みと python3 の有無の確かめだけを使う。ほかの道具に頼ると、その道具が無いときに
# 新しい黙った通り道になる。
# hook の timeout（.claude/settings.json の timeout）で殺されたときは、この script も
# 一緒に殺されるので、ここでは止める側に倒せない（限界）。

E=$1
N=$2
DIR=${0%/*}
[ "$DIR" = "$0" ] && DIR=.
INPUT=
HAVE_INPUT=

read_input() {
    # 標準入力を、末尾の改行の有無を含めてそのまま INPUT に読む（stop だけ）。
    INPUT=
    while IFS= read -r line; do
        INPUT="$INPUT$line
"
    done
    INPUT="$INPUT$line"
    HAVE_INPUT=1
}

fail() {
    reason="hook ${N:-?}.py が$1ので、この呼び出しを確かめていない。scripts/hooks/ の hook と .claude/settings.json の起動の行を確かめ、直らなければ PM に知らせる（#977）。"
    case "$E" in
        pre)
            printf '%s\n' "{\"hookSpecificOutput\":{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"ask\",\"permissionDecisionReason\":\"$reason\"}}"
            exit 0
            ;;
        stop)
            [ -n "$HAVE_INPUT" ] || read_input
            case "$INPUT" in
                *'"stop_hook_active":true'* | *'"stop_hook_active": true'*)
                    printf '%s\n' "$reason" >&2
                    exit 0
                    ;;
            esac
            printf '%s\n' "$reason" >&2
            exit 2
            ;;
        *)
            printf '%s\n' "$reason" >&2
            exit 2
            ;;
    esac
}

case "$E" in
    pre | post | stop) ;;
    *) fail "不明な event（$E）で起動された" ;;
esac
case "$N" in
    '' | *[!a-z_]*) N=; fail "正しくない名前で起動された" ;;
esac
G="$DIR/$N.py"
[ -f "$G" ] || fail "無い"
command -v python3 >/dev/null 2>&1 || fail "走れない（python3 が無い）"

if [ "$E" = stop ]; then
    read_input
    O=$(printf '%s' "$INPUT" | python3 "$G")
else
    O=$(python3 "$G")
fi
c=$?
case "$c" in
    0 | 2)
        [ -n "$O" ] && printf '%s\n' "$O"
        exit "$c"
        ;;
esac
fail "0 と 2 以外（終わり方 $c）で終わった"
