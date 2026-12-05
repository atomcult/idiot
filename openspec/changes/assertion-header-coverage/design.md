# Design

## Context

See proposal.md for why. What shapes the approach:

- A draft is records: `h` (string header), `l` (list of strings), `x`
  (raw JSON for anything else), with `f`/`x` for a snap's fields. Raw
  values are kept faithfully but nothing can edit them except `$EDITOR`.
- The sheet's rows are a per-type `template` plus whatever other headers
  the draft holds. Its keys are Enter, `a` (a snap), `d`, `p`, `e`, `w`,
  `s`: there is no way to add a header.
- sh owns the flow (`share/assertion.sh`): defaults, store lookups, the
  model's essentials, the system-user's format. Several of those run only
  before the sheet opens, or assume a new assertion.
- snapd's own rules are in `asserts/model.go`, `system_user.go`,
  `validation_set.go`, `confdb.go`; the audit's tables give each header's
  rule with file and line.

## Goals / Non-Goals

**Goals:**
- One table of each type's headers and nested keys that the sheet, the
  checker and the command-line paths all read.
- Every key reachable from a sheet row and from the command line.
- `assertion edit` as a faithful editor of an assertion idiot didn't
  write.

**Non-Goals:**
- New assertion types.
- Reopening `series` (fixed at 16) or how accounts and credentials are
  picked (`assertion-authority-sequence`).
- Validating a confdb schema's storage or views beyond today's structural
  check: `snap sign` stays the judge.
- Signing or publishing behaviour.

## Decisions

**A header table per type, in the helper.** In `draft.rs`: header name,
kind (`Str`, `List`, `Bool`, `Choice(values)`, `Accounts`, `Time`,
`Entries(keys)`, `Doc`), when it applies (classic, old format), whether
snapd requires it, the format it needs, and its description (the sheet's
`describe()` moves here). `template`, `required`, `is_list`, `read_only`
and the checker's per-header rules read it. Alternative: extend the five
separate lists — they are why `storage-safety` has a check but no row.

**Entries become records, not raw JSON.** Today a model's
`validation-sets`, a snap's `components` and a control's `groups` ride
as `x`. They get records of their own — `v <account/name> <key> <value>`
exists for validation sets; add `c <snap> <component> <key> <value>` and
`g <n> <key> <value>` (lists as `l`-style repeated values) — so sh
(`--set` paths), the sheet and the checker address them the same way.
Anything the table doesn't know inside an entry still rides as `x` and
keeps its row marked "edit with e". Alternative: let the sheet edit the
raw JSON in place — sh could then not reach it, and the command line
would stay behind.

**Paths use the checker's spelling.** The checker already reports
`snaps[pc].modes` and `validation-sets[0].mode`. `--set`/`--add` take the
same form, with validation sets keyed by `account/name` (stable, unlike
an index) and groups by index (they have no name). sh parses the path
with one `case` and a `sed`; the helper validates the key against the
table.

