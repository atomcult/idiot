# shellcheck shell=sh
# share/complete.sh - idiot __complete: candidates for the word being completed
# Source this file; do not execute directly.
#
# complete_words <word>... prints, one per line, the candidates for the last
# word (the word being completed; empty for a new one) that start with it,
# or the single line `:files` for the shell's own file-name completion. It
# reads only cmd/, share/ and idiot's own state: no network, no store, no
# ssh, no sudo. Never fails, never writes to stderr.
#
# Subcommands and options come from each command's own help (run with
# NO_COLOR, its stderr read): help_command rows under a "Subcommands:"
# heading are subcommands, as are those under any other heading but
# Options, Environment and Examples on a page whose usage names
# <subcommand> (a long group's labelled blocks); other help_command rows
# are a first word's fixed values, and help_option rows starting with `-` its options (taking a
# value when the row shows one: `<…>`, `[…]` or a literal like
# `--sequence latest`). Values for options and positions that need idiot's
# state come from complete_values.

# Print the parsed help of command file $1 run with arguments $2…:
#   s<TAB><name>            a subcommand
#   p<TAB><name>            a fixed value for the first word
#   o<TAB><flag><TAB>v|-    an option, taking a value (v) or not
#   l<TAB><flag><TAB><word> a literal value the help shows for an option
#   d<TAB><name>            the subcommand a shorter form stands for (its
#                           usage line before "(the same, shorter)")
#   v<TAB><flag><TAB><ph>   the placeholder an option's value shows (<file>)
#   u<TAB><n><TAB><ph>      the placeholder at positional place n of a usage
#                           line (- for a literal word there), * for a
#                           repeating last one (<snap>...)
_cp_help() {
    # IDIOT_COMPLETE_MEMO (tests/unit/complete-all.sh): a directory where
    # each page's parse is kept, so a sweep parses each help once
    if [ -n "${IDIOT_COMPLETE_MEMO:-}" ]; then
        _cph_k="${IDIOT_COMPLETE_MEMO}/$(printf '%s' "$*" | cksum | cut -d ' ' -f 1)"
        if [ ! -f "${_cph_k}" ]; then
            IDIOT_COMPLETE_MEMO='' _cp_help "$@" >"${_cph_k}.$$" && mv -f "${_cph_k}.$$" "${_cph_k}"
        fi
        cat "${_cph_k}"
        return 0
    fi
    _cph_f="${1}"
    shift
    # the words of the command's path in its usage lines: idiot, the cmd/
    # path, the subcommands
    _cph_rel="${_cph_f#"${IDIOT_ROOT}/cmd/"}"
    _cph_pw=$(($(printf '%s' "${_cph_rel}" | tr '/' '\n' | wc -l) + 2 + $#))
    # a time limit when timeout can run here (confined, it can't)
    _cph_t=''
    timeout 2 true 2>/dev/null && _cph_t='timeout 2'
    # shellcheck disable=SC2086 # _cph_t is empty or two words
    NO_COLOR=1 IDIOT_ROOT="${IDIOT_ROOT}" ${_cph_t} "${_cph_f}" "$@" --help 2>&1 >/dev/null </dev/null |
        awk -v pw="${_cph_pw}" '
        # the positional places of a usage line, after its pw path words:
        # options and their values are not places
        function usage(line,   n, t, j, w, pos, skip, ph) {
            n = split(line, t, /[ \t]+/)
            pos = 0; skip = 0
            for (j = pw + 1; j <= n; j++) {
                w = t[j]
                if (w == "" || w == "|" || w == "[options]" || w ~ /^\(the$/) { if (w ~ /^\(the$/) break; continue }
                if (skip) { skip = 0; continue }
                if (w ~ /^[[(]*-/) {
                    if (w !~ /[])>]$/ && j < n && t[j + 1] ~ /^</) skip = 1
                    continue
                }
                pos++
                if (w ~ /</) {
                    ph = w; sub(/^[[(]+/, "", ph); sub(/[])]+$/, "", ph)
                    print "u\t" pos "\t" ph
                    if (w ~ /\.\.\./) print "u\t*\t" ph
                } else print "u\t" pos "\t-"
            }
        }
        # a group page: its usage names <subcommand>
        /<subcommand>/ { grp = 1 }
        # the shorter form: the explicit form is the usage line just before
        /^Usage: / { split($0, uw, " "); prev3 = uw[4]; inu = 1; usage(substr($0, 8)); next }
        /\(the same, shorter\)/ { if (prev3 ~ /^[a-z][a-z0-9-]*$/) print "d\t" prev3; prev3 = ""; next }
        inu && /^       idiot / { l = $0; sub(/^ +/, "", l); usage(l); next }
        inu && /^$/ { inu = 0 }
        # a heading: a line that does not start with a space
        /^[^ ]/ { h = $0; sub(/:.*/, "", h); next }
        /^  [^ ]/ {
            line = substr($0, 3)
            i = index(line, "  ")
            name = (i ? substr(line, 1, i - 1) : line)
            # the description column: 16 for help_command, 24 for help_option
            rest = substr(line, length(name) + 1)
            col = 2 + length(name) + match(rest, /[^ ]/)
            if (name ~ /^-/) {
                n = split(name, t, /[ ,]+/)
                takes = 0; k = 0; ph = ""
                for (j = 1; j <= n; j++) {
                    if (t[j] ~ /^-/) { f[++k] = t[j] }
                    else if (t[j] == "/" || t[j] == "|" || t[j] == "") { }
                    else if (t[j] ~ /^[<[]/) { takes = 1; if (ph == "") ph = t[j] }
                    # a literal value: a plain word, never part of a
                    # placeholder (<name>[=<channel>][,optional])
                    else if (t[j] ~ /^[a-z0-9][a-z0-9._-]*$/) { takes = 1; lit[t[j]] = 1 }
                    else { takes = 1 }
                }
                for (j = 1; j <= k; j++) {
                    print "o\t" f[j] "\t" (takes ? "v" : "-")
                    if (ph != "") print "v\t" f[j] "\t" ph
                    for (lv in lit) print "l\t" f[j] "\t" lv
                }
                delete lit
            } else if (col <= 18) {
                split(name, nm, " ")
                if (nm[1] !~ /^[a-z][a-z0-9-]*$/) next
                if (h ~ /[Ss]ubcommands/ || (grp && h !~ /^(Options|Environment|Examples?)$/)) print "s\t" nm[1]
                else print "p\t" nm[1]
            }
        }'
}

# The plain (not hidden) files in directory $1, one per line.
_cp_names() {
    [ -d "${1}" ] || return 0
    for _cpn in "${1}"/*; do
        [ -f "${_cpn}" ] && printf '%s\n' "${_cpn##*/}"
    done
    return 0
}

# The commands of cmd/ directory $1: its files and groups (directories).
_cp_cmds() {
    for _cpn in "${1}"/*; do
        [ -e "${_cpn}" ] && printf '%s\n' "${_cpn##*/}"
    done
    return 0
}

# The first column of data file $1 (share/kernels/…), without # lines.
_cp_column() {
    awk '!/^#/ && NF { print $1 }' "${1}" 2>/dev/null
    return 0
}

# A comma-separated list: print <prefix><item> for each item (the
# arguments after the word $1) not already in the prefix, the part of $1 up
# to and including its last comma.
_cp_list() {
    _cpl_w="${1}"
    shift
    case "${_cpl_w}" in
    *,*) _cpl_p="${_cpl_w%,*}," ;;
    *) _cpl_p='' ;;
    esac
    for _cpl_i in "$@"; do
        case ",${_cpl_p}" in
        *",${_cpl_i},"*) ;;
        *) printf '%s%s\n' "${_cpl_p}" "${_cpl_i}" ;;
        esac
    done
    return 0
}

