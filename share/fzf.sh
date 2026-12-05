# shellcheck shell=sh
# share/fzf.sh - fzf helpers for interactive selection
# Source this file; do not execute directly.

# Run fzf with idiot's look: a rounded border titled $1 (what is being
# picked), the list at the top under the prompt, and idiot's palette
# (fzf's monochrome theme under NO_COLOR). The other arguments are fzf's,
# given after these so that a caller can override any of them. An fzf
# older than 0.42 gets the border and layout only.
pick() {
    # Alt-J/Alt-K move, as in idiot's own screens (fzf has Ctrl-N/Ctrl-P
    # already); before "$@", so a caller's --bind wins.
    # fzf runs previews and binds with $SHELL -c, quoting {} for a POSIX
    # shell: fish reads that quoting differently, and a candidate (a file
    # name in a cloned repo) could run code. Always /bin/sh.
    _pk_title="${1}"
    shift
    if [ -z "${_pk_new:-}" ]; then
        _pk_new=0
        case "$(fzf --version 2>/dev/null | awk '{ print $1 }')" in
        0.[0-9] | 0.[0-9].* | 0.[1-3][0-9] | 0.[1-3][0-9].* | 0.4[01] | 0.4[01].* | '') ;;
        *) _pk_new=1 ;;
        esac
    fi
    if [ "${_pk_new}" -eq 0 ]; then
        SHELL=/bin/sh fzf --bind=alt-j:down,alt-k:up --border=rounded --layout=reverse "$@"
        return
    fi
    if [ -n "${NO_COLOR:-}" ]; then
        _pk_color=bw
    else
        _pk_color='prompt:6,pointer:6,marker:6,spinner:6,label:6:bold,hl:-1:bold,hl+:-1:bold,header:-1:dim,info:-1:dim,border:-1:dim'
    fi
    SHELL=/bin/sh fzf --bind=alt-j:down,alt-k:up --border=rounded --border-label=" ${_pk_title} " --info=inline-right \
        --layout=reverse --color="${_pk_color}" "$@"
}

# Return an fzf --preview command string for files inside a directory.
# $1: name of the exported shell variable holding the directory path.
# The returned string uses {} as the fzf-supplied filename.
file_preview_cmd() {
    if command -v batcat >/dev/null 2>&1; then
        printf 'batcat --style=plain --color=always "$%s/"{}\n' "${1}"
    else
        printf 'cat "$%s/"{}\n' "${1}"
    fi
}

# Interactively pick a filename from a directory using fzf.
# $1: directory path
# $2: fzf prompt string (e.g. "cred> "); its noun titles the picker
# $3: error message when the directory is empty
# $4: (optional) custom --preview command; defaults to file_preview_cmd
#
# Callers supplying a custom preview that references an env variable must
# export that variable before calling this function.
#
# Prints the selected filename (no directory prefix) to stdout.
# Returns fzf's exit code — caller should handle cancellation with || exit 0.
fzf_pick_from_dir() {
    _fpfd_dir="${1}"
    _fpfd_prompt="${2}"
    _fpfd_empty="${3}"
    require fzf "install fzf for interactive selection"
    mkdir -p "${_fpfd_dir}"
    _fpfd_files=$(find "${_fpfd_dir}" -maxdepth 1 -type f ! -name '.*' |
        sort | sed "s|${_fpfd_dir}/||")
    [ -n "${_fpfd_files}" ] || die "${_fpfd_empty}"
    if [ -n "${4:-}" ]; then
        _fpfd_preview="${4}"
    else
        export _fpfd_dir
        _fpfd_preview="$(file_preview_cmd _fpfd_dir)"
    fi
    printf '%s\n' "${_fpfd_files}" |
        pick "${_fpfd_prompt%> }" --prompt="${_fpfd_prompt}" --preview="${_fpfd_preview}"
}
