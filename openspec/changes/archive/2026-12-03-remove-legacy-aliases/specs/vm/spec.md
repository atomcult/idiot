## MODIFIED Requirements

### Requirement: Serial console log
The guest's serial console SHALL stay interactive on the terminal running
`idiot vm` (with and without `--gfx`), unless the VM was booted with
`--detach`, and everything the guest writes to it SHALL also be written to
a log file in the VM's state directory. A detached VM's console SHALL be
written only to that log. Each boot SHALL start a new log, keeping the
previous boot's. `idiot vm logs --console [--name <name>]` SHALL print the
current log to stdout; `--previous` SHALL print the previous boot's; `-f`
SHALL keep printing what the guest writes until interrupted. A snap name
and `-n` SHALL be refused with `--console`, and `--previous` without it.
Without a name it SHALL use the only running VM, or, when none is running,
the only VM.

#### Scenario: Read the console of a running VM
- **WHEN** the VM `a` is booting in one terminal and the user runs `idiot vm logs --console --name a | grep -i secure` in another
- **THEN** grep prints the firmware's and kernel's secure boot lines from the current boot

#### Scenario: Console of a detached VM
- **WHEN** the VM `a` was booted with `--detach` and the user runs `idiot vm logs --console -f --name a`
- **THEN** the guest's console output is printed as the guest writes it, until the VM stops or the user interrupts

#### Scenario: After a failed boot
- **WHEN** the VM `a` failed to boot and was booted again, and the user runs `idiot vm logs --console --previous --name a`
- **THEN** the failed boot's console output is printed

#### Scenario: Console and a snap
- **WHEN** the user runs `idiot vm logs --console my-daemon`
- **THEN** the command fails saying a snap can't be given with `--console`, and nothing is printed on stdout

#### Scenario: Old name
- **WHEN** the user runs `idiot vm console-log --previous a`
- **THEN** the command fails without booting or creating a VM, with no note about a new name and nothing on stdout
