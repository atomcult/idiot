# inspect Specification

## Purpose

Looking inside the things Ubuntu Core development produces without booting
or installing them: a Core disk image (its model, seed and, once booted,
snapd's state), a snap file's metadata, and this machine's snap changes.

## Requirements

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

### Requirement: Extracting snapd's state
`--extract-state` SHALL be the older form of `idiot inspect state -o
<file> <disk.img>`: it keeps working, but SHALL NOT be listed in
`inspect image`'s help, and SHALL say on stderr that `idiot inspect state
-o <file> <disk.img>` is the way to save the state.

With `--extract-state [<file>]` (or `--extract-state=<file>`), given
before the image, `idiot inspect image` SHALL also save the image's snapd
`state.json`, redacted as `idiot inspect state` redacts it, to `<file>`,
or to `./state.json` when no file is given, readable and writable by the
user only (replacing a file already there, as it always has), and say
where it was saved and how many values were redacted.
The argument after `--extract-state` SHALL be taken
as the file only when another argument follows it. `--extract-state=` with
no file SHALL fail before inspecting. When the image has no readable snapd
state (never booted, or its ubuntu-data encrypted), the command SHALL print
the summary and then fail saying no state could be saved. Options SHALL
come before the image; an option after it SHALL fail with the usage
message.

#### Scenario: Save the state
- **WHEN** the user runs `idiot inspect image --extract-state st.json booted.img` on a booted image
- **THEN** `st.json` holds the image's snapd state as valid JSON with its secrets redacted, with mode `0600`, and the command exits zero

#### Scenario: Option after the image
- **WHEN** the user runs `idiot inspect image booted.img --extract-state`
- **THEN** the command fails with `usage: idiot inspect image [options] <disk.img>`

#### Scenario: Default file
- **WHEN** the user runs `idiot inspect image --extract-state booted.img` on a booted image
- **THEN** the redacted state is saved to `./state.json`

#### Scenario: Empty file name
- **WHEN** the user runs `idiot inspect image --extract-state= booted.img`
- **THEN** the command fails saying `--extract-state=` needs a file name, before inspecting

#### Scenario: No state in the image
- **WHEN** the user runs `idiot inspect image --extract-state st.json fresh.img` on an image that has never booted
- **THEN** the summary is printed, then the command fails saying the image has no snapd state to save, and `st.json` isn't created

#### Scenario: Secrets left behind
- **WHEN** the image's snapd state holds a device session macaroon and the user runs `idiot inspect image --extract-state st.json booted.img`
- **THEN** `st.json`'s `data.auth.device.session-macaroon` is `<redacted>`

#### Scenario: The newer form named
- **WHEN** the user runs `idiot inspect image --extract-state st.json booted.img`
- **THEN** stderr says `idiot inspect state -o st.json booted.img` is the way to save the state, and `idiot inspect image --help` doesn't list `--extract-state`

### Requirement: Snap metadata
`idiot inspect snap <snap-file>` SHALL print the snap's `snap/snapcraft.yaml`
if the snap contains one and its `meta/snap.yaml` otherwise, on stderr,
highlighted as YAML when `bat` is available. A file that contains neither
SHALL fail naming both paths; a missing file SHALL fail with `file not
found`. It SHALL need unsquashfs. With `--packages` it SHALL instead
report the snap's stage packages (see Snap stage packages); its help SHALL
list `--packages`, `--check`, `--tsv` and `--json`.

#### Scenario: Snap without its snapcraft.yaml
- **WHEN** the user runs `idiot inspect snap idiot_v0.1.0_amd64.snap` (which carries only meta/snap.yaml)
- **THEN** the snap's `meta/snap.yaml` is printed, starting `name: idiot`

#### Scenario: Not a snap
- **WHEN** the user runs `idiot inspect snap README.md`
- **THEN** the command fails saying neither snap/snapcraft.yaml nor meta/snap.yaml was found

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

### Requirement: Comparison output
`idiot inspect diff` SHALL group its human-readable output by section
(model, system, seed snaps, partitions, and with `--state` installed snaps
and connections), omitting sections with no difference, and SHALL mark
each item present only in the first image `-`, only in the second `+`,
and in both but different `~` with each changed field's two values. It
SHALL color that output only when stdout is a terminal and `NO_COLOR` is
unset. With `--tsv` it SHALL instead print one line per differing field,
with five tab-separated columns: section (`model`, `system`, `seed`,
`partition`, `installed`, `connection`), item (the header, snap,
partition or connection), field, the value in the first image and the
value in the second, an empty value meaning the item is absent from that
image; `--tsv` output SHALL never be colored. Messages SHALL go to stderr
in both modes.

#### Scenario: Piped
- **WHEN** the user runs `idiot inspect diff a.img b.img | less`
- **THEN** the output contains no color escape sequences

#### Scenario: Machine-readable
- **WHEN** the user runs `idiot inspect diff --tsv a.img b.img` and only pc-kernel's revision differs, 1400 in `a.img` and 1500 in `b.img`
- **THEN** stdout is exactly the line `seed`, `pc-kernel`, `revision`, `1400`, `1500` separated by tabs

#### Scenario: Snap only in one image
- **WHEN** `b.img` seeds an optional snap `a.img` lacks and the user runs `idiot inspect diff --tsv a.img b.img`
- **THEN** stdout has a `seed` row for that snap's revision and one for its channel, each with an empty first value

### Requirement: Assertion summary
`idiot assertion show [--remote] [--no-verify] <file|->` SHALL read an
assertion stream from the file, or from stdin when given `-`, and print on
stdout, for each assertion in the order they appear:
- its type, its primary key headers, `authority-id`, the brand or account
  it is about, `sign-key-sha3-384`, and its `timestamp` and `revision`
  when present;
- its remaining headers, a multi-line header summarised by its number of
  entries unless the type's summary below shows it;
- for `model`: each snap with its type, default channel, presence and id,
  and each validation set with its mode (a pre-UC20 model: its kernel,
  gadget and required snaps);
- for `account-key`: the public key's algorithm, size and SHA3-384, and
  its `since`/`until` validity;
- for `validation-set`: each snap with its presence and revision;
- for `system-user`: its models, `since`/`until` and the number of SSH
  keys, showing only whether a password is set and never the password
  hash;
- for `snap-declaration` and `snap-revision`: the snap's id, name,
  publisher or developer, and for a revision its number, size and
  SHA3-384;
- for any other type: its headers and its body's size.
It SHALL color that output only when stdout is a terminal and `NO_COLOR`
is unset. It SHALL fail on a missing file, on input with no assertion in
it, and on an assertion it can't parse (naming its position in the
stream). JSON input SHALL fail saying it is an unsigned model, not a
signed assertion. It SHALL NOT need python3 or any other tool from the host or a
component; `snap`, when it is installed, only adds keys.

#### Scenario: A signed model
- **WHEN** the user runs `idiot assertion show ubuntu-core-24-amd64.model`
- **THEN** stdout shows `type: model`, brand `canonical`, model `ubuntu-core-24-amd64`, grade `signed`, its signing key, and a table of its snaps (pc, pc-kernel, core24, snapd, console-conf…) with type, default channel, presence and id

#### Scenario: From stdin
- **WHEN** the user runs `snap known account-key account-id=canonical | idiot assertion show -`
- **THEN** every account-key in the stream is summarised in turn, each with its name, key size and SHA3-384

#### Scenario: System user password
- **WHEN** the user inspects a system-user assertion that carries a password hash
- **THEN** the output says a password is set and contains no part of the hash

#### Scenario: Unsigned model
- **WHEN** the user runs `idiot assertion show ubuntu-core-24-amd64.json`
- **THEN** the command fails saying the file is an unsigned model, not a signed assertion

#### Scenario: Not an assertion
- **WHEN** the user runs `idiot assertion show README.md`
- **THEN** the command fails saying no assertion was found

#### Scenario: Host without Python
- **WHEN** the host has no python3 and the user runs `idiot assertion show ubuntu-core-24-amd64.model`
- **THEN** the same summary is printed, and the signature is checked, as on a host with python3

### Requirement: Assertion signatures
Unless given `--no-verify`, `idiot assertion show` SHALL report for
each assertion one of:
- `verified`, naming the trusted key the chain ends at, when its
  signature and each signature up the chain of account-keys verify and
  the chain ends at a key in this machine's snapd assertion database or
  at Canonical's root key, which idiot bundles together with Canonical's
  `models` key (itself checked against the root);
- `invalid`, saying why, when a signature in the chain doesn't match, a
  signing account-key's `account-id` isn't the signed assertion's
  `authority-id`, or the assertion's timestamp is outside the key's
  `since`/`until`;
- `unverified`, naming the missing key, when an account-key in the chain
  isn't in the stream, the local database, or (with `--remote`) the
  store.
It SHALL look up account-keys in the stream first, then in the local
database, then among the bundled keys, and in the store only with
`--remote`; without `--remote` it
SHALL make no network request. It SHALL NOT change the local assertion
database and SHALL NOT need root or store credentials. When `snap` isn't
available it SHALL use only the stream and the bundled keys, and say so
on stderr. The command SHALL exit 1, after printing every assertion,
when any assertion is `invalid`, and 0 otherwise.

#### Scenario: Canonical model, offline
- **WHEN** the user runs `idiot assertion show ubuntu-core-24-amd64.model` without `--remote`, on a classic host whose snapd has never seen Canonical's `models` key
- **THEN** the model is `verified` through the bundled `canonical/models` key, ending at `canonical/root`, and no network request is made

#### Scenario: Brand key not known locally
- **WHEN** the user inspects a model signed by a brand key this machine's snapd has never seen, without `--remote`
- **THEN** the model is `unverified`, naming the key's SHA3-384 and suggesting `--remote`, and the command exits zero

#### Scenario: Fetching the key
- **WHEN** the user runs the same command with `--remote` and the store has the brand's account-key
- **THEN** the key is fetched, its own signature checked up to `canonical/root`, and the model is `verified`

#### Scenario: Tampered assertion
- **WHEN** one header of a signed model has been edited after signing
- **THEN** the model is `invalid` (the signature doesn't match), every other assertion in the stream is still reported, and the command exits 1

#### Scenario: Skipping verification
- **WHEN** the user runs `idiot assertion show --no-verify pc.model`
- **THEN** the summary is printed with no signature status, `snap` isn't run, and the command exits zero

### Requirement: Assertion cross-checks
For a `model` assertion, `idiot assertion show` SHALL warn on stderr
when:
- its `store` header differs from the active store (`UBUNTU_STORE_ID`),
  or it names a store and no store is active, or a store is active and it
  names none; the warning SHALL name the saved store (`idiot store`) whose
  ID is the model's `store`, when there is one;
- a model with the same `brand-id` and `model` exists in a cloned model
  repository (`idiot model`) with a different revision or different
  content, naming that file and both revisions;
- its `authority-id` differs from its `brand-id`.
When a saved model is identical it SHALL say so on stderr, naming the
file. These checks SHALL NOT change the exit status.

#### Scenario: Wrong store active
- **WHEN** `UBUNTU_STORE_ID` is `acme-store-id` and the user inspects a model whose `store` header is `other-store-id`, saved with `idiot store add other other-store-id`
- **THEN** stderr warns the model's store is `other-store-id` (saved as `other`) while `acme-store-id` is active, and the command still exits zero

#### Scenario: Saved model is newer
- **WHEN** the user inspects revision 2 of a model and the canonical clone holds revision 3 of the same brand and model
- **THEN** stderr warns that the saved model differs, naming its file and revision 3

#### Scenario: Matches a saved model
- **WHEN** the user inspects a file copied with `idiot model pick --signed`
- **THEN** stderr says it matches the saved model, naming the file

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
  is read in the guest over its recorded ssh port as the VM's login user
  (its system user, else the Launchpad user: see "Reading a VM's state as
  its login user")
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
- **WHEN** the VM `a` is running and its login user has passwordless sudo, and the user runs `idiot inspect state --name a`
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

### Requirement: Exploring snapd's state
On a terminal, `idiot inspect state` SHALL open the state in idiot's
full-screen terminal UI: an explorer whose top line names the source and
how many values were redacted, with one tab per view. Each view lists its
items with a detail pane beside the list for the highlighted item, or
below it when the terminal is narrower than 100 columns. The views, on
keys 1 to 5 in this order, are:
- Snaps: each snap's name, current revision, tracked channel and type.
  The detail shows whether it is active, its flags (classic, devmode,
  jailmode), every revision in its sequence with the current one marked,
  and the snap's state.
- Connections: each connection's plug and slot as `snap:name`, its
  interface, and whether it was made automatically, by the gadget, by
  hotplug or is undesired. The detail shows the connection's state.
- Changes: each change's id, status, time (ready, else spawn) and summary,
  in id order. The detail shows its tasks with their status and the
  `ERROR` lines of their logs. Enter SHALL open the change's tasks.
- Tasks of a change: each task's id, status, kind and summary. The detail
  shows its spawn and ready times, the tasks it waits for, the names of
  its data members and its whole log, with `ERROR` lines highlighted.
- Systems: the recovery systems, as the Recovery systems requirement
  describes. Enter on a system that has an entry in `seeded-systems`
  SHALL open the Tree at that entry.
- Tree: the state as a JSON tree that folds. Objects and arrays are
  folded until opened with Enter or Right, and closed with Left. Each row
  shows its key or `[n]` index and, for a scalar, its value; the detail
  shows the value under the row as indented JSON.

The bottom line SHALL show the path taken as a breadcrumb trail (for
example `Changes › 7 › tasks › 23`).

The explorer SHALL open on the Snaps view, or the one given with `--view
snaps|connections|changes|systems|tree`. Enter on a snap, connection or
task SHALL open the Tree at that item, unfolded to it.

Going back (Backspace or Escape) SHALL return to the view, row and filter
the user came from. Going back from a top-level view, or `q` anywhere,
SHALL exit zero, print nothing on stdout and leave nothing behind.

`/` SHALL filter the current view as the user types, matching anywhere in
a row's text (in the Tree, a row's dotted path), and Escape SHALL clear
the filter before it goes back.

A view with nothing in it SHALL show `(none)` and stay open. Every view
and detail SHALL show only the redacted state.

#### Scenario: Kept revisions
- **WHEN** the snap `pc-kernel` has revisions 1801, 1855 and 1900 in its sequence with 1900 current, and the user highlights it in the Snaps view
- **THEN** the detail pane lists the three revisions with 1900 marked current

#### Scenario: A failed change
- **WHEN** change 7 is in the Error state because a task's hook failed, and the user presses Enter on it in the Changes view
- **THEN** the tasks of change 7 are listed, and highlighting the failed one shows its log with the `ERROR` line highlighted

#### Scenario: Back from tasks
- **WHEN** the user is in the tasks of change 7 and presses Escape
- **THEN** the Changes view is shown again with change 7 highlighted, and a second Escape exits zero

#### Scenario: Back to where you were
- **WHEN** the user filters the Changes view to `refresh`, highlights the third row, opens its tasks and presses Backspace
- **THEN** the Changes view is shown with the `refresh` filter and the third row highlighted, and pressing Escape twice more clears the filter and then exits zero

#### Scenario: Tree at a snap
- **WHEN** the user presses Enter on `pc` in the Snaps view
- **THEN** the Tree opens unfolded to `data.snaps.pc` with that row highlighted, and the breadcrumb reads `Snaps › pc › tree`

#### Scenario: Tree at a system
- **WHEN** the user presses Enter on the `current` system in the Systems view
- **THEN** the Tree opens unfolded to `data.seeded-systems.[0]` with that row highlighted

#### Scenario: Keys for the views
- **WHEN** the user presses `4` and then `5`
- **THEN** the Systems view and then the Tree are shown

#### Scenario: Raw tree
- **WHEN** the user switches to the Tree and types `/snaps.pc.sequence`
- **THEN** only the rows whose paths contain `snaps.pc.sequence` are shown, with their parents, and each shows its value in the detail pane

#### Scenario: A preseeded image
- **WHEN** the state holds snaps but no changes and the user switches to the Changes tab
- **THEN** the view shows `(none)` and the explorer stays open

#### Scenario: No terminal
- **WHEN** the user runs `idiot inspect state st.json | cat` without `--json` or `-o`
- **THEN** the command fails saying to pass `--json` or `-o <file>`, before reading the source

### Requirement: Redacting snapd's secrets
`idiot inspect state` SHALL replace every secret in the state before
anything from it is shown, written to a file or printed, and SHALL offer
no way to turn that off. A secret is:
- under `data.auth`: each user's `macaroon`, `discharges`,
  `store-macaroon` and `store-discharges`, the device's
  `session-macaroon`, and `macaroon-key`;
- `data.snap-cookies` (whose member names are the cookies) and
  `data.refresh-privacy-key`;
- anywhere in the state, the value of a member whose name, ignoring case,
  contains `macaroon`, `discharge`, `password`, `passphrase`, `secret`,
  `token`, `cookie`, `credential` or `private`, or is `key` or ends in
  `-key` or `_key`, except `instance-key` and `hotplug-key` (which name a
  snap instance and a device);
- anywhere in the state, a string that is a base64-encoded serialised
  macaroon (it starts `MDAx` and is at least 64 characters long), and the
  user and password of a URL (`scheme://user:pass@host`), which SHALL
  become `scheme://<redacted>@host`.
A redacted string SHALL become `<redacted>`. Under a redacted member,
every string, number and boolean SHALL become `<redacted>`, an array SHALL
keep its length, and an object's member names SHALL become `<redacted-1>`,
`<redacted-2>`… in order. Everything else, including user names, email
addresses, the device's brand, model and serial, and key IDs, SHALL be
kept. The command SHALL never write the unredacted state to a file, except
an image's ubuntu-data copy in a temporary directory readable by the user
only, removed before the explorer opens. It SHALL say on stderr how many
values were redacted.

#### Scenario: A logged-in device
- **WHEN** a Core device's state has a user who ran `snap login`, with a macaroon and two discharges, and a device session macaroon, and the user runs `idiot inspect state --json st.json`
- **THEN** stdout holds the user's email and the device's serial, the macaroons read `<redacted>`, `discharges` is an array of two `<redacted>`, and no part of any macaroon or discharge appears

#### Scenario: Snap cookies
- **WHEN** the state's `snap-cookies` maps two cookies to `pc` and `snapd`
- **THEN** the tree view shows `data.snap-cookies.<redacted-1>` and `data.snap-cookies.<redacted-2>`, and neither cookie appears anywhere in the explorer

#### Scenario: A secret in snap configuration
- **WHEN** `snap set my-app db.password=hunter2` was run on the device and the user opens the tree at `data.config.my-app`
- **THEN** `db.password` reads `<redacted>` and the snap's other options are shown as set

#### Scenario: Proxy credentials
- **WHEN** core's `proxy.http` is `http://bob:hunter2@proxy:3128`
- **THEN** it is shown as `http://<redacted>@proxy:3128`

#### Scenario: Count on stderr
- **WHEN** the user runs `idiot inspect state --json st.json >out.json` on a state with seven secrets
- **THEN** stderr says 7 values were redacted, and `out.json` is valid JSON

### Requirement: Exporting the redacted state
With `--json`, `idiot inspect state` SHALL print the redacted state as
indented JSON on stdout instead of opening the explorer. With `-o <file>`
it SHALL write the redacted state to `<file>`, readable and writable by
the user only, refusing to overwrite an existing file unless `--force` is
given, and say where it was saved. Either SHALL work without a terminal.

`--view systems --json` SHALL instead print the Recovery systems rows as
a JSON array on stdout. Each element SHALL have `label`, `brand-id`,
`model`, `revision`, `grade`, `timestamp`, `seed-time` (null when never
seeded from), `current`, `default`, `recovery`, `good`, `seeded`,
`in-seed` (null when the seed wasn't read) and `actions` (the derived
mode names: `install`, `recover`, `factory-reset`, `run`).

`--json` and `-o` together, `-o` with `--view`, or `--json` with any
`--view` but `systems`, SHALL fail with the usage message. Messages SHALL
go to stderr.

#### Scenario: Piped to jq
- **WHEN** the user runs `idiot inspect state --name a --json | jq '.data.snaps | keys'`
- **THEN** jq prints the VM's installed snap names, and stdout carried no messages or color codes

#### Scenario: Saved to a file
- **WHEN** the user runs `idiot inspect state -o redacted.json --local`
- **THEN** `redacted.json` holds the redacted state with mode `0600`, and stderr names it

#### Scenario: File exists
- **WHEN** `redacted.json` exists and the user runs `idiot inspect state -o redacted.json st.json`
- **THEN** the command fails naming the file and `--force`, and the file is unchanged

#### Scenario: Systems as JSON
- **WHEN** the user runs `idiot inspect state --view systems --json booted.img`
- **THEN** stdout holds a JSON array with one element per recovery system, each with its label, model, flags and derived actions

#### Scenario: Another view as JSON
- **WHEN** the user runs `idiot inspect state --view changes --json st.json`
- **THEN** the command fails with the usage message

### Requirement: Snap stage packages
`idiot inspect snap --packages [--check] [--tsv | --json] <snap-file>`
SHALL read the primed stage packages (`name=version` entries) from the
snap's `snap/manifest.yaml` and compare each with the Ubuntu archive for
the snap's series and architecture:
- The series SHALL come from the snap's base (`base:` in the manifest,
  else in `meta/snap.yaml`; for a base snap, its own name): core20 focal,
  core22 jammy, core24 noble, core26 resolute. The architecture SHALL be
  the manifest's, else the first in `meta/snap.yaml`, else the host's.
