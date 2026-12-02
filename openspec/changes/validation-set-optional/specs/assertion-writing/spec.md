## MODIFIED Requirements

### Requirement: Snaps from the store
For each snap in a model or validation set, the writer SHALL take the name
from `--snap`, or on a terminal from a picker. The picker offers the snaps
the credential sees in the active store and accepts a typed name. It SHALL
then take the channel from `--snap <name>=<channel>`, or on a terminal
from a picker of the snap's channels that have a revision for the target
architecture. It SHALL look the snap up in the active store for the target
architecture, as the credential sees it, and fill in:
- its `id`, for both types;
- for a model, its `type` from the store, and `default-channel` as the
  channel, written with a track (`latest/` added to a bare risk);
- for a validation set, its `revision` in that channel for the target
  architecture.

When the snap has a different revision in that channel for another
architecture, it SHALL say so on stderr, since a validation set's
revision holds for every architecture. A snap the store doesn't show SHALL
be left without an `id` in a `dangerous` model, with a note on stderr. In
any other model or validation set it SHALL be an error naming the snap and
suggesting `idiot store check <snap>`. A channel with no revision for the
target architecture SHALL be an error listing the channels that have one.
A validation-set snap's `presence` SHALL default to `required`.
`--snap <name>=invalid` SHALL mark it `invalid` with no revision.
`--snap <name>=optional` SHALL mark it `optional`: a snap being added
gets no revision (any revision is allowed), and a snap already in the
draft keeps the revision it has, if any. Giving an `optional` snap a
channel SHALL set its revision from that channel and keep it `optional`;
giving an `invalid` snap a channel SHALL make it `required`.

#### Scenario: IDs and types filled
- **WHEN** the user adds `pc-kernel` with channel `24/stable` to an amd64 model
- **THEN** its entry has `"name": "pc-kernel"`, `"id": "pYVQrBcKmBa0mZ4CCN7ExT6jH8rY1hza"`, `"type": "kernel"` and `"default-channel": "24/stable"`

#### Scenario: Revision from a channel
- **WHEN** the user runs `idiot assertion new validation-set --snap core24=latest/stable --arch amd64` and `core24`'s amd64 revision in `latest/stable` is 2307
- **THEN** the `core24` entry has `"revision": "2307"` and `"presence": "required"`

#### Scenario: Bare risk
- **WHEN** the user gives `--snap snapd=stable` for a model
- **THEN** the entry's `default-channel` is `latest/stable`

#### Scenario: Local snap in a dangerous model
- **WHEN** the model's grade is `dangerous` and the store doesn't show `my-app`
- **THEN** `my-app`'s entry has no `id`, and stderr says the ID was left out because the store doesn't show the snap

#### Scenario: Unknown snap in a signed model
- **WHEN** the model's grade is `signed` and the store doesn't show `my-app`
- **THEN** the writer reports an error naming `my-app` and suggesting `idiot store check my-app`, and writes nothing until the snap is removed or the grade changed

#### Scenario: Not released for the target
- **WHEN** the user gives `--snap pc=24/edge` and `pc` has no amd64 revision in `24/edge`
- **THEN** the writer fails listing the channels where `pc` has an amd64 revision

#### Scenario: Optional snap added
- **WHEN** the user runs `idiot assertion new validation-set --snap hello=optional`
- **THEN** the `hello` entry has its `id` and `"presence": "optional"`, and no `revision`

#### Scenario: Pinned snap made optional
- **WHEN** the draft has `core24` `required` at revision 2307 and the user runs `idiot assertion edit set.json --snap core24=optional`
- **THEN** the `core24` entry has `"presence": "optional"` and still `"revision": "2307"`

#### Scenario: A channel keeps an optional snap optional
- **WHEN** the draft has `hello` `optional` with no revision and the user runs `idiot assertion edit set.json --snap hello=latest/stable`
- **THEN** the `hello` entry has its revision in `latest/stable` and is still `"presence": "optional"`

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
- a system-user's ssh keys (the public keys in `~/.ssh`).

In the snaps table:
- `a` SHALL add a snap, offering the snaps the credential sees in the
  active store and accepting a typed name;
- Enter on a snap's channel SHALL offer only the channels with a revision
  for the target architecture and, for a validation set, also `optional`
  and `invalid`. A choice SHALL be shown as pending on the snap's row
  and applied, as with `--snap <name>=<choice>`, when writing;
- `d` SHALL remove a snap.

Values the writer fills in from the store or derives (`id`, `type`,
`revision`, a default `sequence`, `timestamp`, `format`) SHALL be shown
dim and SHALL NOT be editable in the sheet.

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
- **WHEN** the user presses Enter on `hello` in a validation set's sheet, picks `optional` and presses `w`
- **THEN** the row shows `optional` as pending before writing, and the written draft has `hello` with `"presence": "optional"`