# Print the values for command path $1 (words joined by spaces) at key $2:
# an option (--cred) or a position (#1, #2, …), or `:files`, or nothing
# when the position takes nothing idiot knows. $3 is the command's first
# positional word, if any (the snap, for --channel); $4 the word being
# completed (for comma-separated lists). complete_words filters and sorts
# what this prints.
complete_values() {
    case "${1}:${2}" in
    # snaps and their channels: what idiot's store commands have seen in
    # the active store (snapcache.sh); never files
    # a snap's components: <snap>+<component>, or the second word
    "store check:#1")
        include snapcache.sh
        case "${4}" in
        *+*)
            _cpc_s="${4%%+*}"
            snapcache_components "${_cpc_s}" | sed "s/^/${_cpc_s}+/"
            ;;
        *) snapcache_snaps ;;
        esac
        ;;
    "store check:#2")
        case "${3}" in
        *+*) ;;
        *)
            include snapcache.sh
            snapcache_components "${3}"
            ;;
        esac
        ;;
    "store channels:#1" | "store tracks:#1" | "store metrics:#1" | "store browse:#"*)
        include snapcache.sh
        snapcache_snaps
        ;;
    "store check:--channel")
        include snapcache.sh
        printf '%s\n' stable candidate beta edge
        snapcache_channels "${3%%+*}"
        ;;
    *:--cred | "auth use:#1" | "auth remove:#1" | "auth export:#1" | "auth bind:#1")
        _cp_names "${IDIOT_AUTH_DIR:-${IDIOT_DATA_HOME}/auth}"
        ;;
    "store use:#1" | "store remove:#1")
        _cp_names "${IDIOT_STORES_DIR:-${IDIOT_DATA_HOME}/stores}"
        ;;
    # examples: the built-in and saved names (and example's own subcommands,
    # since the table wins over the help for a first word)
    "example:#1" | "example clone:#1" | "example update:#1" | "example drop:#1")
        [ "${1}" != example ] || printf '%s\n' clone list add remove drop update
        _cp_names "${IDIOT_DATA_DIR:-${IDIOT_ROOT}/share}/examples"
        _cp_names "${IDIOT_EXAMPLES_DIR:-${IDIOT_DATA_HOME}/examples}"
        ;;
    "example remove:#1") _cp_names "${IDIOT_EXAMPLES_DIR:-${IDIOT_DATA_HOME}/examples}" ;;
    "model remove:#1" | "model update:#"*)
        _cpm="${IDIOT_MODELS_DIR:-${IDIOT_DATA_HOME}/models}"
        for _cpn in "${_cpm}"/*; do
            [ -d "${_cpn}" ] && printf '%s\n' "${_cpn##*/}"
        done
        ;;
    # idiot pkg's installed packages, and its sources
    "pkg remove:#"* | "pkg files:#1" | "pkg show:#1")
        awk -F '\t' 'NF { print $1 }' "${IDIOT_PKG_DIR:-${IDIOT_DATA_HOME}/pkg}/state/installed" 2>/dev/null
        ;;
    "pkg source remove:#1")
        for _cpn in "${IDIOT_PKG_DIR:-${IDIOT_DATA_HOME}/pkg}/sources"/*; do
            [ -d "${_cpn}" ] && printf '%s\n' "${_cpn##*/}"
        done
        ;;
    # the snaps a model's writer proposes (for this host's architecture)
    "assertion new:--no-snap")
        include arch.sh
        include assertion.sh
        # shellcheck disable=SC2034 # as_essentials reads it
        as_arch="$(uname_to_snap_arch)"
        as_essentials core26 | awk 'NF >= 2 { print $2 }'
        ;;
    "profile use:#1" | "profile remove:#1")
        _cp_names "${IDIOT_PROFILES_DIR:-${IDIOT_DATA_HOME}/profiles}"
        ;;
    vm*:--name | "inspect state:--name" | "inspect image:--name" | "assertion new:--name" | \
        "vm stop:#1" | "vm reset:#1" | "vm delete:#1" | "vm console:#1" | "vm control:#1" | \
        "vm vars:#1" | "vm tpm:#1")
        _cpv="${IDIOT_VM_DIR:-${IDIOT_DATA_HOME}/vm}"
        [ -d "${_cpv}" ] || return 0
        for _cpn in "${_cpv}"/*; do
            [ -f "${_cpn}/vm.conf" ] && printf '%s\n' "${_cpn##*/}"
        done
        ;;
    # comma-separated lists: the last item
    "store browse:--arch")
        include arch.sh
        # shellcheck disable=SC2086 # the architectures, one per word
        _cp_list "${4}" ${STORE_ARCHES}
        ;;
    "auth add:--permissions")
        include creds.sh
        # shellcheck disable=SC2046 # the permissions, one per word
        _cp_list "${4}" $(printf '%s\n' "${STORE_PERMISSIONS}" | cut -f1)
        ;;
    "profile save:--fields")
        include profiles.sh
        # shellcheck disable=SC2086 # the fields, one per word
        _cp_list "${4}" ${PROFILE_FIELDS}
        ;;
    # cmd/prompt's FIELDS (a command file can't be sourced)
    "prompt:--format") _cp_list "${4}" store arch cred lp profile ;;
    # idiot image define's fixed choices (share/imagedef.sh, the boards file)
    "image define:--arch" | "image define:--class" | "image define:--series")
        include imagedef.sh
        case "${2}" in
        --arch) _cpd="${IMAGEDEF_ARCHES}" ;;
        --class) _cpd="${IMAGEDEF_CLASSES}" ;;
        *) _cpd="${IMAGEDEF_SERIES}" ;;
        esac
        # shellcheck disable=SC2086 # the choices, one per word
        printf '%s\n' ${_cpd}
        ;;
    "image define:--board") awk -F '\t' '!/^#/ && NF >= 6 { print $1 }' "${IDIOT_ROOT}/share/imagedefs/boards" ;;
    "image define:--gadget") printf ':files\n' ;;
    *:--arch | "arch set:#1")
        include arch.sh
        # shellcheck disable=SC2086 # the architectures, one per word
        printf '%s\n' ${STORE_ARCHES}
        ;;
    "auth keys:#1") printf 'register\n' ;;
    "auth keys register:#1" | "auth keys:#2")
        snap keys 2>/dev/null | awk 'NR > 1 && NF >= 2 { print $1 }'
        ;;
    "inspect state:--view") printf '%s\n' snaps connections changes systems tree ;;
    "assertion new:#1") printf '%s\n' model system-user validation-set confdb-schema confdb-control ;;
    # a file, or a type the store serves by key
    "assertion edit:#1") printf '%s\n' model validation-set confdb-schema ;;
    "image build:--validation") printf '%s\n' enforce ignore ;;
    "assertion list:#1") printf '%s\n' validation-set confdb-schema ;;
    "assertion fetch:#1")
        printf '%s\n' account account-key store model snap-declaration snap-revision \
            validation-set serial system-user snap-resource-revision snap-resource-pair \
            confdb-schema
        ;;
    # assertion fetch's keys: what idiot has seen (assertcache.sh); never
    # a store request
    "assertion fetch:#2")
        include creds.sh
        include stores.sh
        include assertcache.sh
        case "${3}" in
        account-key)
            snap keys 2>/dev/null | awk 'NR > 1 && NF >= 2 { print $1 }'
            if [ -n "${UBUNTU_STORE_ID:-}" ] &&
                _cpf_b="$(assertcache_store_brand "${UBUNTU_STORE_ID}")"; then
                assertcache_get "brand/${_cpf_b}" signing-keys | cut -f 1
            fi
            ;;
        model) _cp_fetch_models ;;
        validation-set)
            for _cpf_d in "${IDIOT_CACHE_DIR}/complete/account"/*; do
                [ -f "${_cpf_d}/validation-sets" ] || continue
                awk -v a="${_cpf_d##*/}" '{ print a "/" $0 }' "${_cpf_d}/validation-sets"
            done
            ;;
        esac
        ;;
    "store members:--role") printf '%s\n' admin review view access ;;
    "store browse:--confinement") printf '%s\n' strict classic devmode ;;
    "assertion new:--for") printf '%s\n' 1h 8h 1d 1w 30d ;;
    "store browse:--type") printf '%s\n' app base gadget kernel snapd os ;;
    "kernel:--series" | "kernel:#1") _cp_column "${IDIOT_ROOT}/share/kernels/series" ;;
    "kernel:--flavour" | "kernel:#2") _cp_column "${IDIOT_ROOT}/share/kernels/flavours" ;;
    "store metrics:--metric") printf '%s\n' channel version os country arch device-change ;;
    "run:#1")
        for _cpn in "${IDIOT_ROOT}/share/components"/*; do
            [ -f "${_cpn}" ] && cat "${_cpn}"
        done
        ;;
    # a snap or a .snap file: files (the store's names aren't known here)
    "vm install:#"* | "image build:--snap") printf ':files\n' ;;
    # an option the help shows with a placeholder, but takes nothing a file
    # or idiot's state could give
    "vm snapshot "*:#1)
        :
        ;;
    # anything else: files when the help's placeholder names one
    *) printf ':maybe\n' ;;
    esac
}

# fetch model's keys: for each name the brand can go by (a saved login, a
# saved store with a recorded brand, else a brand's account ID),
# <name>/<model> for each model seen for that brand, or <name>/ when none
# has been.
_cp_fetch_models() {
    _cpm_names="$(
        assertcache_logins | awk -F '\t' '{ print $3 "\t" $1 }'
        for _cpm_f in "${IDIOT_STORES_DIR}"/*; do
            [ -f "${_cpm_f}" ] || continue
            _cpm_b="$(assertcache_store_brand "$(cat "${_cpm_f}")")" &&
                printf '%s\t%s\n' "${_cpm_f##*/}" "${_cpm_b}"
        done
    )"
    # a brand seen with no friendlier name: by its account ID
    for _cpm_d in "${IDIOT_CACHE_DIR}/complete/brand"/*; do
        [ -f "${_cpm_d}/models" ] || continue
        printf '%s\n' "${_cpm_names}" | awk -F '\t' -v b="${_cpm_d##*/}" '$2 == b { f = 1 } END { exit f }' &&
            _cpm_names="${_cpm_names}
