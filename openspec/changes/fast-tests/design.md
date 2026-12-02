# Design

## Context

`make check` runs shfmt and shellcheck on a fixed file list, then
`cargo fmt --check` and `cargo clippy --workspace --all-targets`. The
pre-commit hook is one line, `make check`. clippy already compiles the
workspace, test targets included, but in the check profile: `cargo
test` would link and run a second set of binaries.

The sh code under test reads its state from `IDIOT_DATA_HOME`,
`IDIOT_CACHE_DIR` and, for eval files, `XDG_RUNTIME_DIR`, and the
dispatcher counts every command in the data directory. A test that sets
those, and `HOME`, to a temporary directory touches nothing of the
user's.

## Goals / Non-Goals

**Goals:**
- A test command that runs in seconds on a developer machine with no
  snap, LXD or network.
- Checks for the parts every command goes through: dispatch, quoting,
  the wrappers, the install.

**Non-Goals:**
- Replacing bare-host. Anything that needs the snap, components or
  confinement stays there.
- A test framework. The runner is a plain sh loop with `ok`/`fail`
  lines, like `tests/bare-host.d/lib`.

## Decisions

**A sh runner in `tests/unit/`, one file per area.** `tests/unit/run`
sources each `tests/unit/*.sh` in a fresh temporary directory, counts
`FAIL` lines and exits non-zero if any. It prints `skip` lines for
shells that aren't installed. The files are POSIX sh, except where a
check is about bash, zsh or fish, where it runs that shell as a child.
The alternative, bats, is a new dependency for a handful of checks.

**The pre-commit hook runs `make check test-sh`, not `cargo test`.**
The sh tests take seconds. `cargo test` adds a full link of the test
binaries on the first run after a Rust change, which is slow for a hook
that already runs clippy. `make test` runs both, and CI (if kept) runs
`make test`. The alternative, `cargo test` in `make check`, makes every
commit, docs included, pay for it.

**`openspec validate --all` runs in `make check` only when `openspec`
is installed.** It is an npm tool that isn't needed to build or run
idiot. Without it, `make check` prints a skip line and still passes.

**The wrap fragments are checked as sh.** `snap/local/wrap/*` are
pasted into generated wrappers by `snap/local/component-build` and have
no shebang. `shellcheck -s sh` reports SC2154 for `here` and `comp`,
which the template sets: each file gets `# shellcheck shell=sh` and a
disable for SC2154 naming those variables. shfmt checks them with
`-ln posix`.

**CI is a separate, optional group.** One workflow on `ubuntu-latest`:
install shellcheck, shfmt, zsh, fish and Rust 1.91.1 (the snap's
pinned channel), optionally openspec, then `make check test`. It lands
last, in its own commit, so the user can drop it.

## Risks / Trade-offs

- [Known failure: fish and backslashes] `shell_quote` writes POSIX
  single quotes, and `emit_export` uses it for fish too. In fish, `\\`
  and `\'` are escapes inside single quotes, so `a\\b` comes back as
  `a\b` and a value ending in `\` doesn't parse. The round-trip test
  finds this. Fixing it changes what the eval file holds under fish,
  which is the shell-integration capability's behaviour and is the
  pending `shell-integration-fixes` change's job. Until that lands, the
  test marks those values as a known failure (a `known` line, not
  `FAIL`) naming that change, and it removes the mark.
- [Hook time] The hook gets a few seconds slower. → `test-sh` stays
  under ten seconds; a check that needs longer belongs in bare-host.
- [`make install-sh` in a test] It writes under the temporary prefix
  only, and the test passes `PREFIX`, `DATA_HOME` and `CACHE_HOME`.
