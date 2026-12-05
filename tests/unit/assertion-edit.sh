# shellcheck shell=sh
# tests/unit/assertion-edit.sh - assertion edit keeps what the assertion had
#
# A throwaway IDIOT_ROOT whose libexec has the real idiot-helper and a
# stub idiot-store (the store has nothing: exit 4), no terminal. Edit
# changes only what it is asked to: no snapd, base snap or grade the
# model lacked, an empty list stays, a number header is read (revision 3
# gives 4), a classic model with no snaps and no base goes through, and a
# confdb-control is taken; --set and --add reach a key of an entry by its
# path (snaps[<name>].<key>…). Needs an idiot-helper (make install, or cargo
# build --release in tools/); skipped without one.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"

h="$(helper_path idiot-helper)" && "${h}" draft time now 1h >/dev/null 2>&1 || {
    skip "assertion edit: no idiot-helper with draft time"
    exit 0
}

root="${TMPDIR:?}/ae-root"
mkdir -p "${root}/libexec"
ln -s "${ROOT}/cmd" "${root}/cmd"
ln -s "${ROOT}/share" "${root}/share"
ln -s "${ROOT}/idiot" "${root}/idiot"
ln -s "${h}" "${root}/libexec/idiot-helper"
cat >"${root}/libexec/idiot-store" <<'STUB'
#!/bin/sh
exit 4
STUB
chmod +x "${root}/libexec/idiot-store"

w="${TMPDIR}/ae-w"
mkdir -p "${w}"
err="${TMPDIR}/ae-err"
ef="${TMPDIR}/ae-eval"
# edit <file> [options]: the edited draft on stdout
edit() {
    : >"${ef}"
    (cd "${w}" && IDIOT_ROOT="${root}" IDIOT_EVAL_FILE="${ef}" IDIOT_SHELL=bash \
        "${root}/idiot" assertion edit "$@" --no-edit -o - </dev/null 2>"${err}")
}
# flat: JSON on one line without spaces, to match against
flat() { tr -d ' \n'; }

# a model with neither snapd nor its base listed, and no grade
cat >"${w}/bare.json" <<'JSON'
{
  "type": "model",
  "authority-id": "acme",
  "series": "16",
  "brand-id": "acme",
  "model": "kiosk",
  "architecture": "amd64",
  "base": "core24",
  "revision": 3,
  "snaps": [
    {"name": "pc", "id": "UqFziVZDHLSyO3TqSWgNBoAdHbLI4dAH", "type": "gadget", "default-channel": "24/stable"},
    {"name": "pc-kernel", "id": "pYVQrBcKmBa0mZ4CCN7ExT6jH8rY1hza", "type": "kernel", "default-channel": "24/stable"}
  ],
  "timestamp": "2024-01-01T00:00:00+00:00"
}
JSON
out="$(edit bare.json | flat)"
rc=$?
[ "${rc}" -eq 0 ] && ! printf '%s' "${out}" | grep -q '"name":"snapd"\|"name":"core24"\|"grade"' &&
    printf '%s' "${out}" | grep -q '"name":"pc-kernel"' &&
    ok "assertion edit: a model gains no snapd, base snap or grade" ||
    fail "assertion edit: bare model: rc ${rc}: ${out} $(tail -n 2 "${err}")"
printf '%s' "${out}" | grep -q '"revision":"4"' &&
    ok "assertion edit: a number revision 3 is read and gives 4" ||
    fail "assertion edit: revision: ${out}"

# another base: that base's essentials are idiot's to propose again
out="$(edit bare.json --set base=core22 --set grade=dangerous | flat)"
printf '%s' "${out}" | grep -q '"name":"snapd"' && printf '%s' "${out}" | grep -q '"name":"core22"' &&
    ok "assertion edit: with another base, the new base's snaps are proposed" ||
    fail "assertion edit: rebase: ${out} $(tail -n 2 "${err}")"

# a classic model with no snaps and no base
cat >"${w}/classic.json" <<'JSON'
{
  "type": "model",
  "authority-id": "acme",
  "series": "16",
  "brand-id": "acme",
  "model": "desktop",
  "classic": "true",
  "architecture": "amd64",
  "timestamp": "2024-01-01T00:00:00+00:00"
}
JSON
out="$(edit classic.json --set display-name=Desk | flat)"
rc=$?
[ "${rc}" -eq 0 ] && printf '%s' "${out}" | grep -q '"display-name":"Desk"' &&
    ! printf '%s' "${out}" | grep -q '"snaps"\|"base"\|"grade"' &&
    ok "assertion edit: a classic model with no snaps and no base stays so" ||
    fail "assertion edit: classic: rc ${rc}: ${out} $(tail -n 2 "${err}")"

# empty lists are kept
cat >"${w}/empty.json" <<'JSON'
{
  "type": "model",
  "authority-id": "acme",
  "series": "16",
  "brand-id": "acme",
  "model": "desktop",
  "classic": "true",
  "distribution": "ubuntu",
  "architecture": "amd64",
  "base": "core24",
  "snaps": [],
  "validation-sets": [],
  "timestamp": "2024-01-01T00:00:00+00:00"
}
JSON
out="$(edit empty.json | flat)"
rc=$?
[ "${rc}" -eq 0 ] && printf '%s' "${out}" | grep -q '"snaps":\[\]' &&
    printf '%s' "${out}" | grep -q '"validation-sets":\[\]' &&
    ok "assertion edit: empty snaps and validation-sets lists are kept" ||
    fail "assertion edit: empty lists: rc ${rc}: ${out} $(tail -n 2 "${err}")"

