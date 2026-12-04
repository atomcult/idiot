# shellcheck shell=sh
# share/pkg.sh - idiot pkg: Ubuntu archive packages in a per-user prefix
# Source this file; do not execute directly.
#
# The snap's pkg component (idiot+pkg) ships its base's release pocket
# (resolute, for core26) as idiot's index (share/pkg/release.idx.xz,
# share/pkg/source) with dpkg-deb and patchelf; -updates and -security are
# fetched live, checked with gpgv against the Ubuntu archive keyring the
# snap ships, and merged with it, every version kept. Packages resolve
# against what the base ships (its dpkg.yaml), unpack with the component's
# dpkg-deb (no maintainer scripts), are patched like the components
# (libexec/patchelf-host) and get a launcher each in pkg/bin.
#
#   ${IDIOT_PKG_DIR}     root/ (unpacked files), bin/ (launchers),
#                        state/installed (index line + asked|dep),
#                        state/files/<pkg>, state/alt/<pkg>, state/base,
#                        state/series (the suite they came from),
#                        .lock (flock'd while packages change; the pid),
#                        stage/ (a change being made; with stage/commit,
#                        one pkg_finish completes, by the next command if
#                        this one is stopped)
#   ${IDIOT_PKG_CACHE}   lists/<suite>-<pocket>/ (verified InRelease text,
#                        <comp>.xz, <comp>.sha256, when), merged.idx(.key),
#                        debs/, series/<suite>-<pocket>-<arch>/ (any
#                        series' -updates/-security for inspect snap
#                        --packages, pkg_series_lists: never merged, never
#                        pruned by pkg_refresh)

IDIOT_PKG_DIR="${IDIOT_PKG_DIR:-${IDIOT_DATA_HOME}/pkg}"
IDIOT_PKG_CACHE="${IDIOT_PKG_CACHE:-${IDIOT_CACHE_DIR}/pkg}"
# the pkg component's root (nothing for a source install) and its indexes
PKG_COMP=''
[ -z "$(snap_root)" ] || PKG_COMP="$(snap_components_root)/pkg"
PKG_SHARE="${PKG_COMP:-${IDIOT_ROOT}}/share/pkg"
PKG_BASE="${IDIOT_BASE_DIR}"
PKG_POCKETS='updates security'
# Ubuntu's components (a source's come from its own source file)
PKG_COMPONENTS='main restricted universe multiverse'

# Die unless idiot pkg can work here: the snap, with its pkg component.
pkg_require_snap() {
    [ -n "$(snap_root)" ] || die "idiot pkg comes with the snap (snap install idiot)"
    [ -f "${PKG_SHARE}/release.idx.xz" ] ||
        die "idiot pkg needs its component — install it with: snap install $(snap_instance)+pkg"
}

# The pkg component's copy of tool $1 (dpkg-deb, patchelf), else
# tool_path's (the host's, then any component's); fails without one.
pkg_tool() {
    if [ -n "${PKG_COMP}" ] && [ -x "${PKG_COMP}/usr/bin/${1}" ]; then
        printf '%s' "${PKG_COMP}/usr/bin/${1}"
    else
        tool_path "${1}"
    fi
}

# Value of key $1 in share/pkg/source (archive, snapshot, timestamp, arch).
pkg_source() {
    awk -F= -v k="${1}" '$1 == k { print substr($0, length(k) + 2); exit }' \
        "${PKG_SHARE}/source"
}

# The suite the index is for (resolute).
pkg_suite() {
    pkg_source suite
}

# --- package sources: ${IDIOT_PKG_DIR}/sources/<id>/{source,keyring.gpg}

# The directory id of source $1 (ppa:deadsnakes/ppa -> ppa-deadsnakes-ppa).
pkg_src_id() {
    printf '%s' "${1}" | tr ':/' '--'
}

# Every source's name, one per line.
pkg_src_names() {
    for _psn in "${IDIOT_PKG_DIR}"/sources/*/source; do
        [ -f "${_psn}" ] || continue
        awk -F= '$1 == "name" { print substr($0, 6); exit }' "${_psn}"
    done
}

# Value of key $2 of source $1 (url, suite, components, fingerprint, kind).
pkg_src_get() {
    awk -F= -v k="${2}" '$1 == k { print substr($0, length(k) + 2); exit }' \
        "${IDIOT_PKG_DIR}/sources/$(pkg_src_id "${1}")/source" 2>/dev/null
}

# Succeed if source $1 exists.
pkg_src_exists() {
    [ -f "${IDIOT_PKG_DIR}/sources/$(pkg_src_id "${1}")/source" ]
}

# The dpkg-deb idiot pkg uses: the pkg component's (core26 has none),
# else the host's.
pkg_dpkg_deb() {
    pkg_tool dpkg-deb
}

# Where the index lines of the local .deb files a command was given go
# (pkg_name_args writes them, pkg_resolve reads them): one file per command
# ($$ is the command's, in its subshells too), so pkg show, which takes no
# lock, never touches an install's. pkg_resolve and pkg_unlock remove it.
PKG_LOCAL_IDX="${IDIOT_PKG_CACHE}/local.$$.idx"

# The index line (with the pocket src:local) of local .deb file $1, or die
# naming it when it isn't a binary package for this architecture.
pkg_local_line() {
    _pll_f="$(readlink -f "${1}")"
    _pll_d="$(pkg_dpkg_deb)" || missing_tool dpkg-deb "install the dpkg package"
    "${_pll_d}" -I "${_pll_f}" >/dev/null 2>&1 || die "${1} isn't a .deb package"
    _pll_f1() { "${_pll_d}" -f "${_pll_f}" "${1}" 2>/dev/null | head -n 1 | tr '\t' ' '; }
    _pll_name="$(_pll_f1 Package)"
    _pll_arch="$(_pll_f1 Architecture)"
    [ -n "${_pll_name}" ] && [ -n "$(_pll_f1 Version)" ] || die "${1} has no package name or version"
    case "${_pll_arch}" in
    all | "$(pkg_source arch)") ;;
    *) die "${1} is for ${_pll_arch:-no architecture}, not $(pkg_source arch)" ;;
    esac
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\tlocal\t%s\tsrc:local\n' \
        "${_pll_name}" "$(_pll_f1 Version)" "${_pll_arch}" \
        "$("${_pll_d}" -f "${_pll_f}" Depends 2>/dev/null | tr '\n' ' ')" \
        "$("${_pll_d}" -f "${_pll_f}" Pre-Depends 2>/dev/null | tr '\n' ' ')" \
        "$("${_pll_d}" -f "${_pll_f}" Provides 2>/dev/null | tr '\n' ' ')" \
        "${_pll_f}" "$(sha256sum "${_pll_f}" | cut -d' ' -f1)" "$(wc -c <"${_pll_f}" | tr -d ' ')" \
        "$(_pll_f1 Description)"
}

# The resolver's arguments for the names a user gave install or show
# (plain names, <source>/<name>, --from <source> <name>..., a local .deb),
# one word per line; dies on an unknown source or a bad .deb. A local .deb's
# index line goes to PKG_LOCAL_IDX.
pkg_name_args() {
    _pna_from=''
    mkdir -p "${IDIOT_PKG_CACHE}"
    : >"${PKG_LOCAL_IDX}"
    while [ $# -gt 0 ]; do
        case "${1}" in
        *.deb)
            if [ -f "${1}" ]; then
                _pna_line="$(pkg_local_line "${1}")" || exit 1
                printf '%s\n' "${_pna_line}" >>"${PKG_LOCAL_IDX}"
                printf -- '--from\nlocal=%s\n' "${_pna_line%%"$(printf '\t')"*}"
                shift
                continue
            fi
            ;;
        esac
        case "${1}" in
        --from)
            [ $# -ge 2 ] || die "--from needs a source"
            _pna_from="${2}"
            pkg_src_exists "${_pna_from}" ||
                die "no source '${_pna_from}' — see: idiot pkg source list"
            shift
            ;;
        */*)
            _pna_s="${1%/*}"
            pkg_src_exists "${_pna_s}" || die "no source '${_pna_s}' — see: idiot pkg source list"
            printf -- '--from\n%s=%s\n' "${_pna_s}" "${1##*/}"
            ;;
        -*) die "unknown option: ${1}" ;;
        *)
            if [ -n "${_pna_from}" ]; then
                printf -- '--from\n%s=%s\n' "${_pna_from}" "${1}"
            else
                printf '%s\n' "${1}"
            fi
            ;;
        esac
        shift
    done
}

