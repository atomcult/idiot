# vm Specification

## Purpose

Booting Ubuntu Core and other disk images under QEMU from `idiot vm`, with
optional UEFI secure boot and an emulated TPM, for any supported target
architecture.

## Requirements

### Requirement: CPU model for the target architecture
When the target architecture matches the host and the user can read and
write `/dev/kvm`, `idiot vm` SHALL use KVM with the host CPU. Otherwise it
SHALL emulate the most capable CPU model QEMU offers for that
architecture, so that 64-bit guests boot under emulation. When the target
matches the host and `/dev/kvm` exists but the user can't read or write
it, it SHALL say on stderr that it is emulating the CPU because it can't
use `/dev/kvm`, naming the `kvm` group, and boot.

#### Scenario: arm64 image on an amd64 host
- **WHEN** the user runs `idiot vm boot --arch arm64 core-arm64.img` on an amd64 host
- **THEN** QEMU emulates a 64-bit arm64 CPU and the image's firmware starts

#### Scenario: Native with KVM
- **WHEN** the target matches the host and the user can read and write `/dev/kvm`
- **THEN** the VM runs with KVM acceleration and the host CPU model

#### Scenario: Not in the kvm group
- **WHEN** the target matches the host, `/dev/kvm` exists, and the user is not in the `kvm` group
- **THEN** stderr says the CPU is emulated because `/dev/kvm` can't be used, naming the `kvm` group, and the VM boots without KVM instead of qemu failing with "Permission denied"

### Requirement: Firmware selection
With secure boot (the default) `idiot vm` SHALL boot the architecture's
secure-boot UEFI firmware with Microsoft keys enrolled; armhf and riscv64,
for which no secure-boot firmware exists, SHALL boot their UEFI firmware
without secure boot and say so. i386, for which idiot has no UEFI
firmware, SHALL boot QEMU's BIOS without secure boot, with or without
`--no-sb`, and with secure boot asked for (the default) SHALL say so.
With `--no-sb` it SHALL boot the architecture's UEFI firmware without
secure boot on amd64, arm64, armhf and riscv64. It SHALL use the host's
firmware when the host qemu is used and the firmware is installed, and
the `vm` component's firmware otherwise. If the needed firmware is in
neither, it SHALL fail naming the package that provides it and the `vm`
component.

#### Scenario: No secure boot on arm64
- **WHEN** the user runs `idiot vm boot --arch arm64 --no-sb image.img`
- **THEN** the VM boots non-secure-boot UEFI firmware

#### Scenario: Firmware missing
- **WHEN** the arm64 firmware package is not installed and `idiot+vm` is not installed
- **THEN** the command fails naming `qemu-efi-aarch64` and `snap install idiot+vm`

#### Scenario: Secure boot unavailable
- **WHEN** the user runs `idiot vm boot --arch armhf image.img`
- **THEN** it says no secure boot firmware exists for armhf and boots armhf's UEFI firmware

#### Scenario: i386 with the default secure boot
- **WHEN** the user runs `idiot vm boot --arch i386 image.img`
- **THEN** it says i386 boots QEMU's BIOS without secure boot, and the VM boots instead of failing with "UEFI firmware is not supported"

#### Scenario: Firmware from the component
- **WHEN** the host has no OVMF and `idiot+vm` is installed
- **THEN** `idiot vm boot image.img` boots with secure boot using the component's firmware

### Requirement: Emulated TPM lifetime
With `--tpm`, the emulated TPM SHALL run only for the lifetime of the VM: it
SHALL be stopped when QEMU exits, however QEMU exits.

#### Scenario: VM shut down
- **WHEN** a VM started with `--tpm` exits
- **THEN** no swtpm process for that VM remains

### Requirement: Emulator and TPM from the snap
`idiot vm` SHALL run the host's `qemu-system-<arch>` when installed and the
`vm` component's otherwise, with that qemu's own ROMs and modules (the
component's qemu SHALL NOT use the host's, and the reverse). `--tpm` and
`idiot vm tpm` SHALL use the host's swtpm, or the `tpm` component's
when the host has none. A missing emulator SHALL fail naming
`snap install idiot+vm`, and a missing swtpm `snap install idiot+tpm`.

#### Scenario: VM on Ubuntu Core
- **WHEN** an Ubuntu Core device has `idiot+vm` and `idiot+tpm` installed and the user runs `idiot vm boot --tpm core.img`
- **THEN** the image boots with secure boot and an emulated TPM, with no host packages installed

#### Scenario: Foreign architecture from the component
- **WHEN** the host has no qemu, `idiot+vm` is installed, and the user runs `idiot vm boot --arch riscv64 --no-sb image.img` on an amd64 host
- **THEN** the component's `qemu-system-riscv64` boots the image with the component's RISC-V firmware

#### Scenario: No emulator
- **WHEN** the host has no qemu and `idiot+vm` is not installed
- **THEN** `idiot vm boot image.img` fails naming `snap install idiot+vm`

#### Scenario: TPM without swtpm
- **WHEN** the host has no swtpm, `idiot+tpm` is not installed, and the user runs `idiot vm boot --tpm image.img`
- **THEN** the command fails naming `snap install idiot+tpm` before starting qemu

### Requirement: Saved UEFI variables
`idiot vm vars [--name <name> | <state-dir>]` SHALL list the UEFI
variables stored in the VM's `fw_vars.fd` (an OVMF or AAVMF variable
store): the named VM's, or the given state directory's, or, with neither,
the only running VM's (as in "Choosing a VM"). It SHALL NOT read the
host's own variables. It SHALL print each live variable with its vendor
GUID and size, and for PK, KEK, db and dbx each enrolled X.509 certificate
by subject and the number of entries of each hash type. The listing SHALL
go to stdout and SHALL need no tool from the host or a component. A missing state
directory, an unknown VM, a state directory without `fw_vars.fd`, or a
file that isn't a variable store SHALL fail with an error on stderr.

#### Scenario: Secure boot keys of a VM
- **WHEN** a VM was booted with `idiot vm boot --state-dir ./state image.img` (secure boot) and the user runs `idiot vm vars ./state`
- **THEN** stdout lists the VM's variables, with PK, KEK and db showing the enrolled certificates' subjects (for Ubuntu's OVMF: the Ubuntu OVMF key and Microsoft's KEK and UEFI CAs)

#### Scenario: Named VM
- **WHEN** the VM `a` was booted with secure boot and the user runs `idiot vm vars --name a`
- **THEN** stdout lists `a`'s variables the same way

#### Scenario: Not the host's keys
- **WHEN** the host has its own secure-boot keys enrolled and the user runs `idiot vm vars ./state`
- **THEN** none of the host's certificates appear; only the VM's store is read

