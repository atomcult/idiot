# shellcheck shell=sh
# shellcheck disable=SC2034,SC2154 # IMAGEDEF_* lists and idf_* are shared with cmd/image/define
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

# Show one problem (error or warning) at key $2, and count it. With
# imagedef_problems set, it is also recorded in that file (level, key,
# message: the definition sheet marks it on its row).
imagedef_problem() {
    [ -z "${imagedef_problems:-}" ] ||
        printf '%s\t%s\t%s\n' "${1}" "${2}" "${3}" >>"${imagedef_problems}"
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

# ---- writing a definition (idiot image define) -------------------------------

IMAGEDEF_BOARDS="${IDIOT_ROOT}/share/imagedefs/boards"
# The Ubuntu LTS series a definition is offered, newest first (another can
# be typed: ubuntu-image is the judge of what exists).
IMAGEDEF_SERIES='resolute noble jammy'
# As idiot-helper's definition check has them.
IMAGEDEF_ARCHES='amd64 armhf arm64 s390x ppc64el riscv64'
IMAGEDEF_CLASSES='preinstalled cloud installer'
IMAGEDEF_SEEDS='git://git.launchpad.net/~ubuntu-core-dev/ubuntu-seeds/+git/'
IMAGEDEF_SEED_NAMES='server minimal standard cloud-image'
IMAGEDEF_PORTS='http://ports.ubuntu.com/'

# The Ubuntu series of snap base $1 (core22: jammy), or fail.
imagedef_base_series() {
    case "${1}" in
    core22) printf 'jammy' ;;
    core24) printf 'noble' ;;
    core26) printf 'resolute' ;;
    *) return 1 ;;
    esac
}

# The boards for architecture $1, one name per line, the default first.
imagedef_boards() {
    awk -F '\t' -v a="${1}" '
        /^#/ || NF < 6 { next }
        { n = split($2, arches, ","); for (i = 1; i <= n; i++) if (arches[i] == a) print $1 }' \
        "${IMAGEDEF_BOARDS}"
}

# Board $1: sets imagedef_board_arches (space-separated), _url, _type,
# _branch and _kernel. Fails for a board idiot doesn't know.
imagedef_board() {
    _ib="$(awk -F '\t' -v b="${1}" '!/^#/ && NF >= 6 && $1 == b { print; exit }' "${IMAGEDEF_BOARDS}")"
    [ -n "${_ib}" ] || return 1
    imagedef_board_arches="$(printf '%s' "${_ib}" | cut -f 2 | tr ',' ' ')"
    imagedef_board_url="$(printf '%s' "${_ib}" | cut -f 3)"
    imagedef_board_type="$(printf '%s' "${_ib}" | cut -f 4)"
    imagedef_board_branch="$(printf '%s' "${_ib}" | cut -f 5)"
    imagedef_board_kernel="$(printf '%s' "${_ib}" | cut -f 6)"
}

# The type of the value a definition holds at path $1, as idiot-helper's
# schema has it (text, number, mode, boolean, document); fails for a
# mapping, a list, or a key no definition has. What idiot image define
# --set takes.
imagedef_key_type() {
    _ikt_h="$(helper idiot-helper)" || exit 1
    "${_ikt_h}" definition key "${1}" 2>/dev/null
}

imagedef_is_scalar() {
    imagedef_key_type "${1}" >/dev/null
}

# What the loaded definition holds that must stay private, as words for a
# message ("a PPA's credentials"), or nothing: a private PPA's auth, a
# user's password (or its hash). idiot never shows either value.
imagedef_secrets() {
    awk -F '\t' '
        $2 ~ /^customization\.extra-ppas\.[0-9]+\.auth$/ { ppa = 1 }
        $2 ~ /^customization\.manual\.add-user\.[0-9]+\.password$/ { pw = 1 }
        END {
            if (ppa && pw) print "a PPA\047s credentials and a user\047s password"
            else if (ppa) print "a PPA\047s credentials"
            else if (pw) print "a user\047s password"
        }' "${imagedef_work}/records"
}

