# Proposal

## Why

Nothing runs idiot's tests before a commit:
- `make check` and the pre-commit hook (`.githooks/pre-commit`, which
  runs `make check`) run shfmt, shellcheck, `cargo fmt --check` and
  clippy. `cargo test` never runs, though the workspace has unit tests
  in all four crates (idiot-store, idiot-helper, idiot-fetch, idiot-ui).
- The README's Development section says
  `cargo test --manifest-path tools/idiot-store/Cargo.toml`, which
  covers idiot-store only.
- Every shell test is in `tests/bare-host.d/` and needs a built snap and
  an LXD container. The parts any change can break (the dispatcher's
  alias rewrite, `shell_quote`, the `idiot init` wrappers, the source
  install) have no test that runs in seconds.

`make check` also leaves out files it could check cheaply:
`.githooks/*`, `snap/local/wrap/*` (sourced fragments with no shebang)
and `openspec validate --all` (about two seconds).

## What Changes

- **`make test`**: runs `cargo test --workspace --locked` on tools/, then
  a new sh test runner, `tests/unit/run`. The runner needs no snap, no
  LXD, no network and no credentials, and works in a temporary `HOME`,
  data, cache and runtime directory. Its first checks:
  - the dispatcher's alias rewrite: each line of `IDIOT_ALIASES` gives
    the note on stderr and the new command's help;
  - `shell_quote` round-trips awkward values (quotes, backslashes,
    newlines, `$`, a trailing backslash) through `sh`, and through bash,
    zsh and fish when they are installed (skipped otherwise);
  - `idiot init bash|zsh|fish` loaded into that shell: `idiot arch set
    arm64` exports `UBUNTU_STORE_ARCH`, `idiot arch unset` removes it,
    and the eval file is gone afterwards;
  - the source install: `make install-sh PREFIX=<tmp>` gives a launcher
    whose `idiot version --short` is `git describe --tags --always
    --dirty`, and `make uninstall` removes it.
- **`make test-sh`** runs the sh runner alone. The pre-commit hook runs
  `make check test-sh`; `cargo test` stays out of the hook (see
  design.md).
- **`make check` also checks** `.githooks/*` and `snap/local/wrap/*`
  (shfmt and shellcheck), and runs `openspec validate --all` when
  `openspec` is installed, saying it skipped otherwise.
- **README and CLAUDE.md**: the Development section and the Commands
  block list `make test` and `make test-sh` in place of the idiot-store
  `cargo test` line.
- **Optional, last group: GitHub Actions.** `.github/workflows/check.yml`
  runs `make check` and `make test` on pushes and pull requests to
  `main` at github.com/atomcult/idiot. It is its own group and commit,
  so it can be dropped without touching the rest.

Nothing changes on stdout or in the eval file of any command. No new
runtime dependencies; the snap stages nothing new. The tests need bash
(already used by `tests/`); zsh and fish are optional.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

(none: development tooling only, no command behaviour changes;
`skip_specs: true`)

## Impact

- `Makefile`: `test`, `test-sh` and `test-rust` targets; `check` gains
  the hook and wrap files and `openspec validate --all`.
- `.githooks/pre-commit`: `make check test-sh`.
- New `tests/unit/run` and `tests/unit/*.sh` checks.
- `snap/local/wrap/*`: a `# shellcheck shell=sh` line and a directive
  for the variables the wrapper template sets, if shellcheck needs them.
- README (Development), CLAUDE.md (Commands).
- Optional: `.github/workflows/check.yml`.
- The fish round-trip is expected to expose a quoting bug (see
  design.md, Risks): `shell_quote`'s POSIX quoting misreads a backslash
  in fish.
