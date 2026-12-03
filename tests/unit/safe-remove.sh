# shellcheck shell=sh
# tests/unit/safe-remove.sh - names never reach outside idiot's state
#
# The commands that delete by a name the user types: a name with a path
# in it is refused, and nothing outside the state directories goes. A
# victim directory beside the cache stands in for the user's files.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

victim="${TMPDIR:?}/victim"
mkdir -p "${victim}" "${IDIOT_CACHE_DIR:?}/examples" "${IDIOT_DATA_HOME:?}/examples"
: >"${victim}/precious"
ix() { IDIOT_EVAL_FILE="${TMPDIR}/ef" IDIOT_SHELL=bash "${ROOT}/idiot" "$@" </dev/null 2>"${TMPDIR}/err"; }

for c in drop remove update; do
    rel="../../victim"
    ix example "${c}" "${rel}"
    rc=$?
    [ "${rc}" -ne 0 ] && [ -f "${victim}/precious" ] && grep -q 'invalid example name' "${TMPDIR}/err" &&
        ok "example ${c}: a name with a path is refused, nothing deleted" ||
        fail "example ${c} ${rel}: rc ${rc}, victim $(ls "${victim}" 2>&1): $(head -n 1 "${TMPDIR}/err")"
done

# a plain name still works
mkdir -p "${IDIOT_CACHE_DIR}/examples/good"
ix example drop good
[ ! -d "${IDIOT_CACHE_DIR}/examples/good" ] && [ -f "${victim}/precious" ] &&
    ok "example drop: a plain name's mirror goes" ||
    fail "example drop good: $(head -n 1 "${TMPDIR}/err")"

# clean leaves a hand-set IDIOT_PKG_CACHE that is HOME alone
mkdir -p "${HOME:?}"
: >"${HOME}/keep"
IDIOT_PKG_CACHE="${HOME}" ix clean pkg -y
[ -f "${HOME}/keep" ] && grep -q 'leaving it alone' "${TMPDIR}/err" &&
    ok "clean: an IDIOT_PKG_CACHE that is HOME is left alone" ||
    fail "clean pkg HOME: $(head -n 2 "${TMPDIR}/err")"