**Folding entries is shared.** Enter on an entry unfolds its keys as
indented rows; Enter or Esc on the entry folds them. The state and
drawing live in `ui/sheet.rs` so the definition sheet
(`image-definition-coverage`) uses the same code. Whichever change is
applied first lands it. A snap row's present keys stay as they are:
Enter still picks the channel on the row itself; `→` (or Enter on an
already-highlighted entry's fold mark) unfolds. Decision to settle while
building: one key for "unfold" on rows where Enter already has a meaning
— `→`/`l` unfolds, `←`/`h` folds, everywhere.

**`a` depends on where the cursor is.** On a list's head or entry it adds
an entry (as now for snaps); on a header row it opens a menu of the
type's headers not yet set — which, with every header shown, is only
"another header…", asking a name. The footer's hint follows the cursor,
as the definition sheet's already does.

**Authorities are a section.** Three rows under "Authority delegation".
Unset reads "the brand alone". The menu: the brand alone (removes the
header), each saved login's account (toggle), "another account…", and on
`system-user-authority` "any account (*)", which replaces the list with
the string. The header leaves `is_list`'s free-text path, which is what
turned `*` into `["*"]`.

**Format is derived at write time, in one place.** `as_su_format` runs in
the last step before the draft is written or signed, after the sheet and
after the editor, unless `format` was given. The live check stops
reporting the format errors it would settle; the sheet shows the format
row as "1 (for serials)".

**`edit` adds nothing.** `as_model_essentials` and the `grade` default
run for `new` only (`as_defer` today is set only there: make the
distinction explicit). `as_model_base_check` becomes: a snap name; if not
core16..core26, a `snaps` entry of type `base` must exist (snapd's rule,
model.go:1143-1151); `new` looks it up and adds it. The base menu keeps
its list and gains "another base…".

**Empty lists and numbers.** `draft read` emits a marker record for an
empty list (`l <header>` with no value) and reads a JSON number header
as its decimal text in an `h` record (snapd's headers are strings; idiot
writes the string form back and says so once when it changed the type).

**Checks cite snapd.** Each changed rule carries a comment with the
snapd file and line it mirrors, from the audit's tables.

## Risks / Trade-offs

- [New record kinds reach every reader of a draft] → `share/assertion.sh`
  helpers that copy records already pass unknown kinds through
  (`x`, `v`); a unit test round-trips a model with every nested key
  through read → sh → write and compares JSON.
- [`→`/`←` for folding is one more thing to learn] → shown in the footer
  when the cursor is on an entry, and in `?`.
- [Dropping the essentials on edit lets a broken model through] → the
  check reports what snapd requires; `w` is refused while it is an error.
- [confdb views are deep] → rules get rows for `request`, `storage`,
  `access`; nested `content` is a document. If that proves too little in
  use, it can grow without changing the record format.
- [The helper grows] → measured and recorded, as before.

## Open Questions

- Whether "another account…" on an authority row should offer the
  accounts idiot has seen in the store's brand cache as well as saved
  logins. It changes no spec and can follow.

## Findings while building

**Kept as read.** A header written as a JSON number or truth value is read
as its text only when it is one of the type's headers; anything else stays
as it was. No notice is printed for it: the draft is rewritten in the form
snapd signs, and saying so on every edit would be noise.

**A base that isn't Canonical's.** The rule is snapd's
(asserts/model.go:1143-1151): the base needs a `snaps` entry of type
`base` unless the grade is `dangerous`. `new` proposes `snapd` and the
base's own snap for it and asks for the gadget and kernel; the sheet's
base menu takes a typed name.

**An edit adds nothing.** Besides `snapd`, the base snap and `grade`, an
edit adds no `base` and no `distribution` either (a classic model that
lists no snaps has neither, and snapd refuses a `distribution` there).
Another base given on the edit is the one exception: its snaps and a
grade are proposed as for a new model.

**Format.** The sheet settles the format itself on every refresh, with
the same rule as sh's `as_su_format`, so its live check has nothing to
report and the row reads `1  for serials`. After the plain editor, sh
reads the draft back, settles and rewrites it only when the format
changed. A new draft's format is lowered again when the header that
needed it goes; an edit keeps a higher format the assertion had (valid
in snapd, and not idiot's to change).

**Given times.** `--set since=`/`until=` are resolved only when they
aren't an RFC 3339 time already, so a given time is written byte for
byte.

**Checks.** Beyond the listed rules, a classic snap must be in run mode
alone (asserts/model.go:302-305), found beside the `classic` rule.

**Every header.** The authority section sits below the snaps, not among
the headers: a model is mostly opened for its snaps, and the three rows
would push them off a 24-line screen. `a` on a header row asks the name
in a menu that takes text, then edits the value on a row made for it;
the row stays only once it has a value. A name that already has a row
opens that row.

**Nested entries: no new record kinds.** The design gave a model's
validation sets, a snap's components and a control's groups records of
their own. They ride on what was there instead: an `x <path> <json>`
record per nested value, and in the sheet a model's validation sets are
one JSON value. `draft write` turns that back into a list of entries in
key order (`account-id`, `name`, `sequence`, `mode`), and the sh helpers
that copy records needed no new case. The round trip is the same; there
is less to keep in step.

**Enter unfolds a snap.** Enter on a snap used to pick its channel. It
now unfolds the snap into its keys, as Enter does on every other entry
(a validation set, a group, a view), and the channel is the first key:
`default-channel` in a model, the channel a revision is taken from in a
validation set, where a typed number is the revision itself (reported
to sh as `=<n>`: the ID is looked up, no channel is). A component given
as a bare presence stays that shorthand until another key of it is set.

**Paths go through the helper.** `--set`/`--add` with a `[` in the name
are put aside and applied by `idiot-helper draft set` once the headers
and snaps are in the records, just before the sheet or the write, so a
path can name a snap that `--snap` adds on the same command line. The
helper knows each entry's keys and which hold lists; a key an entry
hasn't got is refused with the ones it has, and a group number beyond
the next one says which is next.

**What the sheet gave a snap survives the lookup.** Writing looks a new
snap up and writes its entry afresh, which dropped the modes and
components the sheet had just set; they are put back after the lookup.

**A confdb-control has no authority.** The sheet gave a control an
`authority-id` following its brand, as for the other types. A device
signs a control, so the sheet now leaves it alone.

**Integration.** `openspec validate --all` passes, `make snap` passes
(with check-components), and `make bare-host` on `local:` gives 845
passed, 0 failed. The idiot-helper in the snap is 2,247,201 bytes against
2,144,801 after image-definition-coverage: 102,400 more (4.8%), for the
header table, the nested-entry schema and the sheet's fold and doc
editor. Three older bare-host checks expected what groups 2 and 3
changed: a signed fixture model with no kernel (snapd requires one,
asserts/model.go:1135, and edit no longer adds it), a base that isn't
Canonical's refused (now taken, asking for its gadget), and keys
counted from the bottom of a model whose last snap depends on whether
the store has console-conf in 24/stable; the new unfold check makes a
model of its own with `--no-snap console-conf` so its rows are known.

