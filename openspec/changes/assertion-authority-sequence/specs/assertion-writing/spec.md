# Spec Delta

## MODIFIED Requirements

### Requirement: Defaults from the environment
The writer SHALL default:
- `authority-id`, `brand-id` (model, system-user) and `account-id`
  (validation set) to the account ID behind the credential (the active
  one, or `--cred <name>`);
- `series` to `16`, the only series there is: it SHALL NOT be asked for,
  and the draft sheet SHALL show it dim and not editable while it is
  `16` (one that isn't, from a file, can be put right there);
- a model's `architecture` to `--arch`, else `UBUNTU_STORE_ARCH`, else the
  host's;
- a model's `store` to `UBUNTU_STORE_ID`, leaving `store` out when the
  global store is active;
- `timestamp` (model, validation set) to the current UTC time;
- a system-user's `since` to one hour before the current UTC time (so a
  device whose clock is a little behind still accepts it), and `until`
  to one day after `since` (see "System-user validity").

With no credential it SHALL still work, without account defaults: those
headers SHALL be asked for, or be required with `--set` when there is no
terminal. A credential SHALL be used only to read the account ID and to
see the store as that account does. For a saved credential that has a
cached account (from `idiot auth status`) and hasn't expired, the writer
SHALL take the account ID from the cache without asking the store;
otherwise it SHALL ask the store.

The writer SHALL offer the saved credentials' accounts for `brand-id`
(model, system-user) and `account-id` (validation set): in the draft sheet
as a menu (see "The draft sheet"), and in plain mode on a terminal, when
more than one credential is saved, as a picker that also accepts a typed
account ID, with the active credential's account first. Every saved
credential that hasn't expired SHALL be listed, each with its own
credential and store, even when two belong to the same account. A
credential whose account is only known from a stale cache (see `idiot
auth list --tsv`) SHALL be offered marked `not checked`; one whose account
isn't known at all SHALL be listed as `account unknown` with the reason
the store gave, and SHALL NOT be choosable. Expired credentials SHALL NOT
be offered in plain mode. When the active credential's account is only
known from a stale cache and the store can't say, the writer SHALL use
the stale account as the default, saying on stderr that it wasn't
checked. When the account picked belongs to a
saved credential other than the one in use, the writer SHALL use that
credential for its store lookups from then on, say so on stderr, look up
again when writing the snaps already looked up, and warn when that
credential is paired with a different store from the active one.

`authority-id` SHALL NOT be asked for, in plain mode or in the draft
sheet: it SHALL follow the type's account header, `brand-id` (model,
system-user) or `account-id` (validation set, confdb schema), and SHALL
change with it. It SHALL follow from the start whatever that header
holds, including nothing: with no account to default from,
`authority-id` SHALL be left out until the account header has a value,
and SHALL never be written empty. This SHALL also hold when editing a
file whose `authority-id` equals its account header, or that has none.

