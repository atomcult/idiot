# Proposal

## Why

There is no way to see what `idiot pkg upgrade` would do without doing
it, or whether any of it is a security fix:
- `pkg upgrade` refreshes, resolves and installs in one go.
- Doctor warns only when the security index is more than 7 days old, not
  when fixes are waiting in the index it already has.

The pieces exist:
- the installed state records each package's pocket;
- `pkg-fresh` already compares versions per pocket for `inspect snap`;
- the resolver's upgrade plan is exactly the list wanted.

One thing gets in the way. The merged index keeps the first record of
each name and version, and `-updates` is merged before `-security`. So a
security fix, which Ubuntu publishes in both pockets, is recorded as
`updates`. On the device this was checked on, `libevent-core-2.1-7t64
2.1.12-stable-10ubuntu0.2` is in both pockets and the merged index says
`updates`.

Finding which installed package a file in the prefix came from also
means reading `state/files/` by hand.

## What Changes

- **`idiot pkg outdated`** prints to stdout one line per installed
  package that `pkg upgrade` would change, tab-separated:
  - the name;
  - the installed version;
  - the new version;
  - where the new version comes from: `security`, `updates`, `release`,
    or the source's name.

  It reads the last verified indexes: offline, no lock, no refresh. On
  stderr it says when those were fetched, how many of the updates are
  security fixes, and how many packages the upgrade would also add or
  remove. It prints nothing to stdout when everything is current, and
  exits 0 either way. Under packages from an earlier series, it says
  `pkg upgrade` reinstalls them all, and prints nothing.
- **`idiot pkg upgrade --dry-run`** refreshes as `upgrade` does, then
  says on stderr what it would install, upgrade (old → new, marking
  security fixes) and remove, with the download size. It changes no
  packages.
- **Security fixes are recorded as such.** When the same version is in
  `-updates` and `-security`, the merged index records `security`. That
  also changes the pocket `pkg show` prints on stdout for such a version
  (`security` instead of `updates`).
- **Doctor's packages section** gains:
  - `! N updates waiting (M security)`, with `idiot pkg upgrade`, from the
    last verified indexes, offline;
  - `!` for an interrupted change waiting to be finished, naming any
    `idiot pkg` command that finishes it (from `pkg-resolver-fixes`).
- **`idiot pkg files <package>`** prints to stdout the paths (under the
  prefix) of the files an installed package put there.
  **`idiot pkg owner <file | command>`** prints the package a file in the
  prefix, or a pkg command, came from. Both read only idiot's state, so
  they run confined.

stdout changes:
- `pkg outdated`, `pkg files` and `pkg owner` are new data on stdout;
- `pkg show`'s pocket says `security` for a security fix.

Nothing changes in the eval file. There are no new runtime dependencies.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `pkg`:
  - "Upgrading and refreshing" gains `--dry-run` and the security pocket.
  - "Where pkg runs" places `outdated` (host) and `files` and `owner`
    (confined).
  - New requirements: "Pending updates" (`pkg outdated`) and "A package's
    files" (`pkg files`, `pkg owner`).
- `doctor`: "Package checks" gains the waiting updates and the waiting
  interrupted change.

## Impact

- `tools/idiot-helper/src/pkg.rs`: `merge` prefers `security` for a
  version in both pockets, with a unit test.
- `share/pkg.sh`: `pkg_outdated` (resolver plan joined with
  `state/installed`), used by `cmd/pkg/outdated` and `cmd/doctor`. It
  runs the helper directly, without `pkg_resolve`'s writes.
- New `cmd/pkg/outdated`, `cmd/pkg/files` and `cmd/pkg/owner`; and
  `cmd/pkg/help`.
- `cmd/pkg/upgrade`: `--dry-run`.
- `cmd/doctor` `check_packages`: the two new lines.
- `tests/bare-host.d/pkg`: outdated after installing an older version,
  `--dry-run` changing nothing, doctor's line, files and owner.
- README, `skills/using-idiot/references/commands.md`.
- The interrupted-change line in doctor needs `pkg-resolver-fixes`' stage
  marker: apply that change first.
