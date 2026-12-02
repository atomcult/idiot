# shellcheck shell=sh
# tests/unit/helper-version.sh - doctor compares the helpers' versions
#
# A temporary make install-sh tree with fake helpers in its libexec that
# print a version: doctor says ! for each one built from another version
# than the tree's share/version, and nothing for a match.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

have make || {
    skip "helper-version: make isn't installed"
    exit 0
}
prefix="${TMPDIR:?}/hv-prefix"
if ! out="$(make -s -C "${ROOT}" install-sh "PREFIX=${prefix}" 2>&1)"; then
    fail "helper-version: make install-sh: ${out}"
    exit 0
fi
lib="${prefix}/lib/idiot"
version="$(cat "${lib}/share/version")"

# fakes <version>: each helper prints "<name> <version>"
fakes() {
    for h in idiot-store idiot-helper idiot-fetch; do
        printf '#!/bin/sh\necho "%s %s"\n' "${h}" "${1}" >"${lib}/libexec/${h}"
        chmod +x "${lib}/libexec/${h}"
    done
}
doctor() { IDIOT_SHELL=bash "${prefix}/bin/idiot" doctor 2>&1 | sed -n '/^Install/,/^$/p'; }

fakes old-version
out="$(doctor)"
[ "$(printf '%s\n' "${out}" | grep -c "is old-version, idiot is ${version} — rebuild it with: make install")" -eq 3 ] &&
    ok "helper-version: three ! lines for helpers from another version" ||
    fail "helper-version: mismatch: ${out}"
fakes "${version}"
out="$(doctor)"
! printf '%s\n' "${out}" | grep -q 'idiot is ' &&
    [ "$(printf '%s\n' "${out}" | grep -c '✓ idiot-\(store helper\|helper\|fetch\)')" -eq 3 ] &&
    ok "helper-version: no ! when the helpers match" || fail "helper-version: match: ${out}"
fakes unknown
! doctor | grep -q 'idiot is ' && ok "helper-version: an unknown version says nothing" ||
    fail "helper-version: unknown: $(doctor)"
rm -rf "${prefix:?}"
