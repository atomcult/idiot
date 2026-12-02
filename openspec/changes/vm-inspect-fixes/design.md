## Context

The fixes are small one by one, but four of them touch shared code:
- `share/vm.sh` decides which ports are free (`vm_port_holder`,
  `vm_port_free`, `vm_pick_ssh_port`). It counts a VM's ports only while
  `vm_running` sees a live qemu in its `qemu.pid`.
- `share/image.sh`'s `image_load` reads one raw image into a work
  directory. `inspect image`, `inspect diff` and `inspect state` all use
  it. Only `cmd/inspect/state` knows a qcow2 disk (`_kind`,
  `_from_qcow2`) and a VM (`_from_vm`).
- `image_read_model` takes the first label `mdir` lists as "the" system.
  It runs before `image_read_data`, which is what reads snapd's state.
- idiot-helper's `snapd-state --systems <file> --json-systems` already
  computes the `current` flag the Systems view shows, from the state,
  the seed's systems and modeenv.

## Goals / Non-Goals

**Goals:**
- One loader for "an Ubuntu Core disk" (raw, qcow2, a stopped VM, and
  refusing compressed files) that all three inspect commands share.
- One definition of the current recovery system, shared with `inspect
  state`.
- A boot claims its VM and ports without a daemon or a new tool.

**Non-Goals:**
- Decompressing images for the user.
- Reading a running VM's disk (`qemu-img -U`): its state is in flux, and
  `inspect state --name` already reads a running guest over ssh.
- Reading ubuntu-boot's `device/model`. It would name the current model
  of an encrypted booted image, but its filesystem differs by gadget
  (ext4 on pc, vfat on pi), and idiot reads nothing there today.
- Booting ppc64el or s390x: idiot has no firmware or machine type for
  them.

## Decisions

**Compressed images are refused, not decompressed.**
- Decompressing into the VM's directory would double the disk use, often
  silently (a UC image is ~4 GB raw).
- The overlay's `image_stat` check would also have to track a derived
  file.
- Refusing costs one command the user runs once. The detection is 6
  magic bytes read with `head -c` and `od`, as `_kind` already does for
  qcow2:
  - xz `fd377a585a00`;
  - gzip `1f8b`;
  - zstd `28b52ffd`;
  - bzip2 `425a68`.
- The hint uses `-dk <file>` when the name ends in the format's suffix,
  since the tool strips the suffix itself, and `-dc <file> > <file>.raw`
  otherwise.

`image_compression <file>` in `share/image.sh` prints the format or
fails. `cmd/vm` includes `image.sh` for it: it is the only part `vm`
needs.

**A boot claim: a per-VM `boot.pid`, written under a global lock.**
- `vm_boot_lock` / `vm_boot_unlock` in `share/vm.sh`: `mkdir
  ${IDIOT_VM_DIR}/.boot.lock` with its owner's pid inside. A lock whose
  pid is dead is taken over, as `console.lock` is in `do_console`.
- It is held only from the "already running" check through picking the
  ssh port and forwards to writing the claim: no qemu-img, swtpm or qemu
  runs under it.
- The claim is `boot.pid` in the VM's directory, holding the pid of the
  `idiot vm boot` process. It is written before the lock is released,
  with `ssh_port` and `ports` already recorded in `vm.conf`. This moves
  `vm_conf_set … ssh_port` up from after `_setup_workdir`.
- `vm_booting <name>` succeeds when `boot.pid` names a live process whose
  command line runs `cmd/vm`, so a recycled pid isn't taken for a boot.
- `vm_port_holder` treats a VM that is `vm_running` or `vm_booting` as
  holding its recorded ports. `do_run` refuses a VM that is
  `vm_booting`.
- `_cleanup` removes `boot.pid` on EXIT. A foreground boot holds the
  claim for qemu's whole life, since the idiot process waits on qemu. A
  detached boot exits once qemu has daemonized, and by then `qemu.pid`
  makes the VM `vm_running`.

The alternative was one global lock held until qemu has bound its ports.
That needs a "qemu is listening" signal for foreground boots that QEMU
doesn't give, and it would serialize every boot for seconds.

**KVM: `[ -r /dev/kvm ] && [ -w /dev/kvm ]`**, as `idiot doctor` already
checks. The note goes on stderr in DIM, like the other boot notes, and
names `sudo usermod -aG kvm $USER` and logging in again.

