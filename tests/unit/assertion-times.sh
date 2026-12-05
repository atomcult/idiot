# shellcheck shell=sh
# tests/unit/assertion-times.sh - a system-user's since and until
#
# idiot assertion new system-user without a terminal: since an hour ago,
# until 1 day after it, --for <length> instead, --for refused with
# --set until and on other types. Needs an idiot-helper with `draft
# time` (make install, or cargo build --release in tools/); skipped
# without one.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"

h="$(helper_path idiot-helper)" && "${h}" draft time now 1h >/dev/null 2>&1 || {
    skip "assertion times: no idiot-helper with draft time"
    exit 0
}

ef="${TMPDIR:?}/eval"
err="${TMPDIR}/err"
# new <args...>: assertion new system-user's draft on stdout, no terminal
new() {
    : >"${ef}"
    IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash idiot assertion new "$@" --no-edit -o - \
        --set email=a@example.com --set username=alice --set brand-id=acme </dev/null 2>"${err}"
}
# field <name>: a header's value in the draft on stdin
field() { sed -n "s/^  \"${1}\": \"\\(.*\\)\",*\$/\\1/p"; }
# secs <rfc3339>: Unix seconds
secs() { date -u -d "${1}" +%s; }

d="$(new system-user)"
s="$(printf '%s\n' "${d}" | field since)"
u="$(printf '%s\n' "${d}" | field until)"
now="$(date -u +%s)"
if [ -n "${s}" ] && [ -n "${u}" ]; then
    ago=$((now - $(secs "${s}")))
    len=$(($(secs "${u}") - $(secs "${s}")))
    [ "${ago}" -ge 3595 ] && [ "${ago}" -le 3605 ] &&
        ok "assertion times: since defaults to an hour ago" ||
        fail "assertion times: since ${s} is ${ago}s ago"
    [ "${len}" -eq 86400 ] &&
        ok "assertion times: until defaults to 1 day after since" ||
        fail "assertion times: until ${u} is ${len}s after since"
else
    fail "assertion times: no since/until: $(head -n 2 "${err}")"
fi

d="$(new system-user --for 8h)"
s="$(printf '%s\n' "${d}" | field since)"
u="$(printf '%s\n' "${d}" | field until)"
[ -n "${s}" ] && [ $(($(secs "${u}") - $(secs "${s}"))) -eq 28800 ] &&
    ok "assertion times: --for 8h is until 8 hours after since" ||
    fail "assertion times: --for 8h: since '${s}' until '${u}' $(head -n 1 "${err}")"

out="$(new system-user --for 1d --set until=2026-12-31T00:00:00Z)"
rc=$?
[ "${rc}" -ne 0 ] && [ -z "${out}" ] && grep -q 'only one of --for and until' "${err}" &&
    ok "assertion times: --for with --set until fails, writing nothing" ||
    fail "assertion times: --for with until: rc ${rc}, $(head -n 1 "${err}")"

out="$(new system-user --for 1y)"
rc=$?
[ "${rc}" -ne 0 ] && grep -q "not '1y'" "${err}" &&
    ok "assertion times: --for 1y isn't a length" ||
    fail "assertion times: --for 1y: rc ${rc}, $(head -n 1 "${err}")"

: >"${ef}"
IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash idiot assertion new model --for 1d </dev/null 2>"${err}" >/dev/null
rc=$?
[ "${rc}" -ne 0 ] && grep -q 'is for a system-user' "${err}" &&
    ok "assertion times: --for on a model fails" ||
    fail "assertion times: --for on a model: rc ${rc}, $(head -n 1 "${err}")"

# --set since=/until= take a date or (until) a length, as the sheet does
d="$(new system-user --set since=2026-12-01 --set until=30d)"
s="$(printf '%s\n' "${d}" | field since)"
u="$(printf '%s\n' "${d}" | field until)"
[ -n "${s}" ] && [ -n "${u}" ] && [ $(($(secs "${u}") - $(secs "${s}"))) -eq 2592000 ] &&
    ok "assertion times: --set since=<date> and until=<length> become times" ||
    fail "assertion times: --set since=2026-12-01 until=30d: '${s}' '${u}' $(head -n 1 "${err}")"
d="$(new system-user --set since=2026-12-01T10:00:00Z --set until=2026-12-02T10:00:00+00:00)"
[ "$(printf '%s\n' "${d}" | field since)" = 2026-12-01T10:00:00Z ] &&
    [ "$(printf '%s\n' "${d}" | field until)" = 2026-12-02T10:00:00+00:00 ] &&
    ok "assertion times: a given RFC 3339 time is written as given" ||
    fail "assertion times: given times rewritten: $(printf '%s\n' "${d}" | field until)"
out="$(new system-user --set until=someday)"
rc=$?
[ "${rc}" -ne 0 ] && [ -z "${out}" ] && grep -q -- "--set until=someday" "${err}" &&
    ok "assertion times: --set until=<neither> fails naming it" ||
    fail "assertion times: until=someday: rc ${rc}, $(head -n 1 "${err}")"

# format: the lowest its headers need, also after the editor
d="$(new system-user --add models=kiosk --add serials=0001)"
[ "$(printf '%s\n' "${d}" | field format)" = 1 ] &&
    ok "assertion format: serials give format 1" ||
    fail "assertion format: serials: $(printf '%s\n' "${d}" | field format) $(head -n 1 "${err}")"
d="$(new system-user --set user-presence=until-expiration)"
[ "$(printf '%s\n' "${d}" | field format)" = 2 ] &&
    ok "assertion format: user-presence gives format 2" ||
    fail "assertion format: user-presence: $(printf '%s\n' "${d}" | field format) $(head -n 1 "${err}")"
if command -v script >/dev/null 2>&1; then
    # an editor that adds user-presence; the prompts are all answered by Enter
    cat >"${TMPDIR}/ed" <<'ED'
#!/bin/sh
sed -i 's/^  "username": /  "user-presence": "until-expiration",\n  "username": /' "$1"
ED
    chmod +x "${TMPDIR}/ed"
    : >"${ef}"
    rm -f "${TMPDIR}/ed.json"
    cmd="EDITOR='${TMPDIR}/ed' IDIOT_UI=plain IDIOT_EVAL_FILE='${ef}' IDIOT_SHELL=bash '${ROOT}/idiot' assertion new system-user -o '${TMPDIR}/ed.json' --set email=a@example.com --set username=alice --set brand-id=acme --set password= --add models=kiosk"
    printf '\n\n\n\n\n\n\n\n' | script -qfec "${cmd}" /dev/null >"${TMPDIR}/ed.tty" 2>&1
    [ "$(field format <"${TMPDIR}/ed.json" 2>/dev/null)" = 2 ] &&
        ok "assertion format: user-presence added in the editor gives format 2" ||
        fail "assertion format: after the editor: $(tail -n 4 "${TMPDIR}/ed.tty" | tr '\r\n' '  ')"
else
    skip "assertion format: after the editor (no script)"
fi
