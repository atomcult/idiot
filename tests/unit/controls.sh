# shellcheck shell=sh
# tests/unit/controls.sh - a file's control characters are shown, not sent
#
# share/common.sh's show_controls turns ESC, BEL, DEL and C1 into \xNN
# text and leaves tabs, newlines and UTF-8 alone. idiot assertion show on
# an assertion whose display-name holds escape sequences prints them as
# text, with no ESC or BEL byte in its output (needs a built idiot-helper
# that does so; skipped without one).

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"

esc="$(printf '\033')"
bel="$(printf '\007')"
got="$(show_controls "$(printf 'a\033[2Jb\007 \302\233x na\303\257ve\tt\nline2\177')")"
want="$(printf 'a\\x1b[2Jb\\x07 \\x9bx na\303\257ve\tt\nline2\\x7f')"
[ "${got}" = "${want}" ] && [ "$(show_controls 'plain words')" = 'plain words' ] &&
    ok "show_controls: control characters become text, the rest stays" ||
    fail "show_controls: got $(printf '%s' "${got}" | od -c | head -n 3)"

t="$(mktemp -d)"
printf 'type: model\nauthority-id: canonical\nseries: 16\nbrand-id: canonical\nmodel: pi5\ndisplay-name: a\033[2Jb\033]0;x\007\narchitecture: arm64\nbase: core24\ntimestamp: 2024-01-01T00:00:00Z\nsign-key-sha3-384: abc\n\nAAAA\n' >"${t}/evil.assert"
h="$(helper_path idiot-helper)" &&
    "${h}" assertion --no-verify "${t}/evil.assert" 2>/dev/null | grep -qF 'a\x1b[2Jb' || h=''
if [ -z "${h}" ]; then
    skip "assertion show: no idiot-helper that shows control characters"
else
    out="$(IDIOT_SHELL=bash FORCE_COLOR=1 idiot assertion show --no-verify "${t}/evil.assert" 2>&1)"
    # idiot's own colours are ESC [ ... m: none of the file's sequences
    printf '%s\n' "${out}" | grep -qF 'a\x1b[2Jb\x1b]0;x\x07' &&
        ! printf '%s' "${out}" | grep -q "${bel}" &&
        ! printf '%s' "${out}" | grep -q "${esc}\\[2J" &&
        ! printf '%s' "${out}" | grep -q "${esc}\\]" &&
        ok "assertion show: escape sequences in a header are printed as text" ||
        fail "assertion show: $(printf '%s' "${out}" | od -c | sed -n '1,12p')"
fi
rm -rf "${t:?}"
