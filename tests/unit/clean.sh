# shellcheck shell=sh
# tests/unit/clean.sh - idiot clean eval and clean complete
#
# Two idiot.XXXXXX files two days old and a fresh one in the eval-file
# directory: clean eval -n lists the old two, --yes removes them and keeps
# the fresh one. A completion cache: clean complete --yes removes it. With
# neither left, both say there's nothing to clean and exit 0. With stand-ins
# for lxc and snap: containers are listed and deleted on local: (never the
# default remote), and no idiot snap is offered for removal.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

ev="${XDG_RUNTIME_DIR:?}"
mkdir -p "${ev}"
: >"${ev}/idiot.aaaaaa"
: >"${ev}/idiot.bbbbbb"
: >"${ev}/idiot.cccccc"
touch -d '2 days ago' "${ev}/idiot.aaaaaa" "${ev}/idiot.bbbbbb"

out="$(IDIOT_SHELL=bash idiot clean eval -n 2>&1)" && rc=0 || rc=$?
[ "${rc}" -eq 0 ] && printf '%s' "${out}" | grep -q idiot.aaaaaa && printf '%s' "${out}" | grep -q idiot.bbbbbb &&
    ! printf '%s' "${out}" | grep -q idiot.cccccc && [ -e "${ev}/idiot.aaaaaa" ] &&
    ok "clean eval -n: lists the two stale files, removes nothing" || fail "clean eval -n: rc ${rc}, ${out}"
IDIOT_SHELL=bash idiot clean eval --yes >/dev/null 2>&1
[ ! -e "${ev}/idiot.aaaaaa" ] && [ ! -e "${ev}/idiot.bbbbbb" ] && [ -e "${ev}/idiot.cccccc" ] &&
    ok "clean eval --yes: removes the stale files, keeps the fresh one" || fail "clean eval --yes: $(find "${ev}" -mindepth 1 -maxdepth 1 | tr '\n' ' ')"

mkdir -p "${IDIOT_CACHE_DIR}/complete/global/channels"
printf 'hello\n' >"${IDIOT_CACHE_DIR}/complete/global/snaps"
IDIOT_SHELL=bash idiot clean complete --yes >/dev/null 2>&1
[ ! -e "${IDIOT_CACHE_DIR}/complete" ] && ok "clean complete --yes: removes the completion cache" ||
    fail "clean complete: ${IDIOT_CACHE_DIR}/complete is still there"

out="$(IDIOT_SHELL=bash idiot clean eval 2>&1)" && rc=0 || rc=$?
[ "${rc}" -eq 0 ] && printf '%s' "${out}" | grep -q 'No stale eval files' &&
    ok "clean eval: nothing to clean, exit 0" || fail "clean eval (none): rc ${rc}, ${out}"
out="$(IDIOT_SHELL=bash idiot clean complete 2>&1)" && rc=0 || rc=$?
[ "${rc}" -eq 0 ] && printf '%s' "${out}" | grep -q 'completion cache is empty' &&
    ok "clean complete: nothing to clean, exit 0" || fail "clean complete (none): rc ${rc}, ${out}"
out="$(IDIOT_SHELL=bash idiot clean bogus 2>&1)"
printf '%s' "${out}" | grep -q 'eval, complete, or (with none) all five' &&
    ok "clean bogus: names the five" || fail "clean bogus: ${out}"
rm -f "${ev}/idiot.cccccc"

# stand-ins: lxc records its arguments, snap lists sideloaded snaps
bin="$(mktemp -d)"
cat >"${bin}/lxc" <<'STUB'
#!/bin/sh
printf '%s\n' "$*" >>"${LXC_LOG}"
[ "${1}" != list ] || echo snapcraft-foo-amd64
STUB
cat >"${bin}/snap" <<'STUB'
#!/bin/sh
printf 'Name  Version  Rev  Tracking  Publisher  Notes\n'
printf 'idiot 1 x3 - - -\nidiot_dev 1 x1 - - -\nmine 1 x2 - - -\ncore26 1 77 latest/stable canonical base\n'
STUB
chmod 755 "${bin}/lxc" "${bin}/snap"
LXC_LOG="${bin}/lxc.log"
export LXC_LOG
PATH="${bin}:${PATH}" IDIOT_SHELL=bash idiot clean containers --yes >/dev/null 2>&1
grep -qx 'list local: --project snapcraft --format csv --columns n' "${LXC_LOG}" &&
    grep -qx 'delete --project snapcraft --force local:snapcraft-foo-amd64' "${LXC_LOG}" &&
    ok "clean containers: lists and deletes on local:, whatever the default remote" ||
    fail "clean containers: lxc was run as: $(tr '\n' ';' <"${LXC_LOG}")"
out="$(PATH="${bin}:${PATH}" IDIOT_SHELL=bash idiot clean snaps -n 2>&1)"
printf '%s\n' "${out}" | grep -qw mine && ! printf '%s\n' "${out}" | grep -q 'idiot\|core26' &&
    ok "clean snaps: sideloaded snaps, never an idiot snap" || fail "clean snaps: ${out}"
rm -rf "${bin:?}"