${_cpm_d##*/}	${_cpm_d##*/}"
    done
    printf '%s\n' "${_cpm_names}" | while IFS="$(printf '\t')" read -r _cpm_n _cpm_b; do
        [ -n "${_cpm_n}" ] || continue
        _cpm_m="$(assertcache_get "brand/${_cpm_b}" models)"
        if [ -n "${_cpm_m}" ]; then
            printf '%s\n' "${_cpm_m}" | awk -v n="${_cpm_n}" '{ print n "/" $0 }'
        else
            printf '%s/\n' "${_cpm_n}"
        fi
    done
}

# Succeed when a placeholder on stdin names a file: file, dir, image,
# disk, src or dst in it, or a .img, .json or .model name.
_cp_fileish() {
    tr '[:upper:]' '[:lower:]' | grep -Eq 'file|dir|image|disk|src|dst|path|\.img|\.json|\.model'
}

# Keep the lines on stdin that start with $1, sorted, unique: plain words
# only (letters, digits and . _ / + : = , @ -). bash puts a candidate on
# the command line as it is, so a cached name with anything a shell acts
# on (a space, ; $ ` and the rest) is never offered.
_cp_filter() {
    awk -v p="${1}" '(p == "" || index($0, p) == 1) && /^[A-Za-z0-9._\/+:=,@-]+$/' | sort -u
}

