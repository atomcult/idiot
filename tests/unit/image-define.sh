# shellcheck shell=sh
# tests/unit/image-define.sh - idiot image define
#
# A new classic image definition from options and defaults, without a
# terminal: the boards (share/imagedefs/boards), the defaults that agree
# with each other, the options, --from (the other definition's parts,
# paths rebased), secrets (0600, never shown), the check before writing,
# and plain mode's prompts and the sheet through `script`. What is written passes
# `idiot image check`. Needs an idiot-helper with `definition write`
# (make install, or cargo build --release in tools/); skipped without.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"
# shellcheck source=share/imagedef.sh
. "${ROOT}/share/imagedef.sh"

# ---- boards and series (no helper) ----------------------------------------------
[ "$(imagedef_boards amd64 | head -n 1)" = pc ] && [ "$(imagedef_boards arm64 | head -n 1)" = raspi ] &&
    [ "$(imagedef_boards armhf)" = raspi ] &&
    ok "image define: the first board for amd64 is pc, for arm64 and armhf raspi" ||
    fail "image define: boards: amd64 '$(imagedef_boards amd64)' arm64 '$(imagedef_boards arm64)'"
[ -z "$(imagedef_boards riscv64)" ] &&
    ok "image define: no board for riscv64" ||
    fail "image define: riscv64 boards: $(imagedef_boards riscv64)"
# shellcheck disable=SC2154 # imagedef_board_* are imagedef_board's
imagedef_board raspi && [ "${imagedef_board_arches}" = 'arm64 armhf' ] &&
    [ "${imagedef_board_type}" = git ] && [ "${imagedef_board_branch}" = classic ] &&
    [ "${imagedef_board_kernel}" = linux-image-raspi ] &&
    ok "image define: a board's gadget and kernel" ||
    fail "image define: raspi: ${imagedef_board_arches} ${imagedef_board_type} ${imagedef_board_kernel}"
! imagedef_board nosuch &&
    ok "image define: an unknown board" ||
    fail "image define: nosuch is a board"
[ "$(imagedef_base_series core24)" = noble ] && [ "$(imagedef_base_series core22)" = jammy ] &&
    [ "$(imagedef_base_series core26)" = resolute ] && ! imagedef_base_series core20 >/dev/null &&
    ok "image define: core24 gives noble, and an older base no series" ||
    fail "image define: base series: $(imagedef_base_series core24)"

h="$(helper_path idiot-helper)" && "${h}" definition write </dev/null >/dev/null 2>&1 || {
    skip "image define: no idiot-helper with definition write"
    exit 0
}

imagedef_is_scalar rootfs.pocket && imagedef_is_scalar customization.extra-snaps.0.channel &&
    ! imagedef_is_scalar rootfs && ! imagedef_is_scalar artifacts.img && ! imagedef_is_scalar nosuch &&
    ! imagedef_is_scalar rootfs.seed.pocket && [ "$(imagedef_key_type customization.fstab.0.dump)" = boolean ] &&
    ok "image define: which paths are scalars" ||
    fail "image define: scalar paths"

w="${TMPDIR:?}/w"
mkdir -p "${w}"
out="${TMPDIR}/out"
err="${TMPDIR}/err"
ef="${TMPDIR}/eval"
unset UBUNTU_STORE_AUTH IDIOT_ACTIVE_CRED UBUNTU_STORE_ID UBUNTU_STORE_ARCH
# run [-C <dir>] <args…>: idiot without a terminal, in ${w} (or below it)
run() {
    _d="${w}"
    [ "${1}" != -C ] || {
        _d="${w}/${2}"
        shift 2
    }
    : >"${ef}"
    (cd "${_d}" && IDIOT_ROOT="${ROOT}" IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash \
        "${ROOT}/idiot" "$@" </dev/null >"${out}" 2>"${err}")
}
# get <path> [file]: the scalar at a path of the definition written (stdout)
get() {
    "${h}" definition read "${2:-${out}}" 2>/dev/null |
        awk -F '\t' -v k="${1}" '$1 == "h" && $2 == k { print $3; exit }'
}
# model <file> <arch> [classic|core] [base]
model() {
    {
        printf 'type: model\nauthority-id: b\nseries: 16\nbrand-id: b\nmodel: desk\n'
        [ "${3:-classic}" != classic ] || printf 'classic: true\ndistribution: ubuntu\n'
        printf 'architecture: %s\n' "${2}"
        [ -z "${4:-}" ] || printf 'base: %s\n' "${4}"
        printf 'sign-key-sha3-384: k\n\nAXNpZw==\n'
    } >"${1}"
}

