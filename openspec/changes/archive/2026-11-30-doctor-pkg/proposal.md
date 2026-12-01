# Proposal

## Why

`idiot doctor` predates `idiot pkg`. It doesn't check the `idiot-fetch`
helper pkg downloads with, and says nothing about the pkg prefix. Several
things there go wrong quietly, and doctor is where people look:
- packages left installed for an earlier series after the core26 refresh;
- a base refresh since the last resolve;
- a launcher pointing at a file that's gone;
- a command whose libraries no longer resolve inside the prefix and the
  base;
- a source with no verified index;
- update indexes that haven't been refreshed in weeks, which means missed
  security updates.

## What Changes

- **Install section:** `✗` when the `idiot-fetch` helper is missing or
  doesn't run, naming the pkg commands that need it.
- **A new "Packages" section**, under the snap and only when idiot pkg has
  installed something or has a source:
  - **The summary:** how many packages are installed, from Ubuntu and from
    each source, `✓`.
  - **An earlier series:** `!` when packages were installed for an
    earlier series (noble), with `idiot pkg upgrade`.
  - **The base changed:** `!` when the base's revision has changed since
    the last resolve, with `idiot pkg upgrade`.
  - **A broken command:** `✗` when a command's launcher points at a
    missing file, or one of its libraries isn't found. The line names the
    command and suggests `idiot pkg upgrade` or reinstalling its package.
  - **A library from elsewhere:** `!` when a command's library resolves
    from outside the prefix and the base, naming the command and the
    library.
  - **A source without an index:** `!` for each source with no verified
    index, with `idiot pkg refresh`.
  - **Old update indexes:** `!` when the last verified `-security` index
    is more than 7 days old, with `idiot pkg upgrade`.
- **It stays the same as the rest of doctor:** offline and read-only, it
  writes nothing to stdout, and it's skipped like the other host-side
  sections when doctor runs confined.

stdout and the eval file: unchanged.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `doctor`:
  - "Shell integration and install checks" gains the idiot-fetch helper;
  - "Doctor report" lists the packages section;
  - new: "Package checks".

## Impact

- `cmd/doctor`: the idiot-fetch line in `check_install`, and a
  `check_packages` section after `check_data` (skipped confined).
- `share/pkg.sh`: reused read-only (`pkg_installed_series`, `pkg_suite`,
  `pkg_src_names`, `pkg_src_get`, state paths).
- Tests: `tests/bare-host.d/doctor` gains pkg cases; `tests/bare-host.d/pkg`
  checks doctor's pkg lines after the source tests.
- Docs: README's doctor example, the using-idiot skill.
- No new dependencies.
