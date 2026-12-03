# shellcheck shell=sh
# tests/unit/assertion-sign.sh - signing without a real key or store
#
# A throwaway IDIOT_ROOT whose libexec has the real idiot-helper and a
# stub idiot-store (every key unregistered: exit 4), and a stub snap on
# PATH: `snap keys` lists brand-key, `snap sign` prints a fixed signed
# assertion and logs its arguments (SIGN_FAIL=1 makes it fail). Covers
# assertion sign --force, and new/edit --sign. Needs an idiot-helper
# (make install, or cargo build --release in tools/); skipped without one.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"

h="$(helper_path idiot-helper)" && "${h}" draft time now 1h >/dev/null 2>&1 || {
    skip "assertion sign: no idiot-helper with draft time"
    exit 0
}

root="${TMPDIR:?}/as-root"
bin="${TMPDIR}/as-bin"
mkdir -p "${root}/libexec" "${bin}"
ln -s "${ROOT}/cmd" "${root}/cmd"
ln -s "${ROOT}/share" "${root}/share"
ln -s "${ROOT}/idiot" "${root}/idiot"
ln -s "${h}" "${root}/libexec/idiot-helper"
cat >"${root}/libexec/idiot-store" <<'STUB'
#!/bin/sh
exit 4
STUB
cat >"${bin}/snap" <<'STUB'
#!/bin/sh
case "${1}" in
keys) printf 'Name       SHA3-384\nbrand-key  abcdef\n' ;;
sign)
    printf '%s\n' "$*" >>"${SIGN_LOG:?}"
    [ "${SIGN_FAIL:-0}" -eq 0 ] || { echo "snap sign: wrong passphrase" >&2; exit 1; }
    printf 'type: system-user\nsigned: yes\n\nSIG\n'
    ;;
*) exit 1 ;;
esac
STUB
chmod +x "${root}/libexec/idiot-store" "${bin}/snap"
export SIGN_LOG="${TMPDIR}/sign.log"
: >"${SIGN_LOG}"

w="${TMPDIR}/w"
mkdir -p "${w}"
err="${TMPDIR}/err"
ef="${TMPDIR}/eval"
run() {
    : >"${ef}"
    (cd "${w}" && PATH="${bin}:${PATH}" IDIOT_ROOT="${root}" IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash \
        "${root}/idiot" "$@" </dev/null 2>"${err}")
}
user() {
    # shellcheck disable=SC2016 # a crypt(3) hash, not an expansion
    set -- --set email=a@example.com --set username=alice --set brand-id=acme \
        --add models=kiosk --set 'password=$6$abc$def' "$@"
    run assertion new system-user --no-edit "$@"
}

# assertion sign --force
user -o alice.json >/dev/null
run assertion sign alice.json -k brand-key >/dev/null
first=$?
printf 'old\n' >"${w}/alice.assert"
run assertion sign alice.json -k brand-key >/dev/null
rc=$?
[ "${first}" -eq 0 ] && [ "${rc}" -ne 0 ] && grep -q -- '--force' "${err}" &&
    [ "$(cat "${w}/alice.assert")" = old ] &&
    ok "assertion sign: an existing signed file is refused, naming --force" ||
    fail "assertion sign: first ${first}, rc ${rc}: $(head -n 2 "${err}")"
run assertion sign alice.json -k brand-key --force >/dev/null
rc=$?
[ "${rc}" -eq 0 ] && grep -q '^signed: yes' "${w}/alice.assert" && grep -q 'Replaced' "${err}" &&
    ok "assertion sign --force: replaces it and says so" ||
    fail "assertion sign --force: rc ${rc}: $(head -n 2 "${err}")"
