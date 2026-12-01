# Proposal

## Why

Ubuntu's package names often aren't the command names: `rg` is in
`ripgrep`, `fdfind` in `fd-find`, `batcat` in `bat`. `idiot pkg search rg`
searches names and descriptions, so finding the package that ships a
command means guessing. apt users have `apt-file`, but its data (Contents
indexes) is 57 MB for resolute's release pocket alone, far too much to
fetch on a device.

## What Changes

- **The snap build extracts a commands index** from the release pocket's
  `Contents` file: each file name in `usr/bin`, `usr/sbin`, `bin`, `sbin`
  and `usr/games`, and the packages that ship it. That's 51,197 entries in
  289 KB of xz for resolute amd64. It ships as
  `share/pkg/commands.idx.xz` beside the package index.
- **`idiot pkg provides <command>`** prints to stdout each package that
  ships the command. Each line also says whether that package is installed
  with idiot pkg or comes with core26. It works offline.
- **`idiot pkg install <name>`** with no package of that name: when a
  package ships a command of that name, the error suggests it ("rg is a
  command in ripgrep — idiot pkg install ripgrep") before the close-name
  suggestions.
- **The index covers Ubuntu's release pocket only.** Most PPAs publish no
  `Contents` (deadsnakes' is empty). A command that's new in an update is
  rare.

stdout: `pkg provides` prints data. The eval file: unchanged.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `pkg`: new requirement "Finding a command's package"; "Installing
  packages" suggests the package that ships a command.

## Impact

- `snap/snapcraft.yaml`: the `pkg-index` part fetches `Contents-<arch>.gz`
  (verified against the signed `Release`), extracts the commands, and
  writes `commands.idx.xz`. That's about 0.3 MB in the snap and 57 MB
  downloaded at build time.
- `tools/idiot-helper`: `pkg-provides <commands index> <command>`, and
  `pkg-resolve`'s "no package" error consults the commands index when one
  is given (`--commands`).
- `cmd/pkg/provides`, `share/pkg.sh` (the index path), README, the skill,
  and `tests/bare-host.d/pkg`.