# The suite the installed packages came from: state/series, or noble for a
# prefix the core24 build made (it wrote none). Nothing when none are
# installed.
pkg_installed_series() {
    [ -s "${IDIOT_PKG_DIR}/state/installed" ] || return 0
    if [ -f "${IDIOT_PKG_DIR}/state/series" ]; then
        cat "${IDIOT_PKG_DIR}/state/series"
    else
        printf 'noble\n'
    fi
}

# Succeed when installed packages came from another suite than the index.
pkg_series_old() {
    _pso="$(pkg_installed_series)"
    [ -n "${_pso}" ] && [ "${_pso}" != "$(pkg_suite)" ]
}

# Say (once per command) that the packages are from an earlier suite.
pkg_series_note() {
    pkg_series_old || return 0
    say "${YELLOW}Your idiot pkg packages were installed for $(pkg_installed_series);" \
        "this idiot uses $(pkg_suite) — run: idiot pkg upgrade${RESET}"
}

# Die when the packages are from an earlier suite: $1 is the command.
pkg_series_refuse() {
    pkg_series_old || return 0
    die "your packages were installed for $(pkg_installed_series): run" \
        "idiot pkg upgrade (it reinstalls them for $(pkg_suite)) before idiot pkg ${1}"
}

# The base's package list (core26: dpkg.yaml; core24: dpkg.list).
pkg_base_list() {
    if [ -f "${PKG_BASE}/usr/share/snappy/dpkg.yaml" ]; then
        printf '%s' "${PKG_BASE}/usr/share/snappy/dpkg.yaml"
    else
        printf '%s' "${PKG_BASE}/usr/share/snappy/dpkg.list"
    fi
}

# The arch triplet for the snap arch in share/pkg/source.
pkg_triplet() {
    case "$(pkg_source arch)" in
    amd64) printf 'x86_64-linux-gnu' ;;
    arm64) printf 'aarch64-linux-gnu' ;;
    armhf) printf 'arm-linux-gnueabihf' ;;
    riscv64) printf 'riscv64-linux-gnu' ;;
    *) return 1 ;;
    esac
}

# The base's dynamic loader for the snap's architecture (what patched
# programs and the non-PIE wrappers run), for idiot doctor's --list.
pkg_loader() {
    case "$(pkg_triplet)" in
    x86_64-*) printf '%s/lib64/ld-linux-x86-64.so.2' "${IDIOT_BASE_DIR}" ;;
    aarch64-*) printf '%s/lib/ld-linux-aarch64.so.1' "${IDIOT_BASE_DIR}" ;;
    arm-*) printf '%s/lib/ld-linux-armhf.so.3' "${IDIOT_BASE_DIR}" ;;
    riscv64-*) printf '%s/lib/ld-linux-riscv64-lp64d.so.1' "${IDIOT_BASE_DIR}" ;;
    *) return 1 ;;
    esac
}

# Path of one of idiot's scripts in libexec (patchelf-host, relink); in a
# source tree, snap/local.
pkg_script() {
    for _ps in "${IDIOT_ROOT}/libexec/${1}" "${IDIOT_ROOT}/snap/local/${1}"; do
        if [ -x "${_ps}" ]; then
            printf '%s' "${_ps}"
            return 0
        fi
    done
    return 1
}

# Take the lock for changing packages, or die naming the pid that holds
# it: a flock on ${IDIOT_PKG_DIR}/.lock, held on descriptor 9 for the
# command's life, so the kernel drops it when the command ends however it
# ends (nothing to take over). Cleans up on exit.
pkg_lock() {
    require flock "install util-linux"
    mkdir -p "${IDIOT_PKG_DIR}"
    exec 9>>"${IDIOT_PKG_DIR}/.lock" || die "can't lock ${IDIOT_PKG_DIR}"
    if ! flock -n 9; then
        _pl_pid="$(cat "${IDIOT_PKG_DIR}/.lock" 2>/dev/null)" || _pl_pid=''
        # a stopped command's children (a download) hold it until they end
        if [ -n "${_pl_pid}" ] && ! kill -0 "${_pl_pid}" 2>/dev/null; then
            die "an interrupted idiot pkg command (pid ${_pl_pid}) left a download or unpack running — try again in a moment"
        fi
        die "another idiot pkg command is running${_pl_pid:+ (pid ${_pl_pid})}"
    fi
    printf '%s\n' "$$" >"${IDIOT_PKG_DIR}/.lock"
    # an older idiot's lock directory
    rm -rf "${IDIOT_PKG_DIR:?}/lock"
    trap 'pkg_unlock' EXIT
    trap 'pkg_unlock; exit 130' INT TERM
    # a change an earlier command committed but didn't finish
    if [ -f "${IDIOT_PKG_DIR}/stage/commit" ]; then
        say "${DIM}Finishing an interrupted idiot pkg change${RESET}"
        pkg_finish
    else
        rm -rf "${IDIOT_PKG_DIR:?}/stage"
    fi
}

# On exit: an uncommitted stage goes (nothing installed changed); a
# committed one is kept for the next command to finish (pkg_lock).
pkg_unlock() {
    [ -f "${IDIOT_PKG_DIR}/stage/commit" ] || rm -rf "${IDIOT_PKG_DIR:?}/stage"
    # where an older idiot staged
    rm -rf "${IDIOT_PKG_CACHE:?}/stage"
    rm -f "${PKG_LOCAL_IDX:?}"
}

# Succeed if an idiot pkg command holds the lock (for idiot clean).
pkg_locked() {
    [ -f "${IDIOT_PKG_DIR}/.lock" ] && command -v flock >/dev/null 2>&1 || return 1
    (
        exec 9>>"${IDIOT_PKG_DIR}/.lock" 2>/dev/null || exit 1
        ! flock -n 9
    )
}

# Say once when the base has changed since the packages were resolved
# (a new suite says so itself: pkg_series_note).
pkg_base_note() {
    pkg_series_note
    ! pkg_series_old || return 0
    [ -f "${IDIOT_PKG_DIR}/state/base" ] || return 0
    _pbn_now="$(readlink -f "${PKG_BASE}" 2>/dev/null)" || return 0
    _pbn_was="$(cat "${IDIOT_PKG_DIR}/state/base")"
    [ "${_pbn_now}" = "${_pbn_was}" ] && return 0
    say "${YELLOW}${IDIOT_BASE} has changed since your packages were installed" \
        "(${_pbn_was##*/} → ${_pbn_now##*/}) — run: idiot pkg upgrade${RESET}"
}

# The index to resolve against: the merged one, merged again from the
# verified lists when it's out of date (after source remove or clean pkg:
# no network needed), else the release index alone.
pkg_index() {
    if pkg_merge 2>/dev/null; then
        printf '%s' "${IDIOT_PKG_CACHE}/merged.idx"
    else
        printf '%s' "${PKG_SHARE}/release.idx.xz"
    fi
}

