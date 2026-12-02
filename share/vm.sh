# shellcheck shell=sh
# share/vm.sh - named VM state helpers
# Source this file; do not execute directly.
#
# Every VM has a state directory, ${IDIOT_VM_DIR}/<name> (a symlink when
# the VM was created with --state-dir), holding vm.conf (key=value lines,
# never sourced), its disk overlay, UEFI variables, TPM state, serial logs,
# qemu.pid and qmp.sock, and boot.pid while an idiot vm boot of it runs.
#
# A boot claims its VM and its ports: under ${IDIOT_VM_DIR}/.boot.lock (a
# directory holding its owner's pid, taken over from a dead owner) it
# checks the VM isn't running or being booted, picks its ports, records
# them in vm.conf and writes boot.pid (its own pid), then unlocks. Until
# that process exits (a detached boot: once qemu runs, which then holds
# the VM) the VM counts as booting, and its recorded ports as taken.

IDIOT_VM_DIR="${IDIOT_VM_DIR:-${IDIOT_DATA_HOME}/vm}"

# The architectures idiot vm boots (a machine type and firmware for each).
VM_ARCHES='amd64 arm64 armhf i386 riscv64'

# Succeed when $1 is one of VM_ARCHES.
vm_arch_ok() {
    case " ${VM_ARCHES} " in
    *" ${1} "*) return 0 ;;
    esac
    return 1
}

# Print the VM name for image path $1: its file name without the directory
# and a .img or .raw extension, other characters than [A-Za-z0-9._-] as '-'.
vm_name_from_image() {
    _vnfi="${1##*/}"
    case "${_vnfi}" in
    *.img) _vnfi="${_vnfi%.img}" ;;
    *.raw) _vnfi="${_vnfi%.raw}" ;;
    esac
    printf '%s' "${_vnfi}" | tr -c 'A-Za-z0-9._-' '-'
}

# Die unless $1 is a valid VM name: 1-32 of [A-Za-z0-9._-], not starting
# with '.' or '-'.
vm_validate_name() {
    case "${1}" in
    '' | .* | -* | *[!A-Za-z0-9._-]*)
        die "invalid VM name '${1}': use 1-32 letters, digits, '.', '-' and '_', not starting with '.' or '-'"
        ;;
    esac
    [ "${#1}" -le 32 ] ||
        die "invalid VM name '${1}': use 1-32 letters, digits, '.', '-' and '_', not starting with '.' or '-'"
}

# Print the state directory of VM $1.
vm_dir() {
    printf '%s/%s' "${IDIOT_VM_DIR}" "${1}"
}

# Succeed if VM $1 exists (has a vm.conf).
vm_exists() {
    [ -f "$(vm_dir "${1}")/vm.conf" ]
}

# Print the value of key $2 in VM $1's vm.conf (empty if unset).
vm_conf_get() {
    _vcg="$(vm_dir "${1}")/vm.conf"
    [ -f "${_vcg}" ] || return 0
    awk -v k="${2}=" 'index($0, k) == 1 { print substr($0, length(k) + 1); exit }' "${_vcg}"
}

# Set key $2 to value $3 (one line) in VM $1's vm.conf.
vm_conf_set() {
    case "${3}" in
    *'
'*) die "vm.conf values are one line: ${2}" ;;
    esac
    _vcs="$(vm_dir "${1}")/vm.conf"
    {
        [ ! -f "${_vcs}" ] ||
            awk -v k="${2}=" 'index($0, k) != 1' "${_vcs}"
        printf '%s=%s\n' "${2}" "${3}"
    } >"${_vcs}.new"
    mv "${_vcs}.new" "${_vcs}"
}

# Remove key $2 from VM $1's vm.conf.
vm_conf_unset() {
    _vcu="$(vm_dir "${1}")/vm.conf"
    [ -f "${_vcu}" ] || return 0
    awk -v k="${2}=" 'index($0, k) != 1' "${_vcu}" >"${_vcu}.new"
    mv "${_vcu}.new" "${_vcu}"
}

