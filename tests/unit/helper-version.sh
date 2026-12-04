# shellcheck shell=sh
# tests/unit/helper-version.sh - doctor compares the helpers' tools/ sources
#
# A temporary make install-sh tree with fake helpers in its libexec that
# print "<name> <version> tools <id>": doctor says ! for each one built
# from other tools/ sources than the tree's share/tools-id, and nothing for
# a match, for an unknown id, or for an older helper's two-field --version.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

have make || {
    skip "helper-version: make isn't installed"
    exit 0
}
prefix="${TMPDIR:?}/hv-prefix"
if ! out="$(make -s -C "${ROOT}" install-sh "PREFIX=${prefix}" TOOLS_ID=0123456789ab 2>&1)"; then
    fail "helper-version: make install-sh: ${out}"
    exit 0
fi
lib="${prefix}/lib/idiot"
version="$(cat "${lib}/share/version")"
[ "$(cat "${lib}/share/tools-id")" = 0123456789ab ] &&
    ok "helper-version: make install-sh records share/tools-id" ||
    fail "helper-version: share/tools-id: $(cat "${lib}/share/tools-id" 2>&1)"

# fakes <--version line after the name>: each helper prints "<name> <that>"
fakes() {
    for h in idiot-store idiot-helper idiot-fetch; do
        printf '#!/bin/sh\necho "%s %s"\n' "${h}" "${1}" >"${lib}/libexec/${h}"
        chmod +x "${lib}/libexec/${h}"
    done
}
doctor() { IDIOT_SHELL=bash "${prefix}/bin/idiot" doctor 2>&1 | sed -n '/^Install/,/^$/p'; }

fakes "${version} tools ba9876543210"
out="$(doctor)"
[ "$(printf '%s\n' "${out}" | grep -c "was built from tools ba9876543210, idiot's are 0123456789ab — rebuild it with: make install")" -eq 3 ] &&
    ok "helper-version: three ! lines for helpers from other tools/ sources" ||
    fail "helper-version: mismatch: ${out}"
fakes "${version} tools 0123456789ab"
out="$(doctor)"
! printf '%s\n' "${out}" | grep -q 'built from tools' &&
    [ "$(printf '%s\n' "${out}" | grep -c '✓ idiot-\(store helper\|helper\|fetch\)')" -eq 3 ] &&
    ok "helper-version: no ! when the helpers match" || fail "helper-version: match: ${out}"
fakes "dev tools unknown"
! doctor | grep -q 'built from tools' && ok "helper-version: an unknown identity says nothing" ||
    fail "helper-version: unknown: $(doctor)"
fakes "v0.11.0"
! doctor | grep -q 'built from tools' && ok "helper-version: an older helper's --version says nothing" ||
    fail "helper-version: old format: $(doctor)"
rm -rf "${prefix:?}"
