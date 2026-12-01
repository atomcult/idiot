# Proposal

## Why

`idiot assertion new` and `idiot assertion edit` ask for one header at a
time on the terminal. You can't see the whole draft, you can't go back to
an answer, and the problems show up only at the end, after an editor
round-trip. Writing a model is the main thing people use idiot's
assertion tools for, and it is the part that feels most hacky. This
change depends on `ui-state-explorer`, which adds the terminal UI layer
it builds on.

## What Changes

- On a terminal, `assertion new` and `assertion edit` open a **draft
  sheet**: a full-screen form in idiot's terminal UI holding the whole
  draft.
  - It has a header list and, for a model or validation set, a snaps
    table.
  - Each header and snap shows its problems beside it (✗ error,
    ! warning), using the same rules as `idiot assertion check`. They are
    re-checked after every change.
  - Headers are edited in place. Fixed choices get a menu: grade, model
    kind, a validation set's next revision or sequence, and a
    system-user's saved models and `~/.ssh` keys. Snap names and channels
    come from the store through idiot's own commands, so the channel menu
    lists only channels with a revision for the target architecture.
  - Values the store fills in (`id`, `type`, `revision`, a default
    sequence) and the `timestamp` are shown dim and read-only.
  - `w` writes, and it is refused while there are errors.
  - `e` opens the draft in `$VISUAL`/`$EDITOR`, then returns to the
    re-checked sheet.
  - Escape cancels: nothing is written and the command exits zero, as a
    cancelled prompt does today.
- The edit offers become fields with defaults instead of yes/no
  questions: the model's revision shows as raised by one, and a
  validation set shows "next revision" or "new sequence".
- A system-user's password stays a hidden prompt in sh after the sheet.
  The sheet only records whether to ask. The password never reaches
  idiot-helper.
- **Plain mode:** with `--no-edit`, with `IDIOT_UI=plain`, or on a
  terminal too small or `dumb` for the sheet, the writer asks line by
  line exactly as it does today. `--no-edit` still skips the editor.
  Without a terminal nothing changes. `--set`, `--add`, `--snap` and
  `--from` fill the sheet and are marked as given.
- Nothing changes on stdout or in the eval file: the draft goes to
  stdout only with `-o -`, as today.

## Capabilities

### New Capabilities

None.

### Modified Capabilities
- `assertion-writing`: "Writing an assertion" says the terminal path is
  the draft sheet, and describes plain mode. A new "The draft sheet"
  requirement covers the form: its fields, live checks, menus, writing,
  the editor and cancelling.

## Impact

- **tools/idiot-helper:** a new `ui draft` screen (`src/ui/draft.rs`)
  built on the `ui` layer. It reuses `draft.rs`'s parsing, writing and
  `check` in-process, so checking is live without any extra process. It
  runs the commands sh hands it for snap names and channels (`idiot store
  snaps --tsv`, `idiot store channels --tsv`). It makes no network calls
  of its own and handles no credentials or passwords.
- **share/assertion.sh:**
  - the header functions gain a sheet path: fill the defaults, write the
    draft, open the sheet, then apply the store lookups and derived values
    to what comes back, check, and reopen with any store problems;
  - `as_build`'s editor loop stays for plain mode.
- **cmd/assertion/new and cmd/assertion/edit:** choose between the sheet
  and plain mode.
- **New runtime dependencies:** none beyond `ui-state-explorer`'s.
- **Tests:**
  - TestBackend unit tests of the sheet;
  - bare-host `assertion-writer` sets `IDIOT_UI=plain` for its existing
    prompt checks, and adds sheet checks under `script`.
- **Docs:** README, `idiot assertion new --help`, `skills/using-idiot`.
