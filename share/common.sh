#!/usr/bin/env sh
# share/common.sh - shared helpers for idiot subcommands
# Source this file; do not execute directly.

# Exit normally on Ctrl-C. A command killed by SIGINT makes bash, zsh and fish
# abort the calling wrapper function before it cleans up its eval file.
trap 'exit 130' INT

# Confined in the idiot snap: IDIOT_CONFINED is its SNAP, else empty.
# snapd gives every snap process SNAP and SNAP_NAME (idiot for a parallel
# install too); a SNAP inherited from another snap's shell (a terminal a
# classic snap started) isn't idiot's, and an idiot run there is the
# source install or the snap's host side, as anywhere else. Every test for
# "confined" reads this, never SNAP.
IDIOT_CONFINED=''
[ "${SNAP_NAME:-}" != idiot ] || IDIOT_CONFINED="${SNAP:-}"
if [ -n "${IDIOT_CONFINED}" ] && [ -z "${SNAP_USER_COMMON:-}" ]; then
    printf 'idiot: error: SNAP_USER_COMMON is not set: the idiot snap has nowhere to keep its state\n' >&2
    exit 1
fi

# The snap's instance name (parallel installs: idiot_foo) and its
# refresh-proof directory. Only meaningful inside the snap, or on its
# host side.
snap_instance() {
    if [ -z "${IDIOT_CONFINED}" ] && [ -n "${IDIOT_SNAP:-}" ]; then
        # host-side: /snap/<instance>/current
        _si_inst="${IDIOT_SNAP#/snap/}"
        _si_inst="${_si_inst%%/*}"
        printf '%s' "${_si_inst:-idiot}"
    else
        _si_inst=idiot
        [ -z "${IDIOT_CONFINED}" ] || _si_inst="${SNAP_INSTANCE_NAME:-idiot}"
        printf '%s' "${_si_inst}"
    fi
}
snap_current() {
    printf '/snap/%s/current' "$(snap_instance)"
}

# Where idiot keeps its state. Confined in the snap: the snap's common
# directory (per-revision $SNAP_USER_DATA would multiply credentials across
# refreshes). Host side of the snap: what `idiot init` exported. Source
# install: XDG.
if [ -n "${IDIOT_CONFINED}" ]; then
    IDIOT_DATA_HOME="${IDIOT_DATA_HOME:-${SNAP_USER_COMMON}}"
    IDIOT_CACHE_DIR="${IDIOT_CACHE_DIR:-${SNAP_USER_COMMON}/cache}"
else
    IDIOT_DATA_HOME="${IDIOT_DATA_HOME:-${XDG_DATA_HOME:-${HOME}/.local/share}/idiot}"
    IDIOT_CACHE_DIR="${IDIOT_CACHE_DIR:-${XDG_CACHE_HOME:-${HOME}/.cache}/idiot}"
fi

