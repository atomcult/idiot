## MODIFIED Requirements

### Requirement: Image summary
`idiot inspect image <disk>` SHALL read an Ubuntu Core disk: a raw image,
or a qcow2 disk (an `idiot vm` overlay with its backing image) read
through qemu-img without changing it. `idiot inspect image --name <vm>`
SHALL read the disk of the stopped `idiot vm` VM of that name: its
overlay, or its image for an `--in-place` VM. A running VM SHALL fail
naming `idiot vm stop <vm>` and `idiot inspect state --name <vm>`; a VM
that has never booted from an overlay SHALL be read from its image.
Giving both a disk and `--name`, or neither, SHALL fail with the usage
message.

It SHALL locate the disk's `ubuntu-seed` partition from its GPT and take
the current recovery system as:
- when ubuntu-data is readable and holds snapd's state, the system
  `idiot inspect state` flags `current`;
- otherwise the seed's only system;
- otherwise the last label in label order, saying on stderr that the
  image's state can't tell which system is current and naming the label
  taken.

It SHALL print, on stderr:
- the model as `<brand-id>/<model>`, from the current recovery system's
  model assertion, or `unknown` if the seed has no system;
- every recovery system in the seed under `Recovery systems:`, one line
  each with its label, its model as `<brand-id>/<model>` and the model's
  revision; when ubuntu-data's modeenv is readable, the system it records
  in `recovery_system` marked `installed from`, and the ones in
  `current_recovery_systems` marked `recovery`; when there are several,
  the current one marked `current`;
