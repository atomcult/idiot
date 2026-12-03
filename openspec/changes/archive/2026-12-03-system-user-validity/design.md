# Design

## Context

- **Defaults.** `share/assertion.sh` sets a system-user's defaults with
  `as_header since … "$(as_now)"` and
  `as_header until … "$(as_year_later …)"`. Plain mode asks both as
  free text, and the sheet edits them in place as text.
- **Checking.** The rules live in `tools/idiot-helper/src/draft.rs`
  (`rfc3339`, `time_header`, the 365-day rule). The sheet
  (`tools/idiot-helper/src/ui/draft.rs`) runs them after every change.
- **How the sheet is started.** sh runs `idiot-helper ui draft
  <draft.json> --type … --mode new|edit --given h,…`. Menus already
  accept typed values (`Menu.typed`), and `grade` and `@password` show
  how a header gets a menu (`menu_for`, `Purpose`).
- **Dates in sh.** sh has no portable date arithmetic: `date -d` is
  GNU-only.

## Goals / Non-Goals

**Goals:**
- One parser for lengths, dates and times, used by the sheet, plain mode
  and `--for`, so all three accept the same input.
- The sheet remembers whether `until` was set as a length, for the
  current session only.

**Non-Goals:**
- A calendar widget.
- Lengths for any header other than a system-user's `until`.
- Saving "this was a length" in the written file: an assertion holds
  only times.
- Changing what `check` accepts. A draft file still needs RFC 3339
  times. A length is resolved before it reaches the draft.

## Decisions

### 1. Time arithmetic lives in idiot-helper's draft module

There will be a new subcommand, `idiot-helper draft time <since> <value>`:
- With a length, it prints `since` plus the length.
- With a date or time, it prints that, normalised to RFC 3339 UTC.
- With anything else, it exits 1 with the "expected a length (8h, 3d,
  2w), a date or an RFC 3339 time" message.

With `<since>` set to `now`, it uses the current time, which gives sh
"an hour ago" (`draft time now -1h`) without `date -d`. Negative
lengths are accepted only on this internal path and are not offered to
users.

The same Rust functions (`parse_length`, `parse_when`, `fmt_rfc3339`)
back the sheet.

**Why Rust:** sh can't add hours to a time portably (BSD `date` differs,
and Ubuntu Core has GNU `date` but macOS doesn't), and draft.rs already
parses RFC 3339 times. Writing a formatter there is small: a
days-from-civil conversion with no new crate. **Alternative:**
`date -u -d "@$(( $(date +%s) + n ))"`. It was rejected because it is
GNU-only, and dates (`2026-12-12`) would still need parsing.

### 2. The sheet's until-follows-since state

`Sheet` gets `until_len: Option<i64>`, the length in seconds:
- **It is set** when a length is picked from the menu or typed, and
  passed on start by a new `ui draft --until-for <length>` option.
- **It is cleared** when a date or time is typed, when `e` edits the
  draft, or when `d` clears `until`.
- **When `since` changes** and `until_len` is set, `until` is
  recomputed.

sh passes `--until-for`:
- `1d` for a new draft whose `until` it defaulted;
- the `--for` value when `--for` was given;
- nothing when `until` was given or read from the file (edit), so those
  stay times.

**Alternative:** guess the state from whether `until - since` is a round
length. It was rejected because an edited file with a round length would
move unexpectedly.

### 3. The menus

`until` gets `Purpose::Until` and `since` gets `Purpose::Since`, both
typed. The length labels and keys are `1h`, `8h`, `1d`, `1w`, `30d` and
`365d`. The `365d` label says "1 year (the most without models)" when
`models` is empty, and otherwise "1 year". The menu highlights the
choice equal to `until_len`.

The `since` choices are computed when the menu opens:
- now minus an hour;
- today 00:00Z;
- now.

They are stored as times. A typed `since` goes through `parse_when`, and
a length typed there is refused.

### 4. The row annotation

`until`'s row gets the dim note `+<n unit>`, using the
largest unit that divides evenly (weeks, days, hours, minutes). For
example, 36 hours shows as `36 hours`, not `1.5 days`. A negative
difference shows nothing extra (a longer `· 1 day after since` was
tried first, but it cut the time short on the row): the check's "can't be before since"
error already covers it. `since` shows `<n unit> ago` or `in <n
unit>` relative to now, rounded down to the largest whole unit, and
nothing when it is within a minute of now. The annotation is dim, like
other derived text.

### 5. Plain mode and `--for`

- **Plain mode:** `as_header` gains an optional resolver. For `until`,
  the answer is passed through `draft time "<since>" "<answer>"`, and
  asked again on failure. For `since`, `draft time now "<answer>"`
  accepts dates and times; lengths there are refused, matching the
  sheet.
- **`--for`:** it is parsed in `cmd/assertion/new`. It is refused for
  other types and when `--set until=` is given. sh resolves it into
  `--set until=…` after `since` is known, and marks `until` as not to be
  asked in plain mode, while the sheet still shows it with
  `--until-for`.
- **Completion:** `--for` completes the fixed values `1h 8h 1d 1w 30d`.

## Risks / Trade-offs

- **A device clock more than an hour behind still fails.** That is
  acceptable: the menu offers "start of today", and the user can type
  any time.
- **A 1-day default may surprise someone** who expected the old year.
  The `until` row shows `+1 day` plainly, and the menu is
  one key away.
- **`until_len` is lost if the sheet closes and reopens** (after a store
  problem when writing). sh passes `--until-for` again only for a new
  draft whose `until` wasn't touched. Otherwise it reopens as a time,
  which is safe.
