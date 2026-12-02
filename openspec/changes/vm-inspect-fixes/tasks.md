## 1. Compressed images

- [x] 1.1 Add `image_kind <file>` to `share/image.sh` (moved from `cmd/inspect/state`'s `_kind`). It prints `qcow2`, `json`, `xz`, `gzip`, `zstd`, `bzip2` or `image`, from the first bytes. Add `image_compressed_hint <file> <format>`, which prints the decompress command: `-dk` when the name has the format's suffix, `-dc … > <file>.raw` otherwise. Make `cmd/inspect/state` use `image_kind`. Verify: `make check`; on gzip and xz copies of a test image, `sh -c '. share/common.sh; include image.sh; image_kind f'` prints the format.
- [x] 1.2 In `cmd/vm` `do_run`, include `image.sh` and refuse a compressed image, given or recorded, before the state directory or `vm.conf` is written. Use the message and hint from the vm spec's "Compressed images". Verify: `idiot vm boot x.img.gz` fails naming `gzip -dk x.img.gz`, and `idiot vm list` doesn't show `x.img`.
- [x] 1.3 In `cmd/inspect/image`, `cmd/inspect/diff` and `cmd/inspect/state`, refuse a compressed disk the same way, naming the file, before `image_load`. Verify: `idiot inspect diff a.img b.img.gz` fails naming `b.img.gz`, with empty stdout.
- [x] 1.4 Add checks:
  - `tests/bare-host.d/inspect`: gzip `b.img`, then check `inspect image` and `inspect diff` refuse it with the hint.
  - `tests/bare-host.d/vm-second`: `vm boot` of a gzipped blank image fails and creates no VM.

  Verify: bare-host in a `local:` container, or ask the user.
- [x] 1.5 Document it in the README's VM and inspect sections, and in `skills/using-idiot/references/commands.md`: decompress cdimage's `.img.xz` first, with `xz -dk`. Verify: grep for `xz -dk` in both.
- [x] 1.6 Run `make check` until it passes, then commit: `fix(vm,inspect): refuse compressed images with the command that decompresses them`.

## 2. KVM and architectures in `vm boot`

- [x] 2.1 In `_build_machine_flags`, use KVM only when `/dev/kvm` is readable and writable. When it exists but isn't, say (DIM, stderr) that the CPU is emulated because `/dev/kvm` can't be used, naming `sudo usermod -aG kvm $USER` and a new login. Verify: as a non-root user outside the `kvm` group on a host with `/dev/kvm`, `idiot vm boot --detach <blank.img>` prints the note and the VM starts (`idiot vm list` shows it running).
- [x] 2.2 Add `VM_ARCHES='amd64 arm64 armhf i386 riscv64'` to `share/vm.sh`. Check `--arch` against it while parsing, failing with the list. An existing VM whose recorded arch isn't in it fails naming `idiot vm delete`. Verify: `idiot vm boot --arch x86 core.img` fails listing the five, and `ls ${IDIOT_VM_DIR}` has no `core`.
- [x] 2.3 Make `_needs_firmware` false for i386 whatever `sb` is, and say once at boot that i386 boots QEMU's BIOS without secure boot when `sb` is 1. Verify: `idiot vm boot --detach --arch i386 blank.img` on amd64 starts the VM, with the note and no "UEFI firmware is not supported".
- [x] 2.4 Add to `tests/bare-host.d/vm-second`:
  - `--arch x86` refused, with no VM left;
  - a cross-architecture TCG boot: a blank image with `--detach --arch arm64 --no-sb` (on amd64; amd64 on arm64) whose `serial.log` shows the UEFI firmware's output within 60 s, then `vm stop`;
  - `--arch i386` on a blank image starts.

  Verify: bare-host in a `local:` container, or ask the user.
- [x] 2.5 Update `cmd/vm`'s `--arch` help line to list the architectures. Update the README and `skills/using-idiot/references/classic-vs-core.md`: emulation when `/dev/kvm` can't be used, and i386 BIOS-only. Verify: `idiot vm --help`, and grep for `i386` in both.
- [x] 2.6 Run `make check` until it passes, then commit: `fix(vm): use KVM only when /dev/kvm opens, and check --arch before creating a VM`.

## 3. Boot claims

- [x] 3.1 In `share/vm.sh`, add:
  - `vm_boot_lock` and `vm_boot_unlock` (a `.boot.lock` directory under `IDIOT_VM_DIR` with the owner's pid; a dead owner's lock is taken over);
  - `vm_booting <name>` (`boot.pid` names a live process running `cmd/vm`).

  Make `vm_port_holder` count VMs that are running or booting. Update the module's header comment. Verify: `make check`, and 3.3's checks.
- [x] 3.2 In `do_run`, take the lock before the "already running" check, and refuse a VM that is `vm_booting` (saying it is being booted). Under the lock, pick the ports, record `ssh_port` and `ports`, write `boot.pid`, then unlock. Remove `boot.pid` in `_cleanup`, and make sure every `die` before the unlock releases the lock. Verify: run `idiot vm boot --detach --name a blank.img & idiot vm boot --detach --name a blank.img` and check one fails saying `a` is being booted. Run the same with `--name a` and `--name b` and check the two ssh ports differ.
- [x] 3.3 Add both concurrent cases to `tests/bare-host.d/vm-second`, and check that no `.boot.lock` or live `boot.pid` is left after `vm stop`. Verify: bare-host in a `local:` container, or ask the user.
- [x] 3.4 Run `make check` until it passes, then commit: `fix(vm): claim a VM and its ports from the moment a boot picks them`.

## 4. `vm reset`, `vm delete` and `vm tpm`

- [x] 4.1 In `do_reset` and `do_delete`, also remove `console.sock`, `console.lock/` (`rm -rf`), `boot.pid` and `swtpm.err`. Verify: after killing a detached `--state-dir` VM's qemu and an attached `vm console`, `idiot vm delete --yes s` removes the directory (no "Kept").
- [x] 4.2 In `do_tpm`, when given a state directory, resolve it with `pwd -P`. If it is a VM's (any `vm_names` entry whose `vm_dir` resolves to the same path), refuse it when that VM is running, naming `idiot vm stop <name>`. For any directory, refuse when its `swtpm.pid` names a live swtpm. Verify: `idiot vm tpm ./state` on a running `--tpm --state-dir ./state` VM fails, and no second swtpm runs (`pgrep -c swtpm` is 1).
- [x] 4.3 Add to `tests/bare-host.d/vm-second`: a detached `--state-dir` VM killed with its console lock left behind, then deleted, leaving no directory; and `vm tpm <state-dir>` of a running `--tpm` VM refused. Verify: bare-host in a `local:` container, or ask the user.
- [x] 4.4 Run `make check` until it passes, then commit: `fix(vm): clean up console files and refuse vm tpm on a running VM's directory`.

## 5. One disk loader for inspect

- [x] 5.1 Move the qcow2 conversion from `cmd/inspect/state`'s `_from_qcow2` to `share/image.sh` as `image_raw <file> <label>`, which prints the raw path (the file itself, or a copy under `${IDIOT_CACHE_DIR}`). Add `image_vm_disk <name> <running-hint>`, which prints a stopped VM's `disk.qcow2`, else its recorded image. Update the header comment. Verify: `make check`; `idiot inspect state` on a qcow2 file still opens (bare-host inspect's qcow2 check).
- [x] 5.2 Make `cmd/inspect/state`'s `_from_vm` use `image_vm_disk`, so a stopped `--in-place` VM is read from its image. Verify: in `tests/bare-host.d/vm-snapshot` (which has an in-place VM), `idiot inspect state --name raw --json` gets past "has no disk yet". It then fails only with "no snapd state yet", since that VM never booted a guest.
- [x] 5.3 Give `cmd/inspect/image` `--name <vm>` and qcow2 disks. A running VM fails naming `idiot vm stop` and `idiot inspect state --name`. Its last line names `idiot inspect state --name <vm>` for a VM. Remove the raw copy on exit. Give `cmd/inspect/diff` qcow2 disks through `image_raw`. Update both helps. Verify: `idiot inspect image <overlay.qcow2>` prints the same summary as for its backing image when the guest never booted, and `idiot inspect image --name <running>` fails.
- [x] 5.4 Add to `tests/bare-host.d/inspect`: a qcow2 overlay of `b.img` (`qemu-img create -b`) read by `inspect image` and `inspect diff` (no differences against `b.img`). Add to `tests/bare-host.d/vm-snapshot`: `inspect image --name` of a stopped overlay VM and of the in-place one, and `inspect state --name raw` past the disk check. Verify: bare-host in a `local:` container, or ask the user.
- [x] 5.5 Document `inspect image --name <vm>` and qcow2 in the README and `skills/using-idiot/references/commands.md`. Verify: grep for `inspect image --name` in both.
- [x] 5.6 Run `make check` until it passes, then commit: `feat(inspect): read VMs and qcow2 disks in inspect image, and in-place VMs in inspect state`.

## 6. The current recovery system and local snaps

- [x] 6.1 Check what ubuntu-image writes for an unasserted snap: build a dangerous UC24 image with `--snap ./local.snap` (or ask the user for one), and list `systems/<label>/snaps/` and `options.yaml`. Record the file name form in the `image.sh` comment. Verify: the comment states it, and the design's open question is answered in the commit message.
- [x] 6.2 Reorder `image_load`:
  1. partitions;
  2. labels and `systems.tsv`;
  3. ubuntu-data;
  4. the current label: from `idiot-helper snapd-state --systems … --json-systems` (`current`) when there is a state, else the only label, else the last in `sort` order, with a note on stderr;
  5. the model;
  6. the seed.

  The `label` file holds the current label. Update the header comments. Verify: `make check`, and 6.5's checks.
- [x] 6.3 In `image_read_seed`, also list `::/systems/<label>/snaps`. Name each snap from `options.yaml` when present, else from the file name. Add a third field `unasserted` in `seeded`, and count those snaps when computing `absent_optional`. Verify: 6.5's checks.
- [x] 6.4 In `cmd/inspect/image`, print `Model:` from the current system, mark it `current` in `Recovery systems:` when there are several, and mark unasserted snaps. In `cmd/inspect/diff`, compare the current label (`system-label`) and include unasserted snaps by name and revision. Verify: 6.5's checks.
- [x] 6.5 Extend `tests/bare-host.d/inspect`'s `mk` with an image whose seed has:
  - `20240603` and `20241110` (listed by `mdir` in that order), each with its own model revision;
  - `systems/20241110/snaps/my-app_x1.snap`, with `my-app` an optional model snap.

  Check that `inspect image` shows `20241110`'s model, the guess note, and `my-app` marked `unasserted`, not `not seeded`. Check that `inspect diff` against a copy with `my-app_x2.snap` shows only `my-app`. The state-based choice is covered by the helper's existing `--json-systems` tests. Add a test there if `current` with two `seeded-systems` entries isn't covered. Verify: bare-host in a `local:` container, or ask the user, and `cargo test -p idiot-helper`.
- [x] 6.6 Update `skills/using-idiot/references/commands.md`'s `inspect image` row (the current system, `unasserted`) and the README's inspect section. Verify: grep for `unasserted` in both.
- [x] 6.7 Run `make check` until it passes, then commit: `fix(inspect): take the image's model from its current recovery system, and list local snaps`.

## 7. Ctrl-C in inspect and assertion commands

- [x] 7.1 In `cmd/inspect/image`, `cmd/inspect/diff`, `cmd/assertion/show`, `cmd/assertion/fetch` and `cmd/assertion/check`, replace `trap 'rm -rf …' EXIT INT TERM HUP` with an EXIT trap plus `trap 'exit 130' INT`, `trap 'exit 143' TERM` and `trap 'exit 129' HUP`. Verify: `idiot inspect image big.img & sleep 0.5; kill -INT $!` exits 130 with no "not found" errors after it, and the work directory is gone.
- [x] 7.2 Run `make check` until it passes, then commit: `fix(inspect,assertion): stop on Ctrl-C instead of carrying on without the work directory`.

## 8. `model pick --force`

- [x] 8.1 In `cmd/model/pick`, add `--force`. Refuse an existing `-o <file>` before the picker opens, and an existing `<dir>/<name>` after the selection, naming the file and `--force`. Check `cp`'s status (`|| die`). Update the help and the header usage line. Verify: `idiot model pick -o existing.model` fails without opening fzf, and the file is unchanged.
- [x] 8.2 Add `tests/bare-host.d/model`. Build a fake clone (a git repo with `canonical/a.model` and `canonical/a.json`) as `IDIOT_MODELS_DIR`, and pick non-interactively with `FZF_DEFAULT_OPTS='--filter=a.model'` (or the picker's existing test hook, if any). Check:
  - `-o -`;
  - `-o new.model`;
  - an existing file refused;
  - `--force`;
  - a directory.

  Verify: bare-host in a `local:` container, or ask the user.
- [x] 8.3 Mention `--force` in `skills/using-idiot/references/commands.md` and the README's model section. Verify: grep.
- [x] 8.4 Run `make check` until it passes, then commit: `fix(model): refuse to overwrite a file in model pick without --force`.

## 9. Test gaps

- [ ] 9.1 Add a `lp set` check to an existing bare-host script, or a new `tests/bare-host.d/lp`:
  - `idiot lp set someone` writes `IDIOT_LP_USER_FILE` and exports `IDIOT_LP_USER` in the wrapper shell;
  - `idiot lp status` shows it;
  - `idiot lp unset` clears it.

  Verify: bare-host in a `local:` container, or ask the user.
- [ ] 9.2 Add unit tests to `tools/idiot-helper/src/snapd_state/views.rs`, using `testdata/state.json`:
  - `change_status` for a change with a failed task;
  - `list_snaps` column alignment;
  - `show_snap` for an unknown snap;
  - `list_connections` with an undesired connection;
  - `pointer_token` escaping `~` and `/`;
  - `summary` of an object and an array.

  Verify: `cargo test -p idiot-helper`.
- [ ] 9.3 Run `make check` until it passes, then commit: `test: cover lp set and idiot-helper's state views`.
