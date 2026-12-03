# shellcheck shell=sh
# tests/unit/store-models.sh - store models / signing-keys without a store
#
# A throwaway IDIOT_ROOT whose libexec has a stub idiot-store:
# model-service answers by STUB_MS (ok, refused, none), and login (the
# Model Service login) is never expected without a terminal, so it fails
# loudly. Covers the global store, a good token, no Model Service, no
# token without a terminal, a refused token, and what auth remove keeps.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

root="${TMPDIR:?}/sm-root"
mkdir -p "${root}/libexec"
ln -s "${ROOT}/cmd" "${root}/cmd"
ln -s "${ROOT}/share" "${root}/share"
ln -s "${ROOT}/idiot" "${root}/idiot"
cat >"${root}/libexec/idiot-store" <<'STUB'
#!/bin/sh
case "${1}" in
model-service)
    case "${STUB_MS:-ok}" in
    ok)
        [ "${2}" = models ] && printf 'ls-demo\t16\nnas\t16\n' || printf 'serial-key\thQcl\n'
        ;;
    refused) echo "idiot-store: the Model Service refused the token" >&2; exit 2 ;;
    none) echo "idiot-store: no Model Service" >&2; exit 4 ;;
    esac
    ;;
login) echo "STUB LOGIN CALLED" >&2; exit 9 ;;
*) exit 1 ;;
esac
STUB
chmod +x "${root}/libexec/idiot-store"

export IDIOT_AUTH_DIR="${IDIOT_DATA_HOME:?}/auth"
export IDIOT_STORES_DIR="${IDIOT_DATA_HOME}/stores"
mkdir -p "${IDIOT_AUTH_DIR}" "${IDIOT_STORES_DIR}" "${IDIOT_CACHE_DIR:?}/whoami"
chmod 700 "${IDIOT_AUTH_DIR}"
printf 'cred\n' >"${IDIOT_AUTH_DIR}/work"
printf 'id: workAcct\nusername: lauren-brock\n' >"${IDIOT_CACHE_DIR}/whoami/work"
printf 'IoTstore1\n' >"${IDIOT_STORES_DIR}/iot"
printf 'brandAcct\n' >"${IDIOT_STORES_DIR}/.brand.IoTstore1"
token() {
    printf 'tok\n' >"${IDIOT_AUTH_DIR}/.gateway.workAcct"
    printf '%s\n' "$(($(date -u +%s) + 3600))" >"${IDIOT_AUTH_DIR}/.gateway.workAcct.expires"
}
err="${TMPDIR}/err"
ef="${TMPDIR}/eval"
sm() {
    : >"${ef}"
    UBUNTU_STORE_AUTH=x IDIOT_ACTIVE_CRED=work IDIOT_ROOT="${root}" IDIOT_EVAL_FILE="${ef}" \
        IDIOT_SHELL=bash "${root}/idiot" store "$@" </dev/null 2>"${err}"
}

out="$(UBUNTU_STORE_ID='' sm models)"
rc=$?
[ "${rc}" -ne 0 ] && grep -q 'global store has no Model Service' "${err}" &&
    ok "store models: the global store has none" ||
    fail "store models global: rc ${rc}: $(head -n 2 "${err}")"

token
out="$(UBUNTU_STORE_ID=IoTstore1 sm models --tsv)"
rc=$?
[ "${rc}" -eq 0 ] && [ "${out}" = "$(printf 'ls-demo\t16\nnas\t16')" ] &&
    [ "$(cat "${IDIOT_CACHE_DIR}/complete/brand/brandAcct/models" | paste -sd ' ' -)" = "ls-demo nas" ] &&
    ok "store models: a good token lists them, and they're recorded" ||
    fail "store models: rc ${rc}, '${out}': $(head -n 2 "${err}")"

out="$(UBUNTU_STORE_ID=IoTstore1 sm signing-keys)"
case "${out}" in
serial-key*hQcl) ok "store signing-keys: name and SHA3-384" ;;
*) fail "store signing-keys: '${out}': $(head -n 2 "${err}")" ;;
esac

out="$(STUB_MS=none UBUNTU_STORE_ID=IoTstore1 sm models)"
rc=$?
[ "${rc}" -ne 0 ] && grep -q 'has no Model Service' "${err}" &&
    ok "store models: a store without a Model Service says so" ||
    fail "store models none: rc ${rc}: $(head -n 2 "${err}")"

rm -f "${IDIOT_AUTH_DIR}/.gateway.workAcct"*
out="$(UBUNTU_STORE_ID=IoTstore1 sm models)"
rc=$?
[ "${rc}" -ne 0 ] && grep -q 'needs a terminal' "${err}" && ! grep -q 'STUB LOGIN' "${err}" &&
    ok "store models: no token and no terminal fails before any login" ||
    fail "store models no token: rc ${rc}: $(head -n 2 "${err}")"

token
out="$(STUB_MS=refused UBUNTU_STORE_ID=IoTstore1 sm models)"
rc=$?
[ "${rc}" -ne 0 ] && [ ! -e "${IDIOT_AUTH_DIR}/.gateway.workAcct" ] && grep -q 'needs a terminal' "${err}" &&
    ok "store models: a refused token is dropped, and a login is needed" ||
    fail "store models refused: rc ${rc}: $(head -n 2 "${err}")"

# auth remove keeps a token another saved login of the account needs
token
printf 'cred\n' >"${IDIOT_AUTH_DIR}/admin"
cp "${IDIOT_CACHE_DIR}/whoami/work" "${IDIOT_CACHE_DIR}/whoami/admin"
IDIOT_ROOT="${root}" IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash "${root}/idiot" auth remove admin </dev/null 2>"${err}"
[ -e "${IDIOT_AUTH_DIR}/.gateway.workAcct" ] &&
    ok "auth remove: the token stays while another login has the account" ||
    fail "auth remove shared: token gone: $(head -n 2 "${err}")"
IDIOT_ROOT="${root}" IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash "${root}/idiot" auth remove work </dev/null 2>"${err}"
[ ! -e "${IDIOT_AUTH_DIR}/.gateway.workAcct" ] && [ ! -e "${IDIOT_AUTH_DIR}/.gateway.workAcct.expires" ] &&
    ok "auth remove: the account's last login takes its token with it" ||
    fail "auth remove last: token kept: $(head -n 2 "${err}")"

# no credential in use: the one good token is used
token
mkdir -p "${IDIOT_AUTH_DIR}"
out="$(env -u UBUNTU_STORE_AUTH -u IDIOT_ACTIVE_CRED UBUNTU_STORE_ID=IoTstore1 IDIOT_ROOT="${root}" \
    IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash "${root}/idiot" store models --tsv </dev/null 2>"${err}")"
[ "$(printf '%s\n' "${out}" | wc -l)" -eq 2 ] && ! grep -q 'needs a terminal' "${err}" &&
    ok "store models: with no credential in use, the one good token" ||
    fail "store models no cred: '${out}': $(head -n 2 "${err}")"
