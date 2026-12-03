# shellcheck shell=sh
# tests/unit/auth-list.sh - auth list --tsv: how sure each account is
#
# Credentials in a throwaway IDIOT_AUTH_DIR, idiot-store a stub in a
# throwaway IDIOT_ROOT's libexec (whoami answers by the credential's
# name). A cache newer than the credential: current; older: stale; with
# --fetch a stale or missing one is asked for, and a refusal or a store
# failure says so in the fifth field. No network.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

root="${TMPDIR:?}/al-root"
mkdir -p "${root}/libexec"
ln -s "${ROOT}/cmd" "${root}/cmd"
ln -s "${ROOT}/share" "${root}/share"
cat >"${root}/libexec/idiot-store" <<'STUB'
#!/bin/sh
# whoami --file <path>: by the credential's name
[ "${1}" = whoami ] || exit 1
case "${3##*/}" in
fresh | old) printf 'id: newAcct\nusername: x\n' ;;
refused) echo "secret store words" >&2; exit 2 ;;
broken) exit 3 ;;
*) exit 1 ;;
esac
STUB
chmod +x "${root}/libexec/idiot-store"

export IDIOT_AUTH_DIR="${TMPDIR}/al-auth"
w="${IDIOT_CACHE_DIR:?}/whoami"
mkdir -p "${IDIOT_AUTH_DIR}" "${w}"
for c in fresh old refused broken; do
    printf 'cred\n' >"${IDIOT_AUTH_DIR}/${c}"
done
# old: cached before it was saved again; fresh: cached after
printf 'id: oldAcct\n' >"${w}/old"
touch -d '2020-01-01' "${w}/old"
printf 'id: freshAcct\nusername: fresh-user\n' >"${w}/fresh"
touch -d '2020-01-01' "${IDIOT_AUTH_DIR}/fresh"

list() { IDIOT_ROOT="${root}" "${root}/cmd/auth/list" "$@" 2>"${TMPDIR}/al-err"; }
line() { printf '%s\n' "${out}" | awk -F '\t' -v n="${1}" '$1 == n { print $2 "|" $5 }'; }
user() { printf '%s\n' "${out}" | awk -F '\t' -v n="${1}" '$1 == n { print $6 }'; }

out="$(list --tsv)"
[ "$(line fresh)" = "freshAcct|" ] && [ "$(line old)" = "oldAcct|stale" ] && [ "$(line refused)" = "|" ] &&
    [ "$(printf '%s\n' "${out}" | awk -F '\t' '{ print NF }' | sort -u)" = 6 ] &&
    [ "$(user fresh)" = fresh-user ] && [ -z "$(user refused)" ] &&
    ok "auth list: a current account, a stale one, none; six fields, the cached username" ||
    fail "auth list --tsv: $(printf '%s' "${out}" | tr '\t\n' '|;')"

out="$(list --tsv --fetch)"
[ "$(line fresh)" = "freshAcct|" ] && [ "$(line old)" = "newAcct|" ] &&
    grep -q '^id: newAcct$' "${w}/old" && [ "$(user old)" = x ] &&
    ok "auth list --fetch: a stale account asked for again, and cached" ||
    fail "auth list --fetch stale: $(printf '%s' "${out}" | tr '\t\n' '|;')"
[ "$(line refused)" = "|rejected" ] && [ "$(line broken)" = "|store error" ] &&
    [ ! -e "${w}/refused" ] && ! grep -q secret "${TMPDIR}/al-err" &&
    ok "auth list --fetch: rejected and store error, nothing cached or shown" ||
    fail "auth list --fetch failures: $(printf '%s' "${out}" | tr '\t\n' '|;') err: $(cat "${TMPDIR}/al-err")"

# a stale account the store won't confirm: kept, with the reason
printf 'id: staleAcct\n' >"${w}/refused"
touch -d '2020-01-01' "${w}/refused"
out="$(list --tsv --fetch)"
[ "$(line refused)" = "staleAcct|rejected" ] &&
    ok "auth list --fetch: a stale account kept when the store refuses" ||
    fail "auth list --fetch stale refused: $(line refused)"
