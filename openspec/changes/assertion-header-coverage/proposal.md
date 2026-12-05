# Proposal

## Why

An audit of `idiot assertion new`/`edit` against snapd's `asserts/`
(checkout `4a9ec98632`) found that the writer does not support every
header. Top-level headers survive a rewrite and can be set with
`--set`/`--add`, but nested keys (a model's `validation-sets`, a snap's
`modes` and `components`, a confdb control's `groups`) are reachable only
in `$EDITOR`; the sheet cannot add a header it doesn't already show —
which leaves a model's authority delegation (`serial-authority`,
`system-user-authority`, `preseed-authority`) and a system-user's
`serials` out of reach; and a handful of behaviours block or change a
valid assertion (any base outside core16..core26, `*` turned into `["*"]`,
an empty list dropped).

## What Changes

- Every header snapd accepts for the five types has a known kind (string,
  list, boolean, fixed values, list of entries, document), and the sheet
  shows a row for each, set or not, so nothing needs `$EDITOR` except a
  document (a confdb schema's storage, a view's nested rules).
- A model's authority delegation is a section of its own: who may sign
  serials, system users and preseeds — the brand, named accounts, or (for
  system users) any account.
- Nested entries are edited in the sheet: a model's validation sets, a
  snap's `modes`, `classic` and `components`, a validation set snap's
  `revision` and `components`, a confdb control's groups, a confdb
  schema's views and their rules.
- `--set` and `--add` take a path into an entry
  (`--set 'snaps[pc].modes=run,recover'`), so the command line reaches
  every key too.
- A system-user's `format` follows its headers wherever they are set (the
  sheet, the editor, the command line).
- Fixes: a model's base may be any base snap; `system-user-authority: *`
  stays a string; an empty list is kept; a header written as a JSON number
  is read; `assertion edit` adds nothing the assertion lacked; a classic
  model with no snaps can be written; `assertion edit` takes a confdb
  control.
- `assertion check` agrees with snapd where the audit found it stricter,
  laxer or wrong (list below in the spec).
- `series` stays fixed at 16: that was decided in
  `assertion-authority-sequence` and is not reopened here.

Nothing changes in what any command writes to stdout or queues in the eval
file. No new runtime dependency: nothing new for the snap to stage.

## Capabilities

### New Capabilities

### Modified Capabilities
- `assertion-writing`: requirements added for a row for every header,
  authority delegation, nested entries, paths on the command line, format
  following headers, values kept as read, and checks that agree with
  snapd. Existing requirements are not rewritten here: the change
  `assertion-authority-sequence` (not yet archived) modifies several of
  them, and this change adds beside them.

## Impact

- `tools/idiot-helper/src/draft.rs` (header table, read/write of empty
  lists and numbers, checks), `tools/idiot-helper/src/ui/draft.rs` (rows,
  add a header, entries), `tools/idiot-helper/src/ui/sheet.rs` (folding
  entries, shared with the definition sheet).
- `share/assertion.sh` (`as_model_base_check`, `as_model_essentials`,
  `as_su_format`, `as_header`, path forms of `--set`/`--add`),
  `cmd/assertion/new`, `cmd/assertion/edit` (confdb-control).
- `tests/unit/` (assertion-*.sh, model-base.sh), `tests/bare-host.d/assertion-writer`,
  README, the using-idiot skill.
- Credentials: none handled differently. A system-user's password stays
  as it is today (hashed before it is written, never drawn).