- whether the image is pre-seeded (`yes` when snapd's state says so);
- the first-boot state: `complete` when ubuntu-data's modeenv says `run`,
  `not yet complete` (with the mode, when one is recorded) otherwise, and
  `encrypted` when ubuntu-data is a LUKS volume;
- every snap in the seed with its revision and the current model's
  default channel for it: the snaps in the seed's `snaps/`, and the
  unasserted snaps in the current system's `systems/<label>/snaps/`,
  marked `unasserted`, with the revision or version their file name
  gives; and every optional snap the model lists but the seed lacks in
  both, marked `not seeded`.

When ubuntu-data is readable and holds snapd's `state.json`, it SHALL end
with one line saying the image has snapd state and naming the command
that explores it: `idiot inspect state <disk>` (or `--name <vm>`). It
SHALL NOT print the installed snaps, connections or changes.

It SHALL need sfdisk, debugfs and mtools, and qemu-img for a qcow2 disk
or a VM's overlay, from the host or the `core` component, and SHALL NOT
need python3. An image without an `ubuntu-seed` partition SHALL fail
saying it may not be an Ubuntu Core image; a missing file SHALL fail with
`image not found`, and an unknown VM with `no VM named` (naming `idiot vm
list`).

#### Scenario: Fresh image
- **WHEN** the user runs `idiot inspect image ubuntu-core-24-amd64.img` on an image that has never booted
- **THEN** it prints the model `canonical/ubuntu-core-24-amd64`, its one recovery system with that model and revision and no marks, `Pre-seeded: no`, `First boot: not yet complete`, and the seeded snaps (pc-kernel, snapd, console-conf, core24, pc) with revisions and channels

#### Scenario: Several recovery systems
- **WHEN** a booted image's seed holds `20240603` and `20241110`, and its modeenv has `recovery_system=20240603` and `current_recovery_systems=20240603,20241110`
- **THEN** `Recovery systems:` lists both, `20240603` marked `installed from` and `recovery`, and `20241110` marked `recovery`

#### Scenario: After a remodel
- **WHEN** a booted image was remodelled from `acme/kiosk` revision 1 (system `20240603`) to revision 2 (system `20241110`), snapd's state lists `20241110` first in `seeded-systems`, and the seed's directory lists `20240603` first
- **THEN** `Model:` is the revision 2 model, `20241110` is marked `current`, and the seeded snaps' channels come from the revision 2 model

#### Scenario: Several systems, no state
- **WHEN** the image's ubuntu-data is encrypted and its seed holds `20240603` and `20241110`
- **THEN** `Model:` is `20241110`'s model, and stderr says the state can't tell which system is current and `20241110` was taken

#### Scenario: Local snaps in a dangerous image
- **WHEN** a dangerous image was built with an unasserted `my-app` snap, which the seed holds in `systems/20240603/snaps/`, and the model lists `my-app` as optional
- **THEN** `my-app` is listed among the seeded snaps, marked `unasserted`, and not as `not seeded`

#### Scenario: A stopped VM
- **WHEN** the VM `a` has booted from an overlay and is stopped, and the user runs `idiot inspect image --name a`
- **THEN** it prints the summary of the VM's disk as the guest left it, ending with a line naming `idiot inspect state --name a`, and the overlay is unchanged

#### Scenario: A qcow2 overlay
- **WHEN** the user runs `idiot inspect image ~/.local/share/idiot/vm/a/disk.qcow2`
- **THEN** it prints the same summary as `idiot inspect image --name a`, instead of asking whether this is an Ubuntu Core image

#### Scenario: A running VM
- **WHEN** the VM `a` is running and the user runs `idiot inspect image --name a`
- **THEN** the command fails naming `idiot vm stop a` and `idiot inspect state --name a`

#### Scenario: Not a Core image
- **WHEN** the user runs `idiot inspect image` on a file with no `ubuntu-seed` partition
- **THEN** the command fails saying the ubuntu-seed partition was not found

#### Scenario: Optional snap not seeded
- **WHEN** the model lists an optional snap that the seed doesn't contain
- **THEN** that snap is listed as `not seeded` with the model's channel

#### Scenario: Host without Python
- **WHEN** the host has no python3 (an Ubuntu Core 26 device with `idiot+core` installed) and the user runs `idiot inspect image ubuntu-core-24-amd64.img`
- **THEN** the same summary is printed as on a host with python3

#### Scenario: After first boot
- **WHEN** the image has completed its first boot without full-disk encryption and the user runs `idiot inspect image booted.img`
- **THEN** `First boot: complete` and the seeded snaps are printed, then a line pointing to `idiot inspect state booted.img`, and no installed snaps, connections or changes

#### Scenario: Encrypted data
- **WHEN** the image's ubuntu-data partition is a LUKS volume
- **THEN** `First boot: encrypted` is printed, the recovery systems are listed without modeenv's marks, and no line points to `idiot inspect state`

### Requirement: Comparing two images
`idiot inspect diff [--state] [--tsv] <a> <b>` SHALL read two Ubuntu Core
disks (raw images or qcow2 disks) the way `idiot inspect image` does and
print, on stdout, only what differs between them:
- the current model assertion's `authority-id`, `brand-id`, `model`,
  `display-name`, `architecture`, `base`, `grade`, `store`, `revision`,
  `timestamp`, `classic` and `sign-key-sha3-384` headers, and the gadget
  and kernel snaps the model names (from its `snaps` list, or its
  `gadget`/`kernel` headers for a pre-UC20 model); a header one model has
  and the other lacks SHALL count as a difference;
- the current recovery system's label (chosen as `idiot inspect image`
  chooses it), whether the image is pre-seeded, and its first-boot state
  (`complete`, `not yet complete` with the mode, or `encrypted`);
- every seeded snap present in only one image, and for a snap in both,
  its revision and the model's default channel for it, counting the
  unasserted snaps in the current system's `systems/<label>/snaps/` as
  seeded;
- every GPT partition, matched by name, present in only one image, and for
  a partition in both, its start, size and type;
- with `--state`, when both images hold readable snapd state: every
  installed snap present in only one, the revision and tracked channel of
  one in both, and every interface connection present in only one.
