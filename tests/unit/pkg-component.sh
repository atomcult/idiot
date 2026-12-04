# shellcheck shell=sh
# tests/unit/pkg-component.sh - idiot pkg reads the pkg component
#
# share/pkg.sh under a simulated snap (SNAP, SNAP_COMPONENTS in a throwaway
# directory): without the pkg component, idiot pkg fails naming idiot+pkg;
# with one, the index and dpkg-deb come from it. No snap, no network.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck disable=SC2016 # the inner sh expands them
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

t="${TMPDIR:?}/pc"
mkdir -p "${t}/snap" "${t}/comps"

# with_pkg <sh code>: run it with pkg.sh loaded as the confined snap would
with_pkg() {
    env SNAP="${t}/snap" SNAP_COMPONENTS="${t}/comps" SNAP_INSTANCE_NAME=idiot SNAP_NAME=idiot \
        SNAP_USER_COMMON="${HOME}/snap/idiot/common" IDIOT_ROOT="${ROOT}" \
        sh -c '. "${IDIOT_ROOT}/share/common.sh"; include pkg.sh; '"${1}" 2>&1
}

out="$(with_pkg pkg_require_snap)"
printf '%s' "${out}" | grep -q 'snap install idiot+pkg' &&
    ok "pkg component: without it, idiot pkg says to install idiot+pkg" ||
    fail "pkg component: missing: ${out}"

mkdir -p "${t}/comps/pkg/share/pkg" "${t}/comps/pkg/usr/bin"
: >"${t}/comps/pkg/share/pkg/release.idx.xz"
printf '#!/bin/sh\n' >"${t}/comps/pkg/usr/bin/dpkg-deb"
chmod +x "${t}/comps/pkg/usr/bin/dpkg-deb"
out="$(with_pkg 'pkg_require_snap && printf "%s|%s" "${PKG_SHARE}" "$(pkg_dpkg_deb)"')"
[ "${out}" = "${t}/comps/pkg/share/pkg|${t}/comps/pkg/usr/bin/dpkg-deb" ] &&
    ok "pkg component: the index and dpkg-deb come from it" ||
    fail "pkg component: with it: ${out}"
