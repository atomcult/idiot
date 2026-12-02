## Context

- `pkg_resolve` (`share/pkg.sh`) runs `idiot-helper pkg-resolve` with
  the current index (`pkg_index`: the merged index when its key is
  current, else the release index). Its plan has a `want` line per
  package (index columns 2–13, then `asked|dep`, `fetch|keep`) and a
  `drop` line per removal. It also creates `state/installed` and deletes
  `local.idx`, so doctor can't call it as it is.
- `pkg-merge` concatenates the release index, then each pocket's lists
  in `PKG_POCKETS` order (`updates security`), and `distinct` keeps the
  first record of each name and version.
- `cmd/doctor` `check_packages` is a host section and reads the cache.

## Goals / Non-Goals

**Goals:**
- One computation of "what upgrade would change", shared by `outdated`,
  doctor and `--dry-run`.

**Non-Goals:**
- Notifying the user in the shell prompt, or on a timer.
- `outdated` refreshing. `idiot pkg refresh && idiot pkg outdated` does
  that, and the read-only form is what doctor needs.

## Decisions

**`pkg_outdated` joins the upgrade plan with the installed state.**
It runs the helper's `pkg-resolve --upgrade` directly with `pkg_index`
and `state/installed`, writing nothing.
- It prints, for each `want` line whose name is installed at another
  version: the name, the old version, the new version and where it comes
  from (`src:<name>` becomes the source's name).
- It prints the number of new packages (`want`, not installed) and of
  `drop` lines as a trailer that `outdated` reads and doesn't print.
- `cmd/pkg/outdated` prints the rows and says the counts on stderr.
- Doctor counts the rows.
- `upgrade --dry-run` runs the normal upgrade path up to the plan, then
  prints it instead of calling `pkg_apply`. Under an earlier series that
  is `_series_plan`'s plan.

The alternative was a new `pkg-outdated` subcommand in the helper. The
plan already carries every field needed, and a join is a few lines of
awk.

**`--dry-run` says it on stderr; `outdated` is the stdout form.**
The dry run is a preview of upgrade's own messages ("Installing N
package(s)…" as "Would install…"). Scripts that want data use
`outdated`. This keeps one machine-readable format.

**Security wins a tie in `pkg-merge`.**
When a name and version occur in more than one pocket, `merge` keeps the
`security` record. The file is the same: Ubuntu copies the binary, and
the SHA256 matches. The other fields are identical. `fresh()` already
applies this rule for `inspect snap`.

**`outdated` takes no lock.**
It only reads the merged index (replaced by rename) and
`state/installed` (replaced by rename). A concurrent upgrade gives it
either the before or the after.

**`files` and `owner` run confined.**
They read `state/files/<pkg>` and the launchers in `bin/`, and use no
tool beyond sh, so they carry no host line.
- `owner <name>` with no `/` reads the launcher's header comment ("# vim
  from vim, installed with idiot pkg"), which `pkg_launchers` writes.
- `owner <path>` strips the prefix's `root/` and does `grep -Fx` over
  `state/files/*`.

**Doctor's interrupted-change line** tests for `${IDIOT_PKG_DIR}/stage/
commit`, which `pkg-resolver-fixes` introduces.

## Risks / Trade-offs

- **Doctor gets slower:** one resolve of the merged index, about 0.3 s
  on amd64 with tmux installed.
  → Acceptable for a diagnostic. It is skipped when nothing is installed.
- **A stale merged key falls back to the release index,** which hides
  updates.
  → `outdated` says when the `-security` index was verified. Doctor's
  7-day line already covers an old one.
