# Design

## Context

See proposal.md for why. What was found in the code (2026-12-05):

- sh (`as_account_headers`) sets `authority-id` to the account header's
  value. When no credential gives an account, that value is empty and
  the draft gets `"authority-id": ""`.
- The sheet links the two only when they are equal and present at open.
  An empty `authority-id` beside an absent `brand-id` isn't linked, so a
  brand typed afterwards leaves `authority-id` empty and the checker
  reports `must equal brand-id ('' isn't '<brand>')`. Reproduced with
  `idiot-helper draft check`.
- In the sheet's menu, the `same as <header>` choice returns before the
  re-check every other choice reaches, so the old problems stay shown.
- The checker has the equality rule three times (model and system-user,
  validation set, confdb schema), each an error.
- For `new validation-set`, sh computes the next sequence before the
  sheet and again after it (`as_sheet_derive`), because the name is
  usually typed in the sheet. `edit` computes both choices up front
  (`as_vs_next`: `r<TAB>seq<TAB>rev` and `s<TAB>seq<TAB>`) and the sheet
  shows them as the `@next` row.

## Goals / Non-Goals

**Goals:**

- `authority-id` can't end up different from the account header by
  accident, and a deliberate difference is allowed and visible.
- `new validation-set` can write either kind, and says which.
- No problem shown that the draft doesn't have.

**Non-Goals:**

- Starting a new revision from the store's content: that is `assertion
  edit` from the store, and stays there. `new` writes what the user
  lists.
- A store lookup from inside the sheet. The sheet stays a leaf.
- Changing `assertion sign`.

## Decisions

### 1. Following is a state, not "the values are equal"

The sheet settles whether `authority-id` follows once, when it opens
and again after the editor: it follows unless it was given (`--given`),
or the draft holds a non-empty value that isn't the account header's.
An empty or absent one follows, which is the case that failed before.
From then on following is a state, not a comparison: the sheet writes
`authority-id` from the account header on every change and leaves it
out when the header is empty (and doesn't mark it "required" then: the
account header's own mark says it). sh does the same in plain mode and
never writes an empty `authority-id`.

After the editor (`e`): a draft whose `authority-id` equals its account
header, or has none, follows; another value stops following.

*Alternative:* keep inferring from equality and treat "both empty" as
linked. Rejected: it keeps a second source of truth, and a given
`authority-id` equal to the brand must not follow (existing scenario
"Given authority not linked").

### 2. No menu; the escape hatches are `--set` and `e`

Every menu choice except "same as" leads to something snapd won't sign,
so the menu goes. Enter on the row says what it follows and how to set
another. `d` on a row that doesn't follow puts it back to following
(today `d` removes it and leaves "required").

*Alternative:* remove the row. Rejected: the header is in the assertion,
and the sheet shows the whole draft.

### 3. A differing authority is a warning

The three rules become warnings with one wording: `isn't the brand
('<a>' isn't '<b>'): snapd refuses to sign one today` (`account` for a
validation set and confdb schema). `is empty` stays an error from the
existing empty-scalar rule. `assertion sign` will still fail in `snap
sign` for such a draft; that failure is snapd's to report.

*Alternative:* keep the error. Rejected by Lauren: it is true today but
idiot shouldn't assume it always will be.

### 4. The sheet re-checks in one place

The menu commit function re-checks on every path out, by doing the
re-check in its caller (or a guard at the top), instead of once at the
bottom. A test asserts the problem list after the `d` path and after an
unchanged choice.

### 5. Revision or sequence in `new`

The choice is an intent, `s` (new sequence) or `r` (new revision of the
latest), settled into numbers by sh:

- Before the sheet, when account and name are known and the store has
  the name, sh passes the same two `next` lines `edit` passes, with `s`
  first. The sheet's existing `@next` row shows them; its default is the
  first line (today it is `r`; the order decides).
- When the name isn't known yet, or the user changes account or name in
  the sheet, the row offers the two intents without numbers. The sheet
  reports the intent in its result file (`next=r` or `next=s`).
- After the sheet, `as_sheet_derive` asks the store for that account and
  name and sets `sequence` and `revision` from the intent (replacing
  today's "next sequence" recomputation), and says what it wrote.
- Plain mode asks after the name, only when the store has it, with the
  question `edit` uses, `s` as the default.

`--set sequence=<n>` without `revision`: sh asks the store for that
sequence's revision (`as_store_vs_revision`, already there) and sets one
more, saying so. A sequence the store doesn't have gets no `revision`,
as today.

*Alternative:* a `--channels-cmd`-style command so the sheet can look up
numbers when the name changes. Rejected: a second background loader for
one row; settling when writing is what `new` already does for the
sequence.

### 6. Why the Rust parts stay in `idiot-helper`

Both pieces touched (the checker and the sheet) already live there for
the reasons the project settled: the checker ports snapd's rules, and a
full-screen UI can't be POSIX sh. Nothing new moves out of sh; the store
lookups stay in sh through `idiot-store`, and the sheet sees no
credential.

## Risks / Trade-offs

- [Someone relied on the `authority-id` menu] → `--set` and `e` remain;
  the row says so on Enter.
- [A warning lets a draft through that `snap sign` then refuses] → The
  warning says so. Before, the same draft couldn't be written at all.
- [Scripts that relied on `assertion check` exiting 1 for a differing
  authority] → Called out as breaking in the proposal; the warning is
  still on stderr.
- [The store can't be asked when settling the numbers] → As today for
  the sequence: `1`, with the existing "couldn't ask the store" warning;
  for `r` that means sequence 1 with no revision, said on stderr.
- [A new revision written by `new` replaces the sequence's snaps with
  only what was listed] → That is what a revision is; the stderr line
  names the sequence and revision, and README points to `assertion edit`
  for starting from the store's.
