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
# a shorter form (idiot example <repo>) takes its subcommand's options;
# vm has none: no options of its own, only its subcommands
cpl "--bare --branch" example pc-gadget --b
cpl "" vm --mem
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

# assertion fetch's keys: from the assertion cache and idiot's state only
w="${IDIOT_CACHE_DIR:?}/whoami"
mkdir -p "${IDIOT_DATA_HOME:?}/auth" "${IDIOT_DATA_HOME}/stores" "${w}" "${TMPDIR}/cbin"
printf 'cred\n' >"${IDIOT_DATA_HOME}/auth/work"
printf 'id: workAcct\nusername: lauren-brock\n' >"${w}/work"
printf 'IoTstore1\n' >"${IDIOT_DATA_HOME}/stores/iot"
printf 'brandAcct\n' >"${IDIOT_DATA_HOME}/stores/.brand.IoTstore1"
c="${IDIOT_CACHE_DIR}/complete"
mkdir -p "${c}/brand/brandAcct" "${c}/brand/canonical" "${c}/account/workAcct"
printf 'ls-demo\nnas\n' >"${c}/brand/brandAcct/models"
printf 'serial-key\tbrandSha\n' >"${c}/brand/brandAcct/signing-keys"
printf 'ubuntu-core-24-amd64\n' >"${c}/brand/canonical/models"
printf 'kiosk-set\n' >"${c}/account/workAcct/validation-sets"
cat >"${TMPDIR}/cbin/snap" <<'STUB'
#!/bin/sh
[ "${1}" = keys ] && printf 'Name       SHA3-384\nbrand-key  localSha\n'
STUB
chmod +x "${TMPDIR}/cbin/snap"
PATH="${TMPDIR}/cbin:${PATH}"
cpl "iot/ls-demo iot/nas" assertion fetch model iot/
cpl "canonical/ubuntu-core-24-amd64 iot/ls-demo iot/nas work/" assertion fetch model ''
cpl "workAcct/kiosk-set" assertion fetch validation-set ''
UBUNTU_STORE_ID=IoTstore1 cpl "brand-key serial-key" assertion fetch account-key ''
cpl "brand-key" assertion fetch account-key ''

# candidates are plain words: a cached name a shell would act on is never
# offered (bash inserts candidates as they are), nor recorded
# shellcheck disable=SC2016 # the $(id) is a name the cache must refuse, not run
printf 'ls-demo\nnas\nx;touch /tmp/owned\na$(id)\n' >"${c}/brand/brandAcct/models"
cpl "iot/ls-demo iot/nas" assertion fetch model iot/
# shellcheck disable=SC2016 # as above; and the script's own expansions
printf 'pi5-model\na$(id)\nb c\nkey-a\tshaA\nkey;b\tshaB\n' |
    IDIOT_ROOT="${ROOT}" sh -c '. "${IDIOT_ROOT}/share/common.sh"; include assertcache.sh; assertcache_set brand/zzBrand models'
[ "$(cat "${c}/brand/zzBrand/models")" = "$(printf 'key-a\tshaA\npi5-model')" ] &&
    ok "complete: the assertion cache records only plain names" ||
    fail "complete: the assertion cache recorded: $(cat "${c}/brand/zzBrand/models")"
printf 'ls-demo\nnas\n' >"${c}/brand/brandAcct/models"

# files only where the help's placeholder names a file
for w in "status" "vm list" "pkg refresh" "auth add" "profile save"; do
    # shellcheck disable=SC2086 # the words split on purpose
    cpl "" ${w} ''
done
cpl ":files" assertion new system-user --from ''
cpl ":files" pkg source add --key ''
cpl ":files" kernel --dest ''
cpl ":files" auth import cred ''
cpl "" assertion new model --snap ''
cpl ":files" vm install ''

# names from idiot's state: VMs, model repositories, packages, sources
mkdir -p "${IDIOT_DATA_HOME}/vm/vm-a" "${IDIOT_DATA_HOME}/models/repo-a" \
    "${IDIOT_DATA_HOME}/pkg/state" "${IDIOT_DATA_HOME}/pkg/sources/ppa-a"
: >"${IDIOT_DATA_HOME}/vm/vm-a/vm.conf"
printf 'ripgrep\t14.1\n' >"${IDIOT_DATA_HOME}/pkg/state/installed"
cpl "vm-a" vm vars ''
cpl "vm-a" vm tpm ''
cpl "vm-a" assertion new model --name ''
cpl "vm-a" inspect image --name ''
cpl "repo-a" model remove ''
cpl "repo-a" model update ''
cpl "ripgrep" pkg remove ''
cpl "ripgrep" pkg files ''
cpl "ppa-a" pkg source remove ''
cpl "console-conf" assertion new model --no-snap con
cpl "work" vm install --cred wo
