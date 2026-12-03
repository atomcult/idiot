# Design

## Context

The sheet (`idiot-helper ui draft`, ratatui) gets its account menu from
`cmd/auth/list --tsv --fetch`, run in the background through
`--accounts-cmd`. Plain mode's `as_pick_account` runs the same command
and feeds fzf. Both drop a line whose account field is empty.
`cmd/auth/list`'s `_account` ignores a whoami cache older than the
credential file, and `_fetch` discards idiot-store's exit status and
stderr (`2>/dev/null`, `|| return 0`). So a failed lookup and "never
cached" look the same, and both disappear.

idiot-store exits 2 for an authentication failure and 3 for a store
failure (see CLAUDE.md), which is enough to give a reason without
parsing messages. Its stderr can say more, but it is not shown: it may
quote store responses, and a short fixed word is easier to use from both
the sheet and awk.

On Lauren's machine, `lauren-brock`'s cache holds the right account but
is older than the credential. `admin` (a credential paired with a brand
store) has never had its account cached. Why its whoami fails isn't
known yet. Finding out needs an authenticated call, which waits for her
go-ahead. (Found later: both logins failed because idiot-store's whoami
didn't refresh an expired discharge, unlike every other store query. It
now goes through the shared refresh-and-retry path.)

## Goals / Non-Goals

**Goals:**
- No saved, unexpired login silently missing from an account menu.
- A user can tell an unchecked account from a checked one, and see why
  a login can't be used.
- Each thing the sheet says, it says once.

**Non-Goals:**
- Changing which credential the store lookups use, or the store-mismatch
  warning.
- Fixing `admin`'s failing whoami. Only once it's known why: if the cause
  is in idiot (for example a brand-store credential asked without its
  store), it becomes a task here; if it's on the store's side, it stays
  out.
- Plain-mode prompts beyond authority-id and the Classic wording.

## Decisions

- **The fifth TSV field, not a changed account field.** Adding a field
  keeps existing four-field readers working (awk and the sheet both
  split on tabs and ignore extras). Values: empty, `stale`, `rejected`
  (exit 2), `store error` (any other failure). A stale account is
  printed with `stale` instead of left empty. Readers that only want
  checked accounts can filter on field 5.
- **`--fetch` retries stale entries.** A stale account is looked up again
  like a missing one. A successful lookup rewrites the cache, so
  `lauren-brock` becomes current after one menu opening. A failure keeps
  the stale account and adds the reason.
- **Unknown accounts stay in the menu but can't be picked.** The sheet
  already has a non-choosable dim entry for an expired credential
  (`!<cred>` keys). An unknown account reuses that, with the reason in
  the label. Picking one says what to do: `idiot auth status <name>`, or
  `idiot auth add <name>` after a rejection.
- **The active credential's default.** `as_account_id` falls back to a
  stale cache when the store can't say, with a stderr note. Before, it
  asked for the account even though a likely-right answer was on disk.
- **Detail pane rule.** Show a header's value only when
  `chars(value) > room` (the row's width check already computes this) or
  it is a list. Snap fields already on the row are skipped: a model row
  shows default-channel and type, a validation set's row shows presence
  and revision. The "Set when writing; not edited here." hint goes; the
  row note stays.
- **Per-type help.** Build the `?` list from the type: drop `a`,
  `Enter on a snap` and `p` for system-user and confdb types; `Enter on
  account-id` for a validation set; presence text with or without
  `invalid`. It's one function choosing rows from today's table.
- **Type column.** Leave it out when `type == name` (snapd). For every
  other model snap it still says something (base, gadget, kernel, app).

## Risks / Trade-offs

- [A stale account may be another account's] → It is labelled `not
  checked` in menus and on stderr, it is never written without the user
  seeing it, and signing still checks the key's account against
  authority-id.
- [Plain mode no longer offers to change authority-id interactively] →
  `--set authority-id=…` and the sheet still do. A delegated authority is
  rare, and it was the most-skipped prompt.
- [Tests that drive plain-mode prompts by position] → The assertion-writer
  bare-host check feeds answers in order and loses one line. It's updated
  in the same change.
