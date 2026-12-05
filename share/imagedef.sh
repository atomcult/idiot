# shellcheck shell=sh
# share/imagedef.sh - classic image definitions (ubuntu-image classic's YAML)
#
# idiot image check and idiot image build read a definition through
# idiot-helper (definition read, definition check): never by matching the
# YAML's text, since what is read here decides what the user is told runs
# as root. Needs stores.sh (the store warning).
#
# After imagedef_load <file> <work>:
#   imagedef_dir        the definition's directory, absolute: what a
#                       relative path in it is relative to
#   <work>/records      the definition as records (h/x <path> <value>)
#   imagedef_why        why the file isn't a definition, when it isn't
# After imagedef_check <file> <work>:
#   imagedef_errors, imagedef_warnings   how many of each were shown

IMAGEDEF_TAB="$(printf '\t')"

# Load definition $1 into work directory $2 (which exists). Fails when $1
# isn't an image definition, with the reason in imagedef_why.
imagedef_load() {
    _idl_h="$(helper idiot-helper)" || exit 1
    imagedef_work="${2}"
    imagedef_dir="$(cd "$(dirname "${1}")" && pwd)" || return 1
    if imagedef_why="$("${_idl_h}" definition read "${1}" 2>&1 >"${2}/records")"; then
        imagedef_why=''
        return 0
    fi
    imagedef_why="$(printf '%s' "${imagedef_why}" | sed 's/^idiot-helper definition: //')"
    return 1
}

# The scalar at path $1 (keys joined with dots), or nothing.
imagedef_get() {
    awk -F '\t' -v k="${1}" '$1 == "h" && $2 == k { print $3; exit }' "${imagedef_work}/records"
}

# Succeed when the definition has anything at or under path $1.
imagedef_has() {
    awk -F '\t' -v k="${1}" '
        $2 == k || substr($2, 1, length(k) + 1) == k "." { found = 1; exit }
        END { exit !found }' "${imagedef_work}/records"
}

# The entries of the list at path $1, one per line: each entry's scalar, or
# with $2 each entry's key $2. A value holding a tab or a line break comes
# as the JSON string the helper wrote, so no entry is ever left out.
imagedef_list() {
    awk -F '\t' -v p="${1}" -v s="${2:-}" '
        ($1 == "h" || $1 == "x") && substr($2, 1, length(p) + 1) == p "." {
            rest = substr($2, length(p) + 2)
            n = rest
            sub(/\..*$/, "", n)
            if (n !~ /^[0-9]+$/) next
            if (rest == (s == "" ? n : n "." s)) print $3
        }' "${imagedef_work}/records"
}

