# shellcheck shell=sh
# share/stores.sh - store configuration helpers
# Source this file; do not execute directly.

IDIOT_STORES_DIR="${IDIOT_STORES_DIR:-${IDIOT_DATA_HOME}/stores}"

# Die unless $1 is a valid store name and a store of that name exists.
# Every reader of a saved name comes through here, so a name like
# ../auth/x never reaches a path.
require_store() {
    validate_store_name "${1}"
    [ -f "${IDIOT_STORES_DIR}/${1}" ] || die "store '${1}' not found"
}

# Die if a store named $1 already exists.
require_no_store() {
    [ -f "${IDIOT_STORES_DIR}/${1}" ] && die "store '${1}' already exists — use 'idiot store remove ${1}' first"
}

# Die unless $1 is a valid store name: letters, digits, '-' and '_'.
validate_store_name() {
    case "${1}" in
    '' | *[!A-Za-z0-9_-]*)
        die "invalid store name '${1}': use only letters, digits, hyphens, underscores"
        ;;
    esac
}

# Print the channel rows of idiot-store info's lines on stdin, as store
# channels --tsv prints them (channel, arch, revision, version, released),
# only architecture $1's when it isn't empty.
info_channel_rows() {
    awk -F '\t' -v only="${1:-}" \
        '$1 == "channel" && (only == "" || $3 == only) { print $2 "\t" $3 "\t" $4 "\t" $5 "\t" $6 }'
}

# Print channel $1 as snapd reads it: a risk first is in latest
# (beta -> latest/beta, edge/fix -> latest/edge/fix), a bare track is its
# stable risk (2.0 -> 2.0/stable), anything else as given. Keep in step
# with normalise_channel in tools/idiot-store/src/store/query.rs.
store_channel() {
    case "${1%%/*}" in
    stable | candidate | beta | edge) printf 'latest/%s' "${1}" ;;
    *)
        case "${1}" in
        */*) printf '%s' "${1}" ;;
        *) printf '%s/stable' "${1}" ;;
        esac
        ;;
    esac
}

# Save store ID $2 as store $1: a valid, unused name, or die. Used by
# store add and store import, so both follow the same rules.
store_save() {
    validate_store_name "${1}"
    mkdir -p "${IDIOT_STORES_DIR}"
    require_no_store "${1}"
    printf '%s' "${2}" >"${IDIOT_STORES_DIR}/${1}"
}

# Print a store name made from display name $1: lowercased, each run of
# characters other than a-z and 0-9 replaced by '-', no '-' at either end.
# Empty when nothing is left (the caller falls back).
store_default_name() {
    printf '%s' "${1}" | tr '[:upper:]' '[:lower:]' | sed 's/[^a-z0-9][^a-z0-9]*/-/g; s/^-//; s/-$//'
}

# Print the ID of saved store $1; die if it doesn't exist.
# Use as `id="$(store_id "${name}")" || exit 1`.
store_id() {
    require_store "${1}"
    cat "${IDIOT_STORES_DIR}/${1}"
}

# Print the name of the saved store whose ID is $1; fail if none matches.
store_name_for_id() {
    [ -n "${1}" ] && [ -d "${IDIOT_STORES_DIR}" ] || return 1
    for _snfi in "${IDIOT_STORES_DIR}"/*; do
        [ -f "${_snfi}" ] || continue
        if [ "$(cat "${_snfi}")" = "${1}" ]; then
            printf '%s' "${_snfi##*/}"
            return 0
        fi
    done
    return 1
}

# Print store ID $1 for messages: the saved store's name where one matches,
# else the ID; "the global store" when $1 is empty.
store_label() {
    if [ -z "${1}" ]; then
        printf 'the global store'
    elif _sl="$(store_name_for_id "${1}")"; then
        printf "store '%s%s%s'" "${BOLD}" "${_sl}" "${RESET}"
    else
        printf 'store %s' "${1}"
    fi
}

# Queue the export that activates saved store $1; die if it doesn't exist.
emit_store_use() {
    _esu="$(store_id "${1}")" || exit 1
    emit_export UBUNTU_STORE_ID "${_esu}"
    emit_export IDIOT_ACTIVE_STORE "${1}"
    unset _esu
}

# Queue the unset that returns to the global store.
emit_store_unset() {
    emit_unset UBUNTU_STORE_ID
    emit_unset IDIOT_ACTIVE_STORE
}

# Whether the account can make admin calls on store ID $1 (the member list,
# the full snap list): prints "ok", "role" (not an admin there) or
# "permission" (an admin, but the credential lacks store_admin, checked
# offline). $2 is idiot-store account's output when the caller already has
# it, else it is fetched. Uses query_file (query_cred). Dies when the
# account isn't a member of the store. Needs creds.sh.
# Use as `why="$(store_admin_check "${id}")" || exit $?`.
store_admin_check() {
    _sac_h="$(store_helper)" || exit 1
    _sac_a="${2:-}"
    [ -n "${_sac_a}" ] ||
        _sac_a="$("${_sac_h}" account ${query_file:+--file "${query_file}"})" || exit $?
    # store <id> <display name> <roles>
    _sac_l="$(printf '%s\n' "${_sac_a}" | awk -F '\t' -v id="${1}" '$1 == "store" && $2 == id')"
    [ -n "${_sac_l}" ] ||
        die "your account isn't a member of $(store_label "${1}") — ask one of its admins to add you"
    if ! printf '%s' "${_sac_l}" | cut -f4 | tr ',' '\n' | grep -qx admin; then
        printf 'role\n'
    elif "${_sac_h}" permissions ${query_file:+--file "${query_file}"} | grep -qx store_admin; then
        printf 'ok\n'
    else
        printf 'permission\n'
    fi
}

