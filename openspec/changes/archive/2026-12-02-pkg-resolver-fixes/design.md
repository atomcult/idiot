## Context

`resolve` in `tools/idiot-helper/src/pkg.rs` walks a stack of relation
groups, depth first:
- In `Install` mode the roots are the installed asked-for packages, then
  the named ones.
- `keep_ok` keeps an installed version of any package not named.
- The first record chosen for a name is final. A later relation that it
  doesn't satisfy is an error: "conflicting versions".

For each alternative in a group, the loop tries, in order:
1. the base;
2. a source's vanished package;
3. the kept installed version;
4. `Universe::pick`;
5. a provider.

It stops at the first alternative that gives anything. `pick` returns a
version the base rules out when no other exists.

The plan's `fetch` column is `installed version != chosen version`.

`pkg_apply` (`share/pkg.sh`) works in five steps:
1. download into the cache's `debs/`;
2. unpack into the cache's `stage/`;
3. move each file into `root/`;
4. write `state/`;
5. delete files no package owns.

It returns 3 before step 1 when the plan fetches and drops nothing, and
`pkg_unlock` (the EXIT/INT/TERM trap) deletes the stage.

## Goals / Non-Goals

**Goals:**
- The resolver's existing tests keep passing unchanged. Every fix comes
  with a unit test that fails before it.
- A change interrupted at any point is either not visible, or finished
  by the next pkg command.

**Non-Goals:**
- A real solver (backtracking over every package's versions). The
  restart below handles the one case found: a kept dependency.
- Honouring Conflicts, Breaks or Replaces, which would need them in the
  index (`pkg-strip` drops them) and a removal policy.

## Decisions

**Restart with the dependency unkept.**
When a relation isn't satisfied by `chosen[name]`, and that record was
kept (installed, not fetched, `keep_ok` true), `resolve` adds the name
to a `lift` set and starts again from the roots. `keep_ok` is false for
names in `lift`, so the name gets its newest version that satisfies the
relation (`pick`). An unversioned or `>=` relation from the installed
packages then accepts it.
- Each restart adds a name, so there are at most as many restarts as
  installed packages.
- A conflict on a name already lifted, or one that wasn't kept, stays an
  error. Its message names both relations: the one that chose the
  record (tracked with each `chosen` entry) and the new one.

The alternative was to order the named roots first. That fixes the
unversioned case but not an installed package that pins an older
version, and it changes what other tests produce.

**Two passes over alternatives.**
The first pass accepts only a pick the base doesn't rule out: a kept
installed version, `pick`'s good result, or a good provider. The second
pass is today's loop, which gives the "base too old" error. `pick`
returns whether its result is good, so it isn't computed twice.

**Fetch when the file differs.**
`fetch` becomes `version differs || sha256 differs`. For Ubuntu and
sources a version has one file, so nothing changes for them. For a local
`.deb`, a rebuilt file at the same version is fetched (copied). The
installed record's SHA256 is in `state/installed` already (the index
line).

**Mark-only plans are applied.**
`pkg_apply` compares the plan's `want` lines (name, version, asked)
with `state/installed`. When only the marks differ it writes
`installed.new` and renames it, then rebuilds the launchers, as now.
- It returns 3 only when nothing differs at all.
- 4 means "only marks changed", so `install` can say "kept as asked
  for".

**"Needed by" from the resolver.**
Each `chosen` entry records the package whose relation chose it (none
for a root). In `Remove` mode, for each named package still in `want`:
- one the user asked for: a note, "<name> is needed by <parent>; kept as
  a dependency";
- one that was only a dependency: an error naming the parent, so
  nothing is removed.

`cmd/pkg/remove` prints the notes (`pkg_resolve` already shows them) and
treats 3 and 4 as success.

**Finishing an interrupted change: a committed stage.**
- The stage moves to `${IDIOT_PKG_DIR}/stage`, on the same filesystem
  as `root/`, where `idiot clean pkg` doesn't reach.
- After step 2, `pkg_apply` writes the new `installed`, the
  `files/<pkg>` and `alt/<pkg>` lists, the list of every file the
  changed packages owned before, and the names to drop into
  `stage/state/`. Then it creates `stage/commit` (written, then renamed).
- Steps 3 to 5 become `pkg_finish`. It moves each listed file whose
  stage copy still exists (so moving twice is harmless), renames the
  staged state into place, deletes what nothing owns, rebuilds the
  launchers and removes the stage.
- Before `commit` exists, INT and TERM delete the stage as now. After,
  `pkg_apply` sets `trap '' INT TERM` until `pkg_finish` returns: the
  move is local renames, seconds at most.
- `pkg_unlock` leaves a stage that has `commit`.
- `pkg_lock` calls `pkg_finish` when `stage/commit` exists, saying
  "Finishing an interrupted idiot pkg change", before the command does
  anything else. A stage without `commit` is deleted there.

A journal of individual renames was the alternative. The committed stage
is that journal already: the remaining files are what's left in it.
Rewriting the spec to drop the promise was the other option. It was
rejected because the fix is small, pure sh, and needs no new state
format beyond the stage.

**Overlap warning in step 2.**
After the stage lists are made, `pkg_apply` checks each against the
`state/files/` of installed packages that aren't being replaced or
dropped, using `comm` on sorted lists. For a shared path whose root
copy differs from the staged one (`cmp -s`), it says so. The move
overwrites, as now. Identical files (common for data two packages
from one source both ship) pass silently.

## Risks / Trade-offs

- **A restart loop costs time on large plans.**
  → Each restart re-walks the roots, and a plan is a few hundred
  packages at most. Restarts happen only on a conflict.
- **SIGKILL or power loss during step 3 still leaves a half-moved
  package until the next pkg command.** `idiot run` uses it in between.
  → The spec states that. Doctor can report a waiting change, which the
  `pkg-outdated` change proposes.
- **Moving the stage changes where a half-unpacked package's space is
  used** (the data directory instead of the cache).
  → It is deleted on any failure before `commit`, as now.
- **A local `.deb` copied and checked again on every install,** even
  when unchanged.
  → Only when its SHA256 differs. The same file gives "already
  installed".
