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
