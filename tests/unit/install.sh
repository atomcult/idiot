# shellcheck shell=sh
# tests/unit/install.sh - the source install (make install-sh, uninstall)
#
# Installs the shell tree under a temporary prefix: its launcher reports
# the tree's git describe, idiot init from it runs that launcher, and make
# uninstall takes it away. Nothing is written under the real ~/.local.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

have make || {
    skip "install: make isn't installed"
    exit 0
}
prefix="${TMPDIR:?}/prefix"
vars="PREFIX=${prefix} DATA_HOME=${TMPDIR}/data-home CACHE_HOME=${TMPDIR}/cache-home"
# shellcheck disable=SC2086 # the variables are words on purpose
if ! out="$(make -s -C "${ROOT}" install-sh ${vars} 2>&1)"; then
    fail "install: make install-sh: ${out}"
    exit 0
fi
want="$(git -C "${ROOT}" describe --tags --always --dirty 2>/dev/null || printf unknown)"
got="$("${prefix}/bin/idiot" version --short 2>/dev/null)"
[ "${got}" = "${want}" ] && ok "install: the launcher's version is the tree's (${want})" ||
    fail "install: version --short '${got}', git describe '${want}'"
"${prefix}/bin/idiot" init bash 2>/dev/null | grep -qF "${prefix}/bin/idiot" &&
    ok "install: idiot init bash runs the installed launcher" ||
    fail "install: idiot init bash doesn't name ${prefix}/bin/idiot"
# shellcheck disable=SC2086
make -s -C "${ROOT}" uninstall ${vars} >/dev/null 2>&1
[ ! -e "${prefix}/bin/idiot" ] && [ ! -e "${prefix}/lib/idiot" ] &&
    ok "install: make uninstall removes bin/idiot and lib/idiot" ||
    fail "install: left after uninstall: $(find "${prefix}" -mindepth 2 -maxdepth 2 | tr '\n' ' ')"
