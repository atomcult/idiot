# shellcheck shell=sh
# share/assertion.sh - writing unsigned assertions (idiot assertion new/edit)
# Source this file; do not execute directly. Callers include creds.sh,
# arch.sh and models.sh first, and set work (a private mktemp -d).
#
# A draft is built as idiot-helper draft records in ${as_rec} (h/l header
# lines, s/v entries with their f fields, x raw values; see
# tools/idiot-helper/src/draft.rs) and turned into JSON by `draft write`.
# Values given with --set/--add/--snap are recorded first and never asked
# again; on a terminal everything else is asked on /dev/tty with its
# default in brackets (plain mode), or the whole draft opens in the draft
# sheet (as_ui=sheet: idiot-helper ui draft, see as_sheet).
#
# as_tty: stdin and stderr are a terminal. as_asking: prompts and pickers
# run (a terminal, in plain mode). In sheet mode the header and snap
# functions run as they would without a terminal, but nothing required is
# refused (the sheet shows it), and a store problem is collected in
# ${work}/store.tsv (as_fail) for the sheet instead of ending the command.

# shellcheck disable=SC2154 # work, as_arch, cred, no_edit: set by the caller
AS_TAB="$(printf '\t')"

# Start an empty set of records.
as_init() {
    as_rec="${work}/records"
    : >"${as_rec}"
    as_given=' '
    as_tty=0
    if [ -t 0 ] && [ -t 2 ] && { : </dev/tty; } 2>/dev/null; then
        as_tty=1
    fi
    as_ui=plain
    as_asking="${as_tty}"
    : >"${work}/store.tsv"
    : >"${work}/pending"
    as_account_done=0
    as_account=''
    # an edit changed the model's base: the new base's essentials are
    # idiot's to propose
    as_rebased=0
    # signing after writing (--sign, or s in the sheet): new and edit
    as_sign=0 as_sign_key='' as_chain='' as_written=''
}

# Append record $1 with fields $2 [$3]; dies on a tab or newline in them.
as_put() {
    case "${2}${3:-}" in
    *"${AS_TAB}"* | *'
'*) die "values can't hold a tab or a newline: ${2}" ;;
    esac
    if [ $# -ge 3 ]; then
        printf '%s\t%s\t%s\n' "${1}" "${2}" "${3}" >>"${as_rec}"
    else
        printf '%s\t%s\n' "${1}" "${2}" >>"${as_rec}"
    fi
}

# A problem the store (or a value) gives at $1 (a header or snaps[<name>]):
# message $2. In sheet mode it is collected for the sheet and the call
# fails; otherwise the command dies with it.
as_fail() {
    [ "${as_ui}" = sheet ] || die "${2}"
    printf 'error\t%s\t%s\n' "${1}" "${2}" >>"${work}/store.tsv"
    return 1
}

# A warning at $1: said on stderr, or in sheet mode collected (and said
# when the sheet is done with: as_sheet_warnings).
as_warn() {
    if [ "${as_ui}" = sheet ]; then
        printf 'warning\t%s\t%s\n' "${1}" "${2}" >>"${work}/store.tsv"
    else
        say "${YELLOW}!${RESET} ${2}"
    fi
}

# Use the draft sheet: no prompts or pickers.
as_use_sheet() {
    as_ui=sheet
    as_asking=0
}

# Print header $1's value; fails when it isn't set.
as_get() {
    awk -F '\t' -v k="${1}" '$1 == "h" && $2 == k { v = $3; f = 1 }
        END { if (f) print v; exit !f }' "${as_rec}"
}

# Succeed when header $1 has a value or list items.
as_has() {
    awk -F '\t' -v k="${1}" '($1 == "h" || $1 == "l" || $1 == "x") && $2 == k { f = 1 }
        END { exit !f }' "${as_rec}"
}

as_set() { as_put h "${1}" "${2}"; }
as_add() { as_put l "${1}" "${2}"; }

# Print list header $1's items, one per line.
as_list() {
    awk -F '\t' -v k="${1}" '$1 == "l" && $2 == k { print $3 }' "${as_rec}"
}

# Forget header $1 (scalar, list or raw).
as_unset() {
    awk -F '\t' -v k="${1}" '!(($1 == "h" || $1 == "l" || $1 == "x") && $2 == k)' \
        "${as_rec}" >"${as_rec}.new" && mv "${as_rec}.new" "${as_rec}"
}

# Mark header $1 as given on the command line (never asked).
as_mark_given() { as_given="${as_given}${1} "; }
as_is_given() {
    case "${as_given}" in
    *" ${1} "*) return 0 ;;
    esac
    return 1
}

# The snaps in the records, one name per line.
as_snap_names() {
    awk -F '\t' '$1 == "s" { print $2 }' "${as_rec}"
}

# Print field $2 of snap $1.
as_snap_field() {
    awk -F '\t' -v n="${1}" -v f="${2}" '
        $1 == "s" || $1 == "v" { cur = ($1 == "s" && $2 == n) }
        $1 == "h" || $1 == "l" { cur = 0 }
        cur && $1 == "f" && $2 == f { print $3; exit }' "${as_rec}"
}

# Remove snap $1's entry (its s line, f fields and x values).
as_drop_snap() {
    awk -F '\t' -v n="${1}" '
        $1 == "s" || $1 == "v" { cur = ($1 == "s" && $2 == n) }
        $1 == "h" || $1 == "l" { cur = 0 }
        $1 == "x" && index($2, "snaps[" n "].") == 1 { next }
        !(cur && ($1 == "s" || $1 == "f"))' "${as_rec}" >"${as_rec}.new" &&
        mv "${as_rec}.new" "${as_rec}"
}

# Parse one command-line answer: --set h=v, --add h=v. Dies on a bad one.
as_option() {
    case "${2}" in
    *=*) ;;
    *) die "${1} takes <header>=<value>, not '${2}'" ;;
    esac
    _ao_h="${2%%=*}"
    _ao_v="${2#*=}"
    [ -n "${_ao_h}" ] || die "${1} takes <header>=<value>, not '${2}'"
    case "${_ao_h}" in
    type | snaps) die "${_ao_h} can't be set with ${1}" ;;
    # a key of an entry (snaps[hello].modes): applied once the entries
    # are there (as_apply_paths)
    *\[*)
        case "${_ao_v}" in
        *"${AS_TAB}"*) die "${1} ${_ao_h}: a value can't hold a tab" ;;
        esac
        printf '%s\t%s\t%s\n' "${1#--}" "${_ao_h}" "${_ao_v}" >>"${work}/paths"
        return 0
        ;;
    esac
    if [ "${1}" = --set ]; then
        as_set "${_ao_h}" "${_ao_v}"
    else
        as_add "${_ao_h}" "${_ao_v}"
    fi
    as_mark_given "${_ao_h}"
}

# Apply the --set/--add options that name a key of an entry
# (snaps[<name>].<key>, snaps[<name>].components[<component>].<key>,
# validation-sets[<account-id>/<name>].<key>, groups[<n>].<key>), in the
# order given, to the records: after the headers and snaps are in them,
# before the sheet or the editor. Dies on a path that leads nowhere (a
# snap the assertion hasn't got, a key the entry hasn't got).
as_apply_paths() {
    [ -s "${work}/paths" ] || return 0
    _aap_h="$(helper idiot-helper)" || exit 1
    while IFS="${AS_TAB}" read -r _aap_o _aap_p _aap_v; do
        if [ "${_aap_o}" = add ]; then
            set -- --add
        else
            set --
        fi
        "${_aap_h}" draft set "${as_type}" "$@" "${_aap_p}" "${_aap_v}" \
            <"${as_rec}" >"${work}/paths.out" 2>"${work}/write.err" ||
            die "--${_aap_o} ${_aap_p}: $(sed 's/^idiot-helper draft: //' "${work}/write.err")"
        sed '/^[to]\t/d' "${work}/paths.out" >"${as_rec}"
    done <"${work}/paths"
}

# Ask on the terminal for $1 with default $2 (shown in brackets; Enter
# takes it). Sets answer. End of input (Ctrl-D) cancels: exits zero,
# writing nothing.
as_ask() {
    if [ -n "${2:-}" ]; then
        printf '%s [%s]: ' "${1}" "${2}" >&2
    else
        printf '%s: ' "${1}" >&2
    fi
    if ! IFS= read -r answer </dev/tty; then
        echo >&2
        as_cancel
    fi
    answer="${answer:-${2:-}}"
}

# Header $1: the given value, else on a terminal the answer to prompt $2
# (default $3), else the default. Required ($4 = 1) headers can't be empty.
# With $5, the value is a time: a date or RFC 3339 time, or (unless $5 is
# `now`) a length after the time $5, written as RFC 3339 UTC (as_when);
# a bad answer is asked again.
as_header() {
    if as_is_given "${1}"; then
        return 0
    fi
    # a value the records already hold (edit: from the file) is the default
    _ah_def="$(as_get "${1}" || printf '%s' "${3:-}")"
    if [ "${as_asking}" -eq 1 ]; then
        while :; do
            as_ask "${2}" "${_ah_def}"
            [ -n "${answer}" ] || [ "${4:-0}" -eq 0 ] || {
                say "${YELLOW}${1} is required${RESET}"
                continue
            }
            if [ -n "${5:-}" ] && [ -n "${answer}" ]; then
                _ah_t="$(as_when "${5}" "${answer}" 2>"${work}/when.err")" || {
                    say "${YELLOW}${1}: $(sed 's/^idiot-helper draft: //' "${work}/when.err")${RESET}"
                    continue
                }
                answer="${_ah_t}"
            fi
            break
        done
    else
        answer="${_ah_def}"
        # only the default ($3) is resolved: a value from the file stays
        # as it is, for the check to judge
        if [ -n "${5:-}" ] && [ -n "${answer}" ] && ! as_has "${1}"; then
            answer="$(as_when "${5}" "${answer}")" || exit 1
        fi
    fi
    as_unset "${1}"
    [ -z "${answer}" ] || as_set "${1}" "${answer}"
}

# Die naming header $1 when it has no value and there is no terminal to
# ask; $2 says where a default would have come from.
as_require() {
    [ "${as_tty}" -eq 0 ] || return 0
    as_has "${1}" && return 0
    die "${1} is required${2:+ (${2})} — pass --set ${1}=<value>"
}

# The account ID behind the credential (query_cred), once; empty without
# one. Never prints the credential.
as_account_id() {
    if [ "${as_account_done}" -eq 0 ]; then
        as_account_done=1
        if query_cred "${cred:-}"; then
            # a saved credential's cached account, else the store's answer
            # (cached for the next time)
            # shellcheck disable=SC2154 # query_cred is set by query_cred
            if [ -n "${query_cred}" ] && as_account="$(cached_account_id "${query_cred}")"; then
                :
            else
                _aa_h="$(store_helper)" || exit 1
                # shellcheck disable=SC2154 # query_file is set by query_cred
                _aa_raw="$("${_aa_h}" whoami ${query_file:+--file "${query_file}"} 2>/dev/null)" || _aa_raw=''
                as_account="$(printf '%s\n' "${_aa_raw}" | sed -n 's/^id: //p' | head -n 1)"
                _aa_c=''
                [ -z "${query_cred}" ] || _aa_c="$(whoami_cache_path "${query_cred}")"
                if [ -n "${as_account}" ] && [ -n "${_aa_c}" ] && [ -f "${IDIOT_AUTH_DIR}/${query_cred}" ]; then
                    (umask 077 && mkdir -p "${_aa_c%/*}" && printf '%s\n' "${_aa_raw}" >"${_aa_c}") 2>/dev/null || :
                elif [ -z "${as_account}" ] && [ -n "${_aa_c}" ] && [ -f "${_aa_c}" ]; then
                    # the store can't say: the account cached before the
                    # credential was saved again, unchecked
                    as_account="$(sed -n 's/^id: //p' "${_aa_c}" | head -n 1)"
                    [ -z "${as_account}" ] ||
                        say "${YELLOW}!${RESET} the store couldn't confirm the account behind '${query_cred}' — using the one cached before (not checked)"
                fi
            fi
            [ -n "${as_account}" ] ||
                say "${YELLOW}!${RESET} couldn't read the account behind the credential — asking for it"
        fi
    fi
    printf '%s' "${as_account}"
}

# Look up, in the background, the snaps this run will need: the --snap
# names and, for a new model, the base's proposals (as_essentials); for an
# edit with as_prefetch_all=1 (--refresh), every snap. One idiot-store info
# --into run, one snap after another on one connection, writes each
# answer where as_lookup keeps them; as_lookup waits for it. Records the
# names in ${work}/prefetch.list; ${work}/prefetch.done marks the end.
as_prefetch() {
    : >"${work}/prefetch.list"
    [ "${as_type}" != system-user ] || return 0
    {
        printf '%s' "${as_snaps_given:-}" | sed 's/[=,].*//'
        if [ "${as_mode}" = new ] && [ "${as_type}" = model ]; then
            as_essentials "$(as_get base || printf core26)" | awk 'NF >= 2 { print $2 }'
        elif [ "${as_mode}" = edit ] && [ "${as_prefetch_all:-0}" -eq 1 ]; then
            as_snap_names
        fi
    } | awk '/^[a-z0-9][a-z0-9-]*$/ && !seen[$0]++' >"${work}/prefetch.list"
    [ -s "${work}/prefetch.list" ] || return 0
    _apf_h="$(store_helper)" || return 0
    query_cred "${cred:-}" || :
    (
        # shellcheck disable=SC2046 # snap names, one word each
        "${_apf_h}" info ${query_file:+--file "${query_file}"} \
            ${UBUNTU_STORE_ID:+--store "${UBUNTU_STORE_ID}"} --into "${work}" \
            $(cat "${work}/prefetch.list") >/dev/null 2>"${work}/prefetch.err" &
        printf '%s\n' "$!" >"${work}/prefetch.pid"
        wait "$!"
        : >"${work}/prefetch.done"
    ) &
    as_prefetch_pid=$!
}

