## MODIFIED Requirements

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
