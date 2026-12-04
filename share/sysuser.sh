# shellcheck shell=sh
# share/sysuser.sh - system-user assertions checked against a model
# Source this file; do not execute directly. vm_user_check needs image.sh.
#
# assert_headers reads any assertion stream's headers; sysuser_check tells
# whether a device of a model would import a system-user (idiot image build
# --user), vm_user_check the same for the model in an image (idiot vm boot
# --user).

# The headers of every assertion in the stream on stdin, as
# <n><TAB><key><TAB><value> lines (n counts assertions from 1), a list
# item as <key>[] and, for an assertion followed by a signature,
# <n><TAB>signed<TAB>yes. An assertion starts at a "type:" line, its
# headers end at the first blank line; the body and signature that follow
# are base64 and never start with "type:".
assert_headers() {
    awk -v OFS='\t' '
        /^type: / && !inh { n++; inh = 1; key = ""; after = 0 }
        inh && /^$/ { inh = 0; after = 1; next }
        inh && /^[a-z0-9-]+:/ {
            i = index($0, ":"); key = substr($0, 1, i - 1); v = substr($0, i + 1)
            sub(/^ +/, "", v); sub(/ +$/, "", v); gsub(/^"|"$/, "", v)
            if (v != "") print n, key, v
            next
        }
        inh && /^ +- / { v = $0; sub(/^ +- */, "", v); sub(/ +$/, "", v); gsub(/^"|"$/, "", v); print n, key "[]", v; next }
        !inh && after && /[^ ]/ { print n, "signed", "yes"; after = 0 }'
}