# Stop a prefetch still running (on exit): the helper, then its shell.
as_prefetch_stop() {
    [ -n "${as_prefetch_pid:-}" ] || return 0
    [ ! -e "${work}/prefetch.done" ] || return 0
    _aps_h="$(cat "${work}/prefetch.pid" 2>/dev/null)" || _aps_h=''
    [ -z "${_aps_h}" ] || kill "${_aps_h}" 2>/dev/null || :
    kill "${as_prefetch_pid}" 2>/dev/null || :
}

# Succeed when there is a credential to take account defaults from.
as_have_cred() {
    [ -n "${cred:-}" ] || [ -n "${UBUNTU_STORE_AUTH:-}" ]
}

# The current UTC time, RFC 3339.
as_now() {
    date -u +%Y-%m-%dT%H:%M:%SZ
}

# A length (90m, 8h, 3d, 2w) after time $1, or a date or RFC 3339 time $2
# as given, printed as RFC 3339 UTC; with $1 `now`, a length is refused.
# Fails with the helper's message on stderr.
as_when() {
    _aw_h="$(helper idiot-helper)" || exit 1
    case "${1}:${2}" in
    now:-* | now:[0-9]*[mhdw])
        printf 'idiot-helper draft: expected a date or an RFC 3339 time, not %s\n' "'${2}'" >&2
        return 1
        ;;
    esac
    "${_aw_h}" draft time "${1}" "${2}"
}

