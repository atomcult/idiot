# shellcheck shell=sh
# tests/unit/require.sh - require and the tools it finds
#
# With a PATH holding a few core tools and not git: require git fails
# with git's install hint (common.sh's git() function isn't git), and
# require sh succeeds; idiot model update fails the same way before it
# touches the models directory.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

bin="$(mktemp -d)"
for t in sh awk sed cat mktemp dirname basename tr head grep id mkdir rm ls printf readlink cut; do
    p="$(command -v "${t}")" || continue
    case "${p}" in
    /*) ln -s "${p}" "${bin}/${t}" ;;
    esac
done

out="$(IDIOT_ROOT="${ROOT}" PATH="${bin}" sh -c '. "${IDIOT_ROOT}/share/common.sh"; require git "install the git package"; echo reached' 2>&1)" &&
    rc=0 || rc=$?
[ "${rc}" -ne 0 ] && ! printf '%s' "${out}" | grep -q reached &&
    printf '%s' "${out}" | grep -q 'git is required but not found — install the git package' &&
    ok "require: git without git fails with its hint (git() isn't git)" ||
    fail "require git: rc ${rc}, ${out}"
out="$(IDIOT_ROOT="${ROOT}" PATH="${bin}" sh -c '. "${IDIOT_ROOT}/share/common.sh"; require sh && echo found' 2>&1)"
[ "${out}" = found ] && ok "require: a tool on PATH is found" || fail "require sh: ${out}"

out="$(IDIOT_SHELL=bash PATH="${bin}" sh "${ROOT}/idiot" model update 2>&1)" && rc=0 || rc=$?
[ "${rc}" -ne 0 ] && printf '%s' "${out}" | grep -q 'install the git package' &&
    [ ! -e "${IDIOT_DATA_HOME}/models" ] &&
    ok "require: model update without git fails with the hint, touching nothing" ||
    fail "model update without git: rc ${rc}, ${out}"

rm -rf "${bin:?}"