#### Scenario: arm64 VM
- **WHEN** an arm64 VM was booted with `--state-dir ./state-arm` and the user runs `idiot vm vars ./state-arm`
- **THEN** its AAVMF variables are listed the same way

#### Scenario: Pipeable
- **WHEN** the user runs `idiot vm vars ./state | grep KEK`
- **THEN** the KEK line is printed by grep

#### Scenario: No saved variables
- **WHEN** the state directory has no `fw_vars.fd`
- **THEN** the command fails on stderr, saying the directory has no `fw_vars.fd`

#### Scenario: Without virt-fw-vars or efitools
- **WHEN** neither virt-fw-vars nor efi-readvar is installed
- **THEN** `idiot vm vars ./state` still lists the variables

#### Scenario: Host without Python
- **WHEN** the host has no python3 and the user runs `idiot vm vars ./state`
- **THEN** the variables are listed the same way

### Requirement: Named VMs
Every VM `idiot vm` boots SHALL have a name and a state directory holding
everything that VM keeps between runs: its disk overlay, UEFI variables,
TPM state, serial log, ssh port and the settings it was launched with
(image, architecture, secure boot, TPM). `--name <name>` SHALL set the
name; without it the name SHALL be the image's file name without its
directory and its `.img` or `.raw` extension, with characters other than
letters, digits, `-`, `_` and `.` replaced by `-`. A name SHALL be 1 to 32
of those characters and SHALL NOT start with `.` or `-`; any other name
SHALL fail before anything is written. `--arch` SHALL be one of the
architectures `idiot vm` boots (amd64, arm64, armhf, i386, riscv64); any
other SHALL fail before anything is written, listing them. The state
directory SHALL be
`${IDIOT_DATA_HOME}/vm/<name>`, or the directory given with
`--state-dir <dir>`, which the VM's name SHALL then refer to until the VM
is deleted. State directories and the files in them SHALL be readable and
writable by the user only. `idiot vm boot --name <name>` without an image SHALL
boot that existing VM again with its recorded settings. `--tpm`/`--no-tpm`,
`--gfx`/`--no-gfx`, `--ssh-port` and `--port` given on the command line
SHALL replace the recorded ones; the image, `--arch`, `--sb`/`--no-sb` and
`--in-place` are fixed when the VM is created, and booting a VM with a
different one SHALL fail, naming the recorded value and
`idiot vm delete <name>`. Booting a VM that is already running
SHALL fail, naming its ssh port. Booting a VM that another `idiot vm boot`
is still starting SHALL fail saying so, before anything is written.

#### Scenario: Today's invocation
- **WHEN** the user runs `idiot vm boot ubuntu-core-24-amd64.img`
- **THEN** the image boots as the VM `ubuntu-core-24-amd64`, with its state in `${IDIOT_DATA_HOME}/vm/ubuntu-core-24-amd64`

#### Scenario: Two VMs from one image
- **WHEN** the user runs `idiot vm boot --name a core.img` in one terminal and `idiot vm boot --name b core.img` in another
- **THEN** both VMs run at the same time, each with its own disk overlay, UEFI variables, TPM state and ssh port

#### Scenario: Boot again by name
- **WHEN** the VM `gadget-test` was booted with `--tpm --arch arm64` and has stopped, and the user runs `idiot vm boot --name gadget-test`
- **THEN** it boots the same image again for arm64 with its TPM, with what the guest wrote last time

#### Scenario: Different image
- **WHEN** the VM `a` was created from `core.img` and the user runs `idiot vm boot --name a other.img`
- **THEN** the command fails naming `core.img` and `idiot vm delete a`, and nothing is booted

#### Scenario: Different architecture
- **WHEN** the VM `a` was created for amd64 and the user runs `idiot vm boot --name a --arch arm64`
- **THEN** the command fails naming `amd64` and `idiot vm delete a`

#### Scenario: Unknown architecture
- **WHEN** no VM `core` exists and the user runs `idiot vm boot --arch x86 core.img`
- **THEN** the command fails saying `x86` isn't an architecture `idiot vm` boots and listing amd64, arm64, armhf, i386 and riscv64, and no VM `core` exists afterwards

#### Scenario: Already running
- **WHEN** the VM `a` is running and the user runs `idiot vm boot --name a`
- **THEN** the command fails saying `a` is running, with its ssh port

#### Scenario: Booted twice at once
- **WHEN** the user runs `idiot vm boot --name a core.img` in two terminals at the same moment
- **THEN** one boots the VM and the other fails saying `a` is being booted, and only one qemu runs for `a`

#### Scenario: Invalid name
- **WHEN** the user runs `idiot vm boot --name '../x' core.img`
- **THEN** the command fails saying the name is invalid, and nothing is created

#### Scenario: Explicit state directory
- **WHEN** the user runs `idiot vm boot --tpm --state-dir ./state core.img`
- **THEN** the TPM state and UEFI variables are kept in `./state`, and `idiot vm list` shows the VM `core`

### Requirement: Disk overlay
By default `idiot vm` SHALL NOT write to the image: the VM SHALL boot from
a qcow2 overlay in its state directory, backed by the image opened
read-only, and keep what the guest writes in the overlay between runs.
With `--in-place` the VM SHALL write to the image itself, as recorded in
its settings, and SHALL have no overlay. If the image changed (size or
modification time) since the overlay was created, the boot SHALL fail,
naming `idiot vm reset <name>`, rather than boot an overlay on a different
base. A missing image SHALL fail naming the path the VM was created from.

#### Scenario: Image left pristine
- **WHEN** the user boots `core.img` (an Ubuntu Core image, whose first boot repartitions the disk) and shuts the VM down
- **THEN** `core.img` is byte-for-byte what it was before, and booting the VM again continues from where the guest left off

#### Scenario: Writing the image
- **WHEN** the user runs `idiot vm boot --in-place core.img` and the guest completes its first boot
- **THEN** `core.img` holds the booted system, and `idiot inspect image core.img` reports `First boot: complete`

#### Scenario: Image replaced underneath
- **WHEN** the user decompresses a new `core.img` over the one the VM `core` was created from and runs `idiot vm boot core.img`
- **THEN** the command fails naming `idiot vm reset core`, and the overlay is not used

### Requirement: SSH port per VM
Each VM SHALL forward one host port to its guest port 22 and record it.
`--ssh-port <port>` SHALL use that port. Without it a VM SHALL use the
port it recorded last time if that port is free, else 8022 if free, else
the first free port above 8022, and SHALL say which port it took when it
is not the one it had. A port is not free when another VM that is running
uses it, when another VM that an `idiot vm boot` is still starting has
taken it, or when something on the host listens on it. A `--ssh-port`
that is not free SHALL fail before qemu starts. The same holds for the
host ports of `--port` forwards.

