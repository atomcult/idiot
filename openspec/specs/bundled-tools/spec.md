# bundled-tools Specification

## Purpose

The tools the idiot snap can bundle for host commands, grouped into optional
components so a host or Ubuntu Core device installs only the groups it
needs, and how idiot finds and runs them without changing the user's
environment.

## Requirements

### Requirement: Tool components
The snap SHALL offer these optional components, each installable on its own
with `snap install idiot+<name>`, and each SHALL provide at least the tools
listed:
- `core` (image inspection): `debugfs`, `mke2fs`, `mcopy`, `mdir`, `sfdisk`,
  `lsblk`, `mkfs.vfat`, `fsck.vfat`, `sgdisk`, `parted`, `dump.erofs`,
  `fsck.erofs`, `zstd`, `lz4`, `cpio`, `simg2img`;
- `vm` (virtual machines): `qemu-system-x86_64`, `qemu-system-aarch64`,
  `qemu-system-arm`, `qemu-system-riscv64`, `qemu-img`, and the UEFI
  firmware `idiot vm` boots for each of those architectures; on armhf,
  `qemu-system-arm` and `qemu-img` only (Ubuntu's QEMU builds no 64-bit
  guests for a 32-bit host), with the armhf firmware;
- `tpm` (TPM): `swtpm`, `swtpm_setup`, `swtpm_ioctl`, and the `tpm2_*`
  commands from tpm2-tools;
- `network`: `tcpdump`, `nmap`, `iw`, `dig`, `host`, `nslookup`,
  `traceroute`, `mtr`, `iperf3`, `socat`, `curl`, `nft`, `conntrack`,
  `arping`, `tracepath`, `whois`, `ethtool`;
- `hardware`: `lspci`, `lsusb`, `i2cdetect`, `i2cget`, `i2cset`,
  `i2cdump`, `dmidecode`, `lshw`, `smartctl`, `nvme`, `gpiodetect`,
  `gpioinfo`, `gpioget`, `gpioset`, `candump`, `cansend`, `picocom`, `mmc`,
  `flashrom`;
- `boot`: `efibootmgr`, `mokutil`, `efi-readvar`, `sign-efi-sig-list`,
  `keyctl`, `mkimage`, `dumpimage`, `fw_printenv`, `fw_setenv`, `dtc`,
  `fdtdump`, `sbsign`, `sbverify`;
- `debug`: `strace`, `ltrace`, `gdb`, `lsof`, `file`, `readelf`, `objdump`,
  `nm`, `strings`, `eu-readelf`, `eu-stack`, `jq`, `pstree`, `fuser`,
  `iostat`, `mpstat`, `pidstat`, `htop`, `hexdump`, `patchelf`;
- `pkg` (idiot pkg): `dpkg-deb`, `patchelf`, and idiot pkg's indexes of
  the base's release pocket (see the pkg capability).
Each component SHALL provide its listed tools on every architecture the
snap is built for (for `vm` on armhf, the ones listed for armhf). On an
armhf host without another qemu, `idiot vm boot` of an image for a 64-bit
architecture SHALL fail before qemu starts, saying that QEMU runs no
64-bit guests on armhf. Every bundled tool SHALL run on the host with no host packages
installed, including on Ubuntu Core.

#### Scenario: Component on a bare host
- **WHEN** the host has no tcpdump and the user installs `idiot+network` and runs `idiot run tcpdump --version`
- **THEN** the bundled tcpdump prints its version

#### Scenario: Only what's installed
- **WHEN** only `idiot+hardware` is installed and the user runs `idiot run lspci`
- **THEN** it runs, and `idiot run tcpdump` fails naming `idiot+network`

#### Scenario: ltrace on riscv64
- **WHEN** `idiot+debug` is installed on a riscv64 host without ltrace and the user runs `idiot run ltrace -V`
- **THEN** the bundled ltrace prints its version

#### Scenario: armhf firmware
- **WHEN** `idiot+vm` is installed on a host without qemu or firmware and the user runs `idiot vm boot --arch armhf image.img`
- **THEN** it boots with the component's armhf UEFI firmware, as before core26

#### Scenario: idiot pkg's tools without the component
- **WHEN** neither `idiot+pkg` nor `idiot+debug` is installed, the host has no patchelf, and the user runs `idiot run patchelf --version`
- **THEN** the command fails naming the components that have it

#### Scenario: No 64-bit guests on armhf
- **WHEN** `idiot+vm` is installed on an armhf host without qemu and the user runs `idiot vm boot --arch amd64 image.img`
- **THEN** it fails before qemu starts, saying a 64-bit host is needed because QEMU runs no 64-bit guests on armhf, and `snap/local/check-components` on an armhf snap doesn't expect `qemu-system-x86_64`, `qemu-system-aarch64` or `qemu-system-riscv64`

