# shellcheck shell=sh
# tests/unit/assertion-authority.sh - authority-id follows the account; series is 16
#
# With no credential: authority-id is the brand given with --set, or the
# brand typed at the prompt, and is never written empty. An authority-id
# that isn't the account is a warning from `assertion check`, not an
# error (and nothing at all for a system-user); an empty one is an error. series is 16 in a new assertion, and
# another is an error from the check. Needs an idiot-helper whose check
# warns (make install, or cargo build --release in tools/); skipped
# without one.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"

t="${TMPDIR:?}/authority"
mkdir -p "${t}"
ef="${t}/eval"
err="${t}/err"
unset UBUNTU_STORE_AUTH IDIOT_ACTIVE_CRED UBUNTU_STORE_ID

other='{"type": "system-user", "authority-id": "canonical", "brand-id": "acme",
 "email": "a@example.com", "series": ["16"], "username": "alice",
 "since": "2026-12-05T00:00:00Z", "until": "2026-12-06T00:00:00Z"}'
# a validation set signed by another account: the warning (a system-user
# may be: its model's system-user-authority says who signs)
vset='{"type": "validation-set", "authority-id": "canonical", "account-id": "acme",
 "series": "16", "name": "base-set", "sequence": "1",
 "timestamp": "2026-12-05T00:00:00Z",
 "snaps": [{"name": "hello", "id": "mVyGrEwiqSi5PugCwyH7WgpoQLemtTd6"}]}'
h="$(helper_path idiot-helper)" &&
    printf '%s\n' "${vset}" | "${h}" draft check - 2>/dev/null | grep -q '^warning	authority-id	' || {
    skip "assertion authority: no idiot-helper whose check warns about another authority"
    exit 0
}

# field <name>: a header's value in the draft on stdin
field() { sed -n "s/^  \"${1}\": \"\\(.*\\)\",*\$/\\1/p"; }
run() {
    : >"${ef}"
    IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash idiot "$@" 2>"${err}"
}

# ---- the default ---------------------------------------------------------------
d="$(run assertion new system-user --no-edit -o - --set email=a@example.com \
    --set username=alice --set brand-id=acme </dev/null)"
[ "$(printf '%s\n' "${d}" | field authority-id)" = acme ] &&
    ok "assertion authority: with no credential, authority-id is the brand given" ||
    fail "assertion authority: --set brand-id=acme: $(printf '%s' "${d}" | head -n 4) $(head -n 2 "${err}")"

d="$(run assertion new system-user --no-edit -o - --set email=a@example.com \
    --set username=alice --set brand-id=acme --set authority-id=canonical </dev/null)"
[ "$(printf '%s\n' "${d}" | field authority-id)" = canonical ] &&
    ok "assertion authority: a given authority-id is kept" ||
    fail "assertion authority: --set authority-id=canonical: $(printf '%s' "${d}" | head -n 4)"

if have script; then
    cmd="IDIOT_UI=plain IDIOT_EVAL_FILE='${ef}' IDIOT_SHELL=bash '${ROOT}/idiot' assertion new system-user --no-edit -o '${t}/su.json' --set email=a@example.com --set username=alice"
    : >"${ef}"
    # the prompts: name, brand, models, password, since, until
    printf '\nacme\n\n\n\n\n\n' | script -qfec "${cmd}" /dev/null >"${t}/tty" 2>&1
    [ "$(field authority-id <"${t}/su.json" 2>/dev/null)" = acme ] &&
        [ "$(field brand-id <"${t}/su.json")" = acme ] &&
        ok "assertion authority: the brand typed at the prompt is the authority too" ||
        fail "assertion authority: typed brand: $(tail -n 3 "${t}/tty")"
else
    skip "assertion authority: the typed brand (no script)"
fi

# ---- the check -------------------------------------------------------------------
printf '%s\n' "${other}" >"${t}/other.json"
run assertion check "${t}/other.json" >/dev/null
rc=$?
[ "${rc}" -eq 0 ] && ! grep -q 'authority-id' "${err}" &&
    ok "assertion check: a system-user signed by another account isn't remarked on" ||
    fail "assertion check: a system-user's authority: rc ${rc}: $(cat "${err}")"
printf '%s\n' "${vset}" >"${t}/vset.json"
run assertion check "${t}/vset.json" >/dev/null
rc=$?
[ "${rc}" -eq 0 ] && grep -q "authority-id.*isn't the account ('canonical' isn't 'acme')" "${err}" &&
    grep -q 'snapd refuses to sign one today' "${err}" &&
    ok "assertion check: another authority is a warning, exit 0" ||
    fail "assertion check: another authority: rc ${rc}: $(cat "${err}")"

printf '%s\n' "${other}" | sed 's/"authority-id": "canonical"/"authority-id": ""/' >"${t}/empty.json"
run assertion check "${t}/empty.json" >/dev/null
rc=$?
[ "${rc}" -eq 1 ] && grep -q 'authority-id.*is empty' "${err}" &&
    ok "assertion check: an empty authority-id is an error" ||
    fail "assertion check: empty authority: rc ${rc}: $(cat "${err}")"

# ---- series ----------------------------------------------------------------------
# always 16: the default, and another is refused by the check
d="$(run assertion new system-user --no-edit -o - --set email=a@example.com \
    --set username=alice --set brand-id=acme </dev/null)"
printf '%s\n' "${d}" | tr -d ' \n' | grep -q '"series":\["16"\]' &&
    ok "assertion series: a new assertion has series 16" ||
    fail "assertion series: default: $(printf '%s' "${d}" | tr -d '\n' | cut -c1-200)"

printf '%s\n' "${other}" | sed 's/"authority-id": "canonical"/"authority-id": "acme"/; s/\["16"\]/["18"]/' >"${t}/series.json"
run assertion check "${t}/series.json" >/dev/null
rc=$?
[ "${rc}" -eq 1 ] && grep -q 'series.*must be 16: the only series there is' "${err}" &&
    ok "assertion check: a series other than 16 is an error" ||
    fail "assertion check: series 18: rc ${rc}: $(cat "${err}")"
