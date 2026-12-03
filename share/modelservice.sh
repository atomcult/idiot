# shellcheck shell=sh
# share/modelservice.sh - the active store's Model Service: models, keys
# Source this file; do not execute directly. Needs creds.sh, stores.sh and
# assertcache.sh.
#
# Model Service lookups need a token the gateway gives only for a login
# issued moments ago (idiot-store login --gateway-token): kept per account
# as IDIOT_AUTH_DIR/.gateway.<account-id> (mode 0600, never printed) with
# .gateway.<account-id>.expires (Unix time). Without a good one, ms_list
# logs in for it on the terminal (store_admin, one day, not saved as a
# credential). The store's brand account is recorded with the saved stores
# (assertcache_set_store_brand).

# Succeed when account $1 has a token good for five more minutes.
ms_token_ok() {
    [ -n "${1}" ] && [ -s "${IDIOT_AUTH_DIR}/.gateway.${1}" ] || return 1
    _mto_e="$(cat "${IDIOT_AUTH_DIR}/.gateway.${1}.expires" 2>/dev/null)"
    case "${_mto_e}" in
    '' | *[!0-9]*) return 1 ;;
    esac
    [ "${_mto_e}" -gt "$(($(date -u +%s) + 300))" ]
}

# Remove account $1's token.
ms_token_drop() {
    [ -n "${1}" ] || return 0
    rm -f "${IDIOT_AUTH_DIR}/.gateway.${1}" "${IDIOT_AUTH_DIR}/.gateway.${1}.expires"
}

# Log in for a Model Service token on the terminal, setting ms_account and
# ms_brand (the active store's brand account). Dies without a terminal.
ms_login() {
    [ -t 0 ] && [ -t 2 ] ||
        die "a Model Service login needs a terminal (it lasts 24 hours) — run this on one"
    say "The Model Service needs a login of its own (store_admin, once a day; it isn't saved as a credential)."
    _msl_h="$(helper idiot-helper)" || exit 1
    _msl_exp="$("${_msl_h}" draft time now 1d)" || exit 1
    ensure_auth_dir
    # in the private auth directory, as auth add's: nobody else can take
    # the name first (it is in idiot-store's argv)
    _msl_res="${IDIOT_AUTH_DIR}/.result.model-service.$$"
    rm -f "${_msl_res}"
    # the card and prompts draw on the terminal (stdout too): the answer
    # comes back in the result file, never on stdout
    _msl_rc=0
    "${helper}" login --no-save --gateway-token "${IDIOT_AUTH_DIR}" \
        --store-brand "${UBUNTU_STORE_ID}" --result "${_msl_res}" \
        --permissions store_admin --expires "${_msl_exp}" \
        --name "Model Service" --store-label "$(store_label "${UBUNTU_STORE_ID}" | sed 's/\x1b\[[0-9;]*m//g')" \
        --description "idiot (Model Service, one day)" >&2 || _msl_rc=$?
    ms_account="$(sed -n 's/^account=//p' "${_msl_res}" 2>/dev/null)"
    ms_brand="$(sed -n 's/^brand=//p' "${_msl_res}" 2>/dev/null)"
    rm -f "${_msl_res}"
    case "${_msl_rc}" in
    0) ;;
    4) die "the Model Service needs an admin of $(store_label "${UBUNTU_STORE_ID}")" ;;
    *) exit "${_msl_rc}" ;;
    esac
    if ! assertcache_id_ok "${ms_account}" || ! assertcache_id_ok "${ms_brand}"; then
        die "the Model Service login gave no account or brand"
    fi
    assertcache_set_store_brand "${UBUNTU_STORE_ID}" "${ms_brand}"
}

# The active store's Model Service list $1 (models or signing-keys) as
# "name<TAB>value" lines on stdout, for credential $2 (empty: the active
# one); recorded for completion. Logs in when the token is missing,
# expired or refused (once).
ms_list() {
    [ -n "${UBUNTU_STORE_ID:-}" ] ||
        die "the global store has no Model Service — switch to a brand store with: idiot store use <name>"
    query_cred "${2:-}" || :
    helper="$(store_helper)" || exit 1
    ms_account=''
    [ -z "${query_cred:-}" ] || ms_account="$(cached_account_id "${query_cred}" 2>/dev/null)" || ms_account=''
    # no credential to say whose: the one good token, when there is one
    if [ -z "${ms_account}" ]; then
        for _msl_t in "${IDIOT_AUTH_DIR}"/.gateway.*; do
            case "${_msl_t}" in *.expires) continue ;; esac
            [ -f "${_msl_t}" ] || continue
            ms_token_ok "${_msl_t##*/.gateway.}" || continue
            [ -z "${ms_account}" ] || {
                ms_account=''
                break
            }
            ms_account="${_msl_t##*/.gateway.}"
        done
    fi
    ms_brand="$(assertcache_store_brand "${UBUNTU_STORE_ID}")" || ms_brand=''
    if ! ms_token_ok "${ms_account}" || [ -z "${ms_brand}" ]; then
        ms_login
    fi
    _msl_try=0
    while :; do
        _msl_rc=0
        _msl_rows="$("${helper}" model-service "${1}" --brand "${ms_brand}" \
            --token "${IDIOT_AUTH_DIR}/.gateway.${ms_account}")" || _msl_rc=$?
        case "${_msl_rc}" in
        0) break ;;
        2)
            ms_token_drop "${ms_account}"
            [ "${_msl_try}" -eq 0 ] || die "the Model Service refused a fresh login's token"
            _msl_try=1
            ms_login
            ;;
        4) die "$(store_label "${UBUNTU_STORE_ID}") has no Model Service (brand ${ms_brand})" ;;
        *) exit "${_msl_rc}" ;;
        esac
    done
    case "${1}" in
    models) printf '%s\n' "${_msl_rows}" | cut -f 1 | assertcache_set "brand/${ms_brand}" models ;;
    *) printf '%s\n' "${_msl_rows}" | assertcache_set "brand/${ms_brand}" signing-keys ;;
    esac
    [ -z "${_msl_rows}" ] || printf '%s\n' "${_msl_rows}"
}

# Print ms_list's rows as columns (or as they are with $1 = 1, --tsv).
ms_print() {
    if [ "${1}" -eq 1 ]; then
        cat
        return 0
    fi
    awk -F '\t' '{ if (length($1) > w) w = length($1); a[NR] = $1; b[NR] = $2 }
        END { for (i = 1; i <= NR; i++) printf "%-" w "s  %s\n", a[i], b[i] }'
}
