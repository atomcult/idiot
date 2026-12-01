## MODIFIED Requirements

### Requirement: Detached VMs
`idiot vm boot --detach` (and `idiot vm --detach <image>`) SHALL start the
VM in the background and return once QEMU has started it, leaving the VM
running after the command, and the shell it ran in, have gone. It SHALL
check and refuse what a foreground boot checks and refuses, and fail with
QEMU's error when QEMU cannot start the VM. On success it SHALL say the
VM's name and ssh port and name `idiot vm console`, `idiot vm logs
--console -f` and `idiot vm stop`, and print nothing on stdout. A detached
VM's serial console SHALL be a socket in its directory that
`idiot vm console` connects to, and SHALL still be logged as for a
foreground VM. A detached VM's emulated TPM
SHALL keep running with it, and SHALL still stop when QEMU exits, however
QEMU exits. `--detach` SHALL apply only to the boot it is given with: it
SHALL NOT be recorded in the VM's settings.

#### Scenario: Boot and carry on
- **WHEN** the user runs `idiot vm boot --detach --tpm core.img` in a terminal
- **THEN** the command returns to the prompt with the VM's name and ssh port, `idiot vm list` shows the VM running, `idiot vm logs --console -f` shows the guest booting, and the message names `idiot vm console`

#### Scenario: Stop a detached VM
- **WHEN** the VM `a` was booted with `--detach --tpm` and the user runs `idiot vm stop a`
- **THEN** the guest shuts down, qemu exits, and no swtpm for `a` remains

#### Scenario: QEMU cannot start
- **WHEN** the user runs `idiot vm boot --detach --name a core.img -- -no-such-flag`
- **THEN** the command fails with QEMU's error, the VM is not running, and no swtpm for `a` remains

#### Scenario: Not remembered
- **WHEN** the VM `a` was booted with `--detach`, stopped, and the user runs `idiot vm boot --name a`
- **THEN** the VM boots in the foreground on the terminal's serial console

## ADDED Requirements

### Requirement: Attaching to a VM's console
`idiot vm console [--name <n> | <n>]` SHALL connect the terminal to the
serial console of a running VM booted with `--detach`: what the user types
SHALL reach the guest and the guest's output SHALL appear, until the user
presses `Ctrl-]`, which SHALL end the command and leave the VM running. The
terminal SHALL be put back as it was however the command ends. The VM
SHALL be chosen as for `idiot vm ssh`. It SHALL refuse, naming the reason:
when the VM isn't running; when it was booted in the foreground (its
console is on the terminal that booted it); when another `idiot vm
console` is attached to it; and when stdin isn't a terminal. The console
log SHALL keep being written while attached.

#### Scenario: Type into console-conf
- **WHEN** the VM `a` was booted with `--detach` and the user runs `idiot vm console a`
- **THEN** the guest's console appears, keys typed reach it, and `Ctrl-]` returns to the shell with `a` still running

#### Scenario: Already attached
- **WHEN** one `idiot vm console a` is attached and the user runs another
- **THEN** the second fails saying `a`'s console is already attached

#### Scenario: Foreground VM
- **WHEN** the VM `b` was booted in the foreground and the user runs `idiot vm console b` in another terminal
- **THEN** it fails saying `b`'s console is on the terminal that booted it

#### Scenario: Log kept
- **WHEN** the user attaches to `a`'s console, types, and detaches
- **THEN** `idiot vm logs --console a` shows what the guest printed meanwhile
