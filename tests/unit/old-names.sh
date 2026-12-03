# shellcheck shell=sh
# tests/unit/old-names.sh - removed command names fail like any unknown word
#
# Each name idiot used to accept for a renamed command fails: a non-zero
# exit, nothing on stdout, no "is now" note, and nothing queued in the
# eval file. `vm console-log` must not create a VM's state.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

ef="${TMPDIR:?}/eval"
err="${TMPDIR}/err"

set -f # the words are split on purpose, never globbed
while read -r words; do
    [ -n "${words}" ] || continue
    : >"${ef}"
    # shellcheck disable=SC2086 # split into words on purpose
    out="$(IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash idiot ${words} </dev/null 2>"${err}")"
    rc=$?
    [ "${rc}" -ne 0 ] && [ -z "${out}" ] && ! grep -q 'note:' "${err}" && [ ! -s "${ef}" ] &&
        ok "old names: ${words} fails with no note and no output" ||
        fail "old names: ${words}: rc ${rc}, stdout '${out}', $(head -n 2 "${err}" | tr '\n' ' ')"
done <<EOF
store assertion account canonical
inspect assertion x.model
assertion pick --signed
assertion repos list
auth login work
auth logout
clean all -n
store roles --tsv
inspect changes
vm console-log --previous a
EOF

[ ! -e "${IDIOT_DATA_HOME:?}/vm/console-log" ] && [ ! -e "${IDIOT_DATA_HOME}/vm/a" ] &&
    ok "old names: vm console-log creates no VM" ||
    fail "old names: vm console-log left $(ls "${IDIOT_DATA_HOME}/vm")"