# The snap's channel with a track: a bare risk gets latest/.
as_track() {
    case "${1}" in
    */*) printf '%s' "${1}" ;;
    *) printf 'latest/%s' "${1}" ;;
    esac
}

# Look snap $1 up in the active store, as the credential sees it, into
# ${work}/info.$1. Returns 0 found, 4 when the store doesn't show it, 5
# on another error (as_fail: in sheet mode, collected once).
as_lookup() {
    _al_f="${work}/info.${1}"
    # the prefetch is looking it up: wait for its answer (at most two
    # minutes); a prefetch failure is tried again here, to report it
    if [ -s "${work}/prefetch.list" ] && grep -qx -- "${1}" "${work}/prefetch.list"; then
        _al_w=0
        while [ ! -e "${work}/prefetch.done" ] && [ "${_al_w}" -lt 1200 ]; do
            sleep 0.1
            _al_w=$((_al_w + 1))
        done
        [ ! -s "${_al_f}.fail" ] || rm -f "${_al_f}.fail"
    fi
    # looked up already: found, or the store doesn't show it
    [ ! -s "${_al_f}" ] || return 0
    [ ! -f "${_al_f}.none" ] || return 4
    [ ! -f "${_al_f}.fail" ] || return 5
    _al_h="$(store_helper)" || exit 1
    query_cred "${cred:-}" || :
    _al_rc=0
    # shellcheck disable=SC2154 # query_file is set by query_cred
    "${_al_h}" info ${query_file:+--file "${query_file}"} \
        ${UBUNTU_STORE_ID:+--store "${UBUNTU_STORE_ID}"} -- "${1}" \
        >"${_al_f}" 2>"${work}/info.err" || _al_rc=$?
    [ "${_al_rc}" -eq 0 ] && return 0
    rm -f "${_al_f}"
    # idiot-store exits 4 for a snap the store doesn't show (to this
    # credential); anything else is a store or network problem
    if [ "${_al_rc}" -eq 4 ]; then
        : >"${_al_f}.none"
        return 4
    fi
    : >"${_al_f}.fail"
    as_fail "snaps[${1}]" "can't look ${1} up in the store: $(sed 's/^idiot-store: //' "${work}/info.err" | head -n 1)"
    return 5
}

# Print snap $1's channels with a revision for ${as_arch}, $2 first.
as_channels() {
    awk -F '\t' -v a="${as_arch}" '$1 == "channel" && $3 == a { print $2 }' \
        "${work}/info.${1}" | awk -v d="${2:-}" '$0 == d { f = 1; next } { l[++n] = $0 }
            END { if (f) print d; for (i = 1; i <= n; i++) print l[i] }'
}

# Say nothing was written and exit zero (a cancelled prompt or picker).
as_cancel() {
    say "${DIM}Cancelled: nothing written.${RESET}"
    exit 0
}

# Pick snap $1's channel on the terminal, default $2 first. Prints it;
# fails when the picker is cancelled.
as_pick_channel() {
    _apc="$(as_channels "${1}" "${2}")"
    [ -n "${_apc}" ] || die "${1} has no ${as_arch} revision in any channel"
    printf '%s\n' "${_apc}" | pick channel --no-sort --prompt="${1} channel> " \
        --header="channels with an ${as_arch} revision"
}

# The channel line ($2 = field) of snap $1 in channel $2 for ${as_arch}.
as_channel_field() {
    awk -F '\t' -v c="${2}" -v a="${as_arch}" -v f="${3}" \
        '$1 == "channel" && $2 == c && $3 == a { print $f; exit }' "${work}/info.${1}"
}

# Fail (as_fail) saying snap $1 has no ${as_arch} revision in channel $2.
as_not_released() {
    _anr="$(as_channels "${1}" | paste -sd ' ' - | sed 's/ /, /g')"
    as_fail "snaps[${1}]" "${1} has no ${as_arch} revision in ${2}${_anr:+ — it has one in: ${_anr}}"
}

# Ask for a snap name on the terminal, offering the snaps the credential
# sees in the active store; prints the name, or nothing when the user is
# done ($1: the prompt).
as_pick_snap() {
    if [ ! -f "${work}/store-snaps" ]; then
        "${IDIOT_ROOT}/cmd/store/snaps" --tsv ${cred:+--cred "${cred}"} \
            2>/dev/null | cut -f 1 >"${work}/store-snaps" || :
    fi
    _aps="$(pick snap --print-query --prompt="${1}> " \
        --header='type a name or pick one; Enter on an empty line: done' \
        <"${work}/store-snaps")" || :
    _aps_q="$(printf '%s\n' "${_aps}" | sed -n 1p)"
    _aps_p="$(printf '%s\n' "${_aps}" | sed -n 2p)"
    printf '%s' "${_aps_p:-${_aps_q}}"
}

# Add snap $1 to a model, in channel $2 (empty or "-": pick on a terminal,
# else latest/stable). Fills its id, type and default-channel from the
# store; essential snaps get no presence, others presence $4 (default
# required). $3 is the type to give a snap the store doesn't show. Fails
# (as_fail) on a store problem, or a presence for an essential snap,
# leaving the records as they were.
as_model_snap() {
    _ams_pres="${4:-}"
    [ "${2:-}" != - ] || set -- "${1}" '' "${3:-}" "${_ams_pres}"
    _ams_grade="$(as_get grade || printf signed)"
    _ams_base="$(as_get base || :)"
    _ams_rc=0
    as_lookup "${1}" || _ams_rc=$?
    [ "${_ams_rc}" -ne 5 ] || return 1
    if [ "${_ams_rc}" -eq 4 ]; then
        if [ "${_ams_grade}" != dangerous ]; then
            as_fail "snaps[${1}]" "the store doesn't show ${1} — find out why: idiot store check ${1} (or use a dangerous model)"
            return 1
        fi
        _ams_ch="$(as_track "${2:-latest/stable}")"
        as_warn "snaps[${1}]" "${1}: no id — the store doesn't show this snap (allowed in a dangerous model)"
        as_drop_snap "${1}"
        as_put s "${1}"
        _ams_type="${3:-}"
        [ "${1}" != "${_ams_base}" ] || _ams_type=base
        [ -z "${_ams_type}" ] || as_put f type "${_ams_type}"
        as_put f default-channel "${_ams_ch}"
        case "${_ams_type}" in
        snapd | kernel | gadget | base) ;;
        *) as_put f presence "${_ams_pres:-required}" ;;
        esac
        return 0
    fi
    _ams_ch="${2:-}"
    if [ -z "${_ams_ch}" ]; then
        if [ "${as_asking}" -eq 1 ]; then
            _ams_ch="$(as_pick_channel "${1}" latest/stable)" || as_cancel
        else
            _ams_ch=latest/stable
        fi
    fi
    _ams_ch="$(as_track "${_ams_ch}")"
    _ams_rev="$(as_channel_field "${1}" "${_ams_ch}" 4)"
    if [ -z "${_ams_rev}" ]; then
        as_not_released "${1}" "${_ams_ch}"
        return 1
    fi
    _ams_type="$(as_channel_field "${1}" "${_ams_ch}" 7)"
    [ -n "${_ams_type}" ] || _ams_type=app
    # snapd's model calls a classic core "core"; the store says "os"
    [ "${_ams_type}" != os ] || _ams_type=core
    _ams_conf="$(as_channel_field "${1}" "${_ams_ch}" 8)"
    if [ -n "${_ams_pres}" ]; then
        case "${_ams_type}" in
        snapd | kernel | gadget | base)
            as_fail "snaps[${1}]" "${1} is the model's ${_ams_type} snap, an essential one: it can't be given a presence"
            return 1
            ;;
        esac
    fi
    as_drop_snap "${1}"
    as_put s "${1}"
    as_put f id "$(awk -F '\t' '$1 == "snap" { print $3; exit }' "${work}/info.${1}")"
    as_put f type "${_ams_type}"
    as_put f default-channel "${_ams_ch}"
    if [ "${_ams_conf}" = classic ]; then
        if [ "${as_classic:-0}" -eq 0 ]; then
            as_warn "snaps[${1}]" "${1} has classic confinement in ${_ams_ch}: an Ubuntu Core device can't install it"
        elif [ "${_ams_type}" = app ]; then
            as_put f classic true
        fi
    fi
    case "${_ams_type}" in
    snapd | kernel | gadget) ;;
    *) [ "${1}" = "${_ams_base}" ] || as_put f presence "${_ams_pres:-required}" ;;
    esac
}

# Add snap $1 to a validation set, at the ${as_arch} revision in channel
# $2 (empty: pick on a terminal, else latest/stable), at revision <n>
# ($2 = "=<n>"), with no revision ($2 = "-"), or as invalid ($2 = invalid). Its presence is $3 (default
# required). Warns when another architecture has another revision there.
# Fails (as_fail) on a store problem, leaving the records as they were.
as_vs_snap() {
    _avs_rc=0
    as_lookup "${1}" || _avs_rc=$?
    [ "${_avs_rc}" -ne 5 ] || return 1
    if [ "${_avs_rc}" -ne 0 ]; then
        as_fail "snaps[${1}]" "the store doesn't show ${1} — find out why: idiot store check ${1}"
        return 1
    fi
    _avs_id="$(awk -F '\t' '$1 == "snap" { print $3; exit }' "${work}/info.${1}")"
    case "${2:-}" in
    =*)
        # a revision given as it is (typed in the sheet): no channel
        as_drop_snap "${1}"
        as_put s "${1}"
        as_put f id "${_avs_id}"
        as_put f presence "${3:-required}"
        as_put f revision "${2#=}"
        return 0
        ;;
    esac
    if [ "${2:-}" = invalid ]; then
        as_drop_snap "${1}"
        as_put s "${1}"
        as_put f id "${_avs_id}"
        as_put f presence invalid
        return 0
    fi
    if [ "${2:-}" = - ]; then
        # no channel: any revision
        as_drop_snap "${1}"
        as_put s "${1}"
        as_put f id "${_avs_id}"
        as_put f presence "${3:-required}"
        return 0
    fi
    _avs_ch="${2:-}"
    if [ -z "${_avs_ch}" ]; then
        if [ "${as_asking}" -eq 1 ]; then
            _avs_ch="$(as_pick_channel "${1}" latest/stable)" || as_cancel
        else
            _avs_ch=latest/stable
        fi
    fi
    _avs_ch="$(as_track "${_avs_ch}")"
    _avs_rev="$(as_channel_field "${1}" "${_avs_ch}" 4)"
    if [ -z "${_avs_rev}" ]; then
        as_not_released "${1}" "${_avs_ch}"
        return 1
    fi
    _avs_other="$(awk -F '\t' -v c="${_avs_ch}" -v a="${as_arch}" -v r="${_avs_rev}" \
        '$1 == "channel" && $2 == c && $3 != a && $4 != r { printf "%s%s %s", s, $3, $4; s = ", " }' \
        "${work}/info.${1}")"
    [ -z "${_avs_other}" ] ||
        as_warn "snaps[${1}]" "${1}: revision ${_avs_rev} is ${as_arch}'s in ${_avs_ch}; other architectures have ${_avs_other} — a validation set's revision holds for all of them"
    as_drop_snap "${1}"
    as_put s "${1}"
    as_put f id "${_avs_id}"
    as_put f presence "${3:-required}"
    as_put f revision "${_avs_rev}"
}

# The bases a model can have (Canonical's), newest first.
AS_BASES='core26 core24 core22 core20 core18 core16'

# Succeed when base $1 takes the old model format: gadget and kernel
# headers and required-snaps instead of the snaps list, no grade.
as_old_base() {
    case "${1}" in
    core16 | core18) return 0 ;;
    esac
    return 1
}

# The model's base is any snap (the check asks for a snap entry of type
# base for one that isn't Canonical's, as snapd does); a classic model's
# is core20 or later: fails (as_fail) otherwise.
as_model_base_check() {
    _amb="$(as_get base || :)"
    [ -n "${_amb}" ] || return 0
    if [ "${as_classic:-0}" -eq 1 ] && as_old_base "${_amb}"; then
        as_fail base "a classic model's base is core20 or later, not ${_amb}"
        return 1
    fi
}

# The model's base changed from $1 to $2 (edit, --from, plain mode): the
# old base's snap and its proposed gadget and kernel (still in the
# proposed channel) go, for as_model_essentials to propose the new
# base's. From the old format, grade comes back as signed and the snaps
# required-snaps gave (no id or type) are looked up.
as_model_rebase() {
    [ -n "${1}" ] && [ -n "${2}" ] && [ "${1}" != "${2}" ] || return 0
    as_rebased=1
    ! as_snap_names | grep -qx -- "${1}" || as_drop_snap "${1}"
    as_essentials "${1}" | awk '($1 == "gadget" || $1 == "kernel") && NF == 3 { print $2, $3 }' \
        >"${work}/rebase"
    while read -r _amr_n _amr_c; do
        [ "$(as_snap_field "${_amr_n}" default-channel)" != "${_amr_c}" ] || as_drop_snap "${_amr_n}"
    done <"${work}/rebase"
    # a proposed extra (console-conf) still in the old base's channel moves
    # to the new base's, or goes when the new base proposes none
    as_essentials "${1}" | awk '$1 == "extra" { print $2, $3 }' >"${work}/rebase"
    while read -r _amr_n _amr_c; do
        [ "$(as_snap_field "${_amr_n}" default-channel)" = "${_amr_c}" ] || continue
        _amr_p="$(as_snap_field "${_amr_n}" presence)"
        _amr_to="$(as_essentials "${2}" | awk -v n="${_amr_n}" '$1 == "extra" && $2 == n { print $3 }')"
        as_drop_snap "${_amr_n}"
        [ -z "${_amr_to}" ] || as_model_snap "${_amr_n}" "${_amr_to}" '' "${_amr_p}" ||
            as_keep_snap "${_amr_n}" "${_amr_to}" '' "${_amr_p}"
    done <"${work}/rebase"
    as_old_base "${1}" && ! as_old_base "${2}" || return 0
    as_has grade || as_set grade signed
    as_snap_names | while IFS= read -r _amr_n; do
        [ -n "$(as_snap_field "${_amr_n}" id)" ] || printf '%s\n' "${_amr_n}"
    done >"${work}/rebase"
    while IFS= read -r _amr_n; do
        _amr_p="$(as_snap_field "${_amr_n}" presence)"
        as_model_snap "${_amr_n}" '' '' "${_amr_p}" || as_keep_snap "${_amr_n}" ''
    done <"${work}/rebase"
}

# The essential snaps for base $1 on ${as_arch}: "role name channel" lines
# (no name: ask, no default). A classic model's gadget and kernel are
# optional ("gadget?", "kernel?"), with no default. An Ubuntu Core model on
# core24 or later also gets console-conf, optional, in the base's track
# (an "extra" line: see as_model_extra). core16 and core18 (the old
# format) get only a gadget and a kernel: core18's in its track, core16's
# in latest (pc and pc-kernel have no 16 track).
as_essentials() {
    _ae_track="${1#core}"
    case "${_ae_track}" in
    '' | *[!0-9]*) _ae_track='' ;;
    esac
    if as_old_base "${1}"; then
        [ "${_ae_track}" = 18 ] || _ae_track=latest
        case "${as_arch}" in
        amd64) printf 'gadget pc %s/stable\nkernel pc-kernel %s/stable\n' "${_ae_track}" "${_ae_track}" ;;
        *) printf 'gadget\nkernel\n' ;;
        esac
        return 0
    fi
    printf 'snapd snapd latest/stable\n'
    printf 'base %s latest/stable\n' "${1}"
    if [ "${as_classic:-0}" -eq 1 ]; then
        printf 'gadget?\nkernel?\n'
        return 0
    fi
    case "${as_arch}" in
    amd64) _ae_g=pc _ae_k=pc-kernel ;;
    arm64 | armhf) _ae_g=pi _ae_k=pi-kernel ;;
    *) _ae_g='' _ae_k='' ;;
    esac
    if [ -n "${_ae_g}" ] && [ -n "${_ae_track}" ]; then
        printf 'gadget %s %s/stable\nkernel %s %s/stable\n' \
            "${_ae_g}" "${_ae_track}" "${_ae_k}" "${_ae_track}"
    else
        printf 'gadget\nkernel\n'
    fi
    if [ -n "${_ae_track}" ] && [ "${_ae_track}" -ge 24 ]; then
        printf 'extra console-conf %s/stable\n' "${_ae_track}"
    fi
}

# Propose optional snap $1 in channel $2 (an "extra" line of as_essentials)
# for a new model that wasn't started from another assertion, once (the
# sheet may remove it): asked on a terminal (none: leave it out), else
# added, as optional. Left out, with a note, when --no-snap names it or the
# store has no ${as_arch} revision in that channel.
as_model_extra() {
    [ "${as_mode:-new}" = new ] && [ -z "${as_src_type:-}" ] || return 0
    [ "${as_extra_done:-0}" -eq 0 ] || return 0
    as_extra_done=1
    ! as_snap_names | grep -qx -- "${1}" || return 0
    ! printf '%s' "${as_no_snaps:-}" | grep -qx -- "${1}" || return 0
    _ame_n="${1}" _ame_c="${2}"
    # the sheet opens first: a row looked up when writing (as_sheet_fill
    # drops it then if the store hasn't got it)
    if [ "${as_defer:-0}" -eq 1 ]; then
        as_extra_name="${1}"
        as_keep_snap "${1}" "${2}" '' optional
        return 0
    fi
    if [ "${as_asking}" -eq 1 ]; then
        as_ask "${1} snap (optional: name or name=channel; none: leave it out)" "${1}=${2}"
        case "${answer}" in
        none) return 0 ;;
        *=*) _ame_n="${answer%%=*}" _ame_c="${answer#*=}" ;;
        *) _ame_n="${answer}" _ame_c='' ;;
        esac
    fi
    _ame_rc=0
    as_lookup "${_ame_n}" || _ame_rc=$?
    if [ "${_ame_rc}" -eq 0 ] && [ -n "${_ame_c}" ] &&
        [ -z "$(as_channel_field "${_ame_n}" "$(as_track "${_ame_c}")" 2)" ]; then
        _ame_rc=6
    fi
    if [ "${_ame_rc}" -ne 0 ]; then
        as_warn "snaps[${_ame_n}]" "${_ame_n}: no ${as_arch} revision in ${_ame_c:-latest/stable} — left out of the model (it is optional)"
        return 0
    fi
    as_model_snap "${_ame_n}" "${_ame_c}" '' optional || return 0
}

# Split a --snap answer, <name>[=<channel>][,<presence>], into as_sa_name,
# as_sa_chan and as_sa_pres. A presence with no channel (=optional,
# =required, or name,optional) gives the channel "-": none, so a
# validation set gets no new revision. =invalid stays a channel (as the
# sheet's menu gives it). Dies on a presence other than required or
# optional, and on invalid after a comma.
as_snap_arg() {
    as_sa_pres=''
    _asa="${1}"
    case "${_asa}" in
    *,*)
        as_sa_pres="${_asa##*,}"
        _asa="${_asa%,*}"
        case "${as_sa_pres}" in
        required | optional) ;;
        invalid) die "--snap ${1}: invalid goes without a channel — --snap ${_asa%%=*}=invalid" ;;
        *) die "--snap ${1}: the presence after the comma is required or optional, not '${as_sa_pres}'" ;;
        esac
        ;;
    esac
    as_sa_name="${_asa%%=*}"
    as_sa_chan=''
    [ "${as_sa_name}" = "${_asa}" ] || as_sa_chan="${_asa#*=}"
    case "${as_sa_chan}" in
    required | optional)
        [ -z "${as_sa_pres}" ] || die "--snap ${1}: give the presence once"
        as_sa_pres="${as_sa_chan}"
        as_sa_chan=-
        ;;
    '') [ -z "${as_sa_pres}" ] || as_sa_chan=- ;;
    esac
}

# The names of a model's essential snaps known before any lookup: snapd,
# the base, and the gadget and kernel as_essentials proposes.
as_essential_names() {
    printf 'snapd\n'
    _aen_b="$(as_get base || printf core26)"
    printf '%s\n' "${_aen_b}"
    as_essentials "${_aen_b}" | awk '($1 == "gadget" || $1 == "kernel") && $2 != "" { print $2 }'
}

# The --snap answers (lines in ${as_snaps_given}, see as_snap_arg), each
# looked up and added with function $1 (as_model_snap or as_vs_snap). A
# model's essential snap given a presence fails here, before any lookup.
as_given_snaps() {
    [ -n "${as_snaps_given:-}" ] || return 0
    while IFS= read -r _ags; do
        [ -n "${_ags}" ] || continue
        as_snap_arg "${_ags}"
        _ags_n="${as_sa_name}" _ags_c="${as_sa_chan}" _ags_p="${as_sa_pres}"
        if [ -n "${_ags_p}" ] && [ "${as_type}" = model ] &&
            as_essential_names | grep -qx -- "${_ags_n}"; then
            die "${_ags_n} is an essential snap of the model: it can't be given a presence (--snap ${_ags})"
        fi
        # edit: a snap the file has is updated in place, keeping its fields
        if [ "${as_mode:-new}" = edit ] && as_snap_names | grep -qx -- "${_ags_n}"; then
            as_refresh_snap "${_ags_n}" "${_ags_c}" "${_ags_p}"
        elif [ "${1}" = as_model_snap ]; then
            as_model_snap "${_ags_n}" "${_ags_c}" '' "${_ags_p}" || as_keep_snap "${_ags_n}" "${_ags_c#-}"
        else
            as_vs_snap "${_ags_n}" "${_ags_c}" "${_ags_p}" || as_keep_snap "${_ags_n}" "${_ags_c#-}"
        fi
    done <<EOF
${as_snaps_given}
EOF
}

# In sheet mode, keep snap $1 (channel $2; for a model, type $3 and
# presence $4) as a row of the sheet waiting for the store: one the store
# couldn't fill in (its problem is marked there), or a proposal before the
# first sheet (as_defer). It is looked up when writing (or removed).
as_keep_snap() {
    [ "${as_ui}" = sheet ] || return 0
    as_snap_names | grep -qx -- "${1}" && return 0
    as_put s "${1}"
    if [ "${as_type}" = model ]; then
        # a proposal's role is its type until the store says
        [ -z "${3:-}" ] || as_put f type "${3}"
        as_put f default-channel "$(as_track "${2:-latest/stable}")"
        [ -z "${4:-}" ] || as_put f presence "${4}"
    fi
    printf '%s\t%s\n' "${1}" "${2:-}" >>"${work}/pending"
}

# The model's snaps: the --snap ones, then each essential snap not yet
# there (proposed on a terminal, where it can be replaced), then on a
# terminal more snaps until an empty answer.
as_model_snaps() {
    as_given_snaps as_model_snap
    as_model_essentials
    [ "${as_asking}" -eq 1 ] || return 0
    while :; do
        _amsn="$(as_pick_snap 'add a snap')"
        [ -n "${_amsn}" ] || break
        as_model_snap "${_amsn}" ''
    done
}

# Each essential snap of the model's base not yet there: asked on a
# terminal (plain mode), else its default; in sheet mode one without a
# default is left to the sheet (the check asks for it).
as_model_essentials() {
    _ams_base="$(as_get base || :)"
    [ -n "${_ams_base}" ] || return 0
    # an edit adds nothing the model lacked (the check says what snapd
    # needs), unless its base was changed: the new base's are proposed
    [ "${as_mode:-new}" != edit ] || [ "${as_rebased:-0}" -eq 1 ] || return 0
    as_essentials "${_ams_base}" >"${work}/essentials"
    # --no-snap leaves a proposal out, never an essential snap
    printf '%s' "${as_no_snaps:-}" | while IFS= read -r _amn; do
        [ -n "${_amn}" ] || continue
        if as_essential_names | grep -qx -- "${_amn}"; then
            die "--no-snap ${_amn}: it is an essential snap of the model"
        fi
    done || exit 1
    while read -r _role _name _chan; do
        if [ "${_role}" = extra ]; then
            as_model_extra "${_name}" "${_chan}"
            continue
        fi
        # optional (a classic model's gadget and kernel): no default
        _opt=0
        case "${_role}" in
        *\?)
            _opt=1
            _role="${_role%\?}"
            ;;
        esac
        # already there: by name for snapd and the base, by type otherwise
        case "${_role}" in
        snapd | base)
            as_snap_names | grep -qx -- "${_name}" && continue
            ;;
        *)
            awk -F '\t' -v t="${_role}" '$1 == "f" && $2 == "type" && $3 == t { f = 1 } END { exit !f }' \
                "${as_rec}" && continue
            ;;
        esac
        # before the first sheet, a proposal is a row looked up when writing
        # (a gadget or kernel the store hasn't got for the architecture is
        # marked then, and the sheet opens again)
        if [ "${as_defer:-0}" -eq 1 ] && [ "${_opt}" -eq 0 ]; then
            [ -z "${_name}" ] || as_keep_snap "${_name}" "${_chan}" "${_role}"
            continue
        fi
        # a proposed gadget or kernel only where the store has it for this
        # architecture (pi-kernel has no armhf revision in 26/stable)
        case "${_role}" in
        gadget | kernel)
            if [ -n "${_name}" ] && as_lookup "${_name}" &&
                [ -z "$(as_channel_field "${_name}" "${_chan}" 2)" ]; then
                [ "${as_tty}" -eq 1 ] || as_not_released "${_name}" "${_chan}"
                [ "${as_ui}" = sheet ] ||
                    say "${YELLOW}!${RESET} ${_name} has no ${as_arch} revision in ${_chan} —" \
                        "give the ${_role}"
                _name=''
                _chan=''
            fi
            ;;
        esac
        if [ "${_opt}" -eq 1 ]; then
            # a kernel only with a gadget; without a terminal, only --snap's
            if [ "${_role}" = kernel ] &&
                ! awk -F '\t' '$1 == "f" && $2 == "type" && $3 == "gadget" { f = 1 } END { exit !f }' "${as_rec}"; then
                continue
            fi
            [ "${as_asking}" -eq 1 ] || continue
            as_ask "${_role} snap (optional: name or name=channel; empty: none)" ''
            case "${answer}" in
            '') ;;
            *=*) as_model_snap "${answer%%=*}" "${answer#*=}" "${_role}" ;;
            *) as_model_snap "${answer}" '' "${_role}" ;;
            esac
            continue
        fi
        if [ "${as_asking}" -eq 1 ]; then
            while :; do
                as_ask "${_role} snap (name or name=channel)" "${_name:+${_name}=${_chan}}"
                [ -n "${answer}" ] && break
                say "${YELLOW}a model needs a ${_role}${RESET}"
            done
            case "${answer}" in
            *=*) as_model_snap "${answer%%=*}" "${answer#*=}" "${_role}" ;;
            *) as_model_snap "${answer}" "$([ "${answer}" = "${_name}" ] && printf '%s' "${_chan}")" "${_role}" ;;
            esac
        elif [ -n "${_name}" ]; then
            as_model_snap "${_name}" "${_chan}" "${_role}" || as_keep_snap "${_name}" "${_chan}"
        elif [ "${as_ui}" != sheet ]; then
            die "no default ${_role} for ${as_arch} — pass --snap <${_role}>=<channel>"
        fi
    done <"${work}/essentials"
}

# The validation set's snaps: the --snap ones, then on a terminal more
# until an empty answer.
as_vs_snaps() {
    as_given_snaps as_vs_snap
    [ "${as_asking}" -eq 1 ] || return 0
    while :; do
        _avsn="$(as_pick_snap 'add a snap')"
        [ -n "${_avsn}" ] || break
        as_vs_snap "${_avsn}" ''
    done
}

# The latest sequence the store has for validation set $1/$2: prints it,
# 0 when the store has none; fails (printing nothing) when it can't be
# asked.
as_latest_sequence() {
    _als_h="$(store_helper)" || return 1
    _als_rc=0
    "${_als_h}" assertion validation-set "account-id=${1}" "name=${2}" \
        >"${work}/vs.latest" 2>/dev/null || _als_rc=$?
    case "${_als_rc}" in
    # a number whatever the store sent: callers do arithmetic on it
    0) awk '/^$/ { exit } /^sequence: / { print ($2 ~ /^[0-9]+$/) ? $2 : 0; exit }' "${work}/vs.latest" ;;
    4) printf '0' ;;
    *) return 1 ;;
    esac
}

# Print the problems `draft check` finds in draft $1 on stderr; fails when
# there is an error.
as_check() {
    _ac_h="$(helper idiot-helper)" || exit 1
    _ac_rc=0
    "${_ac_h}" draft check "${1}" >"${work}/problems" || _ac_rc=$?
    while IFS="${AS_TAB}" read -r _ac_level _ac_at _ac_msg; do
        case "${_ac_level}" in
        error)
            [ "${_ac_at}" != - ] || _ac_at=''
            say "  ${RED}✗${RESET} ${_ac_at:+${BOLD}${_ac_at}${RESET} }${_ac_msg}"
            ;;
        warning) say "  ${YELLOW}!${RESET} ${BOLD}${_ac_at}${RESET} ${_ac_msg}" ;;
        esac
    done <"${work}/problems"
    return "${_ac_rc}"
}

# The editor to run: VISUAL, EDITOR, editor, then vi.
as_editor() {
    if [ -n "${VISUAL:-}" ]; then
        printf '%s' "${VISUAL}"
    elif [ -n "${EDITOR:-}" ]; then
        printf '%s' "${EDITOR}"
    elif command -v editor >/dev/null 2>&1; then
        printf editor
    else
        printf vi
    fi
}

# Turn the records into the draft ${work}/draft.json (type $1), then,
# unless no_edit is 1, open it in the editor until it passes the check or
# the user gives up (exit 1, nothing written).
as_build() {
    as_draft_write "${1}" check
    if [ "${no_edit:-0}" -eq 1 ] || [ "${as_asking}" -eq 0 ]; then
        as_check "${work}/draft.json" ||
            die "the draft has errors — nothing written"
        return 0
    fi
    _ab_ed="$(as_editor)"
    while :; do
        # shellcheck disable=SC2016 # $1 is the editor's shell's
        sh -c "${_ab_ed}"' "$1"' sh "${work}/draft.json" </dev/tty >/dev/tty ||
            say "${YELLOW}!${RESET} the editor exited with an error"
        as_su_reformat
        as_check "${work}/draft.json" && return 0
        as_ask "The draft has errors (above). Edit again? [Y/n]" ''
        case "${answer}" in
        n* | N*) die "nothing written" ;;
        esac
    done
}

# The records as draft write takes them for a core16 or core18 model (the
# old format), on stdout: the gadget and kernel snaps as the gadget and
# kernel headers (name=track, no track for latest), the other snaps but
# snapd, the base and core as required-snaps, and no grade or
# storage-safety; core16 has no base header. What the old format can't
# hold (an optional snap, a channel) goes to ${work}/old.problems as
# "<where>\t<message>" lines.
as_old_records() {
    awk -F '\t' -v OFS='\t' -v probs="${work}/old.problems" '
        function entry(r) { return r == "s" || r == "v" || r == "h" || r == "l" }
        NR == FNR {
            if ($1 == "h" && $2 == "base") base = $3
            if (entry($1)) cur = ($1 == "s") ? $2 : ""
            if ($1 == "s") names[++n] = $2
            if ($1 == "f" && cur != "") F[cur, $2] = $3
            next
        }
        entry($1) { cur = ($1 == "s") ? $2 : "" }
        $1 == "s" || ($1 == "f" && cur != "") { next }
        $1 == "x" && index($2, "snaps[") == 1 { next }
        $1 == "h" && ($2 == "grade" || $2 == "storage-safety") { next }
        $1 == "h" && $2 == "base" && base == "core16" { next }
        $1 == "l" && $2 == "required-snaps" { next }
        { print }
        END {
            printf "" >probs
            for (i = 1; i <= n; i++) {
                s = names[i]; t = F[s, "type"]; ch = F[s, "default-channel"]
                track = ch; sub(/\/.*/, "", track)
                if (track == "latest" || track == "stable" || track == "candidate" ||
                    track == "beta" || track == "edge") track = ""
                if (t == "snapd" || s == "snapd" || t == "base" || s == base ||
                    t == "core" || s == "core") continue
                if (t == "gadget" || t == "kernel") {
                    print "h", t, s (track == "" ? "" : "=" track)
                    continue
                }
                print "l", "required-snaps", s
                if (F[s, "presence"] == "optional")
                    print "required-snaps", "a " base " model can'"'"'t make " s " optional (the old model format)" >probs
                if (ch != "" && ch != "latest/stable" && ch != "stable")
                    print "required-snaps", "a " base " model can'"'"'t give " s " a channel (the old model format): " ch >probs
            }
        }' "${as_rec}" "${as_rec}"
}

