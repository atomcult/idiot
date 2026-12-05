# shellcheck shell=sh
# tests/unit/assertion-sequence.sh - a new validation set's sequence
#
# share/assertion.sh's as_vs_headers and as_sheet_derive for `assertion
# new validation-set`, with a stub idiot-store (a throwaway IDIOT_ROOT, so
# no built one is found) that answers from files: a new sequence by
# default, a new revision of the latest when asked (plain mode's
# question, answered through a stub as_ask; the sheet's next=r), sequence
# 1 for a name the store hasn't got or when it can't be asked, and
# --set sequence=<n> getting the next revision of a sequence the store
# has. No store, no terminal.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck disable=SC2034 # as_* and answer are assertion.sh's
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
# shellcheck source=share/common.sh
IDIOT_ROOT="${ROOT}" . "${ROOT}/share/common.sh"
# shellcheck source=share/assertion.sh
. "${ROOT}/share/assertion.sh"
# shellcheck source=share/creds.sh
. "${ROOT}/share/creds.sh"

t="${TMPDIR:?}/vs-seq"
bin="${t}/bin"
store="${t}/store"
mkdir -p "${bin}" "${store}" "${t}/root"
# idiot-store assertion validation-set account-id=<a> name=<n> [sequence=<s>]:
# the file ${store}/<n> (the latest) or ${store}/<n>.<s>; exit 4 without
# one, 3 when ${store}/down exists. Its arguments go to ${store}/asked.
cat >"${bin}/idiot-store" <<'STUB'
#!/bin/sh
store="$(dirname "$(dirname "$0")")/store"
printf '%s\n' "$*" >>"${store}/asked"
[ ! -e "${store}/down" ] || exit 3
name='' seq=''
for a in "$@"; do
    case "${a}" in
    name=*) name="${a#name=}" ;;
    sequence=*) seq="${a#sequence=}" ;;
    esac
done
f="${store}/${name}${seq:+.${seq}}"
[ -f "${f}" ] || exit 4
cat "${f}"
STUB
chmod +x "${bin}/idiot-store"
PATH="${bin}:${PATH}"
IDIOT_ROOT="${t}/root"
work="${t}/work"
mkdir -p "${work}/choices"
err="${t}/err"

printf 'type: validation-set\naccount-id: abc\nname: base-set\nsequence: 3\nrevision: 1\n\nsig\n' >"${store}/base-set"
printf 'type: validation-set\naccount-id: abc\nname: base-set\nsequence: 2\nrevision: 4\n\nsig\n' >"${store}/base-set.2"

# start <name> [given header=value...]: fresh records for a new set
start() {
    as_init
    as_mode=new as_type=validation-set as_tty=0 as_asking=0 as_vs_intent='' as_vs_note=''
    as_set account-id abc
    as_mark_given account-id
    as_set name "${1}"
    as_mark_given name
    shift
    for _kv in "$@"; do
        as_set "${_kv%%=*}" "${_kv#*=}"
        as_mark_given "${_kv%%=*}"
    done
}
seq_rev() { printf '%s/%s' "$(as_get sequence || :)" "$(as_get revision || printf none)"; }

start base-set
as_vs_headers 2>"${err}"
[ "$(seq_rev)" = 4/none ] && grep -q 'base-set: new sequence 4' "${err}" &&
    ok "new validation-set: without a terminal, a new sequence after the store's latest, said on stderr" ||
    fail "new validation-set: default: $(seq_rev): $(cat "${err}")"

start new-set
as_asking=1
as_ask() { fail "new validation-set: asked '${1}' for a name the store hasn't got"; }
as_vs_headers 2>"${err}"
[ "$(seq_rev)" = 1/none ] && grep -q 'new-set: sequence 1 (the store has no abc/new-set)' "${err}" &&
    ok "new validation-set: a name the store hasn't got is sequence 1, and nothing is asked" ||
    fail "new validation-set: new name: $(seq_rev): $(cat "${err}")"

