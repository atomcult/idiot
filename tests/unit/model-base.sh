# shellcheck shell=sh
# tests/unit/model-base.sh - a model's bases and the old model format
#
# share/assertion.sh's offline parts: the essentials each base proposes
# (core16 and core18 only a gadget and a kernel), the base check
# (any snap name, core20 or later for a classic model), records
# turned into the old format (gadget, kernel, required-snaps; no grade;
# no base for core16) and back. No store: nothing is looked up.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck disable=SC2034 # as_arch, as_classic and work are assertion.sh's
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"
# shellcheck source=share/assertion.sh
. "${ROOT}/share/assertion.sh"

work="$(mktemp -d)"
as_init

# ess <arch> <base>: as_essentials' lines, joined by ";"
ess() {
    as_arch="${1}"
    as_essentials "${2}" | paste -sd ';' -
}

[ "$(ess amd64 core18)" = "gadget pc 18/stable;kernel pc-kernel 18/stable" ] &&
    ok "model base: core18 proposes pc=18 and pc-kernel=18 only" ||
    fail "model base: core18: $(ess amd64 core18)"
[ "$(ess amd64 core16)" = "gadget pc latest/stable;kernel pc-kernel latest/stable" ] &&
    ok "model base: core16 proposes pc and pc-kernel in latest" ||
    fail "model base: core16: $(ess amd64 core16)"
[ "$(ess arm64 core18)" = "gadget;kernel" ] &&
    ok "model base: core18 on arm64 asks for the gadget and kernel" ||
    fail "model base: core18 arm64: $(ess arm64 core18)"
case "$(ess amd64 core24)" in
*"base core24 latest/stable"*"gadget pc 24/stable"*"extra console-conf 24/stable"*)
    ok "model base: core24 still proposes its base snap and console-conf"
    ;;
*) fail "model base: core24: $(ess amd64 core24)" ;;
esac

# base <base> [classic]: as_model_base_check in a subshell (as_fail dies)
base() {
    : >"${as_rec}"
    as_set base "${1}"
    as_classic="${2:-0}"
    (as_model_base_check) 2>"${work}/err"
}
for b in ${AS_BASES}; do
    base "${b}" && ok "model base: ${b} taken" || fail "model base: ${b} refused: $(cat "${work}/err")"
done
# any snap name can be a base: the check (idiot-helper's) wants a snap
# entry of type base for one that isn't Canonical's
base core22-desktop && ok "model base: core22-desktop taken" ||
    fail "model base: core22-desktop refused: $(cat "${work}/err")"
[ "$(ess amd64 core22-desktop)" = "snapd snapd latest/stable;base core22-desktop latest/stable;gadget;kernel" ] &&
    ok "model base: core22-desktop proposes snapd and itself, asks for the gadget and kernel" ||
    fail "model base: core22-desktop: $(ess amd64 core22-desktop)"
base core18 1 && fail "model base: a classic core18 taken" ||
    { grep -q 'core20 or later' "${work}/err" && ok "model base: a classic model's base is core20 or later" ||
        fail "model base: classic core18: $(cat "${work}/err")"; }
base core22 1 && ok "model base: a classic core22 taken" || fail "model base: classic core22: $(cat "${work}/err")"

# a core18 model's records, as the writer keeps them
old() {
    : >"${as_rec}"
    as_set model old
    as_set base "${1}"
    as_set grade signed
    as_put s snapd
    as_put f type snapd
    as_put f default-channel latest/stable
    as_put s "${1}"
    as_put f type base
    as_put f default-channel latest/stable
    as_put s pc
    as_put f type gadget
    as_put f default-channel "${2}"
    as_put s pc-kernel
    as_put f type kernel
    as_put f default-channel "${2}"
    as_put s hello
    as_put f id abc
    as_put f type app
    as_put f default-channel latest/stable
    as_put f presence required
}
old core18 18/stable
as_old_records | sort >"${work}/out"
printf 'h\tbase\tcore18\nh\tgadget\tpc=18\nh\tkernel\tpc-kernel=18\nh\tmodel\told\nl\trequired-snaps\thello\n' |
    sort >"${work}/want"
cmp -s "${work}/out" "${work}/want" && [ ! -s "${work}/old.problems" ] &&
    ok "model base: core18 records in the old format: gadget, kernel, required-snaps, no grade" ||
    fail "model base: core18 old format: $(tr '\t\n' ' |' <"${work}/out")"

old core16 latest/stable
as_old_records >"${work}/out"
! grep -q "^h${AS_TAB}base" "${work}/out" && grep -q "^h${AS_TAB}gadget${AS_TAB}pc\$" "${work}/out" &&
    ok "model base: core16 has no base header, and pc with no track" ||
    fail "model base: core16 old format: $(tr '\t\n' ' |' <"${work}/out")"

old core18 18/stable
as_put s extra
as_put f default-channel latest/edge
as_put f presence optional
as_old_records >/dev/null
grep -q "can't make extra optional" "${work}/old.problems" &&
    grep -q "can't give extra a channel" "${work}/old.problems" &&
    ok "model base: an optional snap or a channel is a problem in the old format" ||
    fail "model base: old-format problems: $(cat "${work}/old.problems")"

# back from a core16 draft's records: base core16, the snaps again
printf 'h\tmodel\told\nh\tgadget\tpc\nh\tkernel\tpc-kernel=18\nl\trequired-snaps\thello\n' >"${work}/recs"
as_from_old_records "${work}/recs"
grep -q "^h${AS_TAB}base${AS_TAB}core16\$" "${work}/recs" &&
    grep -q "^f${AS_TAB}default-channel${AS_TAB}18/stable\$" "${work}/recs" &&
    [ "$(grep -c "^s${AS_TAB}" "${work}/recs")" -eq 3 ] &&
    ! grep -q "^[hl]${AS_TAB}\(gadget\|kernel\|required-snaps\)" "${work}/recs" &&
    ok "model base: an old-format draft read back as snaps, base core16 when it has none" ||
    fail "model base: from the old format: $(tr '\t\n' ' |' <"${work}/recs")"

printf 'h\tmodel\tnew\nh\tbase\tcore26\ns\tpc\nf\ttype\tgadget\n' >"${work}/recs"
cp "${work}/recs" "${work}/recs.was"
as_from_old_records "${work}/recs"
cmp -s "${work}/recs" "${work}/recs.was" &&
    ok "model base: a snaps-list draft is left as it is" ||
    fail "model base: snaps-list draft changed: $(tr '\t\n' ' |' <"${work}/recs")"

# the sheet's table: every base for each kind, classic from core20
mkdir -p "${work}/choices"
as_arch=amd64
as_classic=0
as_sheet_essentials
t="${work}/choices/essentials"
grep -q "^core${AS_TAB}core18${AS_TAB}gadget${AS_TAB}pc${AS_TAB}18/stable\$" "${t}" &&
    grep -q "^core${AS_TAB}core24${AS_TAB}extra${AS_TAB}console-conf${AS_TAB}24/stable\$" "${t}" &&
    grep -q "^classic${AS_TAB}core22${AS_TAB}gadget?${AS_TAB}${AS_TAB}\$" "${t}" &&
    ! grep -q "^classic${AS_TAB}core1[68]" "${t}" && [ "${as_classic}" -eq 0 ] &&
    ok "model base: the sheet's essentials table, every base, classic from core20" ||
    fail "model base: essentials table: $(head -n 5 "${t}" | tr '\t\n' ' |')"

rm -rf "${work:?}"
