# Design

## Context

- `require` (share/common.sh) returns early on `command -v "$1"`, which
  also succeeds for functions, builtins and aliases. `tool_path`
  already insists on a path (`case … in /*)`). The only idiot function
  named like a tool is `git()`, but `require` also turns a bundled tool
  into a function of its name, so a second `require` of the same tool
  would hit the same early return (harmlessly: the function runs the
  bundled copy).
- `snap_instance` gives the instance on both sides of the snap
  (`SNAP_INSTANCE_NAME` confined, `IDIOT_SNAP`'s path on the host);
  `snap_root` is empty for a source install. `clean` is a host command.
- The eval-file directory is `${XDG_RUNTIME_DIR:-/run/user/<uid>}/snap.<instance>`
  under the snap and `${XDG_RUNTIME_DIR:-${TMPDIR:-/tmp}}` from source
  (cmd/init; doctor's `check_data` repeats it).
- The helpers' `--version` prints `CARGO_PKG_VERSION`. The snap builds
  them in their own `helpers` part, whose pulled copy has no `.git`; the
  `idiot` part computes the version from `CRAFT_PROJECT_DIR` and passes
  `VERSION` to `make install-sh`.

## Goals / Non-Goals

**Goals:**
- `require`'s answer matches what would actually run.
- doctor notices the mismatches users hit (stale helpers, a drifted
  table) without new network or state.

**Non-Goals:**
- A protocol between the shell and the helpers. A version match is
  enough to catch a stale build.
- Cleaning old per-revision snap directories (doctor's old-layout
  warning). They can hold credentials the user still needs; doctor's
  copy-then-delete hint stays.

## Decisions

**`require` checks for a path, like `tool_path`.** `command -v` output
that doesn't start with `/` falls through to `tool_path`, which finds
the bundled copy or fails with the hint. The alternative, `unset -f`
before the lookup (doctor's workaround), would drop `git()`'s dimming in
the calling command.

**The version comes from `IDIOT_VERSION` at compile time.** Each helper
prints `option_env!("IDIOT_VERSION").unwrap_or("unknown")`. Cargo
rebuilds when a variable read that way changes, so no build.rs is
needed. The Makefile's `helper` target passes `IDIOT_VERSION=$(VERSION)`
(the same `git describe` it writes to `share/version`). The snap's
`helpers` part computes it the way the `idiot` part does (`git -C
"${CRAFT_PROJECT_DIR}" describe …`) in an `override-build` that ends
with `craftctl default`. Alternatives:
- a build.rs running git: the snap part has no `.git`, and it re-runs
  only when told which files to watch;
- a protocol number bumped by hand: easy to forget, and it wouldn't
  catch a stale build of an unchanged protocol.

**doctor compares only when both sides know a version.** It skips the
comparison (keeping today's `✓`) when `share/version` is missing (a
checkout run directly, `dev`) or the helper says `unknown`. A mismatch
is `!`, not `✗`: an older helper usually still works. The hint is
`make install` for a source install; in the snap both come from one build, so a mismatch there means the snap was built wrongly.

**`idiot clean` with no word covers all five.** Everything it removes
is regenerated on demand: eval files are made per command, and the
completion cache refills from the next store command. Keeping "all"
meaning all is simpler than a second list.

**The tool-table test reads `cmd/`, not `share/`.** For each `cmd/` file
it takes the literal tool names in `require`, `tool` and `tool_path`
calls (comments skipped), derives the command from the path
(`cmd/inspect/state` → `inspect state`), and expects a table row whose
command starts with that and whose tool matches. fzf (shipped in the
snap itself) and idiot pkg's tools (gpgv, dpkg-deb, patchelf: the
Package checks' business) are exempt by name in the test. It extracts
the table from `cmd/doctor`'s `_tool_table` heredoc with sed, with
`${_tt_qemu}` matched as `qemu-system-*`. It lives in `tests/unit/` if
the `fast-tests` change has landed (group 1 there); otherwise it is a
bare-host check, moved later.

## Risks / Trade-offs

- [`make install-sh` alone after a new commit makes doctor warn] That is
  the stale case it is meant to catch; the hint is `make install`.
- [A dirty tree] `--dirty` marks both sides the same way, so edits to
  Rust without a rebuild aren't caught. Accepted.
- [`clean eval` and a running command] Only files older than a day are
  removed; a live command's eval file is minutes old.
