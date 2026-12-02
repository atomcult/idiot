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
account ID, with the active credential's account first. Expired
credentials SHALL NOT be offered. When the account picked belongs to a
saved credential other than the one in use, the writer SHALL use that
credential for its store lookups from then on, say so on stderr, look up
again when writing the snaps already looked up, and warn when that
credential is paired with a different store from the active one.

When `brand-id` changes and `authority-id` was equal to it and wasn't
given (`--set`, or read from the file being edited), `authority-id` SHALL
change with it.

#### Scenario: Brand from the credential
- **WHEN** the active credential belongs to account `abcDEF123` and the user runs `idiot assertion new model`
- **THEN** the `authority-id` and `brand-id` prompts both default to `abcDEF123`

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

### Requirement: The draft sheet
The draft sheet SHALL be a screen of idiot's full-screen terminal UI that
shows the whole draft at once:
- the headers of its type, one per row, each showing its value, or
  `(required)` or `(optional)` when it has none;
- for a model or validation set, a table of its snaps showing name,
  channel, and for a model its type or role, or for a validation set its
  presence and revision.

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
- whether a model is Ubuntu Core or classic;
- a validation set's next revision or new sequence;
- a system-user's models (the saved models of its brand);
- a system-user's ssh keys (the public keys in `~/.ssh`);
- `brand-id`, `authority-id` and a validation set's `account-id`: the
  saved credentials' accounts (`<account id>  <credential>  <store>`),
  loaded in the background like the snaps menu, accepting a typed account
  ID. A credential whose account isn't cached yet SHALL be looked up
  while the menu is open; an expired one SHALL be shown dim and can't be
  chosen.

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
