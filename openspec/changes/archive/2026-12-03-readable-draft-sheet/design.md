# Design

## Context

- The sheet (`tools/idiot-helper/src/ui/draft.rs`) shows a header's
  value through `shown()`, with a dim note from `note()`. The side pane
  shows the full value when the row cuts it short.
- Account menus load `idiot auth list --tsv --fetch` in the background.
- `account_changed()` already moves `authority-id` with the account
  header when they were equal, except for a header that was given
  (`--given`) or read from the file (`--kept`).
- Cached account status lives in `IDIOT_CACHE_DIR/whoami/<cred>`, with
  `id:` and `username:` lines (`cached_account_id` in `share/creds.sh`
  reads the ID).

## Goals / Non-Goals

**Goals:**
- Display-only changes: the written draft and `check` stay as they are.
- No new store requests for names.

**Non-Goals:**
- Local time zones. Assertions are UTC, and showing the device-agnostic
  UTC time avoids confusion when the draft is shared.
- Looking up an account that isn't a saved login's (for example `snap
  known --remote account`). That would add a network request.
- Showing emails. The username identifies the account, and keeping
  emails off the screen and out of `auth list --tsv` is kinder to
  screen-sharing.

## Decisions

### 1. Time display

`draft::fmt_human(t)` gives `Fri 4 Dec 2026, 09:00 UTC`. The weekday is
`(days + 4) mod 7`, the same days-from-civil arithmetic as
`fmt_rfc3339`. `shown()` uses it for `since`, `until` and `timestamp`
when the value parses. A value that doesn't parse is shown as it is, so
the check's error stays readable. The side pane always shows the raw
value for these headers, as it does for a value cut short.

A row too narrow for it uses `fmt_human_short` (`4 Dec 2026 09:00 UTC`,
no weekday or comma: 20 characters, as long as RFC 3339). At 80 columns,
with the side pane, the full form didn't fit beside the `+8 hours` and
`10 hours ago` notes. The `+1 day` and `1 hour ago`
notes from system-user-validity stay.

### 2. Names

**Sources.** sh writes `choices/names` as `account<TAB>username
<TAB>credential` lines, one per saved credential with a cached account.
It reads the same cache `cached_account_id` reads, accepting stale
entries: a name for orientation doesn't need to be fresh. The sheet
builds `account → (username, [creds])`. When the account menu's TSV
arrives (now with field 6), it updates the map, so a `--fetch` that
looked up a new account names it too.

**Note format.** A header's note becomes `<username> (<creds>)` or `not
a saved login`, joined after the existing source note (`given`, `from
the file`) with ` · `, as `time_note` does today.

### 3. The `authority-id` link

`Sheet.auth_linked: bool`:
- In a new draft it starts true unless `authority-id` is in `--given`.
- In edit mode it starts true when the file's `authority-id` equals its
  account header, even though it is in `--kept`.

`account_changed()` follows when `auth_linked` is set, instead of the
old given/kept test. Picking another account for `authority-id` clears
it. The menu's first choice, key `@same`, sets it and copies the value.

`shown("authority-id")` returns `same as brand-id` while linked. The dim
style comes from a check in `row_line` for that one case. The side pane
shows the ID.

`--given` still decides for a value given on the command line. sh passes
the given headers as now, so a given `authority-id` is never linked.

### 4. `auth list --tsv` field 6

`_tsv` reads `username:` from the same whoami cache (`_account`), and
prints it as a sixth field. `--fetch` caches the full status, as `auth
status` does, so the username is there after a fetch. The sheet's TSV
parser takes `get(5)`.

## Risks / Trade-offs

- **A stale cached username after an account rename.** This is rare,
  and the note is orientation only. The ID is still shown.
- **`same as brand-id` hides the ID on the row.** The side pane shows
  it, and `check` still compares the real values.
- **A sixth TSV field could break a reader that counts fields.** Only
  idiot's own sheet and completion read it, and both index by position.
