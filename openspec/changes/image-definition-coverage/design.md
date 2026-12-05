# Design

## Context

See proposal.md for why. What shapes the approach:

- `idiot-helper definition write` parses the base with yaml-rust2 into a
  tree, applies records by path and emits the tree. yaml-rust2 follows
  YAML 1.2: `0755` is the decimal 755 and `yes` is a string. ubuntu-image
  decodes with `gopkg.in/yaml.v2`, which follows YAML 1.1: `0755` is octal
  and `yes` is a boolean. That difference is where a rewrite changes values.
- Records are typed by `typed()` on the last path segment only, so
  `dump`, `fsck-order`, `permissions` and `vcs` fall through as strings.
- What `--set` accepts is a regex in sh (`imagedef_is_scalar`); what the
  sheet shows is `key_info` and `PARTS` in the helper; what is checked is
  `problems()`. Three lists of keys, none complete.
- The audit's matrix (per key: `--set`, option, sheet, kept, checked) is
  the starting inventory; its upstream is a checkout from November 2024.

## Goals / Non-Goals

**Goals:**
- One description of the schema that the writer, the checker, `--set` and
  the sheet all read.
- A rewrite that never changes what ubuntu-image would read.
- Every key reachable from the command line and from a sheet row.

**Non-Goals:**
- Keeping comments, anchors or key order of a base definition.
- A dedicated command-line option per key: `--set` is the general form.
- Checking what only a build can know (that a PPA exists, a seed resolves).
- Running ubuntu-image as the checker.

## Decisions

