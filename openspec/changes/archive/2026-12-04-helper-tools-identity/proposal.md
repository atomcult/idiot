# Proposal

## Why

idiot's helpers (idiot-store, idiot-helper, idiot-fetch) compile
`git describe` into their `--version`, and `idiot doctor` warns when that
differs from the install's `share/version`. The check is meant to catch
helpers left behind by a shell-only install (`make install-sh`).

The snap breaks it the other way. snapcraft reuses the helpers part until
something under `tools/` changes, so a pack made after commits elsewhere
ships helpers stamped with an older commit. `make bare-host` failed four
checks on exactly that (the helpers said `v0.12.0-80-gaee6e08-dirty`, idiot
`v0.12.0-83-g4d1d1ab`), and a user's `idiot doctor` would say "reinstall the
snap" for helpers that are in fact current.

The helpers can't be stale unless `tools/` changed, so `tools/` is what
their identity should be.

## What Changes

- **A `tools/` identity:** the helpers are built with the identity of the
  `tools/` tree they were compiled from, in place of `git describe`.
  - It's git's tree hash of `tools/` (12 hex digits), with `-dirty` when
    `tools/` has uncommitted or untracked changes, and `unknown` outside a
    git checkout.
  - One script, `snap/local/tools-id`, computes it for every caller:
    `make helper`, `make install-sh`, and the snap's helpers and idiot
    parts.
- **The install records it:** `make install-sh` writes the identity to
  `share/tools-id` beside `share/version`. The snap's idiot part passes it
  in, as it already passes `VERSION`.
- **`--version`:** each helper prints `<name> <idiot version> tools <id>`.
  The idiot version is read at runtime from the install's `share/version`
  (`dev` for a build that isn't installed), so it always matches what
  `idiot version` says.
- **`idiot doctor`:** compares each helper's `tools` identity with
  `share/tools-id`, instead of comparing versions.
  - A mismatch is still `!`, saying the helper was built from other
    `tools/` sources and suggesting `make install` (source) or reinstalling
    the snap.
  - Either side being `unknown` or missing still gives only `✓` with no
    comparison, as before.
- **Tests:** `tests/unit/helper-version.sh` and bare-host's `data` check
  compare identities.

**BREAKING (output format):** helpers' `--version` changes from
`<name> <version>` to `<name> <version> tools <id>`. Only doctor, the tests
and people read it. Nothing changes in what idiot commands write to stdout
or queue in the eval file. No new runtime dependency: building still needs
git, as before.

## Capabilities

### New Capabilities

### Modified Capabilities
- `doctor`: the "Helper versions" requirement compares the helpers' `tools/`
  identity with the install's, instead of their compiled-in `git describe`,
  and defines the new `--version` format.

## Impact

- `snap/local/tools-id` (new), `Makefile` (`helper`, `install-sh`, the
  identity variable), `snap/snapcraft.yaml` (the helpers and idiot parts).
- `tools/idiot-store`, `tools/idiot-helper`, `tools/idiot-fetch`: the
  `--version` output, plus a small shared function that reads
  `share/version` beside the binary.
- `cmd/doctor` (`_helper_version`), `tests/unit/helper-version.sh`,
  `tests/bare-host.d/data`.
- Docs: CLAUDE.md (state paths: `share/tools-id`).
