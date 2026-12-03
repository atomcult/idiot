## Context

See proposal.md, "Why". The current state:

- `as_essentials <base>` in `share/assertion.sh` prints the essentials as
  `role name channel` lines. The sh side works them out before the sheet
  opens and passes the ones still waiting for the store in
  `${work}/pending`.
- After the sheet returns, `as_sheet_derive` notices a changed base,
  drops the old base snap and runs `as_model_essentials`, which adds any
  essential snap that's missing. A gadget or kernel that's already there
  keeps its old track. So re-deriving happens only after `w`, and only
  partly.
- The sheet (`ui draft` in idiot-helper) edits `base` as free text.
  `required()` lists `base` and `grade` for every model.
- `draft check` already accepts old-format models: no `snaps`, with
  `gadget` and `kernel` headers, and refuses `grade` there.
  `draft write` and `draft read` carry any header, so `gadget`, `kernel`
  and `required-snaps` pass through as ordinary headers.

## Goals / Non-Goals

**Goals:**
- One source for the essentials of every base: sh's `as_essentials`.
  The sheet uses a table sh gives it and never hard-codes snap names.
- Switching base in the sheet is reversible within the session. Going
  from core26 to core18 and back gives the same proposals as never
  leaving core26.

**Non-Goals:**
- Images or VMs from old-format models.
- Old-format classic models (they have no base header).
- Arm gadgets and kernels for core16 and core18 (`pi2`, `pi3` and so
  on). Those are asked for with no default, as for any architecture
  without proposals.

## Decisions

### sh passes an essentials table for every base

`as_sheet_choices` writes an `essentials` section to `${work}/choices`,
one line per proposal: `base <TAB> role <TAB> name <TAB> channel`. It
covers each base the menu offers for the model's kind and architecture,
and comes from `as_essentials` run once per base.

The sheet re-proposes from this table. No store call happens when a base
is picked. The new proposals are added as pending snaps and the
background lookup finds them, the same way the opening proposals are
found.

*Alternative:* hard-code the table in Rust. Rejected: it would duplicate
`as_essentials`, and the two would drift, as the `pc`/`pi` rule already
shows.

*Alternative:* close the sheet and let sh re-derive (exit code 4,
"base changed"). Rejected: the sheet would flash, and the user's place in
it would be lost.

### Telling proposals from the user's snaps

A snap counts as a proposal when it is still exactly as the old base
proposes it: that name, in that channel, read from the essentials table.
Proposals are replaced and everything else is kept. A kept gadget,
kernel or base whose track isn't the new base's gets a warning, as a
shell-style problem (`store`) on its row, so it clears when its channel
changes.

*Alternative:* track the proposals as state (`orig_pending` plus a
`proposed` map). Rejected: `orig_pending` is empty when the sheet opens
again after `w`, so a proposal looked up on the way would look like the
user's. The stateless rule also matches what the plain-mode rebase
(`as_model_rebase`) does. The cost is that a snap from a file sitting in
its base's proposed channel moves with the base, which is what a rebase
wants.

A `console-conf` that a pick removes is remembered (`dropped`), so a
later pick of a base that proposes it brings it back. Going core26 →
core18 → core26 then ends where it started.

### The old format inside the sheet

The draft model holds headers and a snaps list. Converting to core16 or
core18:

1. The gadget and kernel snaps become the headers `gadget: name[=track]`
   and `kernel: name[=track]`. A snap the writer proposed takes the old
   base's proposal (`pc=18`). A user's snap keeps its name with the new
   base's track.
2. Other non-essential snaps become `required-snaps`, a list. The base
   snap and `snapd` are dropped.
3. `grade` and `storage-safety` are removed. The sheet saves them in a
   `stash` so that converting back restores them. Without a stash,
   `grade` comes back as `signed`.
4. `base` is set to `core18`, or removed for `core16`.

Converting back runs the same steps the other way, then re-proposes for
the new base. The `base` row has to stay visible when the header is
absent: for an old-format model with no `base`, `shown("base")` reads
`core16`.

`required()` becomes format-aware:
- in an old-format model, `grade` isn't listed, and `gadget` and
  `kernel` are;
- `base` isn't required on core16, where it's absent.

### The writer's old format

In `as_essentials`, `core16` and `core18` print `gadget pc[=18]` and
`kernel pc-kernel[=18]` with a `header` flag. `as_model_essentials` and
`as_model_snap` write those as headers rather than snaps.
`as_sheet_derive` converts formats when the base crosses the core18/core20
line. That's a backstop: the sheet has already converted, so in practice
it only matters in plain mode and with `--no-edit`.

A base outside the six is refused in `as_model_kind`, which already
checks the base against the kind.

## Risks / Trade-offs

- [`pc` and `pc-kernel` have no `16` track: core16 uses `latest/stable`,
  which may move] → core16 writes `pc` and `pc-kernel` with no track, as
  Canonical's own core16 models do. The store lookup still checks there's
  an amd64 revision.
- [Converting formats loses the channels and presences of snaps moved to
  `required-snaps`] → They're kept in the `stash` and restored when
  converting back in the same session. The spec already says the old
  format can't hold them.
- [A user's hand edit in `e` produces a half-converted draft] → `check`
  reports it, as any invalid draft today. The sheet converts only on a
  base pick, never on open.

## Migration Plan

No data migration. Drafts written before this change are unaffected, and
editing an old-format model reads it as old format.