# shellcheck disable=SC2154 # _cw_cur, _cw_w and _cw_prev are set by eval
complete_words() {
    [ "$#" -gt 0 ] || set -- ''
    # the word being completed, and the words before it
    _cw_n=$#
    eval "_cw_cur=\${${_cw_n}}"
    _cw_dir="${IDIOT_ROOT}/cmd"
    _cw_path=''
    _cw_i=1
    # walk into the directories the words name
    while [ "${_cw_i}" -lt "${_cw_n}" ]; do
        eval "_cw_w=\${${_cw_i}}"
        case "${_cw_w}" in
        '' | .* | */* | -*) break ;;
        esac
        [ -e "${_cw_dir}/${_cw_w}" ] || break
        _cw_dir="${_cw_dir}/${_cw_w}"
        _cw_path="${_cw_path:+${_cw_path} }${_cw_w}"
        _cw_i=$((_cw_i + 1))
        [ -d "${_cw_dir}" ] || break
    done
    if [ -d "${_cw_dir}" ]; then
        # a group: its commands (and nothing for an option)
        case "${_cw_cur}" in -*) return 0 ;; esac
        [ "${_cw_i}" -eq "${_cw_n}" ] || return 0
        _cp_cmds "${_cw_dir}" | _cp_filter "${_cw_cur}"
        return 0
    fi
    [ -f "${_cw_dir}" ] || return 0
    # a command file: walk into its own subcommands, re-reading the help
    _cw_file="${_cw_dir}"
    _cw_subs=''
    _cw_help="$(_cp_help "${_cw_file}")"
    while [ "${_cw_i}" -lt "${_cw_n}" ]; do
        eval "_cw_w=\${${_cw_i}}"
        printf '%s\n' "${_cw_help}" | awk -F '\t' -v w="${_cw_w}" '$1 == "s" && $2 == w { f = 1 } END { exit !f }' ||
            break
        _cw_subs="${_cw_subs:+${_cw_subs} }${_cw_w}"
        _cw_path="${_cw_path} ${_cw_w}"
        _cw_i=$((_cw_i + 1))
        # shellcheck disable=SC2086 # subcommand words, split on purpose
        _cw_help="$(_cp_help "${_cw_file}" ${_cw_subs})"
    done
    # no subcommand typed, but an option or another word: the shorter form
    # (idiot example <repo> --bare) has the options of the subcommand it stands for
    if [ -z "${_cw_subs}" ]; then
        _cw_def="$(printf '%s\n' "${_cw_help}" | awk -F '\t' '$1 == "d" { print $2; exit }')"
        case "${_cw_cur}" in -*) _cw_opt=1 ;; *) _cw_opt=0 ;; esac
        if [ -n "${_cw_def}" ] && { [ "${_cw_i}" -lt "${_cw_n}" ] || [ "${_cw_opt}" = 1 ]; }; then
            _cw_help="$(_cp_help "${_cw_file}" "${_cw_def}")"
            _cw_path="${_cw_path} ${_cw_def}"
        fi
    fi
    # the words after the command: options (with their values) and positions
    _cw_pos=0
    _cw_want=''
    _cw_arg1=''
    while [ "${_cw_i}" -lt "${_cw_n}" ]; do
        eval "_cw_w=\${${_cw_i}}"
        _cw_i=$((_cw_i + 1))
        if [ -n "${_cw_want}" ]; then
            _cw_want=''
            continue
        fi
        case "${_cw_w}" in
        --) _cw_pos=$((_cw_pos + 1)) ;;
        --*=*) ;;
        -*)
            if printf '%s\n' "${_cw_help}" | awk -F '\t' -v w="${_cw_w}" '$1 == "o" && $2 == w && $3 == "v" { f = 1 } END { exit !f }'; then
                _cw_want="${_cw_w}"
            fi
            ;;
        *)
            _cw_pos=$((_cw_pos + 1))
            [ "${_cw_pos}" -ne 1 ] || _cw_arg1="${_cw_w}"
            ;;
        esac
    done
    # the last word before the cursor took a value: this word is it
    eval "_cw_prev=\${$((_cw_n - 1))}"
    if [ "${_cw_n}" -gt 1 ] && [ -n "${_cw_want}" ] && [ "${_cw_prev}" = "${_cw_want}" ]; then
        _cw_lit="$(printf '%s\n' "${_cw_help}" | awk -F '\t' -v w="${_cw_want}" '$1 == "l" && $2 == w { print $3 }')"
        if [ -n "${_cw_lit}" ]; then
            printf '%s\n' "${_cw_lit}" | _cp_filter "${_cw_cur}"
            return 0
        fi
        _cw_vals="$(complete_values "${_cw_path}" "${_cw_want}" "${_cw_arg1}" "${_cw_cur}")"
        if [ "${_cw_vals}" = :maybe ]; then
            _cw_vals=''
            [ "${_cw_want}" != -o ] &&
                ! printf '%s\n' "${_cw_help}" | awk -F '\t' -v w="${_cw_want}" '$1 == "v" && $2 == w { print $3 }' |
                _cp_fileish || _cw_vals=:files
        fi
        case "${_cw_vals}" in
        :files) printf ':files\n' ;;
        *) [ -z "${_cw_vals}" ] || printf '%s\n' "${_cw_vals}" | _cp_filter "${_cw_cur}" ;;
        esac
        return 0
    fi
    case "${_cw_cur}" in
    -*)
        printf '%s\n' "${_cw_help}" | awk -F '\t' '$1 == "o" { print $2 }' | _cp_filter "${_cw_cur}"
        return 0
        ;;
    esac
    _cw_pos=$((_cw_pos + 1))
    _cw_vals="$(complete_values "${_cw_path}" "#${_cw_pos}" "${_cw_arg1}" "${_cw_cur}")"
    if [ "${_cw_vals}" = :maybe ]; then
        _cw_vals=''
        # the placeholders at this place in any usage line, or a repeating last one
        _cw_ph="$(printf '%s\n' "${_cw_help}" | awk -F '\t' -v n="${_cw_pos}" '
            $1 == "u" && $2 == n { print $3; f = 1 }
            $1 == "u" && $2 == "*" { rep = rep $3 "\n" }
            $1 == "u" && $2 ~ /^[0-9]+$/ && $2 + 0 > max { max = $2 + 0 }
            END { if (!f && n > max) printf "%s", rep }')"
        ! printf '%s\n' "${_cw_ph}" | _cp_fileish || _cw_vals=:files
    fi
    # the first word: the table's values, else the command's subcommands or
    # fixed values from its help, else the table's :files or nothing
    if [ "${_cw_pos}" -eq 1 ]; then
        case "${_cw_vals}" in
        '' | :files)
            _cw_first="$(printf '%s\n' "${_cw_help}" | awk -F '\t' '$1 == "s" || $1 == "p" { print $2 }')"
            if [ -n "${_cw_first}" ]; then
                printf '%s\n' "${_cw_first}" | _cp_filter "${_cw_cur}"
                return 0
            fi
            ;;
        esac
    fi
    case "${_cw_vals}" in
    :files) printf ':files\n' ;;
    *) [ -z "${_cw_vals}" ] || printf '%s\n' "${_cw_vals}" | _cp_filter "${_cw_cur}" ;;
    esac
    return 0
}