- The archive's version of a package SHALL be the newest in the series'
  `-updates` and `-security` pockets for that architecture (all
  components), with the pocket it is in; when both have the same version,
  `security`.
- Each package SHALL get a status: `current` (the snap's version is the
  newest), `outdated` (the archive has a newer one), `newer` (the snap's is
  newer than the archive's) or `release` (neither pocket has the package:
  it hasn't been updated since the series was released).

The rows SHALL go to stdout, sorted by name: package, version in the snap,
archive version (empty for `release`), pocket (empty for `release`),
status. On a terminal the table SHALL have a header and colour the status
(`outdated` from -security in red, from -updates in yellow). `--tsv` SHALL
print the same columns tab-separated, with no header and no colour.
`--json` SHALL print an object with the snap's name, version, base,
series and architecture, and a `packages` array of objects with the same
fields. After the rows, stderr SHALL say how many packages are outdated
and how many of those have a fix in -security.

Without `--check` the exit status SHALL be 0 whatever the packages'
status. With `--check` it SHALL be 1 when any package has a newer version
in -security, and 0 otherwise (only -updates being newer does not fail).

The archive's indexes SHALL be fetched over the network and verified with
gpgv against the Ubuntu archive keyring, as `idiot pkg refresh` verifies
its own: an index that doesn't verify, or an `InRelease` older than the
one already verified, SHALL NOT be used. When a pocket can't be fetched,
the last verified copy SHALL be used, saying so and when it was fetched;
with none, the command SHALL fail naming the pocket. A list SHALL be
downloaded only when the archive's has changed since the last verified
copy. These indexes SHALL NOT change what `idiot pkg` installs, lists or
searches. The keyring SHALL be the one the snap ships, else the host's
`/usr/share/keyrings/ubuntu-archive-keyring.gpg`; with neither, the
command SHALL fail naming it.

A snap without `snap/manifest.yaml` SHALL fail saying the snap was built
without build info and that building it with `SNAPCRAFT_BUILD_INFO=1` (as
Launchpad does) adds it. A manifest with no stage packages SHALL say so
and exit 0. A snap with base `bare`, no base or an unknown base SHALL fail
saying idiot can't tell which Ubuntu series it was built from. For focal
(past standard support) the command SHALL run and say that later fixes go
to Ubuntu Pro (ESM), which it can't see.

#### Scenario: An outdated library
- **WHEN** a core22 amd64 snap's manifest lists `libssl3=3.0.2-0ubuntu1.10` and jammy-security has 3.0.2-0ubuntu1.19
- **THEN** stdout has a row for libssl3 with 3.0.2-0ubuntu1.10, 3.0.2-0ubuntu1.19, security and outdated

#### Scenario: Unchanged since release
- **WHEN** the manifest lists a package that neither jammy-updates nor jammy-security has
- **THEN** its row has an empty archive version and pocket and the status `release`

#### Scenario: Check in CI
- **WHEN** the user runs `idiot inspect snap --packages --check app.snap` and only jammy-updates has a newer version of one package
- **THEN** the command exits 0 and stderr says 1 package is outdated, none with a fix in -security

#### Scenario: Check fails on a security fix
- **WHEN** the user runs `idiot inspect snap --packages --check app.snap` and jammy-security has a newer libssl3
- **THEN** the command exits 1

#### Scenario: Built without build info
- **WHEN** the user runs `idiot inspect snap --packages app.snap` on a snap with no snap/manifest.yaml
- **THEN** the command fails saying to build it with `SNAPCRAFT_BUILD_INFO=1`

#### Scenario: Another architecture
- **WHEN** the user on an amd64 host inspects a core24 arm64 snap
- **THEN** the packages are compared with noble-updates and noble-security for arm64, from ports.ubuntu.com

#### Scenario: idiot pkg untouched
- **WHEN** the user inspects a core22 snap and then runs `idiot pkg search ripgrep` under the core26 snap
- **THEN** the search shows resolute's ripgrep only

#### Scenario: Second run
- **WHEN** the user inspects the same snap twice in a row
- **THEN** the second run downloads only the `InRelease` files

#### Scenario: Script output
- **WHEN** the user runs `idiot inspect snap --packages --json app.snap | jq -r '.packages[] | select(.status == "outdated") | .name'`
- **THEN** stdout is the outdated packages' names, one per line

### Requirement: Recovery systems
`idiot inspect state` SHALL show the device's recovery systems, merged
from three sources:
- the state's `data.seeded-systems` (newest first) and
  `data.default-recovery-system`;
- the seed's `systems/<label>` directories and the one-line headers of
  each one's `model`, when the source has a seed;
- ubuntu-data's modeenv (`mode`, `recovery_system`,
  `current_recovery_systems`, `good_recovery_systems`), when the source
  has one.