# The snap's files run on the host only through a shell whose integration
# came from the snap (it exports IDIOT_SNAP and the state directories).
# Without it this copy would read the wrong state, so refuse.
if [ -z "${IDIOT_CONFINED}" ] && [ -z "${IDIOT_SNAP:-}" ]; then
    case "${IDIOT_ROOT:-}" in
    /snap/*)
        # shellcheck disable=SC2016
        printf 'error: shell integration is out of date — run: eval "$(idiot init bash)"  or: idiot init fish | source\n' >&2
        exit 1
        ;;
    esac
fi

# Bundled data directory (examples, kernels, etc.)
IDIOT_DATA_DIR="${IDIOT_DATA_DIR:-${IDIOT_ROOT}/share}"

# Use colors only when stderr is a TTY and NO_COLOR is unset
# shellcheck disable=SC2034
if { [ -t 2 ] || [ -n "${FORCE_COLOR:-}" ]; } && [ -z "${NO_COLOR:-}" ]; then
    BOLD="$(printf '\033[1m')"
    DIM="$(printf '\033[2m')"
    BLACK="$(printf '\033[30m')"
    RED="$(printf '\033[31m')"
    GREEN="$(printf '\033[32m')"
    YELLOW="$(printf '\033[33m')"
    BLUE="$(printf '\033[34m')"
    MAGENTA="$(printf '\033[35m')"
    CYAN="$(printf '\033[36m')"
    WHITE="$(printf '\033[37m')"
    RESET="$(printf '\033[0m')"
else
    BOLD=''
    DIM=''
    BLACK=''
    RED=''
    GREEN=''
    YELLOW=''
    BLUE=''
    MAGENTA=''
    CYAN=''
    WHITE=''
    RESET=''
fi

# Set OUT_BOLD, OUT_DIM, OUT_RED, OUT_GREEN, OUT_YELLOW, OUT_CYAN and
# OUT_RESET for coloring stdout: escapes only when stdout is a terminal and
# NO_COLOR is unset. FORCE_COLOR doesn't apply: it carries stderr's
# terminal across the snap handoff, and a handed-off command's stdout is
# the user's own, which -t 1 sees.
# shellcheck disable=SC2034
stdout_colors() {
    if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
        OUT_BOLD="$(printf '\033[1m')"
        OUT_DIM="$(printf '\033[2m')"
        OUT_RED="$(printf '\033[31m')"
        OUT_GREEN="$(printf '\033[32m')"
        OUT_YELLOW="$(printf '\033[33m')"
        OUT_CYAN="$(printf '\033[36m')"
        OUT_RESET="$(printf '\033[0m')"
    else
        OUT_BOLD=''
        OUT_DIM=''
        OUT_RED=''
        OUT_GREEN=''
        OUT_YELLOW=''
        OUT_CYAN=''
        OUT_RESET=''
    fi
}

# Resolve IDIOT_LOGO from invoke count.
_idiot_count=0
_idiot_count_file="${IDIOT_CACHE_DIR}/invoke-count"
if [ -f "${_idiot_count_file}" ]; then
    _idiot_count="$(cat "${_idiot_count_file}" 2>/dev/null || :)"
    case "${_idiot_count}" in
    '' | *[!0-9]*) _idiot_count=0 ;;
    esac
fi
# shellcheck disable=SC2034
if [ "${_idiot_count}" -ge 10000 ]; then
    IDIOT_LOGO='🌌'
elif [ "${_idiot_count}" -ge 5000 ]; then
    IDIOT_LOGO='🪐'
elif [ "${_idiot_count}" -ge 2500 ]; then
    IDIOT_LOGO='☀️'
elif [ "${_idiot_count}" -ge 1000 ]; then
    IDIOT_LOGO='🌍'
elif [ "${_idiot_count}" -ge 500 ]; then
    IDIOT_LOGO='🌲'
elif [ "${_idiot_count}" -ge 200 ]; then
    IDIOT_LOGO='🌳'
elif [ "${_idiot_count}" -ge 75 ]; then
    IDIOT_LOGO='🌿'
elif [ "${_idiot_count}" -ge 25 ]; then
    IDIOT_LOGO='🌱'
elif [ "${_idiot_count}" -ge 10 ]; then
    IDIOT_LOGO='🥚'
else
    IDIOT_LOGO='💀'
fi
unset _idiot_count _idiot_count_file

# Display output goes to stderr — it bypasses eval in the shell wrapper and
# reaches the terminal directly in all shells. Only env-modifying output
# (export / unset statements) goes to stdout to be eval'd by the wrapper.

# Print a message to the user
say() {
    printf '%s\n' "$*" >&2
}

# Print an error to stderr and exit
die() {
    printf '%s\n' "${RED}idiot: error:${RESET} $*" >&2
    exit 1
}

# Make sure a tool can be run by name, or die naming where to get it.
# $1: tool name, $2: optional install hint for the host package.
# The host's copy wins. On the host side of the snap, a tool only an
# installed component has becomes a function of the same name running the
# bundled copy (so the user's PATH is never changed); a name that can't be a
# function (qemu-system-x86_64) is run with `tool` instead. Only a path
# counts as the host's copy: a shell function of that name (git(), above,
# or one an earlier require made) isn't the tool.
require() {
    case "$(command -v "${1}" 2>/dev/null)" in
    /*) return 0 ;;
    esac
    _rq_path="$(tool_path "${1}")" || missing_tool "${1}" "${2:-}"
    case "${1}" in
    *[!A-Za-z0-9_]*) ;;
    *) eval "${1}() { $(shell_quote "${_rq_path}") \"\$@\"; }" ;;
    esac
}

# Print $1 as it may be shown to a person: each control character (C0
# but tab and newline, DEL, and C1 as UTF-8) as text, \x1b for ESC. For a
# file's or the store's own words in a message, which otherwise could move
# the cursor, recolour or overwrite what idiot said (the helpers do the
# same to what they print: idiot_ui::show_controls).
show_controls() {
    case "${1}" in
    *[[:cntrl:]]* | *"$(printf '\302')"*) ;;
    *)
        printf '%s' "${1}"
        return 0
        ;;
    esac
    printf '%s' "${1}" | LC_ALL=C awk '
        BEGIN { for (i = 1; i < 256; i++) ord[sprintf("%c", i)] = i }
        NR > 1 { printf "\n" }
        {
            n = length($0)
            for (i = 1; i <= n; i++) {
                c = substr($0, i, 1); o = ord[c]
                if (o == 194 && i < n && ord[substr($0, i + 1, 1)] >= 128 && ord[substr($0, i + 1, 1)] <= 159) {
                    printf "\\x%02x", ord[substr($0, i + 1, 1)]; i++
                } else if ((o < 32 && o != 9) || o == 127) printf "\\x%02x", o
                else printf "%s", c
            }
        }'
}

# POSIX-safe single-quote escaping
shell_quote() {
    printf "'"
    printf '%s' "${1}" | sed "s/'/'\\\\''/g"
    printf "'"
}

# fish's single quotes: inside them \\ is one backslash and \' a quote, so
# both are escaped (the backslash first); nothing else is special
fish_quote() {
    printf "'"
    printf '%s' "${1}" | sed -e 's/\\/\\\\/g' -e "s/'/\\\\'/g"
    printf "'"
}

# $1 quoted for the shell that reads the eval file (IDIOT_SHELL): fish's
# quoting under fish, POSIX otherwise
eval_quote() {
    if [ "${IDIOT_SHELL:-}" = fish ]; then
        fish_quote "${1}"
    else
        shell_quote "${1}"
    fi
}

# Help formatting helpers — produce consistent output across all help scripts.
#
# help_heading "Subcommands:"
# help_heading "Usage:" "idiot env auth <subcommand>"
# help_command "use"             "Activate a saved credential"
# help_option  "--dry-run"       "Print what would be removed"
# help_env     "IDIOT_AUTH_DIR"  "Credentials directory"

# Print a bold/blue section heading with optional inline text.
help_heading() {
    say "${BOLD}${BLUE}${1}${RESET}${2:+ ${2}}"
}

# Print the spaces that pad name $2 to $1 columns (at least two), counting
# characters, not bytes: UTF-8 continuation bytes are left out, so it works
# in any locale. A plain ASCII name (every command and option name) is
# measured without starting a process: help prints one row per line, and
# the pipeline cost four processes each.
_help_pad() {
    case "${2}" in
    *[!\ -~]*) _hp_n="$(printf '%s' "${2}" | LC_ALL=C tr -d '\200-\277' | wc -c)" ;;
    *) _hp_n="${#2}" ;;
    esac
    _hp_g=$((${1} - _hp_n))
    [ "${_hp_g}" -ge 2 ] || _hp_g=2
    printf '%*s' "${_hp_g}" ''
}

# Print a subcommand/command row: cyan name padded to 14 chars, then description.
help_command() {
    say "  ${CYAN}${1}${RESET}$(_help_pad 14 "${1}")${2}"
}

# Print an option row: bold name padded to 22 chars, then description.
help_option() {
    say "  ${BOLD}${1}${RESET}$(_help_pad 22 "${1}")${2}"
}

# Print an environment variable row: bold name padded to 22 chars, then description.
help_env() {
    say "  ${BOLD}${1}${RESET}$(_help_pad 22 "${1}")${2}"
}

# True if the words after command $1 ask it for help: help, -h or --help
# first, or -h/--help anywhere before -- (except for run, whose words
# after the first are the tool's).
asks_help() {
    _ah_cmd="${1}"
    shift
    case "${1:-}" in
    -h | --help | help) return 0 ;;
    esac
    [ "${_ah_cmd}" != run ] || return 1
    for _ah_word in "$@"; do
        case "${_ah_word}" in
        --) return 1 ;;
        -h | --help) return 0 ;;
        esac
    done
    return 1
}

# Die unless the shell integration is loaded. A help request never needs
# it. Usage: require_shell <cmd> <word>...
require_shell() {
    [ -z "${IDIOT_SHELL:-}" ] || return 0
    asks_help "$@" ||
        die "shell not initialized — run: eval \"\$(idiot init bash)\"  or: idiot init fish | source"
}

# Dispatch to a subcommand within a command group directory.
# $1: display name of the parent command (e.g. "env")
# $2: path to the command group directory
# Remaining args are passed through to the subcommand.
dispatch_subcmd() {
    cmd="${1}"
    cmd_file="${2}"
    shift 2
    subcmd="${1:-}"
    [ $# -ge 1 ] && shift
    case "${subcmd}" in
    "" | -h | --help | help)
        if [ -x "${cmd_file}/help" ]; then
            exec "${cmd_file}/help"
        else
            die "usage: idiot ${cmd} <subcommand>"
        fi
        ;;
    *)
        require_shell "${cmd}" "$@"
        subcmd_file="${cmd_file}/${subcmd}"
        if [ -d "${subcmd_file}" ]; then
            subsubcmd="${1:-}"
            [ $# -ge 1 ] && shift
            case "${subsubcmd}" in
            "" | -h | --help | help)
                if [ -x "${subcmd_file}/help" ]; then
                    exec "${subcmd_file}/help"
                else
                    die "usage: idiot ${cmd} ${subcmd} <subcommand>"
                fi
                ;;
            *)
                subsubcmd_file="${subcmd_file}/${subsubcmd}"
                if [ -x "${subsubcmd_file}" ]; then
                    run_cmd "${subsubcmd_file}" 3 "${cmd}" "${subcmd}" "${subsubcmd}" "$@"
                else
                    die "unknown subcommand: ${cmd} ${subcmd} ${subsubcmd}"
                fi
                ;;
            esac
        elif [ -x "${subcmd_file}" ]; then
            run_cmd "${subcmd_file}" 2 "${cmd}" "${subcmd}" "$@"
        else
            die "unknown subcommand: ${cmd} ${subcmd}"
        fi
        ;;
    esac
}

# True if the command file is a host command: one that needs tools, the
# network or the user's files, and so runs outside the snap's confinement.
is_host_cmd() {
    grep -qx '# idiot: host' "${1}"
}

# True on the host side of the snap under the integration's function:
# the snap's files run outside confinement (IDIOT_SNAP, no SNAP), with an
# eval file to write.
snap_host_side() {
    [ -z "${IDIOT_CONFINED}" ] && [ -n "${IDIOT_SNAP:-}" ] && [ -n "${IDIOT_EVAL_FILE:-}" ] &&
        [ -f "${IDIOT_EVAL_FILE}" ] && [ -w "${IDIOT_EVAL_FILE}" ]
}

# Run a resolved command file. Under the snap, a command runs where it
# belongs: confined, a host command that isn't asked for help (asks_help)
# is handed to the user's shell; on the host side, a confined command that
# isn't asked for help runs through snap run (run_confined).
# Usage: run_cmd <file> <n> <word>... — the first <n> words are the command
# path (e.g. inspect image), the rest its arguments.
run_cmd() {
    _rc_file="${1}"
    _rc_n="${2}"
    shift 2
    if [ -n "${IDIOT_CONFINED}" ] && is_host_cmd "${_rc_file}"; then
        if ! (
            _rc_cmd="${1}"
            shift "${_rc_n}"
            asks_help "${_rc_cmd}" "$@"
        ); then
            emit_handoff "$@"
            exit 0
        fi
    elif snap_host_side && ! is_host_cmd "${_rc_file}"; then
        if ! (
            _rc_cmd="${1}"
            shift "${_rc_n}"
            asks_help "${_rc_cmd}" "$@"
        ); then
            run_confined "$@"
        fi
    fi
    shift "${_rc_n}"
    exec "${_rc_file}" "$@"
}

# Run idiot <word>... confined, through the snap's /snap/bin entry, with
# this environment (the eval file, FORCE_COLOR as --color). It was counted
# here already: IDIOT_COUNTED tells the confined side not to count again.
# IDIOT_TEST_SNAP_BIN stands in for /snap/bin/<instance> in tests.
run_confined() {
    IDIOT_COUNTED=1
    export IDIOT_COUNTED
    _rcf_bin="${IDIOT_TEST_SNAP_BIN:-/snap/bin/$(snap_instance)}"
    if [ -n "${FORCE_COLOR:-}" ]; then
        exec "${_rcf_bin}" --color "$@"
    fi
    exec "${_rcf_bin}" "$@"
}

# Queue a command for the shell wrapper to run in the user's shell, outside
# confinement, from the snap's refresh-proof directory. Sets nothing: the
# host side's environment comes from `idiot init`.
emit_handoff() {
    require_wrapper
    _eh_line="$(eval_quote "$(snap_current)/lib/idiot/idiot")"
    [ -z "${FORCE_COLOR:-}" ] || _eh_line="${_eh_line} --color"
    for _eh_word in "$@"; do
        _eh_line="${_eh_line} $(eval_quote "${_eh_word}")"
    done
    printf '%s\n' "${_eh_line}" >>"${IDIOT_EVAL_FILE}"
}

# The integration id of this install: cmd/init's checksum, recorded by make
# install-sh (so by the snap build too) in share/init-id; empty in a
# checkout run in place, where commands skip the check. Read without a fork.
IDIOT_OWN_INIT_ID=''
if [ -f "${IDIOT_ROOT:-}/share/init-id" ]; then
    read -r IDIOT_OWN_INIT_ID <"${IDIOT_ROOT}/share/init-id" || :
fi

# The integration id idiot init exports: the recorded one, or in a
# checkout cmd/init's checksum, worked out now.
init_id() {
    if [ -n "${IDIOT_OWN_INIT_ID}" ]; then
        printf '%s' "${IDIOT_OWN_INIT_ID}"
    else
        cksum <"${IDIOT_ROOT}/cmd/init"
    fi
}

# The command that loads the integration for IDIOT_SHELL (both forms when
# it's unknown).
# shellcheck disable=SC2016 # a command for the user, not expanded here
init_hint() {
    case "${IDIOT_SHELL:-}" in
    bash | zsh) printf 'eval "$(idiot init %s)"' "${IDIOT_SHELL}" ;;
    fish) printf 'idiot init fish | source' ;;
    *) printf 'eval "$(idiot init bash)"  or: idiot init fish | source' ;;
    esac
}

# The base snap the snap is built on (snapcraft.yaml's base; keep
# snap/local/patchelf-host's in step: snap/local/check-components checks).
# Host-side, every bundled binary loads its libraries from IDIOT_BASE_DIR.
IDIOT_BASE=core26
# shellcheck disable=SC2034 # read by pkg.sh
IDIOT_BASE_DIR="/snap/${IDIOT_BASE}/current"

# The snap's root as seen from here: $SNAP when confined, the exported
# refresh-proof IDIOT_SNAP on the host side, nothing for a source install.
snap_root() {
    printf '%s' "${SNAP:-${IDIOT_SNAP:-}}"
}

# The snap's components, in the order they're searched and listed.
IDIOT_COMPONENTS='core vm tpm network hardware boot debug pkg'

# The directory holding the components of the snap revision in use. snapd
# links /snap/<instance>/components/<snap revision>/<name> to each
# component's own mount (components/mnt/<name>/<component revision>);
# confined, it sets SNAP_COMPONENTS to that per-revision directory.
# Host-side, the revision comes from `current`, read each time, so a refresh
# needs nothing reloaded.
snap_components_root() {
    if [ -n "${IDIOT_CONFINED}" ] && [ -n "${SNAP_COMPONENTS:-}" ]; then
        printf '%s' "${SNAP_COMPONENTS}"
    elif [ -n "${IDIOT_CONFINED}" ]; then
        printf '/snap/%s/components/%s' "$(snap_instance)" "${SNAP_REVISION:-}"
    else
        _scr_rev="$(readlink "${IDIOT_SNAP}" 2>/dev/null || :)"
        printf '/snap/%s/components/%s' "$(snap_instance)" "${_scr_rev##*/}"
    fi
}