# Print the pid of VM $1's qemu and succeed when it is running: its pid
# file names a live process whose command line is a qemu-system-* (so a
# recycled pid isn't taken for the VM).
vm_pid() {
    _vp_file="$(vm_dir "${1}")/qemu.pid"
    [ -f "${_vp_file}" ] || return 1
    _vp="$(tr -dc '0-9' <"${_vp_file}")"
    [ -n "${_vp}" ] && kill -0 "${_vp}" 2>/dev/null || return 1
    tr '\0' '\n' <"/proc/${_vp}/cmdline" 2>/dev/null | head -n 1 |
        grep -q 'qemu-system-' || return 1
    printf '%s' "${_vp}"
}

# Succeed if VM $1 is running.
vm_running() {
    vm_pid "${1}" >/dev/null
}

# Print the pid of the idiot vm boot that is starting VM $1 and succeed:
# its boot.pid names a live process, not this one, running cmd/vm.
vm_booting() {
    _vb_file="$(vm_dir "${1}")/boot.pid"
    [ -f "${_vb_file}" ] || return 1
    _vb="$(tr -dc '0-9' <"${_vb_file}")"
    [ -n "${_vb}" ] && [ "${_vb}" != "$$" ] && kill -0 "${_vb}" 2>/dev/null || return 1
    tr '\0' ' ' <"/proc/${_vb}/cmdline" 2>/dev/null | grep -q 'cmd/vm' || return 1
    printf '%s' "${_vb}"
}

# Take the boot lock (see the top of this file), waiting up to 30 s for
# another boot to finish picking its ports; a dead owner's lock is taken
# over.
vm_boot_lock() {
    mkdir -p "${IDIOT_VM_DIR}" || die "can't create ${IDIOT_VM_DIR}"
    _vbl="${IDIOT_VM_DIR}/.boot.lock"
    _vbl_n=0
    until mkdir "${_vbl}" 2>/dev/null; do
        _vbl_pid="$(tr -dc '0-9' 2>/dev/null <"${_vbl}/pid")"
        if [ -n "${_vbl_pid}" ] && ! kill -0 "${_vbl_pid}" 2>/dev/null; then
            rm -rf "${_vbl:?}"
            continue
        fi
        _vbl_n=$((_vbl_n + 1))
        # a lock with no pid yet is being taken right now; one that stays
        # without a pid is a stopped taker's
        if [ -z "${_vbl_pid}" ] && [ "${_vbl_n}" -gt 20 ]; then
            rm -rf "${_vbl:?}"
            continue
        fi
        [ "${_vbl_n}" -le 300 ] ||
            die "another idiot vm boot (pid ${_vbl_pid:-?}) is still picking its ports — try again, or remove ${_vbl}"
        sleep 0.1
    done
    printf '%s\n' "$$" >"${_vbl}/pid"
    vm_boot_locked=1
}

# Release the boot lock if this process holds it.
vm_boot_unlock() {
    [ "${vm_boot_locked:-0}" -eq 1 ] || return 0
    rm -rf "${IDIOT_VM_DIR:?}/.boot.lock"
    vm_boot_locked=0
}

# Print the names of all VMs, one per line.
vm_names() {
    [ -d "${IDIOT_VM_DIR}" ] || return 0
    for _vn in "${IDIOT_VM_DIR}"/*; do
        [ -f "${_vn}/vm.conf" ] && printf '%s\n' "${_vn##*/}"
    done
}

# Print the names of the running VMs, one per line.
vm_running_names() {
    vm_names | while IFS= read -r _vrn; do
        vm_running "${_vrn}" && printf '%s\n' "${_vrn}"
    done
}