# Merge the release index and each verified list into merged.idx, unless
# merged.key says it's current. Fetches nothing (pkg_refresh does).
pkg_merge() {
    _pm_key="$(_pkg_merge_key)"
    if [ -f "${IDIOT_PKG_CACHE}/merged.idx" ] &&
        [ "$(cat "${IDIOT_PKG_CACHE}/merged.key" 2>/dev/null)" = "${_pm_key}" ]; then
        return 0
    fi
    _pm_helper="$(helper_path idiot-helper)" || return 1
    _pm_series="$(pkg_suite)"
    set --
    for _pm_pocket in ${PKG_POCKETS}; do
        for _pm_comp in ${PKG_COMPONENTS}; do
            _pm_f="${IDIOT_PKG_CACHE}/lists/${_pm_series}-${_pm_pocket}/${_pm_comp}.xz"
            [ -f "${_pm_f}" ] && set -- "$@" "${_pm_pocket}=${_pm_comp}=${_pm_f}"
        done
    done
    for _pm_name in $(pkg_src_names); do
        _pm_l="${IDIOT_PKG_CACHE}/lists/src-$(pkg_src_id "${_pm_name}")"
        for _pm_comp in $(pkg_src_get "${_pm_name}" components); do
            [ -f "${_pm_l}/${_pm_comp}.xz" ] &&
                set -- "$@" "src:${_pm_name}=${_pm_comp}=${_pm_l}/${_pm_comp}.xz"
        done
    done
    mkdir -p "${IDIOT_PKG_CACHE}" || return 1
    _pm_new="$(mktemp "${IDIOT_PKG_CACHE}/merged.idx.XXXXXX")" || return 1
    if ! "${_pm_helper}" pkg-merge "${PKG_SHARE}/release.idx.xz" "$@" >"${_pm_new}"; then
        rm -f "${_pm_new}"
        return 1
    fi
    mv "${_pm_new}" "${IDIOT_PKG_CACHE}/merged.idx" || return 1
    printf '%s\n' "${_pm_key}" >"${IDIOT_PKG_CACHE}/merged.key"
}

# What the merged index is built from: the release index and each verified
# pocket list.
_pkg_merge_key() {
    {
        sha256sum "${PKG_SHARE}/release.idx.xz" | cut -d' ' -f1
        cat "${IDIOT_PKG_CACHE}/lists/$(pkg_suite)"-*/*.sha256 \
            "${IDIOT_PKG_CACHE}"/lists/src-*/*.sha256 2>/dev/null
    } | sha256sum | cut -d' ' -f1
}

# Human size of $1 bytes.
pkg_size() {
    awk -v b="${1}" 'BEGIN {
        if (b >= 1048576) printf "%.1f MB", b / 1048576
        else if (b >= 1024) printf "%d KB", b / 1024
        else printf "%d B", b }'
}

# Fetch and verify the live pockets and every source; keep the last
# verified copy of any that fails, saying so; rebuild the merged index when
# anything changed. $1: "quiet" to say only what's unusual.
pkg_refresh() {
    _pr_quiet="${1:-}"
    helper idiot-helper >/dev/null || exit 1
    _pr_keyring="$(snap_root)/usr/share/keyrings/ubuntu-archive-keyring.gpg"
    [ -f "${_pr_keyring}" ] || die "no Ubuntu archive keyring at ${_pr_keyring}"
    _pr_series="$(pkg_suite)"
    mkdir -p "${IDIOT_PKG_CACHE}/lists"
    # another suite's lists (from before the base changed), or a removed
    # source's, are no use
    for _pr_d in "${IDIOT_PKG_CACHE}"/lists/*; do
        [ -d "${_pr_d}" ] || continue
        case "${_pr_d##*/}" in
        "${_pr_series}"-*) continue ;;
        src-*) [ ! -d "${IDIOT_PKG_DIR}/sources/${_pr_d##*/src-}" ] || continue ;;
        esac
        rm -rf "${_pr_d:?}"
    done
    for _pr_pocket in ${PKG_POCKETS}; do
        pkg_fetch_list "${_pr_series}-${_pr_pocket}" "$(pkg_source archive)" \
            "${_pr_series}-${_pr_pocket}" "${PKG_COMPONENTS}" "${_pr_keyring}" '' \
            "${IDIOT_PKG_CACHE}/lists/${_pr_series}-${_pr_pocket}" "${_pr_quiet}" || :
    done
    for _pr_name in $(pkg_src_names); do
        _pr_id="$(pkg_src_id "${_pr_name}")"
        _pr_sd="${IDIOT_PKG_DIR}/sources/${_pr_id}"
        pkg_fetch_list "${_pr_name}" "$(pkg_src_get "${_pr_name}" url)" \
            "$(pkg_src_get "${_pr_name}" suite)" "$(pkg_src_get "${_pr_name}" components)" \
            "${_pr_sd}/keyring.gpg" "$(pkg_src_get "${_pr_name}" fingerprint)" \
            "${IDIOT_PKG_CACHE}/lists/src-${_pr_id}" "${_pr_quiet}" || :
    done
    pkg_merge || die "couldn't merge the package indexes"
}

# Fetch and verify one suite's lists into directory $7, replacing it only
# when everything checks out: $1 what to call it, $2 the archive URL, $3
# the suite, $4 its components, $5 the keyring that must verify its
# InRelease, $6 the fingerprint that must have signed it (a source's; empty
# for Ubuntu's: its keyring holds only Ubuntu's keys), $8 "quiet". A source
# may lack a component for this architecture; Ubuntu may not. Each index is
# fetched by its SHA256 (by-hash/SHA256/<hash>) when the verified Release
# says Acquire-By-Hash: yes, else (or when that's not found) from its usual
# path; either way it must match the Release's SHA256. Fails, after
# saying so and what's used instead, when it can't. $9: the architecture
# (default: the snap's, pkg_source arch). PKG_FAIL_INSTEAD, when set, is
# what a failure says it does without a verified copy.
pkg_fetch_list() {
    _pf_label="${1}" _pf_url="${2}" _pf_suite="${3}" _pf_comps="${4}"
    _pf_keyring="${5}" _pf_fpr="${6}" _pf_dir="${7}" _pf_quiet="${8:-}"
    _pf_fetch="$(helper idiot-fetch)" || exit 1
    _pf_arch="${9:-$(pkg_source arch)}"
    _pf_new="$(dirname "${_pf_dir}")/.${_pf_dir##*/}.new"
    rm -rf "${_pf_new:?}"
    mkdir -p "${_pf_new}"
    [ -n "${_pf_quiet}" ] || say "Checking ${BOLD}${_pf_label}${RESET}..."
    if ! "${_pf_fetch}" "${_pf_url}/dists/${_pf_suite}/InRelease" \
        "${_pf_new}/InRelease.signed" --max-size 10000000; then
        _pkg_refresh_failed "${_pf_label}" "${_pf_dir}" "could not fetch it" "${_pf_new}" "${PKG_FAIL_INSTEAD:-}"
        return 1
    fi
    if ! pkg_verify "${_pf_keyring}" "${_pf_new}/InRelease.signed" \
        "${_pf_new}/Release" "${_pf_fpr}" >/dev/null; then
        if [ -n "${_pf_fpr}" ]; then
            _pkg_refresh_failed "${_pf_label}" "${_pf_dir}" \
                "its InRelease isn't signed by its key (${_pf_fpr})" "${_pf_new}" "${PKG_FAIL_INSTEAD:-}"
        else
            _pkg_refresh_failed "${_pf_label}" "${_pf_dir}" \
                "its InRelease doesn't verify against the Ubuntu archive keyring" "${_pf_new}" "${PKG_FAIL_INSTEAD:-}"
        fi
        return 1
    fi
    # the suite asked for, and not expired (a signed InRelease of another
    # pocket or series, served in its place, is refused)
    _pf_why="$(_pkg_release_for "${_pf_new}/Release" "${_pf_suite}" "$([ -n "${_pf_fpr}" ] && echo source || echo ubuntu)")"
    if [ -n "${_pf_why}" ]; then
        _pkg_refresh_failed "${_pf_label}" "${_pf_dir}" "${_pf_why}" "${_pf_new}" "${PKG_FAIL_INSTEAD:-}"
        return 1
    fi
    # never go back to an older (replayed) signed index
    if [ -f "${_pf_dir}/Release" ] && [ "$(_pkg_release_date "${_pf_new}/Release")" -lt \
        "$(_pkg_release_date "${_pf_dir}/Release")" ]; then
        _pkg_refresh_failed "${_pf_label}" "${_pf_dir}" \
            "it served an InRelease older than the one already verified" "${_pf_new}" "${PKG_FAIL_INSTEAD:-}"
        return 1
    fi
    _pf_ok=1
    _pf_changed=0
    _pf_any=0
    # by hash when the (verified) Release header offers it: a republish
    # between the InRelease and an index can't change what that URL serves
    _pf_byhash=0
    # (a field of its own: Ubuntu's comes after the checksum lists, whose
    # lines all start with a space)
    awk '/^Acquire-By-Hash: *yes *$/ { f = 1 } END { exit !f }' "${_pf_new}/Release" &&
        _pf_byhash=1
    for _pf_comp in ${_pf_comps}; do
        pkg_comp_ok "${_pf_comp}" || {
            _pkg_refresh_failed "${_pf_label}" "${_pf_dir}" \
                "'${_pf_comp}' isn't a component name" "${_pf_new}" "${PKG_FAIL_INSTEAD:-}"
            return 1
        }
        _pf_path="${_pf_comp}/binary-${_pf_arch}/Packages.xz"
        _pf_want="$(awk -v p="${_pf_path}" '
            /^SHA256:/ { s = 1; next } /^[^ ]/ { s = 0 }
            s && $3 == p { print $1; exit }' "${_pf_new}/Release")"
        if [ -z "${_pf_want}" ]; then
            [ -z "${_pf_fpr}" ] || continue # a source without this arch here
            _pf_ok=0
            break
        fi
        _pf_any=1
        if [ "$(cat "${_pf_dir}/${_pf_comp}.sha256" 2>/dev/null)" = "${_pf_want}" ] &&
            [ -f "${_pf_dir}/${_pf_comp}.xz" ]; then
            cp -p "${_pf_dir}/${_pf_comp}.xz" "${_pf_new}/${_pf_comp}.xz" || _pf_ok=0
        else
            _pf_changed=1
            _pf_rc=2
            case "${_pf_want}" in
            *[!0-9a-f]*) ;;
            *)
                if [ "${_pf_byhash}" -eq 1 ] && [ "${#_pf_want}" -eq 64 ]; then
                    _pf_rc=0
                    "${_pf_fetch}" "${_pf_url}/dists/${_pf_suite}/${_pf_path%/*}/by-hash/SHA256/${_pf_want}" \
                        "${_pf_new}/${_pf_comp}.xz" --sha256 "${_pf_want}" || _pf_rc=$?
                fi
                ;;
            esac
            # not found by hash (or not offered): the usual path, same check
            if [ "${_pf_rc}" -eq 2 ]; then
                _pf_rc=0
                "${_pf_fetch}" "${_pf_url}/dists/${_pf_suite}/${_pf_path}" \
                    "${_pf_new}/${_pf_comp}.xz" --sha256 "${_pf_want}" || _pf_rc=$?
            fi
            [ "${_pf_rc}" -eq 0 ] || _pf_ok=0
        fi
        printf '%s\n' "${_pf_want}" >"${_pf_new}/${_pf_comp}.sha256"
        [ "${_pf_ok}" -eq 1 ] || break
    done
    if [ "${_pf_ok}" -ne 1 ]; then
        _pkg_refresh_failed "${_pf_label}" "${_pf_dir}" "its package lists didn't check out" \
            "${_pf_new}" "${PKG_FAIL_INSTEAD:-}"
        return 1
    fi
    if [ "${_pf_any}" -eq 0 ]; then
        _pkg_refresh_failed "${_pf_label}" "${_pf_dir}" \
            "it has no packages for ${_pf_arch} in ${_pf_comps}" "${_pf_new}" "${PKG_FAIL_INSTEAD:-}"
        return 1
    fi
    rm -f "${_pf_new}/InRelease.signed"
    date -u +%Y%m%dT%H%M%SZ >"${_pf_new}/when"
    rm -rf "${_pf_dir:?}"
    mv "${_pf_new}" "${_pf_dir}"
    if [ -z "${_pf_quiet}" ]; then
        if [ "${_pf_changed}" -eq 1 ]; then
            say "  updated"
        else
            say "  ${DIM}unchanged${RESET}"
        fi
    fi
}

