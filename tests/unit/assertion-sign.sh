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

# new --sign: the draft and the signed file, with --chain for a system-user
rm -f "${w}"/bob.*
: >"${SIGN_LOG}"
user --set username=bob --sign -k brand-key >/dev/null
rc=$?
[ "${rc}" -eq 0 ] && [ -f "${w}/bob.json" ] && grep -q '^signed: yes' "${w}/bob.assert" &&
    grep -q -- '--chain' "${SIGN_LOG}" && grep -q -- '-k brand-key' "${SIGN_LOG}" &&
    ok "new --sign: writes the draft and signs it, with --chain for a system-user" ||
    fail "new --sign: rc ${rc}, log '$(cat "${SIGN_LOG}")': $(head -n 3 "${err}")"

rm -f "${w}"/bob.*
: >"${SIGN_LOG}"
user --set username=bob --sign --no-chain -k brand-key >/dev/null
[ -f "${w}/bob.assert" ] && ! grep -q -- '--chain' "${SIGN_LOG}" &&
    ok "new --sign --no-chain: no chain" ||
    fail "new --sign --no-chain: log '$(cat "${SIGN_LOG}")'"

rm -f "${w}"/bob.*
out="$(user --set username=bob --sign -o -)"
rc=$?
[ "${rc}" -ne 0 ] && [ -z "${out}" ] && grep -q 'written to a file' "${err}" && [ ! -e "${w}/bob.json" ] &&
    ok "new --sign -o -: refused before anything is written" ||
    fail "new --sign -o -: rc ${rc}: $(head -n 2 "${err}")"

rm -f "${w}"/bob.*
SIGN_FAIL=1 user --set username=bob --sign -k brand-key >/dev/null
rc=$?
[ "${rc}" -ne 0 ] && [ -f "${w}/bob.json" ] && [ ! -e "${w}/bob.assert" ] &&
    grep -q 'sign it later with: idiot assertion sign bob.json' "${err}" &&
    ok "new --sign: a failed sign leaves the draft and says how to retry" ||
    fail "new --sign failing: rc ${rc}: $(tail -n 2 "${err}")"

rm -f "${w}"/bob.*
user --set username=bob >/dev/null
tail -n 1 "${err}" | grep -q 'Sign it with: idiot assertion sign bob.json' &&
    ok "new: a plain write ends saying how to sign it" ||
    fail "new hint: $(tail -n 1 "${err}")"

out="$(run assertion new model --no-edit -k brand-key)"
rc=$?
[ "${rc}" -ne 0 ] && grep -q 'go with --sign' "${err}" &&
    ok "new: -k without --sign and no terminal is refused" ||
    fail "new -k alone: rc ${rc}: $(head -n 2 "${err}")"

# edit --sign replaces the signed file beside it
printf 'old\n' >"${w}/alice.assert"
run assertion edit alice.json --no-edit --sign -k brand-key >/dev/null
rc=$?
[ "${rc}" -eq 0 ] && grep -q '^signed: yes' "${w}/alice.assert" && grep -q 'Replaced.*alice.assert' "${err}" &&
    ok "edit --sign: replaces the signed file, saying so" ||
    fail "edit --sign: rc ${rc}: $(tail -n 3 "${err}")"
