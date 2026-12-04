# shellcheck shell=sh
# tests/unit/fetch-output.sh - idiot assertion fetch -o needs a file's name
#
# A directory given as -o, or a file in a directory that doesn't exist,
# fails before the store is asked (no credential, no network here), and
# nothing is written.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

t="$(mktemp -d)"
mkdir "${t}/out"
out="$(IDIOT_SHELL=bash idiot assertion fetch -o "${t}/out" account canonical 2>&1)" && rc=0 || rc=$?
[ "${rc}" -ne 0 ] && printf '%s' "${out}" | grep -q "that's a directory" && [ -z "$(ls -A "${t}/out")" ] &&
    ok "assertion fetch -o: a directory is refused, nothing written in it" ||
    fail "assertion fetch -o <dir>: rc=${rc} ${out}"
out="$(IDIOT_SHELL=bash idiot assertion fetch -o "${t}/none/a.assert" account canonical 2>&1)" && rc=0 || rc=$?
[ "${rc}" -ne 0 ] && printf '%s' "${out}" | grep -q "no directory ${t}/none" && [ ! -e "${t}/none" ] &&
    ok "assertion fetch -o: a missing directory is said before fetching" ||
    fail "assertion fetch -o <missing>/file: rc=${rc} ${out}"
rm -rf "${t:?}"