Options SHALL come before the images. Snapd's changes SHALL NOT be
compared. When `--state` is given and either image has no readable snapd
state, the command SHALL say so on stderr, naming the image, and compare
the rest. The command SHALL need the same tools as `idiot inspect image`,
SHALL fail on a missing file with `image not found` and on a file that
isn't a Core image as `idiot inspect image` does, naming the file, and
SHALL fail with its usage message unless given exactly two images.

#### Scenario: New kernel revision
- **WHEN** `b.img` was built from the same model as `a.img` with a newer pc-kernel and the user runs `idiot inspect diff a.img b.img`
- **THEN** stdout shows pc-kernel's seeded revision in each image (and the model's `timestamp` if it changed), and nothing about the snaps, partitions or headers that are the same

#### Scenario: Different models
- **WHEN** the user compares an image built from `ubuntu-core-24-amd64` with one built from `ubuntu-core-24-amd64-dangerous`
- **THEN** stdout shows the differing `model` and `grade` (and `sign-key-sha3-384` when different keys signed them), and any seeded snap only one of them has

#### Scenario: Identical images
- **WHEN** the user runs `idiot inspect diff a.img copy-of-a.img`
- **THEN** stdout is empty, stderr says the images don't differ, and the command exits zero

#### Scenario: Images differ
- **WHEN** the images differ in anything compared
- **THEN** the command exits zero after printing the differences

#### Scenario: A local snap rebuilt
- **WHEN** `a.img` and `b.img` are dangerous images whose seeds hold different unasserted builds of `my-app` in `systems/<label>/snaps/`
- **THEN** stdout shows `my-app`'s revision or version in each image

#### Scenario: Image and its VM
- **WHEN** the user runs `idiot inspect diff --state core.img ~/.local/share/idiot/vm/core/disk.qcow2` after the VM `core` completed its first boot
- **THEN** stdout shows the first-boot state and the installed snaps that differ, and the overlay is unchanged

#### Scenario: State compared
- **WHEN** both images have completed first boot without encryption and the user runs `idiot inspect diff --state a.img b.img`
- **THEN** stdout also shows installed snaps and connections that differ

#### Scenario: State unreadable
- **WHEN** the user runs `idiot inspect diff --state fresh.img booted.img` and `fresh.img` has never booted
- **THEN** stderr says `fresh.img` has no readable snapd state, the model, system, seed and partition differences are still printed, and no installed snaps or connections are compared

#### Scenario: Not a Core image
- **WHEN** the user runs `idiot inspect diff a.img README.md`
- **THEN** the command fails saying the ubuntu-seed partition of `README.md` was not found

#### Scenario: One image
- **WHEN** the user runs `idiot inspect diff a.img`
- **THEN** the command fails with `usage: idiot inspect diff [options] <a.img> <b.img>`

### Requirement: Reading snapd's state
`idiot inspect state [options] <file|->`, `idiot inspect state [options]
--name <vm>` and `idiot inspect state [options] --local` SHALL read snapd's
`state.json` from exactly one source:
- a file: when its content starts (after whitespace) with `{`, a
  `state.json`; when it is a qcow2 disk, an Ubuntu Core disk read through
  qemu-img without changing it; otherwise an Ubuntu Core disk image, read
  as `idiot inspect image` reads one; `-` SHALL read a `state.json` from
  stdin;
- `--name <vm>`: the `idiot vm` VM of that name; while it runs, the state
  is read in the guest over its recorded ssh port as the Launchpad user
  with `sudo` that never prompts, and while it is stopped, from its disk
  without booting it: its overlay, or for an `--in-place` VM its image;
- `--local`: this machine's `/var/lib/snapd/state.json`, read directly
  when the user is root and through `sudo` otherwise.
