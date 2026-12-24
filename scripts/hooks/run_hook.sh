#!/bin/sh
# hook を起動し、hook が走れなかったときに黙って通さない（#977 作業リスト8）。
#
# 使い方：sh run_hook.sh <event> <hook の名前>
#   event：pre（PreToolUse）・post（PostToolUse）・stop（Stop）
#   hook の名前：scripts/hooks/ の下の .py を除いた名前（英小字と _ だけ）
#
# Claude Code は、hook が 0 と 2 以外で終わると、止めない誤りとして扱い、tool をそのまま走らせる。
# そのため hook の import の失敗や例外（Python では exit 1）は、検査を黙って外す。この script は、
# 標準入力・標準出力・標準エラーに手を加えずに hook を走らせ、次の終わり方だけをそのまま返す：
#   - 0 と 2：hook の判定。
#   - 3（hook_input.NOTICE）：記録の側の hook（NOTICE_HOOKS）が「知らせるが止めない」ために意図して
#     返す。ほかの hook の 3 は故障として扱う（Windows では abort が 3 で終わる）。
# hook が無い、python3 が無い、それ以外の終わり方、引数が正しくない、のどれかのときは、
#   - pre：ask の JSON を返して exit 0。command を読まない。
#   - post：理由を標準エラーへ出して exit 2（tool は戻らないが、理由が Claude に返る）。
#   - stop：理由を標準エラーへ出して exit 1（止めない誤り）。stop_claim_guard は判定できなければ
#     通す方針であり、Stop の exit 2 は止まり続けるおそれがあるので、止める側には倒さない。
# この script が無いときは、.claude/settings.json の起動の行が同じ側に倒す。
#
# sh の組み込みと python3 の有無の確かめだけを使う。ほかの道具に頼ると、その道具が無いときに
# 新しい黙った通り道になる。
# hook の timeout（.claude/settings.json の timeout）で殺されたときは、この script も
# 一緒に殺されるので、ここでは止める側に倒せない（限界）。

E=$1
N=$2
# NOTICE（3）を意図して返す hook。空白で区切る。
NOTICE_HOOKS=review_record
DIR=${0%/*}
[ "$DIR" = "$0" ] && DIR=.

fail() {
    reason="hook ${N:-?}.py が$1ので、この呼び出しを確かめていない。scripts/hooks/ の hook と .claude/settings.json の起動の行を確かめ、直らなければ PM に知らせる（#977）。"
    case "$E" in
        pre)
            printf '%s\n' "{\"hookSpecificOutput\":{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"ask\",\"permissionDecisionReason\":\"$reason\"}}"
            exit 0
            ;;
        stop)
            printf '%s\n' "$reason" >&2
            exit 1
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

O=$(python3 "$G")
c=$?
if [ "$c" = 3 ]; then
    case " $NOTICE_HOOKS " in
        *" $N "*) ;;
        *) fail "意図しない終わり方（$c）で終わった" ;;
    esac
fi
case "$c" in
    0 | 2 | 3)
        [ -n "$O" ] && printf '%s\n' "$O"
        exit "$c"
        ;;
esac
fail "意図しない終わり方（$c）で終わった"