# The installed components' directories, one per line: the known ones in
# IDIOT_COMPONENTS order, then any others. Nothing for a source install.
snap_component_dirs() {
    [ -n "$(snap_root)" ] || return 0
    _scds_root="$(snap_components_root)"
    for _scds_name in ${IDIOT_COMPONENTS}; do
        [ ! -d "${_scds_root}/${_scds_name}" ] ||
            printf '%s\n' "${_scds_root}/${_scds_name}"
    done
    for _scds_dir in "${_scds_root}"/*; do
        [ -d "${_scds_dir}" ] || continue
        case " ${IDIOT_COMPONENTS} " in
        *" ${_scds_dir##*/} "*) ;;
        *) printf '%s\n' "${_scds_dir}" ;;
        esac
    done
}

# Every component on stdout, tab-separated: name, installed|available, and
# its tools (space-separated), from the indexes the snap build writes
# (`idiot run --list`, `idiot doctor`). Nothing for a source install.
snap_component_table() {
    [ -n "$(snap_root)" ] || return 0
    _sct_index="${IDIOT_ROOT}/share/components"
    _sct_installed=" $(snap_component_dirs | sed 's#.*/##' | tr '\n' ' ') "
    _sct_names="${IDIOT_COMPONENTS}"
    for _sct_file in "${_sct_index}"/*; do
        [ -f "${_sct_file}" ] || continue
        case " ${_sct_names} " in
        *" ${_sct_file##*/} "*) ;;
        *) _sct_names="${_sct_names} ${_sct_file##*/}" ;;
        esac
    done
    for _sct_name in ${_sct_names}; do
        case "${_sct_installed}" in
        *" ${_sct_name} "*) _sct_state='installed' ;;
        *) _sct_state='available' ;;
        esac
        _sct_tools=''
        [ ! -f "${_sct_index}/${_sct_name}" ] ||
            _sct_tools="$(tr '\n' ' ' <"${_sct_index}/${_sct_name}")"
        printf '%s\t%s\t%s\n' "${_sct_name}" "${_sct_state}" "${_sct_tools% }"
    done
}