# The primary-key fingerprints of the signatures that count in gpgv's
# status output on stdin, one per line: each signature (split at NEWSIG)
# with GOODSIG and VALIDSIG and none of EXPSIG, EXPKEYSIG, REVKEYSIG,
# BADSIG or ERRSIG. GnuPG gives VALIDSIG for an expired or revoked key's
# signature too, so VALIDSIG alone isn't enough (as apt reads them).
_pkg_good_sigs() {
    awk '
        function flush() { if (good && fpr != "" && !bad) print fpr; good = 0; bad = 0; fpr = "" }
        $1 != "[GNUPG:]" { next }
        $2 == "NEWSIG" { flush(); next }
        $2 == "GOODSIG" { good = 1 }
        $2 == "VALIDSIG" { fpr = $NF }
        $2 == "EXPSIG" || $2 == "EXPKEYSIG" || $2 == "REVKEYSIG" || $2 == "BADSIG" || $2 == "ERRSIG" { bad = 1 }
        END { flush() }'
}

# Verify signed file $2 against keyring $1, writing the signed text to $3;
# with a fingerprint $4, one good signature must be by that key. Succeeds
# only on a good signature (_pkg_good_sigs: gpgv's exit status alone isn't
# enough). Prints the fingerprint: $4, or the first good one.
pkg_verify() {
    _pv_gpgv="$(tool_path gpgv)" || missing_tool gpgv "install the gpgv package"
    _pv_status="$("${_pv_gpgv}" --status-fd 1 --keyring "${1}" --output "${3}" "${2}" \
        2>/dev/null)" || return 1
    _pv_good="$(printf '%s\n' "${_pv_status}" | _pkg_good_sigs)"
    [ -n "${_pv_good}" ] || return 1
    if [ -n "${4:-}" ]; then
        printf '%s\n' "${_pv_good}" | grep -qxF -- "${4}" || return 1
        printf '%s\n' "${4}"
        return 0
    fi
    printf '%s\n' "${_pv_good}" | head -n 1
}

# Why verified Release text $1 isn't the one asked for, suite $2 (for $3:
# ubuntu or source), or nothing when it is: Ubuntu's Suite must be the
# pocket (its Codename is the series for every pocket); a source's Suite
# or Codename must be the suite it was added with, as apt checks (neither
# field: allowed); a Valid-Until in the past is refused for both.
_pkg_release_for() {
    _prf_suite="$(awk '/^Suite:/ { sub(/^Suite: */, ""); print; exit }' "${1}")"
    _prf_code="$(awk '/^Codename:/ { sub(/^Codename: */, ""); print; exit }' "${1}")"
    _prf_until="$(awk '/^Valid-Until:/ { sub(/^Valid-Until: */, ""); print; exit }' "${1}")"
    if [ "${3}" = ubuntu ]; then
        [ "${_prf_suite}" = "${2}" ] || {
            printf 'its InRelease is for %s, not %s' "${_prf_suite:-no suite}" "${2}"
            return 0
        }
    elif [ -n "${_prf_suite}${_prf_code}" ] && [ "${_prf_suite}" != "${2}" ] && [ "${_prf_code}" != "${2}" ]; then
        printf 'its InRelease is for %s, not %s' "${_prf_suite:-${_prf_code}}" "${2}"
        return 0
    fi
    if [ -n "${_prf_until}" ]; then
        _prf_t="$(date -u -d "${_prf_until}" +%s 2>/dev/null)" || _prf_t=''
        if [ -z "${_prf_t}" ] || [ "${_prf_t}" -le "$(date -u +%s)" ]; then
            printf 'its InRelease expired (Valid-Until %s)' "${_prf_until}"
        fi
    fi
}

# Say that pocket or source $1 couldn't be refreshed ($3) and what's used
# instead; $4 is the half-made new copy to drop; $5 what is said without a
# verified copy (default: resolving without it).
_pkg_refresh_failed() {
    [ -z "${4:-}" ] || rm -rf "${4:?}"
    if [ -f "${2}/when" ]; then
        say "${YELLOW}${1}: ${3} — using the copy verified $(cat "${2}/when")${RESET}"
    else
        say "${YELLOW}${1}: ${3} — ${5:-resolving without it}${RESET}"
    fi
}