# Print the VM a command acts on: $1 when given (dying unless it exists),
# else the only running VM; with several, a picker when a terminal is
# attached and fzf is found, else die listing them. With $2 = any and no
# VM running, the only VM. Use as `name="$(vm_resolve ...)" || exit 1`.
vm_resolve() {
    if [ -n "${1:-}" ]; then
        vm_validate_name "${1}"
        vm_exists "${1}" || die "no VM named '${1}' — see: idiot vm list"
        printf '%s' "${1}"
        return 0
    fi
    _vr="$(vm_running_names)"
    if [ -z "${_vr}" ] && [ "${2:-}" = any ]; then
        _vr="$(vm_names)"
        [ -n "${_vr}" ] || die "no VMs — boot one with: idiot vm boot <image>"
        [ "$(printf '%s\n' "${_vr}" | wc -l)" -eq 1 ] ||
            die "no VM is running and there are several ($(printf '%s' "${_vr}" | paste -sd, - | sed 's/,/, /g')) — name one"
    fi
    [ -n "${_vr}" ] || die "no VM is running — boot one with: idiot vm boot <image>"
    if [ "$(printf '%s\n' "${_vr}" | wc -l)" -eq 1 ]; then
        printf '%s' "${_vr}"
    elif [ -t 0 ] && [ -t 2 ] && command -v fzf >/dev/null 2>&1; then
        printf '%s\n' "${_vr}" | pick vm --prompt='vm> ' || exit 1
    else
        die "several VMs are running ($(printf '%s' "${_vr}" | paste -sd, - | sed 's/,/, /g')) — pick one with --name <name>"
    fi
}

# Succeed if host port $1 is free for VM $2: no other running VM records
# it, and (when idiot-helper is there) binding it works, as qemu's hostfwd
# will.
vm_port_free() {
    ! vm_port_holder "${1}" "${2}" >/dev/null || return 1
    _vpf_h="$(helper_path idiot-helper)" || return 0
    "${_vpf_h}" port-free "${1}"
}

# Print the VM other than $2, running or being booted, that forwards host
# port $1 (as its ssh port or a --port forward) and succeed; fail when none
# does.
vm_port_holder() {
    for _vph in $(vm_names); do
        [ "${_vph}" != "${2}" ] || continue
        vm_running "${_vph}" || vm_booting "${_vph}" >/dev/null || continue
        for _vph_p in "$(vm_conf_get "${_vph}" ssh_port)" $(vm_conf_get "${_vph}" ports); do
            [ "${_vph_p%%:*}" != "${1}" ] || {
                printf '%s' "${_vph}"
                return 0
            }
        done
    done
    return 1
}

# Print the ssh port VM $1 boots with: $2 when given (dying when it isn't
# free), else its recorded port if free, else 8022, else the first free
# port in 8023-8122; never one of the host ports in $3 (its own --port
# forwards).
vm_pick_ssh_port() {
    if [ -n "${2:-}" ]; then
        vm_port_free "${2}" "${1}" || die "port ${2} is in use — pick another with --ssh-port"
        printf '%s' "${2}"
        return 0
    fi
    _vpsp="$(vm_conf_get "${1}" ssh_port)"
    if [ -n "${_vpsp}" ] && _vpsp_ok "${_vpsp}" "${1}" "${3:-}"; then
        printf '%s' "${_vpsp}"
        return 0
    fi
    _vpsp=8022
    while [ "${_vpsp}" -le 8122 ]; do
        if _vpsp_ok "${_vpsp}" "${1}" "${3:-}"; then
            printf '%s' "${_vpsp}"
            return 0
        fi
        _vpsp=$((_vpsp + 1))
    done
    die "no free ssh port in 8022-8122 — pick one with --ssh-port"
}

# Succeed if $1 is free for VM $2 and not among the ports in $3.
_vpsp_ok() {
    case " ${3} " in
    *" ${1} "*) return 1 ;;
    esac
    vm_port_free "${1}" "${2}"
}

