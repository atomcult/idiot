# Proposal

## Why

A review of `idiot vm` and `idiot inspect` found bugs that each break a
common case:
- `vm boot` turns KVM on whenever `/dev/kvm` exists, so a user outside the
  `kvm` group gets a qemu "Permission denied" instead of a slower,
  working VM.
- A mistyped `--arch` (`x86`) is written to the new VM's settings before
  anything checks it. The VM can then only be deleted. `--arch i386`
  fails with "UEFI firmware is not supported" because secure boot is the
  default, and nothing suggests `--no-sb`.
- Two `vm boot`s started together can take the same ssh port, or boot the
  same VM twice: a VM holds its ports only once qemu runs.
- `vm delete` leaves a `--state-dir` behind after a detached VM was
  killed, because it doesn't remove `console.sock` or `console.lock/`.
- `vm tpm <state-dir>` doesn't check whether that directory is a running
  VM's, so it can start a second swtpm on a live TPM state.
- An `.img.xz` (cdimage's format) boots garbage under `vm boot`, and
  `inspect image` says it may not be an Ubuntu Core image.
- `inspect state --name <vm>` fails on a stopped `--in-place` VM ("has no
  disk yet"): its disk is the image itself.
- `inspect image` reads neither a VM nor a qcow2 disk, unlike `inspect
  state`.
- `inspect image` and `inspect diff` read only the seed's `snaps/`. UC20+
  seeds put unasserted snaps in `systems/<label>/snaps/`, so a dangerous
  image's local snaps are missing, or listed as `not seeded`.
- The image's model is the "first" recovery system's, which is the order
  the seed's directory lists them in. After a remodel, `Model:` can be the
  old model.
- `inspect image`, `inspect diff` and three assertion commands delete
  their work directory on Ctrl-C and then carry on without it.
- `model pick` overwrites an existing file without asking.

## What Changes

- **KVM only when usable:** `vm boot` uses KVM when the target is the
  host's architecture and the user can read and write `/dev/kvm`. When
  `/dev/kvm` exists but can't be opened, it emulates the CPU and says so,
  naming the `kvm` group.
- **Architectures checked first:** `--arch` must be one `idiot vm` can
  boot (amd64, arm64, armhf, i386, riscv64), checked before anything is
  written. i386 has no UEFI firmware, so `--arch i386` boots QEMU's BIOS
  without secure boot and says so, as armhf and riscv64 already do for
  secure boot.
- **Boots don't race:** a boot claims its VM and its ports from the moment
  it picks them until qemu exits. A second boot treats claimed ports as
  taken, and refuses to boot a VM another boot has claimed.
- **`vm delete` and `vm reset`** also remove the console socket and lock.
- **`vm tpm <state-dir>`** refuses a directory that belongs to a running
  VM, or whose swtpm is still running.
- **Compressed images refused:** `vm boot`, `inspect image`, `inspect
  diff` and `inspect state` recognise an xz, gzip, zstd or bzip2 file and
  fail with the command that decompresses it (`xz -dk <file>`).
- **`inspect state --name`** reads a stopped `--in-place` VM from its
  image.
- **`inspect image`** takes `--name <vm>` (a stopped VM: its overlay, or
  its image when in place) and a qcow2 disk, read the way `inspect state`
  reads them. `inspect diff` also takes a qcow2 disk.
- **Local snaps:** `inspect image` and `inspect diff` list the snaps in
  the current system's `systems/<label>/snaps/` too, marked
  `unasserted`.
- **The current recovery system:** the image's model, its snaps and
  `inspect diff`'s system label come from the current recovery system
  (the one `inspect state` flags `current`) when the image's snapd state
  is readable, else from the only system, else from the newest label,
  with a note saying it is a guess.
- **Ctrl-C** ends `inspect image`, `inspect diff`, `assertion show`,
  `assertion fetch` and `assertion check` (code only; no spec change for
  the assertion commands).
- **`model pick`** refuses to overwrite a file unless given `--force`.
- Tests: a cross-architecture TCG boot, `model pick`, `lp set`, a seed
  with local snaps and two recovery systems, and unit tests for
  idiot-helper's `snapd_state/views.rs`.

stdout changes only for `inspect diff`: its `system-label` row (and
`--tsv`) compares the current recovery system instead of the first, and
local snaps appear among the seeded snaps. `inspect image` prints on
stderr. Nothing changes in the eval file. There are no new runtime
dependencies: decompression is left to the user, and the qcow2 reads use
the qemu-img that `inspect state` already needs.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `vm`:
  - "CPU model for the target architecture": KVM only when `/dev/kvm` can
    be opened, with a note otherwise.
  - "Firmware selection": i386 boots the BIOS without secure boot.
  - "Named VMs": `--arch` checked before anything is written; a VM being
    booted can't be booted again.
  - "SSH port per VM": a booting VM's ports are taken.
  - "Deleting a VM": a scenario for a killed detached VM.
  - "Choosing a VM": `vm tpm` refuses a running VM's state directory.
  - ADDED "Compressed images".
- `inspect`:
  - "Image summary": the current recovery system, local snaps, `--name`
    and qcow2.
  - "Comparing two images": the current system's label, local snaps,
    qcow2.
  - "Reading snapd's state": a stopped `--in-place` VM.
  - ADDED "Compressed images".
- `model`:
  - "Picking a model assertion": no overwrite without `--force`.

## Impact

- `cmd/vm`: `_build_machine_flags`, `do_run`'s argument checks and boot
  claim, `do_reset`, `do_delete`, `do_tpm`.
- `share/vm.sh`: the boot claim and lock, `vm_port_holder`.
- `share/image.sh`: compression and qcow2 detection (from `cmd/inspect/
  state`'s `_kind`), the qcow2-to-raw copy (from `_from_qcow2`), choosing
  the current system, `systems/<label>/snaps/`.
- `cmd/inspect/image`, `cmd/inspect/diff`, `cmd/inspect/state`.
- `cmd/assertion/show`, `cmd/assertion/fetch`, `cmd/assertion/check`:
  traps.
- `cmd/model/pick`.
- `tools/idiot-helper/src/snapd_state/views.rs`: unit tests only.
- `tests/bare-host.d/vm`, `vm-second`, `inspect`, and new checks for
  `model pick` and `lp set`.
- README.md and `skills/using-idiot/`: KVM, i386, compressed images,
  `inspect image --name`, `model pick --force`.