# Fetch and verify suite $1's -updates and -security lists (all four
# components) for architecture $2 into ${IDIOT_PKG_CACHE}/series/<suite>-
# <pocket>-<arch>/, keeping the last verified copy of one that fails.
# Works from a source install too (no share/pkg/source needed). Prints the
# directories, one per line; fails when a pocket has no verified copy.
pkg_series_lists() {
    # both become a directory name under the cache
    case "${1}${2}" in
    '' | *[!a-z0-9]*) die "not a series and an architecture: '${1}' '${2}'" ;;
    esac
    case "${2}" in
    amd64 | i386) _psl_url=http://archive.ubuntu.com/ubuntu ;;
    *) _psl_url=http://ports.ubuntu.com/ubuntu-ports ;;
    esac
    _psl_keyring="$(snap_root)/usr/share/keyrings/ubuntu-archive-keyring.gpg"
    [ -n "$(snap_root)" ] && [ -f "${_psl_keyring}" ] ||
        _psl_keyring=/usr/share/keyrings/ubuntu-archive-keyring.gpg
    [ -f "${_psl_keyring}" ] ||
        die "no Ubuntu archive keyring to verify the archive with (${_psl_keyring}) — install ubuntu-keyring"
    mkdir -p "${IDIOT_PKG_CACHE}/series"
    for _psl_pocket in ${PKG_POCKETS}; do
        _psl_dir="${IDIOT_PKG_CACHE}/series/${1}-${_psl_pocket}-${2}"
        PKG_FAIL_INSTEAD="no copy to use"
        pkg_fetch_list "${1}-${_psl_pocket} (${2})" "${_psl_url}" \
            "${1}-${_psl_pocket}" "${PKG_COMPONENTS}" "${_psl_keyring}" '' "${_psl_dir}" '' "${2}" || :
        PKG_FAIL_INSTEAD=''
        [ -f "${_psl_dir}/when" ] ||
            die "${1}-${_psl_pocket} for ${2} couldn't be fetched, and there is no verified copy to use"
        printf '%s\n' "${_psl_dir}"
    done
}

# The Date: of a verified Release file, as seconds (0 if unreadable).
_pkg_release_date() {
    _prd="$(awk '/^Date:/ { sub(/^Date: */, ""); print; exit }' "${1}")"
    date -u -d "${_prd}" +%s 2>/dev/null || printf '0'
}

# Run pkg-resolve with the current state (or PKG_INSTALLED, another
# installed list); the plan on stdout. Errors from the resolver are shown
# as idiot errors; fails if there were any.
pkg_resolve() {
    _prs_helper="$(helper idiot-helper)" || return 1
    _prs_err="$(mktemp)"
    mkdir -p "${IDIOT_PKG_DIR}/state"
    : >>"${IDIOT_PKG_DIR}/state/installed"
    _prs_base="$(pkg_base_list)"
    [ ! -f "${PKG_SHARE}/commands.idx.xz" ] || set -- "$@" --commands "${PKG_SHARE}/commands.idx.xz"
    [ ! -s "${PKG_LOCAL_IDX}" ] || set -- "$@" --index "${PKG_LOCAL_IDX}"
    if "${_prs_helper}" pkg-resolve --index "$(pkg_index)" \
        --base "${_prs_base}" --base-name "${IDIOT_BASE}" \
        --installed "${PKG_INSTALLED:-${IDIOT_PKG_DIR}/state/installed}" \
        "$@" 2>"${_prs_err}"; then
        rm -f "${PKG_LOCAL_IDX}"
        # notes (a source no longer has an installed package)
        while IFS= read -r _prs_line; do
            say "${YELLOW}${_prs_line}${RESET}"
        done <"${_prs_err}"
        rm -f "${_prs_err}"
        return 0
    fi
    rm -f "${PKG_LOCAL_IDX}"
    while IFS= read -r _prs_line; do
        printf '%s\n' "${RED}idiot: error:${RESET} ${_prs_line}" >&2
    done <"${_prs_err}"
    rm -f "${_prs_err}"
    return 1
}

# What idiot pkg upgrade would change, from the last verified indexes:
# offline, no lock, nothing written. stdout: one row per installed package
# it would move to another version (name, installed version, new version,
# security|updates|release|the source's name, tab-separated), then a
# trailer "+<tab>new<tab>dropped" counting the packages it would add and
# remove. Fails, with the resolver's errors on stderr, when it can't plan.
pkg_outdated() {
    _po_helper="$(helper idiot-helper)" || return 1
    _po_inst="${IDIOT_PKG_DIR}/state/installed"
    [ -s "${_po_inst}" ] || {
        printf '+\t0\t0\n'
        return 0
    }
    _po_plan="$(mktemp)"
    _po_err="$(mktemp)"
    set --
    [ ! -f "${PKG_SHARE}/commands.idx.xz" ] || set -- --commands "${PKG_SHARE}/commands.idx.xz"
    if ! "${_po_helper}" pkg-resolve --index "$(pkg_index)" \
        --base "$(pkg_base_list)" --base-name "${IDIOT_BASE}" \
        --installed "${_po_inst}" "$@" --upgrade >"${_po_plan}" 2>"${_po_err}"; then
        while IFS= read -r _po_line; do
            printf '%s\n' "${RED}idiot: error:${RESET} ${_po_line}" >&2
        done <"${_po_err}"
        rm -f "${_po_plan}" "${_po_err}"
        return 1
    fi
    awk -F'\t' -v OFS='\t' 'NR == FNR { have[$1] = $2; next }
        $1 == "want" && !($2 in have) { added++; next }
        $1 == "want" && have[$2] != $3 {
            from = $13; sub(/^src:/, "", from); print $2, have[$2], $3, from }
        $1 == "drop" { dropped++ }
        END { print "+", added + 0, dropped + 0 }' "${_po_inst}" "${_po_plan}"
    rm -f "${_po_plan}" "${_po_err}"
}

# Carry out plan file $1 (pkg-resolve output): download what it fetches,
# unpack and patch it in the stage, then move it into root/, delete the
# files nothing owns any more, and write the state and launchers last. Up
# to the move, nothing installed changes. With nothing to fetch or drop it
# returns 3, or 4 after saving a change of marks only (a dependency now
# asked for, or the other way round).
# Succeed if $1 is a Debian package name: lowercase letters, digits, +, -
# and ., starting with a letter or digit.
pkg_name_ok() {
    case "${1}" in
    [a-z0-9]*) ;;
    *) return 1 ;;
    esac
    case "${1}" in
    *[!a-z0-9+.-]*) return 1 ;;
    esac
}

# Succeed if $1 is a plain .deb file name: no directory, not starting with
# a dot, only the characters archive file names use.
pkg_deb_name_ok() {
    case "${1}" in
    .* | *[!A-Za-z0-9+.~_%:-]*) return 1 ;;
    ?*.deb) ;;
    *) return 1 ;;
    esac
}

# Why the tree a package was unpacked into ($1) can't be worked on (the
# path, then why, as pkg-contain says it), or nothing when it can. Before anything is done to it, since what follows
# reads its paths line by line and removes directories under usr/share: a
# name with a newline in it would be read as two paths, the second anywhere
# on this machine, and usr or usr/share as a link would send the removal
# wherever it points.
pkg_unpacked_why() {
    _puw_nl="$(printf '\nx')"
    _puw_nl="${_puw_nl%x}"
    # the first such name, as pkg-contain writes one: its newline as \n
    _puw_f="$(find "${1}" -name "*${_puw_nl}*" -print -quit 2>/dev/null)"
    if [ -n "${_puw_f}" ]; then
        printf '%s: a newline in a file name' \
            "$(printf '%s' "${_puw_f#"${1}"/}" | awk 'NR > 1 { printf "\\n" } { printf "%s", $0 }')"
    elif [ -L "${1}/usr" ]; then
        printf 'usr: a link, not a directory'
    elif [ -L "${1}/usr/share" ]; then
        printf 'usr/share: a link, not a directory'
    fi
}

# Succeed if $1 is a repository component's name (main, universe,
# non-free-firmware): it becomes a file name in the lists directory, and a
# source's comes from its Release file.
pkg_comp_ok() {
    case "${1}" in
    '' | [!A-Za-z0-9]* | *[!A-Za-z0-9._+-]*) return 1 ;;
    esac
}

