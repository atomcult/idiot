# shellcheck shell=sh
# tests/unit/quote.sh - eval_quote round trips
#
# What eval_quote writes (shell_quote, or fish_quote under IDIOT_SHELL=fish)
# must read back as the same value in sh, and in bash, zsh and fish when
# they are installed (the eval file and the host handoff are read by the
# user's shell).

# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"

nl='
'
# name|value pairs, one per line; the value may hold anything but a newline
# (tested on its own below)
values="empty|
spaces|a b  c
single quote|it's
double quote|say \"hi\"
dollar|\$HOME and \${x}
backquotes|\`id\`
one backslash|a\\b
two backslashes|a\\\\b
trailing backslash|ends\\
backslash before a quote|a\\'b
glob|*
semicolon|a; rm -rf x"

# read_back <shell> <quoted>: the value <shell> reads from it, plus "|"
read_back() {
    case "${1}" in
    fish) fish -c "set -l x ${2}; printf '%s|' \$x" 2>&1 ;;
    *) "${1}" -c "x=${2}; printf '%s|' \"\$x\"" 2>&1 ;;
    esac
}

for sh in sh bash zsh fish; do
    have "${sh}" || {
        skip "quote: ${sh} isn't installed"
        continue
    }
    {
        printf '%s\n' "${values}"
        printf 'newline|\n'
    } | while IFS='|' read -r name v; do
        [ "${name}" != newline ] || v="one${nl}two"
        rsh="${sh}"
        [ "${sh}" = fish ] || rsh=bash
        got="$(read_back "${sh}" "$(IDIOT_SHELL="${rsh}" eval_quote "${v}")")"
        if [ "${got}" = "${v}|" ]; then
            ok "quote: ${sh} reads back ${name}"
        else
            fail "quote: ${sh} reads back ${name}: got '${got%|}', want '${v}'"
        fi
    done
done
