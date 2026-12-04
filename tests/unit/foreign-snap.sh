# shellcheck shell=sh
# tests/unit/foreign-snap.sh - confined means inside the idiot snap
#
# A shell that inherited another snap's SNAP (a terminal a classic snap
# started) doesn't make a source install confined: its state stays where
# it was, nothing is made under the other snap, and idiot init's function
# runs this install. With the idiot snap's own environment and no
# SNAP_USER_COMMON, a command fails instead of keeping its state in /.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

other="${HOME}/snap/code/common"
foreign() {
    env SNAP=/snap/code/123 SNAP_NAME=code SNAP_INSTANCE_NAME=code SNAP_REVISION=123 \
        SNAP_USER_COMMON="${other}" SNAP_COMPONENTS=/snap/code/components/123 "$@"
}

mkdir -p "${IDIOT_DATA_HOME:?}/auth"
: >"${IDIOT_DATA_HOME}/auth/mine"
# without the test's own overrides, as a user's shell would be
plain="$(foreign env -u IDIOT_DATA_HOME -u IDIOT_CACHE_DIR XDG_DATA_HOME="${HOME}/xdg" IDIOT_SHELL=bash \
    "${ROOT}/idiot" doctor 2>&1)" || :
out="$(foreign env IDIOT_SHELL=bash "${ROOT}/idiot" auth list 2>&1)" && rc=0 || rc=$?
[ "${rc}" -eq 0 ] && printf '%s' "${out}" | grep -q mine && [ ! -e "${HOME}/snap/code" ] &&
    ! printf '%s' "${plain}" | grep -q "${other}" &&
    ok "foreign snap: a source install keeps its own state, nothing under the other snap" ||
    fail "foreign snap: auth list rc=${rc} ${out}; made: $(ls "${HOME}/snap" 2>&1)"

bad=''
for sh in bash fish; do
    out="$(foreign "${ROOT}/cmd/init" "${sh}" 2>&1)"
    printf '%s' "${out}" | grep -q 'IDIOT_SNAP=' && bad="${bad} ${sh}:IDIOT_SNAP"
    printf '%s' "${out}" | grep -q '/snap/code' && bad="${bad} ${sh}:/snap/code"
    printf '%s' "${out}" | grep -qF "${ROOT}/idiot" || bad="${bad} ${sh}:not-this-install"
done
[ -z "${bad}" ] && ok "foreign snap: idiot init's function runs this install, exports no IDIOT_SNAP" ||
    fail "foreign snap: init:${bad}"

out="$(env SNAP=/snap/idiot/x1 SNAP_NAME=idiot SNAP_INSTANCE_NAME=idiot_dev \
    SNAP_USER_COMMON="${HOME}/snap/idiot_dev/common" "${ROOT}/cmd/init" bash 2>&1)"
printf '%s' "${out}" | grep -q "IDIOT_SNAP='\\{0,1\\}/snap/idiot_dev/current" &&
    ok "foreign snap: the idiot snap (a parallel install too) is still the snap" ||
    fail "foreign snap: parallel install's init: $(printf '%s' "${out}" | grep IDIOT_SNAP | head -n 2)"

out="$(env -u IDIOT_DATA_HOME -u IDIOT_CACHE_DIR SNAP=/snap/idiot/x1 SNAP_NAME=idiot SNAP_USER_COMMON='' \
    IDIOT_SHELL=bash "${ROOT}/idiot" auth list 2>&1)" && rc=0 || rc=$?
[ "${rc}" -ne 0 ] && printf '%s' "${out}" | grep -q SNAP_USER_COMMON &&
    ok "foreign snap: the idiot snap without SNAP_USER_COMMON fails, naming it" ||
    fail "foreign snap: no SNAP_USER_COMMON: rc=${rc} ${out}"