Giving no source or more than one SHALL fail with the usage message.
Options SHALL come before a file. It SHALL fail with `file not found` for a
missing file, with `no VM named` (naming `idiot vm list`) for an unknown
VM, saying the input isn't snapd state for JSON that has no `data` object,
saying the image has no snapd state yet for an image or stopped VM that
hasn't completed its first boot, and saying ubuntu-data is encrypted for
one whose ubuntu-data is a LUKS volume. A running VM whose `sudo` asks for
a password SHALL fail saying so instead of prompting. It SHALL need
idiot-helper, and only the tools its source needs: sfdisk, debugfs and
mtools for an image, ssh for a running VM, qemu-img for a stopped VM with
an overlay or a qcow2 file (each
from the host or a component), and sudo for `--local` as a non-root user.
It SHALL NOT need python3 or jq.

With the state, it SHALL read what the Recovery systems view needs from
the same source, and nothing else:
- an image, a qcow2 file or a stopped VM: the seed's `systems/` labels and
  each one's model headers, and ubuntu-data's modeenv;
- a running VM: the same from `/var/lib/snapd/seed/systems` and
  `/var/lib/snapd/modeenv` in the guest, in one more ssh call without
  sudo;
- `--local`: the same on this machine, when they exist;
- a state file or stdin: nothing more.
A seed or modeenv that can't be read SHALL NOT fail the command; the view
SHALL show what was read.

#### Scenario: A saved state file
- **WHEN** the user runs `idiot inspect state st.json` on a file saved with `idiot inspect image --extract-state st.json booted.img`
- **THEN** the explorer opens on that state

#### Scenario: A booted image
- **WHEN** the user runs `idiot inspect state booted.img` on an image that has completed its first boot without encryption
- **THEN** the explorer opens on the image's snapd state, with the seed's recovery systems in the Systems view

#### Scenario: A fresh image
- **WHEN** the user runs `idiot inspect state fresh.img` on an image that has never booted
- **THEN** the command fails saying the image has no snapd state yet

#### Scenario: A running VM
- **WHEN** the VM `a` is running and its Launchpad user has passwordless sudo, and the user runs `idiot inspect state --name a`
- **THEN** the explorer opens on the guest's current snapd state, the Systems view lists the guest's seed systems, and nothing is left in the guest

#### Scenario: A stopped VM
- **WHEN** the VM `a` has completed its first boot and is stopped, and the user runs `idiot inspect state --name a`
- **THEN** the explorer opens on the state the guest last wrote, and the VM's disk is unchanged

#### Scenario: A stopped in-place VM
- **WHEN** the VM `raw` was booted with `--in-place core.img`, completed its first boot and is stopped, and the user runs `idiot inspect state --name raw`
- **THEN** the explorer opens on the state the guest wrote to `core.img`, instead of failing saying the VM has no disk yet

#### Scenario: This machine
- **WHEN** the user runs `idiot inspect state --local` on a classic host
- **THEN** sudo may ask for the user's password, and the explorer opens on this machine's snapd state

#### Scenario: From another device
- **WHEN** the user runs `ssh dev sudo cat /var/lib/snapd/state.json | idiot inspect state -`
- **THEN** the explorer opens on the device's state

#### Scenario: Two sources
- **WHEN** the user runs `idiot inspect state --local st.json`
- **THEN** the command fails with `usage: idiot inspect state [options] <file|-|--name <vm>|--local>`

## ADDED Requirements

### Requirement: Compressed images
`idiot inspect image`, `idiot inspect diff` and `idiot inspect state`
SHALL recognise a disk compressed with xz, gzip, zstd or bzip2 from its
first bytes, whatever its name, and fail before reading it, naming the
file, saying it is compressed and giving the command that decompresses
it as `idiot vm boot` does (see the `vm` capability's "Compressed
images"), instead of saying the ubuntu-seed partition was not found.

#### Scenario: cdimage's download
- **WHEN** the user runs `idiot inspect image ubuntu-core-24-amd64.img.xz`
- **THEN** the command fails saying the image is xz-compressed and naming `xz -dk ubuntu-core-24-amd64.img.xz`

#### Scenario: One of two compressed
- **WHEN** the user runs `idiot inspect diff a.img b.img.xz`
- **THEN** the command fails naming `b.img.xz` and `xz -dk b.img.xz`, and prints nothing on stdout