# Directories holding the snap's bundled tools, one per line. Confined, the
# packaged fzf (core26 is / there). Host-side, the copies patched to load
# core26's libraries from /snap/core26/current, which a confined process
# may not read: the snap's host/bin, then the commands installed with
# `idiot pkg`, then each installed component's.
# Prints nothing for a source install.
snap_tool_dirs() {
    if [ -n "${IDIOT_CONFINED}" ]; then
        printf '%s\n' "${IDIOT_CONFINED}/usr/bin" "${IDIOT_CONFINED}/bin"
    elif [ -n "${IDIOT_SNAP:-}" ]; then
        # the snap's own, the user's own programs (never changed by idiot),
        # then idiot pkg's commands
        printf '%s\n' "${IDIOT_SNAP}/host/bin" "${IDIOT_DATA_HOME}/bin" \
            "${IDIOT_PKG_DIR:-${IDIOT_DATA_HOME}/pkg}/bin"
        for _std_comp in $(snap_component_dirs); do
            printf '%s\n' "${_std_comp}/usr/bin" "${_std_comp}/bin" \
                "${_std_comp}/usr/sbin" "${_std_comp}/sbin"
        done
    fi
}

# Path of a tool bundled in the snap or an installed component, or fail.
snap_tool() {
    for _st_dir in $(snap_tool_dirs); do
        if [ -x "${_st_dir}/${1}" ]; then
            printf '%s' "${_st_dir}/${1}"
            return 0
        fi
    done
    return 1
}

