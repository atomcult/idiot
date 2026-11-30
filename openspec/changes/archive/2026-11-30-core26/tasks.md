# Tasks

## 1. idiot-helper: base list and versions

- [x] 1.1 `read_base` reads dpkg.yaml (`packages:` then `- name=version`) as well as dpkg.list; unit test with an excerpt of core26's
- [x] 1.2 `pkg-merge` writes every distinct (name, version) from release and the pockets; `newest` stays for search and show
- [x] 1.3 The universe keeps each name's versions newest first; the pick takes the newest version that satisfies the relation and whose base-only dependency groups the base satisfies, else the newest that satisfies (and the existing error)
- [x] 1.4 `--base-name <name>` for the messages (default `base`); tests: vim's `vim-common (=)` pin picks the older vim when the base has that vim-common; emacs-nox's chain picks the libc6-dev matching the base; no fitting version names the base
- [x] 1.5 `make check`; commit `feat(helper): resolve against core26's dpkg.yaml, the newest version that fits`

## 2. The core26 snap

- [x] 2.1 `base: core26`; comments that say core24
- [x] 2.2 `snap/local/patchelf-host` and its comments: `/snap/core26/current`; it now patches only this machine's programs and shared objects (qemu 10.2 ships hppa-firmware64.img, a dynamic PA-RISC ELF that made patchelf abort), and names a file it fails on
- [x] 2.3 Stage-packages: add `qemu-system-riscv`; `ovmf` → `ovmf-generic`; drop `qemu-efi-arm`; ltrace for every arch (drop the `to <arch>` lists and the riscv64 comment)
- [x] 2.4 A `vm-armhf-firmware` part: noble's `qemu-efi-arm_2024.02-2ubuntu0.10_all.deb` from snapshot.ubuntu.com at the pinned timestamp, SHA256 checked against snapcraft.yaml, only `usr/share/AAVMF/AAVMF32_*` kept, organised into the vm component; `vm-build`'s per-arch firmware check skips armhf, the new part checks its own files
- [x] 2.5 `packages` part: stage `dpkg` and `ubuntu-keyring`; keep `host/bin/dpkg-deb` (patched) and `usr/share/keyrings/ubuntu-archive-keyring.gpg`, drop the rest of both
- [x] 2.6 `pkg-index` part: `suite=resolute`, resolute's dists paths, the same snapshot pin; build-packages unchanged
- [x] 2.7 `snap/local/check-components`: fail when `base:` and `patchelf-host`'s / common.sh's base disagree; `ldd` every `host/bin` binary against core26 (no "not found"); also that host/bin has fzf, patchelf and dpkg-deb and the snap the archive keyring
- [x] 2.8 `make check`; commit `build(snap): core26`

## 3. idiot on core26

- [x] 3.1 `share/common.sh`: `IDIOT_BASE`/`IDIOT_BASE_DIR`; comments; `share/vm-firmware.sh`: the armhf firmware-missing hint names Ubuntu 24.04 or earlier
- [x] 3.2 `share/pkg.sh`: `PKG_BASE` from `IDIOT_BASE_DIR`; suite and pockets from `share/pkg/source`; base list `dpkg.yaml`; `--base-name`; dpkg-deb from `host/bin` (else the host's); the keyring from the snap
- [x] 3.3 `state/series` written by every apply; `pkg_series_note`; `install` and `remove` refuse while the series differs; `upgrade` on a series change: resolve every asked name against an empty installed list, drop (with a note) asked names the series doesn't have, `drop` lines for the rest of the old set, apply
- [x] 3.4 `cmd/pkg/*` help text: resolute, core26
- [x] 3.5 `make check`; commit `feat(pkg): resolute on core26, and moving a noble prefix over`

## 4. Docs and tests

- [x] 4.1 README (components, `idiot pkg`, the refresh note: run `idiot pkg upgrade`), CLAUDE.md, the using-idiot skill (Core 26, what core26 ships), `cmd/kernel` examples if they name noble as "current"
- [x] 4.2 `tests/bare-host`: default image `ubuntu-minimal:26.04`; `--boot download` fetches Ubuntu Core 26; the header comment
- [x] 4.3 `tests/bare-host.d/tools`: ltrace runs on riscv64 too; `tests/bare-host.d/pkg`: `/snap/core26/`; a check that a prefix without `state/series` gets the note, refuses `install`, and `upgrade` moves it to resolute; ethtool in the network checks (core26 has none, the component now does). The pkg check passed 22/22 locally against a core26 stand-in snap
- [x] 4.4 `make check`; commit `docs: core26` and `test(bare-host): core26`
- [ ] 4.5 `snapcraft pack` (all four architectures if the build service is used); component sizes against the core24 build — archived with this open: the build and runs were in progress when archived
- [ ] 4.6 `tests/bare-host --boot download --kvm` on `local:` (26.04 container, Ubuntu Core 26 boot), and once with `--image local:8257342f834e` (24.04) — archived with this open: the build and runs were in progress when archived
- [ ] 4.7 On the Ubuntu Core 24 device: refresh to the core26 build, check the old pkg commands still run and the note shows, `idiot pkg upgrade`, then rg, tmux and vim run — archived with this open: the build and runs were in progress when archived