# Stop the swtpm serving state directory $1, if it is still running, and
# forget its pid file. Ubuntu's AppArmor profile for swtpm refuses signals
# from the user's processes, so when kill doesn't work this sends the TPM
# control channel's shutdown command (CMD_SHUTDOWN) over swtpm.sock.
vm_swtpm_stop() {
    _vss_pidf="${1}/swtpm.pid"
    [ -f "${_vss_pidf}" ] || return 0
    _vss="$(tr -dc '0-9' <"${_vss_pidf}")"
    if [ -n "${_vss}" ] && kill -0 "${_vss}" 2>/dev/null; then
        kill "${_vss}" 2>/dev/null || :
        sleep 0.2
        if kill -0 "${_vss}" 2>/dev/null &&
            _vss_h="$(helper_path idiot-helper)"; then
            "${_vss_h}" swtpm-shutdown "${1}/swtpm.sock" 2>/dev/null || :
        fi
    fi
    rm -f "${_vss_pidf}"
}

# ---- a system user at first boot (vm boot --user) ------------------------

# The headers of every assertion in the stream on stdin, as
# <n><TAB><key><TAB><value> lines (n counts assertions from 1), a list
# item as <key>[] and, for an assertion followed by a signature,
# <n><TAB>signed<TAB>yes. An assertion starts at a "type:" line, its
# headers end at the first blank line; the body and signature that follow
# are base64 and never start with "type:".
vm_assert_headers() {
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

# Die unless system-user stream $1 would be imported by a guest booting
# image $2, naming why not (the cases snapd skips silently); say so when
# the image's model can't be read. Warn when it has no password and none
# of ~/.ssh/*.pub. Prints the system-user's username.
vm_user_check() {
    [ -f "${1}" ] || die "--user: file not found: ${1}"
    if [ "$(head -c 4096 "${1}" | tr -d ' \t\r\n' | head -c 1)" = '{' ]; then
        die "--user: ${1} is an unsigned draft — sign it first: idiot assertion sign ${1}"
    fi
    _vuc_h="$(vm_assert_headers <"${1}")"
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

    # the image's model: its current recovery system's
    _vuc_w="$(mktemp -d)" || die "can't create a temporary directory"
    (
        require sfdisk
        require mdir "install mtools"
        require mcopy "install mtools"
        image_load "${2}" "${_vuc_w}" "${2}"
    ) >/dev/null 2>&1
    if [ ! -s "${_vuc_w}/model" ]; then
        say "${YELLOW}Couldn't read the model of ${2} (not an Ubuntu Core 20+ image, or sfdisk and mtools are missing): attaching the system user unchecked${RESET}"
        rm -rf "${_vuc_w:?}"
    else
        _vuc_mh="$(vm_assert_headers <"${_vuc_w}/model")"
        rm -rf "${_vuc_w:?}"
        _vuc_m() { printf '%s\n' "${_vuc_mh}" | awk -F '\t' -v k="${1}" '$1 == 1 && $2 == k { print $3; exit }'; }
        _vuc_mbrand="$(_vuc_m brand-id)"
        _vuc_model="$(_vuc_m model)"
        [ "${_vuc_brand}" = "${_vuc_mbrand}" ] ||
            die "--user: the system-user is for brand ${_vuc_brand:-?}, but ${2}'s model ${_vuc_model} is brand ${_vuc_mbrand} — the guest would ignore it"
        if [ "${_vuc_auth}" != "${_vuc_brand}" ]; then
            _vuc_sua="$(_vuc_m system-user-authority)
$(printf '%s\n' "${_vuc_mh}" | awk -F '\t' '$1 == 1 && $2 == "system-user-authority[]" { print $3 }')"
            printf '%s\n' "${_vuc_sua}" | grep -qxF -e '*' -e "${_vuc_auth}" ||
                die "--user: the system-user is signed by ${_vuc_auth}, which neither is the brand ${_vuc_brand} nor is in the model's system-user-authority — the guest would ignore it"
        fi
        _vuc_models="$(_vuc_list models)"
        if [ -n "${_vuc_models}" ] && ! printf '%s\n' "${_vuc_models}" | grep -qxF "${_vuc_model}"; then
            die "--user: the system-user is for models $(printf '%s' "${_vuc_models}" | paste -sd, - | sed 's/,/, /g'), not ${_vuc_model} — the guest would ignore it"
        fi
        _vuc_series="$(_vuc_list series)"
        _vuc_mseries="$(_vuc_m series)"
        if [ -n "${_vuc_series}" ] && ! printf '%s\n' "${_vuc_series}" | grep -qxF "${_vuc_mseries:-16}"; then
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

# Write stream $1 as auto-import.assert on a new 1 MiB FAT filesystem in
# image file $2 (no partition table: snap auto-import mounts the disk).
vm_user_drive() {
    tool_path mkfs.vfat >/dev/null || missing_tool mkfs.vfat "install the dosfstools package"
    tool_path mcopy >/dev/null || missing_tool mcopy "install the mtools package"
    rm -f "${2}"
    tool mkfs.vfat -C "${2}" 1024 >/dev/null 2>&1 || die "couldn't make the system user's drive ${2}"
    tool mcopy -i "${2}" "${1}" ::/auto-import.assert ||
        die "couldn't write auto-import.assert to ${2}"
}

# Print the user to log in to VM $1 as: its recorded system user, else
# the Launchpad user; die naming both ways to set one.
vm_login_user() {
    _vlu="$(vm_conf_get "${1}" user)"
    [ -z "${_vlu}" ] || {
        printf '%s' "${_vlu}"
        return 0
    }
    _vlu="$(lp_user_value)"
    [ -n "${_vlu}" ] ||
        die "no user to log in to VM '${1}' as — set your Launchpad user (idiot lp set <username>), or give the VM a system user (idiot vm boot --user <file>)"
    printf '%s' "${_vlu}"
}

# ssh options for every connection to a VM. Host keys aren't checked: a
# VM's host key changes on every reset. VM_SSH_EXTRA adds options (no
# spaces inside one), e.g. '-o BatchMode=yes' or '-t'.
VM_SSH_OPTS='-o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR'

# Run ssh to the VM on host port $1 as user $2, passing the remaining
# arguments to ssh as they are (as `idiot vm ssh` does).
vm_ssh_raw() {
    _vsr_port="${1}"
    _vsr_user="${2}"
    shift 2
    # option lists are words split on spaces, whatever the caller's IFS
    _vsr_ifs="${IFS}"
    IFS=' '
    # shellcheck disable=SC2086
    set -- -p "${_vsr_port}" -l "${_vsr_user}" ${VM_SSH_OPTS} ${VM_SSH_EXTRA:-} localhost "$@"
    IFS="${_vsr_ifs}"
    ssh "$@"
}

# Run a command in the VM on host port $1 as user $2: each remaining
# argument reaches the guest as one word, quoted for its shell.
vm_ssh() {
    _vs_port="${1}"
    _vs_user="${2}"
    shift 2
    _vs_cmd=''
    for _vs_word in "$@"; do
        _vs_cmd="${_vs_cmd:+${_vs_cmd} }$(shell_quote "${_vs_word}")"
    done
    vm_ssh_raw "${_vs_port}" "${_vs_user}" "${_vs_cmd}"
}

# Run scp with the VM on host port $1 as user $2 (the guest is localhost:).
vm_scp() {
    _vsc_port="${1}"
    _vsc_user="${2}"
    shift 2
    _vsc_ifs="${IFS}"
    IFS=' '
    # shellcheck disable=SC2086 # option lists are words split on spaces
    set -- -P "${_vsc_port}" ${VM_SSH_OPTS} ${VM_SSH_EXTRA:-} -o "User=${_vsc_user}" "$@"
    IFS="${_vsc_ifs}"
    scp "$@"
}

# Snapshots: an internal qcow2 snapshot of disk.qcow2 tagged with the
# snapshot's name, and ${state}/snapshots/<name>/ holding copies of
# fw_vars.fd and tpm2-* and snapshot.conf (created=<unix time>, vars=0|1,
# tpm=0|1; key=value, never sourced). snapshots/.restoring names the
# snapshot a restore was interrupted in.

# Print VM $1's snapshots directory, or that of its snapshot $2.
vm_snapshot_dir() {
    printf '%s/snapshots%s' "$(vm_dir "${1}")" "${2:+/${2}}"
}

# Die unless $1 is a valid snapshot name: as a VM name, and not digits
# only (qemu-img takes an argument that is a snapshot ID as that ID).
vm_validate_snapshot_name() {
    case "${1}" in
    '' | .* | -* | *[!A-Za-z0-9._-]*) ;;
    *[!0-9]*) [ "${#1}" -gt 32 ] || return 0 ;;
    esac
    die "invalid snapshot name '${1}': use 1-32 letters, digits, '.', '-' and '_', not starting with '.' or '-' and not digits only"
}

