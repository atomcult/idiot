# shellcheck shell=sh
# tests/unit/check-components-elf.sh - every binary is for the snap's arch
#
# snap/local/check-components --elf on a tree of hand-made ELF files (a
# header and one program header, no code): a program and a library for the
# right machine pass; a program for another machine in libexec, a library
# for another machine and a program with a loader under lib are named;
# another machine's firmware under share/, lib/firmware or a static file
# under lib (OpenSBI's) is not. 32- and 64-bit alike. No snap needed.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

cc="${ROOT}/snap/local/check-components"
t="${TMPDIR:?}/elf"

# le <value> <bytes>: <value> as little-endian bytes, octal escapes for printf
le() {
    _v="${1}"
    _i=0
    while [ "${_i}" -lt "${2}" ]; do
        printf '\\%03o' $((_v % 256))
        _v=$((_v / 256))
        _i=$((_i + 1))
    done
}

# mkelf <path> <class 1|2> <e_type> <e_machine> <p_type>: an ELF file with
# one program header of type <p_type> (3: PT_INTERP, 1: PT_LOAD)
mkelf() {
    mkdir -p "$(dirname "${1}")"
    if [ "${2}" = 2 ]; then
        h="\\177ELF$(le 2 1)$(le 1 1)$(le 1 1)$(le 0 9)$(le "${3}" 2)$(le "${4}" 2)$(le 1 4)"
        h="${h}$(le 0 8)$(le 64 8)$(le 0 8)$(le 0 4)$(le 64 2)$(le 56 2)$(le 1 2)$(le 0 6)"
        p="$(le "${5}" 4)$(le 0 52)"
    else
        h="\\177ELF$(le 1 1)$(le 1 1)$(le 1 1)$(le 0 9)$(le "${3}" 2)$(le "${4}" 2)$(le 1 4)"
        h="${h}$(le 0 4)$(le 52 4)$(le 0 4)$(le 0 4)$(le 52 2)$(le 32 2)$(le 1 2)$(le 0 6)"
        p="$(le "${5}" 4)$(le 0 28)"
    fi
    # shellcheck disable=SC2059 # the escapes are the format, on purpose
    printf "${h}${p}" >"${1}"
}

# riscv64 (243) is right; x86-64 (62) and arm (40) are wrong
mkelf "${t}/usr/bin/good" 2 3 243 3
mkelf "${t}/usr/lib/riscv64-linux-gnu/libgood.so.1" 2 3 243 1
mkelf "${t}/lib/idiot/libexec/idiot-helper" 2 3 62 3
mkelf "${t}/usr/lib/riscv64-linux-gnu/libwrong.so.2" 2 3 62 1
mkelf "${t}/usr/lib/qemu/helper" 1 3 40 3
mkelf "${t}/usr/lib/swtpm/prog" 2 3 62 3
mkelf "${t}/usr/share/qemu/s390-ccw.img" 2 2 22 1
mkelf "${t}/lib/firmware/blob.elf" 2 2 62 1
mkelf "${t}/usr/lib/riscv32-linux-gnu/opensbi/generic/fw_dynamic.elf" 1 3 62 1
: >"${t}/usr/bin/not-elf"

out="$(sh "${cc}" --elf "${t}" riscv64)"
rc=$?
want="$(printf '%s\n' 'lib/idiot/libexec/idiot-helper: x86-64' 'usr/lib/qemu/helper: arm' \
    'usr/lib/riscv64-linux-gnu/libwrong.so.2: x86-64' 'usr/lib/swtpm/prog: x86-64')"
[ "${rc}" -ne 0 ] && [ "$(printf '%s\n' "${out}" | sort)" = "${want}" ] &&
    ok "check-components --elf: wrong-machine programs and libraries named, firmware left out" ||
    fail "check-components --elf: rc ${rc}: ${out}"

rm -f "${t}/lib/idiot/libexec/idiot-helper" "${t}/usr/lib/riscv64-linux-gnu/libwrong.so.2" \
    "${t}/usr/lib/qemu/helper" "${t}/usr/lib/swtpm/prog"
out="$(sh "${cc}" --elf "${t}" riscv64)" &&
    ok "check-components --elf: passes once every binary is riscv64" ||
    fail "check-components --elf: still fails: ${out}"

# a cross build's duplicates: the build machine's copy goes where the
# target's is beside it; one without is reported and kept
d="${TMPDIR}/dedupe"
mkelf "${d}/usr/lib/x86_64-linux-gnu/libgdbm.so.6.0.0" 2 3 62 1
mkelf "${d}/usr/lib/aarch64-linux-gnu/libgdbm.so.6.0.0" 2 3 183 1
ln -s libgdbm.so.6.0.0 "${d}/usr/lib/x86_64-linux-gnu/libgdbm.so.6"
mkelf "${d}/usr/lib/python3.14/lib-dynload/_ssl.cpython-314-x86_64-linux-gnu.so" 2 3 62 1
mkelf "${d}/usr/lib/python3.14/lib-dynload/_ssl.cpython-314-aarch64-linux-gnu.so" 2 3 183 1
mkelf "${d}/usr/lib/x86_64-linux-gnu/liblonely.so.1" 2 3 62 1
mkelf "${d}/usr/bin/tool" 2 3 183 3
# shellcheck source=snap/local/elf-lib
. "${ROOT}/snap/local/elf-lib"
out="$(elf_dedupe "${d}" arm64 x86_64-linux-gnu aarch64-linux-gnu)"
[ "${out}" = usr/lib/x86_64-linux-gnu/liblonely.so.1 ] &&
    [ ! -e "${d}/usr/lib/x86_64-linux-gnu/libgdbm.so.6.0.0" ] && [ ! -L "${d}/usr/lib/x86_64-linux-gnu/libgdbm.so.6" ] &&
    [ ! -e "${d}/usr/lib/python3.14/lib-dynload/_ssl.cpython-314-x86_64-linux-gnu.so" ] &&
    [ -e "${d}/usr/lib/aarch64-linux-gnu/libgdbm.so.6.0.0" ] && [ -e "${d}/usr/lib/x86_64-linux-gnu/liblonely.so.1" ] &&
    [ -e "${d}/usr/bin/tool" ] &&
    ok "elf_dedupe: duplicates and their dangling links go, a lone build-machine binary is named" ||
    fail "elf_dedupe: '${out}': $(find "${d}" | sort | tr '\n' ' ')"
