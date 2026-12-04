# shellcheck shell=sh
# tests/unit/host-side.sh - the snap's host side decides where a command runs
#
# The checkout's idiot as the snap's host side runs it under the
# integration's function (IDIOT_SNAP set, no SNAP, an eval file), with a
# stub standing in for /snap/bin/idiot (IDIOT_TEST_SNAP_BIN) that records
# its words and IDIOT_COUNTED: confined commands go to it, counted once,
# with an alias resolved first; host commands, help, version, prompt and
# completion stay on the host side.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

stub="${TMPDIR:?}/hs-snap-bin"
rec="${TMPDIR}/hs-rec"
cat >"${stub}" <<'STUB'
#!/bin/sh
printf '%s|%s\n' "$*" "${IDIOT_COUNTED:-}" >"${HS_REC}"
STUB
chmod +x "${stub}"
ef="${TMPDIR}/hs-ef"

# host <words…>: run the checkout's idiot as the snap's host side; the
# stub's record, or "-" when it wasn't run
host() {
    : >"${ef}"
    rm -f "${rec}"
    env -u SNAP IDIOT_SNAP=/snap/idiot/current IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash \
        IDIOT_TEST_SNAP_BIN="${stub}" HS_REC="${rec}" IDIOT_COUNTED=1 \
        "${ROOT}/idiot" "$@" >/dev/null 2>&1
    if [ -f "${rec}" ]; then cat "${rec}"; else echo -; fi
}
count() { cat "${IDIOT_CACHE_DIR:?}/invoke-count" 2>/dev/null || echo 0; }

c0="$(count)"
r="$(host store use prod)"
[ "${r}" = "store use prod|1" ] && [ "$(count)" -eq $((c0 + 1)) ] &&
    ok "host side: a confined command runs through snap run, counted once here" ||
    fail "host side: store use: '${r}', count ${c0} -> $(count)"
r="$(host auth login work)"
[ "${r}" = - ] &&
    ok "host side: an unknown subcommand fails here, with no snap run" ||
    fail "host side: unknown subcommand: '${r}'"
[ "$(host status)" = "status|1" ] && [ "$(host init bash)" = "init bash|1" ] &&
    ok "host side: status and init run confined" ||
    fail "host side: status/init: '$(host status)' '$(host init bash)'"
[ "$(host --color store use prod)" = "--color store use prod|1" ] &&
    ok "host side: --color carried to the confined run" ||
    fail "host side: --color: '$(host --color store use prod)'"
bad=''
for w in "" "help" "store use --help" "store" "version" "prompt" "__complete store u" \
    "inspect image /nonexistent" "run"; do
    # shellcheck disable=SC2086 # the words split on purpose
    r="$(host ${w})"
    [ "${r}" = - ] || bad="${bad} '${w}' (${r})"
done
[ -z "${bad}" ] &&
    ok "host side: help, version, prompt, completion and host commands stay on the host" ||
    fail "host side: went through snap run:${bad}"

# the confined side: a run the host side started isn't counted again; one
# the user started (no IDIOT_COUNTED) is
confined() {
    : >"${ef}"
    env SNAP=/snap/idiot/x1 SNAP_NAME=idiot SNAP_USER_COMMON="${HOME}/snap/idiot/common" IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash "$@" \
        "${ROOT}/idiot" arch status >/dev/null 2>&1
}
c0="$(count)"
confined IDIOT_COUNTED=1
c1="$(count)"
confined
[ "${c1}" -eq "${c0}" ] && [ "$(count)" -eq $((c0 + 1)) ] &&
    ok "host side: the confined run isn't counted twice" ||
    fail "host side: confined counts ${c0} -> ${c1} -> $(count)"