There SHALL be one row per label found in any of them, in label order,
showing:
- the label;
- the model as `<brand-id>/<model>` and its revision (a model without a
  `revision` header is revision 0);
- the seed time, blank when the system was never seeded from;
- its flags:
  - `current`: the system running now, as snapd decides it: the first
    entry of `seeded-systems` in run mode (or when modeenv wasn't read),
    and modeenv's `recovery_system` in any other mode;
  - `default`: it is `default-recovery-system`;
  - `recovery`: it is in `current_recovery_systems`;
  - `good`: it is in `good_recovery_systems`;
  - `not seeded`: in the seed but not in `seeded-systems`;
  - `missing`: in the state or modeenv but not in the seed, only when the
    seed was read.

The detail SHALL add:
- the model's grade and timestamp;
- the time it was made default;
- whether a seed refresh created it;
- the actions snapd offers for it in run mode, marked as derived:
  Reinstall, Recover, Factory reset and Run normally for the current
  system, and Install, Recover and Factory reset for any other.

A source without a seed (a state file or stdin) SHALL show only what the
state records, and the top line SHALL say the seed wasn't read. A source
with no recovery systems in any of the three (a classic host) SHALL show
`(none)` and say it isn't an Ubuntu Core 20+ system. Nothing in the view
SHALL change the device: no command offered reboots into, creates or
removes a system. Model headers and modeenv SHALL be read without sudo,
and SHALL be shown only through the same redaction as the state.

#### Scenario: Two systems after a remodel
- **WHEN** the image's seed holds `20240603` and `20241110`, `seeded-systems` lists `20241110` then `20240603`, and `default-recovery-system` is `20241110`, and the user runs `idiot inspect state --view systems booted.img`
- **THEN** both rows are listed with their models, `20241110` is flagged `current` and `default`, `20240603` is not, and both have seed times

#### Scenario: A system never seeded from
- **WHEN** the seed holds `20240603` and `20250101`, and `seeded-systems` lists only `20240603`
- **THEN** `20250101` is listed with a blank seed time and the flag `not seeded`, and its detail offers Install, Recover and Factory reset

#### Scenario: Actions on the current system
- **WHEN** the user highlights the `current` system
- **THEN** the detail lists Reinstall, Recover, Factory reset and Run normally, marked as what snapd offers in run mode

#### Scenario: A state file
- **WHEN** the user runs `idiot inspect state --view systems st.json` on a state with one entry in `seeded-systems`
- **THEN** that system is listed as `current`, no row is flagged `not seeded` or `missing`, and the top line says the seed wasn't read

#### Scenario: A classic host
- **WHEN** the user runs `idiot inspect state --local --view systems` on Ubuntu classic
- **THEN** the view shows `(none)` and says this isn't an Ubuntu Core 20+ system, and the explorer stays open

#### Scenario: Systems for a script
- **WHEN** the user runs `idiot inspect state --view systems --json --name a | jq -r '.[] | select(.current) | .label'`
- **THEN** jq prints the label of the system VM `a` was seeded from, and stdout carried only the JSON array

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

### Requirement: Reading a VM's state as its login user
When `idiot inspect state --name <vm>` reads a running VM's state over
ssh, it SHALL log in as the VM's recorded login user (see the `vm`
capability, "The VM's login user"). Without one, it SHALL log in as the
Launchpad user. Its errors about ssh and sudo SHALL name the user it
tried.

