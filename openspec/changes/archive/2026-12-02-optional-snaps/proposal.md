# Proposal

## Why

Both a model's snaps and a validation set's snaps can be `optional`, and
`idiot assertion check` already accepts that for both types. The writer,
though, never makes a snap `optional`:
- every non-essential model snap gets `presence: required`;
- a validation-set snap is `required`, or `invalid` with
  `--snap <name>=invalid`.

Today the only way to get `optional` is to edit the JSON by hand, or to
press `e` in the sheet.

Optional snaps are routine:
- Canonical's own Ubuntu Core 24 models list `console-conf` (in
  `24/stable`) as `optional`.
- Validation sets use `optional` to say "allowed, at this revision if
  installed".

A new Ubuntu Core model from idiot also leaves out `console-conf`. Without
it, a device built from that model has no first-boot login, unless the
image adds a system user some other way.

## What Changes

- **`--snap` takes a presence** on `idiot assertion new` and
  `idiot assertion edit`, for both types:
  - `--snap <name>[=<channel>][,<presence>]`, where `<presence>` is
    `required` or `optional`. A comma can't appear in a channel name, so
    the form is unambiguous.
  - `--snap <name>=optional` and `--snap <name>=required` are shorthands
    with no channel: a model gets the default channel, and a validation
    set gets no new revision.
  - `--snap <name>=invalid` stays as it is (validation sets only).
- **What happens to the revision:**
  - A validation-set snap added as `optional` without a channel gets no
    revision, so any revision is allowed.
  - With a channel, it gets that channel's revision and stays `optional`.
  - When editing, a presence without a channel keeps the snap's
    revision. Without a presence, the snap keeps the one it has, except
    that an `invalid` snap given a channel becomes `required`, as now.
- **Essential snaps** (snapd, the base, the gadget, the kernel) can't be
  given a presence. The writer refuses it before contacting the store.
- **console-conf in new Ubuntu Core models:**
  - It is proposed for core24 and later, in the base's track
    (`24/stable`, `26/stable`), as `optional`, wherever the store has a
    revision for the model's architecture.
  - It is proposed only for a new model that wasn't started from another
    assertion, never when editing.
  - A classic model doesn't get it.
  - On a terminal it is asked like the essentials, and answering `none`
    leaves it out. Without a terminal it is included.
  - `--no-snap <name>` leaves a proposed, non-essential snap out.
- **In the draft sheet,** `p` on a snap changes its presence:
  - for a model, between `required` and `optional`;
  - for a validation set, through `required`, `optional` and `invalid`.
    `invalid` drops the revision.
  - On an essential snap, `p` says it is always required.
  - Enter on a validation-set snap still offers `invalid` in its channel
    menu.

Nothing changes on stdout or in the eval file. There are no new runtime
dependencies.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `assertion-writing`:
  - "Snaps from the store" gains the presence on `--snap`, and
    `--no-snap`.
  - "Model essentials" proposes `console-conf`.
  - "Writing an assertion": its no-prompt model scenario now has five
    snaps, console-conf among them.
  - "The draft sheet" gains `p`.

## Impact

- `share/assertion.sh`:
  - `as_given_snaps` parses the presence.
  - `as_model_snap`, `as_vs_snap` and `as_refresh_snap` take a presence,
    and keep the draft's presence when the sheet's lookups fill a snap
    in.
  - `as_essentials` and `as_model_essentials` handle console-conf and
    `--no-snap`.
- `cmd/assertion/new` and `cmd/assertion/edit`: parse `--no-snap`, and
  update the `--snap` help.
- `tools/idiot-helper/src/ui/draft.rs`: the `p` key, its help line, and
  unit tests.
- `tests/bare-host.d/assertion-writer`: presence on `--snap`, console-conf
  in a new core24 model, `--no-snap`, and an essential snap refused.
- `skills/using-idiot/references/commands.md` and the README: the
  `--snap` syntax and console-conf.
