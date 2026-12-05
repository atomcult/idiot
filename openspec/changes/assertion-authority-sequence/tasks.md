# Tasks

## 1. The sheet checks after every change

- [x] 1.1 Make the sheet's menu commit re-check the draft on every path out (design decision 4). Verify with a new `cargo test -p idiot-helper ui::draft`: a draft with a problem on `authority-id`, the `same as` choice, and the problem list is empty afterwards (the test fails before the fix)
- [x] 1.2 Run `make check`; commit: `fix(ui): check the draft after every menu choice`

## 2. authority-id follows

- [x] 2.1 In `share/assertion.sh`: never write an empty `authority-id`; decide "follows" (not given, and the edited file's value equals its account header or is absent) and pass it to the sheet; keep it equal to the account header in plain mode. Verify in a new `tests/unit/assertion-authority.sh`, with no credential and `--no-edit --set brand-id=abc`: the draft's `authority-id` is `abc` (a system-user: a model needs the store for its snaps); and with nothing to take the brand from on a pty (`script`), the brand typed at the prompt is the authority too
- [x] 2.2 In the sheet: follow by state, not by equality (design decision 1); no menu on `authority-id`, Enter says what it follows and names `--set authority-id=<id>` and `e`; `d` on a row that doesn't follow makes it follow; after `e`, follow when equal or absent. Verify with `cargo test`: the scenarios "Authority with no account to start from", "No menu for the authority", "Unlinking and linking again" and "Given authority not linked", and rewrite the old "Unlinking and linking again" test for it
- [x] 2.3 In the checker: the three "must equal" rules become warnings with design decision 3's wording; empty stays an error. Verify with `cargo test -p idiot-helper draft`: a differing authority gives a warning and no error for model, system-user, validation-set and confdb-schema; `""` gives an error; and in `tests/unit/assertion-authority.sh`, `idiot assertion check` on such a model exits 0 with the warning on stderr
- [x] 2.4 Update README.md and `skills/using-idiot` (the sheet's `authority-id` row, `--set authority-id`, the check's warning). Verify `tests/unit/help.sh` passes and no text still describes the authority menu (`grep -rn 'same as' README.md skills/`)
- [x] 2.5 Run `make check` and `make test`; commit: `feat(assertion): authority-id follows the brand, and another is a warning`

## 3. Revision or sequence in `assertion new validation-set`

- [x] 3.1 In `share/assertion.sh`: for `new` without a given `sequence`, compute both choices when account and name are known and the store has the name (`s` first), ask in plain mode on a terminal (default `s`), write a new sequence without one, and say on stderr what was written with its numbers. Verify in a new `tests/unit/assertion-sequence.sh` with a stub `idiot-store`: the scenarios "Next sequence", "New name" and "Without a terminal", and the answer `r` (through a stub `as_ask`: the functions are run directly, since a whole run also looks snaps up in the store) gives sequence 3 revision 2
- [x] 3.2 `--set sequence=<n>` without `revision`: one more than the store's revision of that sequence, said on stderr; none when the store doesn't have it. Verify the scenario "A given sequence the store has", and that `--set sequence=9` (not in the store) has no `revision`
- [x] 3.3 In the sheet: show the `@next` row for a new validation set, its default the first choice given; `sequence` and `revision` dim, following it; `sequence 1 (new)` with no choice when the store has none; numberless intents once account or name changes; the intent in the result file (`next=r|s`). Verify with `cargo test`: both draft-sheet scenarios added by this change, and that `edit` still defaults to the next revision
- [x] 3.4 `as_sheet_derive` settles `sequence` and `revision` from the intent after the sheet (design decision 5), including when the store can't be asked. Verify in `tests/unit/assertion-sequence.sh` (`as_sheet_derive` with the sheet's result file `next=r` and the name it left; the sheet's side is 3.3's `cargo test`): the draft has the store's latest sequence and its revision plus one
- [x] 3.5 Update README.md and `skills/using-idiot` (`assertion new validation-set`: the choice, `--set sequence`, `assertion edit` for starting from the store's). Verify the documented commands run as written against the stub store
- [x] 3.6 Run `make check` and `make test`; commit: `feat(assertion): a new validation set is a new sequence or a new revision`

## 4. series is always 16 (added 2026-12-05)

- [x] 4.3 In the checker: `series` other than `16` (a system-user's: a list other than `["16"]`) is an error in every type that has one. Verify with `cargo test -p idiot-helper series_is_always_16`, and in `tests/unit/assertion-authority.sh` that a new draft has series 16 and `assertion check` exits 1 on `18`
- [x] 4.4 In the sheet: `series` is dim and not editable while it is 16 (Enter says why, `d` leaves it); one that isn't is marked and can be edited. Verify with `cargo test -p idiot-helper series_is_not_editable_while_it_is_16`
- [x] 4.5 Say so in README.md and the skill's commands reference; run `make check` and `make test-sh`; commit: `feat(assertion): series is always 16`

## 5. Integration

- [x] 5.1 Add to `tests/bare-host.d/` (the assertion checks): a new model with no credential and `--set brand-id` has that `authority-id`; a differing authority passes `assertion check` with a warning. Verify `make bare-host` passes
- [ ] 5.2 Run `openspec validate --all`; with Lauren, open `idiot assertion new model` and `new validation-set` on a terminal against the real store and confirm the authority row and the sequence row read right