# Die unless system-user stream $1 would be imported by a device of the
# model in file $2 (a signed model, or a stream holding one; empty: the
# model isn't known), naming why not (the cases snapd skips silently); $3
# names the model's source in messages. Warn when it has no password and
# none of ~/.ssh/*.pub. Prints the system-user's username.
sysuser_check() {
    [ -f "${1}" ] || die "--user: file not found: ${1}"
    if [ "$(head -c 4096 "${1}" | tr -d ' \t\r\n' | head -c 1)" = '{' ]; then
        die "--user: ${1} is an unsigned draft — sign it first: idiot assertion sign ${1}"
    fi
    _vuc_h="$(assert_headers <"${1}")"
    _vuc_n="$(printf '%s\n' "${_vuc_h}" | awk -F '\t' '$2 == "type" && $3 == "system-user" { c++ } END { print c + 0 }')"
    [ "${_vuc_n}" -eq 1 ] ||
        die "--user: ${1} holds ${_vuc_n} system-user assertions — it needs exactly one (write it with: idiot assertion new system-user)"
    _vuc_i="$(printf '%s\n' "${_vuc_h}" | awk -F '\t' '$2 == "type" && $3 == "system-user" { print $1; exit }')"
    # one header of the system-user
    _vuc() { printf '%s\n' "${_vuc_h}" | awk -F '\t' -v i="${_vuc_i}" -v k="${1}" '$1 == i && $2 == k { print $3; exit }'; }
    _vuc_list() { printf '%s\n' "${_vuc_h}" | awk -F '\t' -v i="${_vuc_i}" -v k="${1}[]" '$1 == i && $2 == k { print $3 }'; }
    [ "$(_vuc signed)" = yes ] ||
        die "--user: the system-user in ${1} isn't signed — sign it: idiot assertion sign ${1}"
    _vuc_user="$(_vuc username)"
    [ -n "${_vuc_user}" ] || die "--user: the system-user in ${1} has no username"
    _vuc_brand="$(_vuc brand-id)"
    _vuc_auth="$(_vuc authority-id)"
    _vuc_until="$(_vuc until)"
    if [ -n "${_vuc_until}" ]; then
        _vuc_end="$(date -u -d "${_vuc_until}" +%s 2>/dev/null)" || _vuc_end=''
        [ -z "${_vuc_end}" ] || [ "${_vuc_end}" -gt "$(date -u +%s)" ] ||
            die "--user: the system-user ${_vuc_user} expired at ${_vuc_until} — sign a new one (idiot assertion edit ${1})"
    fi

    if [ -z "${2}" ] || [ ! -s "${2}" ]; then
        say "${YELLOW}Couldn't read the model of ${3:-the image} (not an Ubuntu Core 20+ image, or sfdisk and mtools are missing): the system user isn't checked against it${RESET}"
    else
        _vuc_mh="$(assert_headers <"${2}")"
        # the model in the stream
        _vuc_mi="$(printf '%s\n' "${_vuc_mh}" | awk -F '\t' '$2 == "type" && $3 == "model" { print $1; exit }')"
        _vuc_m() { printf '%s\n' "${_vuc_mh}" | awk -F '\t' -v i="${_vuc_mi:-1}" -v k="${1}" '$1 == i && $2 == k { print $3; exit }'; }
        _vuc_mbrand="$(_vuc_m brand-id)"
        _vuc_model="$(_vuc_m model)"
        [ "${_vuc_brand}" = "${_vuc_mbrand}" ] ||
            die "--user: the system-user is for brand ${_vuc_brand:-?}, but ${3:-the model}'s model ${_vuc_model} is brand ${_vuc_mbrand} — the guest would ignore it"
        if [ "${_vuc_auth}" != "${_vuc_brand}" ]; then
            _vuc_sua="$(_vuc_m system-user-authority)
$(printf '%s\n' "${_vuc_mh}" | awk -F '\t' -v i="${_vuc_mi:-1}" '$1 == i && $2 == "system-user-authority[]" { print $3 }')"
            printf '%s\n' "${_vuc_sua}" | grep -qxF -e '*' -e "${_vuc_auth}" ||
                die "--user: the system-user is signed by ${_vuc_auth}, which neither is the brand ${_vuc_brand} nor is in the model's system-user-authority — the guest would ignore it"
        fi
        _vuc_models="$(_vuc_list models)"
        if [ -n "${_vuc_models}" ] && ! printf '%s\n' "${_vuc_models}" | grep -qxF -- "${_vuc_model}"; then
            die "--user: the system-user is for models $(printf '%s' "${_vuc_models}" | paste -sd, - | sed 's/,/, /g'), not ${_vuc_model} — the guest would ignore it"
        fi
        _vuc_series="$(_vuc_list series)"
        _vuc_mseries="$(_vuc_m series)"
        if [ -n "${_vuc_series}" ] && ! printf '%s\n' "${_vuc_series}" | grep -qxF -- "${_vuc_mseries:-16}"; then
            die "--user: the system-user is for series $(printf '%s' "${_vuc_series}" | paste -sd, - | sed 's/,/, /g'), not the model's ${_vuc_mseries:-16} — the guest would ignore it"
        fi
        _vuc_key="$(_vuc sign-key-sha3-384)"
        if [ "${_vuc_key}" != "$(_vuc_m sign-key-sha3-384)" ] &&
            ! printf '%s\n' "${_vuc_h}" | awk -F '\t' -v k="${_vuc_key}" '$2 == "public-key-sha3-384" && $3 == k { f = 1 } END { exit !f }'; then
            die "--user: the system-user is signed by a key the guest can't verify (not the model's, and ${1} has no account-key for it) — sign it with its chain: idiot assertion sign --chain"
        fi
    fi

    # a way in: a password, or one of the user's keys
    if [ -z "$(_vuc password)" ]; then
        _vuc_keys="$(_vuc_list ssh-keys | awk '{ print $2 }')"
        _vuc_mine=0
        for _vuc_pub in "${HOME}"/.ssh/*.pub; do
            [ -f "${_vuc_pub}" ] || continue
            _vuc_k="$(awk '{ print $2; exit }' "${_vuc_pub}")"
            [ -z "${_vuc_k}" ] || ! printf '%s\n' "${_vuc_keys}" | grep -qxF "${_vuc_k}" || _vuc_mine=1
        done
        [ "${_vuc_mine}" -eq 1 ] ||
            say "${YELLOW}warning:${RESET} the system-user ${_vuc_user} has no password and none of your ~/.ssh/*.pub keys: you may not be able to log in"
    fi
    printf '%s' "${_vuc_user}"
}

# Die unless system-user stream $1 would be imported by a guest booting
# image $2 (see sysuser_check; the model is its current recovery system's).
# Prints the username. Needs image.sh.
vm_user_check() {
    _vuc_w="$(mktemp -d)" || die "can't create a temporary directory"
    (
        require sfdisk
        require mdir "install mtools"
        require mcopy "install mtools"
        image_load "${2}" "${_vuc_w}" "${2}"
    ) >/dev/null 2>&1
    _vuc_rc=0
    _vuc_out="$(sysuser_check "${1}" "${_vuc_w}/model" "${2}")" || _vuc_rc=$?
    rm -rf "${_vuc_w:?}"
    [ "${_vuc_rc}" -eq 0 ] || exit "${_vuc_rc}"
    printf '%s' "${_vuc_out}"
}