### Requirement: Finding a tool
When a host command needs a tool, idiot SHALL use the host's copy if it is
on `PATH`, otherwise an executable of that name in the user's own directory
(`${IDIOT_DATA_HOME}/bin`, which idiot never changes), otherwise the
command installed with `idiot pkg`, and otherwise the copy in any installed
component. Only an executable file counts as the host's copy: a shell
function, builtin or alias of the same name (such as idiot's own `git`
wrapper) SHALL NOT.
If none exists it SHALL fail naming the component that provides the tool
(`install it with: snap install idiot+<component>`), or, for a tool no
component provides, saying it is not bundled. Tool names that are not shell
identifiers (`qemu-system-x86_64`, `qemu-img`) SHALL be found like any
other. The user's `PATH` and `LD_LIBRARY_PATH` SHALL NOT change; whatever a
bundled or `idiot pkg` tool needs is set for its own process only. A source
install SHALL use only the host's tools.

#### Scenario: Host copy preferred
- **WHEN** the host has qemu installed and `idiot+vm` is installed
- **THEN** `idiot vm` runs the host's qemu

#### Scenario: Installed package before component
- **WHEN** the host has no jq, `idiot+debug` is installed, and the user has run `idiot pkg install jq`
- **THEN** `idiot run jq --version` runs the jq installed with `idiot pkg`

#### Scenario: Missing tool names its component
- **WHEN** no component providing `smartctl` is installed, the host has no smartctl, and the user runs `idiot run smartctl -a /dev/sda`
- **THEN** the command fails with an error naming `snap install idiot+hardware`

#### Scenario: Tool nobody bundles
- **WHEN** the user runs `idiot run no-such-tool`
- **THEN** the command fails saying `no-such-tool` is not on PATH and not bundled with idiot

#### Scenario: Shell unchanged
- **WHEN** the user runs any bundled tool through idiot
- **THEN** `PATH` and `LD_LIBRARY_PATH` in the user's shell are the same afterwards

#### Scenario: A static binary of the user's
- **WHEN** the user copies a static `hx` into `~/snap/idiot/common/bin` and runs `idiot run hx --version`
- **THEN** that `hx` runs, unchanged by idiot

#### Scenario: A function is not the tool
- **WHEN** the host has no git and a command requires git
- **THEN** the command fails before running anything, saying git is required and how to get it, rather than failing later with the shell's `git: not found`

### Requirement: Running bundled tools
`idiot run <tool> [args...]` SHALL run the bundled copy of a tool (the
snap's, one installed with `idiot pkg`, or an installed component's, in
that order), or the host's when none is bundled, with the given arguments,
passing its stdin, stdout, stderr and exit status through unchanged; a
missing tool fails as in "Finding a tool". `idiot run --sudo <tool>
[args...]` SHALL run the same tool as root through `sudo`. `idiot run
--shell` SHALL open a shell whose `PATH` starts with the commands installed
with `idiot pkg` and then the bundled tool directories of every installed
component. `idiot run --list` SHALL print to stdout every component, whether
it is installed, and the tools it provides, and SHALL work without any
component installed. `idiot run --which <tool>...` SHALL print to stdout,
per tool, a tab-separated line: the tool, the path `idiot run` would run,
and where it comes from (`host`, `snap`, `pkg:<package>` or
`component:<name>`); with `--all`, every copy found, in the order they are
looked at. For a tool found nowhere the line SHALL say `missing` and the
component that provides it, or `-`, and the exit status SHALL be 1.

#### Scenario: Exit status passed through
- **WHEN** the user runs `idiot run dig nonexistent.invalid +short; echo $?`
- **THEN** the printed status is dig's own

#### Scenario: As root
- **WHEN** `idiot+network` is installed and the user runs `idiot run --sudo tcpdump -i any -c 1`
- **THEN** sudo asks for the user's password if it needs one and the bundled tcpdump captures one packet as root

#### Scenario: Shell with every component
- **WHEN** `idiot+vm` and `idiot+debug` are installed and the user runs `idiot run --shell`
- **THEN** `qemu-img` and `strace` both resolve to the bundled copies in that shell, and the parent shell's `PATH` is unchanged after it exits

#### Scenario: Shell with installed packages
- **WHEN** the user has run `idiot pkg install ripgrep` and runs `idiot run --shell`
- **THEN** `rg` resolves to the installed copy in that shell, and the parent shell's `PATH` is unchanged after it exits

#### Scenario: Listing components
- **WHEN** only `idiot+core` is installed and the user runs `idiot run --list`
- **THEN** stdout lists all seven components with `core` marked installed and the others not, each with its tools

#### Scenario: Source install
- **WHEN** idiot is installed from source and the user runs `idiot run --list`
- **THEN** it says the components are only available with the snap and exits zero

#### Scenario: Which copy
- **WHEN** the host has jq, `idiot+debug` is installed, and the user runs `idiot run --which jq lspci`
- **THEN** stdout has `jq`, the bundled jq's path and `component:debug` (bundled copies come first for `idiot run`), and a `lspci` line saying `missing` with `hardware`, and the exit status is 1

#### Scenario: Every copy
- **WHEN** the user installed jq with `idiot pkg` and `idiot+debug` is installed and runs `idiot run --which --all jq`
- **THEN** stdout has the pkg copy (`pkg:jq`) first, then the debug component's, then the host's