# Records file $1 (a model's), read from a draft in the old format (no
# snaps, a gadget or kernel header), back as the writer keeps them: the
# gadget, kernel and required-snaps as snaps, and base core16 when there
# is none. Other drafts are left as they are.
as_from_old_records() {
    awk -F '\t' '$1 == "s" { s = 1 } $1 == "h" && ($2 == "gadget" || $2 == "kernel") { g = 1 }
        END { exit !(g && !s) }' "${1}" || return 0
    awk -F '\t' -v OFS='\t' '
        function snap(n, t, ch, p) {
            out[++k] = "s\t" n
            if (t != "") out[++k] = "f\ttype\t" t
            out[++k] = "f\tdefault-channel\t" ch
            if (p != "") out[++k] = "f\tpresence\t" p
        }
        function track(v,   i) {
            i = index(v, "=")
            return i ? substr(v, i + 1) "/stable" : "latest/stable"
        }
        function name(v,   i) { i = index(v, "="); return i ? substr(v, 1, i - 1) : v }
        $1 == "h" && $2 == "base" { base = 1 }
        $1 == "h" && ($2 == "gadget" || $2 == "kernel") { snap(name($3), $2, track($3), ""); next }
        $1 == "l" && $2 == "required-snaps" { snap($3, "", "latest/stable", "required"); next }
        { print }
        END {
            if (!base) print "h", "base", "core16"
            for (i = 1; i <= k; i++) print out[i]
        }' "${1}" >"${1}.new" && mv "${1}.new" "${1}"
}

# Write the records as ${work}/draft.json (draft write, type $1): a core16
# or core18 model in the old format (as_old_records). With $2 = check,
# what the old format can't hold is a problem (as_fail).
as_draft_write() {
    _adw_h="$(helper idiot-helper)" || exit 1
    _adw_in="${as_rec}"
    if [ "${1}" = model ] && as_old_base "$(as_get base || :)"; then
        as_old_records >"${work}/records.old"
        _adw_in="${work}/records.old"
        if [ "${2:-}" = check ]; then
            while IFS="${AS_TAB}" read -r _adw_at _adw_m; do
                as_fail "${_adw_at}" "${_adw_m}" || :
            done <"${work}/old.problems"
        fi
    fi
    "${_adw_h}" draft write "${1}" <"${_adw_in}" >"${work}/draft.json" 2>"${work}/write.err" ||
        die "$(sed 's/^idiot-helper draft: //' "${work}/write.err")"
}

# Write draft $1 to $2 (- for stdout): through a temporary file beside it,
# refusing to replace an existing file unless $3 is 1. Says where.
as_write() {
    if [ "${2}" = - ]; then
        cat "${1}"
        return 0
    fi
    if [ "${3:-0}" -ne 1 ] && [ -e "${2}" ]; then
        die "${2} already exists — pick another with -o <file>"
    fi
    _aw_dir="$(dirname "${2}")"
    _aw_tmp="$(mktemp "${_aw_dir}/.idiot-assertion.XXXXXX")" ||
        die "can't write in ${_aw_dir}"
    # mktemp makes it 0600: give it the mode the umask gives a new file
    chmod "$(printf '%o' "$((0666 & ~$(umask)))")" "${_aw_tmp}" 2>/dev/null || :
    cat "${1}" >"${_aw_tmp}" || {
        rm -f "${_aw_tmp}"
        die "can't write ${2}"
    }
    # checked again just before: no clobbering a file made meanwhile
    if [ "${3:-0}" -ne 1 ] && [ -e "${2}" ]; then
        rm -f "${_aw_tmp}"
        die "${2} already exists — pick another with -o <file>"
    fi
    _aw_verb=Wrote
    [ ! -e "${2}" ] || _aw_verb=Replaced
    as_written="${2}"
    mv -f "${_aw_tmp}" "${2}" || {
        rm -f "${_aw_tmp}"
        die "can't write ${2}"
    }
    say "${_aw_verb} ${BOLD}${2}${RESET}"
}

# Refuse sign options that can't work, before anything is asked or written:
# --sign with -o - (a signed assertion goes to a file), --sign for type $1
# confdb-control (the device signs it), and -k/--chain/--no-chain without
# --sign when there is no terminal (no sheet to press s in). $2: -o's value.
as_sign_check() {
    if [ "${as_sign}" -eq 1 ]; then
        [ "${2:-}" != - ] || die "a signed assertion is written to a file — leave out -o - to use --sign"
        [ "${1}" != confdb-control ] ||
            die "a confdb-control is signed by the device itself — apply it with: idiot vm control <vm> <file>"
    elif [ -n "${as_sign_key}${as_chain}" ] && [ "${as_tty}" -eq 0 ]; then
        die "-k, --chain and --no-chain go with --sign"
    fi
}

# After the draft is written (as_written): sign it when asked (--sign, or s
# in the sheet) with cmd/assertion/sign, replacing the signed file when $1
# is 1 (edit); else say how to sign it. A system-user is signed with
# --chain unless --no-chain. Exits with sign's status when it fails.
as_after_write() {
    _aaw_edit="${1:-0}"
    [ -n "${as_written}" ] || return 0
    case "${as_written}" in
    *[!A-Za-z0-9._/+-]*) _aaw_w="$(shell_quote "${as_written}")" ;;
    *) _aaw_w="${as_written}" ;;
    esac
    if [ "${as_sign}" -ne 1 ]; then
        case "${as_type}" in
        confdb-control) say "Apply it to a VM with: idiot vm control <vm> ${_aaw_w}" ;;
        *) say "Sign it with: idiot assertion sign ${_aaw_w}" ;;
        esac
        return 0
    fi
    set -- "${as_written}"
    [ -z "${as_sign_key}" ] || set -- "$@" -k "${as_sign_key}"
    case "${as_chain}:${as_type}" in
    1:* | :system-user) set -- "$@" --chain ;;
    esac
    _aaw_force=''
    [ "${_aaw_edit}" != 1 ] || _aaw_force=--force
    [ -z "${_aaw_force}" ] || set -- "$@" --force
    _aaw_rc=0
    "${IDIOT_ROOT}/cmd/assertion/sign" "$@" || _aaw_rc=$?
    [ "${_aaw_rc}" -eq 0 ] && return 0
    say "${YELLOW}!${RESET} the draft is written — sign it later with: idiot assertion sign ${_aaw_w}${_aaw_force:+ --force}"
    exit "${_aaw_rc}"
}

# The model names saved in model repositories for brand $1, one per line.
as_saved_models() {
    [ -d "${IDIOT_MODELS_DIR}" ] || return 0
    find "${IDIOT_MODELS_DIR}" -name '*.model' -type f 2>/dev/null |
        while IFS= read -r _asm; do
            awk -v b="${1}" '/^$/ { exit } /^brand-id: / { br = $2 } /^model: / { m = $2 }
                END { if (br == b && m != "") print m }' "${_asm}"
        done | sort -u
}

# Ask twice, without echo, for a password; hash it with openssl's SHA-512
# crypt and record only the hash. The password is never in argv, the
# environment or a file.
as_password() {
    command -v openssl >/dev/null 2>&1 ||
        die "openssl is needed to hash a password — install it (apt install openssl), or use SSH keys instead"
    _ap_n=0
    while :; do
        as_noecho=1
        stty -echo </dev/tty
        printf 'Password: ' >&2
        IFS= read -r _ap_pw </dev/tty || _ap_pw=''
        printf '\nAgain: ' >&2
        IFS= read -r _ap_pw2 </dev/tty || _ap_pw2=''
        stty echo </dev/tty
        as_noecho=0
        echo >&2
        if [ -n "${_ap_pw}" ] && [ "${_ap_pw}" = "${_ap_pw2}" ]; then
            break
        fi
        _ap_pw='' _ap_pw2=''
        _ap_n=$((_ap_n + 1))
        [ "${_ap_n}" -lt 3 ] || die "the passwords didn't match — nothing written"
        say "${YELLOW}they didn't match (or were empty)${RESET} — again"
    done
    # printf is a builtin: the password reaches openssl's stdin only
    _ap_hash="$(printf '%s\n' "${_ap_pw}" | openssl passwd -6 -stdin)" || _ap_hash=''
    _ap_pw='' _ap_pw2=''
    unset _ap_pw _ap_pw2
    [ -n "${_ap_hash}" ] || die "openssl couldn't hash the password"
    as_set password "${_ap_hash}"
    _ap_hash=''
}