# Print the value of key $3 in snapshot $2 of VM $1 (empty if unset).
vm_snapshot_conf_get() {
    _vscg="$(vm_snapshot_dir "${1}" "${2}")/snapshot.conf"
    [ -f "${_vscg}" ] || return 0
    awk -v k="${3}=" 'index($0, k) == 1 { print substr($0, length(k) + 1); exit }' "${_vscg}"
}

# Print the names of VM $1's snapshots (its snapshots/ directories), one
# per line, oldest first.
vm_snapshot_names() {
    _vsnd="$(vm_snapshot_dir "${1}")"
    [ -d "${_vsnd}" ] || return 0
    for _vsn in "${_vsnd}"/*; do
        [ -d "${_vsn}" ] || continue
        _vsn="${_vsn##*/}"
        printf '%s %s\n' "$(vm_snapshot_conf_get "${1}" "${_vsn}" created | tr -dc '0-9')" "${_vsn}"
    done | sort -n -k 1,1 | awk '{ print $2 }'
}

# Print the internal snapshot tags of VM $1's disk overlay, one per line
# (none without an overlay). Works while qemu has the overlay open (-U).
vm_snapshot_tags() {
    _vst="$(vm_dir "${1}")/disk.qcow2"
    [ -f "${_vst}" ] || return 0
    tool qemu-img snapshot -l -U "${_vst}" | awk 'NR > 2 { print $2 }'
}