**Architectures `idiot vm` boots: `VM_ARCHES='amd64 arm64 armhf i386
riscv64'`** in `share/vm.sh`. It is checked while parsing `--arch`, so
nothing is written for a bad one. `snap_arch_to_qemu` is then never
reached with an unknown arch inside `$(…)`. An existing VM whose recorded
arch isn't in the list (made by an older idiot) fails naming `idiot vm
delete`.

For i386, `_needs_firmware` already returns false without secure boot.
With `sb=1` it now also returns false, and `do_run` says i386 boots
QEMU's BIOS without secure boot. That matches what armhf and riscv64 do
when they have no secure-boot firmware. The recorded `sb` stays what was
asked, as it does for those.

**One disk loader in `share/image.sh`:**
- `image_kind <file>` prints `qcow2`, `json`, `xz`/`gzip`/`zstd`/`bzip2`
  or `image`. It moves `_kind` out of `cmd/inspect/state`.
- `image_raw <file> <label>` prints the path of a raw disk to read. For a
  qcow2 disk, that is a `qemu-img convert` copy under
  `${IDIOT_CACHE_DIR}`, which the caller removes. It moves
  `_from_qcow2`'s conversion out of `cmd/inspect/state`.
- `image_vm_disk <name>` prints a stopped VM's disk: its `disk.qcow2`
  when there is one, else its image. That covers `--in-place` and a VM
  never booted from an overlay. It dies for a running VM, with the hint
  the caller passes.

`inspect state`'s `_from_vm` and `_from_qcow2`, and `inspect image` and
`inspect diff`, call these. The raw copy's cleanup joins each command's
existing EXIT trap.

**The current recovery system:**
- `image_load` reads, in order:
  1. the partitions;
  2. the seed's labels and `systems.tsv`;
  3. ubuntu-data (modeenv, state);
  4. then it picks the current label;
  5. then the model and seed for that label.
- With a state, the label is the one `idiot-helper snapd-state --systems
  <file> --json-systems` marks `current`. That is the same rule `inspect
  state` uses, so the two commands agree, and nothing new goes into
  idiot-helper.
- Without one, it is the only label, or the last in `sort` order. Labels
  snapd and ubuntu-image make are dates (`YYYYMMDD[-N]`), so the last
  one is the newest. A note says it was a guess.
- The `label` file keeps its name, and now holds the current label.

**Unasserted snaps:**
- `image_read_seed` also lists `::/systems/<label>/snaps` for the current
  label. It writes those snaps to `seeded` with a third field,
  `unasserted`, which `inspect image` prints as a mark and `inspect diff`
  ignores.
- The name and revision come from the file name, split at the last `_`,
  as for `snaps/`.
- When `systems/<label>/options.yaml` exists, its `snaps:` entries
  (`name`, `unasserted: <file>`) name the snap instead. A local snap's
  file name is not guaranteed to be `<name>_<rev>.snap`.

**Ctrl-C:** the five commands get the pattern the others use:
`trap '<cleanup>' EXIT`, then `trap 'exit 130' INT`, `trap 'exit 143'
TERM` and `trap 'exit 129' HUP`. The EXIT trap then runs once, and the
script stops.

## Risks / Trade-offs

- [A boot killed with SIGKILL leaves `boot.pid`.] → It names a dead pid,
  which `vm_booting` ignores. The next boot overwrites it, and `reset`
  and `delete` remove it.
- [The global lock can be left behind by a SIGKILL during port picking.]
  → Its pid is checked and a dead owner's lock is taken over.
- [The newest-label guess is wrong for hand-made labels.] → It is said on
  stderr, and only used when the state can't be read.
- [A qcow2 read copies the whole disk to the cache.] → `inspect state`
  already does this. `qemu-img convert` writes a sparse file, and the
  copy is removed on exit, Ctrl-C included.
- [`inspect diff`'s `system-label` row changes for multi-system images.]
  → A script comparing two remodelled images sees the current label,
  which is what it meant.

## Open Questions

- The exact file name ubuntu-image gives an unasserted snap in
  `systems/<label>/snaps/` (`<name>_<version>.snap` or `<name>_x1.snap`).
  Reading `options.yaml` makes the name right either way. Task 6.1
  checks it on a real dangerous image, and the revision column shows
  whatever follows the last `_`.