# Restore the terminal's echo if a password prompt was interrupted.
as_restore_tty() {
    [ "${as_noecho:-0}" -eq 0 ] || stty echo </dev/tty 2>/dev/null || :
}

# ---- headers per type (new and edit) --------------------------------------
# as_mode is new or edit: edit takes the file's values as defaults (as_header
# does that for any header already in the records) and moves timestamps on.

# Set field $2 of snap $1 to $3, in place (added after its s line when
# missing).
as_set_snap_field() {
    awk -F '\t' -v n="${1}" -v f="${2}" -v v="${3}" '
        function flush() { if (cur && !done) print "f\t" f "\t" v; done = 1 }
        $1 == "s" || $1 == "v" || $1 == "h" || $1 == "l" || $1 == "x" { if (cur) flush(); cur = 0 }
        $1 == "s" && $2 == n { cur = 1; done = 0; print; next }
        cur && $1 == "f" && $2 == f { if (!done) print "f\t" f "\t" v; done = 1; next }
        { print }
        END { if (cur) flush() }' "${as_rec}" >"${as_rec}.new" &&
        mv "${as_rec}.new" "${as_rec}"
}

# Remove field $2 of snap $1.
as_unset_snap_field() {
    awk -F '\t' -v n="${1}" -v f="${2}" '
        $1 == "s" || $1 == "v" || $1 == "h" || $1 == "l" { cur = ($1 == "s" && $2 == n) }
        !(cur && $1 == "f" && $2 == f)' "${as_rec}" >"${as_rec}.new" &&
        mv "${as_rec}.new" "${as_rec}"
}

# Look snap $1 (already in the records) up again and update it in place,
# keeping the fields idiot doesn't set: a model snap's id and type (and
# default-channel when channel $2 is given); a validation-set snap's id
# and, from channel $2 (asked on a terminal), its revision, or with
# $2 = invalid its presence. Without a channel off a terminal, or with
# $2 = "-", a validation-set snap keeps its revision. A presence $3 is
# set (refused for a model's essential snap); without one the snap keeps
# its own, except that an invalid snap given a channel becomes required.
as_refresh_snap() {
    _ars_pres="${3:-}"
    _ars_rc=0
    as_lookup "${1}" || _ars_rc=$?
    [ "${_ars_rc}" -ne 5 ] || return 1
    _ars_type="${as_type}"
    if [ "${_ars_rc}" -eq 4 ]; then
        if [ "${_ars_type}" = model ] && [ "$(as_get grade || :)" = dangerous ]; then
            as_warn "snaps[${1}]" "${1}: the store doesn't show this snap — kept as it is"
            return 0
        fi
        as_fail "snaps[${1}]" "the store doesn't show ${1} — find out why: idiot store check ${1}"
        return 1
    fi
    as_set_snap_field "${1}" id "$(awk -F '\t' '$1 == "snap" { print $3; exit }' "${work}/info.${1}")"
    if [ "${_ars_type}" = model ]; then
        _ars_ch="$(as_snap_field "${1}" default-channel)"
        if [ -n "${2:-}" ] && [ "${2}" != - ]; then
            _ars_ch="$(as_track "${2}")"
            if [ -z "$(as_channel_field "${1}" "${_ars_ch}" 4)" ]; then
                as_not_released "${1}" "${_ars_ch}"
                return 1
            fi
            as_set_snap_field "${1}" default-channel "${_ars_ch}"
        fi
        _ars_t="$(as_channel_field "${1}" "${_ars_ch:-latest/stable}" 7)"
        [ "${_ars_t}" != os ] || _ars_t=core
        if [ -n "${_ars_t}" ]; then
            as_set_snap_field "${1}" type "${_ars_t}"
        else
            as_warn "snaps[${1}]" "${1}: no ${as_arch} revision in ${_ars_ch:-latest/stable} — its type is kept"
        fi
        if [ -n "${_ars_pres}" ]; then
            _ars_t="$(as_snap_field "${1}" type)"
            case "${_ars_t}" in
            snapd | kernel | gadget | base)
                as_fail "snaps[${1}]" "${1} is the model's ${_ars_t} snap, an essential one: it can't be given a presence"
                return 1
                ;;
            esac
            [ "${1}" != "$(as_get base || :)" ] || {
                as_fail "snaps[${1}]" "${1} is the model's base, an essential snap: it can't be given a presence"
                return 1
            }
            as_set_snap_field "${1}" presence "${_ars_pres}"
        fi
        return 0
    fi
    _ars_ch="${2:-}"
    if [ "${_ars_ch}" = invalid ]; then
        as_set_snap_field "${1}" presence invalid
        as_unset_snap_field "${1}" revision
        return 0
    fi
    # a presence without a channel keeps the revision
    if [ "${_ars_ch}" = - ]; then
        as_set_snap_field "${1}" presence "${_ars_pres:-required}"
        return 0
    fi
    if [ -z "${_ars_ch}" ] && [ "${as_asking}" -eq 1 ]; then
        _ars_ch="$(as_pick_channel "${1}" latest/stable)" || as_cancel
    fi
    if [ -z "${_ars_ch}" ]; then
        [ -z "${_ars_pres}" ] || as_set_snap_field "${1}" presence "${_ars_pres}"
        return 0
    fi
    _ars_ch="$(as_track "${_ars_ch}")"
    _ars_rev="$(as_channel_field "${1}" "${_ars_ch}" 4)"
    if [ -z "${_ars_rev}" ]; then
        as_not_released "${1}" "${_ars_ch}"
        return 1
    fi
    if [ -n "${_ars_pres}" ]; then
        as_set_snap_field "${1}" presence "${_ars_pres}"
    elif [ "$(as_snap_field "${1}" presence)" = invalid ]; then
        as_set_snap_field "${1}" presence required
    fi
    as_set_snap_field "${1}" revision "${_ars_rev}"
}

# Plain mode on a terminal, with fzf and more than one saved login that
# hasn't expired, one of them with a known account (auth list --tsv
# --fetch): pick one's account, the one in use ($1) first, or type an ID
# (prompt $2). A stale account is marked "not checked"; a login with no
# known account is listed with the reason and can't be picked. Sets
# as_picked; a login other than the one in use becomes the credential the
# store lookups use (as_switch_cred). Fails, asking nothing, when there
# is nothing to pick from.
as_pick_account() {
    as_picked=''
    [ "${as_asking}" -eq 1 ] && command -v fzf >/dev/null 2>&1 || return 1
    _apa_rows="$("${IDIOT_ROOT}/cmd/auth/list" --tsv --fetch 2>/dev/null |
        awk -F '\t' -v now="$(date -u +%s)" -v cur="${1}" '
            $4 == "" || $4 > now {
                st = ($3 == "" ? "global" : ($3 == "*" ? "any store" : "store " $3))
                if ($2 == "") {
                    unknown[++u] = "?\t" $1 "\taccount unknown (" ($5 == "" ? "not looked up" : $5) ")  " st
                    next
                }
                line = $2 "\t" $1 "\t" st ($5 == "" ? "" : "  not checked")
                if ($2 == cur && first == "") first = line; else rest[++n] = line
            }
            END {
                if (first != "") print first
                for (i = 1; i <= n; i++) print rest[i]
                for (i = 1; i <= u; i++) print unknown[i]
            }')"
    [ "$(printf '%s\n' "${_apa_rows}" | grep -c .)" -ge 2 ] &&
        printf '%s\n' "${_apa_rows}" | grep -qv "^?${AS_TAB}" || return 1
    while :; do
        _apa="$(printf '%s\n' "${_apa_rows}" | pick account --print-query --delimiter="${AS_TAB}" \
            --prompt="${2}> " --header='a saved login, or type an account ID')" || :
        _apa_q="$(printf '%s\n' "${_apa}" | sed -n 1p)"
        _apa_p="$(printf '%s\n' "${_apa}" | sed -n 2p)"
        case "${_apa_p}" in
        "?${AS_TAB}"*)
            _apa_c="$(printf '%s' "${_apa_p}" | cut -f 2)"
            case "${_apa_p}" in
            *"(rejected)"*) say "${YELLOW}!${RESET} the store refused '${_apa_c}' — log in again: idiot auth add ${_apa_c}" ;;
            *) say "${YELLOW}!${RESET} the account behind '${_apa_c}' isn't known — see: idiot auth status --cred ${_apa_c}" ;;
            esac
            continue
            ;;
        esac
        break
    done
    if [ -n "${_apa_p}" ]; then
        as_picked="$(printf '%s' "${_apa_p}" | cut -f 1)"
        _apa_c="$(printf '%s' "${_apa_p}" | cut -f 2)"
        [ "${_apa_c}" = "${cred:-${IDIOT_ACTIVE_CRED:-}}" ] || as_switch_cred "${_apa_c}"
    elif [ -n "${_apa_q}" ]; then
        as_picked="${_apa_q}"
    else
        as_cancel
    fi
}

# Use saved credential $1 for the store lookups from now on (another
# login's account was picked): said on stderr, warning when it belongs to
# another store; what was looked up with the other one is looked up again.
as_switch_cred() {
    require_cred "${1}"
    cred="${1}"
    say "${DIM}The store lookups use credential '${cred}' now${RESET}"
    include stores.sh
    warn_store_mismatch "${cred}" "${UBUNTU_STORE_ID:-}"
    as_prefetch_stop
    rm -f "${work}"/info.* "${work}/prefetch.done"
    as_prefetch
}

# brand-id/account-id ($1, prompt $2), defaulting to the account behind
# the credential, and authority-id: given (--set), or another the file
# being edited holds, else following that account; never asked for.
as_account_headers() {
    _ah_acct=''
    # the file's account (edit): authority-id equal to it follows a change
    _ah_was="$(as_get "${1}" || :)"
    as_is_given "${1}" || as_has "${1}" || _ah_acct="$(as_account_id)"
    # on a terminal with several saved logins: pick one's account
    if ! as_is_given "${1}" && ! as_has "${1}" && as_pick_account "${_ah_acct}" "${2}"; then
        as_set "${1}" "${as_picked}"
    else
        as_header "${1}" "${2}" "${_ah_acct}" 1
    fi
    as_require "${1}" "no credential to take it from"
    if ! as_is_given authority-id && as_has authority-id && [ -n "${_ah_was}" ] &&
        [ "$(as_get authority-id)" = "${_ah_was}" ]; then
        as_unset authority-id
    fi
    # follows the account header (the sheet keeps it so); with no account
    # yet there is none: never an empty one
    if ! as_is_given authority-id; then
        _ah_now="$(as_get "${1}" || :)"
        [ -n "$(as_get authority-id || :)" ] || as_unset authority-id
        as_has authority-id || [ -z "${_ah_now}" ] || as_set authority-id "${_ah_now}"
    fi
}

# A timestamp header $1: now, unless given (new: unless given; edit: moved
# on to now).
as_timestamp() {
    as_is_given "${1}" || as_set "${1}" "$(as_now)"
}

# Settle whether the model is classic (as_classic 1) or Ubuntu Core (0):
# given (--classic, --set classic=…), the draft's or the template's, asked
# on a terminal for a new model, else Ubuntu Core. A classic model gets a
# distribution (an os-release ID).
as_model_kind() {
    if [ "${as_mode}" = new ] && [ -z "${as_src_type:-}" ] && ! as_is_given classic &&
        ! as_has classic && [ "${as_asking}" -eq 1 ]; then
        while :; do
            as_ask "Ubuntu Core or Classic model (core/classic)" core
            case "${answer}" in
            core) break ;;
            classic)
                as_set classic true
                break
                ;;
            *) say "${YELLOW}answer core (Ubuntu Core) or classic (Classic)${RESET}" ;;
            esac
        done
    fi
    as_classic=0
    [ "$(as_get classic || :)" != true ] || as_classic=1
    [ "${as_classic}" -eq 1 ] || return 0
    # an edit keeps a classic model without one (it lists no snaps)
    [ "${as_mode}" != edit ] || as_has distribution || as_is_given distribution || return 0
    as_header distribution "Distribution (os-release ID)" ubuntu 1
    _amk_d="$(as_get distribution)"
    case "${_amk_d}" in
    '' | *[!a-z0-9._-]*)
        as_fail distribution "'${_amk_d}' isn't an os-release ID — lowercase letters, digits, '.', '_' and '-' (e.g. ubuntu)"
        ;;
    esac
}

as_model_headers() {
    as_is_given series || as_has series || as_set series 16
    if [ -n "${arch:-}" ] && ! as_is_given architecture; then
        as_unset architecture
        as_set architecture "${arch}"
        as_mark_given architecture
    fi
    as_header model "Model name" '' 1
    as_header display-name "Display name (optional)" ''
    as_account_headers brand-id "Brand (account ID)"
    as_header architecture "Architecture" "${as_arch}" 1
    as_arch="$(as_get architecture)"
    as_model_kind
    # an edit keeps a model without a base as it is (the old format's
    # first, a classic model that lists no snaps)
    if [ "${as_mode}" != edit ] || as_has base || as_is_given base; then
        as_header base "Base" core26 1
    fi
    as_model_base_check || :
    # edit or --from: the base the source had (core16 when it had none)
    if [ -f "${work}/source.records" ]; then
        _amh_src="$(awk -F '\t' '$1 == "h" && $2 == "base" { b = $3 } END { print b }' \
            "${work}/source.records")"
        _amh_base="$(as_get base || :)"
        [ -z "${_amh_src}" ] || [ -z "${_amh_base}" ] || [ "${_amh_src}" = "${_amh_base}" ] ||
            as_rebased=1
        [ "${as_ui}" = sheet ] || as_model_rebase "${_amh_src}" "${_amh_base}"
    fi
    if as_old_base "$(as_get base || :)"; then
        if as_is_given grade; then
            as_fail grade "a $(as_get base) model has no grade (the old model format)" || :
        fi
        as_unset grade
        as_unset storage-safety
    elif [ "${as_mode}" != edit ] || as_has grade || as_is_given grade ||
        [ "${as_rebased:-0}" -eq 1 ]; then
        # an edit adds no grade the model lacked: snapd reads none as signed
        as_header grade "Grade (dangerous, signed or secured)" signed 1
    fi
    # the global store has no store header
    if [ -n "${UBUNTU_STORE_ID:-}" ] || as_has store; then
        as_header store "Store" "${UBUNTU_STORE_ID:-}"
    fi
    if [ "${as_mode}" = edit ] && ! as_is_given revision; then
        _amh_rev="$(as_get revision || printf 0)"
        case "${_amh_rev}" in
        '' | *[!0-9]*) _amh_rev=0 ;;
        esac
        # shellcheck disable=SC2034 # read by as_sheet_choices
        as_was_revision="${_amh_rev}"
        _amh_yes=y
        if [ "${as_asking}" -eq 1 ]; then
            as_ask "Raise the model's revision to $((_amh_rev + 1))? [Y/n]" ''
            _amh_yes="${answer}"
        fi
        case "${_amh_yes}" in
        n* | N*) ;;
        *)
            as_unset revision
            as_set revision "$((_amh_rev + 1))"
            ;;
        esac
    fi
    as_timestamp timestamp
}