# a confdb-control: its serial changed, its groups kept
cat >"${w}/control.json" <<'JSON'
{
  "type": "confdb-control",
  "brand-id": "acme",
  "model": "kiosk",
  "serial": "0001",
  "groups": [
    {"operators": ["bare-op"], "authentications": ["operator-key"], "views": ["acme/network/wifi-setup"]}
  ]
}
JSON
out="$(edit control.json --set serial=0002 | flat)"
rc=$?
[ "${rc}" -eq 0 ] && printf '%s' "${out}" | grep -q '"serial":"0002"' &&
    printf '%s' "${out}" | grep -q '"views":\["acme/network/wifi-setup"\]' &&
    ok "assertion edit: a confdb-control's serial edited, its groups kept" ||
    fail "assertion edit: control: rc ${rc}: ${out} $(tail -n 3 "${err}")"

# paths: a key of an entry, from the command line
cat >"${w}/app.json" <<'JSON'
{
  "type": "model",
  "authority-id": "acme",
  "series": "16",
  "brand-id": "acme",
  "model": "kiosk",
  "architecture": "amd64",
  "base": "core24",
  "grade": "dangerous",
  "snaps": [
    {"name": "pc", "id": "UqFziVZDHLSyO3TqSWgNBoAdHbLI4dAH", "type": "gadget", "default-channel": "24/stable"},
    {"name": "pc-kernel", "id": "pYVQrBcKmBa0mZ4CCN7ExT6jH8rY1hza", "type": "kernel", "default-channel": "24/stable"},
    {"name": "hello", "id": "mVyGrEwiqSi5PugCwyH7WgpoQLemtTd6", "type": "app", "default-channel": "latest/stable"}
  ],
  "timestamp": "2024-01-01T00:00:00+00:00"
}
JSON
out="$(edit app.json --set 'snaps[hello].modes=run,recover' | flat)"
rc=$?
[ "${rc}" -eq 0 ] && printf '%s' "${out}" | grep -q '"name":"hello"[^}]*"modes":\["run","recover"\]' &&
    ! printf '%s' "${out}" | grep -q '"name":"pc"[^}]*"modes"' &&
    ok "assertion edit: --set snaps[hello].modes sets that snap's modes" ||
    fail "assertion edit: snap modes path: rc ${rc}: ${out} $(tail -n 2 "${err}")"

out="$(edit app.json --set 'snaps[hello].components[extra].presence=optional' --add 'snaps[hello].modes=run' \
    --add 'snaps[hello].modes=install' | flat)"
rc=$?
[ "${rc}" -eq 0 ] && printf '%s' "${out}" | grep -q '"modes":\["run","install"\]' &&
    printf '%s' "${out}" | grep -q '"components":{"extra":"optional"}' &&
    ok "assertion edit: a component's presence by its path, --add to a snap's modes" ||
    fail "assertion edit: component path: rc ${rc}: ${out} $(tail -n 2 "${err}")"

out="$(edit app.json --set 'validation-sets[acme/base].mode=prefer-enforce' \
    --set 'validation-sets[acme/base].sequence=3' | flat)"
rc=$?
[ "${rc}" -eq 0 ] &&
    printf '%s' "${out}" | grep -q '"validation-sets":\[{"account-id":"acme","name":"base","sequence":"3","mode":"prefer-enforce"}\]' &&
    ok "assertion edit: a validation set made and set by its path" ||
    fail "assertion edit: validation-set path: rc ${rc}: ${out} $(tail -n 2 "${err}")"

out="$(edit app.json --set 'snaps[nosuch].modes=run')"
rc=$?
[ "${rc}" -ne 0 ] && [ -z "${out}" ] && grep -q 'the assertion has no snap nosuch' "${err}" &&
    grep -q -- '--snap nosuch' "${err}" &&
    ok "assertion edit: a path to a snap the model hasn't got is refused" ||
    fail "assertion edit: path to no snap: rc ${rc}: ${out} $(tail -n 2 "${err}")"

out="$(edit app.json --set 'snaps[hello].colour=red')"
rc=$?
[ "${rc}" -ne 0 ] && grep -q "no key 'colour' there" "${err}" && grep -q 'modes' "${err}" &&
    ok "assertion edit: a path to a key the entry hasn't got names the keys" ||
    fail "assertion edit: path to no key: rc ${rc}: $(tail -n 2 "${err}")"

out="$(edit control.json --add 'groups[0].operators=second-op' --set 'groups[1].operators=third-op' \
    --set 'groups[1].authentications=store' --set 'groups[1].views=acme/network/wifi-state' | flat)"
rc=$?
[ "${rc}" -eq 0 ] && printf '%s' "${out}" | grep -q '"operators":\["bare-op","second-op"\]' &&
    printf '%s' "${out}" | grep -q '"operators":\["third-op"\]' &&
    ok "assertion edit: a confdb-control's groups by number, the next one made" ||
    fail "assertion edit: group paths: rc ${rc}: ${out} $(tail -n 2 "${err}")"