#### Scenario: A VM with a system user
- **WHEN** VM `a` runs, was booted with `--user` for the system-user `ada`, and no Launchpad user is set
- **THEN** `idiot inspect state --name a --json` reads the state over ssh as `ada`, and stdout carries only the JSON

### Requirement: Control characters in an assertion's text
Wherever idiot prints an assertion's headers or body for a person to read
(`idiot assertion show`, the summary `idiot assertion fetch` prints, the
lines `idiot assertion push` shows before asking, and the problems
`idiot assertion check` and the writer report), a control character in
that text (C0 other than tab and newline, DEL, and C1) SHALL be printed
in a visible escaped form (`\x1b` for ESC) and never as itself, so the
text can't move the cursor, change colours, set the terminal's title or
overwrite another line. Outputs that are the assertion byte for byte
(`idiot assertion fetch --raw` and `-o`) SHALL be unchanged.

#### Scenario: An escape sequence in a header
- **WHEN** `evil.assert` is a model assertion whose `display-name` holds ESC `[2J` and the user runs `idiot assertion show evil.assert`
- **THEN** the output shows `\x1b[2J` in the display name, holds no ESC byte, and the `signature:` line is where it is for any other file

#### Scenario: Before publishing
- **WHEN** a signed assertion's `name` header holds ESC `]0;x` BEL and the user runs `idiot assertion push` on it
- **THEN** the line shown before the question has `\x1b]0;x\x07` in it and no ESC or BEL byte

#### Scenario: A problem that quotes the value
- **WHEN** a draft's `model` holds a control character and the user runs `idiot assertion check` on it
- **THEN** the problem reported quotes the value with the character escaped

#### Scenario: Raw stays raw
- **WHEN** the store serves an assertion and the user runs `idiot assertion fetch --raw` for it
- **THEN** stdout is the assertion byte for byte
