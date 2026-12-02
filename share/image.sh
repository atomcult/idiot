# shellcheck shell=sh
# share/image.sh - read an Ubuntu Core disk image into a work directory
# Source this file; do not execute directly. Needs sfdisk, mtools (mdir,
# mcopy), debugfs and idiot-helper: callers `require` (and `helper`) them
# first.
#
# image_load <img> <dir> [<label>] records what the image holds as small
# files in <dir>, so two images can be loaded side by side. Nothing
# recorded carries colors; printers add them.
#
# The disks it reads: image_kind tells a raw image from a qcow2 disk (and
# refuses a compressed one: image_refuse_compressed); image_raw gives a
# raw path for either (a qcow2 disk through a qemu-img copy under
# IDIOT_CACHE_DIR, which image_raw_done removes); image_vm_disk gives a
# stopped idiot vm VM's disk (needs vm.sh).
#
#   partitions.tsv      name, start, size (sectors), type per partition;
#                       '#<n>' names an unnamed one
#   sector-size         the partition table's sector size
#   label               the first recovery system's label
#   model               its model assertion
#   systems.tsv         label, brand-id, model, revision, grade, timestamp per
#                       recovery system under the seed's systems/
#   modeenv.tsv         key, value: modeenv's mode, recovery_system,
#                       current_recovery_systems, good_recovery_systems
#                       (when ubuntu-data is readable)
#   model-headers.tsv   header, value: the model's one-line headers, plus
#                       the gadget and kernel it names
#   model-snaps.tsv     name, type, default channel, presence per snap in
#                       the model's snaps list
#   seeded              "name revision" per seeded snap
#   absent_optional     optional model snaps that aren't seeded
#   first-boot          complete, not-complete, not-complete:<mode> or
#                       encrypted
#   preseeded           yes or no
#   state.json          snapd's state, when ubuntu-data is readable

# File $1's kind from its first bytes: qcow2, json (a state.json), xz,
# gzip, zstd, bzip2 (compressed), or image (anything else: read as a raw
# disk).
image_kind() {
    _ik="$(head -c 6 "${1}" 2>/dev/null | od -An -tx1 | tr -d ' \n')"
    case "${_ik}" in
    514649fb*) printf 'qcow2' ;;
    fd377a585a00) printf 'xz' ;;
    1f8b*) printf 'gzip' ;;
    28b52ffd*) printf 'zstd' ;;
    425a68*) printf 'bzip2' ;;
    *)
        if [ "$(head -c 4096 "${1}" | tr -d ' \t\r\n' | head -c 1)" = '{' ]; then
            printf 'json'
        else
            printf 'image'
        fi
        ;;
    esac
}

# The command that decompresses file $1, compressed as $2, into a new file
# and keeps it: the tool strips the format's own suffix, else the output
# goes to <file>.raw.
image_compressed_hint() {
    case "${2}" in
    xz) _ich_sfx=.xz ;;
    gzip) _ich_sfx=.gz ;;
    zstd) _ich_sfx=.zst ;;
    bzip2) _ich_sfx=.bz2 ;;
    esac
    case "${1}" in
    '' | *[!A-Za-z0-9._/+=:@,-]*) _ich_w="$(shell_quote "${1}")" ;;
    *) _ich_w="${1}" ;;
    esac
    case "${1}" in
    *"${_ich_sfx}")
        if [ "${2}" = zstd ]; then
            printf 'zstd -d %s' "${_ich_w}"
        else
            printf '%s -dk %s' "${2}" "${_ich_w}"
        fi
        ;;
    *)
        case "${_ich_w}" in
        \'*) _ich_raw="$(shell_quote "${1}.raw")" ;;
        *) _ich_raw="${_ich_w}.raw" ;;
        esac
        printf '%s -dc %s > %s' "${2}" "${_ich_w}" "${_ich_raw}"
        ;;
    esac
}

# Dies when file $1 is compressed, naming it as $2 (default: $1) and the
# command that decompresses it.
image_refuse_compressed() {
    _irc="$(image_kind "${1}")"
    case "${_irc}" in
    xz | gzip | zstd | bzip2)
        die "${2:-${1}} is ${_irc}-compressed — decompress it first: $(image_compressed_hint "${1}" "${_irc}")"
        ;;
    esac
}

