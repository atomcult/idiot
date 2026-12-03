# Proposal

## Why

In the draft sheet a model's `base` is free text. The only values that
make sense are Canonical's bases, so typing one invites mistakes. Changing
it also leaves the proposed essential snaps behind: the old base snap
stays listed and the gadget and kernel keep the old track until the
writer re-derives them after the sheet closes. And `core16` and `core18`
models can't be written at all, because they use the old model format
(`gadget`, `kernel` and `required-snaps` headers, no `snaps` list, no
`grade`).

## What Changes

- In the draft sheet, Enter on a model's `base` offers a menu of
  Canonical's bases, `core16` to `core26`, newest first, with no write-in.
  A classic model is offered `core20` to `core26`.
- Picking a base re-proposes the essential snaps in the sheet straight
  away: the base snap, the gadget and kernel in the base's track, and
  `console-conf` for `core24` or later. Only snaps the writer proposed
  are replaced. When a snap the user gave or that came from a file no
  longer fits the base, the sheet shows a warning on that snap and keeps
  it.
- Picking `core16` or `core18` switches the draft to the old model
  format: the `gadget` and `kernel` headers (`pc=18`, `pc-kernel=18`)
  replace the `snaps` list, other snaps move to `required-snaps`, and
  `grade` goes away. `core16` writes no `base` header. Picking `core20`
  or later switches back: the `snaps` list returns with `grade` `signed`.
- The writer, not only the sheet, writes the old format for
  `--set base=core16` or `--set base=core18`, in plain mode and with
  `--no-edit` too.
- The draft sheet's rows mark an optional header with `*` after its
  label; an empty one reads `(required)` or `(empty)`. This matches the
  sheet as it already is (commit 072af7e).

None of this changes stdout or the eval file. A written draft's JSON
already holds whichever headers the model has.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `assertion-writing`:
  - "Model essentials": the essentials for `core16` and `core18` use the
    old headers.
  - "The draft sheet": the base menu, live re-proposal of essentials,
    the format switch, and the `*` marker.

## Impact

- `tools/idiot-helper/src/ui/draft.rs`:
  - a base menu;
  - re-proposing essentials from a table;
  - converting a draft between the two model formats;
  - `required()` taking the format into account (no `base` for core16,
    no `grade` for either old base).
- `share/assertion.sh`:
  - `as_essentials` gives old-format lines for `core16` and `core18`;
  - `as_sheet_choices` passes the essentials of every offered base to the
    sheet;
  - `as_model_essentials`, `as_model_snap` and `as_sheet_derive` write
    `gadget`, `kernel` and `required-snaps` for an old base.
- `tools/idiot-helper/src/draft.rs`: `check` already accepts old-format
  models. Its tests gain `core18` and `core16` cases.
- Unit tests in `tests/unit/` for the writer, and the sheet's Rust tests.
- No new runtime dependencies, and nothing new for the snap to stage.
- Out of scope: whether `image build` and `vm boot` handle `core16` or
  `core18` models.
