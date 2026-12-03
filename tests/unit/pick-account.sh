# shellcheck shell=sh
# tests/unit/pick-account.sh - plain mode's account picker
#
# share/assertion.sh's as_pick_account with auth list's lines from a stub
# (a throwaway IDIOT_ROOT whose cmd/auth/list prints them) and a stub fzf
# that picks the first line matching PICK, once each: every unexpired
# login listed, a stale one marked, one with no account shown with its
# reason and refused. Then as_account_id with a stub idiot-store that
# fails: a stale cached account is used, saying it wasn't checked. No
# store, no terminal.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck disable=SC2034 # as_asking and cred are assertion.sh's
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
# shellcheck source=share/common.sh
IDIOT_ROOT="${ROOT}" . "${ROOT}/share/common.sh"
# shellcheck source=share/assertion.sh
. "${ROOT}/share/assertion.sh"
# shellcheck source=share/creds.sh
. "${ROOT}/share/creds.sh"
# shellcheck source=share/fzf.sh
. "${ROOT}/share/fzf.sh"

root="${TMPDIR:?}/pa-root"
bin="${TMPDIR}/pa-bin"
mkdir -p "${root}/cmd/auth" "${bin}"
far="$(($(date -u +%s) + 86400))"
{
    printf '#!/bin/sh\n'
    printf 'printf "work\\tworkAcct\\t\\t%s\\t\\n"\n' "${far}"
    printf 'printf "admin\\tworkAcct\\tst1\\t%s\\tstale\\n"\n' "${far}"
    printf 'printf "nope\\t\\t\\t%s\\trejected\\n"\n' "${far}"
    printf 'printf "old\\toldAcct\\t\\t1\\t\\n"\n'
} >"${root}/cmd/auth/list"
chmod +x "${root}/cmd/auth/list"
# fzf: picks are read one per call from ${TMPDIR}/pa-picks; the lines it
# was shown go to ${TMPDIR}/pa-shown
cat >"${bin}/fzf" <<'STUB'
#!/bin/sh
[ "${1}" = --version ] && { echo 0.30; exit 0; }
cat >"${TMPDIR}/pa-shown"
p="$(head -n 1 "${TMPDIR}/pa-picks")"
sed -i 1d "${TMPDIR}/pa-picks"
echo
grep -m 1 -- "${p}" "${TMPDIR}/pa-shown"
STUB
chmod +x "${bin}/fzf"
PATH="${bin}:${PATH}"
IDIOT_ROOT="${root}"
as_asking=1
cred=work
as_switch_cred() { switched="${1}"; }

printf 'nope\nadmin\n' >"${TMPDIR}/pa-picks"
switched=''
as_pick_account workAcct Brand 2>"${TMPDIR}/pa-err"
shown="$(cat "${TMPDIR}/pa-shown")"
printf '%s\n' "${shown}" | grep -q "^workAcct${AS_TAB}admin${AS_TAB}store st1  not checked\$" &&
    printf '%s\n' "${shown}" | grep -q "account unknown (rejected)" &&
    ! printf '%s\n' "${shown}" | grep -q oldAcct &&
    [ "$(printf '%s\n' "${shown}" | head -n 1 | cut -f 2)" = work ] &&
    ok "pick account: every unexpired login, the one in use first, stale marked, unknown with why" ||
    fail "pick account: shown: $(printf '%s' "${shown}" | tr '\t\n' ' |')"
grep -q "idiot auth add nope" "${TMPDIR}/pa-err" && [ "${as_picked}" = workAcct ] && [ "${switched}" = admin ] &&
    ok "pick account: an unknown login refused, asked again; another login switches" ||
    fail "pick account: picked '${as_picked}', switched '${switched}', err: $(cat "${TMPDIR}/pa-err")"

# the active login's account when the store can't say: the stale cache
printf '#!/bin/sh\nexit 3\n' >"${bin}/idiot-store"
chmod +x "${bin}/idiot-store"
export IDIOT_AUTH_DIR="${TMPDIR}/pa-auth"
mkdir -p "${IDIOT_AUTH_DIR}" "${IDIOT_CACHE_DIR:?}/whoami"
printf 'id: staleAcct\n' >"${IDIOT_CACHE_DIR}/whoami/work"
touch -d '2020-01-01' "${IDIOT_CACHE_DIR}/whoami/work"
printf 'cred\n' >"${IDIOT_AUTH_DIR}/work"
as_account_done=0
as_account=''
a="$(as_account_id 2>"${TMPDIR}/pa-err")"
[ "${a}" = staleAcct ] && grep -q "not checked" "${TMPDIR}/pa-err" &&
    ok "account id: the stale cached account when the store can't say, said so" ||
    fail "account id: '${a}', err: $(cat "${TMPDIR}/pa-err")"

# plain mode on a terminal: brand-id asked, authority-id not (it follows,
# unless given)
work="${TMPDIR}/pa-work"
mkdir -p "${work}"
unset UBUNTU_STORE_AUTH
cred=''
as_init
as_asking=1
as_account_done=0
as_pick_account() { return 1; }
as_ask() {
    printf '%s\n' "${1}" >>"${work}/asked"
    answer=brandAcct
}
as_account_headers brand-id "Brand (account ID)" 2>/dev/null
[ "$(as_get authority-id)" = brandAcct ] && ! grep -qi authority "${work}/asked" &&
    grep -q '^Brand' "${work}/asked" &&
    ok "plain mode: authority-id isn't asked for, it follows brand-id" ||
    fail "plain mode authority: '$(as_get authority-id)', asked: $(tr '\n' '|' <"${work}/asked")"
: >"${work}/asked"
: >"${as_rec}"
as_set authority-id canonical
as_account_headers brand-id "Brand (account ID)" 2>/dev/null
[ "$(as_get authority-id)" = canonical ] &&
    ok "plain mode: an authority-id read from the file stays" ||
    fail "plain mode authority kept: '$(as_get authority-id)'"
