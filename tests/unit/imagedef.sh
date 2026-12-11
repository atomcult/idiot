# shellcheck shell=sh
# tests/unit/imagedef.sh - idiot image check and share/imagedef.sh
#
# A classic image definition is checked without root, the network or
# ubuntu-image: its structure (idiot-helper definition check), the local
# files it names (relative to the definition), and its model (signed,
# classic, the definition's architecture; a warning for another store).
# Then what a build would run or fetch as root is listed. Everything goes
# to stderr; the exit status is 1 on an error. Needs an idiot-helper with
# `definition` (make install, or cargo build in tools/); skipped without.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck disable=SC2016 # sed's $a, not an expansion
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"
# none, or one from before definition (its usage error: exit 2)
h="$(helper_path idiot-helper)" && {
    "${h}" definition read /dev/null >/dev/null 2>&1
    [ $? -ne 2 ]
} || {
    skip "image check: no idiot-helper with definition"
    exit 0
}

w="${TMPDIR:?}/w"
mkdir -p "${w}/images/gadget" "${w}/images/files"
out="${TMPDIR}/out"
err="${TMPDIR}/err"
ef="${TMPDIR}/eval"
run() {
    : >"${ef}"
    (cd "${w}" && IDIOT_ROOT="${ROOT}" IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash \
        "${ROOT}/idiot" "$@" </dev/null >"${out}" 2>"${err}")
}

# model <file> <arch> [classic|core] [store]
model() {
    {
        printf 'type: model\nauthority-id: b\nseries: 16\nbrand-id: b\nmodel: desk\n'
        [ "${3:-classic}" != classic ] || printf 'classic: true\ndistribution: ubuntu\n'
        printf 'architecture: %s\n' "${2}"
        [ -z "${4:-}" ] || printf 'store: %s\n' "${4}"
        printf 'sign-key-sha3-384: k\n\nAXNpZw==\n'
    } >"${1}"
}

# def <file> [sed expression…]: a good definition, edited
def() {
    _d="${1}"
    shift
    cat >"${_d}" <<'DEF'
name: desk
display-name: Desk
architecture: amd64
series: noble
class: preinstalled
gadget:
  url: file://gadget
  type: prebuilt
model-assertion: file://desk.model
rootfs:
  mirror: http://archive.ubuntu.com/ubuntu/
  tarball:
    url: https://example.com/rootfs.tar.gz
    sha256sum: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
customization:
  manual:
    copy-file:
      - source: files/motd
        destination: /etc/motd
artifacts:
  img:
    - name: desk.img
DEF
    for _e in "$@"; do
        sed "${_e}" "${_d}" >"${_d}.new" && mv "${_d}.new" "${_d}"
    done
}
: >"${w}/images/files/motd"
model "${w}/images/desk.model" amd64

def "${w}/images/desk.yaml"
run image check images/desk.yaml
rc=$?
[ "${rc}" -eq 0 ] && grep -q 'no errors' "${err}" && ! grep -q 'warning' "${err}" &&
    grep -q 'as root' "${err}" && grep -q 'tarball.*https://example.com/rootfs.tar.gz.*sha256sum given' "${err}" &&
    ok "image check: a good definition passes and lists what runs as root" ||
    fail "image check: good: rc=${rc} $(cat "${err}")"
[ ! -s "${out}" ] && [ ! -s "${ef}" ] &&
    ok "image check: nothing on stdout or in the eval file" ||
    fail "image check: stdout '$(cat "${out}")' eval '$(cat "${ef}")'"
# relative paths are the definition's, from any directory
(cd "${w}/images" && IDIOT_ROOT="${ROOT}" IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash \
    "${ROOT}/idiot" image check desk.yaml >/dev/null 2>"${err}") &&
    ok "image check: a relative path is relative to the definition" ||
    fail "image check: relative: $(cat "${err}")"
sed "s|file://desk.model|${w}/images/desk.model|" "${w}/images/desk.yaml" >"${w}/abs.yaml"
mkdir -p "${w}/gadget" "${w}/files"
: >"${w}/files/motd"
run image check abs.yaml &&
    ok "image check: an absolute model path, without file://" ||
    fail "image check: absolute: $(cat "${err}")"

def "${w}/images/bad.yaml" '/^series:/d'
run image check images/bad.yaml
rc=$?
[ "${rc}" -eq 1 ] && grep -q 'series.*missing' "${err}" && grep -q 'as root' "${err}" &&
    ok "image check: a missing key is an error, and the root list is still shown" ||
    fail "image check: missing key: rc=${rc} $(cat "${err}")"

def "${w}/images/bad.yaml" 's/^architecture: amd64/architecture: arm64/'
run image check images/bad.yaml
rc=$?
[ "${rc}" -eq 1 ] && grep -q 'model-assertion.*is for amd64.*definition is for arm64' "${err}" &&
    ok "image check: a model for another architecture" ||
    fail "image check: model arch: rc=${rc} $(cat "${err}")"

model "${w}/images/core.model" amd64 core
def "${w}/images/bad.yaml" 's|desk.model|core.model|'
run image check images/bad.yaml
rc=$?
[ "${rc}" -eq 1 ] && grep -q 'classic image needs a classic model' "${err}" &&
    ok "image check: an Ubuntu Core model" ||
    fail "image check: core model: rc=${rc} $(cat "${err}")"