start base-set
as_asking=1
asked=''
as_ask() {
    asked="${1} [${2}]"
    answer=r
}
as_vs_headers 2>"${err}"
[ "$(seq_rev)" = 3/2 ] && [ "${asked}" = 'New sequence 4 [s], or new revision 2 of sequence 3 [r]? [s]' ] &&
    grep -q 'base-set: revision 2 of sequence 3' "${err}" &&
    ok "new validation-set: on a terminal the question defaults to a new sequence; r is the next revision of the latest" ||
    fail "new validation-set: r: $(seq_rev), asked '${asked}': $(cat "${err}")"

start base-set
as_asking=1
as_ask() { answer="${2}"; }
as_vs_headers 2>"${err}"
[ "$(seq_rev)" = 4/none ] &&
    ok "new validation-set: accepting the default writes a new sequence with no revision" ||
    fail "new validation-set: default answer: $(seq_rev)"

# ---- a given sequence ------------------------------------------------------------
start base-set sequence=2
as_vs_headers 2>"${err}"
[ "$(seq_rev)" = 2/5 ] && grep -q 'the store has sequence 2 at revision 4' "${err}" &&
    ok "new validation-set: --set sequence the store has gets its next revision, said on stderr" ||
    fail "new validation-set: given sequence: $(seq_rev): $(cat "${err}")"

start base-set sequence=9
as_vs_headers 2>"${err}"
[ "$(seq_rev)" = 9/none ] &&
    ok "new validation-set: --set sequence the store hasn't got has no revision" ||
    fail "new validation-set: given new sequence: $(seq_rev): $(cat "${err}")"

start base-set sequence=2 revision=7
: >"${store}/asked"
as_vs_headers 2>"${err}"
[ "$(seq_rev)" = 2/7 ] && [ ! -s "${store}/asked" ] &&
    ok "new validation-set: a given sequence and revision are kept, and the store isn't asked" ||
    fail "new validation-set: both given: $(seq_rev), asked: $(cat "${store}/asked")"

# ---- the sheet -------------------------------------------------------------------
start ''
as_use_sheet
as_vs_headers 2>"${err}"
[ "$(seq_rev)" = 1/none ] && [ "${as_vs_next}" = "s${AS_TAB}${AS_TAB}
r${AS_TAB}${AS_TAB}" ] && [ ! -s "${err}" ] &&
    ok "new validation-set: before the sheet with no name, the choices have no numbers and nothing is said" ||
    fail "new validation-set: no name: $(seq_rev), next '${as_vs_next}': $(cat "${err}")"

# the name typed in the sheet, the row moved to a new revision
as_unset name
as_set name base-set
printf 'next=r\n' >"${work}/result"
as_sheet_derive 2>"${err}"
[ "$(seq_rev)" = 3/2 ] && [ "$(sed -n 2p "${work}/choices/next")" = "r${AS_TAB}3${AS_TAB}2" ] &&
    ok "new validation-set: the sheet's next=r is settled when writing, for the name it left" ||
    fail "new validation-set: sheet r: $(seq_rev), choices: $(tr '\t\n' ' |' <"${work}/choices/next")"
as_vs_say 2>"${err}"
grep -q 'base-set: revision 2 of sequence 3' "${err}" &&
    ok "new validation-set: what the sheet's choice came to is said" ||
    fail "new validation-set: sheet note: $(cat "${err}")"

# without a choice from the sheet the intent stays (r, from before)
: >"${work}/result"
as_sheet_derive 2>"${err}"
[ "$(seq_rev)" = 3/2 ] &&
    ok "new validation-set: the choice is kept when the sheet opens again" ||
    fail "new validation-set: kept: $(seq_rev)"

# ---- the store can't be asked ---------------------------------------------------------
: >"${store}/down"
printf 'next=r\n' >"${work}/result"
as_sheet_derive 2>"${err}"
[ "$(seq_rev)" = 1/none ] && grep -q "couldn't ask the store" "${work}/store.tsv" &&
    ok "new validation-set: when the store can't be asked, sequence 1 with no revision, and a warning" ||
    fail "new validation-set: store down: $(seq_rev): $(cat "${work}/store.tsv")"
rm -f "${store}/down"