as_system_user_headers() {
    as_header email "Email" '' 1
    as_header username "Username" '' 1
    as_header name "Name (optional)" ''
    as_account_headers brand-id "Brand (account ID)"
    as_is_given series || as_has series || as_add series 16
    if ! as_is_given models && ! as_has models && [ "${as_asking}" -eq 1 ]; then
        _ash_saved="$(as_saved_models "$(as_get brand-id)" | paste -sd ' ' - | sed 's/ /, /g')"
        [ -z "${_ash_saved}" ] || say "${DIM}Saved models for $(as_get brand-id): ${_ash_saved}${RESET}"
        as_ask "Models it is for (comma-separated; empty: any of the brand's models, for at most a year)" ''
        printf '%s\n' "${answer}" | tr ',' '\n' | sed 's/^ *//; s/ *$//; /^$/d' >"${work}/models"
        while IFS= read -r _ash_m; do as_add models "${_ash_m}"; done <"${work}/models"
    fi
    if ! as_is_given ssh-keys && ! as_has ssh-keys && [ "${as_asking}" -eq 1 ]; then
        for _ash_k in "${HOME}"/.ssh/*.pub; do
            [ -f "${_ash_k}" ] || continue
            as_ask "Include ${_ash_k##*/} ($(cut -d ' ' -f 3- "${_ash_k}"))? [Y/n]" ''
            case "${answer}" in
            n* | N*) ;;
            *) as_add ssh-keys "$(head -n 1 "${_ash_k}")" ;;
            esac
        done
    fi
    if ! as_is_given password && [ "${as_asking}" -eq 1 ]; then
        if as_has password; then
            as_ask "Set a new password? [y/N]" ''
        else
            as_ask "Set a password too? SSH keys are the usual way in [y/N]" ''
        fi
        case "${answer}" in
        y* | Y*)
            as_unset password
            as_password
            ;;
        esac
    fi
    as_su_times
    as_su_format
}

# A system-user's since (an hour ago, for a device clock a little behind)
# and until: --for's length, else the given or edited one, else 1 day
# after since. as_until_for is the length the sheet keeps until to, and
# as_until_set the until it was computed as (see as_sheet).
as_su_times() {
    as_until_for=''
    _ast_ago="$("$(helper idiot-helper)" draft time now -1h)" || exit 1
    as_given_when since now
    as_header since "Valid from" "${_ast_ago}" 1 now
    _ast_s="$(as_get since)"
    as_given_when until "${_ast_s}"
    if [ -n "${as_for:-}" ]; then
        _ast_u="$(as_when "${_ast_s}" "${as_for}")" || exit 1
        as_unset until
        as_set until "${_ast_u}"
        as_until_for="${as_for}"
    elif as_is_given until || as_has until; then
        as_header until "Valid until" '' 1 "${_ast_s}"
    else
        as_header until "Valid until" 1d 1 "${_ast_s}"
        # a length typed in plain mode doesn't matter: no sheet follows
        [ "${as_asking}" -eq 1 ] || as_until_for=1d
    fi
    as_until_set="$(as_get until || :)"
}

# --set since=/until= take what the sheet takes: a given header $1 that
# isn't an RFC 3339 time already (a date, or a length counted from $2:
# now, or since) becomes one. Dies saying what it takes.
as_given_when() {
    as_is_given "${1}" || return 0
    _agw_v="$(as_get "${1}" || :)"
    case "${_agw_v}" in
    '' | *T*:*) return 0 ;;
    esac
    _agw_t="$(as_when "${2}" "${_agw_v}" 2>"${work}/when.err")" ||
        die "--set ${1}=${_agw_v}: $(sed 's/^idiot-helper draft: //' "${work}/when.err")"
    as_unset "${1}"
    as_set "${1}" "${_agw_t}"
}

# A system-user's format follows its headers, unless given: raised to
# what they need (2 for user-presence, 1 for serials), and for a new
# draft lowered again when they go (an edit keeps a higher one the
# assertion had). Run after the prompts, after the sheet and after the
# editor, so the check never reports what this settles.
as_su_format() {
    as_is_given format && return 0
    _ash_f="$(as_get format || printf 0)"
    case "${_ash_f}" in
    '' | *[!0-9]*) return 0 ;;
    esac
    _ash_need=0
    if as_has user-presence; then
        _ash_need=2
    elif as_has serials; then
        _ash_need=1
    fi
    if [ "${_ash_f}" -lt "${_ash_need}" ] ||
        { [ "${as_mode:-new}" != edit ] && [ "${_ash_f}" -gt "${_ash_need}" ]; }; then
        as_unset format
        [ "${_ash_need}" -eq 0 ] || as_set format "${_ash_need}"
    fi
}

# After the editor: a system-user draft that still reads gets its format
# settled (as_su_format) and is written again when that changed it. One
# that doesn't read is left for the check to describe.
as_su_reformat() {
    [ "${as_type:-}" = system-user ] || return 0
    as_is_given format && return 0
    _asr_h="$(helper idiot-helper)" || exit 1
    "${_asr_h}" draft read "${work}/draft.json" >"${work}/edited.read" 2>/dev/null || return 0
    sed '/^[to]\t/d' "${work}/edited.read" >"${as_rec}"
    _asr_was="$(as_get format || :)"
    as_su_format
    [ "$(as_get format || :)" = "${_asr_was}" ] || as_draft_write system-user check
}

# A new validation set is a new sequence or a new revision of the
# store's latest sequence, never both. Settle the draft's sequence and
# revision from intent $1 (s: a new sequence, r: a new revision), asking
# the store for the draft's account and name. Sets as_vs_next (the
# sheet's choices, numbered when the store has the name; "n" when it has
# none) and as_vs_note (what was settled, to say). With no name yet:
# sequence 1 for now, and the choices without numbers.
as_vs_settle() {
    _avt_acct="$(as_get account-id || :)"
    _avt_name="$(as_get name || :)"
    as_vs_note=''
    as_unset sequence
    as_unset revision
    if [ -z "${_avt_acct}" ] || [ -z "${_avt_name}" ]; then
        as_set sequence 1
        as_vs_next="s		
r		"
        return 0
    fi
    _avt_rev=0
    if _avt_latest="$(as_latest_sequence "${_avt_acct}" "${_avt_name}")" &&
        [ -n "${_avt_latest}" ]; then
        [ "${_avt_latest}" -eq 0 ] ||
            _avt_rev="$(awk '/^$/ { exit } /^revision: / { r = $2 } END { print (r ~ /^[0-9]+$/) ? r : 0 }' "${work}/vs.latest")"
        _avt_none="the store has no ${_avt_acct}/${_avt_name}"
    else
        as_warn sequence "couldn't ask the store for the latest sequence of ${_avt_acct}/${_avt_name} — defaulting to 1"
        _avt_latest=0
        _avt_none="the store couldn't be asked"
    fi
    if [ "${_avt_latest}" -eq 0 ]; then
        as_set sequence 1
        as_vs_next="n	1	"
        as_vs_note="${_avt_name}: sequence 1 (${_avt_none})"
        return 0
    fi
    as_vs_next="s	$((_avt_latest + 1))	
r	${_avt_latest}	$((_avt_rev + 1))"
    case "${1}" in
    r)
        as_set sequence "${_avt_latest}"
        as_set revision "$((_avt_rev + 1))"
        as_vs_note="${_avt_name}: revision $((_avt_rev + 1)) of sequence ${_avt_latest} (the store has revision ${_avt_rev})"
        ;;
    *)
        as_set sequence "$((_avt_latest + 1))"
        as_vs_note="${_avt_name}: new sequence $((_avt_latest + 1)) (the store's latest is ${_avt_latest})"
        ;;
    esac
}

# Say what as_vs_settle settled, once it is final.
as_vs_say() {
    [ -z "${as_vs_note:-}" ] || say "${DIM}$(show_controls "${as_vs_note}")${RESET}"
}

# A given sequence ($1) without a revision: one more than the store's
# revision of it, when the store has that sequence.
as_vs_given_sequence() {
    _avg_acct="$(as_get account-id || :)"
    _avg_name="$(as_get name || :)"
    [ -n "${_avg_acct}" ] && [ -n "${_avg_name}" ] || return 0
    case "${1}" in
    '' | *[!0-9]*) return 0 ;;
    esac
    _avg_h="$(store_helper)" || return 0
    "${_avg_h}" assertion validation-set "account-id=${_avg_acct}" "name=${_avg_name}" "sequence=${1}" \
        >"${work}/vs.seq" 2>/dev/null || return 0
    _avg_rev="$(awk '/^$/ { exit } /^revision: / { r = $2 } END { print (r ~ /^[0-9]+$/) ? r : 0 }' "${work}/vs.seq")"
    as_unset revision
    as_set revision "$((_avg_rev + 1))"
    say "${DIM}$(show_controls "${_avg_name}: the store has sequence ${1} at revision ${_avg_rev} — writing revision $((_avg_rev + 1))")${RESET}"
}

# The store's revision of validation set $1/$2 sequence $3 (0 when it
# has none or no revision header); fails when it can't be asked.
as_store_vs_revision() {
    _asr_h="$(store_helper)" || return 1
    _asr_rc=0
    "${_asr_h}" assertion validation-set "account-id=${1}" "name=${2}" "sequence=${3}" \
        >"${work}/vs.seq" 2>/dev/null || _asr_rc=$?
    case "${_asr_rc}" in
    0) awk '/^$/ { exit } /^revision: / { r = $2 } END { print r + 0 }' "${work}/vs.seq" ;;
    4) printf '0' ;;
    *) return 1 ;;
    esac
}

as_vs_headers() {
    as_is_given series || as_has series || as_set series 16
    as_account_headers account-id "Account ID"
    as_header name "Name" '' 1
    _avh_acct="$(as_get account-id || :)"
    _avh_name="$(as_get name || :)"
    if [ "${as_mode}" = new ] && ! as_is_given sequence; then
        as_vs_intent="${as_vs_intent:-s}"
        as_vs_settle "${as_vs_intent}"
        # on a terminal, when the store has the name: which of the two
        case "${as_asking}:${as_vs_next}" in
        1:s*)
            _avh_s="$(printf '%s\n' "${as_vs_next}" | awk -F '\t' '$1 == "s" { print $2 }')"
            _avh_r="$(printf '%s\n' "${as_vs_next}" | awk -F '\t' '$1 == "r" { print "revision " $3 " of sequence " $2 }')"
            if [ -n "${_avh_s}" ]; then
                as_ask "New sequence ${_avh_s} [s], or new ${_avh_r} [r]?" s
                case "${answer}" in
                r* | R*)
                    as_vs_intent=r
                    as_vs_settle r
                    ;;
                esac
            fi
            ;;
        esac
        # the sheet may change it yet (as_sheet_derive, then as_sheet)
        [ "${as_ui}" = sheet ] || as_vs_say
    elif [ "${as_mode}" = new ] && ! as_is_given revision; then
        as_vs_given_sequence "$(as_get sequence || :)"
    elif [ "${as_mode}" = edit ] && ! as_is_given sequence && ! as_is_given revision; then
        _avh_seq="$(as_get sequence || printf 1)"
        _avh_rev="$(as_get revision || printf 0)"
        # the draft's own text, used in arithmetic below: numbers only
        case "${_avh_seq}" in
        '' | *[!0-9]*) _avh_seq=1 ;;
        esac
        case "${_avh_rev}" in
        '' | *[!0-9]*) _avh_rev=0 ;;
        esac
        _avh_store="$(as_store_vs_revision "${_avh_acct}" "${_avh_name}" "${_avh_seq}")" || _avh_store=0
        [ "${_avh_store}" -le "${_avh_rev}" ] 2>/dev/null || _avh_rev="${_avh_store}"
        _avh_latest="$(as_latest_sequence "${_avh_acct}" "${_avh_name}")" || _avh_latest=0
        [ "${_avh_latest}" -ge "${_avh_seq}" ] 2>/dev/null || _avh_latest="${_avh_seq}"
        # the sheet offers both (as_sheet_choices)
        as_vs_next="r	${_avh_seq}	$((_avh_rev + 1))
s	$((_avh_latest + 1))	"
        _avh_pick=r
        if [ "${as_asking}" -eq 1 ]; then
            as_ask "New revision $((_avh_rev + 1)) of sequence ${_avh_seq} [r], or new sequence $((_avh_latest + 1)) [s]?" r
            _avh_pick="${answer}"
        fi
        case "${_avh_pick}" in
        s* | S*)
            as_unset sequence
            as_set sequence "$((_avh_latest + 1))"
            as_unset revision
            ;;
        *)
            as_unset revision
            as_set revision "$((_avh_rev + 1))"
            ;;
        esac
    fi
    as_timestamp timestamp
}

# The default file name for draft $1: <model>.json, <username>.json or
# <name>-<sequence>.json.
as_default_name() {
    "$(helper idiot-helper)" draft read "${1}" | awk -F '\t' '
        $1 == "t" { t = $2 }
        $1 == "h" { h[$2] = $3 }
        END {
            if (t == "model") print h["model"] ".json"
            else if (t == "system-user") print h["username"] ".json"
            else if (t == "confdb-schema") print h["name"] ".json"
            else if (t == "confdb-control") print h["serial"] "-control.json"
            else print h["name"] "-" h["sequence"] ".json"
        }'
}

# ---- confdb controls ---------------------------------------------------------

