# shellcheck shell=sh
# tests/unit/init.sh - the shell integration idiot init sets up
#
# For bash, zsh and fish (each when installed): idiot init loaded into that
# shell makes idiot arch set/unset change the shell's own environment,
# leaves no eval file behind, and passes a failing command's status on.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

# in_shell <shell>: load the integration, then print the arch after set
# and after unset, one per line, then the status of a failing command
in_shell() {
    case "${1}" in
    fish)
        fish -c "${ROOT}/idiot init fish | source
			idiot arch set arm64 2>/dev/null
			if set -q UBUNTU_STORE_ARCH; echo \$UBUNTU_STORE_ARCH; else; echo unset; end
			idiot arch unset 2>/dev/null
			if set -q UBUNTU_STORE_ARCH; echo \$UBUNTU_STORE_ARCH; else; echo unset; end
			idiot nosuch 2>/dev/null; echo \$status"
        ;;
    *)
        # shellcheck disable=SC2016 # expanded by that shell
        "${1}" -c 'eval "$("$1"/idiot init "$2")"
			idiot arch set arm64 2>/dev/null
			printf "%s\n" "${UBUNTU_STORE_ARCH-unset}"
			idiot arch unset 2>/dev/null
			printf "%s\n" "${UBUNTU_STORE_ARCH-unset}"
			idiot nosuch 2>/dev/null; echo $?' sh "${ROOT}" "${1}"
        ;;
    esac
}

for sh in bash zsh fish; do
    have "${sh}" || {
        skip "init: ${sh} isn't installed"
        continue
    }
    out="$(in_shell "${sh}" 2>&1)"
    set_to="$(printf '%s\n' "${out}" | sed -n 1p)"
    unset_to="$(printf '%s\n' "${out}" | sed -n 2p)"
    rc="$(printf '%s\n' "${out}" | sed -n 3p)"
    [ "${set_to}" = arm64 ] && ok "init: ${sh}: arch set exports UBUNTU_STORE_ARCH" ||
        fail "init: ${sh}: after arch set: $(printf '%s' "${out}" | tr '\n' '|')"
    [ "${unset_to}" = unset ] && ok "init: ${sh}: arch unset removes it" ||
        fail "init: ${sh}: after arch unset: ${unset_to}"
    [ -n "${rc}" ] && [ "${rc}" -ne 0 ] && ok "init: ${sh}: a failing command's status comes through" ||
        fail "init: ${sh}: idiot nosuch returned '${rc}'"
    left="$(find "${XDG_RUNTIME_DIR}" -name 'idiot.*' | head -n 3)"
    [ -z "${left}" ] && ok "init: ${sh}: no eval file left" || fail "init: ${sh}: eval files left: ${left}"
done
