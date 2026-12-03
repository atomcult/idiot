## MODIFIED Requirements

### Requirement: Defaults from the environment
The writer SHALL default:
- `authority-id`, `brand-id` (model, system-user) and `account-id`
  (validation set) to the account ID behind the credential (the active
  one, or `--cred <name>`);
- `series` to `16`;
- a model's `architecture` to `--arch`, else `UBUNTU_STORE_ARCH`, else the
  host's;
- a model's `store` to `UBUNTU_STORE_ID`, leaving `store` out when the
  global store is active;
- `timestamp` (model, validation set) and a system-user's `since` to the
  current UTC time, and `until` to one year after `since`.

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

`authority-id` SHALL NOT be asked for in plain mode: it SHALL be the
given value (`--set`, or read from the file being edited), else equal to
`brand-id` (model, system-user) or `account-id` (validation set). When
`brand-id` changes and `authority-id` was equal to it and wasn't given,
`authority-id` SHALL change with it.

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
- `brand-id`, `authority-id` and a validation set's `account-id`: the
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
