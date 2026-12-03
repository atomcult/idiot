# Proposal

## Why

The snap is 13.7MB (xz) before the two trims of 5a4a02e and c9c1981, and
11.5MB after. `idiot pkg`'s bundled index of resolute's release pocket
(`share/pkg/release.idx.xz`, 6.0MB, already xz-compressed and half
SHA256 sums) is 44% of the original 13.7MB, yet only `idiot pkg` reads
it. With `commands.idx.xz` (0.29MB) and the two tools only `idiot pkg`
runs (`patchelf`, `dpkg-deb`), about 6.5MB of every install is for one
command group many users never run. idiot already keeps optional tools in
components, so `idiot pkg`'s data and tools belong in one too.

## What Changes

- **BREAKING** A new optional component, `pkg` (`snap install
  idiot+pkg`), holds:
  - `share/pkg/release.idx.xz`, `commands.idx.xz` and `source` (the
    index, the commands index for `pkg provides`, and where they came
    from);
  - `patchelf` and `dpkg-deb`, patched to run host-side like every
    component's tools.

  `idiot pkg` without it fails at once, naming `idiot+pkg`, as a tool
  command does without its component. On Ubuntu Core, `idiot pkg` now
  needs `snap install idiot+pkg` first.
- The base snap keeps:
  - the Ubuntu archive keyring (3.6KB), which `inspect snap --packages`
    also uses;
  - `idiot-fetch`, which `inspect snap --packages` also runs;
  - `libexec/patchelf-host` and `relink` (small sh scripts).
- `idiot run patchelf` and `dpkg-deb` name `idiot+pkg` (or `idiot+debug`
  for patchelf, which already has one) when neither is installed;
  `idiot run --list` and `doctor` list the `pkg` component.
- `doctor`'s pkg checks run only with the component, and say to install
  it when there are installed packages but no component.
- Packages already installed with `idiot pkg` keep running without the
  component: their launchers and patched files live in idiot's data
  directory.

The base snap drops to about 5.1MB (xz), taking the earlier trims into
account. stdout and the eval file: unchanged. No new runtime dependencies.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `pkg`: "Where pkg runs" (needs the `pkg` component; `dpkg-deb` comes
  with it, the keyring with the snap) and "Where packages come from"
  (the release pocket's index is in the component).
- `bundled-tools`: "Tool components" (adds `pkg`).
- `installation`: "Snap install" (the component list includes `pkg`).

## Impact

- `snap/snapcraft.yaml`: a `pkg` component and `pkg-packages` part (patchelf,
  dpkg-deb, through `component-build`); `pkg-index` organised into the
  component; the `packages` part keeps fzf and the keyring only;
  `component-index` includes `pkg`.
- `share/common.sh`: `IDIOT_COMPONENTS` gains `pkg`.
- `share/pkg.sh`: `PKG_SHARE` is the component's `share/pkg`;
  `pkg_require_snap` names `idiot+pkg`; dpkg-deb and patchelf found as
  component tools.
- `cmd/pkg/provides`, `cmd/doctor` (pkg checks and the component list).
- `snap/local/check-components`: the `pkg` component's tools and index
  files; the base snap no longer holds them.
- Tests: `tests/unit/` for the missing-component errors; bare-host `pkg`
  installs `idiot+pkg` (and checks the error without it), `doctor`'s
  component list; docs (CLAUDE.md, the using-idiot skill).