# A path the definition names ($1, with or without file://) as a path on
# this machine: a relative one is relative to the definition.
imagedef_path() {
    _idp="${1#file://}"
    case "${_idp}" in
    /*) printf '%s' "${_idp}" ;;
    *) printf '%s/%s' "${imagedef_dir}" "${_idp}" ;;
    esac
}

# Succeed when $1 names a file on this machine: file://, or no scheme.
imagedef_is_local() {
    case "${1}" in
    file://*) return 0 ;;
    *://*) return 1 ;;
    esac
    return 0
}

# Show one problem (error or warning) at key $2, and count it.
imagedef_problem() {
    case "${1}" in
    error)
        imagedef_errors=$((imagedef_errors + 1))
        say "${RED}✗${RESET} ${BOLD}$(show_controls "${2}")${RESET} ${3}"
        ;;
    *)
        imagedef_warnings=$((imagedef_warnings + 1))
        say "${YELLOW}!${RESET} ${BOLD}$(show_controls "${2}")${RESET} ${3}"
        ;;
    esac
}

# Check the model the definition names (at local path $1): signed, a
# classic model, for the definition's architecture; warn when it is for
# another store than the active one.
_imagedef_check_model() {
    _icm_h="$(helper idiot-helper)" || exit 1
    if [ "$(head -c 4096 "${1}" | tr -d ' \t\r\n' | head -c 1)" = '{' ]; then
        imagedef_problem error model-assertion "is an unsigned draft — sign it first: idiot assertion sign $(show_controls "${1}")"
        return 0
    fi
    _icm_out="$("${_icm_h}" draft read "${1}" 2>/dev/null)" &&
        [ "$(printf '%s\n' "${_icm_out}" | sed -n '1s/^t\t//p')" = model ] || {
        imagedef_problem error model-assertion "holds no signed model"
        return 0
    }
    _icm_header() { printf '%s\n' "${_icm_out}" | awk -F '\t' -v k="${1}" '$1 == "h" && $2 == k { print $3; exit }'; }
    [ "$(_icm_header classic)" = true ] ||
        imagedef_problem error model-assertion "is an Ubuntu Core model ($(_icm_header model)) — a classic image needs a classic model (classic: true)"
    _icm_arch="$(_icm_header architecture)"
    _icm_want="$(imagedef_get architecture)"
    [ -z "${_icm_want}" ] || [ "${_icm_arch}" = "${_icm_want}" ] ||
        imagedef_problem error model-assertion "is for ${_icm_arch:-no architecture}, and the definition is for $(show_controls "${_icm_want}")"
    _icm_store="$(_icm_header store)"
    [ "${_icm_store}" = "${UBUNTU_STORE_ID:-}" ] ||
        imagedef_problem warning model-assertion "is for $(store_label "${_icm_store}"), and $(store_label "${UBUNTU_STORE_ID:-}") is active — the build may not find its snaps"
}

# Check loaded definition $1 (work directory $2): the structure
# (idiot-helper), the local files it names, its model. Shows each problem
# on stderr and counts them in imagedef_errors and imagedef_warnings.
imagedef_check() {
    _idc_h="$(helper idiot-helper)" || exit 1
    imagedef_errors=0 imagedef_warnings=0
    "${_idc_h}" definition check "${1}" >"${2}/problems" 2>/dev/null
    while IFS="${IMAGEDEF_TAB}" read -r _idc_level _idc_at _idc_msg; do
        case "${_idc_level}" in
        e) imagedef_problem error "${_idc_at}" "${_idc_msg}" ;;
        w) imagedef_problem warning "${_idc_at}" "${_idc_msg}" ;;
        esac
    done <"${2}/problems"

    _idc_v="$(imagedef_get model-assertion)"
    if [ -n "${_idc_v}" ]; then
        _idc_p="$(imagedef_path "${_idc_v}")"
        if [ -f "${_idc_p}" ]; then
            _imagedef_check_model "${_idc_p}"
        else
            imagedef_problem error model-assertion "file not found: $(show_controls "${_idc_p}")"
        fi
    fi

    _idc_v="$(imagedef_get gadget.url)"
    case "$(imagedef_get gadget.type)" in
    directory | prebuilt)
        if [ -n "${_idc_v}" ] && imagedef_is_local "${_idc_v}"; then
            _idc_p="$(imagedef_path "${_idc_v}")"
            [ -d "${_idc_p}" ] ||
                imagedef_problem error gadget.url "directory not found: $(show_controls "${_idc_p}")"
        fi
        ;;
    esac

    _idc_v="$(imagedef_get rootfs.tarball.url)"
    case "${_idc_v}" in
    file://*)
        _idc_p="$(imagedef_path "${_idc_v}")"
        [ -f "${_idc_p}" ] ||
            imagedef_problem error rootfs.tarball.url "file not found: $(show_controls "${_idc_p}")"
        ;;
    esac

    imagedef_list customization.manual.copy-file source >"${2}/sources"
    while IFS= read -r _idc_v; do
        _idc_p="$(imagedef_path "${_idc_v}")"
        [ -e "${_idc_p}" ] ||
            imagedef_problem error customization.manual.copy-file "source not found: $(show_controls "${_idc_p}")"
    done <"${2}/sources"
}

# The host of URL $1 (http or https), or nothing.
_imagedef_host() {
    printf '%s\n' "${1}" | sed -n 's|^https\{0,1\}://\([^/:]*\).*$|\1|p'
}

# One line of the root list: kind $1, value $2, a note $3.
_imagedef_root_line() {
    imagedef_root_lines=$((imagedef_root_lines + 1))
    say "  ${BOLD}${1}${RESET}  $(show_controls "${2}")${3:+ ${DIM}${3}${RESET}}"
}

# Show what the loaded definition makes ubuntu-image run or fetch as
# root, under heading $1.
imagedef_root_list() {
    imagedef_root_lines=0
    say "${1}"
    _irl="${imagedef_work}/root-list"

    imagedef_list customization.manual.execute path >"${_irl}"
    while IFS= read -r _irl_v; do
        _imagedef_root_line 'script ' "${_irl_v}" "(run in the image)"
    done <"${_irl}"

    if [ "$(imagedef_get gadget.type)" = git ]; then
        _imagedef_root_line 'gadget ' "$(imagedef_get gadget.url)" \
            "(its build runs as root and sees the store credential)"
    fi

    imagedef_list customization.extra-ppas name >"${_irl}"
    while IFS= read -r _irl_v; do
        _imagedef_root_line 'PPA    ' "${_irl_v}"
    done <"${_irl}"

    _irl_v="$(imagedef_get rootfs.tarball.url)"
    if [ -n "${_irl_v}" ]; then
        if [ -n "$(imagedef_get rootfs.tarball.sha256sum)" ]; then
            _irl_note='(sha256sum given)'
        elif [ -n "$(imagedef_get rootfs.tarball.gpg)" ]; then
            _irl_note='(gpg signature given)'
        else
            _irl_note='(no checksum or signature)'
        fi
        _imagedef_root_line 'tarball' "${_irl_v}" "${_irl_note}"
    fi

    imagedef_list rootfs.seed.urls >"${_irl}"
    while IFS= read -r _irl_v; do
        _imagedef_root_line 'seed   ' "${_irl_v}"
    done <"${_irl}"

    _irl_v="$(imagedef_get rootfs.mirror)"
    case "$(_imagedef_host "${_irl_v}")" in
    archive.ubuntu.com | ports.ubuntu.com | security.ubuntu.com | *.archive.ubuntu.com) ;;
    *) [ -z "${_irl_v}" ] || _imagedef_root_line 'mirror ' "${_irl_v}" "(not Ubuntu's archive)" ;;
    esac

    [ "${imagedef_root_lines}" -gt 0 ] ||
        say "  only Ubuntu's own packages, from Ubuntu's archive"
    rm -f "${_irl}"
}

# The artifacts the loaded definition names: "<kind>\t<name>" per line.
imagedef_artifacts() {
    awk -F '\t' '
        $1 == "h" && $2 ~ /^artifacts\.[^.]+(\.[0-9]+)?\.name$/ {
            kind = $2
            sub(/^artifacts\./, "", kind)
            sub(/\..*$/, "", kind)
            print kind "\t" $3
        }' "${imagedef_work}/records"
}

# The mount points at or below directory $1 (an absolute, resolved path),
# one per line, read from mountinfo file $2 (default: this process's).
# mountinfo writes a space, tab, newline or backslash in a path as \NNN.
imagedef_mounts_under() {
    IMAGEDEF_DIR="${1}" awk '
        function decode(s,    out, i, o) {
            out = ""
            while ((i = index(s, "\\")) > 0) {
                out = out substr(s, 1, i - 1)
                o = substr(s, i + 1, 3)
                if (o ~ /^[0-7][0-7][0-7]$/) {
                    out = out sprintf("%c", substr(o, 1, 1) * 64 + substr(o, 2, 1) * 8 + substr(o, 3, 1))
                    s = substr(s, i + 4)
                } else {
                    out = out "\\"
                    s = substr(s, i + 1)
                }
            }
            return out s
        }
        {
            dir = ENVIRON["IMAGEDEF_DIR"]
            mp = decode($5)
            if (mp == dir || substr(mp, 1, length(dir) + 1) == dir "/") print mp
        }' "${2:-/proc/self/mountinfo}"
}

# Remove a classic build's work directory $1, which root wrote in ($2 = 1:
# through sudo; 0: nothing ran as root, so as the user). Refuses anything
# that isn't a directory idiot made (absolute, .idiot-image.*, the
# user's, not a link), and removes nothing while something is mounted
# beneath it: ubuntu-image binds /dev, /proc and /sys into its chroot, and
# a root rm -rf over a live /dev would delete the host's device nodes.
# idiot never unmounts. Returns 1 when the directory is left, naming it.
# $3: a mountinfo file (tests).
imagedef_remove_work() {
    case "${1}" in
    /*/.idiot-image.*) ;;
    *)
        say "${RED}not removing${RESET} $(show_controls "${1}"): not a directory idiot image build made"
        return 1
        ;;
    esac
    [ -d "${1}" ] || return 0
    # shellcheck disable=SC2012 # the owner's uid, from one directory's own line
    if [ -L "${1}" ] || [ "$(ls -ldn "${1}" | awk '{ print $3 }')" != "$(id -u)" ]; then
        say "${RED}not removing${RESET} $(show_controls "${1}"): not a directory idiot image build made"
        return 1
    fi
    _irw_mounts="$(imagedef_mounts_under "${1}" "${3:-/proc/self/mountinfo}")" || _irw_mounts="${1}"
    if [ -n "${_irw_mounts}" ]; then
        say "${RED}Left ${1}${RESET}: something is still mounted in it, so nothing was removed:"
        printf '%s\n' "${_irw_mounts}" | while IFS= read -r _irw_m; do
            say "  $(show_controls "${_irw_m}")"
        done
        say "Unmount each (deepest first) with ${CYAN}sudo umount <path>${RESET}, then remove the directory."
        return 1
    fi
    if [ "${2:-0}" -eq 0 ]; then
        rm -rf --one-file-system -- "${1:?}" && return 0
    elif sudo -n -- rm -rf --one-file-system -- "${1:?}" 2>/dev/null; then
        return 0
    elif [ -t 0 ] && sudo -- rm -rf --one-file-system -- "${1:?}"; then
        return 0
    fi
    say "${RED}Left ${1}${RESET} (root's files, and sudo would ask again) — remove it with: sudo rm -rf --one-file-system '${1}'"
    return 1
}