# Print what is missing from snapshot $2 of VM $1, one part per line;
# nothing when it is whole. $3: the overlay's tags (vm_snapshot_tags),
# when the caller has them.
vm_snapshot_problem() {
    _vsp_d="$(vm_snapshot_dir "${1}" "${2}")"
    _vsp_tags="${3-$(vm_snapshot_tags "${1}")}"
    printf '%s\n' "${_vsp_tags}" | grep -qxF -- "${2}" ||
        printf '%s\n' "the disk snapshot in disk.qcow2"
    if [ ! -f "${_vsp_d}/snapshot.conf" ]; then
        printf '%s\n' "snapshot.conf"
        return 0
    fi
    [ "$(vm_snapshot_conf_get "${1}" "${2}" vars)" != 1 ] || [ -f "${_vsp_d}/fw_vars.fd" ] ||
        printf '%s\n' "the copy of fw_vars.fd"
    [ "$(vm_snapshot_conf_get "${1}" "${2}" tpm)" != 1 ] || vm_snapshot_has_tpm "${_vsp_d}" ||
        printf '%s\n' "the copy of the TPM state"
}

# Succeed if directory $1 holds TPM state (tpm2-* files).
vm_snapshot_has_tpm() {
    for _vsht in "${1}"/tpm2-*; do
        [ -f "${_vsht}" ] && return 0
    done
    return 1
}