pkg_apply() {
    _pa_plan="${1}"
    _pa_fetch="$(helper idiot-fetch)" || exit 1
    _pa_helper="$(helper idiot-helper)" || exit 1
    _pa_root="${IDIOT_PKG_DIR}/root"
    _pa_state="${IDIOT_PKG_DIR}/state"
    _pa_debs="${IDIOT_PKG_CACHE}/debs"
    _pa_stage="${IDIOT_PKG_DIR}/stage"
    mkdir -p "${_pa_root}" "${_pa_state}/files" "${_pa_state}/alt" "${_pa_debs}"

    # name version filename sha256 size pocket (none has spaces; IFS=tab
    # would merge the plan's empty fields)
    _pa_get="$(awk -F'\t' '$1 == "want" && $15 == "fetch" {
        print $2, $3, $8, $9, $10, $13 }' "${_pa_plan}")"
    _pa_drop="$(awk -F'\t' '$1 == "drop" { print $2 }' "${_pa_plan}")"
    # names become directories and files under stage/, state/ and debs/:
    # a Debian package name, a plain .deb file name, whatever the index says
    printf '%s\n' "${_pa_get}" | while read -r _pn_name _ _pn_file _; do
        [ -n "${_pn_name}" ] || continue
        pkg_name_ok "${_pn_name}" ||
            die "the index names a package '${_pn_name}', which isn't a package name — nothing was installed"
        pkg_deb_name_ok "${_pn_file##*/}" ||
            die "${_pn_name}'s file '${_pn_file##*/}' isn't a .deb file name — nothing was installed"
    done || exit 1
    printf '%s\n' "${_pa_drop}" | while read -r _pn_name; do
        [ -z "${_pn_name}" ] || pkg_name_ok "${_pn_name}" || die "invalid package name '${_pn_name}'"
    done || exit 1
    if [ -z "${_pa_get}" ] && [ -z "${_pa_drop}" ]; then
        # nothing to change; launchers still follow this idiot's rules
        pkg_launchers
        [ ! -s "${_pa_state}/installed" ] || pkg_suite >"${_pa_state}/series"
        # but the asked marks may have changed
        awk -F'\t' -v OFS='\t' '$1 == "want" {
            line = $2; for (i = 3; i <= 14; i++) line = line OFS $i; print line }' \
            "${_pa_plan}" | sort >"${_pa_state}/installed.new"
        if [ "$(sort "${_pa_state}/installed" 2>/dev/null)" != "$(cat "${_pa_state}/installed.new")" ]; then
            mv "${_pa_state}/installed.new" "${_pa_state}/installed"
            return 4
        fi
        rm -f "${_pa_state}/installed.new"
        return 3
    fi
    if [ -n "${_pa_get}" ]; then
        _pa_total="$(printf '%s\n' "${_pa_get}" | awk '{ s += $5 } END { print s + 0 }')"
        _pa_n="$(printf '%s\n' "${_pa_get}" | wc -l)"
        say "Installing ${_pa_n} package(s), $(pkg_size "${_pa_total}") to download:"
        printf '%s\n' "${_pa_get}" | awk '{ printf "  %s %s\n", $1, $2 }' >&2
    fi
    if [ -n "${_pa_drop}" ]; then
        say "Removing:"
        printf '%s\n' "${_pa_drop}" | sed 's/^/  /' >&2
    fi

    _pa_archive="$(pkg_source archive)"
    _pa_snapshot="$(pkg_source snapshot)"
    _pa_ts="$(pkg_source timestamp)"
    # the pkg component's (core26 has neither), else the host's
    _pa_dpkg="$(pkg_tool dpkg-deb)" || missing_tool dpkg-deb "install the dpkg package"
    _pa_patchelf="$(pkg_tool patchelf)" || missing_tool patchelf
    _pa_relink="$(pkg_script relink)" || die "relink not found in ${IDIOT_ROOT}"
    _pa_pe="$(pkg_script patchelf-host)" || die "patchelf-host not found in ${IDIOT_ROOT}"
    _pa_triplet="$(pkg_triplet)" || die "unknown architecture $(pkg_source arch)"

    # 1. download, checked against the index
    printf '%s\n' "${_pa_get}" | while read -r _pg_name _ _pg_file _pg_sha _pg_size _pg_pocket; do
        [ -n "${_pg_name}" ] || continue
        _pg_deb="${_pa_debs}/${_pg_file##*/}"
        if [ -f "${_pg_deb}" ] &&
            [ "$(sha256sum "${_pg_deb}" | cut -d' ' -f1)" = "${_pg_sha}" ]; then
            continue
        fi
        say "${DIM}Fetching ${_pg_file##*/} ($(pkg_size "${_pg_size}"))${RESET}"
        # a local .deb is copied (then checked like any download)
        if [ "${_pg_pocket}" = src:local ]; then
            say "${YELLOW}${_pg_file##*/}: a local file, installed unverified${RESET}"
            cp "${_pg_file}" "${_pg_deb}" ||
                die "couldn't read ${_pg_file} — nothing was installed"
            [ "$(sha256sum "${_pg_deb}" | cut -d' ' -f1)" = "${_pg_sha}" ] ||
                die "${_pg_file} changed while installing — nothing was installed"
            continue
        fi
        # a source's package comes from that source, and only there
        case "${_pg_pocket}" in
        src:*) _pg_from="$(pkg_src_get "${_pg_pocket#src:}" url)" ;;
        *) _pg_from="${_pa_archive}" ;;
        esac
        [ -n "${_pg_from}" ] ||
            die "no source ${_pg_pocket#src:} for ${_pg_name} — nothing was installed"
        "${_pa_fetch}" "${_pg_from}/${_pg_file}" "${_pg_deb}" --sha256 "${_pg_sha}"
        _pg_rc=$?
        case "${_pg_pocket}" in
        src:*) [ "${_pg_rc}" -ne 2 ] || _pg_rc=5 ;;
        esac
        if [ "${_pg_rc}" -eq 2 ]; then
            # gone from the archive: the snapshot from when it was indexed
            if [ "${_pg_pocket}" = release ]; then
                _pg_when="${_pa_ts}"
            else
                _pg_when="$(cat "${IDIOT_PKG_CACHE}/lists/$(pkg_suite)-${_pg_pocket}/when" \
                    2>/dev/null)" ||
                    _pg_when="${_pa_ts}"
            fi
            say "${DIM}Not on the archive any more; trying snapshot.ubuntu.com" \
                "(${_pg_when})${RESET}"
            "${_pa_fetch}" "${_pa_snapshot}/${_pg_when}/${_pg_file}" "${_pg_deb}" \
                --sha256 "${_pg_sha}"
            _pg_rc=$?
        fi
        case "${_pg_rc}" in
        0) ;;
        4) die "${_pg_file##*/} doesn't match the SHA256 in its index — nothing was installed" ;;
        3) die "could not reach the archive for ${_pg_file##*/} — nothing was installed" ;;
        5)
            die "${_pg_pocket#src:} no longer has ${_pg_file##*/} (run idiot pkg refresh)" \
                "— nothing was installed"
            ;;
        *) die "could not download ${_pg_file##*/} — nothing was installed" ;;
        esac
    done || exit 1

    # 2. unpack, relink and patch each package in the stage
    rm -rf "${_pa_stage:?}"
    mkdir -p "${_pa_stage}"
    printf '%s\n' "${_pa_get}" | while read -r _pu_name _ _pu_file _; do
        [ -n "${_pu_name}" ] || continue
        _pu_deb="${_pa_debs}/${_pu_file##*/}"
        _pu_dir="${_pa_stage}/${_pu_name}"
        mkdir -p "${_pu_dir}/files" "${_pu_dir}/control"
        "${_pa_dpkg}" -x "${_pu_deb}" "${_pu_dir}/files" ||
            die "couldn't unpack ${_pu_file##*/} — nothing was installed"
        "${_pa_dpkg}" -e "${_pu_deb}" "${_pu_dir}/control" ||
            die "couldn't read ${_pu_file##*/}'s control files — nothing was installed"
        _pu_why="$(pkg_unpacked_why "${_pu_dir}/files")"
        [ -z "${_pu_why}" ] ||
            die "${_pu_name} can't be installed inside idiot's prefix: ${_pu_why} — nothing was installed"
        for _pu_d in doc doc-base man info lintian bug; do
            rm -rf "${_pu_dir:?}/files/usr/share/${_pu_d}"
        done
        "${_pa_relink}" "${_pu_dir}/files"
        PATCHELF="${_pa_patchelf}" "${_pa_pe}" "${_pu_dir}/files" "${_pa_triplet}" >&2 ||
            die "couldn't patch ${_pu_name} to run here — nothing was installed"
        if [ -f "${_pu_dir}/control/postinst" ]; then
            "${_pa_helper}" pkg-alternatives "${_pu_dir}/control/postinst" >"${_pu_dir}/alt"
        else
            : >"${_pu_dir}/alt"
        fi
        (cd "${_pu_dir}/files" && find . ! -type d | sed 's#^\./##' | sort) >"${_pu_dir}/list"
    done || exit 1

    # nothing may land outside root/: a file under a directory that resolves
    # out of it (a link, the packages' own or one already in root/) or with
    # a newline in its name refuses the change, before anything is moved
    _pa_names="$(printf '%s\n' "${_pa_get}" | awk 'NF { print $1 }' | tr '\n' ' ')"
    # shellcheck disable=SC2086 # package names, checked above: no spaces
    _pa_bad="$("${_pa_helper}" pkg-contain install "${_pa_root}" "${_pa_stage}" ${_pa_names})"
    case "$?" in
    0) ;;
    1)
        rm -rf "${_pa_stage:?}"
        die "$(printf '%s\n' "${_pa_bad}" | awk -F'\t' '
            NR == 1 { m = $1 " can'"'"'t be installed inside idiot'"'"'s prefix: " $2 ": " $3 }
            END { if (NR > 1) m = m " (and " NR - 1 " more)"; print m }') — nothing was installed"
        ;;
    *)
        rm -rf "${_pa_stage:?}"
        die "couldn't check the packages' files — nothing was installed"
        ;;
    esac

    # two packages shipping one file: Conflicts, Breaks and Replaces aren't
    # checked, so the one moved in last wins; say so when the contents
    # differ (the file stays while either owns it)
    _pa_mine="$({
        printf '%s\n' "${_pa_get}" | awk '{ print $1 }'
        printf '%s\n' "${_pa_drop}"
    } | grep -v '^$')"
    printf '%s\n' "${_pa_get}" | while read -r _pw_name _; do
        [ -n "${_pw_name}" ] || continue
        set --
        for _pw_o in "${_pa_state}"/files/*; do
            [ -f "${_pw_o}" ] || continue
            printf '%s\n' "${_pa_mine}" | grep -qxF -- "${_pw_o##*/}" || set -- "$@" "${_pw_o}"
        done
        [ "$#" -gt 0 ] || continue
        awk 'FNR == NR { want[$0] = 1; next } ($0 in want) { o = FILENAME; sub(/.*\//, "", o); print o "\t" $0 }' \
            "${_pa_stage}/${_pw_name}/list" "$@" |
            while IFS="$(printf '\t')" read -r _pw_owner _pw_f; do
                [ -f "${_pa_root}/${_pw_f}" ] && [ -f "${_pa_stage}/${_pw_name}/files/${_pw_f}" ] || continue
                cmp -s "${_pa_root}/${_pw_f}" "${_pa_stage}/${_pw_name}/files/${_pw_f}" ||
                    say "${YELLOW}!${RESET} /${_pw_f} is in both ${_pw_owner} and ${_pw_name}; ${_pw_name}'s copy is used"
            done
    done

    # the commit point: what steps 3 to 5 need, written into the stage,
    # then stage/commit. From here the change is finished even if this
    # command is stopped: the next pkg command does it (pkg_lock).
    mkdir -p "${_pa_stage}/state"
    awk -F'\t' -v OFS='\t' '$1 == "want" {
        line = $2; for (i = 3; i <= 14; i++) line = line OFS $i; print line }' \
        "${_pa_plan}" >"${_pa_stage}/state/installed"
    printf '%s\n' "${_pa_get}" | awk 'NF { print $1 }' >"${_pa_stage}/state/names"
    printf '%s\n' "${_pa_get}" | awk 'NF { n = $3; sub(/.*\//, "", n); print n }' >"${_pa_stage}/state/debs"
    printf '%s\n' "${_pa_drop}" | grep -v '^$' >"${_pa_stage}/state/drop" || :
    # the files the changed packages owned (step 5 deletes the unowned ones)
    cat "${_pa_stage}/state/drop" "${_pa_stage}/state/names" | while IFS= read -r _pa_n; do
        [ ! -f "${_pa_state}/files/${_pa_n}" ] || cat "${_pa_state}/files/${_pa_n}"
    done | sort -u >"${_pa_stage}/state/old"
    : >"${_pa_stage}/commit.new"
    mv "${_pa_stage}/commit.new" "${_pa_stage}/commit" || die "couldn't commit the change"
    trap '' INT TERM
    pkg_finish
    return 0
}

