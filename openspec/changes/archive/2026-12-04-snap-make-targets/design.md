# Design

## Context

See proposal.md for why. The Makefile declares `.POSIX:` but already uses
GNU make (`:=`, `$(shell …)`), and every recipe logs through `$(LOG)`.
Its first target, `hooks`, is therefore what plain `make` runs.

Since cross-build-snap:

- **Packing:** `snapcraft pack --platform <arch> -o <dir>` packs one
  architecture.
- **Checking:** `snap/local/check-components <snap>` checks it and the
  `idiot+*.comp` files beside it.
- **Testing:** `tests/bare-host [--boot download --kvm] [--remote <r>]
  <snap> [<comp>...]` runs the snap and its components in a container.
- **Untracked scripts:** these parts call `snap/local` scripts that
  snapcraft doesn't track when deciding to rebuild:
  - `helpers` (`rust-target`, `patchelf-host`);
  - `packages` (`base-filter`);
  - the eight `*-packages` component parts (`component-build`, and
    `vm-build` for vm).

## Goals / Non-Goals

**Goals:**
- One command per job, with the per-architecture output directory and
  the follow-up check built in.
- Plain `make` explains instead of acting.
- The list of parts to clean can't silently drift from `snapcraft.yaml`.

**Non-Goals:**
- Uploading or releasing. `snapcraft upload` stays a documented manual
  step: it publishes, and the maintainer runs it.
- Running `remote-build`, which uploads the source to Launchpad.
- Parallel packs. snapcraft's instances and LXD storage make running them
  one after another the safe default.

## Decisions

### `help` first, from `## ` comments

`help` becomes the first target, so it's the default goal even under
POSIX rules (no `.DEFAULT_GOAL`). Each target's line ends with
`## <description>`. `help` prints them with awk over the Makefile:
`/^[a-z][a-z-]*:.*## /`, name padded to the widest, then the
description. It also prints the variables the snap targets take (`ARCH`,
`BOOT`, `REMOTE`, `PREFIX`), from `## VAR:` lines.

**Alternative:** a hand-written help text. Rejected: it drifts from the
targets.

### `snap` validates ARCH and owns `build/<arch>/`

- `ARCH ?= $(shell dpkg --print-architecture)`.
- The recipe refuses an ARCH outside `amd64 arm64 armhf riscv64`, naming
  them, before anything runs.
- It removes the previous `build/<arch>/*.snap` and `*.comp`, so the glob
  `idiot_*_<arch>.snap` always matches exactly one file. ARCH has been
  checked by then, so the path is never empty or odd.
- It runs `snapcraft pack --platform $(ARCH) -o build/$(ARCH)`, then
  `snap/local/check-components` on the result, failing the target if
  that fails.

`snaps` calls `$(MAKE) snap ARCH=<a>` for each in turn and stops at the
first failure.

### `snap-clean` from one list, checked against snapcraft.yaml

`SNAP_SCRIPT_PARTS = helpers packages core-packages vm-packages
tpm-packages network-packages hardware-packages boot-packages
debug-packages pkg-packages`, and the recipe is
`snapcraft clean $(SNAP_SCRIPT_PARTS) --platform $(ARCH)`.

A unit test (`tests/unit/make-targets.sh`) reads `snap/snapcraft.yaml`
for the parts whose `override-build` (or the `&component-build` anchor
it refers to) calls a `snap/local/` script, and fails if the Makefile's
list differs. Adding a part that calls one, without listing it, then
fails `make test`.

### `bare-host` passes everything beside the snap

`tests/bare-host $(if BOOT,--boot download --kvm) $(if REMOTE,--remote
$(REMOTE)) build/$(ARCH)/idiot_*_$(ARCH).snap build/$(ARCH)/idiot+*.comp`.
It refuses to run when there's no snap in `build/$(ARCH)/`, saying
`make snap ARCH=$(ARCH)` first. `tests/bare-host` keeps its own defaults
(`local:`, no `--keep`).

### Shell in recipes stays POSIX

Recipes use `case`, `for` and `$(LOG)` as the existing ones do. Make
functions (`$(if …)`) choose the flags.

## Risks / Trade-offs

- **[Trade-off]** Plain `make` no longer configures hooks. → CLAUDE.md
  and README already say `make hooks`, and `help` lists it first among
  the setup targets.
- **[Risk]** `dpkg` is missing (a non-Debian machine). → ARCH comes out
  empty, and `snap` refuses it, naming the architectures and `ARCH=`.
- **[Risk]** The help regex misses a target written differently. → The
  unit test fails when a `.PHONY` target has no `## ` line.