# The raw disk to read for disk $1 (raw, or qcow2: an overlay and its
# backing image), named $2 in messages: $1 itself, or a qemu-img copy in a
# new directory under IDIOT_CACHE_DIR, which image_raw_done removes. Use as
# `raw="$(image_raw <disk> <label>)" || exit 1`.
image_raw() {
    [ "$(image_kind "${1}")" = qcow2 ] || {
        printf '%s' "${1}"
        return 0
    }
    tool_path qemu-img >/dev/null ||
        missing_tool qemu-img "install the qemu-utils package"
    mkdir -p "${IDIOT_CACHE_DIR}" || die "can't create ${IDIOT_CACHE_DIR}"
    _ir_dir="$(mktemp -d "${IDIOT_CACHE_DIR}/inspect.XXXXXX")" ||
        die "can't create a directory in ${IDIOT_CACHE_DIR}"
    # this subshell's own: Ctrl-C mid-copy leaves nothing
    trap 'rm -rf "${_ir_dir:?}"' EXIT
    trap 'exit 130' INT
    trap 'exit 143' TERM
    say "${DIM}Reading ${2}'s disk…${RESET}"
    # read-only: qemu-img's lock fails this if a VM boots from it meanwhile
    tool qemu-img convert -q -O raw "${1}" "${_ir_dir}/disk.raw" ||
        die "can't read ${2} — is a VM running from it?"
    trap - EXIT
    printf '%s' "${_ir_dir}/disk.raw"
}

# Remove raw copy $2 of disk $1, if image_raw made one.
image_raw_done() {
    [ -n "${2:-}" ] && [ "${2}" != "${1}" ] || return 0
    case "${2}" in
    "${IDIOT_CACHE_DIR}"/inspect.*/disk.raw) rm -rf "${2%/disk.raw}" ;;
    esac
}

# The disk of stopped VM $1 (an existing VM's name): its overlay, or its
# image when it has none (--in-place, or never booted). Dies when it runs
# or is being booted, adding hint $2.
image_vm_disk() {
    if vm_running "${1}" || vm_booting "${1}" >/dev/null; then
        die "VM '${1}' is running — ${2}"
    fi
    _ivd="$(vm_dir "${1}")/disk.qcow2"
    if [ "$(vm_conf_get "${1}" in_place)" = 1 ] || [ ! -f "${_ivd}" ]; then
        _ivd="$(vm_conf_get "${1}" image)"
        [ -f "${_ivd}" ] || die "the image of VM '${1}' is gone: ${_ivd}"
    fi
    printf '%s' "${_ivd}"
}

# The model assertion on stdin as one line: label $1, then its brand-id,
# model, revision (0 when absent), grade and timestamp, tab-separated
# (headers end at the first blank line).
model_identity() {
    awk -v l="${1}" '
        /^$/ { exit }
        /^[a-z-]+: / { i = index($0, ":"); h[substr($0, 1, i - 1)] = substr($0, i + 2) }
        END { print l "\t" h["brand-id"] "\t" h["model"] "\t" (h["revision"] == "" ? 0 : h["revision"]) "\t" h["grade"] "\t" h["timestamp"] }'
}

# The four modeenv keys the Systems view reads, from modeenv on stdin, as
# key<TAB>value lines.
modeenv_keys() {
    awk -F= '$1 == "mode" || $1 == "recovery_system" || $1 == "current_recovery_systems" || $1 == "good_recovery_systems" {
        print $1 "\t" substr($0, length($1) + 2) }'
}

# Print the systems file idiot-helper's --systems reads for work directory
# $1 (from image_load): a seed was read, its systems, modeenv.
image_systems() {
    printf 'source\tseed\n'
    awk '{ print "seed\t" $0 }' "${1}/systems.tsv" 2>/dev/null
    awk '{ print "modeenv\t" $0 }' "${1}/modeenv.tsv" 2>/dev/null
    return 0
}

