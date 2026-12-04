# shellcheck shell=sh
# share/assertcache.sh - assertion keys idiot has seen, and fetch's names
# Source this file; do not execute directly. Needs creds.sh and stores.sh.
#
# What idiot has seen of a brand's models and signing keys and of an
# account's validation sets, for Tab (idiot __complete only reads it),
# under IDIOT_CACHE_DIR/complete/:
#   brand/<account-id>/models         one model name per line
#   brand/<account-id>/signing-keys   name<TAB>sha3-384 lines
#   account/<account-id>/validation-sets  one name per line
# Recording is best-effort, as the snap cache's: the writers never die,
# never say anything and always return 0.
#
# A store's brand account (from idiot store models / signing-keys) is kept
# with the saved stores, as IDIOT_STORES_DIR/.brand.<store-id>.

# Succeed if $1 is safe as a path segment: an account or store ID.
assertcache_id_ok() {
    case "${1}" in
    '' | .* | *[!A-Za-z0-9_-]*) return 1 ;;
    esac
}

# Print the cache file $2 (models, signing-keys, validation-sets) of brand
# or account $1 (brand/<id> or account/<id>); fail for an unsafe ID.
assertcache_file() {
    assertcache_id_ok "${1#*/}" || return 1
    printf '%s/complete/%s/%s' "${IDIOT_CACHE_DIR}" "${1}" "${2}"
}

# Replace cache file $2 of $1 with the lines on stdin (sorted, unique):
# only lines whose tab-separated fields are plain words (as _cp_filter
# keeps them), the first not empty. The names come from the store.
assertcache_set() (
    _acs_f="$(assertcache_file "${1}" "${2}")" || {
        cat >/dev/null
        exit 0
    }
    umask 077
    mkdir -p "${_acs_f%/*}" 2>/dev/null || {
        cat >/dev/null
        exit 0
    }
    _acs_t="$(mktemp "${_acs_f}.XXXXXX" 2>/dev/null)" || {
        cat >/dev/null
        exit 0
    }
    if awk -F '\t' '$1 != "" {
            for (i = 1; i <= NF; i++) if ($i !~ /^[A-Za-z0-9._\/+:=,@-]*$/) next
            print }' | sort -u >"${_acs_t}" 2>/dev/null; then
        mv -f "${_acs_t}" "${_acs_f}" 2>/dev/null || rm -f "${_acs_t}" 2>/dev/null
    else
        rm -f "${_acs_t}" 2>/dev/null
    fi
    exit 0
)

# Add line $3 to cache file $2 of $1.
assertcache_add() (
    _aca_f="$(assertcache_file "${1}" "${2}")" || exit 0
    [ -n "${3}" ] || exit 0
    {
        cat "${_aca_f}" 2>/dev/null
        printf '%s\n' "${3}"
    } | assertcache_set "${1}" "${2}"
)

# Print cache file $2 of $1 (nothing when there is none).
assertcache_get() {
    _acg_f="$(assertcache_file "${1}" "${2}")" || return 0
    cat "${_acg_f}" 2>/dev/null || :
}

# Print the brand account recorded for store ID $1; fail when none is.
assertcache_store_brand() {
    assertcache_id_ok "${1}" || return 1
    _asb="$(cat "${IDIOT_STORES_DIR}/.brand.${1}" 2>/dev/null)" || return 1
    assertcache_id_ok "${_asb}" || return 1
    printf '%s' "${_asb}"
}

# Record store ID $1's brand account $2 (best-effort).
assertcache_set_store_brand() {
    assertcache_id_ok "${1}" && assertcache_id_ok "${2}" || return 0
    (umask 077 && mkdir -p "${IDIOT_STORES_DIR}" &&
        printf '%s\n' "${2}" >"${IDIOT_STORES_DIR}/.brand.${1}") 2>/dev/null || :
    return 0
}

# "account<TAB>username<TAB>credential" for each saved credential with a
# cached account status (stale too: it only names).
assertcache_logins() {
    for _acl_f in "${IDIOT_AUTH_DIR}"/*; do
        [ -f "${_acl_f}" ] || continue
        _acl_w="$(whoami_cache_path "${_acl_f##*/}")"
        _acl_id="$(sed -n 's/^id: //p' "${_acl_w}" 2>/dev/null | head -n 1)"
        [ -n "${_acl_id}" ] || continue
        printf '%s\t%s\t%s\n' "${_acl_id}" \
            "$(sed -n 's/^username: //p' "${_acl_w}" | head -n 1)" "${_acl_f##*/}"
    done
}

# Resolve brand word $1 for fetch model: a saved credential's name (its
# cached account), a cached username, or a saved store's name (its
# recorded brand); else the word itself, as an account ID. Prints the
# account ID; when names match more than one account, prints why instead
# and fails. Never contacts the store.
assertcache_brand() {
    _ab_m="$(
        assertcache_logins | awk -F '\t' -v w="${1}" '$3 == w || $2 == w { print $1 }'
        if [ -f "${IDIOT_STORES_DIR}/${1}" ]; then
            assertcache_store_brand "$(cat "${IDIOT_STORES_DIR}/${1}")" && echo
        fi
    )"
    _ab_m="$(printf '%s\n' "${_ab_m}" | sed '/^$/d' | sort -u)"
    case "$(printf '%s\n' "${_ab_m}" | sed '/^$/d' | wc -l)" in
    0) printf '%s' "${1}" ;;
    1) printf '%s' "${_ab_m}" ;;
    *)
        printf "'%s' names more than one account: %s" "${1}" "$(printf '%s' "${_ab_m}" | paste -sd ' ' -)"
        return 1
        ;;
    esac
}

# Resolve key word $1 for fetch account-key: a SHA3-384 as it is, else a
# key name from snap keys, then from the signing keys recorded for the
# active store's brand. Prints the SHA3-384; fails when the name is in
# neither. Never contacts the store.
assertcache_key() {
    # a SHA3-384 is 64 base64url characters (or 96 hex)
    if [ "${#1}" -ge 64 ]; then
        printf '%s' "${1}"
        return 0
    fi
    _ak="$(snap keys 2>/dev/null | awk -v n="${1}" 'NR > 1 && $1 == n { print $2; exit }')"
    if [ -z "${_ak}" ] && [ -n "${UBUNTU_STORE_ID:-}" ] &&
        _ak_b="$(assertcache_store_brand "${UBUNTU_STORE_ID}")"; then
        _ak="$(assertcache_get "brand/${_ak_b}" signing-keys |
            awk -F '\t' -v n="${1}" '$1 == n { print $2; exit }')"
    fi
    [ -n "${_ak}" ] || return 1
    printf '%s' "${_ak}"
}
