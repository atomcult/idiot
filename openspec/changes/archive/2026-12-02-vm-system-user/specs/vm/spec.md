## ADDED Requirements

### Requirement: A system user at first boot
`idiot vm boot --user <file>` SHALL give the VM a system user that snapd
creates by itself, with no console-conf. `<file>` SHALL hold exactly one
signed system-user assertion. It may also hold other assertions, as
`idiot assertion sign --chain` writes them.

idiot SHALL copy the file into the VM's state directory with mode 0600,
since it may hold a password hash. It SHALL write the assertions as
`auto-import.assert` at the root of a small FAT filesystem image there,
without root. It SHALL attach that image to qemu as a read-only USB mass
storage disk marked removable. The drive SHALL be attached on every boot
of the VM until `--no-user` is given. `--no-user` SHALL detach it and
remove the drive, the copy and the recorded user. A later `--user`
SHALL replace them. `vm reset` SHALL keep the drive, so a reset VM gets
the user again on its next first boot.

Before qemu starts, idiot SHALL refuse the file, naming the reason, when:
- it holds no signed system-user, or more than one, or is an unsigned
  JSON draft (the error names `idiot assertion sign`);
- the model of the VM's image (its current recovery system's) has a
  `brand-id` other than the system-user's `brand-id`;
- the system-user's `authority-id` is neither the brand nor in the
  model's `system-user-authority` list (`system-user-authority: "*"`
  accepts any authority);
- the system-user lists `models` without the model's `model`, or
  `series` without the model's `series`;
- its `until` has passed;
- its `sign-key-sha3-384` is not the model's, and the file has no
  account-key with that `public-key-sha3-384` (the error names
  `idiot assertion sign --chain`).

When the image's model can't be read (not an Ubuntu Core 20+ image, or
the tools to read it are missing), idiot SHALL say so on stderr and
still attach the drive. It SHALL warn, and still attach it, when the
system-user has no password and none of `~/.ssh/*.pub` is among its
`ssh-keys`.

`--user` SHALL need `mkfs.vfat` and `mcopy`, the host's or the `core`
component's. Without them, the error SHALL name the `core` component.
Help for `vm boot` SHALL say that snapd creates the user only on a
device with no users yet. So a user made through console-conf, or by an
earlier `--user`, means a new one is not created.

#### Scenario: First login without console-conf
- **WHEN** the user boots a new VM with `idiot vm boot --detach --user kiosk-user.assert kiosk.img`, where `kiosk-user.assert` holds a system-user `ada` signed with `--chain` for the brand and model of `kiosk.img`, with the user's SSH key
- **THEN** once the guest has seeded, `idiot vm ssh -- id -un` logs in with no prompt and prints `ada`, and `idiot vm ssh -- sudo -n true` succeeds

#### Scenario: Wrong brand
- **WHEN** the system-user's `brand-id` is `abc` and the image's model's is `xyz`
- **THEN** `idiot vm boot --user` fails before qemu starts, naming both brands, and creates no VM state

#### Scenario: Model not listed
- **WHEN** the system-user lists `models: [kiosk]` and the image's model is `gateway`
- **THEN** the boot fails naming `gateway` and the system-user's models

#### Scenario: Missing account-key
- **WHEN** the system-user is signed by a key other than the model's and the file holds only the system-user
- **THEN** the boot fails, saying the guest can't verify it, and names `idiot assertion sign --chain`

#### Scenario: Unsigned draft
- **WHEN** the user gives `ada.json` written by `idiot assertion new system-user`
- **THEN** the boot fails naming `idiot assertion sign ada.json`

#### Scenario: Kept across boots and resets
- **WHEN** the VM `a` was created with `--user ada.assert`, is stopped, then booted again with `idiot vm boot --name a`, and later reset with `idiot vm reset a`
- **THEN** each boot attaches the same drive, and the reset keeps it

#### Scenario: Detaching
- **WHEN** the user runs `idiot vm boot --name a --no-user`
- **THEN** qemu starts with no USB drive, and the VM's copy of the assertion, its drive and its recorded user are gone

#### Scenario: No core tools
- **WHEN** the host has no `mkfs.vfat` and `idiot+core` isn't installed
- **THEN** `idiot vm boot --user ada.assert core.img` fails before qemu starts, naming the `core` component

### Requirement: The VM's login user
A VM booted with `--user` SHALL record the system-user's `username` as its
login user. `idiot vm ssh`, `scp`, `install` and `logs` SHALL log in as
the chosen VM's recorded login user. Without one, they SHALL log in as the
Launchpad user (`idiot lp`), as before. With neither, they SHALL fail
naming both `idiot lp set <username>` and `idiot vm boot --user`.
`vm ssh --port` and `vm scp --port` with no VM SHALL still use the
Launchpad user. `idiot vm ssh --help` SHALL say which user it logs in as.

#### Scenario: Recorded user over Launchpad's
- **WHEN** `IDIOT_LP_USER` is `jdoe` and VM `a` was booted with a system-user `ada`
- **THEN** `idiot vm ssh --name a` connects as `ada`

#### Scenario: No user at all
- **WHEN** no Launchpad user is set and the running VM has no recorded login user
- **THEN** `idiot vm install hello-world` fails before any ssh or download, naming `idiot lp set` and `idiot vm boot --user`
