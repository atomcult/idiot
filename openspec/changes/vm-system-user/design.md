# Design

## Context

What snapd does, read from snapd's source (`~/work/snapd`, Nov 2026) and
the core26 snap:
- **How a drive present at boot is read** (checked in task 1.1 against
  the core20, core22, core24 and core26 snaps and snapd's source,
  Dec 2026): `snapd.autoimport.service` (`After=snapd.seeded.service`,
  wanted by `multi-user.target`, on Core only) runs `snap auto-import`
  with no `--mount`. That coldplug run tries every block device whose
  `/sys/block/<dev>/removable` is 1, and its partitions
  (`removableBlockDevices`). The bases' udev rule
  (`66-snapd-autoimport.rules`) also asks for a
  `snapd.autoimport-device@<dev>.service`, for a drive plugged in later.
  No base or snapd ships that unit, so idiot relies on the coldplug run
  only. The rule itself differs: core20 and core22 take any block device
  with a filesystem, while core24 and core26 take only removable ones.
  Either way the drive must be removable for the coldplug run.
- **`snap auto-import`** mounts the device `-t ext4,vfat -o ro` and acks
  `auto-import.assert` from its root as a stream. When the daemon isn't
  up yet, it queues the file and imports it later. When anything was
  added, it asks for automatic user creation. A coldplug run with no
  `--mount` tries every removable device.
- **Automatic creation** (`daemon/api_users.go`) creates nothing on a
  device that already has a user ("device already managed"), or when
  `users.create.automatic` is false. The user it does create is a
  sudoer.
- **`findVerifiedSystemUserAssertion`** checks, in this order:
  - the system-user's `brand-id` is the model's;
  - its authority is the brand, is in `system-user-authority`, or the
    model has `"*"`;
  - `series` and `models`, when listed, include the model's;
  - `serials`, when listed, include the device's serial. A serial-bound
    user waits until the device has a serial.
  - the assertion is valid now.
- **`snap ack`** needs every prerequisite in the stream or in the
  device's database. The seed puts the brand's account and the model's
  account-key there. A user signed with the model's key needs nothing
  more. Any other key needs `--chain`.
- **Dangerous models** can also take `systems/<label>/auto-import.assert`
  in the seed. `image-build` uses that. A VM can't, because the guest
  writes a qcow2 overlay and idiot doesn't write the image.

idiot logs in over ssh today as `require_lp_user`. The callers are
`_vm_target` (install, logs), `do_ssh`, `do_scp` and
`cmd/inspect/state`'s VM reader.

## Goals / Non-Goals

**Goals:**
- An unattended first login for any model grade that idiot can boot,
  with no root and no change to the image.
- Refuse the mistakes that make snapd skip the assertion silently, before
  the boot.
- Real bare-host coverage of the ssh-based commands.

**Non-Goals:**
- Writing or signing the system-user. That is `idiot assertion new` and
  `sign`, which this change doesn't touch.
- cloud-init (`ubuntu-image --cloud-init`) as another way in.
- Telling, from the host, whether the guest created the user.

## Decisions

**A USB disk marked removable, not virtio.** The udev rule reads
`ATTR{removable}`, and virtio-blk disks report 0. qemu gives a removable
disk with `-device qemu-xhci -device usb-storage,drive=<id>,removable=on`,
and the drive is `if=none,format=raw,readonly=on`. xhci is in pc-kernel
and in the generic arm64 and riscv64 kernels, so one form serves every
arch. The arch check is a task (1.1). The other option, a virtio disk
plus `snap auto-import` over ssh, needs a login, which is the very thing
this change provides.

**A bare FAT filesystem, no partition table.** `snap auto-import` tries a
removable disk itself when it has no partitions. `mkfs.vfat -C <img>
<KiB>` makes the file as the user, and `mcopy -i <img>` writes into it.
Both are in the core component, beside the `sfdisk`/`mdir` that
`inspect image` already uses. A 1 MiB image holds any system-user stream.

**Attached on every boot.** snapd ignores the drive on a managed device,
so attaching it again costs nothing. It also means `vm reset` and
snapshot restore (both keep settings) bring the user back without the
user remembering a flag. The drive is rebuilt from the kept copy on each
boot, so it can't drift from it.

**The login user is recorded in vm.conf.** The system-user's `username`
is stored as `user`. `vm_login_user <name>` returns it, else falls back
to `require_lp_user`. It goes in `share/vm.sh`, so `cmd/inspect/state`
shares it. The Launchpad user stays the default: VMs made through
console-conf behave as before.

**Checks in sh against the image's model.** `image_partitions` and
`image_read_model` already put the model's headers in a work directory.
The system-user's headers are read the same way: lines before the first
blank line, list items under `models:` and `series:`. No Rust is needed.
The signature isn't verified here, because the guest does that. idiot
only checks the things the guest would otherwise skip silently.

## Risks / Trade-offs

- [Auto-import's timing or the udev rule differ between bases] → Checked
  (task 1.1): the coldplug `snapd.autoimport.service` that reads a drive
  present at boot is the same on core20, core22, core24 and core26. The
  udev rules differ (core24+ want removable devices) but aren't what
  imports a drive attached from the start. That
  `usb-storage,removable=on` on `qemu-xhci` shows `removable` = 1 in the
  guest follows from qemu setting the SCSI removable bit; it is
  confirmed only by `tests/bare-host.d/vm-guest` on a booted guest (not
  run yet).

- [The user's ssh key isn't in the assertion] → a warning before the boot.
  `vm ssh`'s error already names the user and port.
- [A model with console-conf: console-conf still offers itself on the
  console after the user exists] → harmless. The help says the system
  user is the way in.
- [The assertion copy holds a password hash] → mode 0600 in the
  already-private VM directory (`umask 077` in `do_run`). It is never
  printed.
