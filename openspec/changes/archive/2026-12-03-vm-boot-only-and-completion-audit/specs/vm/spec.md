## MODIFIED Requirements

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
