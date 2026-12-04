# shellcheck shell=sh
# share/clean.sh - listing, confirmation and removal for `idiot clean`
# Source this file; do not execute directly.

# Print the names of instances in snapcraft's LXD project, one per line:
# on local:, where snapcraft builds, never the default remote (which may be
# another machine).
# Callers check `require lxc` first: a die in here would only exit the
# command substitution it runs in.
clean_list_containers() {
    lxc list local: --project snapcraft --format csv --columns n 2>/dev/null
}

# Print the names of snaps installed from local files (sideloaded, x<N>
# revisions), one per line, never an idiot snap (this one, another instance,
# or one installed beside a source install: removing it takes its data).
# Callers check `require snap` first.
clean_list_snaps() {
    _cls_self=''
    [ -z "$(snap_root)" ] || _cls_self="$(snap_instance)"
    snap list 2>/dev/null | awk -v self="${_cls_self}" 'NR>1 && $3 ~ /^x[0-9]+$/ && $1 != self && $1 != "idiot" && $1 !~ /^idiot_/ {print $1}'
}

# The directory the shell integration makes its eval files in (as
# cmd/init does): the snap's per-user runtime directory under the snap,
# else XDG_RUNTIME_DIR, TMPDIR or /tmp.
clean_eval_dir() {
    if [ -n "$(snap_root)" ]; then
        printf '%s/snap.%s' "${XDG_RUNTIME_DIR:-/run/user/$(id -u)}" "$(snap_instance)"
    else
        printf '%s' "${XDG_RUNTIME_DIR:-${TMPDIR:-/tmp}}"
    fi
}

# Print the user's stale eval files (idiot.XXXXXX older than a day, left
# by interrupted commands), one per line.
clean_list_eval() {
    _cle="$(clean_eval_dir)"
    [ -d "${_cle}" ] || return 0
    find "${_cle}" -maxdepth 1 -type f -name 'idiot.??????' -user "$(id -u)" -mtime +0 2>/dev/null
}

# Remove each eval file listed in $1. Returns 1 if any removal failed.
clean_remove_eval() {
    [ -n "${1}" ] || return 0
    say "Removing $(printf '%s\n' "${1}" | wc -l) stale eval file(s) in $(clean_eval_dir)..."
    _cre_failed=0
    while IFS= read -r _cre; do
        [ -n "${_cre}" ] || continue
        rm -f "${_cre}" || _cre_failed=1
    done <<EOF
${1}
EOF
    return "${_cre_failed}"
}

# Print Tab completion's cache with its size ("<dir> (<size>)") when it
# has anything in it.
clean_list_complete() {
    _clc="${IDIOT_CACHE_DIR}/complete"
    [ -d "${_clc}" ] || return 0
    [ -n "$(ls -A "${_clc}" 2>/dev/null)" ] || return 0
    printf '%s (%s)\n' "${_clc}" "$(du -sh "${_clc}" | cut -f1)"
}

# Delete Tab completion's cache (the store commands fill it again).
clean_remove_complete() {
    [ -n "${1}" ] || return 0
    say "Removing ${BOLD}${IDIOT_CACHE_DIR}/complete${RESET}..."
    rm -rf "${IDIOT_CACHE_DIR:?}/complete"
}

# Print heading $1, then each newline-separated name in $2, indented.
clean_show() {
    [ -n "${2}" ] || return 0
    say "${1}"
    while IFS= read -r _cs_name; do
        say "  ${BOLD}${_cs_name}${RESET}"
    done <<EOF
${2}
EOF
}

# Ask "$1 [y/N]" on the terminal; succeed only on an explicit yes. Reads
# /dev/tty, not stdin, and dies when there is no terminal to ask on.
clean_confirm() {
    # In a subshell: a failed redirection on a special builtin like `:`
    # would make dash exit outright, silently, with status 2.
    (: </dev/tty) 2>/dev/null ||
        die "no terminal to confirm on — re-run with --yes"
    printf '%s [y/N] ' "${1}" >&2
    read -r _cc_answer </dev/tty || _cc_answer=''
    case "${_cc_answer}" in
    y | Y | yes | Yes | YES) return 0 ;;
    esac
    return 1
}

# Delete each container named in $1, showing lxc's errors. Returns 1 if
# any deletion failed.
clean_remove_containers() {
    _crc_failed=0
    while IFS= read -r _crc_name; do
        [ -n "${_crc_name}" ] || continue
        say "Deleting ${BOLD}${_crc_name}${RESET}..."
        lxc delete --project snapcraft --force "local:${_crc_name}" \
            </dev/null >&2 || _crc_failed=1
    done <<EOF
${1}
EOF
    return "${_crc_failed}"
}

# Remove each snap named in $1, showing snapd's errors (e.g. a refusal
# without root). Returns 1 if any removal failed.
clean_remove_snaps() {
    _crs_failed=0
    while IFS= read -r _crs_name; do
        [ -n "${_crs_name}" ] || continue
        say "Removing ${BOLD}${_crs_name}${RESET}..."
        snap remove "${_crs_name}" </dev/null >&2 || _crs_failed=1
    done <<EOF
${1}
EOF
    return "${_crs_failed}"
}

# Print idiot pkg's download cache with its size ("<dir> (<size>)") when it
# has anything in it. Callers include pkg.sh.
clean_list_pkg() {
    [ -d "${IDIOT_PKG_CACHE}" ] || return 0
    [ -n "$(ls -A "${IDIOT_PKG_CACHE}" 2>/dev/null)" ] || return 0
    printf '%s (%s)\n' "${IDIOT_PKG_CACHE}" "$(du -sh "${IDIOT_PKG_CACHE}" | cut -f1)"
}

# Delete idiot pkg's download cache (never the installed packages, which
# live in the data directory). Returns 1 if that failed.
clean_remove_pkg() {
    [ -n "${1}" ] || return 0
    if pkg_locked; then
        say "${YELLOW}An idiot pkg command is running — leaving its cache alone${RESET}"
        return 0
    fi
    # IDIOT_PKG_CACHE can be set by hand: never a directory that holds more
    # than idiot's cache
    _crp="$(cd "${IDIOT_PKG_CACHE}" 2>/dev/null && pwd -P)" || return 1
    case "${_crp}" in
    / | "$(cd "${HOME:-/}" && pwd -P)" | "$(cd "${IDIOT_CACHE_DIR}" 2>/dev/null && pwd -P)" | \
        "$(cd "${IDIOT_DATA_HOME}" 2>/dev/null && pwd -P)")
        say "${YELLOW}!${RESET} IDIOT_PKG_CACHE is ${_crp}: leaving it alone"
        return 1
        ;;
    esac
    say "Removing ${BOLD}${IDIOT_PKG_CACHE}${RESET}..."
    rm -rf "${IDIOT_PKG_CACHE:?}"
}
