# Design

## Context

What ties idiot to core24 today:
- `base: core24`.
- `snap/local/patchelf-host`, which points every host-side ELF file at
  `/snap/core24/current`'s loader and libraries.
- `idiot pkg`, which has noble's index and pockets and resolves against
  core24's `dpkg.list`. On the host it uses gpgv, dpkg-deb and the archive
  keyring, all of which core24 ships.

Checked against core26 (revision 20261023, latest/stable) and resolute's
archive on 2026-11-30:
- **core26 has:** gpgv 2.4.8, GNU tar, grep, sed and findutils, mawk, and
  `unshare`. coreutils is uutils 0.10, and every flag idiot's scripts use
  (`realpath -m --relative-to`, `date -u -d`, `mktemp -p`, `stat -c`,
  `sort -t -k1,1n`, `head -c`, `du -sh`) behaves the same.
- **core26 lacks:**
  - `dpkg-deb` (dpkg is in its package list, but the binary has been
    pruned);
  - `/usr/share/keyrings`;
  - `dpkg.list`: there is only `/usr/share/snappy/dpkg.yaml`, a `packages:`
    list of `- name=version`;
  - python3, perl and `readelf`.
- **snapcraft 9.2.2** has a `Core26Project`. For core26 it rejects
  `snapcraftctl`; idiot uses `craftctl` throughout.
- **resolute (26.04, Date 2026-04-23)** has every stage-package idiot uses
  except `qemu-efi-arm`. edk2 2025.11 builds no 32-bit ARM firmware.
  - `qemu-system-riscv64` is in the new `qemu-system-riscv` package, not
    `qemu-system-misc`.
  - `ovmf` depends on `ovmf-generic` (the files: the same `OVMF_*_4M` names
    as noble), `ovmf-amdsev` and `ovmf-inteltdx`.
  - AAVMF and RISC-V file names are unchanged.
  - ltrace is built for riscv64.
- **Packages that core26 itself carries are often newer than resolute's
  release pocket.** For example, core26 has vim-common 2:9.1.2141-1ubuntu4.9
  while the release pocket's vim pins it to exactly `ubuntu4`. Resolving
  against the release index alone fails vim and emacs-nox. The spike hit
  the same pattern on core24 in the other direction (libc6 8.9 against
  8.12).

## Goals / Non-Goals

**Goals:**
- One base, core26, everywhere idiot runs a bundled binary: confined, host
  commands, components, pkg.
- Every component tool and every VM architecture idiot boots today keeps
  working, armhf included.
- Moving an existing pkg prefix from noble to resolute takes one command,
  and the old commands keep working until then.

**Non-Goals:**
- Model-assertion defaults (`base: core24`, the `24/stable` gadget and
  kernel tracks). They describe the device being modelled, not idiot's
  base; that's a separate change.
- Full dependency backtracking in the resolver. One level of base-aware
  version choice covers the pinned-to-base case; see below.
- Keeping a core24 build alongside. The store gets one build, on core26.

## Decisions

**One base path, named once per language.**
- sh: `share/common.sh` gains `IDIOT_BASE=core26` and
  `IDIOT_BASE_DIR=/snap/${IDIOT_BASE}/current`, which pkg.sh and the
  comments use.
- `patchelf-host` runs at build time, before common.sh is available, so it
  keeps its own `base=/snap/core26/current`.
- A check in `snap/local/check-components` fails the pack if
  `snapcraft.yaml`'s `base:` and the two constants disagree.
- Alternative: deriving the base at runtime from `meta/snap.yaml`. That
  needs a YAML read on every host command, for a value that changes once
  per LTS.

**armhf firmware from noble, pinned.**
- A new part, `vm-armhf-firmware`, fetches
  `pool/main/e/edk2/qemu-efi-arm_2024.02-2ubuntu0.10_all.deb` from
  snapshot.ubuntu.com at the pinned timestamp. That is noble-updates'
  newest, carrying its security fixes.
- It checks the file against the SHA256 written in snapcraft.yaml
  (`f66ccb40…`). It unpacks only `usr/share/AAVMF/AAVMF32_*` with the build
  machine's `dpkg-deb` and organises them into the vm component.
- `vm-build`'s per-arch check skips armhf. The new part checks its own two
  files.
- `vm_firmware_package armhf` keeps naming `qemu-efi-arm` for a host
  install, and the firmware-missing message adds "(Ubuntu 24.04 or
  earlier)".
- The files are plain pflash images with nothing linked, so the different
  series doesn't matter at runtime.
- Alternative: building edk2's ARM target ourselves, a toolchain and an
  hour of build for a firmware upstream no longer ships.

**`dpkg-deb` and the keyring come with the snap.**
- The `packages` part stages `dpkg` and `ubuntu-keyring`. It keeps
  `usr/bin/dpkg-deb` (moved to `host/bin` and patched like fzf and
  patchelf) and `usr/share/keyrings/ubuntu-archive-keyring.gpg`, and drops
  the rest of dpkg.
