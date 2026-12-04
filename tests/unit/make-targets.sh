# shellcheck shell=sh
# tests/unit/make-targets.sh - the Makefile's help and snap targets
#
# Plain make lists the targets; every .PHONY target has a description in
# make help; snap-clean's parts are the ones snap/snapcraft.yaml's
# override-build scripts call snap/local/ from; an unknown ARCH is refused
# before snapcraft runs (a stub snapcraft on PATH records any call); and
# bare-host refuses without a built snap. No snap, LXD or network.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

mk="${ROOT}/Makefile"
m() { make --no-print-directory -f "${mk}" -C "${ROOT}" "$@" 2>&1; }

out="$(m)"
case "${out}" in
'Usage: make'*) ok "make: plain make lists the targets" ;;
*) fail "make: plain make: $(printf '%s' "${out}" | head -n 2)" ;;
esac

help="$(m help)"
missing=''
# shellcheck disable=SC2013 # the .PHONY line's words, on purpose
for t in $(sed -n 's/^\.PHONY: *//p' "${mk}"); do
    printf '%s\n' "${help}" | grep -Eq "^  ${t} +[^ ]" || missing="${missing} ${t}"
done
[ -z "${missing}" ] &&
    ok "make: every target has a description in make help" ||
    fail "make: no description in make help for:${missing}"

# the parts whose override-build calls a snap/local/ script, directly or
# through the &component-build anchor
want="$(awk '
	/^parts:/ { inparts = 1; next }
	inparts && /^[^ ]/ { inparts = 0 }
	!inparts { next }
	/^  [a-z0-9-]+:$/ { part = $1; sub(/:$/, "", part); inob = 0; next }
	/^    override-build: \*component-build/ { print part; next }
	/^    override-build:/ { inob = 1; next }
	inob && /^    [^ ]/ { inob = 0 }
	inob && /snap\/local\// { print part; inob = 0 }
' "${ROOT}/snap/snapcraft.yaml" | sort -u | tr '\n' ' ')"
have="$(m -s -p help 2>/dev/null | sed -n 's/^SNAP_SCRIPT_PARTS = //p' | tr -s ' \t' '\n' | grep . | sort -u | tr '\n' ' ')"
[ -n "${want}" ] && [ "${want}" = "${have}" ] &&
    ok "make: snap-clean cleans every part that calls snap/local/ ($(printf '%s' "${want}" | wc -w))" ||
    fail "make: SNAP_SCRIPT_PARTS is '${have}', snapcraft.yaml calls snap/local/ from '${want}'"

bin="${TMPDIR:?}/mk-bin"
mkdir -p "${bin}"
printf '#!/bin/sh\necho called >"%s"\n' "${TMPDIR}/snapcraft-called" >"${bin}/snapcraft"
chmod +x "${bin}/snapcraft"
out="$(PATH="${bin}:${PATH}" m snap ARCH=sparc)"
rc=$?
[ "${rc}" -ne 0 ] && [ ! -e "${TMPDIR}/snapcraft-called" ] &&
    printf '%s' "${out}" | grep -q 'ARCH must be one of: amd64 arm64 armhf riscv64' &&
    ok "make: snap refuses an unknown ARCH before snapcraft runs" ||
    fail "make: snap ARCH=sparc: rc ${rc}: ${out}"

# bare-host in a directory with nothing built
empty="${TMPDIR}/mk-empty"
mkdir -p "${empty}"
out="$(make --no-print-directory -f "${mk}" -C "${empty}" bare-host ARCH=riscv64 2>&1)"
rc=$?
[ "${rc}" -ne 0 ] && printf '%s' "${out}" | grep -q 'no snap in build/riscv64/: run make snap ARCH=riscv64 first' &&
    ok "make: bare-host refuses without a built snap" ||
    fail "make: bare-host with nothing built: rc ${rc}: ${out}"
