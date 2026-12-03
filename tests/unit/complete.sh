# shellcheck shell=sh
# tests/unit/complete.sh - idiot __complete's values and the snap cache
#
# From the source tree, offline: fixed lists (store roles, kernel
# flavours), comma-separated lists, nothing instead of files, a VM's name
# for inspect state, a snap's components, and the snap cache keeping the
# 5000 most recently recorded names (pruning the channels of one that
# drops off).

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

# cpl <expected, space-separated> <words...>
cpl() {
    _want="${1}"
    shift
    _got="$(idiot __complete "$@" 2>/dev/null | tr '\n' ' ' | sed 's/ $//')"
    [ "${_got}" = "${_want}" ] && ok "complete: '$*' gives '${_want}'" ||
        fail "complete: '$*': got '${_got}'"
}

cpl "access admin review view" store members --role ''
cpl "classic devmode strict" store browse --confinement ''
cpl "raspi" kernel noble ra
cpl "resolute" kernel --series res
cpl "bionic" kernel bi
cpl "bash fish zsh" init ''
cpl "package_push" auth add ci --permissions package_p
cpl "package_access,package_manage package_access,package_metrics" auth add ci --permissions package_access,package_m
cpl "auth,arch auth,lp auth,store" profile save w --fields auth,
cpl "store,cred" prompt --format store,c
cpl "" store browse --name ''
cpl "" vm boot --ssh-port ''
# the shorter form (idiot vm <image>) takes vm boot's options; vm alone lists subcommands
cpl "--memory" vm --mem
cpl "--ssh-port" vm core.img --ssh
cpl "scp snapshot ssh stop" vm s
cpl ":files" assertion new model -o ''
cpl "1d 1h 1w 30d 8h" assertion new system-user --for ''

mkdir -p "${IDIOT_DATA_HOME}/examples" && printf 'https://example.com/x\n' >"${IDIOT_DATA_HOME}/examples/unit-ex"
cpl "pc-gadget pi-gadget" example p
cpl "unit-ex update" example u
cpl "unit-ex" example remove ''
rm -rf "${IDIOT_DATA_HOME:?}/examples"

mkdir -p "${IDIOT_DATA_HOME}/vm/unit-vm" && : >"${IDIOT_DATA_HOME}/vm/unit-vm/vm.conf"
cpl "unit-vm" inspect state --name unit-
rm -rf "${IDIOT_DATA_HOME:?}/vm/unit-vm"

# sc <store id> <code>: snapcache.sh's writers, as the store commands run them
sc() { UBUNTU_STORE_ID="${1}" sh -c '. "${0}/share/snapcache.sh"; '"${2}" "${ROOT}"; }
cpls() (
    UBUNTU_STORE_ID="${1}"
    export UBUNTU_STORE_ID
    shift
    cpl "$@"
)
d="${IDIOT_CACHE_DIR}/complete/unit"

printf 'ce-kernel\n' | sc unit snapcache_add_snaps
printf 'wifi-modules\ngpu-modules\nBad_Name\n' | sc unit 'snapcache_set_components ce-kernel'
cpls unit "ce-kernel+wifi-modules" store check ce-kernel+w
cpls unit "gpu-modules wifi-modules" store check ce-kernel ''
cpls unit "" store check ce-kernel+x ''
sc unit 'snapcache_set_components ce-kernel' </dev/null
[ ! -e "${d}/components/ce-kernel" ] && ok "snap cache: no components removes the file" ||
    fail "snap cache: components/ce-kernel is still there"

seq -f 'bh-%04g' 1 5000 | sc unit snapcache_add_snaps
mkdir -p "${d}/channels" && printf 'latest/stable\n' >"${d}/channels/bh-5000"
printf 'zz-new\n' | sc unit snapcache_add_snaps
[ "$(sed -n 1p "${d}/snaps")" = zz-new ] && ! grep -qx bh-5000 "${d}/snaps" &&
    [ ! -e "${d}/channels/bh-5000" ] && [ "$(wc -l <"${d}/snaps")" -eq 5000 ] &&
    ok "snap cache: a new name goes first and drops the least recent, with its channels" ||
    fail "snap cache: $(wc -l <"${d}/snaps") names, first $(sed -n 1p "${d}/snaps"), bh-5000 $(grep -cx bh-5000 "${d}/snaps")"
printf 'bh-4999\n' | sc unit snapcache_add_snaps
printf 'zz-newer\n' | sc unit snapcache_add_snaps
grep -qx bh-4999 "${d}/snaps" && ! grep -qx bh-4998 "${d}/snaps" &&
    ok "snap cache: a name recorded again moves to the front" ||
    fail "snap cache: bh-4999 $(grep -cx bh-4999 "${d}/snaps"), bh-4998 $(grep -cx bh-4998 "${d}/snaps")"
cpls unit "zz-new zz-newer" store check zz
rm -rf "${d:?}"
