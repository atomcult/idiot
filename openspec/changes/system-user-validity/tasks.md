# Tasks

## 1. Lengths and times in idiot-helper

- [x] 1.1 In `tools/idiot-helper/src/draft.rs`, add these functions:
  - `parse_length`: a whole number with `m`, `h`, `d` or `w`, optionally
    `-`;
  - `parse_when`: a `YYYY-MM-DD` date as midnight UTC, or RFC 3339;
  - `fmt_rfc3339`: seconds since the epoch to `YYYY-MM-DDTHH:MM:SSZ`,
    with no new crate;
  - `human_span`: the largest whole unit that divides evenly.

  Add unit tests for `90m`, `8h`, `3d`, `2w`, `2026-12-12`, a leap day,
  `tomorrow` (refused), and `fmt_rfc3339(rfc3339(x)) == x`. Verify with
  `cargo test -p idiot-helper`.
- [x] 1.2 Add `idiot-helper draft time <since|now> <value>` (the usage
  text too). It prints the resolved RFC 3339 time, or exits 1 with "expected a length (8h, 3d, 2w), a date or an RFC 3339 time". Verify with a cargo test of `run` covering `now -1h`, a length from a given since, a date, and a refusal.
- [x] 1.3 Commit: `feat(assertion): parse lengths and dates for system-user times`.

## 2. Defaults, plain mode and `--for`

- [x] 2.1 In `share/assertion.sh`, default a system-user's `since` to `draft time now -1h` and `until` to `draft time "<since>" 1d`. Drop `as_year_later` if nothing else uses it. Verify by checking that `idiot assertion new system-user --no-edit -o - --set email=a@b.c --set username=alice --set brand-id=x </dev/null` gives `until` exactly one day after `since` and `since` about an hour ago.
- [x] 2.2 In plain mode:
  - pass the `Valid until` answer through `draft time "<since>"`, and
    the `Valid from` answer through `draft time now`, refusing a length
    there;
  - ask again, with the helper's message, when it fails.

  Verify by answering `3d` to `Valid until` with `IDIOT_UI=plain` on a
  terminal.
- [x] 2.3 In `cmd/assertion/new`, add `--for <length>`:
  - refuse it for other types ("is for a system-user");
  - refuse it with `--set until=` ("give only one of --for and until");
  - resolve it after `since`, so `until` isn't asked;
  - add it to the help.

  Add the fixed completion values `1h 8h 1d 1w 30d`. Add
  `tests/unit/assertion-times.sh` covering:
  - the 1-day default;
  - `--for 8h`;
  - `--for` with `--set until` failing and writing nothing;
  - `--for` on a model failing.

  Add a `tests/unit/complete.sh` case for `--for`. Verify with
  `make test-sh`.
- [x] 2.4 Update `skills/using-idiot/references/commands.md` (the
  `assertion new` row: `--for`, and the 1-day and one-hour-earlier
  defaults), then run `make check`.
- [x] 2.5 Commit: `feat(assertion): short system-user validity by default, --for`.

## 3. The sheet

- [ ] 3.1 Add `ui draft --until-for <length>` (the module doc comment
  too) and `Sheet.until_len`. sh passes `1d` for a new draft whose
  `until` it defaulted, or the `--for` value, and nothing in edit mode
  or when `until` was given. Verify with a ui test: a sheet started
  with `--until-for 1d` has `until_len` set, and one started in edit
  mode doesn't.
- [ ] 3.2 Add `Purpose::Until` and `Purpose::Since` menus in `menu_for`,
  both typed:
  - `until`: lengths `1h 8h 1d 1w 30d 365d`, with the `365d` label
    noting it is the most without models when `models` is empty, and
    the current length highlighted;
  - `since`: an hour ago, start of today (UTC), now.

  Picking sets the value and `until_len`. A typed value goes through
  `parse_length` / `parse_when`, and a bad one is refused with the
  message. Add ui tests for the spec scenarios "Picking a length", "A
  typed length", "Something that isn't a length or a time" and "The
  longest without models".
- [ ] 3.3 Make `until` follow `since`:
  - after `since` changes, recompute `until` when `until_len` is set;
  - clear `until_len` on a typed date or time, `e`, or `d` on `until`.

  Add ui tests for "A length follows since", "A typed date stays fixed"
  and "Editing keeps the file's times".
- [ ] 3.4 Show the dim annotations: `· <span> after since` on `until`'s
  row, and `· <span> ago` / `· in <span>` on `since`'s (nothing within
  a minute of now, or when `until` is before `since`). Add the `?` key
  text if the footer changes. Add a ui render test that checks the
  `until` row of a new draft ends with `1 day after since`.
- [ ] 3.5 Run `make check` and `make test`. Commit:
  `feat(ui): pick a system-user's validity as a length`.

## 4. Integration

- [ ] 4.1 With `make install` to a scratch `PREFIX` (not `~/.local`),
  run `idiot assertion new system-user` on a terminal and check:
  - the `until` row shows `· 1 day after since`;
  - picking `8 hours` and then `now` for `since` moves `until`;
  - `w` writes a file that passes `idiot assertion check`.
- [ ] 4.2 Run `openspec validate --all`.
