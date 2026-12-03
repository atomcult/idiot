# shellcheck shell=sh
# tests/unit/store-saved.sh - the active credential's file for idiot-store
#
# share/creds.sh exports IDIOT_STORE_SAVED (the saved file of the active
# credential, IDIOT_ACTIVE_CRED) to the command's own processes when
# UBUNTU_STORE_AUTH is set, and leaves it unset otherwise; nothing about
# it goes to the eval file.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck disable=SC2016 # the inner sh expands them
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

auth="${TMPDIR:?}/ss-auth"
mkdir -p "${auth}"
printf 'cred\n' >"${auth}/work"
eval_file="${TMPDIR}/ss-eval"
: >"${eval_file}"

# saved <env assignments…>: IDIOT_STORE_SAVED as a child process sees it
saved() {
    env -u IDIOT_STORE_SAVED IDIOT_AUTH_DIR="${auth}" IDIOT_ROOT="${ROOT}" IDIOT_EVAL_FILE="${eval_file}" "$@" \
        sh -c '. "${IDIOT_ROOT}/share/common.sh"; . "${IDIOT_ROOT}/share/creds.sh"; sh -c "printf %s \"\${IDIOT_STORE_SAVED:-}\""'
}

[ "$(saved UBUNTU_STORE_AUTH=x IDIOT_ACTIVE_CRED=work)" = "${auth}/work" ] &&
    ok "store saved: the active credential's file, passed to child processes" ||
    fail "store saved: active: '$(saved UBUNTU_STORE_AUTH=x IDIOT_ACTIVE_CRED=work)'"
[ -z "$(saved IDIOT_ACTIVE_CRED=work)" ] && [ -z "$(saved UBUNTU_STORE_AUTH=x IDIOT_ACTIVE_CRED=gone)" ] &&
    [ -z "$(saved UBUNTU_STORE_AUTH=x IDIOT_ACTIVE_CRED=../ss-auth/work)" ] &&
    [ -z "$(saved UBUNTU_STORE_AUTH=x IDIOT_STORE_SAVED=/elsewhere)" ] &&
    ok "store saved: unset with no credential in use, no such file, a bad name, or none active" ||
    fail "store saved: should be unset"
[ ! -s "${eval_file}" ] &&
    ok "store saved: nothing in the eval file" ||
    fail "store saved: eval file: $(cat "${eval_file}")"