# The groups JSON of --delegate <operator>=<view>[,<view>…][:<auth>[,…]]
# $1 (authentication operator-key by default), or die naming the form.
as_delegate_group() {
    _adg_op="${1%%=*}"
    _adg_rest="${1#*=}"
    case "${1}" in
    *=*) ;;
    *) die "--delegate takes <operator>=<view>[,<view>…][:<auth>[,…]], not '${1}'" ;;
    esac
    _adg_views="${_adg_rest%%:*}"
    _adg_auth=operator-key
    case "${_adg_rest}" in
    *:*) _adg_auth="${_adg_rest#*:}" ;;
    esac
    [ -n "${_adg_op}" ] && [ -n "${_adg_views}" ] && [ -n "${_adg_auth}" ] ||
        die "--delegate takes <operator>=<view>[,<view>…][:<auth>[,…]], not '${1}'"
    # account IDs, names and methods: nothing JSON would need to escape
    case "${_adg_op}${_adg_views}${_adg_auth}" in
    *[!A-Za-z0-9/,._-]*) die "--delegate: '${1}' holds characters no operator, view or authentication has" ;;
    esac
    _adg_q() { printf '%s' "${1}" | awk -F , '{ for (i = 1; i <= NF; i++) printf "%s\"%s\"", (i > 1 ? "," : ""), $i }'; }
    printf '{"operators":[%s],"views":[%s],"authentications":[%s]}' \
        "$(_adg_q "${_adg_op}")" "$(_adg_q "${_adg_views}")" "$(_adg_q "${_adg_auth}")"
}

# Add the groups of the --delegate options $1 (one per line) to the
# records' groups.
as_control_delegates() {
    [ -n "${1}" ] || return 0
    _acd="$(awk -F '\t' '$1 == "x" && $2 == "groups" { print $3; exit }' "${as_rec}")"
    [ -n "${_acd}" ] || _acd='[]'
    _acd_new=''
    while IFS= read -r _acd_d; do
        [ -n "${_acd_d}" ] || continue
        _acd_new="${_acd_new:+${_acd_new},}$(as_delegate_group "${_acd_d}")" || exit 1
    done <<EOF
${1}
EOF
    case "${_acd}" in
    '[]') _acd="[${_acd_new}]" ;;
    *) _acd="${_acd%]},${_acd_new}]" ;;
    esac
    as_unset groups
    as_put x groups "${_acd}"
}

# Start a confdb-control from VM $1: its device and current delegations,
# as idiot vm control <vm> --json gives them.
as_control_from_vm() {
    _acv_h="$(helper idiot-helper)" || exit 1
    "${IDIOT_ROOT}/cmd/vm" control --name "${1}" --json >"${work}/vm-control.json" ||
        exit 1
    "${_acv_h}" draft read "${work}/vm-control.json" >"${work}/vm-control.read" ||
        die "can't read VM ${1}'s confdb-control"
    # the device's own revision and time are not the draft's
    awk -F '\t' '!($1 == "t" || $1 == "o") && !($1 == "h" && ($2 == "revision" || $2 == "timestamp"))' \
        "${work}/vm-control.read" >>"${as_rec}"
    say "${DIM}Starting from VM ${1}'s device and delegations${RESET}"
}

# A confdb-control's headers: the device it is for.
as_control_headers() {
    as_header brand-id "Brand (account ID)" '' 1
    as_header model "Model" '' 1
    as_header serial "Serial" '' 1
}

# ---- confdb schemas ----------------------------------------------------------

# A confdb schema's example parts, for a new one with none given: one view
# and the storage it maps to.
AS_CONFDB_EXAMPLE='{
  "views": {
    "wifi-setup": {
      "summary": "Set up the Wi-Fi network",
      "rules": [
        {"request": "ssid", "storage": "wifi.ssid", "access": "read-write"},
        {"request": "password", "storage": "wifi.psk", "access": "write"}
      ]
    }
  },
  "storage": {
    "schema": {
      "wifi": {
        "schema": {
          "ssid": "string",
          "psk": "string"
        }
      }
    }
  }
}'

# Read the JSON object in file $1 (the confdb parts: views and/or
# storage, or $2 alone when $1 holds just that part) into x records,
# replacing the ones there. Fails, saying why on stderr, on bad JSON.
as_confdb_read() {
    _acr_h="$(helper idiot-helper)" || exit 1
    if [ -n "${2:-}" ]; then
        {
            printf '{"type": "confdb-schema", "%s": ' "${2}"
            cat "${1}"
            printf '}\n'
        } >"${work}/confdb.in"
    else
        # the object's first { opens it: put the type in after it
        awk '!done && sub(/\{/, "{\"type\": \"confdb-schema\", ") { done = 1 } { print }' \
            "${1}" >"${work}/confdb.in"
    fi
    "${_acr_h}" draft read "${work}/confdb.in" >"${work}/confdb.read" 2>"${work}/confdb.err" || {
        say "${RED}${1}:${RESET} $(sed 's/^idiot-helper draft: //' "${work}/confdb.err")"
        return 1
    }
    for _acr_p in views storage; do
        grep -q "^x${AS_TAB}${_acr_p}${AS_TAB}" "${work}/confdb.read" || continue
        as_unset "${_acr_p}"
        grep "^x${AS_TAB}${_acr_p}${AS_TAB}" "${work}/confdb.read" >>"${as_rec}"
    done
    if [ -n "${2:-}" ] && ! grep -q "^x${AS_TAB}${2}${AS_TAB}" "${work}/confdb.read"; then
        say "${RED}${1}:${RESET} ${2} must be a JSON object"
        return 1
    fi
}

# The confdb schema's headers: the account (as a validation set's), the
# name, a summary; an edit offers the next revision.
as_confdb_headers() {
    as_account_headers account-id "Account ID"
    as_header name "Name" '' 1
    as_header summary "Summary (optional)" ''
    if [ "${as_mode}" = edit ] && ! as_is_given revision; then
        _ach_rev="$(as_get revision || printf 0)"
        case "${_ach_rev}" in
        '' | *[!0-9]*) _ach_rev=0 ;;
        esac
        # shellcheck disable=SC2034 # read by as_sheet_choices
        as_was_revision="${_ach_rev}"
        _ach_yes=y
        if [ "${as_asking}" -eq 1 ]; then
            as_ask "Raise the confdb schema's revision to $((_ach_rev + 1))? [Y/n]" ''
            _ach_yes="${answer}"
        fi
        case "${_ach_yes}" in
        n* | N*) ;;
        *)
            as_unset revision
            as_set revision "$((_ach_rev + 1))"
            ;;
        esac
    fi
    as_timestamp timestamp
}

# The confdb schema's views and storage: from --views $1 and --storage $2
# (files), else what the records hold (a template, the file edited); a new
# one missing either opens in the editor in plain mode, starts from the
# example in the sheet, and fails without a terminal (or with --no-edit).
as_confdb_parts() {
    [ -z "${1}" ] || as_confdb_read "${1}" views || die "--views: can't use ${1}"
    [ -z "${2}" ] || as_confdb_read "${2}" storage || die "--storage: can't use ${2}"
    as_has views && as_has storage && return 0
    if [ "${as_ui}" = sheet ]; then
        # the example fills in the missing part; what is there stays
        awk -F '\t' '$1 == "x" && ($2 == "views" || $2 == "storage")' "${as_rec}" >"${work}/confdb.keep"
        printf '%s\n' "${AS_CONFDB_EXAMPLE}" >"${work}/confdb.example"
        as_confdb_read "${work}/confdb.example" >/dev/null || :
        while IFS="${AS_TAB}" read -r _ _acp_p _; do
            as_unset "${_acp_p}"
        done <"${work}/confdb.keep"
        cat "${work}/confdb.keep" >>"${as_rec}"
        return 0
    fi
    if [ "${as_asking}" -eq 0 ] || [ "${no_edit:-0}" -eq 1 ]; then
        as_has views || die "a confdb schema needs its views — pass --views <file> (a JSON object of views)"
        die "a confdb schema needs its storage — pass --storage <file> (a JSON object with a \"schema\")"
    fi
    _acp_f="${work}/confdb.json"
    printf '%s\n' "${AS_CONFDB_EXAMPLE}" >"${_acp_f}"
    _acp_ed="$(as_editor)"
    say "Opening the views and storage in ${_acp_ed}"
    while :; do
        # shellcheck disable=SC2016 # $1 is the editor's shell's
        sh -c "${_acp_ed}"' "$1"' sh "${_acp_f}" </dev/tty >/dev/tty ||
            say "${YELLOW}!${RESET} the editor exited with an error"
        as_confdb_read "${_acp_f}" && as_has views && as_has storage && return 0
        as_has views || say "${RED}views are missing${RESET}"
        as_ask "Edit the views and storage again? [Y/n]" ''
        case "${answer}" in
        n* | N*) die "nothing written" ;;
        esac
    done
}

# Fetch assertion $1 (model or validation-set) by key $2 from the active
# store, as idiot assertion fetch does (the active or --cred credential),
# into ${work}/source. Exits with its message when the store doesn't
# serve it.
as_source_fetch() {
    case "${1}" in
    model | validation-set) set -- "${1}" "${2}" ;;
    confdb-schema)
        case "${2}" in
        */*) ;;
        *) die "a confdb schema is fetched as <account-id>/<name>, not ${2}" ;;
        esac
        set -- "${1}" "account-id=${2%%/*}" "name=${2#*/}"
        ;;
    *) die "only models, validation sets and confdb schemas can be fetched from the store, not ${1}" ;;
    esac
    _asf_rc=0
    "${IDIOT_ROOT}/cmd/assertion/fetch" --raw ${cred:+--cred "${cred}"} "$@" \
        >"${work}/source" || _asf_rc=$?
    [ "${_asf_rc}" -eq 0 ] || exit "${_asf_rc}"
    as_src_from="the store"
}

# Copy source $1 (a file, or - for stdin) to ${work}/source.
as_source_file() {
    if [ "${1}" = - ]; then
        cat >"${work}/source" || die "can't read stdin"
        as_src_from=stdin
    else
        [ -f "${1}" ] || die "file not found: ${1}"
        cp -- "${1}" "${work}/source" || die "can't read ${1}"
        as_src_from="${1}"
    fi
}

# Read ${work}/source (a draft or a signed assertion) into records in
# ${work}/source.records (without the t and o records). Sets as_src_kind
# (signed or draft), as_src_type, as_src_keys and as_src_rev.
as_source_read() {
    _asr_h="$(helper idiot-helper)" || exit 1
    "${_asr_h}" draft read "${work}/source" >"${work}/source.read" 2>"${work}/source.err" ||
        die "${as_src_from}: $(sed 's/^idiot-helper draft: //' "${work}/source.err")"
    as_src_type="$(sed -n '1s/^t\t//p' "${work}/source.read")"
    _asr_o="$(sed -n '2s/^o\t//p' "${work}/source.read")"
    as_src_kind="$(printf '%s' "${_asr_o}" | cut -f 1)"
    as_src_keys="$(printf '%s' "${_asr_o}" | cut -f 3)"
    as_src_rev="$(printf '%s' "${_asr_o}" | cut -f 4)"
    sed '/^[to]\t/d' "${work}/source.read" >"${work}/source.records"
    [ "${as_src_type}" != model ] || as_from_old_records "${work}/source.records"
}

# Say on stderr which assertion the draft starts from.
as_source_say() {
    say "${DIM}Starting from $(show_controls "${as_src_type} ${as_src_keys} revision ${as_src_rev}") (${as_src_kind}, from ${as_src_from})${RESET}"
}

# Forget what makes a template some other assertion (new --from): its
# identity, revision and times, which new then asks for or defaults.
as_template_strip() {
    case "${1}" in
    model) _ats='authority-id brand-id model display-name revision timestamp' ;;
    validation-set) _ats='authority-id account-id name sequence revision timestamp' ;;
    system-user) _ats='authority-id brand-id username email name password since until revision timestamp' ;;
    confdb-schema) _ats='authority-id account-id name revision timestamp' ;;
    confdb-control) _ats='brand-id model serial revision' ;;
    esac
    for _ats_h in ${_ats}; do as_unset "${_ats_h}"; done
}

# ---- the draft sheet --------------------------------------------------------

# Use the draft sheet when stdin and stderr are a terminal it fits, unless
# no_edit is 1 or IDIOT_UI is plain.
as_choose_ui() {
    [ "${as_tty}" -eq 1 ] && [ "${no_edit:-0}" -eq 0 ] && [ "${IDIOT_UI:-}" != plain ] ||
        return 0
    _acu_h="$(helper idiot-helper)" || exit 1
    "${_acu_h}" ui check-size 2>/dev/null || return 0
    as_use_sheet
}

# The headers given on the command line, comma-separated.
as_given_list() {
    printf '%s' "${as_given}" | tr -s ' ' '\n' | sed '/^$/d' | paste -sd , -
}

# The headers read from the file being edited, comma-separated.
as_kept_list() {
    [ "${as_mode}" = edit ] && [ -f "${work}/source.records" ] || return 0
    awk -F '\t' '$1 == "h" || $1 == "l" || $1 == "x" { print $2 }' "${work}/source.records" |
        sort -u | paste -sd , -
}