printf '{"type": "model"}\n' >"${w}/images/draft.json"
def "${w}/images/bad.yaml" 's|desk.model|draft.json|'
run image check images/bad.yaml
rc=$?
[ "${rc}" -eq 1 ] && grep -q 'unsigned draft' "${err}" &&
    ok "image check: an unsigned model" ||
    fail "image check: draft model: rc=${rc} $(cat "${err}")"

model "${w}/images/brand.model" amd64 classic abc
def "${w}/images/warn.yaml" 's|desk.model|brand.model|' '$a\
flavour: x'
run image check images/warn.yaml
rc=$?
[ "${rc}" -eq 0 ] && grep -q 'flavour' "${err}" && grep -q 'model-assertion.*may not find its snaps' "${err}" &&
    grep -q '2 warning' "${err}" &&
    ok "image check: an unknown key and another store only warn" ||
    fail "image check: warnings: rc=${rc} $(cat "${err}")"
(cd "${w}" && UBUNTU_STORE_ID=abc IDIOT_ROOT="${ROOT}" IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash \
    "${ROOT}/idiot" image check images/warn.yaml >/dev/null 2>"${err}")
! grep -q 'may not find' "${err}" &&
    ok "image check: no store warning when the model's store is active" ||
    fail "image check: store active: $(cat "${err}")"

def "${w}/images/bad.yaml" 's|desk.model|gone.model|' 's|file://gadget|file://nogadget|' 's|files/motd|files/none|' \
    's|https://example.com/rootfs.tar.gz|file://rootfs.tar.gz|'
run image check images/bad.yaml
rc=$?
[ "${rc}" -eq 1 ] && grep -q 'model-assertion.*not found.*gone.model' "${err}" &&
    grep -q 'gadget.url.*not found.*nogadget' "${err}" &&
    grep -q 'copy-file.*not found.*files/none' "${err}" &&
    grep -q 'rootfs.tarball.url.*not found.*rootfs.tar.gz' "${err}" &&
    ok "image check: the local files a definition names must exist" ||
    fail "image check: files: rc=${rc} $(cat "${err}")"

# the root list
def "${w}/images/root.yaml" 's|url: file://gadget|url: https://example.com/gadget.git|' 's|type: prebuilt|type: git|' \
    's|http://archive.ubuntu.com/ubuntu/|http://mirror.example.com/archive.ubuntu.com/|' \
    '/sha256sum/d' '/^customization:/a\
  extra-ppas:\
    - name: team/ppa\
      fingerprint: 0123456789ABCDEF0123456789ABCDEF01234567\
      auth: "user:hunter2secret"' '/^  manual:/a\
    execute:\
      - path: /usr/local/bin/setup.sh\
      - path: "/opt/a\\tb"\
    add-user:\
      - name: ada\
        password: plaintextsecret\
        password-type: text'
run image check images/root.yaml
rc=$?
[ "${rc}" -eq 0 ] && grep -q 'script.*/usr/local/bin/setup.sh' "${err}" &&
    grep -q 'script.*/opt/a' "${err}" &&
    grep -q 'gadget.*https://example.com/gadget.git.*runs as root and sees the store credential' "${err}" &&
    grep -q 'PPA.*team/ppa' "${err}" &&
    grep -q 'tarball.*no checksum or signature' "${err}" &&
    grep -q 'mirror.*mirror.example.com' "${err}" &&
    ok "image check: scripts, a git gadget, PPAs, an unchecked tarball and another mirror are listed" ||
    fail "image check: root list: rc=${rc} $(cat "${err}")"
! grep -q 'hunter2secret\|plaintextsecret' "${err}" "${out}" &&
    ok "image check: a PPA's auth and a user's password are never shown" ||
    fail "image check: a secret was shown"

cat >"${w}/plain.yaml" <<'DEF'
name: rootfs
display-name: Root filesystem
architecture: amd64
series: noble
class: cloud
rootfs:
  archive-tasks: [minimal]
artifacts:
  rootfs-tarball:
    name: rootfs.tar
DEF
run image check plain.yaml
rc=$?
[ "${rc}" -eq 0 ] && grep -q "only Ubuntu's own packages" "${err}" &&
    ok "image check: a definition that runs only Ubuntu's own packages says so" ||
    fail "image check: plain: rc=${rc} $(cat "${err}")"

printf 'name: "\033[2Jdesk"\nclass: "\033[2Jx"\nrootfs:\n  seed:\n    urls: ["git://\033[2Jseed/"]\n    names: [a]\n' >"${w}/esc.yaml"
run image check esc.yaml
! grep -q "$(printf '\033')" "${err}" && grep -q 'x1b' "${err}" &&
    ok "image check: control characters from a definition are shown as text" ||
    fail "image check: an escape reached the terminal"

# not a definition
run image check images/desk.model
rc=$?
[ "${rc}" -eq 1 ] && grep -q 'is a model, not an image definition' "${err}" &&
    ok "image check: a model isn't a definition" ||
    fail "image check: model: rc=${rc} $(cat "${err}")"
printf 'just: yaml\n' >"${w}/other.yaml"
run image check other.yaml
rc=$?
[ "${rc}" -eq 1 ] && grep -q "isn't an image definition" "${err}" &&
    ok "image check: another YAML file isn't a definition" ||
    fail "image check: other: rc=${rc} $(cat "${err}")"
run image check nothing.yaml
[ $? -eq 1 ] && grep -q 'file not found' "${err}" &&
    ok "image check: a missing file" ||
    fail "image check: missing: $(cat "${err}")"
