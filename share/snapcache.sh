# shellcheck shell=sh
# share/snapcache.sh - the snap names and channels completion offers
# Source this file; do not execute directly.
#
# The store commands record the snap names and channel maps the store
# answered with, per store, under IDIOT_CACHE_DIR/complete/<key>/:
#   snaps             one snap name per line, most recently seen first
#                     (readers must not rely on the order)
#   channels/<snap>   that snap's channels, one per line
#   components/<snap> that snap's component names, one per line (the
#                     whole channel map's; no file when it has none)
# <key> is UBUNTU_STORE_ID, or "global". idiot __complete only reads them.
# Recording is best-effort: the writers never die, never say anything and
# always return 0, so a full or read-only cache can't change a command.

# The most snap names kept per store.
SNAPCACHE_MAX=5000

# Print the cache directory for the active store; fail for a store ID that
# isn't safe as a directory name.
snapcache_dir() {
    _scd_k="${UBUNTU_STORE_ID:-global}"
    case "${_scd_k}" in
    '' | *[!A-Za-z0-9_-]*) return 1 ;;
    esac
    printf '%s/complete/%s' "${IDIOT_CACHE_DIR}" "${_scd_k}"
}

# Succeed if $1 is a valid snap name (the store's rule: lowercase letters,
# digits and hyphens, no hyphen at either end, at most 40 characters).
snapcache_valid() {
    case "${1}" in
    '' | -* | *- | *[!a-z0-9-]*) return 1 ;;
    esac
    [ "${#1}" -le 40 ]
}

# Keep the valid snap names on stdin, one per line.
_snapcache_names() {
    awk 'length($0) <= 40 && /^[a-z0-9]([a-z0-9-]*[a-z0-9])?$/'
}

# Replace file $2 with stdin: a temp file beside it, then mv.
_snapcache_put() {
    mkdir -p "${1}" 2>/dev/null || return 1
    _scp_t="$(mktemp "${1}/.new.XXXXXX" 2>/dev/null)" || return 1
    if cat >"${_scp_t}" 2>/dev/null && mv -f "${_scp_t}" "${2}" 2>/dev/null; then
        return 0
    fi
    rm -f "${_scp_t:?}" 2>/dev/null
    return 1
}

# Add the snap names on stdin to the front of the active store's list (a
# name seen again moves there), keeping the SNAPCACHE_MAX most recent; the
# channels and components of a name that drops off go with it.
snapcache_add_snaps() (
    umask 077
    _sca_d="$(snapcache_dir)" || {
        cat >/dev/null
        exit 0
    }
    _sca_new="$(_snapcache_names)"
    [ -n "${_sca_new}" ] || exit 0
    _sca_old="$(cat "${_sca_d}/snaps" 2>/dev/null)"
    _sca_kept="$(
        {
            printf '%s\n' "${_sca_new}"
            [ -z "${_sca_old}" ] || printf '%s\n' "${_sca_old}"
        } | _snapcache_names | awk '!s[$0]++' | head -n "${SNAPCACHE_MAX}"
    )"
    printf '%s\n' "${_sca_kept}" | _snapcache_put "${_sca_d}" "${_sca_d}/snaps" || exit 0
    [ -n "${_sca_old}" ] || exit 0
    # the old names not kept: their channels and components go too
    printf '%s\n' "${_sca_old}" | _snapcache_names |
        awk 'NR == FNR { k[$0] = 1; next } !($0 in k)' "${_sca_d}/snaps" - |
        while IFS= read -r _sca_n; do
            rm -f "${_sca_d:?}/channels/${_sca_n:?}" "${_sca_d:?}/components/${_sca_n:?}" 2>/dev/null
        done
    exit 0
)

# Replace snap $1's channels with the ones on stdin, and add $1 to the
# list. Nothing for an invalid name, or when stdin has no channel.
snapcache_set_channels() (
    umask 077
    # track[/risk[/branch]]: each part starts with a letter or digit
    _scs_c="$(awk '/^[A-Za-z0-9][A-Za-z0-9._-]*(\/[A-Za-z0-9][A-Za-z0-9._-]*)*$/' | sort -u)"
    snapcache_valid "${1}" && [ -n "${_scs_c}" ] || exit 0
    _scs_d="$(snapcache_dir)" || exit 0
    printf '%s\n' "${_scs_c}" | _snapcache_put "${_scs_d}/channels" "${_scs_d}/channels/${1}"
    printf '%s\n' "${1}" | snapcache_add_snaps
    exit 0
)

# Replace snap $1's components with the names on stdin (no file when there
# are none). It doesn't add $1 to the list: the commands that see a snap's
# components record it already.
snapcache_set_components() (
    umask 077
    _scc_c="$(_snapcache_names | sort -u)"
    snapcache_valid "${1}" || exit 0
    _scc_d="$(snapcache_dir)" || exit 0
    if [ -n "${_scc_c}" ]; then
        printf '%s\n' "${_scc_c}" | _snapcache_put "${_scc_d}/components" "${_scc_d}/components/${1}"
    else
        rm -f "${_scc_d:?}/components/${1:?}" 2>/dev/null
    fi
    exit 0
)

# Print the active store's recorded snap names.
snapcache_snaps() {
    _scr_d="$(snapcache_dir)" || return 0
    cat "${_scr_d}/snaps" 2>/dev/null
    return 0
}

# Print the channels recorded for snap $1 in the active store.
snapcache_channels() {
    snapcache_valid "${1}" || return 0
    _scr_d="$(snapcache_dir)" || return 0
    cat "${_scr_d}/channels/${1}" 2>/dev/null
    return 0
}

# Print the components recorded for snap $1 in the active store.
snapcache_components() {
    snapcache_valid "${1}" || return 0
    _scr_d="$(snapcache_dir)" || return 0
    cat "${_scr_d}/components/${1}" 2>/dev/null
    return 0
}