# ---- writing ----------------------------------------------------------------------
run image define --arch amd64 --set name=desk -o -
rc=$?
[ "${rc}" -eq 0 ] && [ "$(get name)" = desk ] && [ "$(get display-name)" = desk ] &&
    [ "$(get revision)" = 1 ] && [ "$(get class)" = preinstalled ] && [ "$(get series)" = resolute ] &&
    [ ! -s "${ef}" ] && ! ls "${w}"/.desk.yaml.* >/dev/null 2>&1 &&
    ok "image define: without a terminal, the name and the defaults on stdout, nothing left behind" ||
    fail "image define: -o -: rc=${rc} $(cat "${err}") $(head -n 6 "${out}")"
[ "$(sed -n 's/^\([a-z-]*\):.*/\1/p' "${out}" | paste -sd ' ' -)" = \
    'name display-name revision architecture series class kernel gadget rootfs artifacts' ] &&
    ok "image define: the top-level keys in ubuntu-image's order, none empty" ||
    fail "image define: keys: $(sed -n 's/^\([a-z-]*\):.*/\1/p' "${out}" | paste -sd ' ' -)"
[ "$(get gadget.url)" = 'https://github.com/snapcore/pc-gadget.git' ] && [ "$(get gadget.type)" = git ] &&
    [ "$(get gadget.branch)" = classic ] && [ "$(get kernel)" = linux-image-generic ] &&
    ok "image define: amd64 gets the pc board's gadget and kernel" ||
    fail "image define: pc board: $(get gadget.url) $(get kernel)"
[ -z "$(get rootfs.mirror)" ] && [ "$(get rootfs.seed.branch)" = resolute ] &&
    [ "$(get rootfs.seed.names.3)" = cloud-image ] &&
    ok "image define: amd64 has no mirror; Ubuntu's seeds on the series' branch" ||
    fail "image define: amd64 rootfs: mirror '$(get rootfs.mirror)' branch '$(get rootfs.seed.branch)'"
[ "$(get artifacts.img.0.name)" = desk.img ] && [ "$(get artifacts.manifest.name)" = desk.manifest ] &&
    ok "image define: the artifacts are named after the definition" ||
    fail "image define: artifacts: $(get artifacts.img.0.name) $(get artifacts.manifest.name)"

run image define --arch arm64 --set name=pi --snap hello=edge --snap core24 --package vim
rc=$?
f="${w}/pi.yaml"
[ "${rc}" -eq 0 ] && [ -f "${f}" ] && [ ! -s "${out}" ] && [ ! -s "${ef}" ] &&
    grep -q 'Wrote.*pi.yaml' "${err}" && grep -q 'idiot image check pi.yaml' "${err}" &&
    grep -q 'idiot image build pi.yaml' "${err}" &&
    ok "image define: writes <name>.yaml here, and names image check and image build" ||
    fail "image define: pi: rc=${rc} $(cat "${err}")"
[ "$(get rootfs.mirror "${f}")" = 'http://ports.ubuntu.com/' ] && [ "$(get kernel "${f}")" = linux-image-raspi ] &&
    ok "image define: arm64 gets the ports mirror and the raspi board" ||
    fail "image define: arm64: $(get rootfs.mirror "${f}") $(get kernel "${f}")"
