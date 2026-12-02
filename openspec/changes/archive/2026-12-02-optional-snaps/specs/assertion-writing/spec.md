## MODIFIED Requirements

### Requirement: Writing an assertion
`idiot assertion new <model|system-user|validation-set> [--set
<header>=<value>]... [--add <header>=<value>]... [--snap
<name>[=<channel>]]... [--arch <arch>] [--cred <name>] [--no-edit] [-o
<file>|-o -]` SHALL write an unsigned assertion of that type as a JSON
object whose scalar values are all strings, with `type` set. A list or map
header holds strings in the same way. `--set` SHALL give a scalar header,
and `--add` SHALL append to a list header (`models`, `ssh-keys`,
`serials`, `system-user-authority`, `serial-authority`).

On a terminal it SHALL open the draft sheet, holding every header of the
type with the given values and defaults filled in. In plain mode it SHALL
instead ask on stderr for each header that wasn't given, showing a default
where there is one so that Enter accepts it. Plain mode applies with
`--no-edit`, with `IDIOT_UI=plain`, or when the terminal is too small or
`dumb` for the sheet.

Without a terminal it SHALL take only the given values and defaults, and
fail before contacting anything, naming the first required header that is
missing. It SHALL write to `-o <file>`, to stdout with `-o -`, or by
default to a file in the current directory:
- `<model>.json` for a model;
- `<username>.json` for a system-user;
- `<name>-<sequence>.json` for a validation set.

It SHALL refuse to overwrite an existing file and SHALL say on stderr where
it wrote. Cancelling the sheet, a prompt or a picker SHALL write nothing
and exit zero. It SHALL print nothing on stdout except with `-o -`, and
SHALL queue nothing in the eval file. It SHALL be a host command.

#### Scenario: Model without prompts
- **WHEN** the user runs `idiot assertion new model --set model=kiosk --set base=core24 --set grade=signed --snap pc=24/stable --snap pc-kernel=24/stable --snap core24 --snap snapd --no-edit -o -` with stdin not a terminal
- **THEN** stdout holds one JSON object with `"type": "model"`, `"model": "kiosk"`, `"series": "16"`, every scalar a string, and five entries in `snaps`: the four given and the proposed `console-conf`

#### Scenario: Required value missing without a terminal
- **WHEN** the user runs `idiot assertion new validation-set --no-edit` with stdin not a terminal and no `--set name=…`
- **THEN** the command fails naming the `name` header, and contacts nothing

#### Scenario: Default file name
- **WHEN** the user answers `kiosk` for the model name and accepts the other defaults
- **THEN** `./kiosk.json` is written and stderr says so

#### Scenario: Existing file
- **WHEN** `./kiosk.json` exists and the user writes a model named `kiosk` without `-o`
- **THEN** the command fails saying the file exists, and the file is unchanged

#### Scenario: Plain mode
- **WHEN** the user runs `IDIOT_UI=plain idiot assertion new model` on a terminal
- **THEN** the writer asks for each header line by line on stderr, and no sheet opens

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
A validation-set snap's `presence` SHALL default to `required`, and
`--snap <name>=invalid` SHALL mark it `invalid` with no revision.

`--snap` SHALL also take a presence, for both types:
`--snap <name>[=<channel>][,<presence>]`, where `<presence>` is `required`
or `optional`. `--snap <name>=optional` and `--snap <name>=required`
SHALL give the presence with no channel. Then:
- a model snap gets the default channel (`latest/stable`), or keeps its
  `default-channel` when editing;
- a validation-set snap being added gets no revision (any revision is
  allowed), and one already in the draft keeps its revision.

With a channel, a validation-set snap's revision SHALL come from that
channel, and the presence given SHALL hold. Without a presence, a snap
already in the draft SHALL keep the presence it has, except that an
`invalid` snap given a channel becomes `required`. An essential snap of a
model (snapd, the base, the gadget, the kernel) given a presence SHALL be
an error naming the snap, before the store is contacted.

`--no-snap <name>` SHALL leave out a snap the writer would propose (see
"Model essentials"). For an essential snap, it SHALL be an error.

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

#### Scenario: Optional snap added to a validation set
- **WHEN** the user runs `idiot assertion new validation-set --snap hello=optional`
- **THEN** the `hello` entry has its `id` and `"presence": "optional"`, and no `revision`

#### Scenario: Optional at a revision
- **WHEN** the user runs `idiot assertion new validation-set --snap core24=latest/stable,optional --arch amd64` and `core24`'s amd64 revision in `latest/stable` is 2307
- **THEN** the `core24` entry has `"presence": "optional"` and `"revision": "2307"`

#### Scenario: Pinned snap made optional
- **WHEN** a validation-set draft has `core24` `required` at revision 2307 and the user runs `idiot assertion edit set.json --snap core24=optional`
- **THEN** the `core24` entry has `"presence": "optional"` and still `"revision": "2307"`

#### Scenario: A channel keeps the presence
- **WHEN** a validation-set draft has `hello` `optional` with no revision and the user runs `idiot assertion edit set.json --snap hello=latest/stable`
- **THEN** the `hello` entry has its revision in `latest/stable` and is still `"presence": "optional"`

#### Scenario: Optional model snap
- **WHEN** the user adds `--snap htop=latest/stable,optional` to a model
- **THEN** the `htop` entry has `"default-channel": "latest/stable"`, its `id` and `type`, and `"presence": "optional"`

#### Scenario: Essential snap refused
- **WHEN** the user gives `--snap pc=24/stable,optional` for a model
- **THEN** the writer fails saying `pc` is an essential snap and can't be given a presence, without contacting the store

### Requirement: Model essentials
For a model, the writer SHALL ask for `model`, `base` (default `core26`),
`grade` (`dangerous`, `signed` or `secured`; default `signed`) and an
optional `display-name`. For an Ubuntu Core model (see "Classic models"),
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

For any other architecture, and for a proposed gadget or kernel the store
has no revision of for the architecture in that channel, it SHALL ask for
the gadget or kernel with no default, saying on stderr which proposal had
no revision; without a terminal it SHALL fail naming the snap and the
channels that have a revision for the architecture, and write nothing. The user SHALL be able to replace each essential snap.
Essential snaps SHALL carry no `presence` or `modes`. Other snaps SHALL
default to `presence` `required`. A model SHALL be able to list validation
sets (`account-id`, `name`, optional `sequence`, `mode` `enforce` or
`prefer-enforce`).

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