#### Scenario: First VM
- **WHEN** no VM is running, 8022 is free, and the user runs `idiot vm boot core.img`
- **THEN** the VM's ssh is forwarded from host port 8022

#### Scenario: Second VM
- **WHEN** the VM `a` is running on 8022 and the user runs `idiot vm boot --name b core.img`
- **THEN** `b` is forwarded from a different free port, which idiot says and `idiot vm list` shows

#### Scenario: Two boots at once
- **WHEN** no VM is running and the user starts `idiot vm boot --detach --name a core.img` and `idiot vm boot --detach --name b core.img` at the same moment
- **THEN** `a` and `b` get different ssh ports, and both VMs start

#### Scenario: Port taken
- **WHEN** something listens on 9000 and the user runs `idiot vm boot --ssh-port 9000 core.img`
- **THEN** the command fails saying port 9000 is in use, and qemu is not started

#### Scenario: Port taken, host without Python
- **WHEN** the host has no python3, something listens on 9000, and the user runs `idiot vm boot --ssh-port 9000 core.img`
- **THEN** the command fails saying port 9000 is in use, and qemu is not started

### Requirement: Listing VMs
`idiot vm list` SHALL print one line per VM to stdout, under a header
line: its name, image path, architecture, `running` or `stopped`, ssh
port, its `--port` forwards (`host:guest`, comma-separated, `-` for
none), its memory and its number of CPUs. A VM SHALL be `running` only while its qemu process is alive. With
no VMs it SHALL print nothing to stdout and say so on stderr.

#### Scenario: Running and stopped
- **WHEN** the VM `a` is running on 8022 and the VM `b` is stopped
- **THEN** `idiot vm list` prints `a` as running with port 8022 and `b` as stopped with its recorded port

#### Scenario: Forwards
- **WHEN** the VM `a` was booted with `--port 8080:80 --port 8443:443`
- **THEN** `idiot vm list` shows `8080:80,8443:443` for `a`, and `-` for a VM without forwards

#### Scenario: Stale pid
- **WHEN** a VM's qemu was killed with SIGKILL and its pid file remains
- **THEN** `idiot vm list` shows the VM as stopped

#### Scenario: Pipeable
- **WHEN** the user runs `idiot vm list | grep running`
- **THEN** grep prints the running VMs' lines

#### Scenario: Sizes
- **WHEN** the VM `a` was booted with `--memory 4G --cpus 2` and `b` with neither, on an 8-CPU host
- **THEN** `idiot vm list` shows 4G and 2 for `a`, and 2G and 8 for `b`

### Requirement: Stopping a VM
`idiot vm stop [<name>]` SHALL ask the guest to power down with an ACPI
power button event and wait for qemu to exit, up to `--timeout <seconds>`
(default 60). If qemu is still running then, it SHALL make qemu quit, and
kill it if that fails, and say the guest did not shut down in time. With
`--force` it SHALL quit qemu straight away. Stopping SHALL also stop the
VM's swtpm. Without a name it SHALL stop the only running VM, as in
"Choosing a VM". Stopping a VM that is not running SHALL say so and
succeed.

#### Scenario: Graceful shutdown
- **WHEN** the VM `a` runs Ubuntu Core and the user runs `idiot vm stop a`
- **THEN** the guest shuts down cleanly, qemu exits, the terminal running `idiot vm` returns to its prompt, and no swtpm for `a` remains

#### Scenario: Guest ignores the button
- **WHEN** the guest does not react to ACPI and the user runs `idiot vm stop --timeout 5 a`
- **THEN** after 5 seconds qemu is made to quit and the command says the guest did not shut down in time

#### Scenario: Graceful shutdown, host without Python
- **WHEN** the host has no python3, the VM `a` runs Ubuntu Core with `--tpm`, and the user runs `idiot vm stop a`
- **THEN** the guest shuts down cleanly through the power button, not by qemu quitting, and no swtpm for `a` remains

### Requirement: Resetting a VM
`idiot vm reset [--yes] <name>` SHALL discard a stopped VM's disk overlay,
UEFI variables and TPM state, its serial logs and its snapshots, keeping
its name, image, ssh port and settings, so that its next boot is that of a
freshly flashed device with factory secure boot keys and an empty TPM.
When the VM has snapshots it SHALL say how many will be discarded and ask
for confirmation on the terminal first; `--yes` SHALL skip the question,
and without a terminal and without `--yes` it SHALL fail and discard
nothing. A VM without snapshots SHALL be reset without a question.
Resetting a running VM SHALL fail, naming `idiot vm stop <name>`. For an
`--in-place` VM it SHALL reset the UEFI variables and TPM state and say
that the image itself cannot be reset.

#### Scenario: Freshly flashed
- **WHEN** the VM `a` has completed its first boot and the user runs `idiot vm stop a`, `idiot vm reset a` and `idiot vm boot --name a`
- **THEN** the guest runs install mode again, as on a newly flashed device, from the unchanged image

#### Scenario: Running VM
- **WHEN** the VM `a` is running and the user runs `idiot vm reset a`
- **THEN** the command fails naming `idiot vm stop a`, and nothing is discarded

#### Scenario: Snapshots discarded
- **WHEN** the stopped VM `a` has two snapshots and the user runs `idiot vm reset a` on a terminal and answers yes
- **THEN** the command says two snapshots will be discarded, and afterwards `idiot vm snapshot list --name a` lists none

#### Scenario: Snapshots, no terminal
- **WHEN** the stopped VM `a` has a snapshot and the user runs `idiot vm reset a </dev/null` from a script
- **THEN** the command fails naming `--yes`, and nothing is discarded

### Requirement: Deleting a VM
`idiot vm delete <name>` SHALL remove a stopped VM's state directory and
forget its name (for a `--state-dir` VM: the files idiot created in that
directory, its snapshots, console socket and console lock included, and
the directory only if it is then empty), after asking for confirmation on
the terminal; `--yes` SHALL skip the question, and without a terminal and
without `--yes` it SHALL fail. It SHALL NOT touch the image. Deleting a
running VM SHALL fail, naming `idiot vm stop <name>`.

#### Scenario: Delete
- **WHEN** the VM `a` is stopped and the user runs `idiot vm delete --yes a`
- **THEN** its state directory is gone, `idiot vm list` no longer shows it, and its image is unchanged

