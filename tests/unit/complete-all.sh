# shellcheck shell=sh
# tests/unit/complete-all.sh - every argument has a completion rule
#
# Walks every command (cmd/, and the subcommands a command file's help
# lists), and for each its positional places (from the usage lines) and
# its options that take a value, asks complete_words what it offers in a
# seeded state (a VM, a credential, a store, a profile, a model repository,
# an installed package, a source), and compares the kind with
# tests/unit/complete-all.table:
#   files    `:files`
#   values   names or fixed values
#   nothing  no candidates
# A place or option with no row fails: a new one has to say how it
# completes. COMPLETE_ALL_WRITE=1 writes the table from what completes now
# (review the diff: the table is the expectation, not a recording). The answers come from share/complete.sh run in this shell,
# not idiot: about 250 of them.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"
include complete.sh

d="${IDIOT_DATA_HOME:?}"
mkdir -p "${d}/auth" "${d}/stores" "${d}/profiles" "${d}/vm/vm-a" "${d}/models/repo-a" \
    "${d}/pkg/state" "${d}/pkg/sources/ppa-a"
printf 'cred\n' >"${d}/auth/cred-a"
printf 'store-id\n' >"${d}/stores/store-a"
printf 'x\n' >"${d}/profiles/profile-a"
: >"${d}/vm/vm-a/vm.conf"
printf 'ripgrep\t14.1\n' >"${d}/pkg/state/installed"
# no snap keys, whatever this machine has
mkdir -p "${TMPDIR:?}/ca-bin"
printf '#!/bin/sh\nexit 0\n' >"${TMPDIR}/ca-bin/snap"
chmod +x "${TMPDIR}/ca-bin/snap"
PATH="${TMPDIR}/ca-bin:${PATH}"

table="${UNIT}/complete-all.table"
# each help page parsed once (share/complete.sh keeps them here)
export IDIOT_COMPLETE_MEMO="${TMPDIR}/complete-memo"
mkdir -p "${IDIOT_COMPLETE_MEMO}"
got="${TMPDIR}/complete-all.got"
: >"${got}"

# kind <words...>: the kind of what complete_words offers for the last word
kind() {
    _k="$( (complete_words "$@") 2>/dev/null)"
    case "${_k}" in
    :files) echo files ;;
    '') echo nothing ;;
    *) echo values ;;
    esac
}

# visit <file> [<subcommand words>]: record each place and value option
# of a command, then visit the subcommands its help lists
visit() {
    _v_file="${1}"
    shift
    _v_subs="$*"
    # shellcheck disable=SC2086 # subcommand words, split on purpose
    _v_help="$(_cp_help "${_v_file}" ${_v_subs})"
    _v_rel="${_v_file#"${ROOT}/cmd/"}"
    _v_words="$(printf '%s' "${_v_rel}" | tr '/' ' ')${_v_subs:+ ${_v_subs}}"
    _v_next="$(printf '%s\n' "${_v_help}" | awk -F '\t' '$1 == "s" { print $2 }')"
    # a subcommand whose help is its group's page (example clone) has no
    # subcommands of its own
    [ -z "${_v_subs}" ] || [ "${_v_help}" != "${VISIT_PARENT:-}" ] || _v_next=''
    _v_max="$(printf '%s\n' "${_v_help}" | awk -F '\t' '$1 == "u" && $2 ~ /^[0-9]+$/ && $2 + 0 > m { m = $2 + 0 } END { print m + 0 }')"
    [ -z "${_v_next}" ] || _v_max=1
    [ "${_v_max}" -ge 1 ] || _v_max=1
    _v_i=1
    _v_pre=''
    while [ "${_v_i}" -le "${_v_max}" ]; do
        # shellcheck disable=SC2086 # command and filler words, split on purpose
        printf '%s\t#%s\t%s\n' "${_v_words}" "${_v_i}" "$(kind ${_v_words} ${_v_pre} '')" >>"${got}"
        _v_pre="${_v_pre} w${_v_i}"
        _v_i=$((_v_i + 1))
    done
    printf '%s\n' "${_v_help}" | awk -F '\t' '$1 == "o" && $3 == "v" { print $2 }' | sort -u |
        while IFS= read -r _v_o; do
            # shellcheck disable=SC2086 # command words, split on purpose
            printf '%s\t%s\t%s\n' "${_v_words}" "${_v_o}" "$(kind ${_v_words} "${_v_o}" '')" >>"${got}"
        done
    for _v_s in ${_v_next}; do
        # a subshell: visit's variables are global
        # shellcheck disable=SC2086 # subcommand words, split on purpose
        (VISIT_PARENT="${_v_help}" visit "${_v_file}" ${_v_subs} "${_v_s}")
    done
}

# each command file in the background: the lines they append are short
# (atomic), and the comparison doesn't care about their order
for f in $(find "${ROOT}/cmd" -type f ! -name help | sort); do
    visit "${f}" &
done
wait

# COMPLETE_ALL_WRITE=1 tests/unit/run complete-all: write the table from
# what completes now, to review with git diff before committing
if [ "${COMPLETE_ALL_WRITE:-0}" = 1 ]; then
    sort -u "${got}" >"${table}"
    ok "complete-all: wrote ${table} ($(wc -l <"${table}") rows): review it with git diff"
    exit 0
fi
missing="$(awk -F '\t' 'FILENAME == ARGV[1] { k[$1 "\t" $2] = $3; next }
    !(($1 "\t" $2) in k) { print $1 " " $2 }' "${table}" "${got}")"
wrong="$(awk -F '\t' 'FILENAME == ARGV[1] { k[$1 "\t" $2] = $3; next }
    (($1 "\t" $2) in k) && k[$1 "\t" $2] != $3 { print $1 " " $2 ": " $3 ", the table says " k[$1 "\t" $2] }' \
    "${table}" "${got}")"
[ -z "${missing}" ] &&
    ok "complete-all: every place and value option has a row ($(wc -l <"${got}") of them)" ||
    fail "complete-all: no row in tests/unit/complete-all.table for: $(printf '%s' "${missing}" | paste -sd ',' - | sed 's/,/, /g')"
[ -z "${wrong}" ] &&
    ok "complete-all: each completes as the table says" ||
    fail "complete-all: $(printf '%s' "${wrong}" | paste -sd ';' - | sed 's/;/; /g')"