**One schema table, in the helper.** A static table in
`definition.rs`: path pattern (`customization.fstab.[].dump`), type
(`Str`, `Int`, `Mode`, `Bool`, `Words`, `Entries`, `Doc`), whether it is
required, its fixed values, whether it is secret, and a one-line
description (the sheet's `describe()` moves here). `definition write`,
`definition check` and the sheet read it; sh asks the helper
(`definition key <path>` prints the type or fails) instead of keeping
`imagedef_is_scalar`'s regex. Alternative: keep the regex and the Rust
lists in step by hand — that is how they drifted apart.

**Read scalars as ubuntu-image would.** For a key whose type is `Bool`,
`Mode` or `Int`, and for `id` strings, the value is taken from the
scalar's source text, not from yaml-rust2's guess: the loader keeps each
plain scalar's text (yaml-rust2's event parser gives it) and the schema's
type decides what it means — `yes/no/on/off/true/false` in any case for a
`Bool`; a leading `0` or `0o` as octal for a `Mode`. Writing normalises:
booleans as `true`/`false`, a mode as a four-digit `0755` (what yaml.v2
reads as octal and what ubuntu-image's own test data uses), strings
quoted when they would read as another type. Alternative: carry the
source text verbatim for untouched scalars — smaller, but leaves `--set`
and the sheet unable to write a mode correctly, so the typed path is
needed anyway.

**A mode is shown and typed in octal.** `--set …permissions=755` and
`0755` both mean rwxr-xr-x; anything that isn't one to four octal digits
is refused. Nobody means decimal 755.

**Entries are edited in place, not in a pane of their own.** A list's
head row shows its count; each entry is a row (its naming field and a
summary); Enter on an entry unfolds its fields as indented rows under it,
edited like any other key, and Enter or Esc on the entry folds them. This
reuses the row, menu and input code already there. Alternative: a modal
form per entry — a second focus model and more new drawing code. If the
draft sheet's change (`assertion-header-coverage`) lands first, the
folding lives in `ui/sheet.rs` and both use it.

**Documents open the editor on one value.** cloud-init's three keys hold
YAML or text of many lines; a row can't edit that. Enter writes the value
to a temp file, runs the editor, reads it back. This is the one place the
sheet still uses `$EDITOR`, and it is scoped to the value. `--set
key=@file` is the command-line form; a tab or line break in a plain
`--set` value stays refused.

**Sections.** Root filesystem gains `archive`, `flavor`,
`sources-list-deb822` and (seed) `vcs`. A new Customization section holds
`components`, `pocket`, installer `preseeds` and `layers` (words),
cloud-init's three documents, then the lists: snaps, packages, PPAs,
fstab, and the six manual lists. Artifacts stay last. Empty lists show as
one head row each, so a new definition's sheet grows by about a dozen
rows, not by every field.

**`--from` records only what was asked.** `imagedef_define_records` emits
name-derived artifact names and `display-name` only when a name was given
or the base's values still equal what the base's name derives; the sheet
is told which paths were given (`--given`, as now) and no longer marks
the base's artifact names as user-set. A board's kernel is proposed only
when `--board` or `--gadget` was given or the user picks a board.

**Checks follow classic.go.** Each rule added cites the upstream line it
mirrors in a comment. Where idiot is stricter than upstream today
(`gadget.url` for a prebuilt gadget) the upstream rule wins after reading
`classic.go` at current `main`.

**The schema is pinned to an upstream commit.** The table's header
comment names the ubuntu-image commit it was read from. The task that
builds it reads `image_definition.go` at current `main` (public GitHub,
no credentials) and settles `manifest-v2` and `seed.pocket`.

## Risks / Trade-offs

- [A hand-written scalar loader reads something differently from yaml.v2]
  → a table-driven test of pairs (source text, type, expected meaning)
  taken from yaml.v2's documented YAML 1.1 forms; ubuntu-image's own
  `testdata/image_definitions/*.yaml` are round-tripped in a unit test and
  compared key by key.
- [The sheet becomes long] → empty lists are one row; folded entries are
  one row; PgUp/PgDn and `g`/`G` already move by section.
- [Upstream adds keys] → an unknown key is carried and warned about, never
  dropped; the pinned commit says how old the table is.
- [The helper grows] → measured against the 2,087,960 bytes recorded in
  `image-definition-writer`; recorded here.

## Open Questions

- Whether `idiot doctor` should say how old the pinned schema is. It
  changes no spec here and can follow.

## Findings while building

**Upstream at `main` (task 1.1, 2026-12-05):** ubuntu-image commit
`06f1c3d`. `artifacts.manifest-v2` exists. `rootfs.seed.pocket` does not
and never did: dropped from what `--set` takes. `artifacts.iso` (and its
`xorriso-command`) has been removed from the schema since the 2024
checkout the audit used; idiot keeps reading and writing it, and
`image check` warns that current ubuntu-image no longer builds it.
`gadget.url` is required only when the type isn't `prebuilt`
(classic.go validateGadget): idiot's stricter rule is gone. A pocket is
accepted capitalised too.

**Values are kept verbatim, not normalised.** The decision above said a
kept value would be rewritten in a normal form. Built instead: the loader
keeps the text of a plain scalar YAML 1.1 reads differently from YAML 1.2
(a number with a leading zero or `+`, the truth words) and writes it back
as it was, for every key, known or not. A value that is *set* (`--set`,
the sheet) is typed by the schema and written in the normal form
(`true`/`false`, `0750`). This is smaller and also keeps unknown keys
right.

**`--from` and the display name.** "Unless it was the base's name" is
compared without case: `Kiosk` was `kiosk`'s name.

**Commits.** Groups 1 to 3 touch the same functions (the schema drives
typing and checking at once), so they landed as one commit.

**An entry is added with its first required key (groups 4 and 5).** The
tree can't hold an empty entry (a removal takes what it leaves empty with
it, and a new entry starts at its first value), so `a` on fstab or one of
manual's lists asks for the entry's first required key (`label`, `path`,
`source`, `name`) and nothing typed adds nothing. The entry then opens
unfolded and the other required keys are errors until set. "A required
field left empty" is reached by emptying one: the entry stays, marked,
and `w` is refused; emptying its last value removes the entry.

**Enter on an entry.** An entry with several keys unfolds on Enter (`→`
too; `←` folds); its row shows its first two values. An entry with one
key (a package, an `execute` or `touch-file` path, a manifest) is edited
where it is. A snap's channel menu moved from the snap's row to its
`channel` row, one Enter and two rows further than before.

**Secrets.** Typed as a dot per character, starting empty (the value it
has is never put in the input); Enter with nothing typed keeps what was
there, `d` removes it.

**Documents.** The editor's file is `sheet-edit-<key>.yaml` in the work
directory, mode 0600, removed afterwards; the row says how many lines the
document has and never draws them (user-data can hold a password).

**The sheet is long.** About 50 rows before any entry: every key and ten
lists, shown when empty as the spec asks. It scrolls; nothing is hidden.

**No kernel on a board's behalf.** `settle` treats a missing kernel beside
a board's gadget as the user's choice, when the sheet opens and after the
editor.

**Integration.** `openspec validate --all` passes; `make snap` (amd64)
passes with its component check; `make bare-host` on `local:` passes, 842
checks and none failed, among them the new one that adds an fstab entry in
the sheet under a pty and reads the written file. The helper in the snap
is 2,144,801 bytes against 2,087,960 before: 56,841 more (2.7%), the
schema table and the rows for entries. 6.2 waits for Lauren.