# Finish a committed change (${IDIOT_PKG_DIR}/stage/commit): 3. move each
# staged file into root/ (each rename atomic), 4. write the state (what is
# installed, what each package owns, base and series), 5. delete files no
# installed package owns any more, then the launchers; the stage goes
# last. Safe to run again after being stopped anywhere: what was moved is
# no longer in the stage, and the rest only writes what the stage says.
pkg_finish() {
    _pfn_stage="${IDIOT_PKG_DIR}/stage"
    [ -f "${_pfn_stage}/commit" ] || return 0
    _pfn_root="${IDIOT_PKG_DIR}/root"
    _pfn_state="${IDIOT_PKG_DIR}/state"
    mkdir -p "${_pfn_root}" "${_pfn_state}/files" "${_pfn_state}/alt"

    # 3. move into root/, file by file
    while IFS= read -r _pfn_name; do
        [ -n "${_pfn_name}" ] || continue
        _pfn_dir="${_pfn_stage}/${_pfn_name}"
        while IFS= read -r _pfn_f; do
            [ -e "${_pfn_dir}/files/${_pfn_f}" ] || [ -L "${_pfn_dir}/files/${_pfn_f}" ] || continue
            mkdir -p "${_pfn_root}/$(dirname "${_pfn_f}")"
            # -T: a link already at the name is replaced, never followed
            mv -fT "${_pfn_dir}/files/${_pfn_f}" "${_pfn_root}/${_pfn_f}" ||
                die "couldn't move ${_pfn_f} into ${_pfn_root}"
        done <"${_pfn_dir}/list"
    done <"${_pfn_stage}/state/names" || exit 1

    # 4. state: what is installed now, what each package owns
    while IFS= read -r _pfn_n; do
        [ -n "${_pfn_n}" ] && rm -f "${_pfn_state}/files/${_pfn_n}" "${_pfn_state}/alt/${_pfn_n}"
    done <"${_pfn_stage}/state/drop"
    while IFS= read -r _pfn_n; do
        [ -n "${_pfn_n}" ] || continue
        cp "${_pfn_stage}/${_pfn_n}/list" "${_pfn_state}/files/${_pfn_n}"
        cp "${_pfn_stage}/${_pfn_n}/alt" "${_pfn_state}/alt/${_pfn_n}"
    done <"${_pfn_stage}/state/names"
    if ! cp "${_pfn_stage}/state/installed" "${_pfn_state}/installed.new" ||
        ! mv "${_pfn_state}/installed.new" "${_pfn_state}/installed"; then
        die "couldn't write ${_pfn_state}/installed"
    fi
    readlink -f "${PKG_BASE}" >"${_pfn_state}/base" 2>/dev/null || :
    pkg_suite >"${_pfn_state}/series"

    # 5. delete files no installed package owns any more, but never one
    # whose directory resolves outside root/ (pkg-contain keeps those back)
    _pfn_h="$(helper idiot-helper)" || exit 1
    _pfn_keep="$(mktemp)"
    _pfn_left="$(mktemp)"
    cat "${_pfn_state}"/files/* 2>/dev/null | sort -u >"${_pfn_keep}"
    comm -23 "${_pfn_stage}/state/old" "${_pfn_keep}" |
        "${_pfn_h}" pkg-contain remove "${_pfn_root}" 2>"${_pfn_left}" |
        while IFS= read -r _pfn_f; do
            rm -f "${_pfn_root:?}/${_pfn_f}"
            _pfn_d="$(dirname "${_pfn_f}")"
            while [ "${_pfn_d}" != . ] && rmdir "${_pfn_root}/${_pfn_d}" 2>/dev/null; do
                _pfn_d="$(dirname "${_pfn_d}")"
            done
        done
    rm -f "${_pfn_keep}"
    if [ -s "${_pfn_left}" ]; then
        head -n 10 "${_pfn_left}" | while IFS="$(printf '\t')" read -r _pfn_f _pfn_why; do
            say "${YELLOW}!${RESET} left /${_pfn_f}: ${_pfn_why}"
        done
        _pfn_n="$(wc -l <"${_pfn_left}")"
        [ "${_pfn_n}" -le 10 ] || say "${YELLOW}!${RESET} and $((_pfn_n - 10)) more files outside idiot's prefix, left as they are"
    fi
    rm -f "${_pfn_left}"

    pkg_launchers
    while IFS= read -r _pfn_deb; do
        [ -n "${_pfn_deb}" ] && rm -f "${IDIOT_PKG_CACHE}/debs/${_pfn_deb}"
    done <"${_pfn_stage}/state/debs"
    rm -rf "${_pfn_stage:?}"
}

# Rebuild bin/: a launcher per executable an installed package ships in a
# bin directory (bin, sbin, usr/bin, usr/sbin, usr/games), and per
# update-alternatives link there (highest priority wins),
# each setting the environment its package needs for its own process.
pkg_launchers() {
    _pl_root="${IDIOT_PKG_DIR}/root"
    _pl_state="${IDIOT_PKG_DIR}/state"
    _pl_new="${IDIOT_PKG_DIR}/bin.new"
    _pl_triplet="$(pkg_triplet)" || _pl_triplet=''
    rm -rf "${_pl_new:?}"
    mkdir -p "${_pl_new}"
    _pl_env="${IDIOT_ROOT}/share/pkg-env"

    # command, package, path under root/ (alternatives after real files,
    # by priority, so the first of each name wins)
    _pl_cmds="$(
        for _pl_files in "${_pl_state}"/files/*; do
            [ -f "${_pl_files}" ] || continue
            grep -E '^((usr/)?s?bin|usr/games)/[^/.][^/]*$' "${_pl_files}" |
                awk -v p="${_pl_files##*/}" '{
                    n = $0; sub(/.*\//, "", n); print 0 "\t" n "\t" p "\t" $0 }'
        done
        for _pl_alt in "${_pl_state}"/alt/*; do
            [ -s "${_pl_alt}" ] || continue
            awk -F'\t' -v p="${_pl_alt##*/}" '$1 ~ /^\/((usr\/)?s?bin|usr\/games)\/[^\/]+$/ {
                n = $1; sub(/.*\//, "", n); t = $2; sub(/^\//, "", t)
                print (1000000 - $3) "\t" n "\t" p "\t" t }' "${_pl_alt}"
        done | sort -t "$(printf '\t')" -k1,1n
    )"
    printf '%s\n' "${_pl_cmds}" | while IFS="$(printf '\t')" read -r _ _pl_name _pl_pkg _pl_path; do
        [ -n "${_pl_name}" ] || continue
        [ ! -e "${_pl_new}/${_pl_name}" ] || continue
        _pl_target="${_pl_root}/${_pl_path}"
        [ -x "${_pl_target}" ] && [ ! -d "${_pl_target}" ] || continue
        {
            printf '#!/bin/sh\n'
            printf '# %s from %s, installed with idiot pkg (rewritten on every install)\n' \
                "${_pl_name}" "${_pl_pkg}"
            _pkg_launcher_env "${_pl_pkg}" "${_pl_root}" "${_pl_triplet}" "${_pl_env}"
            # a script whose interpreter came with the packages (perl isn't
            # in core26): run that copy, which the kernel wouldn't find
            _pl_interp="$(_pkg_interpreter "${_pl_target}" "${_pl_root}")"
            if [ -n "${_pl_interp}" ]; then
                printf 'exec %s %s "$@"\n' "${_pl_interp}" "$(shell_quote "${_pl_target}")"
            else
                printf 'exec %s "$@"\n' "$(shell_quote "${_pl_target}")"
            fi
        } >"${_pl_new}/${_pl_name}"
        chmod 755 "${_pl_new}/${_pl_name}"
    done
    rm -rf "${IDIOT_PKG_DIR:?}/bin"
    mv "${_pl_new}" "${IDIOT_PKG_DIR}/bin"
}