# The fixed choices the sheet offers, as files in ${work}/choices (and
# cred, the credential in use, for the account menu).
as_sheet_choices() {
    _asc="${work}/choices"
    mkdir -p "${_asc}"
    printf '%s\n' "${cred:-${IDIOT_ACTIVE_CRED:-}}" >"${_asc}/cred"
    # whose each account is: "account<TAB>username<TAB>credential" from the
    # saved credentials' cached account status (stale too: it only names)
    : >"${_asc}/names"
    for _asc_f in "${IDIOT_AUTH_DIR}"/*; do
        [ -f "${_asc_f}" ] || continue
        _asc_w="$(whoami_cache_path "${_asc_f##*/}")"
        [ -f "${_asc_w}" ] || continue
        _asc_id="$(sed -n 's/^id: //p' "${_asc_w}" | head -n 1)"
        [ -n "${_asc_id}" ] || continue
        printf '%s\t%s\t%s\n' "${_asc_id}" "$(sed -n 's/^username: //p' "${_asc_w}" | head -n 1)" \
            "${_asc_f##*/}" >>"${_asc}/names"
    done
    case "${as_type}" in
    system-user)
        as_saved_models "$(as_get brand-id || :)" >"${_asc}/models"
        : >"${_asc}/ssh-keys"
        for _asc_k in "${HOME}"/.ssh/*.pub; do
            [ -f "${_asc_k}" ] || continue
            printf '%s\t%s\t%s\n' "${_asc_k##*/}" "$(head -n 1 "${_asc_k}" | cut -d ' ' -f 3-)" \
                "$(head -n 1 "${_asc_k}")" >>"${_asc}/ssh-keys"
        done
        ;;
    model)
        [ -z "${as_was_revision:-}" ] || printf 'revision\t%s\n' "${as_was_revision}" >"${_asc}/was"
        # the saved stores, for the store row: "id<TAB>name"
        : >"${_asc}/stores"
        for _asc_f in "${IDIOT_STORES_DIR:-${IDIOT_DATA_HOME}/stores}"/*; do
            [ -f "${_asc_f}" ] || continue
            _asc_id="$(head -n 1 "${_asc_f}")"
            [ -n "${_asc_id}" ] || continue
            printf '%s\t%s\n' "${_asc_id}" "${_asc_f##*/}" >>"${_asc}/stores"
        done
        ;;
    validation-set)
        [ -z "${as_vs_next:-}" ] || printf '%s\n' "${as_vs_next}" >"${_asc}/next"
        ;;
    confdb-schema)
        [ -z "${as_was_revision:-}" ] || printf 'revision\t%s\n' "${as_was_revision}" >"${_asc}/was"
        ;;
    esac
}

# What the sheet's base menu proposes, in ${work}/choices/essentials: for
# each kind (core, classic) and each base it may have, as_essentials'
# lines for ${as_arch} as "kind<TAB>base<TAB>role<TAB>name<TAB>channel"
# (name and channel empty: asked for). Written again before each sheet
# (the architecture may have changed).
as_sheet_essentials() {
    _ase_was="${as_classic:-0}"
    for _ase_k in core classic; do
        as_classic=0
        [ "${_ase_k}" = core ] || as_classic=1
        for _ase_b in ${AS_BASES}; do
            [ "${as_classic}" -eq 0 ] || ! as_old_base "${_ase_b}" || continue
            as_essentials "${_ase_b}" | while read -r _ase_r _ase_n _ase_c; do
                printf '%s\t%s\t%s\t%s\t%s\n' "${_ase_k}" "${_ase_b}" "${_ase_r}" "${_ase_n}" "${_ase_c}"
            done
        done
    done >"${work}/choices/essentials"
    as_classic="${_ase_was}"
}

# The sheet picked another saved login's account (a cred= result line):
# that credential looks the snaps up from now on, all of them again, as it
# sees the store. Said on stderr, with a warning when it belongs to another
# store than the active one.
as_sheet_switch() {
    _ass="$(sed -n 's/^cred=//p' "${work}/result")"
    [ -n "${_ass}" ] || return 0
    require_cred "${_ass}"
    cred="${_ass}"
    say "${DIM}The store lookups use credential '${cred}' now${RESET}"
    include stores.sh
    warn_store_mismatch "${cred}" "${UBUNTU_STORE_ID:-}"
    # the answers so far were the other credential's; the snaps are
    # looked up one by one when writing
    as_prefetch_stop
    : >"${work}/prefetch.list"
    rm -f "${work}"/info.*
    printf '%s\n' "${cred}" >"${work}/choices/cred"
    as_snap_names | while IFS= read -r _ass_n; do
        grep -q "^snap${AS_TAB}${_ass_n}${AS_TAB}" "${work}/result" && continue
        _ass_c=''
        [ "${as_type}" != model ] || _ass_c="$(as_snap_field "${_ass_n}" default-channel)"
        printf 'snap\t%s\t%s\tchanged\n' "${_ass_n}" "${_ass_c}"
    done >"${work}/result.more"
    cat "${work}/result.more" >>"${work}/result"
}

# Look up in the store what the sheet left to look up (its result file's
# snap lines); a snap whose lookup fails stays waiting (${work}/pending).
as_sheet_fill() {
    grep "^snap${AS_TAB}" "${work}/result" >"${work}/fill" || :
    while IFS="${AS_TAB}" read -r _ _asf_n _asf_c _asf_k; do
        _asf_rc=0
        # the proposed console-conf, optional: left out if the store hasn't
        # got it for the architecture in that channel
        if [ "${_asf_n}" = "${as_extra_name:-}" ] && [ "${as_type}" = model ]; then
            _asf_x=0
            as_lookup "${_asf_n}" || _asf_x=$?
            if [ "${_asf_x}" -eq 0 ] && [ -z "$(as_channel_field "${_asf_n}" "$(as_track "${_asf_c:-latest/stable}")" 2)" ]; then
                _asf_x=6
            fi
            if [ "${_asf_x}" -ne 0 ] && [ "${_asf_x}" -ne 5 ]; then
                as_drop_snap "${_asf_n}"
                as_warn "snaps[${_asf_n}]" "${_asf_n}: no ${as_arch} revision in ${_asf_c:-latest/stable} — left out of the model (it is optional)"
                as_extra_name=''
                continue
            fi
        fi
        # the presence the sheet left (p), kept through the lookup; an
        # invalid one is the invalid "channel"
        _asf_p="$(as_snap_field "${_asf_n}" presence)"
        [ "${_asf_p}" != invalid ] || {
            _asf_c=invalid
            _asf_p=''
        }
        # what the sheet gave the snap beyond the store's fields (modes,
        # components) is kept through a lookup that writes it afresh
        awk -F '\t' -v n="${_asf_n}" '$1 == "x" && index($2, "snaps[" n "].") == 1' \
            "${as_rec}" >"${work}/fill.x"
        if [ "${_asf_k}" = changed ]; then
            as_refresh_snap "${_asf_n}" "${_asf_c}" "${_asf_p}" || _asf_rc=1
        elif [ "${as_type}" = model ]; then
            as_model_snap "${_asf_n}" "${_asf_c}" "$(as_snap_field "${_asf_n}" type)" "${_asf_p}" || _asf_rc=1
        else
            as_vs_snap "${_asf_n}" "${_asf_c}" "${_asf_p}" || _asf_rc=1
        fi
        if [ -s "${work}/fill.x" ] && as_snap_names | grep -qx -- "${_asf_n}" &&
            ! awk -F '\t' -v n="${_asf_n}" '$1 == "x" && index($2, "snaps[" n "].") == 1 { f = 1 } END { exit !f }' "${as_rec}"; then
            cat "${work}/fill.x" >>"${as_rec}"
        fi
        [ "${_asf_rc}" -eq 0 ] || printf '%s\t%s\n' "${_asf_n}" "${_asf_c}" >>"${work}/pending"
    done <"${work}/fill"
}

# What depends on other headers, again after the sheet: the model's kind,
# architecture and essential snaps (a changed base's snap is replaced), a
# system-user's format, a new validation set's sequence; the timestamp.
as_sheet_derive() {
    case "${as_type}" in
    model)
        as_arch="$(as_get architecture || printf '%s' "${as_arch}")"
        as_model_kind
        _asd_base="$(as_get base || :)"
        if [ -n "${as_sheet_base:-}" ] && [ "${_asd_base}" != "${as_sheet_base}" ] &&
            as_snap_names | grep -qx -- "${as_sheet_base}"; then
            as_drop_snap "${as_sheet_base}"
        fi
        [ "${_asd_base}" = "${as_sheet_base:-}" ] || as_rebased=1
        as_sheet_base="${_asd_base}"
        as_model_base_check || :
        # back from the old format (the sheet brings it back itself); an
        # edit that kept its base gains no grade
        if [ "${as_mode}" != edit ] || [ "${as_rebased:-0}" -eq 1 ]; then
            as_old_base "${_asd_base}" || [ -z "${_asd_base}" ] || as_has grade || as_set grade signed
        fi
        as_model_essentials
        ;;
    system-user) as_su_format ;;
    validation-set)
        if [ "${as_mode}" = new ] && ! as_is_given sequence; then
            # the sheet's choice (next=s|r), for the account and name it
            # left; its choices again, should it open once more
            _asd_next="$(sed -n 's/^next=//p' "${work}/result" 2>/dev/null | head -n 1)"
            case "${_asd_next}" in
            r | s) as_vs_intent="${_asd_next}" ;;
            esac
            as_vs_settle "${as_vs_intent:-s}"
            printf '%s\n' "${as_vs_next}" >"${work}/choices/next"
        fi
        ;;
    esac
    case "${as_type}" in
    model | validation-set | confdb-schema)
        if ! as_is_given timestamp; then
            as_unset timestamp
            as_set timestamp "$(as_now)"
        fi
        ;;
    esac
}

# Say the warnings the store gave (collected while the sheet was open).
as_sheet_warnings() {
    while IFS="${AS_TAB}" read -r _asw_l _ _asw_m; do
        [ "${_asw_l}" != warning ] || say "${YELLOW}!${RESET} ${_asw_m}"
    done <"${work}/store.tsv"
}

# Write ${work}/channels, the sheet's channel menu command (--arch <a>
# <snap>): the rows store channels --tsv would print, from the answer the
# writer already has for that snap (the prefetch's), else from store
# channels itself.
as_channels_script() {
    # shellcheck disable=SC2016 # the script's own expansions
    {
        printf '#!/bin/sh\n'
        printf 'IDIOT_ROOT=%s\n' "$(shell_quote "${IDIOT_ROOT}")"
        printf 'export IDIOT_ROOT\n'
        printf '. "${IDIOT_ROOT}/share/common.sh"\n'
        printf 'include stores.sh\n'
        printf 'a=\n'
        printf '[ "${1:-}" != --arch ] || a="${2:-}"\n'
        printf 'eval "s=\\${$#}"\n'
        printf 'f=%s/info."${s}"\n' "$(shell_quote "${work}")"
        printf 'case "${s}" in */* | .* | "") f= ;; esac\n'
        printf 'if [ -n "${f}" ] && [ -s "${f}" ]; then\n'
        printf '    rows="$(info_channel_rows "${a}" <"${f}")"\n'
        printf '    [ -n "${rows}" ] || die "${s} has no revision${a:+ for ${a}} in any open channel"\n'
        printf '    printf "%%s\\n" "${rows}"\n'
        printf '    exit 0\n'
        printf 'fi\n'
        printf 'exec %s --tsv%s "$@"\n' "$(shell_quote "${IDIOT_ROOT}/cmd/store/channels")" \
            "${cred:+ --cred $(shell_quote "${cred}")}"
    } >"${work}/channels"
}

# The draft sheet (as_ui=sheet), once the header and snap functions have
# filled in what they can: open it on the draft, take back what it
# returns, look up what changed, derive, and open it again while the store
# or the check finds an error. Then the password, if it is to be set, and
# ${work}/draft.json as as_build leaves it.
as_sheet() {
    # from here on, the snaps the writer proposes are looked up at once
    as_defer=0
    _as_h="$(helper idiot-helper)" || exit 1
    as_sheet_choices
    as_sheet_base="$(as_get base || :)"
    # shellcheck disable=SC2016 # the cred's quoting is shell_quote's
    _as_snaps="$(shell_quote "${IDIOT_ROOT}/cmd/store/snaps") --tsv${cred:+ --cred $(shell_quote "${cred}")}"
    as_channels_script
    _as_channels="sh $(shell_quote "${work}/channels")"
    _as_kept="$(as_kept_list)"
    _as_accounts="$(shell_quote "${IDIOT_ROOT}/cmd/auth/list") --tsv --fetch"
    while :; do
        [ "${as_type}" != model ] || as_sheet_essentials
        as_draft_write "${as_type}"
        _as_rc=0
        "${_as_h}" ui draft "${work}/draft.json" --type "${as_type}" --mode "${as_mode}" \
            --arch "${as_arch}" --choices "${work}/choices" \
            --given "$(as_given_list)" --kept "${_as_kept}" \
            --problems "${work}/store.tsv" --pending "${work}/pending" \
            --snaps-cmd "${_as_snaps}" --channels-cmd "${_as_channels}" \
            --accounts-cmd "${_as_accounts}" ${as_until_for:+--until-for "${as_until_for}"} \
            --result "${work}/result" >"${work}/sheet.json" 2>"${work}/sheet.err" || _as_rc=$?
        case "${_as_rc}" in
        0) ;;
        1) as_cancel ;;
        3)
            _as_why="$(sed -n 's/^idiot-helper ui: //p' "${work}/sheet.err" | head -n 1)"
            die "the draft sheet ${_as_why:-needs a terminal it can use} — IDIOT_UI=plain asks line by line"
            ;;
        *)
            cat "${work}/sheet.err" >&2
            exit "${_as_rc}"
            ;;
        esac
        # s: sign after writing (kept if the sheet opens again)
        ! grep -qx 'sign=1' "${work}/result" || as_sign=1
        "${_as_h}" draft read "${work}/sheet.json" >"${work}/sheet.read" 2>"${work}/write.err" ||
            die "$(sed 's/^idiot-helper draft: //' "${work}/write.err")"
        sed '/^[to]\t/d' "${work}/sheet.read" >"${as_rec}"
        # until kept to a length only while the sheet left it as computed
        [ "$(as_get until || :)" = "${as_until_set:-}" ] || as_until_for=''
        [ "${as_type}" != model ] || as_from_old_records "${as_rec}"
        : >"${work}/store.tsv"
        : >"${work}/pending"
        as_sheet_switch
        as_sheet_fill
        as_sheet_derive
        as_draft_write "${as_type}" check
        if ! grep -q '^error' "${work}/store.tsv" &&
            "${_as_h}" draft check "${work}/draft.json" >/dev/null 2>&1; then
            break
        fi
    done
    case "$(sed -n 's/^password=//p' "${work}/result")" in
    ask)
        as_unset password
        as_password
        ;;
    none) as_unset password ;;
    esac
    as_sheet_warnings
    [ "${as_type}" != validation-set ] || [ "${as_mode}" != new ] || as_vs_say
    as_draft_write "${as_type}"
    as_check "${work}/draft.json" || die "the draft has errors — nothing written"
}
