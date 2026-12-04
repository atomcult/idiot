# Spec Delta

## ADDED Requirements

### Requirement: A state directory is one VM's
A directory given with `--state-dir <dir>` SHALL be accepted only when it
doesn't exist, is empty, or already holds a VM's state (its settings
file); any other directory SHALL be refused before anything is written
there, saying it holds files that aren't a VM's. A directory that is
already another VM's state directory (the same directory, however it is
spelled or linked) SHALL be refused naming that VM. When a boot that
gave a new name a `--state-dir` fails before the VM exists, the name
SHALL NOT be kept. The ports recorded in a state directory's settings
SHALL be checked as `--port` and `--ssh-port` values are before they are
used; settings that don't pass SHALL fail the boot, naming the setting.
`idiot vm delete` and `idiot vm reset` SHALL remove from a `--state-dir`
only what idiot created there: of its snapshots, the directories that
are snapshots, and the snapshots directory itself only when it is then
empty.

#### Scenario: A directory with the user's files
- **WHEN** `./proj` holds `notes.txt` and the user runs `idiot vm boot --name p --state-dir ./proj core.img`
- **THEN** the command fails saying `./proj` holds files that aren't a VM's, nothing is written to `./proj`, and `idiot vm list` shows no `p`

#### Scenario: A directory another VM uses
- **WHEN** the VM `a` was booted with `--state-dir ./vms` and the user runs `idiot vm boot --name b --state-dir ./vms other.img`
- **THEN** the command fails saying `./vms` is VM `a`'s state directory, `idiot vm list` shows no `b`, and `a`'s files are unchanged

#### Scenario: The same directory through a link
- **WHEN** `./link` is a symbolic link to `./vms`, the state directory of VM `a`, and the user runs `idiot vm boot --name b --state-dir ./link other.img`
- **THEN** the command fails naming VM `a`

#### Scenario: Its own VM again
- **WHEN** the VM `a` was booted with `--state-dir ./vms` and stopped, and the user runs `idiot vm boot --name a --state-dir ./vms`
- **THEN** the VM boots again from that directory, as before

#### Scenario: A failed first boot leaves no name
- **WHEN** the user runs `idiot vm boot --name n --state-dir ./new missing.img` and the image doesn't exist
- **THEN** the command fails, and `idiot vm list` shows no `n`

#### Scenario: Recorded ports that aren't ports
- **WHEN** a state directory's settings record the forwards `8080:80,tftp=/home/u` and the user boots the VM it holds
- **THEN** the boot fails naming the recorded forwards, and no emulator is started

#### Scenario: The user's own snapshots directory
- **WHEN** the VM `s` uses `--state-dir ./state`, the user has since made `./state/snapshots/mine/` with a file in it, and runs `idiot vm delete --yes s`
- **THEN** `./state/snapshots/mine/` and its file are kept, idiot says `./state` was kept because it holds other files, and `idiot vm list` no longer shows `s`

### Requirement: Paths the emulator's options can carry
An image whose path has a comma or a space in it SHALL boot as any other
image does. When the directory idiot keeps VMs in has whitespace or a
comma in its path, `idiot vm boot` SHALL fail before anything is started,
naming the directory and that the emulator's options can't carry it.

#### Scenario: A comma in the image's path
- **WHEN** the user runs `idiot vm boot --name c './images/core,24.img'`
- **THEN** the VM boots from that file, and no part of its name is taken as an emulator option

#### Scenario: A space in the image's path
- **WHEN** the user runs `idiot vm boot --name c './My Images/core.img'`
- **THEN** the VM boots from that file

#### Scenario: A VM directory the options can't carry
- **WHEN** `IDIOT_VM_DIR` is `/home/u/My Data/vm` and the user runs `idiot vm boot core.img`
- **THEN** the command fails naming `/home/u/My Data/vm`, and no emulator or TPM is started