# The component that provides tool $1, from the index files the snap build
# writes (share/components/<component>: one tool name per line), whether or
# not it's installed. Fails if no component has it.
tool_component() {
    for _tc_file in "${IDIOT_ROOT}/share/components"/*; do
        [ -f "${_tc_file}" ] || continue
        grep -qxF -- "${1}" "${_tc_file}" || continue
        printf '%s' "${_tc_file##*/}"
        return 0
    done
    return 1
}

# Die because tool $1 can't be found, saying where to get it: the component
# that has it, else that idiot doesn't bundle it. $2: optional host-package
# hint (e.g. "install the swtpm package").
missing_tool() {
    _mt_msg="${1} is required but not found"
    if [ -z "$(snap_root)" ]; then
        die "${_mt_msg}${2:+ — ${2}}"
    elif _mt_comp="$(tool_component "${1}")"; then
        die "${_mt_msg} — install it with: snap install $(snap_instance)+${_mt_comp}${2:+ (or ${2})}"
    else
        die "${1} is not on PATH and not bundled with idiot${2:+ — ${2}}"
    fi
}

# Path of the copy of tool $1 to use: the host's (an executable on PATH),
# else a bundled one. Fails, printing nothing, if there's neither.
tool_path() {
    _tp_path="$(command -v "${1}" 2>/dev/null)" || _tp_path=''
    case "${_tp_path}" in
    /*)
        printf '%s' "${_tp_path}"
        return 0
        ;;
    esac
    snap_tool "${1}"
}

# Path of idiot's own Rust binary $1 (idiot-store, idiot-helper): the
# installed one (make install, or the snap, both at $IDIOT_ROOT/libexec),
# else a development build in this checkout, else one on PATH. Fails,
# printing nothing, when there's none.
helper_path() {
    for _hp in "${IDIOT_ROOT}/libexec/${1}" \
        "${IDIOT_ROOT}/tools/target/release/${1}"; do
        if [ -x "${_hp}" ]; then
            printf '%s' "${_hp}"
            return 0
        fi
    done
    _hp="$(command -v "${1}" 2>/dev/null)" || return 1
    case "${_hp}" in
    /*) printf '%s' "${_hp}" ;;
    *) return 1 ;;
    esac
}

# Print helper_path $1, or die saying how to build it. Use as
# `h="$(helper idiot-helper)" || exit 1`.
helper() {
    helper_path "${1}" || die "${1} not found — build it with: make install"
}

# Run tool $1 (as tool_path finds it) with the remaining arguments, or die
# naming where to get it. Works for any name, unlike a function from
# require.
tool() {
    _tl_path="$(tool_path "${1}")" || missing_tool "${1}"
    shift
    "${_tl_path}" "$@"
}

# Path of the copy of tool $1 that `idiot run` uses: the bundled one (snap
# or an installed component), else the host's; a source install has only
# the host's. Dies naming where to get it if there's neither.
snap_app_path() {
    if ! _sap_bin="$(snap_tool "${1}")"; then
        _sap_bin="$(command -v "${1}" 2>/dev/null)" || _sap_bin=''
        case "${_sap_bin}" in
        /*) ;;
        *)
            # a shell builtin (printf, true, test): the program of that name
            _sap_bin="$(path_program "${1}")" || missing_tool "${1}"
            ;;
        esac
    fi
    printf '%s' "${_sap_bin}"
}

# The first executable file named $1 in PATH, or fail (command -v gives a
# builtin's bare name instead).
path_program() {
    case "${1}" in
    */* | '') return 1 ;;
    esac
    _pp_rest="${PATH}:"
    while [ -n "${_pp_rest}" ]; do
        _pp_dir="${_pp_rest%%:*}"
        _pp_rest="${_pp_rest#*:}"
        case "${_pp_dir}" in
        /*) ;;
        *) continue ;;
        esac
        if [ -f "${_pp_dir}/${1}" ] && [ -x "${_pp_dir}/${1}" ]; then
            printf '%s' "${_pp_dir}/${1}"
            return 0
        fi
    done
    return 1
}

# Run a tool as snap_app_path finds it. Anything a bundled tool needs is set
# for its own process only, never in the user's shell: the binaries are
# patched to find core26's libraries (snap/local/patchelf-host), and the
# few that need more carry a wrapper (snap/local/wrap/).
snap_app() {
    _sa_bin="$(snap_app_path "${1}")" || exit 1
    shift
    "${_sa_bin}" "$@"
}

# Die unless the shell wrapper handed us a writable eval file. Commands that
# change the environment call this before doing anything else, so an outdated
# wrapper (one that still evals stdout) changes nothing.
require_wrapper() {
    [ -n "${IDIOT_EVAL_FILE:-}" ] && [ -f "${IDIOT_EVAL_FILE}" ] &&
        [ -w "${IDIOT_EVAL_FILE}" ] ||
        die "shell integration is out of date — run: eval \"\$(idiot init bash)\"  or: idiot init fish | source"
}

# Queue an export of $1=$2 for the shell wrapper to evaluate.
emit_export() {
    require_wrapper
    printf 'export %s=%s\n' "${1}" "$(eval_quote "${2}")" >>"${IDIOT_EVAL_FILE}"
}

# Queue a shell-appropriate unset of $1 for the shell wrapper to evaluate.
# Fish uses "set --erase VAR"; bash/zsh use "unset VAR".
emit_unset() {
    require_wrapper
    if [ "${IDIOT_SHELL:-}" = "fish" ]; then
        printf 'set --erase %s\n' "${1}" >>"${IDIOT_EVAL_FILE}"
    else
        printf 'unset %s\n' "${1}" >>"${IDIOT_EVAL_FILE}"
    fi
}

# Run git with its output dimmed (colours on stderr only), returning git's
# own exit status so callers' `|| die` works.
git() {
    printf '%s' "${DIM}" >&2
    command git "$@"
    _git_rc=$?
    printf '%s' "${RESET}" >&2
    return "${_git_rc}"
}

# Source a share/ module by name.
include() {
    # shellcheck disable=SC1090
    . "${IDIOT_ROOT}/share/${1}"
}