[ "$(get customization.extra-snaps.0.name "${f}")" = hello ] &&
    [ "$(get customization.extra-snaps.0.channel "${f}")" = edge ] &&
    [ "$(get customization.extra-snaps.1.name "${f}")" = core24 ] &&
    [ -z "$(get customization.extra-snaps.1.channel "${f}")" ] &&
    [ "$(get customization.extra-packages.0.name "${f}")" = vim ] &&
    ok "image define: --snap and --package" ||
    fail "image define: snaps: $(grep -A8 customization "${f}")"
run image check pi.yaml &&
    ok "image define: what it writes passes image check" ||
    fail "image define: check: $(cat "${err}")"
[ "$(stat -c %a "${f}")" = "$(printf '%03o' "$((0666 & ~$(umask)))")" ] &&
    ok "image define: nothing secret: the mode the umask gives" ||
    fail "image define: mode $(stat -c %a "${f}")"

before="$(cksum <"${f}")"
run image define --arch arm64 --set name=pi
rc=$?
[ "${rc}" -eq 1 ] && grep -q 'pi.yaml exists.*-o <file>' "${err}" && [ "$(cksum <"${f}")" = "${before}" ] &&
    ok "image define: an existing file is refused, naming -o" ||
    fail "image define: existing: rc=${rc} $(cat "${err}")"
mkdir -p "${w}/sub"
run image define --arch arm64 --set name=pi -o sub/other.yaml &&
    [ "$(get name "${w}/sub/other.yaml")" = pi ] &&
    ok "image define: -o <file>" ||
    fail "image define: -o: $(cat "${err}")"

run image define
rc=$?
[ "${rc}" -eq 1 ] && grep -q 'no name.*--set name=' "${err}" && [ ! -s "${out}" ] &&
    ok "image define: without a terminal a missing name fails, naming it" ||
    fail "image define: no name: rc=${rc} $(cat "${err}")"

# ---- defaults that follow ---------------------------------------------------------
run image define --arch amd64 --set rootfs.seed.branch=noble --series jammy --set name=desk -o -
[ "$(get series)" = jammy ] && [ "$(get rootfs.seed.branch)" = noble ] &&
    ok "image define: a set seed branch stays when the series is another" ||
    fail "image define: set branch: $(get series) $(get rootfs.seed.branch)"
run image define --arch amd64 --series noble --set name=desk --set display-name='My Desk' -o -
[ "$(get rootfs.seed.branch)" = noble ] && [ "$(get display-name)" = 'My Desk' ] &&
    ok "image define: the seed branch follows --series; a given display name stays" ||
    fail "image define: follows: $(get rootfs.seed.branch) $(get display-name)"
run image define --arch amd64 --set name='a: b' -o - 2>/dev/null
run image define --arch amd64 --set name=desk --set display-name='a: b' --set rootfs.pocket=updates -o -
[ "$(get display-name)" = 'a: b' ] && [ "$(get rootfs.pocket)" = updates ] &&
    ok "image define: a value YAML would misread is quoted" ||
    fail "image define: quoting: $(grep display "${out}")"

# ---- boards and gadgets -------------------------------------------------------------
run image define --arch riscv64 --set name=rv -o -
rc=$?
[ "${rc}" -eq 1 ] && grep -q 'needs a gadget.*--gadget' "${err}" && [ ! -s "${out}" ] &&
    ok "image define: an architecture with no board needs --gadget" ||
    fail "image define: riscv64: rc=${rc} $(cat "${err}")"