# Run sfdisk once on image $1 and record its partitions in $2: the sector
# size (512 without a table) and one line per partition, in table order.
# `sfdisk --dump` prints `<dev> : start= <n>, size= <n>, type=<t>, ...,
# name="<name>"`; the name comes last and is taken whole, so a comma in it
# is kept.
image_partitions() {
    sfdisk --dump "${1}" 2>/dev/null | awk -v dir="${2}" '
        BEGIN { ss = 512; n = 0; out = dir "/partitions.tsv" }
        /^sector-size:/ { ss = $2 + 0; next }
        index($0, " : ") && /start=/ {
            n++
            rest = substr($0, index($0, " : ") + 3)
            name = ""
            i = index(rest, "name=\"")
            if (i) {
                name = substr(rest, i + 6)
                sub(/"$/, "", name)
                rest = substr(rest, 1, i - 1)
            }
            gsub(/[\t\n]/, " ", name)
            if (name == "") name = "#" n
            start = size = type = ""
            k = split(rest, f, ",")
            for (j = 1; j <= k; j++) {
                v = f[j]
                gsub(/^ +| +$/, "", v)
                if (v ~ /^start=/) { sub(/^start= */, "", v); start = v }
                else if (v ~ /^size=/) { sub(/^size= */, "", v); size = v }
                else if (v ~ /^type=/) { sub(/^type= */, "", v); type = v }
            }
            printf "%s\t%s\t%s\t%s\n", name, start, size, type > out
        }
        END {
            if (!n) printf "" > out
            print ss > (dir "/sector-size")
        }'
}

# Print the byte offset of partition $2 in work directory $1, or fail.
image_offset() {
    _io_ss="$(cat "${1}/sector-size" 2>/dev/null)"
    _io_start="$(awk -F '\t' -v n="${2}" '$1 == n { print $2; exit }' \
        "${1}/partitions.tsv" 2>/dev/null)"
    [ -n "${_io_start}" ] || return 1
    printf '%s' "$((_io_start * ${_io_ss:-512}))"
}

# Record the first recovery system's label, model assertion, headers and
# snaps from image $1 (ubuntu-seed at offset $3) in $2.
image_read_model() {
    mdir -b -i "${1}@@${3}" '::/systems' 2>/dev/null |
        sed 's|.*/\(.*\)/$|\1|; s|\r||' | grep -v '^$' >"${2}/labels" || :
    head -n 1 "${2}/labels" >"${2}/label"
    _irm_label="$(cat "${2}/label")"
    # every recovery system: its model's identity headers
    : >"${2}/systems.tsv"
    while IFS= read -r _irm_l; do
        mcopy -i "${1}@@${3}" "::/systems/${_irm_l}/model" - 2>/dev/null |
            model_identity "${_irm_l}" >>"${2}/systems.tsv"
    done <"${2}/labels"
    rm -f "${2}/labels"
    : >"${2}/model"
    [ -z "${_irm_label}" ] ||
        mcopy -i "${1}@@${3}" "::/systems/${_irm_label}/model" - \
            >"${2}/model" 2>/dev/null || :
    # headers end at the first blank line (the signature follows it)
    awk -v d="${2}" '
        /^$/ { exit }
        /^snaps:/ { in_snaps = 1; next }
        /^[^ ]/ {
            in_snaps = 0
            i = index($0, ":")
            if (i > 1) {
                k = substr($0, 1, i - 1); v = substr($0, i + 1)
                sub(/^ +/, "", v); sub(/ +$/, "", v)
                if (k == "gadget" || k == "kernel") old[k] = v
                else if (v != "") print k "\t" v > (d "/model-headers.tsv")
            }
            next
        }
        in_snaps && /^  -/ { flush(); name = type = channel = presence = "" }
        in_snaps { line = $0; sub(/^  -? */, "", line); sub(/^ +/, "", line) }
        in_snaps && line ~ /^name:/            { name = val(line) }
        in_snaps && line ~ /^type:/            { type = val(line) }
        in_snaps && line ~ /^default-channel:/ { channel = val(line) }
        in_snaps && line ~ /^presence:/        { presence = val(line) }
        function val(s) { sub(/^[^:]*: */, "", s); sub(/ +$/, "", s); return s }
        function flush() {
            if (name == "") return
            print name "\t" type "\t" channel "\t" presence > (d "/model-snaps.tsv")
            if ((type == "gadget" || type == "kernel") && !(type in typed))
                typed[type] = name
        }
        END {
            flush()
            for (t in typed) old[t] = typed[t]
            if ("gadget" in old) print "gadget\t" old["gadget"] > (d "/model-headers.tsv")
            if ("kernel" in old) print "kernel\t" old["kernel"] > (d "/model-headers.tsv")
        }
    ' "${2}/model"
    touch "${2}/model-headers.tsv" "${2}/model-snaps.tsv"
}

# Record the seeded snaps of image $1 (ubuntu-seed at offset $3) in $2,
# and the model's optional snaps that aren't seeded.
image_read_seed() {
    mdir -b -i "${1}@@${3}" '::/snaps' 2>/dev/null |
        sed 's|.*/||; s|\r||' | tr '[:upper:]' '[:lower:]' |
        while IFS= read -r _irs; do
            case "${_irs}" in
            *.snap)
                _irs="${_irs%.snap}"
                printf '%s %s\n' "${_irs%_*}" "${_irs##*_}"
                ;;
            esac
        done >"${2}/seeded"
    awk 'NR == FNR { seeded[$1] = 1; next }
        $4 == "optional" && !($1 in seeded) { print $1 }' \
        FS=' ' "${2}/seeded" FS='\t' "${2}/model-snaps.tsv" >"${2}/absent_optional"
    [ -s "${2}/absent_optional" ] || rm -f "${2}/absent_optional"
}

