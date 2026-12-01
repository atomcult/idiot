# Proposal

## Why

Some tools aren't in any archive or PPA: a vendor's `.deb` from a download
page, a `.deb` you built yourself, or a single static binary from a GitHub
release (helix, lazygit, many Go and Rust tools). On Ubuntu Core there's
nowhere to put them where idiot would find them.

## What Changes

- **`idiot pkg install ./tool_1.0_amd64.deb`**, meaning any argument that
  names an existing file ending in `.deb`:
  - reads the package's control file;
  - resolves its dependencies from Ubuntu (core26 first, then the archive),
    as for a source's package;
  - then installs it like any other, unpacked without maintainer scripts,
    patched, with launchers.
- **How a local `.deb` is treated afterwards:**
  - it's recorded as `local`, so `pkg list` shows it and `pkg remove`
    removes it;
  - `pkg upgrade` leaves it as it is, since there's nowhere to get a newer
    one, but upgrades its Ubuntu dependencies.
  - Installing another file with the same package name replaces it.
- **The `.deb` isn't signature-checked.** It's your file, so idiot says it
  installs it unverified, and checks only that it's a valid package for
  this architecture.
- **A directory for your own programs:** `~/snap/idiot/common/bin`
  (`${IDIOT_DATA_HOME}/bin`).
  - idiot finds anything executable you put there: `idiot run`, `require`,
    host commands, `run --shell` and `run --which`.
  - It's searched after the host's `PATH` and before idiot pkg's commands
    and the components.
  - idiot never patches or changes what's there, so it suits static
    binaries.
  - `idiot pkg` never touches it.

stdout and the eval file: unchanged.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `pkg`: new requirement "Local packages".
- `bundled-tools`: "Finding a tool" includes the user's own directory.

## Impact

- `cmd/pkg/install`, `share/pkg.sh`:
  - a local argument becomes an index line (from `dpkg-deb -f`, with the
    file's SHA256 and size) in a temporary index next to the merged one,
    with the pocket `src:local`;
  - the download step copies the file instead of fetching it;
  - `local` is a reserved source name.
- `tools/idiot-helper`: `pkg-resolve` treats `src:local` packages as kept
  on upgrade without a "no longer has" note.
- `share/common.sh`: `snap_tool_dirs` adds `${IDIOT_DATA_HOME}/bin`.
- Docs and `tests/bare-host.d/pkg`.
