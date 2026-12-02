# Proposal

## Why

The only way into a fresh Ubuntu Core VM today is console-conf:
- the serial console asks for a Launchpad account;
- idiot then logs in as `idiot lp`'s user, with the keys Launchpad has.

A model without console-conf (idiot's own new models, since
`optional-snaps` only proposes it as `optional`) can't be logged into at
all. And console-conf needs a person at the console, so nothing that
logs in can be tested unattended. `tests/bare-host.d/vm-install` stops
before ssh, and no bare-host check runs `vm ssh`, `scp`, `install`,
`logs` or `inspect state --name` against a guest.

snapd already has the unattended way in. At first boot it imports
`auto-import.assert` from a removable drive and creates the system user
it describes. idiot can already write that assertion
(`idiot assertion new system-user`, `idiot assertion sign`); `vm boot`
just can't hand it to the guest.

## What Changes

- **`idiot vm boot --user <file>`** attaches a system-user to the VM:
  - `<file>` is a signed system-user assertion, or a stream holding one
    (as `idiot assertion sign --chain` writes it).
  - idiot writes it as `auto-import.assert` on a small FAT drive in the
    VM's state directory, made with `mkfs.vfat` and `mcopy` (no root).
  - The drive is attached to every boot as a read-only, removable USB
    disk, which is what snapd's auto-import looks for.
  - `--no-user` detaches it.
- **Checks before qemu starts.** Each of these would make snapd skip the
  assertion without a word, so idiot refuses it:
  - the file isn't one signed system-user;
  - it doesn't fit the image's model (brand, `system-user-authority`,
    `models`, `series`, `until`);
  - it is signed by a key that isn't the model's, and the stream lacks
    that key's account-key (the fix: `assertion sign --chain`).

  It warns when none of the user's `~/.ssh/*.pub` keys is in the
  assertion and it has no password.
- **The VM records the login user.** `vm boot --user` records the
  assertion's `username`. `vm ssh`, `scp`, `install`, `logs` and
  `inspect state --name` log in as the recorded user, else as the
  Launchpad user as today.
- **bare-host checks.**
  - Offline: the checks above, on a small Core-like image like the one
    `inspect` builds.
  - With a booted guest (`tests/bare-host --boot-user <dir>`): `vm ssh`,
    `scp`, `install` (a file and a store snap), `logs` and
    `inspect state --name`. The image and assertion come from the
    user's own brand, because a downloaded Canonical image only takes a
    system-user signed by Canonical.

Nothing changes on stdout or in the eval file.

New runtime dependencies:
- `vm boot --user` needs `mkfs.vfat` (dosfstools) and `mcopy` (mtools).
- Its model check reads the image with `sfdisk` and `mdir`/`mcopy`.

All of these are in the `core` component already, so the snap stages
nothing new. Without the host's tools or `idiot+core`, the error names
the `core` component.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `vm`: adds "A system user at first boot" and "The VM's login user".
- `inspect`: adds "Reading a VM's state as its login user".

## Impact

- `cmd/vm`:
  - `do_run` parses `--user` and `--no-user`, checks the assertion,
    builds the drive and adds the USB controller and drive to qemu.
  - `_vm_target`, `do_ssh` and `do_scp` take the login user from the VM.
  - The help for `boot` and `ssh` changes.
- `share/vm.sh`: `vm_login_user <name>` (the recorded user, else
  `require_lp_user`), and the drive builder.
- `share/image.sh`: reused as is (`image_partitions`, `image_read_model`)
  to read the model the assertion is checked against.
- `cmd/inspect/state`: `--name` logs in as `vm_login_user`.
- `tests/bare-host.d/vm-user` (new, offline) and
  `tests/bare-host.d/vm-guest` (new, booted). `tests/bare-host` gets the
  `--boot-user <dir>` option.
- README, `skills/using-idiot/` (first login without console-conf).
