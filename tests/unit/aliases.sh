# shellcheck shell=sh
# tests/unit/aliases.sh - old command names: the note, then the new help
#
# For each line of IDIOT_ALIASES (share/aliases.sh), `idiot <old> --help`
# says on stderr that it is now `idiot <new>` and otherwise prints what
# `idiot <new> --help` does; a command sharing only an alias's first word
# gets no note.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
# shellcheck source=share/aliases.sh
. "${ROOT}/share/aliases.sh"

set -f # the words are split on purpose, never globbed
printf '%s\n' "${IDIOT_ALIASES}" | while IFS='|' read -r old new; do
    [ -n "${old}" ] || continue
    # shellcheck disable=SC2086 # split into words on purpose
    got="$(idiot ${old} --help 2>&1 >/dev/null)"
    # shellcheck disable=SC2086
    want="$(idiot ${new} --help 2>&1 >/dev/null)"
    note="note: 'idiot ${old}' is now 'idiot ${new}'"
    first="$(printf '%s\n' "${got}" | head -n 1)"
    rest="$(printf '%s\n' "${got}" | sed 1d)"
    [ "${first}" = "${note}" ] && [ "${rest}" = "${want}" ] && [ -n "${want}" ] &&
        ok "aliases: ${old} → ${new}: the note, then the same help" ||
        fail "aliases: ${old}: first line '${first}', help $([ "${rest}" = "${want}" ] && echo same || echo different)"
done

out="$(idiot store list --help 2>&1 >/dev/null)"
case "${out}" in
*note:*) fail "aliases: store list --help has a note: ${out}" ;;
*) ok "aliases: a command sharing only an alias's first word gets no note" ;;
esac
