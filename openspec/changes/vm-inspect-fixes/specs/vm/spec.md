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
- **WHEN** the user runs `idiot vm --arch arm64 core-arm64.img` on an amd64 host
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
- **WHEN** the user runs `idiot vm --arch arm64 --no-sb image.img`
- **THEN** the VM boots non-secure-boot UEFI firmware

#### Scenario: Firmware missing
- **WHEN** the arm64 firmware package is not installed and `idiot+vm` is not installed
- **THEN** the command fails naming `qemu-efi-aarch64` and `snap install idiot+vm`

#### Scenario: Secure boot unavailable
- **WHEN** the user runs `idiot vm --arch armhf image.img`
- **THEN** it says no secure boot firmware exists for armhf and boots armhf's UEFI firmware

#### Scenario: i386 with the default secure boot
- **WHEN** the user runs `idiot vm --arch i386 image.img`
- **THEN** it says i386 boots QEMU's BIOS without secure boot, and the VM boots instead of failing with "UEFI firmware is not supported"

#### Scenario: Firmware from the component
- **WHEN** the host has no OVMF and `idiot+vm` is installed
- **THEN** `idiot vm image.img` boots with secure boot using the component's firmware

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
writable by the user only. `idiot vm --name <name>` without an image SHALL
boot that existing VM again with its recorded settings. `--tpm`/`--no-tpm`,
`--gfx`/`--no-gfx`, `--ssh-port` and `--port` given on the command line
SHALL replace the recorded ones; the image, `--arch`, `--sb`/`--no-sb` and
`--in-place` are fixed when the VM is created, and booting a VM with a
different one SHALL fail, naming the recorded value and
`idiot vm delete <name>`. Booting a VM that is already running
SHALL fail, naming its ssh port. Booting a VM that another `idiot vm boot`
is still starting SHALL fail saying so, before anything is written.

#### Scenario: Today's invocation
- **WHEN** the user runs `idiot vm ubuntu-core-24-amd64.img`
- **THEN** the image boots as the VM `ubuntu-core-24-amd64`, with its state in `${IDIOT_DATA_HOME}/vm/ubuntu-core-24-amd64`

#### Scenario: Two VMs from one image
- **WHEN** the user runs `idiot vm --name a core.img` in one terminal and `idiot vm --name b core.img` in another
- **THEN** both VMs run at the same time, each with its own disk overlay, UEFI variables, TPM state and ssh port

#### Scenario: Boot again by name
- **WHEN** the VM `gadget-test` was booted with `--tpm --arch arm64` and has stopped, and the user runs `idiot vm --name gadget-test`
- **THEN** it boots the same image again for arm64 with its TPM, with what the guest wrote last time

#### Scenario: Different image
- **WHEN** the VM `a` was created from `core.img` and the user runs `idiot vm --name a other.img`
- **THEN** the command fails naming `core.img` and `idiot vm delete a`, and nothing is booted

#### Scenario: Different architecture
- **WHEN** the VM `a` was created for amd64 and the user runs `idiot vm --name a --arch arm64`
- **THEN** the command fails naming `amd64` and `idiot vm delete a`

#### Scenario: Unknown architecture
- **WHEN** no VM `core` exists and the user runs `idiot vm --arch x86 core.img`
- **THEN** the command fails saying `x86` isn't an architecture `idiot vm` boots and listing amd64, arm64, armhf, i386 and riscv64, and no VM `core` exists afterwards

#### Scenario: Already running
- **WHEN** the VM `a` is running and the user runs `idiot vm --name a`
- **THEN** the command fails saying `a` is running, with its ssh port

#### Scenario: Booted twice at once
- **WHEN** the user runs `idiot vm --name a core.img` in two terminals at the same moment
- **THEN** one boots the VM and the other fails saying `a` is being booted, and only one qemu runs for `a`

#### Scenario: Invalid name
- **WHEN** the user runs `idiot vm --name '../x' core.img`
- **THEN** the command fails saying the name is invalid, and nothing is created

#### Scenario: Explicit state directory
- **WHEN** the user runs `idiot vm --tpm --state-dir ./state core.img`
- **THEN** the TPM state and UEFI variables are kept in `./state`, and `idiot vm list` shows the VM `core`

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
- **WHEN** no VM is running, 8022 is free, and the user runs `idiot vm core.img`
- **THEN** the VM's ssh is forwarded from host port 8022

#### Scenario: Second VM
- **WHEN** the VM `a` is running on 8022 and the user runs `idiot vm --name b core.img`
- **THEN** `b` is forwarded from a different free port, which idiot says and `idiot vm list` shows

#### Scenario: Two boots at once
- **WHEN** no VM is running and the user starts `idiot vm --detach --name a core.img` and `idiot vm --detach --name b core.img` at the same moment
- **THEN** `a` and `b` get different ssh ports, and both VMs start

#### Scenario: Port taken
- **WHEN** something listens on 9000 and the user runs `idiot vm --ssh-port 9000 core.img`
- **THEN** the command fails saying port 9000 is in use, and qemu is not started

#### Scenario: Port taken, host without Python
- **WHEN** the host has no python3, something listens on 9000, and the user runs `idiot vm --ssh-port 9000 core.img`
- **THEN** the command fails saying port 9000 is in use, and qemu is not started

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

## ADDED Requirements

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
- **WHEN** the user runs `idiot vm ubuntu-core-24-amd64.img.xz`
- **THEN** the command fails saying the image is xz-compressed and naming `xz -dk ubuntu-core-24-amd64.img.xz`, and no VM is created

#### Scenario: Misleading name
- **WHEN** `core.img` is a gzip file and the user runs `idiot vm core.img`
- **THEN** the command fails naming `gzip -dc core.img > core.img.raw`, and qemu is not started
