# shellcheck shell=sh
# tests/unit/auth-permissions.sh - the permissions idiot auth add offers
#
# The ones the store grants only to its own administrators come last,
# after a separator line that is not a permission: in
# store_permission_choices (what the login card and the picker are
# given) and in `idiot auth add --help`. Completion still offers every
# permission and no separator.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"
# shellcheck source=share/creds.sh
. "${ROOT}/share/creds.sh"

tab="$(printf '\t')"
c="$(store_permission_choices)"
[ "$(printf '%s\n' "${c}" | tail -n 4 | cut -f1 | paste -sd ' ' -)" = '- account_admin create_store openid' ] &&
    [ "$(printf '%s\n' "${c}" | grep -c "^-${tab}")" -eq 1 ] &&
    printf '%s\n' "${c}" | grep -qx -- "-${tab}Snap Store administrators only" &&
    ok "auth permissions: the store administrators' ones are last, after one separator" ||
    fail "auth permissions: choices end: $(printf '%s\n' "${c}" | tail -n 5 | tr '\t\n' ' |')"

[ "$(printf '%s\n' "${c}" | grep -v "^-${tab}")" = "${STORE_PERMISSIONS}" ] &&
    ok "auth permissions: without the separator, the choices are the permissions idiot knows" ||
    fail "auth permissions: the choices differ from STORE_PERMISSIONS"

! is_store_permission - && is_store_permission openid &&
    ok "auth permissions: the separator is not a permission" ||
    fail "auth permissions: '-' is taken for a permission"

h="$(IDIOT_EVAL_FILE="${TMPDIR:?}/ap-eval" IDIOT_SHELL=bash idiot auth add --help 2>&1)"
printf '%s\n' "${h}" | awk '/Snap Store administrators only:/ { s = NR } /account_admin/ { a = NR } /edit_account/ { e = NR }
    END { exit !(s && e < s && s < a) }' &&
    ok "auth add --help: the separator comes before account_admin, after the rest" ||
    fail "auth add --help: $(printf '%s\n' "${h}" | sed -n '/Permissions:/,/Default/p' | tr '\n' '|')"