# Print why "$1" (e.g. "the member list") can't be had with this
# credential and how to get it: the saved credentials with store_admin and
# `idiot <$2> --cred <first>`, or how to create one. Needs creds.sh.
store_admin_alternatives() {
    _saa="$(creds_with_permission store_admin | paste -sd ' ' -)"
    if [ -n "${_saa}" ]; then
        printf '%s needs store_admin, which %s has: idiot %s --cred %s' \
            "${1}" "$(printf '%s' "${_saa}" | sed 's/ /, /g')" "${2}" "${_saa%% *}"
    else
        printf '%s needs a credential with store_admin: idiot auth add <name> --permissions store_admin,package_access' "${1}"
    fi
}

# The snaps in the active store, as store snaps lists them: all of them for
# an admin with store_admin, else the account's snaps there (and the global
# store's for no active store). Sets store_snap_rows to lines of name,
# publisher, private|public, latest channel, revision and version (`-`
# where only the full list has them), and store_snap_partial to "" (the
# full list), "role" or "permission" (why the list is partial). A partial
# list matches snaps to the store by display name, so store_snap_ambiguous
# holds the IDs of other stores with the same name (store_ambiguous_note).
# Uses query_file (query_cred). Run it directly, not in $(…): it sets
# variables. Needs creds.sh.
# shellcheck disable=SC2034 # store_snap_rows/_partial/_ambiguous are read by the caller
store_snap_list() {
    store_snap_rows=''
    store_snap_partial=''
    store_snap_ambiguous=''
    _ssl_h="$(store_helper)" || exit 1
    _ssl_a="$("${_ssl_h}" account ${query_file:+--file "${query_file}"})" || exit $?
    if [ -n "${UBUNTU_STORE_ID:-}" ]; then
        # store <id> <display name> <roles>
        _ssl_d="$(printf '%s\n' "${_ssl_a}" | awk -F '\t' -v id="${UBUNTU_STORE_ID}" '$1 == "store" && $2 == id' | cut -f3)"
        store_snap_partial="$(store_admin_check "${UBUNTU_STORE_ID}" "${_ssl_a}")" || exit $?
        if [ "${store_snap_partial}" = ok ]; then
            store_snap_partial=permission
            _ssl_f="$("${_ssl_h}" store-snaps ${query_file:+--file "${query_file}"} --store "${UBUNTU_STORE_ID}")" || exit $?
            # a "refused" line keeps the partial list (and its note)
            case "${_ssl_f}" in
            refused*) ;;
            *)
                # snap <name> <owner> <private|public> <snap-id> <channel> <rev> <version>
                store_snap_rows="$(printf '%s\n' "${_ssl_f}" | awk -F '\t' -v OFS='\t' '$1 == "snap" {
                    print $2, $3, $4, ($6 == "" ? "-" : $6), ($7 == "" ? "-" : $7), ($8 == "" ? "-" : $8) }')"
                store_snap_partial=''
                _store_snap_record
                return 0
                ;;
            esac
        fi
    else
        # the global store's name as the account API gives it
        _ssl_d="$(printf '%s\n' "${_ssl_a}" | awk -F '\t' '$1 == "store" && $2 == "ubuntu" { print $3; exit }')"
        _ssl_d="${_ssl_d:-Global}"
    fi
    # the API names a snap's store only by display name: another store with
    # the same name can't be told apart
    store_snap_ambiguous="$(printf '%s\n' "${_ssl_a}" | store_same_name "${UBUNTU_STORE_ID:-ubuntu}")"
    # snap <name> <store display name> <private|public> <publisher>
    store_snap_rows="$(printf '%s\n' "${_ssl_a}" | awk -F '\t' -v OFS='\t' -v s="${_ssl_d}" '$1 == "snap" && $3 == s { print $2, $5, $4, "-", "-", "-" }')"
    _store_snap_record
}

# Print the IDs of the other stores with store ID $1's display name, one
# per line, from idiot-store account's lines on stdin (store <id> <name>
# <roles>); nothing when the name is unique, or $1 isn't listed.
store_same_name() {
    awk -F '\t' -v id="${1}" '$1 == "store" { name[$2] = $3; ids[++n] = $2 }
        END {
            if (!(id in name)) exit
            for (i = 1; i <= n; i++) if (ids[i] != id && name[ids[i]] == name[id]) print ids[i]
        }'
}

# Record store_snap_rows' names for completion (snapcache.sh).
_store_snap_record() {
    include snapcache.sh
    printf '%s\n' "${store_snap_rows}" | cut -f1 | snapcache_add_snaps || :
}

# Say on stderr that store_snap_list's partial list may hold the snaps of
# the stores in store_snap_ambiguous, which share the active store's name.
store_ambiguous_note() {
    [ -n "${store_snap_ambiguous:-}" ] || return 0
    printf '%s\n' "${store_snap_ambiguous}" | while IFS= read -r _san; do
        [ -n "${_san}" ] || continue
        [ "${_san}" != ubuntu ] || _san=''
        say "${YELLOW}!${RESET} $(store_label "${_san}") has the same name as $(store_label "${UBUNTU_STORE_ID:-}"): this list may include its snaps"
    done
}

# Say on stderr why store_snap_list's list is partial and what the full one
# needs: $1 is store_snap_partial ("role" or "permission"), $2 the command
# to suggest with --cred (e.g. "store snaps").
store_partial_note() {
    say "${DIM}Only the snaps you publish or collaborate on in $(store_label "${UBUNTU_STORE_ID}"):${RESET}"
    if [ "${1}" = role ]; then
        say "${DIM}the full list needs an admin of the store.${RESET}"
        return 0
    fi
    say "${DIM}$(store_admin_alternatives "the full list" "${2}")${RESET}"
}