# Local file or directory $1 as a definition in directory $2 (absolute,
# resolved) names it: relative when it is in or below $2, else absolute.
imagedef_rel() {
    if [ -d "${1}" ]; then
        _ir="$(cd "${1}" && pwd -P)" || return 1
    else
        _ir="$(cd "$(dirname "${1}")" && pwd -P)" || return 1
        _ir="${_ir%/}/$(basename "${1}")"
    fi
    case "${_ir}" in
    "${2%/}"/*) printf '%s' "${_ir#"${2%/}"/}" ;;
    *) printf '%s' "${_ir}" ;;
    esac
}

# The value given for path $1 (the last record of ${idf_given}); fails
# when there is none.
imagedef_given() {
    awk -F '\t' -v k="${1}" '$1 == "h" && $2 == k { v = $3; f = 1 }
        END { if (f) print v; exit !f }' "${idf_given}"
}

# Succeed when a value at or under path $1 was given.
_idf_given_under() {
    awk -F '\t' -v k="${1}" '
        $2 == k || substr($2, 1, length(k) + 1) == k "." { f = 1; exit }
        END { exit !f }' "${idf_given}"
}

# Record a default: path $1 is $2 unless it was given or the base has it.
_idf_default() {
    ! imagedef_given "${1}" >/dev/null || return 0
    [ "${idf_base}" -eq 0 ] || ! imagedef_has "${1}" || return 0
    printf 'h\t%s\t%s\n' "${1}" "${2}"
}

# Record $1 as $2 unless it was given (whatever the base has).
_idf_new() {
    ! imagedef_given "${1}" >/dev/null || return 0
    printf 'h\t%s\t%s\n' "${1}" "${2}"
}

# A new name for the base's artifact of kind $1 named $2, in a definition
# named $3 (the base's was $4): the base's name with the new prefix when
# it starts with the base's name, else <name>.<kind>.
_idf_artifact_name() {
    case "${2}" in
    "${4:-/}"?*) printf '%s%s' "${3}" "${2#"${4}"}" ;;
    *)
        case "${1}" in
        img | iso | qcow2 | manifest | filelist | changelog) printf '%s.%s' "${3}" "${1}" ;;
        *) printf '%s.%s' "${3}" "${2:-${1}}" ;;
        esac
        ;;
    esac
}

# Print the records of a new definition (h/d <path> <value>, for
# idiot-helper definition write): what was given, and the defaults that
# agree with it. Reads:
#   idf_given     a file of the records given (--set and the options that
#                 set one key), which always win; it names the definition
#   idf_base      1 when a definition is loaded (--from): what it has is a
#                 default too, but its revision and, when a name is given,
#                 its name, the display name that was its name, and its
#                 artifacts' names
#   idf_arch, idf_series, idf_class   settled by the caller
#   idf_board, idf_board_given        the board ('' for none), and 1 when
#                                     --board named it
#   idf_gadget, idf_gadget_type       --gadget's url and type ('' for none)
#   idf_model     model-assertion's value ('' for none)
#   idf_snaps, idf_packages           --snap and --package, one per line
imagedef_define_records() {
    # no name yet (the sheet asks): what follows it starts from nothing
    _idr_name="$(imagedef_given name)" || _idr_name=''
    # a base keeps its own display name unless that was its name, and
    # everything named after it when no new name is given
    _idr_old=''
    [ "${idf_base}" -eq 0 ] || _idr_old="$(imagedef_get name)"
    if [ "${idf_base}" -eq 0 ]; then
        _idf_new display-name "${_idr_name}"
    elif [ -n "${_idr_name}" ]; then
        _idr_dn="$(imagedef_get display-name)"
        # "Kiosk" was kiosk's name too
        [ -n "${_idr_dn}" ] &&
            [ "$(printf '%s' "${_idr_dn}" | tr '[:upper:]' '[:lower:]')" != "$(printf '%s' "${_idr_old}" | tr '[:upper:]' '[:lower:]')" ] ||
            _idf_new display-name "${_idr_name}"
    fi
    _idf_new revision 1
    _idf_new architecture "${idf_arch}"
    _idf_new series "${idf_series}"
    _idf_new class "${idf_class}"

    if [ -n "${idf_gadget}" ]; then
        # the base's branch or ref was its own gadget's
        printf 'd\tgadget.branch\nd\tgadget.ref\n'
        printf 'h\tgadget.url\t%s\nh\tgadget.type\t%s\n' "${idf_gadget}" "${idf_gadget_type}"
    fi
    if [ -n "${idf_board}" ] && imagedef_board "${idf_board}"; then
        if [ -z "${idf_gadget}" ] && [ "${idf_board_given}" -eq 1 ]; then
            printf 'd\tgadget.ref\n'
            printf 'h\tgadget.url\t%s\nh\tgadget.type\t%s\nh\tgadget.branch\t%s\n' \
                "${imagedef_board_url}" "${imagedef_board_type}" "${imagedef_board_branch}"
        elif [ -z "${idf_gadget}" ] && ! _idf_given_under gadget; then
            _idf_default gadget.url "${imagedef_board_url}"
            _idf_default gadget.type "${imagedef_board_type}"
            _idf_default gadget.branch "${imagedef_board_branch}"
        fi
        # a base that names no kernel gains none on a board's behalf
        if [ "${idf_board_given}" -eq 1 ]; then
            _idf_new kernel "${imagedef_board_kernel}"
        elif [ "${idf_base}" -eq 0 ]; then
            _idf_default kernel "${imagedef_board_kernel}"
        fi
    fi
    [ -z "${idf_model}" ] || printf 'h\tmodel-assertion\t%s\n' "${idf_model}"

    if [ "${idf_base}" -eq 0 ]; then
        if ! _idf_given_under rootfs.tarball && ! _idf_given_under rootfs.archive-tasks; then
            _idf_given_under rootfs.seed.urls ||
                printf 'h\trootfs.seed.urls.0\t%s\n' "${IMAGEDEF_SEEDS}"
            if ! _idf_given_under rootfs.seed.names; then
                _idr_n=0
                for _idr_s in ${IMAGEDEF_SEED_NAMES}; do
                    printf 'h\trootfs.seed.names.%s\t%s\n' "${_idr_n}" "${_idr_s}"
                    _idr_n=$((_idr_n + 1))
                done
            fi
            _idf_default rootfs.seed.branch "$(imagedef_given series || printf '%s' "${idf_series}")"
        fi
        [ "$(imagedef_given architecture || printf '%s' "${idf_arch}")" = amd64 ] ||
            _idf_default rootfs.mirror "${IMAGEDEF_PORTS}"
    fi

    _idr_n=0
    [ "${idf_base}" -eq 0 ] || _idr_n="$(imagedef_list customization.extra-snaps name | wc -l)"
    printf '%s\n' "${idf_snaps}" | while IFS= read -r _idr_s; do
        [ -n "${_idr_s}" ] || continue
        printf 'h\tcustomization.extra-snaps.%s.name\t%s\n' "$((_idr_n))" "${_idr_s%%=*}"
        case "${_idr_s}" in
        *=*) printf 'h\tcustomization.extra-snaps.%s.channel\t%s\n' "$((_idr_n))" "${_idr_s#*=}" ;;
        esac
        _idr_n=$((_idr_n + 1))
    done
    _idr_n=0
    [ "${idf_base}" -eq 0 ] || _idr_n="$(imagedef_list customization.extra-packages name | wc -l)"
    printf '%s\n' "${idf_packages}" | while IFS= read -r _idr_s; do
        [ -n "${_idr_s}" ] || continue
        printf 'h\tcustomization.extra-packages.%s.name\t%s\n' "$((_idr_n))" "${_idr_s}"
        _idr_n=$((_idr_n + 1))
    done

    if [ "${idf_base}" -eq 1 ] && imagedef_has artifacts && [ -z "${_idr_name}" ]; then
        : # no new name: the base's artifacts keep theirs
    elif [ "${idf_base}" -eq 1 ] && imagedef_has artifacts; then
        awk -F '\t' '$1 == "h" && $2 ~ /^artifacts\.[^.]+(\.[0-9]+)?\.name$/ { print $2 "\t" $3 }' \
            "${imagedef_work}/records" >"${imagedef_work}/artifact-names"
        _idr_seen=''
        while IFS="${IMAGEDEF_TAB}" read -r _idr_p _idr_v; do
            _idr_k="${_idr_p#artifacts.}"
            _idr_k="${_idr_k%%.*}"
            _idr_new="$(_idf_artifact_name "${_idr_k}" "${_idr_v}" "${_idr_name}" "${_idr_old}")"
            # two artifacts can't share a name
            _idr_i=2
            _idr_try="${_idr_new}"
            while :; do
                case "${_idr_seen}" in
                *"|${_idr_try}|"*) ;;
                *) break ;;
                esac
                _idr_try="${_idr_name}-${_idr_i}${_idr_new#"${_idr_name}"}"
                _idr_i=$((_idr_i + 1))
            done
            _idr_seen="${_idr_seen}|${_idr_try}|"
            _idf_new "${_idr_p}" "${_idr_try}"
        done <"${imagedef_work}/artifact-names"
        rm -f "${imagedef_work}/artifact-names"
    elif ! _idf_given_under artifacts; then
        printf 'h\tartifacts.img.0.name\t%s.img\n' "${_idr_name}"
        printf 'h\tartifacts.manifest.name\t%s.manifest\n' "${_idr_name}"
    fi
    grep "^[hxdf]${IMAGEDEF_TAB}" "${idf_given}" || :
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