run image define --arch riscv64 --gadget https://example.com/rv-gadget.git --set name=rv -o -
[ "$(get gadget.type)" = git ] && [ "$(get gadget.url)" = https://example.com/rv-gadget.git ] &&
    [ -z "$(get gadget.branch)" ] && [ -z "$(get kernel)" ] &&
    ok "image define: --gadget <url> is a git gadget, with no board's branch or kernel" ||
    fail "image define: --gadget url: $(cat "${err}") $(grep -A3 gadget "${out}")"
mkdir -p "${w}/gadget"
run image define --arch amd64 --gadget ./gadget --set name=desk -o -
[ "$(get gadget.type)" = directory ] && [ "$(get gadget.url)" = file://gadget ] &&
    [ -z "$(get gadget.branch)" ] && [ "$(get kernel)" = linux-image-generic ] &&
    ok "image define: --gadget <dir> is a directory gadget, relative to the definition" ||
    fail "image define: --gadget dir: $(cat "${err}") $(grep -A3 gadget "${out}")"
run image define --arch amd64 --gadget ./gadget --set name=desk -o sub/desk.yaml
[ "$(get gadget.url "${w}/sub/desk.yaml")" = "file://$(cd "${w}" && pwd -P)/gadget" ] &&
    ok "image define: a gadget directory outside the definition's is absolute" ||
    fail "image define: gadget outside: $(get gadget.url "${w}/sub/desk.yaml") $(cat "${err}")"
run image define --arch amd64 --board raspi --set name=x -o -
rc=$?
[ "${rc}" -eq 1 ] && grep -q "no board 'raspi' for amd64.*boards for amd64: pc" "${err}" &&
    ok "image define: a board for another architecture is refused, listing this one's" ||
    fail "image define: wrong board: rc=${rc} $(cat "${err}")"
run image define --arch armhf --board raspi --set name=x -o - && [ "$(get kernel)" = linux-image-raspi ] &&
    ok "image define: --board" ||
    fail "image define: --board: $(cat "${err}")"
# the final check sees the files as the definition will: a prebuilt gadget
# directory that isn't there stops the write
run image define --arch amd64 --set gadget.type=prebuilt --set gadget.url=file://nowhere --set name=pre
rc=$?
[ "${rc}" -eq 1 ] && grep -q 'gadget.url.*directory not found' "${err}" && [ ! -e "${w}/pre.yaml" ] &&
    ! ls "${w}"/.pre.yaml.* >/dev/null 2>&1 &&
    ok "image define: a missing prebuilt gadget directory stops the write" ||
    fail "image define: prebuilt: rc=${rc} $(cat "${err}")"

# ---- options ----------------------------------------------------------------------
run image define --set rootfs=x --set name=desk -o -
rc=$?
[ "${rc}" -eq 1 ] && grep -q -- '--set rootfs:' "${err}" &&
    ok "image define: --set of a path that isn't a scalar is refused, naming it" ||
    fail "image define: --set rootfs: rc=${rc} $(cat "${err}")"
run image define --class desktop --set name=desk -o -
rc=$?
[ "${rc}" -eq 1 ] && grep -q "class.*'desktop'.*preinstalled cloud installer" "${err}" &&
    ok "image define: a --class the check would refuse" ||
    fail "image define: --class: rc=${rc} $(cat "${err}")"
run image define --arch x86 --set name=desk -o -
rc=$?
[ "${rc}" -eq 1 ] && grep -q "arch.*'x86'" "${err}" &&
    ok "image define: an --arch the check would refuse" ||
    fail "image define: --arch: rc=${rc} $(cat "${err}")"

model "${w}/desk.model" arm64 classic core24
run image define --model desk.model --set name=desk -o -
rc=$?
[ "${rc}" -eq 0 ] && [ "$(get model-assertion)" = file://desk.model ] && [ "$(get architecture)" = arm64 ] &&
    [ "$(get series)" = noble ] && [ "$(get rootfs.seed.branch)" = noble ] &&
    ok "image define: --model sets the model, its architecture and its base's series" ||
    fail "image define: --model: rc=${rc} $(cat "${err}") $(head -n 12 "${out}")"
run image define --model desk.model --set name=desk -o sub/m.yaml
[ "$(get model-assertion "${w}/sub/m.yaml")" = "file://$(cd "${w}" && pwd -P)/desk.model" ] &&
    ok "image define: a model outside the definition's directory is an absolute path" ||
    fail "image define: model outside: $(get model-assertion "${w}/sub/m.yaml") $(cat "${err}")"
run image define --model desk.model --arch amd64 --set name=desk -o -
rc=$?
[ "${rc}" -eq 1 ] && grep -q "arch amd64 isn't the model's architecture (arm64)" "${err}" &&
    ok "image define: an --arch that isn't the model's" ||
    fail "image define: --arch vs model: rc=${rc} $(cat "${err}")"
model "${w}/core.model" amd64 core core24
run image define --model core.model --set name=desk -o -
rc=$?
[ "${rc}" -eq 1 ] && grep -q 'classic image needs a classic model' "${err}" && [ ! -s "${out}" ] &&
    ok "image define: an Ubuntu Core model is refused as image check reports it" ||
    fail "image define: core model: rc=${rc} $(cat "${err}")"

# ---- from another definition ------------------------------------------------------
mkdir -p "${w}/old/files"
: >"${w}/old/files/motd"
cat >"${w}/old/kiosk.yaml" <<'DEF'
# a kiosk
name: kiosk
display-name: Kiosk
revision: 7
architecture: arm64
series: noble
class: preinstalled
kernel: linux-image-raspi
gadget:
  url: https://example.com/kiosk-gadget.git
  type: git
  ref: v2
rootfs:
  mirror: http://ports.ubuntu.com/
  pocket: updates
  seed:
    urls:
      - git://example.com/seeds/
    branch: noble
    names:
      - kiosk
customization:
  extra-snaps:
    - name: chromium
      channel: stable
  extra-ppas:
    - name: canonical/private
      fingerprint: 0123456789ABCDEF0123456789ABCDEF01234567
      auth: "user:s3cr3tppa"
  manual:
    execute:
      - path: /usr/bin/setup-kiosk
      - path: /usr/bin/lock-down
    copy-file:
      - source: files/motd
        destination: /etc/motd
artifacts:
  img:
    - name: kiosk.img
    - name: kiosk-recovery.img
  manifest:
    name: image.manifest
DEF
run image define --from old/kiosk.yaml --set name=desk --snap hello -o desk.yaml
rc=$?
f="${w}/desk.yaml"
[ "${rc}" -eq 0 ] && [ "$(get name "${f}")" = desk ] && [ "$(get display-name "${f}")" = desk ] &&
    [ "$(get revision "${f}")" = 1 ] && [ "$(get series "${f}")" = noble ] &&
    [ "$(get architecture "${f}")" = arm64 ] && [ "$(get gadget.ref "${f}")" = v2 ] &&
    [ "$(get rootfs.seed.names.0 "${f}")" = kiosk ] && [ -z "$(get rootfs.seed.names.1 "${f}")" ] &&
    [ "$(get rootfs.pocket "${f}")" = updates ] &&
    ok "image define: --from: the other's series, gadget and rootfs; a new name, display name and revision" ||
    fail "image define: --from: rc=${rc} $(cat "${err}") $(head -n 14 "${f}")"
[ "$(get artifacts.img.0.name "${f}")" = desk.img ] && [ "$(get artifacts.img.1.name "${f}")" = desk-recovery.img ] &&
    [ "$(get artifacts.manifest.name "${f}")" = desk.manifest ] &&
    ok "image define: --from: the artifacts are renamed after the new definition" ||
    fail "image define: --from artifacts: $(grep -A6 '^artifacts' "${f}")"
[ "$(get customization.extra-snaps.0.name "${f}")" = chromium ] &&
    [ "$(get customization.extra-snaps.1.name "${f}")" = hello ] &&
    [ "$(get customization.manual.execute.1.path "${f}")" = /usr/bin/lock-down ] &&
    ok "image define: --from: its snaps and manual customization are carried, --snap added after" ||
    fail "image define: --from carried: $(grep -A20 '^customization' "${f}")"
[ "$(get customization.manual.copy-file.0.source "${f}")" = old/files/motd ] &&
    ok "image define: --from: a relative path names the same file from the new directory" ||
    fail "image define: --from rebase: $(get customization.manual.copy-file.0.source "${f}")"
[ "$(grep -c "comments aren't carried over" "${err}")" -eq 1 ] && ! grep -q 'a kiosk' "${f}" &&
    ok "image define: --from: says once that comments aren't carried" ||
    fail "image define: --from comments: $(cat "${err}")"
# secrets: a private PPA's credentials
[ "$(get customization.extra-ppas.0.auth "${f}")" = 'user:s3cr3tppa' ] && [ "$(stat -c %a "${f}")" = 600 ] &&
    grep -q "holds a PPA's credentials.*0600" "${err}" && ! grep -q 's3cr3t' "${err}" "${out}" &&
    ok "image define: a PPA's auth is carried, the file is 0600 with the reason, the value in no message" ||
    fail "image define: PPA auth: mode $(stat -c %a "${f}") $(grep -v s3cr3t "${err}")"
run image check desk.yaml &&
    ok "image define: --from: what it writes passes image check" ||
    fail "image define: --from check: $(cat "${err}")"

sed '/extra-ppas/,/auth:/d' "${w}/old/kiosk.yaml" >"${w}/old/user.yaml"
cat >>"${w}/old/user.yaml" <<'DEF'
DEF
sed -i 's|^  manual:|  manual:\n    add-user:\n      - name: kiosk\n        password: "pw-s3cr3t"|' "${w}/old/user.yaml"
run -C old image define --from user.yaml --set name=u2 --arch amd64 --board pc
rc=$?
f="${w}/old/u2.yaml"
[ "${rc}" -eq 0 ] && [ "$(stat -c %a "${f}")" = 600 ] && grep -q "holds a user's password" "${err}" &&
    ! grep -q 's3cr3t' "${err}" "${out}" && [ "$(get customization.manual.add-user.0.password "${f}")" = pw-s3cr3t ] &&
    ok "image define: a user's password is carried, the file is 0600, the value in no message" ||
    fail "image define: password: rc=${rc} mode $(stat -c %a "${f}" 2>/dev/null) $(grep -v s3cr3t "${err}")"
[ "$(get gadget.url "${f}")" = 'https://github.com/snapcore/pc-gadget.git' ] && [ -z "$(get gadget.ref "${f}")" ] &&
    [ "$(get kernel "${f}")" = linux-image-generic ] && [ "$(get rootfs.mirror "${f}")" = 'http://ports.ubuntu.com/' ] &&
    [ "$(get customization.manual.copy-file.0.source "${f}")" = files/motd ] &&
    ok "image define: --from with --board: the board's gadget and kernel, the other's ref gone, the rest kept" ||
    fail "image define: --from --board: $(sed -n 1,16p "${f}")"

printf 'type: model\n' >"${w}/not.yaml"
# a display name of its own stays; a base without a kernel gains none
sed -e 's/^display-name: Kiosk$/display-name: Front Desk/' -e '/^kernel:/d' \
    -e 's|url: https://example.com/kiosk-gadget.git|url: https://git.launchpad.net/snap-pi|' \
    "${w}/old/kiosk.yaml" >"${w}/old/front.yaml"
run image define --from old/front.yaml --set name=desk3 -o desk3.yaml
f="${w}/desk3.yaml"
[ "$(get display-name "${f}")" = "Front Desk" ] && [ -z "$(get kernel "${f}")" ] &&
    [ "$(get artifacts.img.0.name "${f}")" = desk3.img ] &&
    ok "image define: --from: a display name of its own stays, and no kernel is added" ||
    fail "image define: --from kept: $(sed -n 1,8p "${f}") $(cat "${err}")"

# ---- every key by its path, with its type -------------------------------------------
printf 'a: 1\nb:\n  - x\n' >"${w}/user-data.yaml"
run image define --arch amd64 --set name=typed --set rootfs.seed.vcs=false \
    --set customization.cloud-init.user-data=@user-data.yaml \
    --set customization.fstab.0.label=writable --set customization.fstab.0.mountpoint=/ \
    --set customization.fstab.0.filesystem-type=ext4 --set customization.fstab.0.fsck-order=1 \
    --set customization.fstab.0.dump=yes \
    --set customization.manual.make-dirs.0.path=/srv/data \
    --set customization.manual.make-dirs.0.permissions=750
rc=$?
f="${w}/typed.yaml"
[ "${rc}" -eq 0 ] && grep -qx '    vcs: false' "${f}" && grep -qx '      dump: true' "${f}" &&
    grep -qx '      fsck-order: 1' "${f}" && grep -qx '        permissions: 0750' "${f}" &&
    ok "image define: --set writes a boolean, a number and a mode as its key's type" ||
    fail "image define: typed --set: rc=${rc} $(cat "${err}") $(grep -n 'vcs\|dump\|fsck\|perm' "${f}")"
[ "$(sed -n '/user-data: |/,/^  [a-z]/p' "${f}" | sed -n '2,4p' | tr -d ' \n')" = "a:1b:-x" ] &&
    ok "image define: --set <key>=@<file> writes a document line for line" ||
    fail "image define: document: $(grep -n -A4 'user-data' "${f}")"
run image define --arch amd64 --set name=bad1 --set customization.fstab.0.fsck-order=first
rc=$?
[ "${rc}" -ne 0 ] && [ ! -e "${w}/bad1.yaml" ] && grep -q "fsck-order' takes a whole number" "${err}" &&
    ok "image define: a value that doesn't fit its key is refused, and nothing written" ||
    fail "image define: bad type: $(cat "${err}")"
run image define --arch amd64 --set name=bad2 --set customization.fstab.0.colour=red
rc=$?
[ "${rc}" -ne 0 ] && [ ! -e "${w}/bad2.yaml" ] && grep -q 'customization.fstab.0.colour: a definition has no such value' "${err}" &&
    ok "image define: a key no definition has is refused" ||
    fail "image define: unknown key: $(cat "${err}")"
cat >"${w}/old/modes.yaml" <<'DEF'
name: modes
display-name: modes
architecture: amd64
series: noble
class: preinstalled
rootfs:
  archive-tasks: [minimal]
customization:
  fstab:
    - label: writable
      mountpoint: /
      filesystem-type: ext4
      dump: yes
      fsck-order: 1
  manual:
    make-dirs:
      - path: /a
        permissions: 0755
    add-group:
      - name: staff
        id: "0100"
artifacts:
  rootfs-tarball:
    name: modes.tar
DEF
run image define --from old/modes.yaml --set name=modes2 -o modes2.yaml
f="${w}/modes2.yaml"
grep -qx '        permissions: 0755' "${f}" && grep -qx '      dump: yes' "${f}" &&
    grep -qx '        id: "0100"' "${f}" &&
    ok "image define: --from: an octal mode, a yes and an ID's zeros are kept as read" ||
    fail "image define: kept as read: $(cat "${err}") $(grep -n 'perm\|dump\|id:' "${f}")"

run image define --from not.yaml --set name=x -o -
rc=$?
[ "${rc}" -eq 1 ] && grep -q "not.yaml isn't an image definition" "${err}" &&
    ok "image define: --from a file that isn't a definition is refused" ||
    fail "image define: --from not a definition: rc=${rc} $(cat "${err}")"

# ---- plain mode ---------------------------------------------------------------------
if have script; then
    p="${w}/plain"
    mkdir -p "${p}"
    cmd="cd '${p}' && IDIOT_EVAL_FILE='${ef}' IDIOT_SHELL=bash '${ROOT}/idiot' image define --no-edit --arch amd64"
    : >"${ef}"
    # the prompts: name, series, class
    printf 'desk\n\n\n' | script -qfec "${cmd}" /dev/null >"${p}/tty" 2>&1
    grep -q 'Name: ' "${p}/tty" && grep -q 'Ubuntu series \[resolute\]: ' "${p}/tty" &&
        grep -q 'Class.*\[preinstalled\]: ' "${p}/tty" && ! grep -q 'Architecture' "${p}/tty" &&
        ok "image define: plain mode asks for the name, then each value with its default, not what was given" ||
        fail "image define: plain prompts: $(cat "${p}/tty")"
    [ "$(get series "${p}/desk.yaml")" = resolute ] && [ "$(get class "${p}/desk.yaml")" = preinstalled ] &&
        [ "$(get architecture "${p}/desk.yaml")" = amd64 ] &&
        ok "image define: plain mode: Enter accepts a default, and the file is written" ||
        fail "image define: plain write: $(cat "${p}/tty")"
    cmd="cd '${p}' && IDIOT_EVAL_FILE='${ef}' IDIOT_SHELL=bash '${ROOT}/idiot' image define --no-edit; echo rc=\$?"
    printf 'gone\n\004' | script -qfec "${cmd}" /dev/null >"${p}/tty" 2>&1
    grep -q 'Architecture \[' "${p}/tty" && grep -q 'Cancelled: nothing written' "${p}/tty" &&
        grep -q 'rc=0' "${p}/tty" && [ ! -e "${p}/gone.yaml" ] &&
        ok "image define: plain mode: Ctrl-D cancels, writing nothing, exit 0" ||
        fail "image define: plain cancel: $(cat "${p}/tty")"

    # ---- the sheet --------------------------------------------------------------
    # on a terminal it fits (script's has no size: stty gives it one)
    sheet="cd '${p}' && stty cols 90 rows 30 && TERM=xterm IDIOT_EVAL_FILE='${ef}' IDIOT_SHELL=bash '${ROOT}/idiot' image define --arch amd64"
    (
        sleep 1
        # Enter on name (the first row with an error), the name, Enter, write
        printf '\rsheetdesk\r'
        sleep 0.5
        printf 'w'
        sleep 0.5
    ) | script -qfec "${sheet}; echo rc=\$?" /dev/null >"${p}/tty" 2>&1
    grep -aq 'idiot image define' "${p}/tty" && grep -aq 'rc=0' "${p}/tty" &&
        [ "$(get name "${p}/sheetdesk.yaml")" = sheetdesk ] &&
        [ "$(get artifacts.img.0.name "${p}/sheetdesk.yaml")" = sheetdesk.img ] &&
        grep -aq 'Wrote.*sheetdesk.yaml' "${p}/tty" &&
        ok "image define: the sheet: type a name, w, and the file is written with what follows the name" ||
        fail "image define: sheet: $(tr -d '\r' <"${p}/tty" | sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' | tail -c 300)"
    (cd "${p}" && IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash "${ROOT}/idiot" image check sheetdesk.yaml >/dev/null 2>&1) &&
        ok "image define: what the sheet wrote passes image check" ||
        fail "image define: sheet's file doesn't pass image check"
    # the final check sees a file that isn't there: the sheet opens again
    # with it marked, and Escape then cancels
    (
        sleep 1
        printf 'w'
        sleep 1
        printf '\033'
        sleep 0.5
    ) | script -qfec "${sheet} --set name=pre --set gadget.type=prebuilt --set gadget.url=file://nowhere; echo rc=\$?" /dev/null >"${p}/tty" 2>&1
    # (the screen is drawn cell by cell: only unbroken text can be matched)
    grep -aq '✗ 1 error' "${p}/tty" && grep -aq 'Cancelled: nothing written' "${p}/tty" &&
        grep -aq 'rc=0' "${p}/tty" && [ ! -e "${p}/pre.yaml" ] && ! ls "${p}"/.pre.yaml.* >/dev/null 2>&1 &&
        ok "image define: the sheet opens again with a missing gadget directory marked, and nothing is written" ||
        fail "image define: sheet reopen: $(tr -d '\r' <"${p}/tty" | sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' | tail -c 300)"
    # a terminal too small for it: line by line
    small="cd '${p}' && stty cols 50 rows 12 && TERM=xterm IDIOT_EVAL_FILE='${ef}' IDIOT_SHELL=bash '${ROOT}/idiot' image define --arch amd64"
    printf '\004' | script -qfec "${small}" /dev/null >"${p}/tty" 2>&1
    grep -aq 'Name: ' "${p}/tty" && grep -aq 'Cancelled' "${p}/tty" &&
        ok "image define: a terminal too small for the sheet is asked line by line" ||
        fail "image define: small terminal: $(tr -d '\r' <"${p}/tty" | tail -c 200)"
else
    skip "image define: plain mode and the sheet (no script)"
fi
