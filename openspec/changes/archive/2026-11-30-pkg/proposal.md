# Proposal

## Why

On Ubuntu Core there is no apt, so the only tools a developer has on the
device are what the base ships and what idiot's components bundle. Everyday
tools people rely on (rg, nnn, bat, tmux, an editor of their choice) can't
be installed, and a component per preference doesn't scale. A spike
(2026-11-30) showed that noble's own packages, resolved against what core24
already ships, unpacked without maintainer scripts and patched the way the
components are, run with core24 as `/`. Five of six tools tried worked
unchanged; the sixth (vim) needed one variable.

## What Changes

- New `idiot pkg` group that installs Ubuntu archive packages on the fly
  into a per-user prefix under idiot's data directory, for running
  host-side (unconfined), on Ubuntu Core and Classic alike:
  - `idiot pkg install <package>...`: resolve dependencies minus what the
    core24 base already provides, download, check, unpack, patch, and make
    launchers for the commands the packages ship;
  - `idiot pkg remove <package>...`: remove packages and the dependencies
    nothing else needs;
  - `idiot pkg upgrade`: bring every installed package to the newest
    version idiot knows of;
  - `idiot pkg refresh`: fetch the archive's current update and security
    indexes;
  - `idiot pkg list`, `idiot pkg search <term>`, `idiot pkg show <package>`.
- Where packages come from:
  - the snap ships a stripped index of noble's release pocket (main and
    universe), built at snap build time from a pinned snapshot.ubuntu.com
    timestamp, so `pkg install` works without downloading the 16 MB the
    archive publishes;
  - `-updates` and `-security` are fetched live (about 6 MB) and verified
    against the archive's signed `InRelease` with the Ubuntu archive
    keyring, so packages stay current between idiot releases;
  - each `.deb` is checked against the SHA256 in its verified index, and
    fetched from the archive first, then snapshot.ubuntu.com when the
    archive no longer has it.
- Generic fixes so more packages work unchanged: `PYTHONPATH` and
  `PERL5LIB` into the prefix, commands that a maintainer script would link
  with `update-alternatives` (e.g. `vim`), and a small table of known
  variables (`VIMRUNTIME`, …). Ubuntu's own command names are kept
  (`batcat`, `fdfind`).
- Tools installed with `idiot pkg` are found by idiot (`idiot run`,
  `require`, host commands) after the host's `PATH` and before the
  components, and `idiot run --shell` puts them on `PATH`. idiot never adds
  them to the user's `PATH`; the launcher directory is documented for users
  who want to.
- `pkg` appears under **Setup & tools** in `idiot help`.
- `idiot clean pkg` (and plain `idiot clean`) offers to remove the
  download cache: fetched indexes, the merged index, leftover debs.
  Installed packages are never touched.

stdout: `pkg list`, `pkg search` and `pkg show` print data to stdout;
everything else prints only messages (stderr). No command queues anything
in the eval file.

## Capabilities

### New Capabilities
- `pkg`: installing, removing, upgrading and finding Ubuntu archive
  packages in idiot's per-user prefix, where they come from and how they
  are verified, and what makes their commands run.

### Modified Capabilities
- `bundled-tools`: "Finding a tool" and "Running bundled tools" also find
  commands installed with `idiot pkg` (after the host, before components),
  and `idiot run --shell` puts them on `PATH`.
- `command-layout`: "Main help" lists `pkg` under Setup & tools.
- `clean`: "Confirmed removal" gains the `pkg` target, which is included
  when no target is given.

## Impact

- New: `cmd/pkg/` (help, install, remove, upgrade, refresh, list, search,
  show), `share/pkg.sh`.
- `share/common.sh`: `tool_path`/`snap_tool_dirs` gain the pkg launcher
  directory; `cmd/run`'s `--shell`.
- `cmd/clean`, `share/clean.sh`: the `pkg` target.
- Rust:
  - `tools/idiot-helper` gains the index work: parse `Packages` (xz),
    compare Debian versions, resolve, search. No network, as now.
  - A new leaf helper `tools/idiot-fetch` does HTTPS downloads to a file,
    with a size limit and SHA256 check. It is kept apart from idiot-helper
    (no network) and idiot-store (credentials).
- Runtime dependencies:
  - `gpgv` and `dpkg-deb` from the host. core24 ships both, so they are
    there on Ubuntu Core, and standard on Classic. The keyring is core24's
    `ubuntu-archive-keyring.gpg`.
  - `patchelf` is not in core24, so the snap MUST stage it in `host/bin`,
    patched like fzf.
- Snap build: a new part writes the stripped release index for the build's
  architecture (archive.ubuntu.com/ubuntu for amd64, ports.ubuntu.com for
  arm64, armhf and riscv64). The snap grows by roughly 5–7 MB.
- Network: `pkg install`, `pkg upgrade`, `pkg refresh` and `pkg show` are
  host commands (`# idiot: host`); `pkg list`, `pkg search` and
  `pkg remove` touch only idiot's state and run confined.
- Tests: `tests/bare-host.d/pkg`, plus the helper's Rust unit tests.
- Docs: README, CLAUDE.md layout, `skills/using-idiot`.
