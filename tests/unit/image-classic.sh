# shellcheck shell=sh
# tests/unit/image-classic.sh - idiot image build with a classic image definition
#
# With stub sudo and ubuntu-image programs first on PATH (nothing runs as
# root): the stub sudo records its arguments and the variables it was
# asked to keep, then runs the command as the user with every other
# variable unset, as sudo would. Checked: the refusals before sudo runs,
# the confirmation, the store variables kept by name only and --cred in
# sudo's environment alone, no credential in any argument, artifacts
# handed back and moved, the work directory removed (never over a mount),
# and that a model build never calls sudo. Needs an idiot-helper with
# `definition`; skipped without.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"
# shellcheck source=share/imagedef.sh
. "${ROOT}/share/imagedef.sh"
# none, or one from before definition (its usage error: exit 2)
h="$(helper_path idiot-helper)" && {
    "${h}" definition read /dev/null >/dev/null 2>&1
    [ $? -ne 2 ]
} || {
    skip "image build (classic): no idiot-helper with definition"
    exit 0
}

# short paths: ubuntu-image's work directory limit is part of what is checked
t="$(mktemp -d /tmp/ic.XXXXXX)" || exit 1
trap 'rm -rf "${t:?}"' EXIT
w="${t}/w"
cfg="${t}/cfg"
bin="${t}/bin"
mkdir -p "${w}" "${cfg}" "${bin}" "${t}/auth"
out="${t}/out"
err="${t}/err"
ef="${t}/eval"

cat >"${bin}/sudo" <<STUB
#!/bin/sh
n=0 keep=''
while [ \$# -gt 0 ]; do
	case "\$1" in
	-n) n=1 ;;
	--preserve-env=*) keep="\${1#--preserve-env=}" ;;
	--) shift; break ;;
	-*) echo "stub sudo: unknown option \$1" >&2; exit 64 ;;
	*) break ;;
	esac
	shift
done
printf 'n=%s keep=%s cmd=%s\n' "\$n" "\$keep" "\$*" >>"${cfg}/sudo.log"
if [ -e "${cfg}/needpw" ] && [ "\$n" -eq 1 ]; then echo "sudo: a password is required" >&2; exit 1; fi
if [ -e "${cfg}/nokeep" ] && [ -n "\$keep" ]; then echo "sudo: sorry, you are not allowed to preserve the environment" >&2; exit 1; fi
for v in \$(env | sed -n 's/^\([A-Za-z_][A-Za-z0-9_]*\)=.*/\1/p'); do
	case ",PATH,\$keep," in *",\$v,"*) ;; *) unset "\$v" ;; esac
