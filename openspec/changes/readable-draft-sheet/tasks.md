# Tasks

## 1. Usernames in `auth list --tsv`

- [x] 1.1 In `cmd/auth/list`, print the cached `username:` as the sixth
  `--tsv` field (empty when not cached), and update its help line. Add a
  unit test (`tests/unit/auth-list.sh`): a whoami cache with `id:` and
  `username:` gives the six-field line; with no cache, the sixth field
  is empty. Verify with `make test-sh`.
- [x] 1.2 Update `skills/using-idiot/references/commands.md` (the
  `auth list --tsv` fields), run `make check`, and commit:
  `feat(auth): auth list --tsv gives the cached username`.

## 2. Readable times

- [ ] 2.1 Add `draft::fmt_human`, with unit tests:
  - `2026-12-04T09:00:00Z` → `Fri 4 Dec 2026, 09:00 UTC`;
  - non-zero seconds;
  - 29 February;
  - 1970-01-01, which is a Thursday.
- [ ] 2.2 Make `shown()` use it for `since`, `until` and `timestamp`,
  and make the side pane show their raw value. Add ui tests for the
  spec scenarios "A readable until" (the row, the side pane, and the
  draft's JSON) and "Seconds shown only when set".
- [ ] 2.3 Run `make check` and commit: `feat(ui): show the draft's
  times readably`.

## 3. Account names

- [ ] 3.1 In `share/assertion.sh` `as_sheet_choices`, write
  `choices/names` from each saved credential's whoami cache. In the
  sheet, read it, and merge field 6 of the accounts TSV when the menu
  loads. Then:
  - give account headers a `<username> (<creds>)` or `not a saved
    login` note;
  - show the username in the account menu's labels.

  Add ui tests for "Whose account" and "An unknown account", and check
  that the menu shows the username.
- [ ] 3.2 Run `make check` and commit: `feat(ui): name the accounts in
  the draft sheet`.

## 4. Linked `authority-id`

- [ ] 4.1 Add `auth_linked`:
  - it starts linked in a new draft unless given, and in edit mode when
    the file's two values are equal;
  - `account_changed` follows it;
  - the row shows `same as <header>` dim, and the side pane the ID;
  - the menu gets a `@same` first choice;
  - picking another account unlinks it.

  Add ui tests for "Authority shown as linked", "Unlinking and linking
  again", "Given authority not linked" and "Authority follows when
  editing". Update the existing `brand_from_a_saved_login` test if its
  assertions on `authority-id`'s row text change.
- [ ] 4.2 In sh, make sure edit mode still passes `authority-id` in
  `--kept`. The sheet decides the link from the values. Run `make check`
  and `make test`, then commit: `feat(ui): authority-id follows brand-id
  and says so`.

## 5. Integration

- [ ] 5.1 Install to a scratch prefix and open `idiot assertion new
  system-user` on an 80×24 pseudo-terminal, with a saved credential
  whose whoami cache names it. Check that:
  - `since` and `until` read `… UTC`;
  - `brand-id` notes the username;
  - `authority-id` reads `same as brand-id`;
  - `w` writes RFC 3339 times.
- [ ] 5.2 Run `openspec validate --all`.