#### Scenario: State directory with snapshots
- **WHEN** the VM `s` was booted with `--state-dir ./state`, has a snapshot, and the user runs `idiot vm delete --yes s`
- **THEN** `./state` is gone, unless it holds files idiot didn't create, which are kept

#### Scenario: Detached VM killed while attached
- **WHEN** the VM `s` was booted with `--detach --state-dir ./state`, its qemu and an `idiot vm console s` were killed, and the user runs `idiot vm delete --yes s`
- **THEN** `./state` is gone, with no `console.sock` or `console.lock` left to keep it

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

### Requirement: Choosing a VM
`idiot vm ssh`, `scp`, `vars` and `logs --console` SHALL act on the VM
named with `--name <name>`, and `stop` on the VM named as its argument. Without a name they SHALL act on the only running VM. If no VM
is running they SHALL fail saying so; if several are, they SHALL offer a
picker of the running VMs when a terminal is attached and fzf is
available, and otherwise fail listing their names and naming `--name`.
`reset`, `delete` and `tpm` act on stopped VMs and SHALL require a name
(`tpm`: `--name <name>` or a state directory). An unknown name SHALL fail
naming `idiot vm list`. `ssh` and `scp` SHALL connect to the chosen VM's
recorded ssh port; `--port <port>` SHALL still connect to that port
without choosing a VM. `idiot vm tpm` SHALL refuse a running VM, whose
swtpm holds the state, whether it is named with `--name` or given as its
state directory (by any path to it), and SHALL refuse any state directory
whose swtpm is still running.

#### Scenario: One VM running
- **WHEN** only the VM `b` is running, on port 8023, and the user runs `idiot vm ssh`
- **THEN** ssh connects to `localhost` port 8023

#### Scenario: Several running, no terminal
- **WHEN** the VMs `a` and `b` are running and the user runs `idiot vm ssh -- true </dev/null` from a script
- **THEN** the command fails listing `a` and `b` and naming `--name`

#### Scenario: Copy into a named VM
- **WHEN** the user runs `idiot vm scp --name a ./pc.snap vm:`
- **THEN** the file is copied into VM `a` over its recorded ssh port

#### Scenario: TPM of a running VM by its directory
- **WHEN** the VM `s` was booted with `--tpm --state-dir ./state` and is running, and the user runs `idiot vm tpm ./state`
- **THEN** the command fails naming `idiot vm stop s`, and no second swtpm is started

