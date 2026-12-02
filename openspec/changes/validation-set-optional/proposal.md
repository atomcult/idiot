# Proposal

## Why

A validation set's snap can be `required`, `optional` or `invalid`, and
`idiot assertion check` already accepts all three. The writer, though, can
only make a snap `required` (the default) or `invalid`
(`--snap <name>=invalid`, or "invalid" in the sheet's menu on a snap). The
only way to mark a snap `optional` today is to change the JSON by hand,
or to press `e` in the sheet and edit it there. Optional snaps are common
in validation sets: "if this snap is installed, it must be at this
revision", or "this snap is allowed, at any revision".

## What Changes

- `--snap <name>=optional` on `idiot assertion new validation-set` and
  `idiot assertion edit` marks a validation-set snap `optional`:
  - A snap being added gets no revision, so any revision is allowed.
  - A snap already in the draft keeps its revision, so a pinned snap
    becomes "optional, but at this revision if installed". If it was
    `invalid`, it has no revision.
- In the draft sheet, Enter on a validation-set snap offers "optional"
  beside "invalid". It is shown pending ("→ optional when writing") and
  applied when writing, the same way "invalid" is.
- Picking a channel for an `optional` snap, in the sheet or with
  `--snap <name>=<channel>` when editing, sets its revision and keeps it
  `optional`. This is what happens today, but now the spec says so.
  Only an `invalid` snap goes back to `required` when it gets a channel.
- Help text for `--snap` on `new` and `edit` names `=optional` and
  `=invalid`.

Nothing changes on stdout or in the eval file. There are no new runtime
dependencies.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `assertion-writing`:
  - "Snaps from the store" gains `=optional` and the rule that a channel
    keeps an optional snap optional.
  - "The draft sheet" lists "optional" and "invalid" in a validation-set
    snap's Enter menu.

## Impact

- `share/assertion.sh`: `as_vs_snap` (adding) and `as_refresh_snap`
  (editing) handle `optional` the way they handle `invalid`.
- `tools/idiot-helper/src/ui/draft.rs`:
  - `channel_menu` adds the "optional" choice for validation sets.
  - A unit test checks that choosing it leaves the snap pending as
    `optional`.
- `cmd/assertion/new`, `cmd/assertion/edit`: the `--snap` help line.
- `tests/bare-host.d/assertion-writer`: `--snap <name>=optional` gives
  `"presence": "optional"` and no revision.
- `skills/using-idiot/references/commands.md`, README: mention
  `=optional`.
