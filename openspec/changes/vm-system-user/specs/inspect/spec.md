## ADDED Requirements

### Requirement: Reading a VM's state as its login user
When `idiot inspect state --name <vm>` reads a running VM's state over
ssh, it SHALL log in as the VM's recorded login user (see the `vm`
capability, "The VM's login user"). Without one, it SHALL log in as the
Launchpad user. Its errors about ssh and sudo SHALL name the user it
tried.

#### Scenario: A VM with a system user
- **WHEN** VM `a` runs, was booted with `--user` for the system-user `ada`, and no Launchpad user is set
- **THEN** `idiot inspect state --name a --json` reads the state over ssh as `ada`, and stdout carries only the JSON

## MODIFIED Requirements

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
