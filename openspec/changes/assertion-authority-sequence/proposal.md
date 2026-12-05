# Proposal

## Why

Two things in `idiot assertion new` get in the way (Lauren, 2026-12-05):

- `authority-id` is meant to follow `brand-id`, but the sheet can show
  `authority-id must equal brand-id` and keep showing it after "same as
  brand-id" is picked. The spec also contradicts itself: the sheet
  offers other accounts for `authority-id`, and the checker makes every
  one of them an error.
- A new validation set is always a new sequence. A validation set is
  either a new sequence (revision reset) or a new revision of an
  existing sequence, never both; `assertion edit` offers that choice and
  `new` doesn't, and its `sequence` row only says "set when writing".

## What Changes

- `authority-id` is a derived value: it follows the type's account
  header from the start, whatever that header holds (also nothing), and
  is never written empty. The sheet shows it as `same as brand-id` with
  no menu.
- The way to give another authority stays, but only deliberately:
  `--set authority-id=<id>`, a file being edited that already has
  another, or the editor (`e`). `d` on the row makes it follow again.
- A differing `authority-id` becomes a **warning** in `assertion check`
  (snapd refuses to sign one today; idiot doesn't assume it always
  will). An empty one stays an error.
- The sheet checks the draft again after every change, so a problem
  that is gone is never still shown. (This is the bug behind "same as
  brand-id" leaving the error up.)
- `assertion new validation-set` offers "new sequence" (default) or
  "new revision of the latest sequence", in the sheet and in plain mode,
  and says on stderr which it wrote with its numbers. `--set
  sequence=<n>` for a sequence the store has gets the next revision.
- `series` is always `16` (Lauren, 2026-12-05): the check refuses
  another, and the sheet shows it dim and not editable.
- **BREAKING** (small): the `authority-id` menu in the sheet goes, and
  `assertion check` exits 0 where a differing `authority-id` was the
  only problem.

Nothing changes on stdout or in the eval file. `assertion edit`'s own
revision-or-sequence choice is unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `assertion-writing`: "Defaults from the environment" (authority-id is
  derived), "Validation-set sequences" (revision or sequence in `new`),
  "Checking an assertion" (differing authority is a warning), "The draft
  sheet" (no authority menu, the new validation-set row, checking after
  every change), "Readable values in the draft sheet" (the authority
  row), "Confdb schemas" (the same warning).

## Impact

- **Code:** `share/assertion.sh` (`as_account_headers`, `as_vs_headers`,
  `as_sheet_derive`, the sheet's choices and result),
  `tools/idiot-helper/src/draft.rs` (the three authority rules),
  `tools/idiot-helper/src/ui/draft.rs` (the authority row, the next
  row for `new`, the re-check).
- **Dependencies:** none new; the snap stages nothing new.
- **Docs:** `README.md` and `skills/using-idiot` where they describe
  `assertion new`, the sheet's keys and `assertion check`.
- **Other changes:** `assertion sign`'s rule (the key must be registered
  to `authority-id`) is untouched.
