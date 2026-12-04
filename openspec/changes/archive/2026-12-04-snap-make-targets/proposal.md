# Proposal

## Why

Packing and testing the snap is a string of commands with traps that live
only in the docs:

- Each architecture needs its own `-o` directory, because component files
  are named `idiot+core.comp` and so on whatever the architecture.
- After `snapcraft pack` comes `check-components` on that snap.
- After editing a script a part calls (`component-build`, `base-filter`,
  `elf-lib`, `patchelf-host`), you have to clean nine parts by name, since
  snapcraft only rebuilds a part when its YAML changes.
- bare-host needs the snap and its components passed one by one.

With cross-building (cross-build-snap), there are four architectures of
all this. The Makefile already holds the other developer commands, but
running plain `make` configures git hooks, and nothing lists what `make`
can do.

## What Changes

- **`make snap [ARCH=<arch>]`** packs the snap and its components for
  `ARCH` (default: this machine's, from `dpkg --print-architecture`) into
  `build/<arch>/`, then runs `snap/local/check-components` on the result.
  Another architecture is cross-built on amd64.
- **`make snaps`** does that for amd64, arm64, armhf and riscv64 in turn.
- **`make snap-clean [ARCH=<arch>]`** cleans the parts whose build
  scripts snapcraft doesn't track (`packages` and the eight
  `*-packages`), for that platform.
- **`make bare-host [ARCH=<arch>] [BOOT=1] [REMOTE=<remote>]`** runs
  `tests/bare-host` on `build/<arch>/`'s snap with every component beside
  it. `BOOT=1` adds `--boot download --kvm`, and `REMOTE` passes
  `--remote`; otherwise it runs on `local:`, as `tests/bare-host` does.
- **`make help`** lists every target with a one-line description, read
  from `## ` comments in the Makefile, and becomes the default goal.
  **BREAKING (developer workflow):** plain `make` no longer runs `hooks`
  (`make hooks` still does, as CLAUDE.md and README already say).
- **Docs move to the targets:** CLAUDE.md Commands, and README's
  Development, bare-host and Releasing sections. The release steps use
  `build/<arch>/` paths.

Nothing changes in idiot itself: no command, no stdout, nothing in the
eval file. No new runtime dependency, and nothing new for the snap to
stage. The targets need what packing already needs: snapcraft, LXD, and
`dpkg` for the default `ARCH`.

## Capabilities

### New Capabilities

### Modified Capabilities

None: this is developer tooling (`skip_specs: true`). No spec describes
the Makefile, and idiot's behaviour doesn't change.

## Impact

- `Makefile`: the five targets, `help` as the default goal, and `## `
  descriptions on every target.
- `README.md`, `CLAUDE.md`: the build, test and release commands.
- Unchanged: `snap/snapcraft.yaml`, `snap/local/*`, `tests/bare-host`,
  the CI workflow (`make check`, `make test`).
