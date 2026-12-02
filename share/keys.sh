# shellcheck shell=sh
# share/keys.sh - signing keys: this machine's (snap keys) and the account's
# Source this file; do not execute directly. Needs creds.sh (store_helper_path).

# Print the keys snap knows: "name<TAB>sha3-384" lines.
keys_local() {
    snap keys 2>/dev/null | awk 'NR > 1 && NF >= 2 { print $1 "\t" $2 }'
}

# Set keys_acct and keys_since for the key with SHA3-384 $1 from its
# account-key in the store (anonymously). Returns 4 when it isn't
# registered, 1 when the store can't be asked.
keys_account() {
    keys_acct='' keys_since=''
    _ka_h="$(store_helper_path)" || return 1
    _ka_rc=0
    _ka_out="$("${_ka_h}" assertion account-key "public-key-sha3-384=${1}" 2>/dev/null)" || _ka_rc=$?
    case "${_ka_rc}" in
    0) ;;
    4) return 4 ;;
    *) return 1 ;;
    esac
    keys_acct="$(printf '%s\n' "${_ka_out}" | awk '/^$/ { exit } /^account-id: / { print $2; exit }')"
    keys_since="$(printf '%s\n' "${_ka_out}" | awk '/^$/ { exit } /^since: / { print $2; exit }')"
}

# The keys of this machine and of the account, joined: one line per key,
# "name<TAB>sha3-384<TAB>status<TAB>account<TAB>since" (- for unknown),
# local keys first. $1: `idiot-store keys` output for the credential's
# account (empty without a credential). Status:
#   ready          here, and registered to the account
#   elsewhere      registered to the account, not here
#   other-account  here, registered to another account (named)
#   unregistered   here, registered to no account
#   unknown        here; the store couldn't say
keys_table() {
    _kt_acct="$(printf '%s\n' "${1}" | awk -F '\t' '$1 == "account" { print $2; exit }')"
    _kt_local="$(keys_local)"
    printf '%s\n' "${_kt_local}" | while IFS="$(printf '\t')" read -r _kt_name _kt_sha; do
        [ -n "${_kt_sha}" ] || continue
        _kt_reg="$(printf '%s\n' "${1}" | awk -F '\t' -v s="${_kt_sha}" '$1 == "key" && $2 == s { print $4; exit }')"
        if [ -n "${_kt_reg}" ]; then
            printf '%s\t%s\tready\t%s\t%s\n' "${_kt_name}" "${_kt_sha}" "${_kt_acct}" "${_kt_reg}"
            continue
        fi
        _kt_rc=0
        keys_account "${_kt_sha}" || _kt_rc=$?
        case "${_kt_rc}" in
        0)
            if [ -n "${_kt_acct}" ] && [ "${keys_acct}" = "${_kt_acct}" ]; then
                printf '%s\t%s\tready\t%s\t%s\n' "${_kt_name}" "${_kt_sha}" "${keys_acct}" "${keys_since:--}"
            elif [ -n "${_kt_acct}" ]; then
                printf '%s\t%s\tother-account\t%s\t%s\n' "${_kt_name}" "${_kt_sha}" "${keys_acct:--}" "${keys_since:--}"
            else
                # no credential: registered, to the account the store names
                printf '%s\t%s\tregistered\t%s\t%s\n' "${_kt_name}" "${_kt_sha}" "${keys_acct:--}" "${keys_since:--}"
            fi
            ;;
        4) printf '%s\t%s\tunregistered\t-\t-\n' "${_kt_name}" "${_kt_sha}" ;;
        *) printf '%s\t%s\tunknown\t-\t-\n' "${_kt_name}" "${_kt_sha}" ;;
        esac
    done
    printf '%s\n' "${1}" | awk -F '\t' -v OFS='\t' -v a="${_kt_acct}" -v here="${_kt_local}" '
        BEGIN { n = split(here, l, "\n"); for (i = 1; i <= n; i++) { split(l[i], f, "\t"); if (f[2] != "") local[f[2]] = 1 } }
        $1 == "key" && !($2 in local) { print $3, $2, "elsewhere", a, $4 }'
}
