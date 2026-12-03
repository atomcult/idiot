# Proposal

## Why

The draft sheet shows values the way the assertion stores them, which is
hard for a person to read:
- **Times** are RFC 3339 (`2026-12-04T09:00:00Z`).
- **`brand-id`, `authority-id` and `account-id`** are 32-character
  account IDs that say nothing about whose account they are.
- **`authority-id` gets its own row with the same ID again,** although it
  is almost always the brand's. Today it defaults to the brand's and
  follows it while they match in a new draft. But in `idiot assertion
  edit` a value read from the file never follows. And nothing on screen
  says the two are linked, so it looks like one more thing to fill in.

## What Changes

- **Readable times.** The sheet shows times (a system-user's `since`
  and `until`, and a model's, validation set's or confdb schema's
  `timestamp`) as `Thu 4 Dec 2026, 09:00 UTC`, with seconds only when
  they aren't zero. The side pane still shows the exact RFC 3339 value
  that will be written, and typing still accepts RFC 3339, dates and
  lengths. The file is unchanged.
- **Account names.** An account header's row adds the account's store
  username and the saved credential it comes from, for example
  `lauren-brock (work)`, when a saved login's cached account status has
  it. An ID that isn't a saved login's shows `not a saved login`. The
  account menu shows the username beside each account. No new store
  request is made: the names come from the account status idiot already
  caches (`idiot auth status`, `auth list --tsv --fetch`).
- **`idiot auth list --tsv` gets a sixth field:** the account's username
  from the same cache (empty when unknown). The new field goes at the
  end, so existing readers keep working.
- **`authority-id` linked to the account header.** While `authority-id`
  equals `brand-id` (or `account-id`), its row shows `same as brand-id`
  (dim), and it follows that header when it changes. This now also
  applies in `idiot assertion edit` when the file's two values are
  equal. Enter on `authority-id` offers `same as brand-id` first, then
  the saved accounts, as now. Picking another account, or giving `--set
  authority-id=<other>`, unlinks it.

Nothing changes on stdout or in the eval file, apart from `auth list
--tsv`'s new trailing field.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `assertion-writing`: a new requirement, "Readable values in the draft
  sheet", covering times, account names, and the linked
  `authority-id`. In "Defaults from the environment", `authority-id`
  also follows when editing a file where it equals the account header.
- `auth`: in "Credential storage", `auth list --tsv` gets a sixth field,
  the cached username.

## Impact

- `tools/idiot-helper/src/draft.rs`: a readable time formatter (weekday,
  day, month, year, time, `UTC`), next to `fmt_rfc3339`.
- `tools/idiot-helper/src/ui/draft.rs`:
  - showing times readably;
  - account name notes;
  - the account menu labels;
  - the `authority-id` link (`same as …`, following in edit mode, and
    the menu's first choice).
- `share/assertion.sh`: a `choices/names` file (`account<TAB>username
  <TAB>credential` from the cached account status of each saved login,
  with no network), and passing `authority-id` as linked when editing a
  file where it equals the account header.
- `cmd/auth/list`: the sixth `--tsv` field.
- Tests, and the skill reference (`auth list --tsv` fields).
- No new dependencies.