- dpkg-deb decompresses zstd and xz through linked libraries, and then
  runs `tar`, which every host has (core26's is GNU tar 1.35).
- `pkg.sh` takes dpkg-deb from `$(snap_root)/host/bin`, falling back to
  the host's, and the keyring from `$(snap_root)/usr/share/keyrings`.
- gpgv stays the host's: core26 and every Classic host have it.
- Whether dpkg-deb's libraries are all in core26 is checked at build:
  `check-components` runs `ldd` on `host/bin/*` against core26.

**pkg follows the source file.**
- `share/pkg/source` already records the suite. pkg.sh reads the suite
  and derives the pockets (`${suite}-updates`, `${suite}-security`) and
  the dists paths from it.
- The `pkg-index` part sets `suite=resolute` and keeps the snapshot pin at
  `20261130T000000Z`; resolute's release pocket has been fixed since
  2026-04-23.
- `read_base` in idiot-helper reads either format: dpkg.list's `ii` lines
  or dpkg.yaml's `- name=version` lines. pkg.sh passes
  `${IDIOT_BASE_DIR}/usr/share/snappy/dpkg.yaml`.
- A new `--base-name` argument (`core26`) replaces the hard-coded "core24"
  in errors.

**Every version, newest that fits.**
- `pkg-merge` writes every distinct (name, version) from release,
  `-updates` and `-security`, not just the newest. That's about 16,000 more
  lines, a few MB uncompressed.
- The resolver keeps, for each name, its versions newest first. When it
  picks a package for a relation, it takes the newest version that:
  - satisfies the relation;
  - is not ruled out by the base: every one of its Depends and
    Pre-Depends groups that names only base packages is satisfied by the
    base.

  If none qualifies, it takes the newest that satisfies the relation, and
  the base-too-old error follows as now.
- This is one level of lookahead, and it fixes the observed cases: vim's
  `vim-common (=)` pin, and libc6-dev's `libc6 (=)` pin under libgccjit.
- Search and show still report the newest version.
- Alternative: a SAT-style solver. It's more than idiot needs: apt itself
  does little more for exact pins.

**Series in the state.**
- `state/series` is written by every apply (`resolute`). A prefix with
  installed packages and no `state/series` was made by the noble build.
- `pkg_series_note` runs in every pkg command. When the recorded series
  differs from `pkg_source suite`, it says so once and names
  `idiot pkg upgrade`.
- `install` and `remove` die with that message.
- `upgrade` on a series change works like this:
  1. resolves `--install <every asked name>` against an empty installed
     list, so everything is fetched;
  2. drops asked names resolute doesn't have, first, with a note, by
     filtering the resolver's "there is no package" errors and rerunning;
  3. adds a `drop` line for every old package not in the new set;
  4. applies as usual.

  pkg_apply already deletes old files no new package owns and rewrites
  every launcher.
- Until the upgrade, old launchers keep pointing at `/snap/core24/current`.
  They work while core24 stays installed: snapd doesn't remove a base on
  its own, and other snaps on the machine often use it.

**Tests and defaults.**
- `tests/bare-host` defaults to `ubuntu-minimal:26.04`.
- `--boot download` fetches
  `ubuntu-core/26/stable/current/ubuntu-core-26-${arch}.img.xz`; both URLs
  answered 200 on 2026-11-30.
- `tests/bare-host.d/tools` drops its ltrace-on-riscv64 skip.
- The pkg check expects `/snap/core26/`.
- `--image local:8257342f834e` (24.04) still works and shows the snap on
  an older host.

## Risks / Trade-offs

- [A component tool behaves differently in its resolute version (qemu
  10.2, swtpm 0.10, nmap, the `file`, `tcpdump` and `swtpm_setup`
  wrappers)] → The bare-host tools and data checks run every one. Expect
  wrapper path fixes, and fix them in this change.
- [The vm component grows by ovmf-generic's split or qemu 10's ROMs] →
  vm-build prunes to the firmware table and emulators as now. Compare
  component sizes before and after in the tasks.
- [Users of the noble prefix lose their tools if core24 is removed before
  they run `pkg upgrade`] → The note on every pkg command, and the README
  says to run `idiot pkg upgrade` after the refresh.
- [Merging every version makes the merged index bigger and resolving
  slower] → About 90,000 lines instead of 77,000. Resolving reads it once,
  0.15 s today.
- [One level of version choice still fails some chains] → Such a package
  is refused before anything is downloaded, with the base-too-old error
  naming the pin, as now.
- [noble's armhf firmware gets no further fixes after noble's support ends]
  → The same as an armhf host would have. 26.04 has none at all.

## Migration Plan

- The store build switches base in one revision.
- After the refresh, existing users' components refresh with it (same
  revision), and confined state is unchanged.
- pkg users see the note and run `idiot pkg upgrade` once.
- Rollback: `snap revert idiot` brings the core24 build back. A prefix
  already upgraded to resolute then carries `state/series=resolute`, which
  the core24 build doesn't know. It resolves against noble, finds that
  every installed version differs, and an `idiot pkg upgrade` there
  reinstalls from noble, because versions differ, not because of the
  series.