# Record image $1's first-boot state, whether it's pre-seeded, and its
# snapd state (when ubuntu-data is readable) in $2.
image_read_data() {
    printf 'not-complete\n' >"${2}/first-boot"
    printf 'no\n' >"${2}/preseeded"
    _ird_off="$(image_offset "${2}" ubuntu-data)" || return 0
    # a LUKS volume starts with the magic "LUKS\xba\xbe"
    if [ "$(dd if="${1}" bs=1 skip="${_ird_off}" count=6 2>/dev/null |
        od -An -tx1 | tr -d ' \n')" = 4c554b53babe ]; then
        printf 'encrypted\n' >"${2}/first-boot"
        return 0
    fi
    debugfs -R 'cat /system-data/var/lib/snapd/modeenv' \
        "${1}?offset=${_ird_off}" 2>/dev/null | modeenv_keys >"${2}/modeenv.tsv"
    _ird_mode="$(awk -F '\t' '$1 == "mode" { print $2; exit }' "${2}/modeenv.tsv")"
    if [ "${_ird_mode}" = run ]; then
        printf 'complete\n' >"${2}/first-boot"
    elif [ -n "${_ird_mode}" ]; then
        printf 'not-complete:%s\n' "${_ird_mode}" >"${2}/first-boot"
    fi
    debugfs -R "dump /system-data/var/lib/snapd/state.json ${2}/state.json" \
        "${1}?offset=${_ird_off}" >/dev/null 2>&1
    if [ -s "${2}/state.json" ]; then
        "$(helper_path idiot-helper)" snapd-state "${2}/state.json" 2>/dev/null |
            awk -F '\t' '$1 == "preseed" { print $2; exit }' >"${2}/preseeded"
        [ -s "${2}/preseeded" ] || printf 'no\n' >"${2}/preseeded"
    else
        rm -f "${2}/state.json"
    fi
}

# Load raw image $1 into work directory $2 (created if needed). Dies,
# naming the image as $3 (default: $1), when it has no ubuntu-seed
# partition.
image_load() {
    [ -d "${2}" ] || mkdir "${2}" || die "can't create ${2}"
    image_partitions "${1}" "${2}"
    _il_seed="$(image_offset "${2}" ubuntu-seed)" ||
        die "ubuntu-seed partition not found in ${3:-${1}} — is this an Ubuntu Core image?"
    image_read_model "${1}" "${2}" "${_il_seed}"
    image_read_data "${1}" "${2}"
    image_read_seed "${1}" "${2}" "${_il_seed}"
}
