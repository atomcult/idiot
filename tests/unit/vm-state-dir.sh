# shellcheck shell=sh
# tests/unit/vm-state-dir.sh - a --state-dir is one VM's, and idiot's
#
# idiot vm boot --state-dir refuses a directory with files that aren't a
# VM's and one another VM uses (through a link too), keeps no name for a
# VM that never came to exist, and refuses recorded forwards that aren't
# ports; idiot vm delete leaves a snapshots directory entry it didn't
# make. A comma in a path is escaped for qemu, and a VM directory its
# options can't carry is refused. Everything here fails or finishes before an emulator would start:
# no qemu, no KVM. VMs are made by hand (a vm.conf, and a link for a
# --state-dir), as idiot vm boot leaves them.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

vms="${IDIOT_DATA_HOME:?}/vm"
t="$(mktemp -d)"
mkdir -p "${vms}"
: >"${t}/core.img"
boot() { IDIOT_SHELL=bash idiot vm boot "$@" 2>&1; }

# a VM "a" in --state-dir ${t}/vms, stopped (its image is gone)
mkdir -p "${t}/vms"
printf 'image=%s\narch=amd64\nsb=1\nin_place=0\n' "${t}/gone.img" >"${t}/vms/vm.conf"
ln -s "${t}/vms" "${vms}/a"

mkdir -p "${t}/proj"
: >"${t}/proj/notes.txt"
out="$(boot --name p --state-dir "${t}/proj" "${t}/core.img")" && rc=0 || rc=$?
[ "${rc}" -ne 0 ] && printf '%s' "${out}" | grep -q "holds files that aren't a VM's" &&
    [ ! -e "${vms}/p" ] && [ ! -L "${vms}/p" ] && [ "$(ls -A "${t}/proj")" = notes.txt ] &&
    ok "vm state dir: a directory with other files is refused, untouched" ||
    fail "vm state dir: other files: rc=${rc} ${out}"

out="$(boot --name b --state-dir "${t}/vms" "${t}/core.img")" && rc=0 || rc=$?
[ "${rc}" -ne 0 ] && printf '%s' "${out}" | grep -q "is VM 'a's state directory" && [ ! -L "${vms}/b" ] &&
    ok "vm state dir: another VM's directory is refused, naming it" ||
    fail "vm state dir: shared: rc=${rc} ${out}"

ln -s "${t}/vms" "${t}/link"
out="$(boot --name b --state-dir "${t}/link" "${t}/core.img")" && rc=0 || rc=$?
[ "${rc}" -ne 0 ] && printf '%s' "${out}" | grep -q "is VM 'a's state directory" && [ ! -L "${vms}/b" ] &&
    ok "vm state dir: the same directory through a link is refused" ||
    fail "vm state dir: through a link: rc=${rc} ${out}"

# its own VM again: accepted (it then stops at the missing image)
out="$(boot --name a --state-dir "${t}/link")" && rc=0 || rc=$?
printf '%s' "${out}" | grep -q "image not found: ${t}/gone.img" && [ -L "${vms}/a" ] &&
    ok "vm state dir: a VM's own directory is taken again, however spelled" ||
    fail "vm state dir: own again: rc=${rc} ${out}"

out="$(boot --name n --state-dir "${t}/new")" && rc=0 || rc=$?
[ "${rc}" -ne 0 ] && [ ! -L "${vms}/n" ] && [ ! -e "${t}/new" ] &&
    ok "vm state dir: a first boot that fails keeps no name and no directory" ||
    fail "vm state dir: failed first boot: rc=${rc} ${out} $(ls -la "${vms}")"

# (the boot above recorded its own, empty, forwards)
grep -v '^ports=' "${t}/vms/vm.conf" >"${t}/conf" && mv "${t}/conf" "${t}/vms/vm.conf"
printf 'ports=8080:80,tftp=/home/u\n' >>"${t}/vms/vm.conf"
out="$(boot --name a)" && rc=0 || rc=$?
[ "${rc}" -ne 0 ] && printf '%s' "${out}" | grep -q "records the forwards '8080:80,tftp=/home/u'" &&
    ok "vm state dir: recorded forwards that aren't ports fail the boot" ||
    fail "vm state dir: recorded forwards: rc=${rc} ${out}"

# delete: idiot's snapshot goes, a directory the user made there stays
mkdir -p "${t}/vms/snapshots/s1" "${t}/vms/snapshots/mine" "${t}/vms/snapshots/.new.half"
printf 'created=1\n' >"${t}/vms/snapshots/s1/snapshot.conf"
: >"${t}/vms/snapshots/mine/keep"
out="$(IDIOT_SHELL=bash idiot vm delete --yes a 2>&1)" && rc=0 || rc=$?
[ "${rc}" -eq 0 ] && [ -f "${t}/vms/snapshots/mine/keep" ] && [ ! -e "${t}/vms/snapshots/s1" ] &&
    [ ! -e "${t}/vms/snapshots/.new.half" ] && [ ! -e "${t}/vms/vm.conf" ] && [ ! -L "${vms}/a" ] &&
    printf '%s' "${out}" | grep -q 'it holds other files' &&
    ok "vm delete: in a --state-dir, only idiot's snapshots go" ||
    fail "vm delete: state dir snapshots: rc=${rc} ${out} $(ls -A "${t}/vms/snapshots" 2>&1)"

# paths in the emulator's options: a comma is escaped, and a VM directory
# the options can't carry is refused before anything starts
IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"
include vm.sh
[ "$(vm_qemu_value '/a b/core,24,x.img')" = '/a b/core,,24,,x.img' ] && [ "$(vm_qemu_value /plain.img)" = /plain.img ] &&
    ok "vm paths: a comma in a path is doubled for qemu" ||
    fail "vm paths: vm_qemu_value gave $(vm_qemu_value '/a b/core,24,x.img')"
for d in "${t}/My Data/vm" "${t}/a,b/vm"; do
    out="$(IDIOT_VM_DIR="${d}" boot --name c "${t}/core.img")" && rc=0 || rc=$?
    [ "${rc}" -ne 0 ] && printf '%s' "${out}" | grep -qF "'${d}'" && [ ! -e "${d}" ] ||
        bad="${bad:-} '${d}'"
done
[ -z "${bad:-}" ] &&
    ok "vm paths: a VM directory with a space or a comma is refused, nothing made" ||
    fail "vm paths: not refused:${bad}"

rm -rf "${t:?}"