`authority-id` SHALL stop following only when it is given (`--set
authority-id=<id>`, even with the account header's own value), when the
file being edited holds another value than its account header, or when
the user sets another value in the editor. It SHALL then keep that
value (see "Checking an assertion" for what is said about it).

#### Scenario: Brand from the credential
- **WHEN** the active credential belongs to account `abcDEF123` and the user runs `idiot assertion new model`
- **THEN** the `brand-id` prompt defaults to `abcDEF123`, `authority-id` isn't asked for, and the model's `authority-id` is `abcDEF123`

#### Scenario: Brand store active
- **WHEN** `UBUNTU_STORE_ID` is `acme-store-id` and the user writes a model accepting the defaults
- **THEN** the model's `store` header is `acme-store-id`

#### Scenario: Global store active
- **WHEN** no store is active and the user writes a model accepting the defaults
- **THEN** the model has no `store` header

#### Scenario: Cached account
- **WHEN** the active credential `work` has a cached account `abcDEF123`, hasn't expired, and the user runs `idiot assertion new model`
- **THEN** `brand-id` defaults to `abcDEF123` without a `whoami` request to the store

#### Scenario: Another saved login as the brand
- **WHEN** credentials `work` (account `abcDEF123`, active) and `acme` (account `xyzACME99`) are saved, and the user picks `xyzACME99` for `brand-id` in a model's sheet
- **THEN** `brand-id` and `authority-id` are both `xyzACME99`, stderr says the store lookups use `acme`, and the snaps are looked up with `acme` when writing

#### Scenario: Authority given separately
- **WHEN** the user runs `idiot assertion new model --set authority-id=canonical` and then picks another account for `brand-id`
- **THEN** `authority-id` stays `canonical`

#### Scenario: Two logins for one account
- **WHEN** credentials `lauren` and `admin` are both saved for account `614iAngR4rHH2bVbZO4LNL85289fPJkG`, and the user opens the menu for `brand-id`
- **THEN** both are listed with that account, each with its own credential and store

#### Scenario: An account that can't be looked up
- **WHEN** credential `admin` has no cached account and the store refuses it while the menu for `brand-id` is open
- **THEN** `admin` is listed dim as `account unknown` with `rejected`, and can't be chosen

#### Scenario: A stale account offered
- **WHEN** credential `work` was saved again after its account `abcDEF123` was cached, and the store can't be asked
- **THEN** the menu offers `abcDEF123` for `work`, marked `not checked`

#### Scenario: A short-lived system-user by default
- **WHEN** at 2026-12-03T10:00:00Z the user runs `idiot assertion new system-user` and accepts the defaults
- **THEN** the draft's `since` is `2026-12-03T09:00:00Z` and its `until` is `2026-12-04T09:00:00Z`

#### Scenario: Authority with no account to start from
- **WHEN** no credential gives an account, the user runs `idiot assertion new model` on a terminal and enters `abcDEF123` for `brand-id`
- **THEN** the draft's `authority-id` is `abcDEF123`, and no problem is reported for `authority-id`

#### Scenario: Authority follows when editing
- **WHEN** the user runs `idiot assertion edit kiosk.json`, whose `brand-id` and `authority-id` are both `abcDEF123`, and picks `xyzACME99` for `brand-id`
- **THEN** `authority-id` is `xyzACME99` too

### Requirement: Validation-set sequences
For a validation set, the writer SHALL ask for `name` (lowercase letters
and digits, with single `-` between them). A validation set written with
`new` SHALL be either a new sequence or a new revision of the store's
latest sequence, never both:
- a new sequence: `sequence` one more than the latest the store has for
  that account and name, and no `revision`;
- a new revision: `sequence` the store's latest, and `revision` one more
  than the store's for that sequence.

The writer SHALL offer that choice whenever `sequence` isn't given,
defaulting to a new sequence: in the draft sheet as a row (see "The
draft sheet"), and in plain mode on a terminal as a question once the
name is known, asked only when the store has that name. Without a
terminal it SHALL write a new sequence. When the store has no validation
set of that account and name, or can't be asked, both choices SHALL give
sequence `1` with no `revision`; when it couldn't be asked, stderr SHALL
say so. stderr SHALL say which was written, with its numbers.

When `sequence` is given (`--set sequence=<n>`) and `revision` isn't,
and the store has that sequence, `revision` SHALL be one more than the
store's, and stderr SHALL say so. The writer SHALL fill `timestamp`.

#### Scenario: Next sequence
- **WHEN** the store's latest `abcDEF123/base-set` is sequence 3 and the user writes a validation set named `base-set`, accepting the defaults
- **THEN** the draft has `sequence` `4` and no `revision`

#### Scenario: New name
- **WHEN** the store has no validation set `abcDEF123/new-set`
- **THEN** the draft has `sequence` `1` and no `revision`, and plain mode doesn't ask which to write

#### Scenario: A new revision of the latest sequence
- **WHEN** the store's latest `abcDEF123/base-set` is sequence 3 at revision 1, and the user chooses a new revision
- **THEN** the draft has `sequence` `3` and `revision` `2`, and stderr says revision 2 of sequence 3 was written

#### Scenario: A given sequence the store has
- **WHEN** the store has `abcDEF123/base-set` sequence 2 at revision 4 and the user runs `idiot assertion new validation-set --set name=base-set --set sequence=2 --no-edit`
- **THEN** the draft has `sequence` `2` and `revision` `5`, and stderr says the store has sequence 2 at revision 4

#### Scenario: Without a terminal
- **WHEN** the store's latest `abcDEF123/base-set` is sequence 3 and `idiot assertion new validation-set --set name=base-set` runs without a terminal
- **THEN** the draft has `sequence` `4` and no `revision`

### Requirement: Checking an assertion
`idiot assertion check <file.json|->` SHALL check an unsigned model,
system-user or validation-set assertion against the rules snapd applies
when it signs, and print each problem on stderr, naming the header (and
the snap, for a snap entry). Errors SHALL make it exit 1, and warnings
alone SHALL leave it at 0. It SHALL make no network request. The rules
SHALL include:
- the type's required headers;
- `series` equal to `16` in every type that has one (a system-user's:
  the list holding only `16`);
- the name rules for `model`, a validation set's `name`, snap names and
  `username`;
- `grade` and `storage-safety` values;
- for a model with a `base`, the extended `snaps` header, with no repeated
  snap name or ID, essential snaps without `presence` or `modes`, an `id`
  on every snap unless the grade is `dangerous`, and `default-channel`
  with a track;
- an Ubuntu Core model's exactly one gadget and one kernel; a classic
  model's at most one of each, a kernel only with a gadget;
- `distribution` in a classic model with `snaps`, matching an os-release
  ID (lowercase letters, digits, `.`, `_` and `-`), and in no other model;
- no `kernel` or `base` header in a classic model without `snaps`;
- `classic: true` only for app snaps, and only in a classic model;
- snap `type` and `presence` values;
- a validation set's revisions and presences, and its snaps' components:
  no revision on an `invalid` component, and a revision on every other
  component exactly when its snap has one;
- a system-user's email form, password hash form, `until` after `since`,
  at most 365 days when `models` is empty, `serials` only with exactly one
  model, and the `format` its headers need;
- scalars that aren't strings.

An `authority-id` that differs from the type's account header
(`brand-id`, or `account-id` for a validation set or confdb schema)
SHALL be a warning, not an error: it SHALL name both IDs and say that
snapd refuses to sign one today. An empty `authority-id` SHALL stay an
error.

Unless `--no-edit` is given, `new` and `edit` SHALL open the draft in the
user's editor (`VISUAL`, `EDITOR`, then `editor`, then `vi`), check it on
save, and reopen it with the problems listed until it passes or the user
declines. Nothing SHALL be written to the destination while the draft has
errors.

#### Scenario: Missing track
- **WHEN** a model's `pc` entry has `"default-channel": "stable"` and the user runs `idiot assertion check kiosk.json`
- **THEN** stderr names `pc` and says `default-channel` must give a track, and the command exits 1

#### Scenario: Missing ID in a signed model
- **WHEN** a `signed` model lists a snap without `id`
- **THEN** `check` reports that `id` is mandatory for a `signed` model, naming the snap, and exits 1

#### Scenario: Global system-user too long
- **WHEN** a system-user with no `models` has `until` 400 days after `since`
- **THEN** `check` reports that `until` can be at most 365 days after `since` when no models are given

#### Scenario: Classic model without a distribution
- **WHEN** a model with `classic` `true` and a `snaps` list has no `distribution` and the user runs `idiot assertion check desk.json`
- **THEN** stderr says `distribution` is required in a classic model, and the command exits 1

#### Scenario: Distribution in an Ubuntu Core model
- **WHEN** a model without `classic` has `"distribution": "ubuntu"`
- **THEN** `check` reports that `distribution` is only for classic models, and exits 1

#### Scenario: Classic kernel without a gadget
- **WHEN** a classic model's `snaps` lists `pc-kernel` and no gadget
- **THEN** `check` reports that a classic model can list a kernel only with a gadget, and exits 1

#### Scenario: Classic model without kernel or gadget
- **WHEN** a classic model's `snaps` lists `snapd`, its base and app snaps, with `distribution` `ubuntu`
- **THEN** `check` reports no error

#### Scenario: Old-style classic model with a kernel
- **WHEN** a model with `classic` `true` and no `snaps` list has a `kernel` header
- **THEN** `check` reports that `kernel` can't be given in a classic model without `snaps`, and exits 1

#### Scenario: Component revision in a validation set
- **WHEN** a validation set's snap `app` has `revision` `12` and its component `app+extra` has no revision and presence `required`
- **THEN** `check` names `app+extra` and says it needs a revision since its snap has one, and exits 1

#### Scenario: Revision on an invalid component
- **WHEN** a component has `presence` `invalid` and a `revision`
- **THEN** `check` names the component and says an invalid component can't have a revision, and exits 1

#### Scenario: Another series
- **WHEN** a model has `"series": "18"` and the user runs `idiot assertion check kiosk.json`
- **THEN** stderr says `series` must be 16, the only series there is, and the command exits 1

#### Scenario: Another authority
- **WHEN** a model has `"brand-id": "abcDEF123"` and `"authority-id": "canonical"` and the user runs `idiot assertion check kiosk.json`
- **THEN** stderr warns that `authority-id` `canonical` isn't the brand `abcDEF123` and that snapd refuses to sign one today, and the command exits 0

#### Scenario: Fixing in the editor
- **WHEN** the user saves a draft with an error and chooses to edit again
- **THEN** the editor reopens with the problem listed, and the destination is written only once the draft passes

### Requirement: The draft sheet
The draft sheet SHALL be a screen of idiot's full-screen terminal UI that
shows the whole draft at once:
- the headers of its type, one per row, each showing its value, or
  `(required)` or `(empty)` when it has none, with `*` after the label
  of a header that may be left out (required is the default, and the
  pane's title is only the legend `* optional`, the top line naming the
  type);
- for a model or validation set, a table of its snaps showing name,
  channel, and for a model its type or role (left out when it is the
  snap's own name), with `*` after the name of an optional snap, or for
  a validation set its presence and revision.

The pane beside it SHALL show what the highlighted row doesn't already
say: a header's value only when the row cuts it short or it is a list;
for a snap, its fields other than those its row shows (its ID, a model
snap's presence); then the row's problems. A value the writer sets when
writing SHALL say so once, on its row. The footer SHALL list the keys
for the highlighted row; the snaps table's heading SHALL NOT repeat
them. `?` SHALL list only the keys that apply to the draft's type: no
snap keys for a system-user, the account header the type has, and
`invalid` presence only for a validation set.

Values given with `--set`, `--add`, `--snap` or `--from`, or read from the
file being edited, SHALL be shown as given.

The sheet SHALL check the draft with the rules of `idiot assertion check`
when it opens and after every change. It SHALL mark each row that has a
problem (✗ for an error, ! for a warning), show the highlighted row's
problems in full, and show the number of errors and warnings in its top
line.

Enter on a header SHALL edit it in place, with its current value
selected. A header with fixed choices SHALL offer them in a menu instead:
- `grade`;
- whether a model is Ubuntu Core or Classic;
- a model's `base`: Canonical's bases, newest first (`core26` to
  `core16`; `core26` to `core20` for a classic model), with no typed
  value;
- a validation set's next revision or new sequence;
- a system-user's models (the saved models of its brand);
- a system-user's ssh keys (the public keys in `~/.ssh`);
- `brand-id` and a validation set's `account-id`: the
  saved credentials' accounts (`<account id>  <credential>  <store>`),
  loaded in the background like the snaps menu, accepting a typed account
  ID. A credential whose account isn't cached yet, or is cached from
  before the credential was saved again, SHALL be looked up while the
  menu is open; one the store can't resolve SHALL stay listed (see
  "Defaults from the environment"); an expired one SHALL be shown dim
  and can't be chosen.

In the snaps table:
- `a` SHALL add a snap, offering the snaps the credential sees in the
  active store and accepting a typed name;
- Enter on a snap's channel SHALL offer only the channels with a revision
  for the target architecture;
- `d` SHALL remove a snap;
- `p` SHALL change a snap's presence: for a model, between `required` and
  `optional`; for a validation set, from `required` to `optional` to
  `invalid` and back to `required`, with `invalid` dropping the revision.
  On a model's essential snap, `p` SHALL change nothing and say the snap
  is always required. The presence chosen SHALL hold when the writer
  fills the snap in from the store.

Picking a model's base SHALL re-propose its essential snaps in the
sheet at once, as "Model essentials" proposes them for that base:
- a snap still as the old base proposes it (that name in that channel)
  SHALL be replaced by the new base's proposal, or removed when the new
  base has none (`console-conf` before `core24`); a `console-conf` a
  pick removed SHALL come back with a later pick of a base that proposes
  it;
- any other gadget, kernel or base snap (one the user picked another
  channel for, or gave) SHALL be kept; when its channel's track isn't
  the new base's, the sheet SHALL warn on it;
- picking `core16` or `core18` SHALL show the draft in the old format
  (a `gadget` and a `kernel` row, `required-snaps`, no snaps table and
  no `grade`), and picking `core20` or later from there SHALL bring the
  snaps table back, with the gadget and kernel as snaps and `grade`
  `signed`.

Values the writer fills in from the store or derives (`id`, `type`,
`revision`, a default `sequence`, `timestamp`, `format`) SHALL be shown
dim and SHALL NOT be editable in the sheet.

The sheet SHALL open without waiting for the store to look up the snaps
the writer proposes; only the account ID may be asked for first (see
"Defaults from the environment"), and snaps given with `--snap`, whose
types decide which essential snaps are still missing, all in one lookup
run. While it is open, the writer SHALL look up the snaps still
to be looked up in the background, one after another, and writing SHALL
use those answers. A channel menu for a snap already looked up SHALL use
that answer instead of asking the store again.

`w` SHALL write the draft. While it has an error it SHALL refuse, saying
how many errors remain. An error that the writer's store lookups may
settle (on a snap still to be looked up, or a model's list of snaps while
one is) SHALL be marked … instead of ✗ and SHALL NOT keep `w` from
writing; if it remains after the lookups, the sheet opens again with it. After `w` the writer SHALL look up what the store
fills in. If the store reports a problem (a snap it doesn't show in a
model that isn't dangerous, or no revision in a channel), the sheet SHALL
open again with that problem marked on the snap, and nothing is written
until the problem is fixed.

`e` SHALL open the draft in `$VISUAL`, `$EDITOR`, `editor` or `vi`, then
return to the sheet with the edited draft, checked again.

Escape SHALL cancel, asking first when the draft was changed. Cancelling
writes nothing and exits zero.

For a system-user, the sheet SHALL only record whether to set a password.
The writer SHALL ask for the password after the sheet closes, on the
terminal with echo off, as in plain mode. The password SHALL never be
shown in the sheet or passed to it.

When editing (`idiot assertion edit`):
- the sheet SHALL show the values from the file;
- a model's `revision` SHALL already be raised by one, showing the
  file's revision beside it, and can be set back;
- a validation set SHALL offer "next revision" or "new sequence" as a
  choice, defaulting to the next revision.

For a new validation set whose `sequence` wasn't given, the sheet SHALL
show the same choice as one row, defaulting to a new sequence, and
SHALL show `sequence` and `revision` dim, following it. While the
account and name are as they were when the store was last asked, the
choices SHALL carry their numbers (`new sequence 4`, `revision 2 of
sequence 3`); after either changes in the sheet they SHALL read `new
sequence` and `new revision of the latest sequence`, and the numbers
SHALL be settled when writing. When the store has no set of that name,
the row SHALL show `sequence 1 (new)` and offer no choice.

The sheet SHALL check the draft again after every change to it,
including a choice that leaves a value as it was, so a row's mark and
the pane never show a problem the draft no longer has.

#### Scenario: Whole draft at once
- **WHEN** the user runs `idiot assertion new model` on an 80×24 terminal
- **THEN** the sheet shows `model` as required, `base` as `core26`, `grade` as `signed`, and the gadget and kernel snap rows to fill in, with the error count in the top line

#### Scenario: Live problem marks
- **WHEN** the user sets `grade` to `secured` in a model whose `storage-safety` is `prefer-encrypted`
- **THEN** the `storage-safety` row is marked ✗ straight away, the error count in the top line goes up, and highlighting the row shows the problem in full

#### Scenario: Only released channels
- **WHEN** the user opens the channel menu for `pc` in an arm64 model
- **THEN** the menu lists only the channels where `pc` has an arm64 revision

#### Scenario: Writing refused with errors
- **WHEN** the draft has two errors and the user presses `w`
- **THEN** nothing is written, the sheet stays open, and it says two errors remain

#### Scenario: A store problem reopens the sheet
- **WHEN** the user adds `my-app`, which the store doesn't show, to a `signed` model and presses `w`
- **THEN** the sheet opens again with `my-app` marked ✗, suggesting `idiot store check my-app`, and nothing is written

#### Scenario: Through the editor
- **WHEN** the user presses `e`, adds `"display-name": "Kiosk"` in the editor and saves
- **THEN** the sheet shows `display-name` as `Kiosk`, checked again

#### Scenario: Cancelled
- **WHEN** the user changes `model` to `kiosk` and presses Escape, then confirms
- **THEN** nothing is written, and the command exits zero saying nothing was written

#### Scenario: Revision raised when editing
- **WHEN** the user runs `idiot assertion edit kiosk.json` on revision 2 and writes without changing anything
- **THEN** `kiosk.json` has `"revision": "3"` and a new `timestamp`

#### Scenario: Password outside the sheet
- **WHEN** the user marks a password to be set in a system-user's sheet and presses `w`
- **THEN** the sheet closes, the writer asks for the password twice with echo off, and the draft holds only its hash

#### Scenario: Optional from the sheet
- **WHEN** the user highlights `console-conf` in a model's sheet, presses `p`, then `w`
- **THEN** the written model has `console-conf` with `"presence": "required"`

#### Scenario: Presence on an essential snap
- **WHEN** the user highlights `pc` in a model's sheet and presses `p`
- **THEN** nothing changes, and the sheet says `pc` is an essential snap and always required

#### Scenario: Opens before the lookups
- **WHEN** the user runs `idiot assertion new model` on a terminal with a cached account
- **THEN** the sheet opens before any snap lookup finishes, showing the proposed snaps as still to be looked up

#### Scenario: Proposed kernel with no revision
- **WHEN** the user writes an armhf core26 model in the sheet and `pi-kernel` has no armhf revision in `26/stable`
- **THEN** pressing `w` reopens the sheet with `pi-kernel` marked, listing the channels where it has an armhf revision, and nothing is written

#### Scenario: Optional headers marked
- **WHEN** the user runs `idiot assertion new model` on a terminal
- **THEN** `display-name` shows `*` after its label and `(empty)`, and `model` shows no `*` and `(required)`

#### Scenario: Optional snaps marked
- **WHEN** a model's sheet has `console-conf` with presence `optional` and `pc` required
- **THEN** `console-conf`'s row shows `*` after its name and `pc`'s doesn't

#### Scenario: Series can't be changed
- **WHEN** the user presses Enter, or `d`, on `series` in a new model's sheet
- **THEN** nothing is edited or removed, and the sheet says `series` is always 16

#### Scenario: Revision or sequence for a new validation set
- **WHEN** the store's latest `abcDEF123/base-set` is sequence 3 at revision 1 and the user runs `idiot assertion new validation-set --set name=base-set`
- **THEN** the sheet has a row showing `new sequence 4`, whose menu also offers `revision 2 of sequence 3`, and picking that shows `sequence` `3` and `revision` `2` dim

#### Scenario: The name changed in the sheet
- **WHEN** the user changes the name to `other-set` in that sheet
- **THEN** the row shows `new sequence` without a number, and the number is settled when writing

#### Scenario: Nothing said twice
- **WHEN** the user highlights `brand-id` (value `abcDEF123`) and then `timestamp` in a model's sheet
- **THEN** the pane beside shows neither value again, and `timestamp`'s row alone says it is set when writing

#### Scenario: Help for the type
- **WHEN** the user presses `?` in a system-user's sheet
- **THEN** the keys listed don't mention snaps or presence

#### Scenario: Base from a menu
- **WHEN** the user presses Enter on `base` in an Ubuntu Core model's sheet
- **THEN** a menu offers `core26`, `core24`, `core22`, `core20`, `core18` and `core16`, and nothing else can be typed

#### Scenario: A new base re-proposes the essentials
- **WHEN** the user picks `core24` for a new amd64 model that had `core26`, without having changed its snaps
- **THEN** the snaps table shows `core24`, `pc` and `pc-kernel` in `24/stable`, and `console-conf` in `24/stable`, and no `core26`

#### Scenario: A snap the user chose is kept
- **WHEN** the user has picked `26/edge` for `pc-kernel`, then picks `core24`
- **THEN** `pc-kernel` keeps `26/edge` and is marked with a warning that its track isn't the base's

#### Scenario: To the old format and back
- **WHEN** the user picks `core18` for a new amd64 model, then picks `core26`
- **THEN** after `core18` the sheet shows `gadget` `pc=18` and `kernel` `pc-kernel=18` with no snaps table or `grade`; after `core26` the snaps table is back with `pc` and `pc-kernel` in `26/stable`, and `grade` is `signed`

### Requirement: Readable values in the draft sheet
The draft sheet SHALL show values for a person to read, and SHALL write
them exactly as the assertion needs them.

Times (a system-user's `since` and `until`, and a `timestamp`):
- A row SHALL show the time as `<weekday> <day> <month> <year>, <hh:mm>
  UTC` (for example `Fri 4 Dec 2026, 09:00 UTC`), adding `:ss` only when
  the seconds aren't zero. A row too narrow for it SHALL drop the
  weekday and comma (`4 Dec 2026 09:00 UTC`).
- The side pane SHALL show the exact RFC 3339 value for the highlighted
  time.
- Typing a time SHALL still accept what it accepted before. The written
  draft SHALL hold RFC 3339 times.

Accounts (`brand-id`, `authority-id`, `account-id`):
- A row SHALL add a dim note with the account's store username and the
  saved credential it belongs to (`lauren-brock (work)`), when a saved
  credential's cached account status has that account. Several
  credentials for one account SHALL be named together (`lauren-brock
  (work, admin)`).
- An account ID that no saved credential's cached status has SHALL be
  noted `not a saved login`.
- The account menu SHALL show each account's username beside its ID.
- The names SHALL come only from cached account status, with no store
  request of their own.

`authority-id`:
- While `authority-id` follows the type's account header (see "Defaults
  from the environment"), its row SHALL show `same as brand-id` (or
  `same as account-id`) as its value, dim, with the ID in the side pane
  once there is one. The row SHALL NOT be editable and SHALL have no
  menu: Enter on it SHALL say that it follows that header, and that
  `--set authority-id=<id>` or the editor (`e`) sets another.
- An `authority-id` that doesn't follow SHALL show its ID, with the
  checker's warning when it differs from the account header. Removing
  it (`d`) SHALL make it follow the account header again.

#### Scenario: A readable until
- **WHEN** a system-user's `until` is `2026-12-04T09:00:00Z`, on a terminal wide enough for it
- **THEN** its row shows `Fri 4 Dec 2026, 09:00 UTC` (`4 Dec 2026 09:00 UTC` on a narrower one), the side pane shows `2026-12-04T09:00:00Z`, and the written draft has `"until": "2026-12-04T09:00:00Z"`

#### Scenario: Seconds shown only when set
- **WHEN** a model's `timestamp` is `2026-12-03T17:30:22Z`, on a wide terminal
- **THEN** its row shows `Thu 3 Dec 2026, 17:30:22 UTC`

#### Scenario: Whose account
- **WHEN** saved credentials `work` and `admin` both have cached account `abcDEF123` with username `lauren-brock`, and the draft's `brand-id` is `abcDEF123`
- **THEN** the `brand-id` row notes `lauren-brock (work, admin)`

#### Scenario: An unknown account
- **WHEN** the draft's `brand-id` is `zzz999` and no saved credential has that account cached
- **THEN** the `brand-id` row notes `not a saved login`

#### Scenario: Authority shown as linked
- **WHEN** a new model's `brand-id` and `authority-id` are both `abcDEF123`
- **THEN** the `authority-id` row shows `same as brand-id`

#### Scenario: No menu for the authority
- **WHEN** the user presses Enter on `authority-id` in a new model's sheet
- **THEN** no menu opens, and the sheet says `authority-id` follows `brand-id` and names `--set authority-id=<id>` and `e`

#### Scenario: Unlinking and linking again
- **WHEN** a model's sheet was opened with `--set authority-id=canonical`, and the user presses `d` on `authority-id` and then changes `brand-id` to `xyzACME99`
- **THEN** `authority-id` stays `canonical` until `d`, shows `same as brand-id` after it, and the draft's `authority-id` is `xyzACME99`

#### Scenario: Given authority not linked
- **WHEN** the user runs `idiot assertion new model --set authority-id=abcDEF123` and the brand is also `abcDEF123`
- **THEN** the `authority-id` row shows `abcDEF123` marked given, and it doesn't follow a later `brand-id` change

### Requirement: Confdb schemas
A confdb-schema draft SHALL hold `account-id`, `authority-id`, `name`, an
optional `summary`, `views`, `timestamp`, an optional `revision`, and
`storage`: the schema of the body. `views` and `storage` keep their JSON
form, so the values inside `storage` may be numbers, booleans or lists as
snapd's schema allows. `account-id` SHALL default as a validation set's
does (see "Defaults from the environment"), and `authority-id` SHALL
follow it as for the other types.

`--views <file>` and `--storage <file>` SHALL read those parts from JSON
files. On a terminal without them, plain mode SHALL open `views` and
`storage` in the editor after the headers, starting from one example view
and its storage; without a terminal, a new confdb schema SHALL need both
files, or `--from`/`--from-store`.

`idiot assertion check` SHALL check a confdb-schema draft for:
- a `name` and view names of lowercase letters, digits and single hyphens,
  starting with a letter;
- at least one view, each with a non-empty `rules` list, and an optional
  `summary`;
- each rule (and each rule in its `content`) with a `storage` string, an
  optional non-empty `request` string, and an optional `access` of `read`,
  `write` or `read-write`;
- `storage` as a JSON object with a `schema` entry.

An `authority-id` that isn't the `account-id` SHALL be warned about as
for the other types (see "Checking an assertion").

Deeper rules (types in the storage schema, paths that match it,
placeholders) are snapd's: `idiot assertion sign` SHALL pass `storage` to
`snap sign` as the body `{"storage": …}`, and when snapd refuses it, SHALL
show snapd's message and write nothing.

#### Scenario: A confdb schema from files
- **WHEN** the user runs `idiot assertion new confdb-schema --set name=network --views views.json --storage storage.json --no-edit -o -` with stdin not a terminal, and the credential's account is `my-brand`
- **THEN** stdout holds a draft with `"type": "confdb-schema"`, `"account-id": "my-brand"`, `"authority-id": "my-brand"`, `"name": "network"`, the views from `views.json` and the storage from `storage.json`

#### Scenario: Missing parts without a terminal
- **WHEN** the user runs `idiot assertion new confdb-schema --set name=network --no-edit` with stdin not a terminal and no `--views`
- **THEN** the command fails saying the views are needed (`--views <file>`), and writes nothing

#### Scenario: A bad access value
- **WHEN** a view rule has `"access": "readwrite"`
- **THEN** `check` names the rule and says access is `read`, `write` or `read-write`, and exits 1

#### Scenario: Signed with its body
- **WHEN** the user signs a valid confdb-schema draft
- **THEN** the signed assertion's body is `{"storage": …}` with the draft's storage, and `idiot assertion push` accepts it

#### Scenario: snapd refuses the schema
- **WHEN** a view rule's `storage` path names an entry the storage schema doesn't have, and the user signs the draft
- **THEN** the command shows snapd's message about that path, and writes nothing
