# Proposal

## Why

A system-user assertion should be valid only briefly, but the writer
defaults `until` to a year after `since`. That is the longest snapd
allows without models, so it is the opposite of short. Both headers are
also raw RFC 3339 timestamps, which are tedious to type. A `since` of
exactly now also fails on a device whose clock is behind (no hardware
clock, or not synced yet): snapd rejects the assertion as not yet valid.

## What Changes

- A system-user's `until` defaults to **1 day** after `since`, not a year.
- `since` defaults to **an hour before now**, to allow for a device clock
  that is behind.
- In the draft sheet, Enter on `until` opens a menu of lengths: 1 hour,
  8 hours, 1 day, 1 week, 30 days and 1 year (labelled as the most
  allowed when no models are given). A typed value is also accepted: a
  duration (`90m`, `8h`, `3d`, `2w`), a date (`2026-12-12`, taken as
  midnight UTC), or an RFC 3339 time.
- Enter on `since` opens a menu: an hour ago, the start of today (UTC),
  now, or a typed date or RFC 3339 time.
- An `until` chosen as a length stays that length after `since`, so it
  moves when `since` changes. An `until` given as a date or time stays
  fixed.
- The `until` row shows the length beside the timestamp (for example
  `2026-12-04T09:00:00Z · 1 day after since`). The `since` row shows how
  far it is from now.
- In plain mode, the "Valid until" question also accepts a duration.
- New option `--for <duration>` on `idiot assertion new system-user` (and
  `--from`) sets `until` to that long after `since`. `--for` together
  with `--set until=…` fails.
- `e` (edit in `$EDITOR`) still takes raw values, unchanged.
- `idiot assertion edit` keeps the file's `since` and `until` until the
  user changes them.

Nothing changes on stdout or in the eval file. `assertion new` writes the
same file, with different default times.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `assertion-writing`:
  - "Defaults from the environment" is modified for the new `since` and
    `until` defaults.
  - A new requirement, "System-user validity", covers:
    - entering lengths;
    - the sheet's `since` and `until` menus;
    - an `until` that follows `since`;
    - the lengths shown on the rows;
    - plain mode;
    - `--for`.

## Impact

- `share/assertion.sh`:
  - the defaults use `as_now` / `as_year_later` today;
  - the plain-mode questions;
  - a new helper that adds a duration to a time.
- `cmd/assertion/new`: the `--for` option and its help. `--from` goes
  through the same path.
- `tools/idiot-helper/src/draft.rs`: parsing durations and dates, and
  formatting a time as RFC 3339, for both the sheet and sh. This is a new
  `draft time` subcommand, so sh never does date arithmetic. That keeps
  it out of GNU-only `date -d`, since BSD `date` differs.
- `tools/idiot-helper/src/ui/draft.rs`:
  - the `since` and `until` menus;
  - an until-follows-since state;
  - the length shown on the row.
- Shell completion for `--for` (fixed values `1h 8h 1d 1w 30d`).
- The skill reference `skills/using-idiot/references/commands.md`.
- No new runtime dependencies. The snap stages nothing new.
