## MODIFIED Requirements

### Requirement: Model essentials
For a model, the writer SHALL ask for `model`, `base` (default `core26`),
`grade` (`dangerous`, `signed` or `secured`; default `signed`) and an
optional `display-name`. The bases SHALL be Canonical's: `core16`,
`core18`, `core20`, `core22`, `core24` and `core26`; any other base
SHALL be refused, naming them. A classic model SHALL take `core20` or
later. For an Ubuntu Core model (see "Classic models"),
before asking for other snaps, it SHALL propose the essential snaps for
that base and architecture:
- `snapd` in `latest/stable`;
- the base in `latest/stable`;
- for amd64, `pc` and `pc-kernel`, and for arm64 and armhf, `pi` and
  `pi-kernel`, each in the base's track (`26/stable` for `core26`), each
  only when the store has a revision for the model's architecture in that
  channel;
- for a base of `core24` or later, `console-conf` in the base's track
  (`24/stable` for `core24`), with `presence` `optional`, only when the
  store has a revision for the model's architecture in that channel.

`console-conf` SHALL be proposed only for a new Ubuntu Core model that
isn't started from another assertion (`--from`, `--from-store`). On a
terminal it SHALL be asked like the essential snaps, with the proposal as
the default, and the answer `none` SHALL leave it out. Without a
terminal it SHALL be included unless `--no-snap console-conf` is given.
When the store has no revision for the architecture in that channel, it
SHALL be left out, saying so on stderr.

In the draft sheet these proposals SHALL NOT wait for the store: they
SHALL be shown as rows still to be looked up, and checked when writing.
A proposed gadget or kernel with no revision for the architecture SHALL
then reopen the sheet with its row marked, listing the channels that
have one; a proposed `console-conf` with no revision SHALL be left out,
with a note on stderr.

For any other architecture, and for a proposed gadget or kernel the store
has no revision of for the architecture in that channel, it SHALL ask for
the gadget or kernel with no default, saying on stderr which proposal had
no revision; without a terminal it SHALL fail naming the snap and the
channels that have a revision for the architecture, and write nothing. The user SHALL be able to replace each essential snap.
Essential snaps SHALL carry no `presence` or `modes`. Other snaps SHALL
default to `presence` `required`. A model SHALL be able to list validation
sets (`account-id`, `name`, optional `sequence`, `mode` `enforce` or
`prefer-enforce`).

A model on `core16` or `core18` SHALL be written in the old model format:
- no `snaps` list, no `grade` and no `storage-safety`;
- a `gadget` and a `kernel` header: for amd64 `pc` and `pc-kernel`, with
  the track as `=18` on `core18` (`pc=18`, `pc-kernel=18`) and no track
  on `core16`; for any other architecture asked for with no default, as
  above;
- every other snap, given or added, in `required-snaps` (names only:
  the old format has no channel or presence);
- `base` `core18` on `core18`, and no `base` header on `core16`.

No `console-conf` SHALL be proposed for either. Giving a snap a channel
or presence (`--snap name=channel`, `p`) in an old-format model SHALL be
refused, saying the old format can't hold them.

#### Scenario: Essentials for core24 on amd64
- **WHEN** the user writes an amd64 model with base `core24` and accepts the proposed essentials
- **THEN** `snaps` holds `pc` and `pc-kernel` with `default-channel` `24/stable`, and `core24` and `snapd` with `latest/stable`, none with `presence`, and `console-conf` with `default-channel` `24/stable` and `presence` `optional`

#### Scenario: An Ubuntu Core model is still the default
- **WHEN** the user runs `idiot assertion new model --no-edit -o -` without a terminal, with no `--classic` and no `classic` header given
- **THEN** the draft has no `classic` or `distribution` header, and lists a gadget and a kernel

#### Scenario: Other architecture
- **WHEN** the target architecture is `riscv64`
- **THEN** the writer asks for the gadget and the kernel without proposing one

#### Scenario: core26 by default
- **WHEN** the user writes an amd64 model without giving a base and accepts the proposed essentials
- **THEN** `base` is `core26`, and `snaps` holds `pc` and `pc-kernel` with `default-channel` `26/stable`, `core26` and `snapd` with `latest/stable`, and `console-conf` with `default-channel` `26/stable` and `presence` `optional`

#### Scenario: No revision for the architecture
- **WHEN** the user writes an armhf model with base `core26` on a terminal, and `pi-kernel` has no armhf revision in `26/stable`
- **THEN** stderr says `pi-kernel` has no armhf revision in `26/stable`, and the writer asks for the kernel with no default

#### Scenario: No revision without a terminal
- **WHEN** the same armhf model is written with `--no-edit` and no `--snap` for the kernel, without a terminal
- **THEN** the command fails naming `pi-kernel` and the channels where it has an armhf revision, and writes nothing

#### Scenario: console-conf left out
- **WHEN** the user runs `idiot assertion new model --no-edit --no-snap console-conf -o -` without a terminal for an amd64 core24 model
- **THEN** the draft has the essential snaps and no `console-conf`

#### Scenario: No console-conf before core24
- **WHEN** the user writes an amd64 model with base `core22`
- **THEN** `console-conf` is not proposed

#### Scenario: No console-conf from a template
- **WHEN** the user runs `idiot assertion new model --from kiosk.model` and `kiosk.model` has no `console-conf`
- **THEN** `console-conf` is not added

#### Scenario: core18 in the old format
- **WHEN** the user runs `idiot assertion new model --set model=old --set base=core18 --no-edit -o -` without a terminal for amd64
- **THEN** the draft has `"base": "core18"`, `"gadget": "pc=18"`, `"kernel": "pc-kernel=18"`, and no `snaps` or `grade`

#### Scenario: core16 has no base header
- **WHEN** the same command is run with `--set base=core16`
- **THEN** the draft has `"gadget": "pc"` and `"kernel": "pc-kernel"`, and no `base`, `snaps` or `grade`

#### Scenario: Other snaps in required-snaps
- **WHEN** the user writes a core18 model with `--snap my-app`
- **THEN** the draft has `"required-snaps": ["my-app"]`

#### Scenario: Not a Canonical base
- **WHEN** the user runs `idiot assertion new model --set base=bare --no-edit -o -`
- **THEN** the command fails naming the bases it takes, and writes nothing

### Requirement: The draft sheet
The draft sheet SHALL be a screen of idiot's full-screen terminal UI that
shows the whole draft at once:
- the headers of its type, one per row, each showing its value, or
  `(required)` or `(empty)` when it has none, with `*` after the label
  of a header that may be left out (required is the default, and the
  pane's title says `* optional`);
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
