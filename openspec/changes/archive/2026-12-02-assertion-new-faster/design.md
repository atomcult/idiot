## Context

See proposal.md, "Why", for the timings.

`as_lookup` already keeps one answer per snap in the work directory:
- `info.<snap>` holds the helper's output;
- `info.<snap>.none` means the store doesn't show the snap;
- `info.<snap>.fail` means the lookup failed, and `info.err` holds the
  message.

The function returns early when one of these files exists, so anything
that fills those files ahead of time makes later lookups free.

The sheet runs `--channels-cmd` (`cmd/store/channels --tsv`) the first
time a snap's channel menu opens. That is a second `info` call for the
same snap.

`--pending` tells the sheet which snaps are still to be looked up. The
shell writes it only for validation sets today (`as_keep_snap`), while
model rows without an `id` are pending only when they were added in the
sheet.

`idiot-store` uses a blocking reqwest `Client`. One client keeps its
connection open, so several requests in one process share one TLS
session.

## Goals / Non-Goals

**Goals:**
- The sheet opens with no snap lookups first.
- The total store time goes down too: one process, one connection.
- Plain and scripted runs get the same single-process lookup.

**Non-Goals:**
- Caching `info` answers between runs. A validation set's revision must
  be current, and the session-only prefetch gets most of the gain.
- Parallel requests, which the store rate-limits.
- The sheet showing lookup results live while open. It would need the
  sheet to apply store answers itself, duplicating `as_model_snap` in
  Rust. Problems still show on `w`, as they do now for added snaps.

## Decisions

**`idiot-store info --into <dir> <snap>...`.**
The helper writes `<dir>/info.<snap>` for each snap, through a temp file
and a rename, or else `info.<snap>.none` or `info.<snap>.fail`. A
`.fail` file holds the message, so the existing `as_lookup` marker
scheme carries over and the shell reads results with no new parsing.
- It exits 0 once every snap has an answer, even when some are `.none`
  or `.fail`.
- It exits non-zero only for a usage or credential problem that stops it
  before any lookup.
- Snaps are done in the order given, so the essentials come first.
- The 429 retry already in the client stays.

An alternative was a stream with snap headers on stdout. That would need
a new parser in sh and would lose the per-snap failure messages.

**The prefetch is one background job, started as early as its list is
known.** `as_prefetch` runs right after the options are parsed:
- `new`: the `--snap` names, `as_essentials` for the base and
  architecture, and console-conf.
- `edit`: every snap, but only with `--refresh` or `--snap`.

It starts `idiot-store info --into "${work}" …` in the background and
records its pid.

`as_lookup`, before touching the store, waits for that pid while it is
alive and the snap is in its list, then reads the files. A snap not in
the list, such as one added in the sheet, is looked up singly as now.
`wait` is POSIX and the job is the shell's own child, so no polling is
needed.

On exit, cancel or die, the existing `trap` cleanup kills the job before
removing `work`.

**In sheet mode, proposals become pending rows instead of lookups.**
`as_model_essentials` in sheet mode writes each proposal's record (name,
`default-channel`, and console-conf's `presence`) plus a `--pending`
line, rather than calling `as_model_snap`. The `--snap` snaps are handled
the same way for models and validation sets.

The sheet accepts `--pending` for models. Its `result()` already emits a
line for every pending snap with the model's `default-channel`, so
`as_sheet_fill` looks them all up on `w`, and finds them already
prefetched. A proposed gadget or kernel with no revision becomes a store
problem through `as_not_released`, which reopens the sheet. console-conf
is optional, so it is instead dropped with an `as_warn`.

The base may change in the sheet, for example from core26 to core24.
`as_sheet_derive` swaps the base snap and adds any missing essential, as
it does now. The new base wasn't prefetched, so it is looked up singly on
`w`. Gadget, kernel and console-conf keep the tracks they were proposed
with, as the gadget and kernel do today. That is not made worse by this
change.

**`--snap` snaps are still looked up before the sheet (found when
applying).** Which essential snaps are missing depends on the types of
the snaps given (`--snap my-gadget` is the gadget, so `pc` isn't
proposed), and a type comes only from the store. So in sheet mode the
given snaps are looked up first, from the same prefetch run (one wait,
not one per snap); only the writer's own proposals wait in the sheet.

**Channel menus from the prefetch.** The `--channels-cmd` the sheet runs
becomes a small `sh -c` that prints the channel TSV from
`${work}/info.<snap>` when the file exists, and runs
`cmd/store/channels --tsv` otherwise. The awk that formats it is shared
with `cmd/store/channels`.

**The account from the whoami cache.** `as_account_id` reads `id:` from
`whoami_cache_path <cred>`, using either the named credential or
`IDIOT_ACTIVE_CRED`, when:
- the file exists;
- `read_expiry` says the credential hasn't expired, or its expiry is
  unknown;
- the credential file is not newer than the cache, so a re-import
  invalidates it.

An unnamed credential (only `UBUNTU_STORE_AUTH`) still asks the store.
A live answer is written back to the cache, as `auth status` does, with
private permissions.

## Risks / Trade-offs

- **Problems surface on `w` instead of before the sheet.**
  → This is how the sheet already treats added snaps. The row is marked
  and the sheet reopens, so nothing wrong is written.
- **The prefetch job outliving the command.**
  → It is killed in the same trap that removes `work`, and the helper
  writes only inside `work`.
- **A stale cached account ID** after the user re-imports a credential
  under the same name.
  → The credential-newer-than-cache check above.