done
exec "\$@"
STUB
cat >"${bin}/ubuntu-image" <<STUB
#!/bin/sh
printf '%s\n' "\$*" >"${cfg}/ui.argv"
printf '%s\n' "\${UBUNTU_STORE_AUTH:-}" >"${cfg}/ui.auth"
env | sed 's/=.*//' | sort >"${cfg}/ui.env"
mode="\$1"
while [ \$# -gt 0 ]; do case "\$1" in -O) o="\$2"; shift ;; -w) wd="\$2"; shift ;; esac; shift; done
mkdir -p "\$o" "\$wd"
echo root >"\$wd/chroot-file"
if [ -e "${cfg}/sleep" ]; then echo \$\$ >"${cfg}/ui.pid"; sleep 30; fi
if [ -e "${cfg}/fail" ]; then echo "stub: failing" >&2; exit 3; fi
if [ "\$mode" = snap ]; then echo pc >"\$o/pc.img"; exit 0; fi
while read -r name; do echo data >"\$o/\$name"; done <"${cfg}/write"
exit 0
STUB
chmod +x "${bin}/sudo" "${bin}/ubuntu-image"

# run [VAR=value…] -- <idiot arguments…>: in ${w}, without a terminal
run() {
    : >"${ef}"
    rm -f "${cfg}/sudo.log" "${cfg}"/ui.*
    _env=''
    while [ "${1}" != -- ]; do
        _env="${_env} ${1}"
        shift
    done
    shift
    # shellcheck disable=SC2086 # assignments, split on purpose
    (cd "${w}" && env -u UBUNTU_STORE_AUTH -u UBUNTU_STORE_ID ${_env} PATH="${bin}:${PATH}" \
        IDIOT_ROOT="${ROOT}" IDIOT_AUTH_DIR="${t}/auth" IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash \
        "${ROOT}/idiot" "$@" </dev/null >"${out}" 2>"${err}")
}
ran_sudo() { [ -e "${cfg}/sudo.log" ]; }
ran_ui() { [ -e "${cfg}/ui.argv" ]; }
left() { ls -d "${w}"/.idiot-image.* >/dev/null 2>&1; }

cat >"${w}/desk.yaml" <<'DEF'
name: desk
display-name: Desk
architecture: amd64
series: noble
class: preinstalled
gadget:
  url: https://example.com/gadget.git
  type: git
rootfs:
  seed:
    urls: ["git://git.launchpad.net/~ubuntu-core-dev/ubuntu-seeds/+git/"]
    names: [server]
customization:
  manual:
    execute:
      - path: /usr/local/bin/setup.sh
artifacts:
  img:
    - name: desk.img
  manifest:
    name: desk.manifest
DEF
printf 'desk.img\ndesk.manifest\nextra.bin\n' >"${cfg}/write"

# ---- refusals before sudo -------------------------------------------------
for opt in "--snap hello" "--channel edge" "--validation ignore" "--user u.assert" "-o x.img"; do
    # shellcheck disable=SC2086 # an option and its value
    run -- image build --yes ${opt} desk.yaml
    rc=$?
    [ "${rc}" -ne 0 ] && ! ran_sudo && ! ran_ui && grep -q -e "${opt%% *} is for a" "${err}" ||
        fail "classic build: ${opt%% *} with a definition: rc=${rc} $(cat "${err}")"
done
run -- image build --yes --snap hello desk.yaml
grep -q 'customization.extra-snaps' "${err}" &&
    ok "classic build: a model's options are refused with a definition, before sudo" ||
    fail "classic build: --snap: $(cat "${err}")"

sed '/^series:/d' "${w}/desk.yaml" >"${w}/bad.yaml"
run -- image build --yes bad.yaml
rc=$?
[ "${rc}" -ne 0 ] && ! ran_sudo && ! ran_ui && grep -q 'series' "${err}" && grep -q 'nothing built' "${err}" &&
    ok "classic build: a definition with errors is refused as image check reports it" ||
    fail "classic build: errors: rc=${rc} $(cat "${err}")"

sed '/^artifacts:/,$d' "${w}/desk.yaml" >"${w}/none.yaml"
run -- image build --yes none.yaml
rc=$?
[ "${rc}" -ne 0 ] && ! ran_sudo && grep -q 'names no artifacts' "${err}" &&
    ok "classic build: a definition with no artifacts is refused" ||
    fail "classic build: no artifacts: rc=${rc} $(cat "${err}")"

: >"${w}/desk.manifest"
run -- image build --yes desk.yaml
rc=$?
[ "${rc}" -ne 0 ] && ! ran_sudo && grep -q 'desk.manifest already exists' "${err}" &&
    ok "classic build: an existing artifact is refused, naming it" ||
    fail "classic build: existing: rc=${rc} $(cat "${err}")"
rm -f "${w}/desk.manifest"

deep="${w}/a-directory-with-a-long-name/and-another-one-below-it/and-a-third-for-good-measure"
mkdir -p "${deep}"
cp "${w}/desk.yaml" "${deep}/"
: >"${ef}"
rm -f "${cfg}/sudo.log"
(cd "${deep}" && PATH="${bin}:${PATH}" IDIOT_ROOT="${ROOT}" IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash \
    "${ROOT}/idiot" image build --yes desk.yaml </dev/null >"${out}" 2>"${err}")
rc=$?
[ "${rc}" -ne 0 ] && ! ran_sudo && grep -q '80 characters' "${err}" &&
    ok "classic build: a directory too deep for ubuntu-image's work directory is refused" ||
    fail "classic build: long path: rc=${rc} $(cat "${err}")"

run -- image build desk.yaml
rc=$?
[ "${rc}" -ne 0 ] && ! ran_sudo && grep -q -- '--yes' "${err}" &&
    grep -q 'script.*/usr/local/bin/setup.sh' "${err}" && grep -q 'gadget.*sees the store credential' "${err}" &&
    ok "classic build: without a terminal or --yes it shows the root list and refuses, naming --yes" ||
    fail "classic build: no --yes: rc=${rc} $(cat "${err}")"

# ---- a build ---------------------------------------------------------------
export MY_SECRET=leak
run UBUNTU_STORE_AUTH=secretcred123 UBUNTU_STORE_ID=abc -- image build --yes desk.yaml
rc=$?
[ "${rc}" -eq 0 ] && [ "$(cat "${w}/desk.img")" = data ] && [ "$(cat "${w}/desk.manifest")" = data ] &&
    [ ! -e "${w}/extra.bin" ] &&
    ok "classic build: the named artifacts are written here, and nothing else" ||
    fail "classic build: artifacts: rc=${rc} $(cat "${err}")"
grep -q 'Boot it with: idiot vm boot desk.img' "${err}" && [ ! -s "${out}" ] && [ ! -s "${ef}" ] &&
    ok "classic build: names idiot vm boot for the one img; nothing on stdout or in the eval file" ||
    fail "classic build: output: $(cat "${err}") stdout '$(cat "${out}")'"
! left &&
    ok "classic build: no work directory is left" ||
    fail "classic build: left $(ls -d "${w}"/.idiot-image.*)"
grep -q "keep=UBUNTU_STORE_AUTH,UBUNTU_STORE_ID cmd=${bin}/ubuntu-image classic -O .*/out -w .*/work desk.yaml" "${cfg}/sudo.log" &&
    ok "classic build: sudo runs ubuntu-image classic by its full path, asked to keep the two store variables" ||
    fail "classic build: sudo log: $(cat "${cfg}/sudo.log")"
[ "$(cat "${cfg}/ui.auth")" = secretcred123 ] && grep -qx UBUNTU_STORE_ID "${cfg}/ui.env" &&
    ! grep -q 'secretcred123' "${cfg}/sudo.log" "${cfg}/ui.argv" "${err}" &&
    ok "classic build: the credential reaches ubuntu-image's environment, and no argument or message" ||
    fail "classic build: credential: auth '$(cat "${cfg}/ui.auth")'"
! grep -qx MY_SECRET "${cfg}/ui.env" && ! grep -q 'MY_SECRET' "${cfg}/sudo.log" &&
    ok "classic build: no other variable is kept" ||
    fail "classic build: MY_SECRET was kept"
grep -q 'cmd=chown -h [0-9]*:[0-9]* -- .*/out/desk.img .*/out/desk.manifest$' "${cfg}/sudo.log" &&
    ! grep 'cmd=chown' "${cfg}/sudo.log" | grep -q 'extra.bin' &&
    ok "classic build: only the named artifacts are handed back, without following links" ||
    fail "classic build: chown: $(grep chown "${cfg}/sudo.log")"
grep -q 'cmd=rm -rf --one-file-system -- .*/\.idiot-image\.' "${cfg}/sudo.log" &&
    ok "classic build: the work directory is removed through sudo, on one filesystem" ||
    fail "classic build: rm: $(grep 'cmd=rm' "${cfg}/sudo.log")"
grep -q '^n=1 ' "${cfg}/sudo.log" && ! grep -q '^n=0 ' "${cfg}/sudo.log" &&
    ok "classic build: without a terminal sudo is never allowed to ask" ||
    fail "classic build: sudo could ask: $(cat "${cfg}/sudo.log")"
rm -f "${w}/desk.img" "${w}/desk.manifest"

run -- image build --yes desk.yaml
rc=$?
[ "${rc}" -eq 0 ] && ! grep -q 'preserve-env\|keep=U' "${cfg}/sudo.log" && [ -z "$(cat "${cfg}/ui.auth")" ] &&
    ok "classic build: with no store variables set, sudo is asked to keep none" ||
    fail "classic build: no vars: rc=${rc} $(cat "${cfg}/sudo.log")"
rm -f "${w}/desk.img" "${w}/desk.manifest"

printf 'cicred456\n' >"${t}/auth/ci"
run -- image build --yes --cred ci desk.yaml
rc=$?
[ "${rc}" -eq 0 ] && [ "$(cat "${cfg}/ui.auth")" = cicred456 ] &&
    grep -q 'keep=UBUNTU_STORE_AUTH cmd=.*classic' "${cfg}/sudo.log" &&
    ! grep -q 'cicred456' "${cfg}/sudo.log" "${cfg}/ui.argv" "${err}" && [ ! -s "${ef}" ] &&
    ok "classic build: --cred reaches ubuntu-image's environment only" ||
    fail "classic build: --cred: rc=${rc} auth '$(cat "${cfg}/ui.auth" 2>/dev/null)' $(cat "${err}")"
rm -f "${w}/desk.img" "${w}/desk.manifest"

# ---- sudo says no ----------------------------------------------------------
: >"${cfg}/needpw"
run -- image build --yes desk.yaml
rc=$?
[ "${rc}" -ne 0 ] && ! ran_ui && ! left && grep -q 'needs a terminal for sudo' "${err}" &&
    ok "classic build: without a terminal, a sudo that needs a password stops the build" ||
    fail "classic build: needpw: rc=${rc} $(cat "${err}")"
rm -f "${cfg}/needpw"

: >"${cfg}/nokeep"
run UBUNTU_STORE_AUTH=secretcred123 -- image build --yes desk.yaml
rc=$?
[ "${rc}" -ne 0 ] && ! ran_ui && ! left && grep -q "sudo won't keep UBUNTU_STORE_AUTH" "${err}" &&
    ok "classic build: a sudo policy that won't keep the variables stops the build, naming them" ||
    fail "classic build: nokeep: rc=${rc} $(cat "${err}")"
rm -f "${cfg}/nokeep"

# ---- ubuntu-image fails, or writes less than named --------------------------
: >"${cfg}/fail"
run -- image build --yes desk.yaml
rc=$?
[ "${rc}" -ne 0 ] && grep -q 'stub: failing' "${err}" && [ ! -e "${w}/desk.img" ] && ! left &&
    ok "classic build: a failed ubuntu-image shows its output, writes nothing and leaves no work directory" ||
    fail "classic build: fail: rc=${rc} $(cat "${err}")"
rm -f "${cfg}/fail"

printf 'desk.img\n' >"${cfg}/write"
run -- image build --yes desk.yaml
rc=$?
[ "${rc}" -ne 0 ] && grep -q "didn't write desk.manifest" "${err}" && [ ! -e "${w}/desk.img" ] && ! left &&
    ! grep -q 'cmd=chown' "${cfg}/sudo.log" &&
    ok "classic build: a named artifact that wasn't written fails with nothing moved" ||
    fail "classic build: missing artifact: rc=${rc} $(cat "${err}")"
printf 'desk.img\ndesk.manifest\n' >"${cfg}/write"

# ---- interrupted -------------------------------------------------------------
if have setsid; then
    : >"${cfg}/sleep"
    rm -f "${cfg}/ui.pid" "${cfg}/sudo.log"
    (cd "${w}" && PATH="${bin}:${PATH}" IDIOT_ROOT="${ROOT}" IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash \
        exec setsid "${ROOT}/idiot" image build --yes desk.yaml </dev/null >"${out}" 2>"${err}") &
    job=$!
    i=0
    while [ ! -s "${cfg}/ui.pid" ] && [ "${i}" -lt 100 ]; do
        sleep 0.1
        i=$((i + 1))
    done
    # the whole session's process group: dash's own kill takes no group
    env kill -s TERM -- "-${job}"
    wait "${job}"
    rc=$?
    rm -f "${cfg}/sleep"
    [ -s "${cfg}/ui.pid" ] && [ "${rc}" -ne 0 ] && [ ! -e "${w}/desk.img" ] && ! left &&
        ok "classic build: interrupted, it removes the work directory and writes nothing" ||
        fail "classic build: interrupted: rc=${rc} left=$(ls -d "${w}"/.idiot-image.* 2>/dev/null) $(cat "${err}")"
    rm -f "${w}/desk.img" "${w}/desk.manifest"
else
    skip "classic build: interrupted (no setsid)"
fi

# ---- the confirmation, on a terminal -----------------------------------------
if have script; then
    cmd="cd '${w}' && PATH='${bin}':\"\${PATH}\" IDIOT_ROOT='${ROOT}' IDIOT_EVAL_FILE='${ef}' IDIOT_SHELL=bash '${ROOT}/idiot' image build desk.yaml"
    rm -f "${cfg}/sudo.log" "${cfg}"/ui.*
    printf 'n\n' | script -qfec "${cmd}" /dev/null >"${t}/tty" 2>&1
    grep -q 'as root? \[y/N\]' "${t}/tty" && grep -q 'not confirmed' "${t}/tty" && ! ran_sudo && [ ! -e "${w}/desk.img" ] &&
        ok "classic build: declining the question builds nothing and never runs sudo" ||
        fail "classic build: declined: $(cat "${t}/tty")"
    printf 'y\n' | script -qfec "${cmd}" /dev/null >"${t}/tty" 2>&1
    [ -e "${w}/desk.img" ] && grep -q '^n=0 .*classic' "${cfg}/sudo.log" &&
        ok "classic build: confirmed on a terminal, it builds, and sudo may ask for the password" ||
        fail "classic build: confirmed: $(cat "${t}/tty")"
    rm -f "${w}/desk.img" "${w}/desk.manifest"
else
    skip "classic build: the confirmation (no script)"
fi

# ---- models -----------------------------------------------------------------
printf 'type: model\nauthority-id: b\nseries: 16\nbrand-id: b\nmodel: kiosk\narchitecture: amd64\nbase: core24\ngrade: signed\nsign-key-sha3-384: k\n\nAXNpZw==\n' >"${w}/kiosk.model"
run -- image build kiosk.model
rc=$?
[ "${rc}" -eq 0 ] && [ -e "${w}/kiosk.img" ] && ! ran_sudo && grep -q '^snap ' "${cfg}/ui.argv" &&
    ok "model build: unchanged, and sudo is never run" ||
    fail "model build: rc=${rc} $(cat "${err}")"
printf 'type: model\nauthority-id: b\nseries: 16\nbrand-id: b\nmodel: desk\nclassic: true\narchitecture: amd64\nsign-key-sha3-384: k\n\nAXNpZw==\n' >"${w}/desk.model"
run -- image build desk.model
rc=$?
[ "${rc}" -ne 0 ] && ! ran_sudo && ! ran_ui && grep -q 'image definition that names the model in model-assertion' "${err}" &&
    ok "model build: a classic model is refused, naming a definition's model-assertion" ||
    fail "model build: classic model: rc=${rc} $(cat "${err}")"
printf 'some notes\n' >"${w}/notes.txt"
run -- image build notes.txt
rc=$?
[ "${rc}" -ne 0 ] && ! ran_sudo && ! ran_ui && grep -q 'neither a signed model nor an image definition' "${err}" &&
    ok "image build: a file that is neither is refused" ||
    fail "image build: neither: rc=${rc} $(cat "${err}")"

# ---- the mount guard and the removal -----------------------------------------
d="${t}/.idiot-image.abc123"
mkdir -p "${d}/work/chroot" "${t}/.idiot-image.abc123-other"
mi="${t}/mountinfo"
line() { printf '%s 29 0:%s / %s rw,relatime shared:1 - tmpfs tmpfs rw\n' "${1}" "${1}" "${2}"; }
{
    line 30 /
    line 31 /proc
    line 32 "${t}/.idiot-image.abc123-other"
    line 33 "${t}/.idiot-image.abc12"
} >"${mi}"
[ -z "$(imagedef_mounts_under "${d}" "${mi}")" ] &&
    ok "mount guard: nothing mounted; a sibling that shares the name's start doesn't count" ||
    fail "mount guard: found '$(imagedef_mounts_under "${d}" "${mi}")'"
line 34 "${d}/work/chroot/dev" >>"${mi}"
line 35 "${d}/work/a\\040b\\134c" >>"${mi}"
found="$(imagedef_mounts_under "${d}" "${mi}")"
[ "${found}" = "${d}/work/chroot/dev
${d}/work/a b\\c" ] &&
    ok "mount guard: mounts below are found, with mountinfo's escapes decoded" ||
    fail "mount guard: found '${found}'"
line 36 "${d}" >"${mi}.self"
[ "$(imagedef_mounts_under "${d}" "${mi}.self")" = "${d}" ] &&
    ok "mount guard: the directory itself being a mount point counts" ||
    fail "mount guard: self"

msg="$(imagedef_remove_work "${d}" 0 "${mi}" 2>&1)"
rc=$?
[ "${rc}" -eq 1 ] && [ -d "${d}/work/chroot" ] && printf '%s' "${msg}" | grep -q 'work/chroot/dev' &&
    ok "removal: with something mounted below, nothing is removed and the mounts are named" ||
    fail "removal: mounted: rc=${rc} ${msg}"
line 30 / >"${mi}"
imagedef_remove_work "${t}/elsewhere" 0 "${mi}" 2>/dev/null
[ $? -eq 1 ] && mkdir -p "${t}/real" && ln -s "${t}/real" "${t}/.idiot-image.link" &&
    ! imagedef_remove_work "${t}/.idiot-image.link" 0 "${mi}" 2>/dev/null && [ -d "${t}/real" ] &&
    ! imagedef_remove_work ".idiot-image.rel" 0 "${mi}" 2>/dev/null &&
    ok "removal: only an absolute .idiot-image.* directory that isn't a link is ever removed" ||
    fail "removal: guards"
imagedef_remove_work "${d}" 0 "${mi}" 2>/dev/null && [ ! -e "${d}" ] &&
    ok "removal: an unmounted work directory is removed" ||
    fail "removal: plain"
