# shellcheck shell=sh
# tests/unit/init-snap.sh - the snap's integration calls its host side
#
# cmd/init as the confined snap runs it (SNAP set): the function and the
# completion in bash, zsh and fish call /snap/<instance>/current/lib/idiot/idiot
# (refresh-proof), never /snap/bin/<instance>.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

for sh in bash zsh fish; do
    out="$(env SNAP=/snap/idiot/x1 SNAP_INSTANCE_NAME=idiot SNAP_NAME=idiot \
        SNAP_USER_COMMON="${HOME}/snap/idiot/common" "${ROOT}/cmd/init" "${sh}" 2>&1)"
    n="$(printf '%s\n' "${out}" | grep -c '/snap/idiot/current/lib/idiot/idiot')"
    [ "${n}" -ge 2 ] && ! printf '%s\n' "${out}" | grep -q '/snap/bin/' &&
        ok "init (snap): ${sh}'s function and completion call the host side" ||
        fail "init (snap): ${sh}: ${n} host-side calls; $(printf '%s\n' "${out}" | grep -m 2 'snap/bin')"
done
