# Proposal

## Why

The snap is built on core24 (Ubuntu 24.04). core26 (Ubuntu 26.04 LTS,
resolute) is stable and supported by snapcraft 9.2. Ubuntu Core 26 devices
boot it, and the newer tools come with it: qemu 10.2, edk2 2025.11, gdb 17,
and ltrace now on riscv64. `idiot pkg` should also install current resolute
packages, not 24.04's.

## What Changes

- **The base moves from core24 to core26.** The confined side runs on
  core26. Host-side binaries (helpers, fzf, patchelf, every component's
  tools) are patched to load from `/snap/core26/current`.
- **Components: the same tools, rebuilt from resolute, with these package
  changes:**
  - `qemu-system-riscv64` moved to the `qemu-system-riscv` package, which
    is staged as well.
  - `ovmf` is now a meta-package, so `ovmf-generic`, which holds the files,
    is staged instead.
  - ltrace is built for every architecture, riscv64 included.
  - core26 has no `ethtool` (core24 had), so the `network` component
    now bundles it.
  - resolute has no 32-bit ARM UEFI firmware: `qemu-efi-arm` is gone and
    edk2 dropped it. The vm component keeps noble's armhf firmware files.
    They are data with nothing linked, fetched from snapshot.ubuntu.com and
    checked by SHA256 at build time. armhf VMs keep booting as now.
- **`idiot pkg` moves to resolute:**
  - The snap ships resolute's release index. Refresh fetches
    `resolute-updates` and `resolute-security`, and packages resolve
    against core26.
  - core26 ships no `dpkg-deb`, no archive keyring and no `dpkg.list`, so:
    - the snap brings `dpkg-deb`, patched in `host/bin`;
    - the snap brings the Ubuntu archive keyring;
    - the base is read from core26's `dpkg.yaml`.
  - Packages installed for noble keep their launchers. Every `pkg` command
    says they were installed for noble. `idiot pkg upgrade` reinstalls them
    for resolute; `install` and `remove` refuse until it has.
  - The resolver keeps every version that release, `-updates` and
    `-security` publish, and picks the newest that satisfies. A package that
    pins a base library exactly (vim pins vim-common) then installs even
    when core26 and the archive are a version apart. Errors name the base
    they were checked against (core26).
- **Tests:**
  - bare-host defaults to a 26.04 test container.
  - `--boot download` boots Ubuntu Core 26.
  - The pkg check expects core26's paths.
- **Not changing:** what model assertions default to (`base: core24` in the
  assertion writer, the `pc`/`pi` tracks). That's about the device being
  modelled, not idiot's own base.

stdout and the eval file: unchanged.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `installation`: "Snap install" names the core26 base.
- `bundled-tools`: "Tool components" no longer excepts ltrace on riscv64,
  and `network` gains `ethtool`.
- `pkg`:
  - resolute and core26 replace noble and core24 in "Installing packages",
    "Where packages come from", "Running installed commands", "Upgrading
    and refreshing" and "Where pkg runs";
  - the newest version that satisfies, across release, updates and
    security;
  - `dpkg-deb` comes from the snap;
  - new: "Packages from an earlier series".

## Impact

- `snap/snapcraft.yaml`:
  - `base: core26`;
  - the stage-package changes above;
  - `packages` stages `dpkg` and `ubuntu-keyring`, keeping `dpkg-deb` (in
    `host/bin`) and the archive keyring;
  - `pkg-index` switches to resolute;
  - a new part fetches noble's armhf firmware into the vm component.
- `snap/local/`:
  - `patchelf-host`: base `/snap/core26/current`;
  - `vm-build`: the armhf firmware part's files;
  - `component-build` comments.
- `share/`:
  - `pkg.sh`: suite, pockets, base list, keyring, `dpkg-deb`, series state;
  - `vm-firmware.sh`: armhf comes from the firmware part, and the hint to
    install `qemu-efi-arm` names a 24.04 host;
  - `common.sh` comments.
- `cmd/pkg/*`: refusals and notes on a series change.
- `tools/idiot-helper`:
  - `pkg-resolve` keeps every version;
  - `pkg-merge` writes every version;
  - `read_base` reads `dpkg.yaml`;
  - `--base-name`.
- Runtime dependencies: `gpgv` from the host (core26 and Classic have it).
  `dpkg-deb` and the keyring are now staged in the snap rather than taken
  from the host. No new host requirements.
- Docs: README, CLAUDE.md, the using-idiot skill.
- Tests: `tests/bare-host` defaults, `tests/bare-host.d/pkg`, and the
  `bundled-tools` ltrace check.