# For a script $1 whose #! interpreter (or `#!/usr/bin/env <name>`) is
# installed under root $2, print that interpreter and its argument,
# quoted; nothing otherwise.
_pkg_interpreter() {
    _pi_root="${2}"
    _pi_line="$(head -c 256 "${1}" 2>/dev/null | head -n 1)"
    case "${_pi_line}" in
    '#!'*) ;;
    *) return 0 ;;
    esac
    # shellcheck disable=SC2086 # split the #! line into words
    set -- ${_pi_line#'#!'}
    [ $# -gt 0 ] || return 0
    _pi_path="${1}"
    shift
    if [ "${_pi_path}" = /usr/bin/env ]; then
        [ $# -gt 0 ] || return 0
        _pi_path="/usr/bin/${1}"
        shift
    fi
    # merged /usr: /bin/sh is /usr/bin/sh
    case "${_pi_path}" in
    /bin/* | /sbin/*) _pi_path="/usr${_pi_path}" ;;
    esac
    [ -x "${_pi_root}${_pi_path}" ] && [ ! -d "${_pi_root}${_pi_path}" ] || return 0
    printf '%s' "$(shell_quote "${_pi_root}${_pi_path}")"
    [ $# -eq 0 ] || printf ' %s' "$(shell_quote "$*")"
}

# The export lines a launcher for package $1 needs: module paths into
# root $2 (triplet $3) when it has any, and the rows of table $4
# (<package> <VAR> <value>, ${root} expanded) for the package itself or a
# package it depends on directly.
_pkg_launcher_env() {
    _ple_root="${2}"
    if [ -d "${_ple_root}/usr/lib/python3/dist-packages" ]; then
        # shellcheck disable=SC2016 # expanded by the launcher, not here
        printf 'export PYTHONPATH=%s"${PYTHONPATH:+:${PYTHONPATH}}"\n' \
            "$(shell_quote "${_ple_root}/usr/lib/python3/dist-packages")"
    fi
    _ple_perl=''
    for _ple_d in "${_ple_root}/usr/share/perl5" "${_ple_root}/usr/lib/${3}/perl5"/* \
        "${_ple_root}/usr/share/perl"/* "${_ple_root}/usr/lib/${3}/perl"/* \
        "${_ple_root}/usr/lib/${3}/perl-base"; do
        [ -d "${_ple_d}" ] && _ple_perl="${_ple_perl:+${_ple_perl}:}${_ple_d}"
    done
    if [ -n "${_ple_perl}" ]; then
        # shellcheck disable=SC2016 # expanded by the launcher, not here
        printf 'export PERL5LIB=%s"${PERL5LIB:+:${PERL5LIB}}"\n' "$(shell_quote "${_ple_perl}")"
    fi
    [ -f "${4}" ] || return 0
    # the package and its direct dependencies, from its index line
    _ple_deps="$(awk -F'\t' -v p="${1}" '$1 == p { print $4 ", " $5 }' \
        "${IDIOT_PKG_DIR}/state/installed" | tr '|' ',' | tr ',' '\n' |
        sed 's/^ *//; s/[ (:].*//' | grep -v '^$')"
    _ple_want=" ${1} $(printf '%s\n' "${_ple_deps}" | tr '\n' ' ') "
    grep -v '^#' "${4}" | while read -r _ple_pkg _ple_var _ple_val; do
        [ -n "${_ple_val}" ] || continue
        case "${_ple_want}" in
        *" ${_ple_pkg} "*) ;;
        *) continue ;;
        esac
        _ple_val="$(printf '%s' "${_ple_val}" | sed "s#\${root}#${_ple_root}#g")"
        [ -e "${_ple_val}" ] || continue
        printf 'export %s=%s\n' "${_ple_var}" "$(shell_quote "${_ple_val}")"
    done
}