### Requirement: Installing snaps into a VM
`idiot vm install [--name <name>] [--channel <channel>] [--cred <name>]
<snap>... [--dangerous] [--classic] [--devmode]` SHALL install each
`<snap>` in the chosen VM (as in "Choosing a VM"). An argument ending in
`.snap` SHALL be a file on the host. `<name>=<channel>`, or any other
argument, SHALL be a snap in the store, fetched as in "Installing snaps
from the store". The command SHALL copy every file and every fetched snap
into the guest, install them all as root in one snapd change, follow that
change until it is done, and remove the copies from the guest afterwards.
Every file SHALL be checked to exist on the host, and every store snap
fetched, before anything is copied. When every snap has an assertion file
next to it (`<file>.assert` for `<file>.snap`, which store snaps always
have), the assertions SHALL be acknowledged in the guest and the snaps
installed without `--dangerous`, unless `--dangerous` is given. Otherwise
the snaps SHALL be installed with `--dangerous` and the command SHALL say
so, naming any store snaps that are installed without their store
revision because of it. `--classic` and `--devmode` SHALL be passed to
snapd. When the guest reboots during the change (a kernel, gadget or base
snap), the command SHALL wait for the VM's ssh to return, up to `--timeout
<seconds>` (default 300), and keep following the change. On success it
SHALL say each installed snap's name, version and revision. On failure it
SHALL show the change's failed tasks with snapd's error and exit non-zero.
If `sudo` in the guest asks for a password, the command SHALL fail saying
so instead of prompting. All of its output SHALL go to stderr.

#### Scenario: Unasserted app snap
- **WHEN** the VM `a` is running Ubuntu Core with a console-conf user and the user runs `idiot vm install ./hello_1.0_amd64.snap`
- **THEN** the snap is installed with `--dangerous`, the command says it was installed without assertions and prints `hello` with its version and an `x1` revision, and no copy of the file remains in the guest

#### Scenario: With assertions
- **WHEN** the user ran `snap download hello-world`, giving `hello-world_29.snap` and `hello-world_29.assert`, and runs `idiot vm install hello-world_29.snap`
- **THEN** the assertion is acknowledged and the snap installed as revision 29 without `--dangerous`

#### Scenario: Store snap and file in one change
- **WHEN** `./pc_custom.assert` sits next to `./pc_custom.snap` and the user runs `idiot vm install pc-kernel=24/edge ./pc_custom.snap`
- **THEN** both snaps are installed asserted in one snapd change, and the kernel's revision is the store's `24/edge` revision for the VM's architecture

#### Scenario: Store snap with an unasserted file
- **WHEN** the user runs `idiot vm install hello-world ./my-app_1.0_amd64.snap` and `./my-app_1.0_amd64.assert` doesn't exist
- **THEN** both snaps are installed with `--dangerous` in one change, and stderr names `hello-world` as installed without its store revision

#### Scenario: Kernel snap reboots the guest
- **WHEN** the user runs `idiot vm install --name a ./pc-kernel_custom.snap`
- **THEN** the command says the guest is rebooting, waits for ssh to come back, and reports the change done with the new kernel revision once snapd finishes it after the reboot

#### Scenario: Install fails
- **WHEN** the snap's install hook exits with an error
- **THEN** the command shows the failed task and the hook's error from snapd, and exits non-zero

#### Scenario: Missing file
- **WHEN** the user runs `idiot vm install ./nope.snap`
- **THEN** the command fails naming `./nope.snap`, and nothing is copied or downloaded

#### Scenario: Several VMs running
- **WHEN** the VMs `a` and `b` are running and the user runs `idiot vm install --name b ./app.snap`
- **THEN** the snap is installed in `b` only

### Requirement: Guest logs
`idiot vm logs [--name <name>] [<snap>[.<app>]] [-f] [-n <lines>]` SHALL
print, on stdout, the chosen VM's journal entries for that snap's services
(as `snap logs` shows them), or, without a snap, the guest's whole journal
for the current boot. `-n` SHALL limit the output to the last `<lines>`
entries (default 10 with a snap, all without); `-f` SHALL keep printing new
entries until interrupted. The VM is chosen as in "Choosing a VM". A snap
that is not installed in the guest SHALL fail with snapd's error on
stderr and a non-zero exit.

#### Scenario: Service logs
- **WHEN** the snap `my-daemon` is installed in the only running VM and the user runs `idiot vm logs my-daemon -n 50`
- **THEN** stdout shows the last 50 journal entries of `my-daemon`'s services

#### Scenario: Follow while reinstalling
- **WHEN** the user runs `idiot vm logs -f my-daemon` in one terminal and `idiot vm install ./my-daemon.snap` in another
- **THEN** the first terminal shows the service stopping and starting again with the new revision

#### Scenario: Whole journal
- **WHEN** the user runs `idiot vm logs --name a | grep -i apparmor`
- **THEN** grep prints the AppArmor lines of `a`'s current boot

#### Scenario: Unknown snap
- **WHEN** the user runs `idiot vm logs nosuchsnap`
- **THEN** the command fails with snapd's error on stderr and nothing on stdout

### Requirement: Snapshot names and the VM they belong to
Every `idiot vm snapshot` subcommand SHALL act on the VM named with
`--name <vm>`, or, without it, on the only VM there is; with several VMs
and no `--name` it SHALL fail listing them and naming `--name`, and an
unknown VM SHALL fail naming `idiot vm list`. A snapshot name SHALL be 1
to 32 letters, digits, `.`, `-` and `_`, SHALL NOT start with `.` or `-`,
and SHALL NOT consist of digits only; any other name SHALL fail before
anything is written. Snapshot names SHALL be unique within a VM, and two
VMs MAY have snapshots of the same name.

#### Scenario: Only VM
- **WHEN** `a` is the only VM and the user runs `idiot vm snapshot list`
- **THEN** `a`'s snapshots are listed

#### Scenario: Several VMs, no name
- **WHEN** the VMs `a` and `b` exist and the user runs `idiot vm snapshot create clean`
- **THEN** the command fails listing `a` and `b` and naming `--name`, and no snapshot is taken

#### Scenario: Numeric name
- **WHEN** the user runs `idiot vm snapshot create --name a 1`
- **THEN** the command fails saying the snapshot name is invalid, and no snapshot is taken

### Requirement: Snapshots need a stopped VM with an overlay
`idiot vm snapshot create`, `restore` and `delete` SHALL refuse a running
VM, naming `idiot vm stop <vm>`, and SHALL change nothing; there are no
snapshots of running VMs. `create` and `restore` SHALL refuse a VM created
with `--in-place`, saying that snapshots need a disk overlay. `create`
SHALL refuse a VM that has no disk overlay yet (never booted, or reset
since), naming `idiot vm boot --name <vm>` to boot it. `list` SHALL work
whether or not the VM is running.

#### Scenario: Running VM
- **WHEN** the VM `a` is running and the user runs `idiot vm snapshot create --name a clean`
- **THEN** the command fails naming `idiot vm stop a`, and no snapshot is taken

#### Scenario: In-place VM
- **WHEN** the VM `raw` was created with `--in-place` and the user runs `idiot vm snapshot create --name raw clean`
- **THEN** the command fails saying snapshots need a disk overlay, and nothing is written

#### Scenario: Never booted
- **WHEN** the VM `a` was reset and the user runs `idiot vm snapshot create --name a clean`
- **THEN** the command fails naming `idiot vm boot --name a`

#### Scenario: Listing while running
- **WHEN** the VM `a` is running and has the snapshot `clean`
- **THEN** `idiot vm snapshot list --name a` lists `clean`

### Requirement: Creating a VM snapshot
`idiot vm snapshot create [--name <vm>] <snapshot>` SHALL save the stopped
VM's state under that name: the contents of its disk overlay, its UEFI
variables when it has `fw_vars.fd`, and its TPM state when it has any. It
SHALL NOT write to the image. Saving the disk SHALL NOT copy the overlay:
the snapshot SHALL cost only the disk space of what the guest changes
afterwards. A name the VM already has a snapshot of SHALL fail, naming
`idiot vm snapshot delete`. When the snapshot can't be completely saved,
no part of it SHALL remain. The snapshot's files SHALL be readable and
writable by the user only. On success the command SHALL say the
snapshot's name and which parts it holds, on stderr.

#### Scenario: After first boot
- **WHEN** the VM `a` (secure boot, `--tpm`) completed its first boot, the user ran `idiot vm stop a` and runs `idiot vm snapshot create --name a seeded`
- **THEN** the snapshot `seeded` holds `a`'s disk, UEFI variables and TPM state, and the image is unchanged

#### Scenario: Without a TPM
- **WHEN** the VM `b` was never booted with `--tpm` and the user runs `idiot vm snapshot create --name b clean`
- **THEN** the snapshot `clean` holds `b`'s disk and UEFI variables, and the command says it has no TPM state

#### Scenario: Name taken
- **WHEN** the VM `a` has the snapshot `seeded` and the user runs `idiot vm snapshot create --name a seeded`
- **THEN** the command fails naming `idiot vm snapshot delete`, and `seeded` is unchanged

#### Scenario: Cheap
- **WHEN** the VM `a`'s overlay is 3 GB and the user takes a snapshot of it
- **THEN** the state directory grows by far less than 3 GB

### Requirement: Listing VM snapshots
`idiot vm snapshot list [--name <vm>]` SHALL print one line per snapshot
of the VM to stdout, under a header line, oldest first: its name, the
local date and time it was taken, and whether it holds UEFI variables and
TPM state. A snapshot one of whose parts is missing (its disk snapshot,
or the copies idiot keeps beside it) SHALL be shown as `broken`. With no
snapshots it SHALL print nothing to stdout and say so on stderr.

#### Scenario: Two snapshots
- **WHEN** the VM `a` has the snapshots `clean` and `seeded`, taken in that order
- **THEN** `idiot vm snapshot list --name a` prints a header, then `clean`, then `seeded`, each with its date and its UEFI and TPM columns

#### Scenario: Pipeable
- **WHEN** the user runs `idiot vm snapshot list --name a | grep seeded`
- **THEN** grep prints the `seeded` line

#### Scenario: Disk snapshot removed by hand
- **WHEN** the user removed the internal snapshot `clean` from `a`'s overlay with `qemu-img snapshot -d`
- **THEN** `idiot vm snapshot list --name a` shows `clean` as broken

### Requirement: Restoring a VM snapshot
`idiot vm snapshot restore [--yes] [--name <vm>] <snapshot>` SHALL put the
stopped VM's disk overlay, UEFI variables and TPM state back to what they
were when the snapshot was taken, discarding what changed since; a part
the VM didn't have then (no `fw_vars.fd`, no TPM state) SHALL be removed,
so the next boot starts it afresh. It SHALL keep the snapshot, the VM's
settings, ssh port and serial logs. It SHALL ask for confirmation on the
terminal first; `--yes` SHALL skip the question, and without a terminal
and without `--yes` it SHALL fail. An unknown snapshot SHALL fail naming
`idiot vm snapshot list`, and a broken one SHALL fail saying which part is
missing. When restoring fails before the disk is restored, the VM's state
SHALL be unchanged; when it is interrupted after, `snapshot list` SHALL
say the VM is half-restored, and restoring the same snapshot again SHALL
complete it.

#### Scenario: Back to the seeded state
- **WHEN** the VM `a` has the snapshot `seeded`, the user installed a kernel that doesn't boot, stopped `a`, ran `idiot vm snapshot restore --yes --name a seeded` and boots `a` again
- **THEN** the guest boots as it was when `seeded` was taken, with the same secure boot variables and TPM-sealed keys, and does not run install mode

#### Scenario: Restore twice
- **WHEN** the user restores `seeded`, boots and changes `a`, stops it, and restores `seeded` again
- **THEN** `a` is back at `seeded` both times, and `seeded` is still listed

#### Scenario: TPM added later
- **WHEN** the snapshot `clean` of `a` was taken before `a` was ever booted with `--tpm`, and the user restores it after booting with `--tpm`
- **THEN** `a`'s TPM state is gone, and its next `--tpm` boot starts with an empty TPM

#### Scenario: No terminal
- **WHEN** the user runs `idiot vm snapshot restore --name a seeded </dev/null` from a script
- **THEN** the command fails naming `--yes`, and nothing is changed

#### Scenario: Unknown snapshot
- **WHEN** the VM `a` has no snapshot `nope` and the user runs `idiot vm snapshot restore --yes --name a nope`
- **THEN** the command fails naming `idiot vm snapshot list`, and nothing is changed

### Requirement: Deleting a VM snapshot
`idiot vm snapshot delete [--yes] [--name <vm>] <snapshot>` SHALL remove
every part of the snapshot that exists, broken snapshots included, and
leave the VM's current state as it is. It SHALL ask for confirmation on
the terminal first; `--yes` SHALL skip the question, and without a
terminal and without `--yes` it SHALL fail. An unknown snapshot SHALL
fail naming `idiot vm snapshot list`.

#### Scenario: Delete
- **WHEN** the VM `a` is stopped with the snapshots `clean` and `seeded`, and the user runs `idiot vm snapshot delete --yes --name a clean`
- **THEN** only `seeded` is listed, and `a` boots as it was before the command

#### Scenario: Broken snapshot
- **WHEN** the snapshot `clean` of `a` is broken and the user runs `idiot vm snapshot delete --yes --name a clean`
- **THEN** what was left of `clean` is removed, and it is no longer listed

### Requirement: Installing snaps from the store
For each store snap given to `idiot vm install`, the command SHALL
download, on the host, the revision released in the snap's channel (its
`=<channel>`, else `--channel <channel>`, else `stable`; a channel without
a track means `latest/`) for the VM's recorded architecture, from the
active store (`UBUNTU_STORE_ID`, else the global store).
`UBUNTU_STORE_ARCH` SHALL NOT affect it. The download SHALL use the active
credential, or the saved credential `--cred <name>` names for that call
only, and SHALL be anonymous when there is neither, saying so. A
credential SHALL be sent only to the store, never to the VM or to the
download server the store redirects to, and SHALL never be printed,
logged or passed on a command line. Each downloaded snap SHALL match the
size and sha3-384 digest the store publishes for that revision, or the
command SHALL fail and keep nothing of it. Downloads SHALL be kept in
idiot's cache directory, readable only by the user. A cached revision
SHALL be reused, without downloading it again, when its digest still
matches the store's. Unless `--dangerous` is given, the command SHALL
fetch from the store the assertions that let snapd install that revision
asserted: its snap-revision and snap-declaration, and the account-keys
and accounts they need. It SHALL write them next to the snap, each after the
assertions it needs. Before anything is copied into the guest, it SHALL
fail when:
- a snap name or channel is invalid;
- the store doesn't show the snap to the credential;
- the channel has no release for the VM's architecture (listing the
  channels that have one);
- the store refuses the download.

Each of these failures SHALL suggest `idiot store check <snap>` with the
same architecture and channel. Download progress SHALL go to stderr.

#### Scenario: Public snap, anonymous
- **WHEN** no credential is active, the VM `a` is `amd64`, and the user runs `idiot vm install hello-world`
- **THEN** stderr says the download is anonymous, `hello-world`'s `latest/stable` amd64 revision is downloaded and verified, and it is installed asserted as that revision

#### Scenario: The VM's architecture, not the target's
- **WHEN** `UBUNTU_STORE_ARCH` is `amd64`, the VM `pi` was created with `--arch arm64`, and the user runs `idiot vm install --name pi hello-world`
- **THEN** the arm64 revision is downloaded and installed

#### Scenario: Private snap in a brand store
- **WHEN** store `ce-team-test` is active, the active credential can download the private snap `ce-dummy`, and the user runs `idiot vm install ce-dummy=edge`
- **THEN** `ce-dummy`'s `latest/edge` revision is downloaded with the credential and installed asserted, and nothing in the guest holds the credential

#### Scenario: Another credential for one call
- **WHEN** credential `work` is active and the user runs `idiot vm install --cred ce-admin ce-dummy`
- **THEN** the download uses `ce-admin`, and afterwards `work` is still the active credential

#### Scenario: Cached revision reused
- **WHEN** `hello-world` revision 29 was downloaded by an earlier install and `latest/stable` still points at it
- **THEN** a second `idiot vm install hello-world` doesn't download the snap again

#### Scenario: Corrupted download or cache
- **WHEN** a downloaded or cached file's sha3-384 differs from the store's
- **THEN** a cached file is downloaded again, and a fresh download that doesn't match fails the command with nothing kept and nothing copied into the guest

#### Scenario: No release for the VM's architecture
- **WHEN** the VM is `arm64` and `my-tool` has no arm64 revision in `latest/stable`
- **THEN** the command fails before copying anything, lists the channels that have an arm64 revision, and suggests `idiot store check my-tool --arch arm64 --channel stable`

#### Scenario: Snap the store doesn't show
- **WHEN** the store doesn't show `nope` to the credential
- **THEN** the command fails before copying anything and suggests `idiot store check nope` with the VM's architecture and the channel

#### Scenario: Invalid channel
- **WHEN** the user runs `idiot vm install hello-world=`
- **THEN** the command fails naming the empty channel, and contacts nothing

#### Scenario: Explicitly dangerous
- **WHEN** the user runs `idiot vm install --dangerous hello-world`
- **THEN** the snap is downloaded and verified, no assertions are fetched, and it is installed with `--dangerous`

### Requirement: Detached VMs
`idiot vm boot --detach` (and `idiot vm boot --detach <image>`) SHALL start the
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

### Requirement: Port forwards per VM
Each `--port <host:guest>` SHALL forward that host port to the guest port
and be recorded with the VM, so that booting it again without `--port`
forwards the same ports. A host port SHALL be free as an ssh port is (see
"SSH port per VM"), counting the forwards of other running VMs as well as
their ssh ports. A host port given with `--port` that is not free SHALL
fail before qemu starts, naming the running VM that forwards it when it is
one. A recorded forward whose host port is not free SHALL move to the
first free port above it, keeping its guest port; idiot SHALL say the new
mapping and record it. A `--port` host port that is the VM's ssh port, or
that is given twice, SHALL be refused.

#### Scenario: Second VM, same forward
- **WHEN** the VM `a` is running with `--port 8080:80` and the user runs `idiot vm boot --name b --port 8080:80 core.img`
- **THEN** the command fails saying port 8080 is forwarded by `a`, and qemu is not started

#### Scenario: Recorded forward taken
- **WHEN** the stopped VM `b` recorded `--port 8080:80`, the VM `a` is running with 8080 forwarded, and the user runs `idiot vm boot --name b`
- **THEN** `b` boots with 8081 forwarded to its port 80, idiot says so, and `idiot vm list` shows `8081:80` for `b`

#### Scenario: Clash with its own ssh port
- **WHEN** the user runs `idiot vm boot --ssh-port 9000 --port 9000:80 core.img`
- **THEN** the command fails before qemu starts, saying 9000 is the VM's ssh port

### Requirement: VMs sharing an image
Booting a VM SHALL fail before qemu starts, naming the other VM, when
another running VM writes the same image `--in-place`, or when the VM
writes its image `--in-place` and another running VM boots from that
image. VMs booting from overlays of one image SHALL run side by side.

#### Scenario: Overlays side by side
- **WHEN** the VM `a` is running from an overlay of `core.img` and the user runs `idiot vm boot --name b core.img`
- **THEN** `b` boots from its own overlay of `core.img`

#### Scenario: Image written in place
- **WHEN** the VM `a` is running `--in-place` on `core.img` and the user runs `idiot vm boot --name b core.img`
- **THEN** the command fails saying `a` writes `core.img` in place, and qemu is not started

### Requirement: VM size
`idiot vm boot` (and `idiot vm boot <image>`) SHALL take `--memory <size>`, a
number of megabytes or a number followed by `M` or `G`, and `--cpus <n>`. A
VM SHALL get 2 GB of memory and all of the host's CPUs unless told
otherwise. The values a boot is given SHALL be recorded in the VM's
settings and used by its later boots until given again. Memory SHALL be
refused below 256 MB or above the host's total memory; CPUs below 1 or
above the host's count, in each case before qemu starts and naming the
limit.

#### Scenario: A bigger guest, remembered
- **WHEN** the user runs `idiot vm boot --name a --memory 4G --cpus 2 core.img`, stops it, and runs `idiot vm boot --name a`
- **THEN** both boots give the guest 4 GB and 2 CPUs

#### Scenario: Defaults
- **WHEN** the user boots a new VM without `--memory` or `--cpus` on an 8-CPU host
- **THEN** the guest gets 2 GB and 8 CPUs

#### Scenario: Too much
- **WHEN** the host has 16 GB and the user runs `idiot vm boot --memory 64G core.img`
- **THEN** the command fails before qemu starts, saying the host has 16 GB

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

### Requirement: Compressed images
`idiot vm boot` SHALL recognise an image compressed with xz, gzip, zstd
or bzip2 from its first bytes, whatever its name, and fail before
anything is written, saying the image is compressed and giving a
command that decompresses it into a new file, keeping the original: `xz
-dk <image>` (or `gzip -dk`, `zstd -d`, `bzip2 -dk`) when the name ends
in the format's suffix (`.xz`, `.gz`, `.zst`, `.bz2`), and otherwise `xz
-dc <image> > <image>.raw` (or `gzip -dc`, `zstd -dc`, `bzip2 -dc`).
An existing VM whose recorded image is now compressed SHALL fail the same
way.

#### Scenario: cdimage's download
- **WHEN** the user runs `idiot vm boot ubuntu-core-24-amd64.img.xz`
- **THEN** the command fails saying the image is xz-compressed and naming `xz -dk ubuntu-core-24-amd64.img.xz`, and no VM is created

#### Scenario: Misleading name
- **WHEN** `core.img` is a gzip file and the user runs `idiot vm boot core.img`
- **THEN** the command fails naming `gzip -dc core.img > core.img.raw`, and qemu is not started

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

### Requirement: Acknowledging assertions in a VM
`idiot vm ack [--name <vm>] <file>...` SHALL copy each file into the
running VM and add it to the guest's assertion database with
`sudo snap ack`, in the order given. It SHALL then remove its copies. The
VM SHALL be chosen as for `idiot vm install`, and the command SHALL log in
as `vm install` does. For each file it SHALL say on stderr what was added:
each assertion's type and its identifying headers (for a model: brand-id
and model; for a validation set: account-id, name and sequence; for an
account-key: its public-key-sha3-384).

It SHALL refuse, before any ssh, a file that doesn't exist, holds no
signed assertion, or is an unsigned JSON draft. The error for a draft
SHALL name `idiot assertion sign`. When the guest's snapd refuses a file,
the command SHALL fail naming the file and showing snapd's error. Files
already added SHALL stay added. Like `vm install`, it SHALL need
passwordless sudo in the guest and SHALL say so when sudo asks for a
password. It SHALL print nothing on stdout.

#### Scenario: A chain
- **WHEN** the user runs `idiot vm ack kiosk-vs.assert`, a stream of an account, an account-key and a validation set
- **THEN** the guest's `snap known validation-set` lists it, and stderr names the three assertions

#### Scenario: A draft
- **WHEN** the user runs `idiot vm ack kiosk.json`
- **THEN** the command fails before any ssh, naming `idiot assertion sign kiosk.json`

### Requirement: Remodelling a VM
`idiot vm remodel [--name <vm>] [--offline] [--timeout <seconds>]
<file.model> [<file>.snap...]` SHALL remodel the running VM to the signed
model in `<file.model>`. It SHALL:
- refuse, before any ssh, a file that holds no signed model (an unsigned
  draft named as for `vm ack`), and a model whose `architecture` isn't
  the VM's;
- copy the file and any snaps (with the `.assert` beside each, when there
  is one) into the guest;
- ack the file;
- run `sudo snap remodel --no-wait`, with each snap as `--snap` and each
  `.assert` as `--assertion`, and `--offline` when given (snapd implies
  it when local snaps are given).

It SHALL follow the change as `vm install` does: through the guest's
reboots, waiting up to `--timeout` (default 300) for ssh each time. On
`Done`, it SHALL say on stderr the guest's model (brand-id, model and
revision, from `snap model`). When the change fails, it SHALL show the
change's tasks and exit non-zero. Whether a remodel is allowed (same
brand and model, a new serial, a store to reach) SHALL be left to snapd.
idiot SHALL report snapd's refusal and not decide it. It SHALL print
nothing on stdout.

#### Scenario: A new revision of the same model
- **WHEN** VM `a` runs `xyz/kiosk` revision 1 and the user runs `idiot vm remodel kiosk-2.model` for revision 2, which adds a snap
- **THEN** the change is followed to `Done`, stderr says the guest's model is `xyz/kiosk` revision 2, and the snap is installed in the guest

#### Scenario: A reboot during the remodel
- **WHEN** the new model changes the kernel's channel
- **THEN** the command says the guest is rebooting, waits for ssh, and follows the change until snapd finishes it

#### Scenario: Wrong architecture
- **WHEN** VM `a` is amd64 and `kiosk-arm64.model` says `architecture: arm64`
- **THEN** the command fails before any ssh, naming both architectures

### Requirement: Validation sets in a VM
`idiot vm validate [--name <vm>] [--enforce | --monitor | --forget]
[--refresh] [<file> | <account>/<name>[=<sequence>]]` SHALL manage the
running VM's validation sets with the guest's `snap validate`:
- Given a file, which SHALL hold a signed validation set (refused before
  any ssh otherwise, a draft named as for `vm ack`), it SHALL ack the
  file. It SHALL then name the set by the file's `account-id`, `name`
  and `sequence`.
- `--enforce`, `--monitor` and `--forget` SHALL be passed to
  `sudo snap validate` with the set.
- `--refresh` SHALL be allowed only with `--enforce`. snapd then installs
  or refreshes snaps to satisfy the set, and the command SHALL follow the
  change as `vm install` does.
- Without a mode, a set SHALL be an error.
- Without a mode or a set, it SHALL print the guest's `snap validate`
  table on stdout. This is the only time any of these commands writes to
  stdout.

When snapd refuses to enforce a set (snaps missing or at other
revisions), the command SHALL show snapd's message and name `--refresh`.

#### Scenario: Enforcing a local set
- **WHEN** the user runs `idiot vm validate --enforce kiosk-vs-3.assert` for `xyz/kiosk-vs` sequence 3, and the guest's snaps satisfy it
- **THEN** the set is acked, `snap validate` in the guest shows `xyz/kiosk-vs=3` enforced, and stdout is empty

#### Scenario: Enforcing with refresh
- **WHEN** the set pins `hello-world` at a revision the guest doesn't have, and the user adds `--refresh`
- **THEN** the change is followed to `Done` and the guest has that revision

#### Scenario: Listing
- **WHEN** the user runs `idiot vm validate | grep kiosk-vs`
- **THEN** grep sees the guest's validation-set table, and the messages are on stderr

#### Scenario: Refresh without enforce
- **WHEN** the user runs `idiot vm validate --monitor --refresh xyz/kiosk-vs`
- **THEN** the command fails before any ssh, saying `--refresh` goes with `--enforce`

### Requirement: Confdb delegations on a VM
`idiot vm control <vm>` SHALL print, on stdout, the delegations in the
running VM's confdb-control: one line per operator, view and
authentication, or nothing when it has none, with `--json` printing it as
a confdb-control draft instead. `idiot vm control <vm> <file.json>` SHALL
make the VM's delegations match the draft: it SHALL compare the draft's
groups with the VM's current ones, show the operators and views that will
be delegated and undelegated, ask `[y/N]` on a terminal (`--yes`
without one), and then ask snapd on the VM to delegate or undelegate
each, so that the device signs the new confdb-control itself. It SHALL
fail before changing anything when the draft's `brand-id`, `model` or
`serial` isn't the VM's, when the VM has no serial, or when snapd's
`experimental.confdb` or `experimental.remote-device-management` isn't
enabled on the VM, naming the `snap set system …` command that enables
it. It SHALL be a host command, and SHALL log in to the VM as the other
ssh-based `vm` commands do.

#### Scenario: Delegations listed
- **WHEN** VM `a`'s confdb-control delegates `my-brand/network/wifi-setup` to `op-account` with `operator-key`, and the user runs `idiot vm control a`
- **THEN** stdout has one line with `op-account`, `my-brand/network/wifi-setup` and `operator-key`

#### Scenario: A draft applied
- **WHEN** the draft adds the view `my-brand/network/wifi-state` for `op-account` and the user runs `idiot vm control a abc123-control.json --yes`
- **THEN** the VM's confdb-control has a new revision delegating both views to `op-account`, and stderr names the view that was delegated

#### Scenario: Another device's draft
- **WHEN** the draft's `serial` is `zzz999` and VM `a`'s serial is `abc123`
- **THEN** the command fails naming both serials and changes nothing

#### Scenario: Features not enabled
- **WHEN** `experimental.remote-device-management` isn't enabled on VM `a`
- **THEN** the command fails naming `snap set system experimental.remote-device-management=true`, and changes nothing

### Requirement: Forwards stay on this machine
A VM's ssh port and its `--port` forwards SHALL listen on 127.0.0.1 only,
never on the host's other interfaces: a dev VM can have a password user and
passwordless sudo. idiot's own ssh and scp to a VM (`vm ssh`, `scp`,
`install`, `logs`, `ack` and the rest) SHALL never forward the user's ssh
agent or X11, whatever the user's ssh configuration says.

#### Scenario: ssh port on loopback
- **WHEN** the user runs `idiot vm boot core.img` and the VM's ssh is forwarded from 8022
- **THEN** port 8022 is listened on at 127.0.0.1 only, not on 0.0.0.0 or the host's other addresses

#### Scenario: A forward on loopback
- **WHEN** the user runs `idiot vm boot --port 8080:80 core.img`
- **THEN** port 8080 is listened on at 127.0.0.1 only

#### Scenario: No agent in the VM
- **WHEN** the user's ssh configuration has `ForwardAgent yes` for every host and they run `idiot vm ssh`
- **THEN** the session in the VM has no `SSH_AUTH_SOCK`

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
