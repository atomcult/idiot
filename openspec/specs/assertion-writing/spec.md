# assertion-writing Specification

## Purpose

Writing model, system-user and validation-set assertions with `idiot
assertion`: unsigned drafts filled from the environment and the store,
checked and edited, then signed with `snap sign` and the user's key.

## Requirements

### Requirement: Writing an assertion
`idiot assertion new <model|system-user|validation-set|confdb-schema|confdb-control> [--set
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
- `<name>-<sequence>.json` for a validation set;
- `<name>.json` for a confdb schema;
- `<serial>-control.json` for a confdb control.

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

`authority-id` SHALL NOT be asked for in plain mode: it SHALL be the
given value (`--set`, or read from the file being edited), else equal to
`brand-id` (model, system-user) or `account-id` (validation set). When
`brand-id` changes and `authority-id` was equal to it and wasn't given
with a different value, `authority-id` SHALL change with it. This SHALL
also hold when editing a file whose `authority-id` equals its `brand-id`
(or `account-id`).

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

#### Scenario: Authority follows when editing
- **WHEN** the user runs `idiot assertion edit kiosk.json`, whose `brand-id` and `authority-id` are both `abcDEF123`, and picks `xyzACME99` for `brand-id`
- **THEN** `authority-id` is `xyzACME99` too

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

### Requirement: System users
For a system-user, the writer SHALL ask for `email`, `username` (a
lowercase letter or digit, then lowercase letters, digits, `-`, `.` or
`_`), an optional `name`, the `models` it is for, and the SSH public keys
to include. On a terminal it SHALL offer model names from the saved model
repositories whose `brand-id` matches, and the files `~/.ssh/*.pub`. A
password SHALL be optional. When the user asks for one, it SHALL be read
twice from the terminal without echo, and SHALL be hashed with SHA-512
crypt by the host's `openssl` (failing, if `openssl` is missing, with a
hint to install it or use SSH keys). Only the hash SHALL be written. The
plain password SHALL never be written to a file, passed on a command line,
put in the environment or shown. `--set password=<hash>` SHALL accept only
an existing hash. A system-user file, unsigned or signed, SHALL be created
with mode 0600. The writer SHALL set `format` to `1` when `serials` is
given and to `2` when `user-presence` is, as snapd requires.

#### Scenario: Password hashed
- **WHEN** the user asks for a password and types the same one twice
- **THEN** the file's `password` header starts with `$6$`, the typed password appears nowhere in the file, the terminal or the process list, and the file's mode is 0600

#### Scenario: Plain text refused
- **WHEN** the user runs `idiot assertion new system-user --set password=hunter2`
- **THEN** the command fails saying `password` must be a crypt(3) hash of type 6 or higher

#### Scenario: Serials need format 1
- **WHEN** the user adds `--add serials=SN123` with one model
- **THEN** the written assertion has `"format": "1"`

### Requirement: System-user validity
A system-user's `until` SHALL be settable as a length after `since`
as well as a time. A length SHALL be a whole number followed by `m`
(minutes), `h` (hours), `d` (days) or `w` (weeks), such as `90m`, `8h`,
`3d` or `2w`. The writer SHALL always write `since` and `until` as
RFC 3339 UTC times. Lengths are only a way of entering them.

Where `until` is entered, the writer SHALL accept:
- a length, counted from `since`;
- a date (`YYYY-MM-DD`), meaning midnight UTC at its start;
- an RFC 3339 time.

Where `since` is entered, it SHALL accept a date or an RFC 3339 time.
Anything else SHALL be refused, saying which forms are accepted.

In the draft sheet:
- Enter on `until` SHALL open a menu: `1 hour`, `8 hours`, `1 day`,
  `1 week`, `30 days` and `1 year`. When the draft has no `models`, the
  `1 year` choice SHALL say it is the most allowed without models. A
  typed length, date or time SHALL also be accepted. The menu SHALL
  highlight the current length when `until` was set as one.
- Enter on `since` SHALL open a menu: `an hour ago`, `start of today
  (UTC)` and `now`, accepting a typed date or time.
- An `until` set as a length SHALL keep that length when `since` changes.
  An `until` set as a date or time SHALL stay as it is. The default
  `until` counts as the length `1 day`. An `until` read from a file
  being edited, or given with `--set`, counts as a time.
- The `until` row SHALL show its length after `since` as a dim note
  beside the time, in the largest whole unit that divides it evenly
  (for example `+1 day`, `+36 hours`), keeping the whole time visible on
  an 80-column terminal. The `since` row SHALL show how far it is from
  now, rounded down (`1 hour ago`, `in 2 days`).
- `e` SHALL keep editing the raw values, as for every header. An `until`
  changed in the editor SHALL count as a time.

In plain mode, the `Valid until` question SHALL accept a length as well
as a time, and the `Valid from` question a date as well as a time.

`idiot assertion new system-user --for <length>` (also with `--from`)
SHALL set `until` to that length after `since` without asking for it.
`--for` together with `--set until=<time>` SHALL fail before writing
anything, saying to give only one. `--for` on any other type SHALL fail
saying it applies only to a system-user. A length that would put
`until` more than 365 days after `since` when there are no `models`
SHALL be reported like any other `until` (see "Checking an assertion").

#### Scenario: Picking a length
- **WHEN** the user highlights `until` in a system-user's sheet, presses Enter and picks `8 hours`, with `since` at `2026-12-03T09:00:00Z`
- **THEN** `until` is `2026-12-03T17:00:00Z` and its row shows `+8 hours`

#### Scenario: A length follows since
- **WHEN** `until` was picked as `1 week` and the user then picks `now` for `since` at 2026-12-03T10:00:00Z
- **THEN** `since` is `2026-12-03T10:00:00Z` and `until` is `2026-12-10T10:00:00Z`

#### Scenario: A typed date stays fixed
- **WHEN** the user types `2026-12-12` for `until` and then picks `now` for `since`
- **THEN** `until` stays `2026-12-12T00:00:00Z`

#### Scenario: A typed length
- **WHEN** the user types `90m` for `until` with `since` at `2026-12-03T09:00:00Z`
- **THEN** `until` is `2026-12-03T10:30:00Z` and its row shows `+90 minutes`

#### Scenario: Something that isn't a length or a time
- **WHEN** the user types `tomorrow` for `until`
- **THEN** the sheet refuses it, saying a length (`8h`, `3d`, `2w`), a date or an RFC 3339 time is expected, and `until` is unchanged

#### Scenario: The longest without models
- **WHEN** a system-user's draft has no `models` and the user opens the menu for `until`
- **THEN** the `1 year` choice says it is the most allowed without models

#### Scenario: Length on the command line
- **WHEN** at 2026-12-03T10:00:00Z the user runs `idiot assertion new system-user --for 8h` and accepts the other defaults
- **THEN** the draft's `since` is `2026-12-03T09:00:00Z` and its `until` is `2026-12-03T17:00:00Z`, and `Valid until` is not asked in plain mode

#### Scenario: Length and time together
- **WHEN** the user runs `idiot assertion new system-user --for 1d --set until=2026-12-31T00:00:00Z`
- **THEN** the command fails saying to give only one of `--for` and `until`, and writes nothing

#### Scenario: A length in plain mode
- **WHEN** in plain mode the user answers `3d` to `Valid until` with `since` at `2026-12-03T09:00:00Z`
- **THEN** the draft's `until` is `2026-12-06T09:00:00Z`

#### Scenario: Editing keeps the file's times
- **WHEN** the user runs `idiot assertion edit alice.json` on a system-user whose `until` is `2027-01-01T00:00:00Z` and picks `now` for `since`
- **THEN** `until` stays `2027-01-01T00:00:00Z`

### Requirement: Validation-set sequences
For a validation set, the writer SHALL ask for `name` (lowercase letters
and digits, with single `-` between them) and `sequence`. The sequence
SHALL default to one more than the latest sequence the store has for that
account and name, and to `1` when the store has none or can't be asked. It
SHALL fill `timestamp` and leave `revision` out of a new sequence.

#### Scenario: Next sequence
- **WHEN** the store's latest `abcDEF123/base-set` is sequence 3 and the user writes a validation set named `base-set`
- **THEN** the sequence prompt defaults to `4`

#### Scenario: New name
- **WHEN** the store has no validation set `abcDEF123/new-set`
- **THEN** the sequence defaults to `1`

### Requirement: Editing an assertion
`idiot assertion edit <file|-> [--refresh] [--snap <name>[=<channel>]]...
[--set …] [--add …] [--no-edit] [-o <file>|-o -]` SHALL read a model,
system-user, validation-set or confdb-schema assertion, either an unsigned JSON draft or
a signed assertion as snapd writes it, and ask for its headers as `new`
does, with the assertion's values as defaults. It SHALL offer to raise a
model's or confdb schema's `revision` by one. For a validation set, it SHALL offer a new
revision of the same sequence (`revision` one more than the file's, or
than the store's for that sequence when that is higher) or a new sequence
(as above, `revision` left out). It SHALL update `timestamp` to the
current time. With `--refresh`, it SHALL look up every snap's `id` (and a
model snap's `type`) again, and a validation set's revisions from the
channel `--snap` names for each, asking for the channel on a terminal and
keeping the file's revision without one. It SHALL write a draft back to
the file it read unless `-o` is given.

A signed input SHALL become a draft holding every header of the assertion
as it was signed, as strings (lists and maps alike), without
`sign-key-sha3-384`, `body-length` or the signature. A stream of several
assertions (as `--chain` or `snap known` give) SHALL be accepted when
exactly one of them is a model, system-user, validation-set or
confdb-schema; the others
SHALL be ignored. A stream with none, or with more than one, SHALL fail
naming what it holds. A signed input SHALL never be written to: without
`-o`, the draft SHALL go to the file `new` would name in the current
directory (`<model>.json`, `<username>.json`, `<name>-<sequence>.json`,
`<name>.json`,
from the edited values), refusing to overwrite an existing file. stderr
SHALL say which assertion it started from (type, primary keys and
revision) and that it was signed. Its signature SHALL NOT be checked.

#### Scenario: Model revision bumped
- **WHEN** the user runs `idiot assertion edit kiosk.json` on revision 2 and accepts the bump
- **THEN** `kiosk.json` has `"revision": "3"` and a new `timestamp`

#### Scenario: Revisions refreshed
- **WHEN** the user runs `idiot assertion edit base-set-4.json --refresh --snap core24=latest/stable --no-edit` and `core24`'s revision there is now 2322
- **THEN** the file's `core24` revision is `2322`

#### Scenario: Signed input
- **WHEN** the user runs `idiot assertion edit kiosk.model --no-edit` on a signed model `kiosk` at revision 2, with stdin not a terminal
- **THEN** `./kiosk.json` is written with `"revision": "3"`, the model's snaps and headers, and no `sign-key-sha3-384`, and `kiosk.model` is unchanged

#### Scenario: Draft beside it already exists
- **WHEN** the user edits the signed `kiosk.model` without `-o` and `./kiosk.json` exists
- **THEN** the command fails saying the file exists, and neither file changes

#### Scenario: A chain on stdin
- **WHEN** the user runs `idiot assertion fetch --chain --raw model my-brand/kiosk | idiot assertion edit - --no-edit -o -`
- **THEN** stdout holds the model's draft, and the account and account-key assertions in the stream are ignored

#### Scenario: Not one assertion of a writable type
- **WHEN** the input is a stream holding only an account and an account-key, or two models
- **THEN** the command fails saying what the stream holds, and writes nothing

### Requirement: Checking an assertion
`idiot assertion check <file.json|->` SHALL check an unsigned model,
system-user or validation-set assertion against the rules snapd applies
when it signs, and print each problem on stderr, naming the header (and
the snap, for a snap entry). Errors SHALL make it exit 1, and warnings
alone SHALL leave it at 0. It SHALL make no network request. The rules
SHALL include:
- the type's required headers;
- `authority-id` equal to `brand-id` (model) or `account-id` (validation
  set);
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

#### Scenario: Fixing in the editor
- **WHEN** the user saves a draft with an error and chooses to edit again
- **THEN** the editor reopens with the problem listed, and the destination is written only once the draft passes

### Requirement: Signing an assertion
`idiot assertion sign <file.json> [-k <key>] [--chain] [-o <file>|-o -]`
SHALL run `check` and then sign the assertion with `snap sign`, passing the
key's name with `-k` and `--chain` when given.

Choosing the key:
- Without `-k`, on a terminal, it SHALL pick the key from the keys `snap
  keys` lists, preselecting a key registered to the assertion's
  `authority-id`.
- Without a terminal, it SHALL use snap's `default` key.
- With no keys, it SHALL fail saying how to create one (`snap create-key
  <name>`) and register it (`idiot auth keys register <name>`).

Before signing, it SHALL look up the key's account-key in the store, as
`idiot auth keys` does. It SHALL warn on stderr, and still sign, when:
- the key isn't registered (pointing at `idiot auth keys register <key>`);
- the key is registered to another account than `authority-id`;
- the store can't be reached.

It SHALL write the signed assertion:
- to `-o <file>`, or to stdout with `-o -`;
- by default beside the input, as `<name>.model` for a model and
  `<name>.assert` otherwise;

refusing to overwrite an existing file. A system-user's file SHALL be mode
0600. It SHALL then report the signed assertion's signature status on
stderr, as `idiot assertion show --remote` determines it. For a validation
set written to a file, it SHALL end with a line on stderr suggesting
`idiot assertion push <file>`; for a model written to a file, with a line
suggesting `idiot image build <file>`. It SHALL exit
non-zero, writing nothing, when `check` finds an error or `snap sign`
fails. It SHALL never read, copy, export or print a private key or
passphrase, and SHALL leave the passphrase prompt to `snap sign`. It SHALL
be a host command.

#### Scenario: Signed and verified
- **WHEN** the user runs `idiot assertion sign kiosk.json -k brand-key` and `brand-key` is registered to the model's `authority-id`
- **THEN** `kiosk.model` holds the signed model (starting `type: model`), and stderr reports it `verified`

#### Scenario: Key for another account
- **WHEN** the chosen key is registered to account `xyz789` and the model's `authority-id` is `abcDEF123`
- **THEN** stderr warns that the key belongs to `xyz789`, not `abcDEF123`, before `snap sign` runs

#### Scenario: Unregistered key
- **WHEN** the chosen key `scratch` isn't registered to any account
- **THEN** stderr warns that it isn't registered and suggests `idiot auth keys register scratch`, and the assertion is still signed

#### Scenario: Invalid draft
- **WHEN** the user signs a draft that `check` reports an error for
- **THEN** the errors are printed, `snap sign` isn't run, and nothing is written

#### Scenario: No keys
- **WHEN** `snap keys` lists no keys and the user runs `idiot assertion sign kiosk.json`
- **THEN** the command fails explaining `snap create-key` and `idiot auth keys register`

#### Scenario: To stdout
- **WHEN** the user runs `idiot assertion sign kiosk.json -k brand-key -o - | idiot assertion show -`
- **THEN** stdout carries only the signed assertion, and the inspection summarises it

#### Scenario: Push suggested
- **WHEN** the user signs the validation-set draft `base-set-4.json` and `base-set-4.assert` is written
- **THEN** stderr ends with a line suggesting `idiot assertion push base-set-4.assert`

#### Scenario: Image build suggested
- **WHEN** the user signs the model draft `kiosk.json` and `kiosk.model` is written
- **THEN** stderr ends with a line suggesting `idiot image build kiosk.model`

#### Scenario: No suggestion on stdout
- **WHEN** the user signs a model with `-o -`
- **THEN** stderr has no `idiot image build` line

### Requirement: Signing from the writer
`idiot assertion new` and `idiot assertion edit` SHALL be able to sign
the draft they write, as `idiot assertion sign` signs it. When signing is
asked for, the writer SHALL:
1. write the JSON draft exactly as without signing;
2. sign that file with the same key choice, store check, `snap sign`
   run and signature report as `idiot assertion sign`.

Ways to ask for it:
- **In the draft sheet,** `s` SHALL write and sign. It SHALL refuse
  while the draft has errors, as `w` does. The sheet SHALL only record
  the choice: the key picker and `snap sign`'s passphrase prompt SHALL
  run on the terminal after the sheet closes, and the sheet SHALL never
  see a key or a passphrase.
- **`--sign`** SHALL do the same without the sheet. `-k <key>` SHALL
  choose the key (otherwise the key is picked as `idiot assertion sign`
  picks it). `--chain` and `--no-chain` SHALL choose whether the account
  and account-key assertions are appended. `-k`, `--chain` and
  `--no-chain` SHALL also apply to `s` in the sheet.
- **`--sign` with `-o -`** SHALL fail before anything is written,
  saying a signed assertion is written to a file.

The footer and `?` SHALL list `s` for every type but a confdb-control,
which the device signs. For a confdb-control, `--sign` SHALL fail saying
so.

A system-user SHALL be signed with `--chain` unless `--no-chain` is
given. Other types SHALL be signed without it unless `--chain` is given.

The signed file SHALL be named and placed as `idiot assertion sign`
names it, beside the draft:
- **From `idiot assertion new`,** an existing signed file SHALL be
  refused.
- **From `idiot assertion edit`,** an existing signed file SHALL be
  replaced, saying so on stderr.

`idiot assertion sign --force` SHALL likewise replace an existing output
file. Without `--force` it SHALL refuse as before.

When signing fails (no keys, a refused passphrase, `snap sign` failing,
or an existing file from `new`), the JSON draft SHALL stay written. The
command SHALL exit non-zero and say how to sign it later: `idiot
assertion sign <draft>`.

After writing a draft without signing, the writer SHALL end with a line
on stderr saying how to sign it (`Sign it with: idiot assertion sign
<draft>`). For a confdb-control it SHALL point to `idiot vm control`
instead.

#### Scenario: Write and sign from the sheet
- **WHEN** the user presses `s` in a system-user's sheet for `alice`, picks key `brand-key`, and types the passphrase
- **THEN** `alice.json` and `alice.assert` are both written, `alice.assert` holds the system-user followed by its account and account-key assertions, and stderr reports the signature

#### Scenario: s refused with errors
- **WHEN** the draft has an error and the user presses `s`
- **THEN** the sheet stays open saying how many errors remain, and nothing is written

#### Scenario: Signing on the command line
- **WHEN** the user runs `idiot assertion new model --sign -k brand-key --no-edit` with every header given
- **THEN** the draft and `<model>.model` are written, and the model has no chain appended

#### Scenario: No chain for a system-user
- **WHEN** the user runs `idiot assertion new system-user --sign --no-chain` and accepts the defaults
- **THEN** `<username>.assert` holds only the system-user

#### Scenario: Signing to stdout refused
- **WHEN** the user runs `idiot assertion new system-user --sign -o -`
- **THEN** the command fails before asking anything, saying a signed assertion is written to a file

#### Scenario: Re-signing after an edit
- **WHEN** `kiosk.json` and `kiosk.model` exist and the user runs `idiot assertion edit kiosk.json` and presses `s`
- **THEN** `kiosk.json` has the raised revision, `kiosk.model` is replaced by the new signature, and stderr says it was replaced

#### Scenario: A signed file in the way of new
- **WHEN** `alice.assert` exists and the user writes a new system-user `alice` with `s`
- **THEN** `alice.json` is written, signing is refused because `alice.assert` exists, and the command exits non-zero naming `idiot assertion sign alice.json --force`

#### Scenario: Passphrase refused
- **WHEN** `snap sign` fails because the passphrase is wrong
- **THEN** the draft stays written, nothing signed is written, and stderr says `idiot assertion sign <draft>` signs it later

#### Scenario: The hint after a plain write
- **WHEN** the user writes a system-user with `w`
- **THEN** stderr ends with `Sign it with: idiot assertion sign alice.json`

#### Scenario: Replacing with sign --force
- **WHEN** `kiosk.model` exists and the user runs `idiot assertion sign kiosk.json --force -k brand-key`
- **THEN** `kiosk.model` is replaced with the new signature

### Requirement: Editing an assertion from the store
`idiot assertion edit model <brand-id>/<model>`, `idiot assertion edit
validation-set <account-id>/<name>[=<sequence>]` and `idiot assertion edit
confdb-schema <account-id>/<name>` SHALL fetch the
assertion from the active store as `idiot assertion fetch` does (the
active or `--cred` credential, the latest sequence of a validation set
when none is given) and then behave as editing a signed input, including
the default output name. When the store doesn't serve it, the command
SHALL fail with the same message `idiot assertion fetch` gives, before
asking anything. Those options and the `-o`, `--set`, `--add`, `--snap`,
`--refresh` and `--no-edit` options SHALL work as for a file.

#### Scenario: Next revision of a published model
- **WHEN** the user runs `idiot assertion edit model my-brand/kiosk` and the store serves revision 5 of it
- **THEN** stderr says it started from `model my-brand/kiosk` revision 5 from the store, the bump offered is to 6, and `./kiosk.json` is written

#### Scenario: Unknown model
- **WHEN** the user runs `idiot assertion edit model my-brand/nope` and the store has no such model
- **THEN** the command fails with the not-found message, asks nothing and writes nothing

#### Scenario: Next revision of a published confdb schema
- **WHEN** the user runs `idiot assertion edit confdb-schema my-brand/network --no-edit` and the store serves revision 2 of it
- **THEN** `./network.json` is written with `"revision": "3"`, the schema's `views` and `storage`, and stderr says it started from `confdb-schema my-brand/network` revision 2

### Requirement: Starting from another assertion
`idiot assertion new <type> --from <file|->` and `idiot assertion new
<model|validation-set|confdb-schema> --from-store <key>` (`<brand-id>/<model>`,
`<account-id>/<name>[=<sequence>]`, or a confdb schema's
`<account-id>/<name>`, fetched as above) SHALL take a signed
assertion or a draft of the same type as a template. The new assertion
SHALL take its defaults from the template: its snaps (or validation-set
entries), its other headers and the fields idiot doesn't model. It SHALL
NOT take the template's identity:
- `authority-id` and `brand-id` (a validation set's or confdb schema's
  `account-id`) SHALL
  default as `new`'s do, to the credential's account;
- a model's `model` and `display-name`, a validation set's `name` and `sequence`, a confdb schema's `name`, and a
  system-user's `username`, `email`, `name` and password SHALL be asked
  (or given with `--set`) with no default from the template;
- `revision` SHALL be left out, and `timestamp`, `since` and `until`
  SHALL start from now as in `new`.

`--set`, `--add` and `--snap` SHALL win over the template. A template of
another type SHALL fail naming both types, and `--from` with `--from-store`
SHALL be refused. Everything else (prompts, editor, check, output file)
SHALL be as for `new`.

#### Scenario: A model from Canonical's
- **WHEN** the user runs `idiot assertion new model --from-store canonical/ubuntu-core-24-amd64 --set model=kiosk --no-edit` with stdin not a terminal and the credential's account `my-brand`
- **THEN** `./kiosk.json` has `"brand-id": "my-brand"`, `"authority-id": "my-brand"`, `"model": "kiosk"`, no `revision`, and the template's snaps with their IDs and channels

#### Scenario: Template of another type
- **WHEN** the user runs `idiot assertion new validation-set --from kiosk.model`
- **THEN** the command fails saying the template is a model, not a validation set

#### Scenario: Identity still required without a terminal
- **WHEN** the user runs `idiot assertion new model --from pc.model --no-edit` with stdin not a terminal and no `--set model=…`
- **THEN** the command fails naming the `model` header, and writes nothing

### Requirement: Classic models
`idiot assertion new model` SHALL write an Ubuntu Core model or a classic
model. On a terminal it SHALL ask which, defaulting to Ubuntu Core, unless
the kind is already given: by `--classic`, by `--set classic=true` or
`--set classic=false`, or by the template of `--from` or `--from-store`.
Without a terminal and without any of those, it SHALL write an Ubuntu
Core model. `idiot assertion edit` SHALL keep the kind the draft has and
not ask.

For a classic model the writer SHALL:
- set `classic` to `true`;
- ask for `distribution` (default `ubuntu`), refusing a value that isn't
  an os-release ID (lowercase letters, digits, `.`, `_` and `-`);
- propose `snapd` and the base in `latest/stable`, as for an Ubuntu Core
  model;
- ask for a gadget with no default, where an empty answer means none;
- ask for a kernel only when a gadget was given, where an empty answer
  again means none;
- without a terminal, add a gadget or kernel only when `--snap` names one;
- give `classic: true` to every app snap the store releases with classic
  confinement in the chosen channel.

For an Ubuntu Core model, a snap the store releases with classic
confinement SHALL be added with a warning on stderr that an Ubuntu Core
device can't install it.

#### Scenario: Classic without a terminal
- **WHEN** the user runs `idiot assertion new model --classic --set model=desk --no-edit -o -` without a terminal
- **THEN** the draft has `classic` `true`, `distribution` `ubuntu`, and `snaps` holding `snapd` and `core26` but no gadget or kernel, and `idiot assertion check` passes it

#### Scenario: Asked on a terminal
- **WHEN** the user runs `idiot assertion new model` on a terminal and answers `classic`
- **THEN** the writer asks for `distribution` and then a gadget, and asks for a kernel only if a gadget was given

#### Scenario: Classic-confined app snap
- **WHEN** a classic model adds a snap the store releases with classic confinement in `latest/stable`
- **THEN** its entry has `classic` `true`

#### Scenario: Classic-confined snap in an Ubuntu Core model
- **WHEN** an Ubuntu Core model adds a snap the store releases with classic confinement
- **THEN** the snap is added without `classic`, and stderr warns that an Ubuntu Core device can't install it

#### Scenario: Editing keeps the kind
- **WHEN** the user runs `idiot assertion edit desk.json` on a classic model
- **THEN** the writer doesn't ask which kind of model it is, keeps `classic` and `distribution`, and doesn't propose a gadget or kernel

#### Scenario: Invalid distribution
- **WHEN** the user runs `idiot assertion new model --classic --set distribution=Ubuntu`
- **THEN** the command fails saying `Ubuntu` isn't an os-release ID, and writes nothing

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
- While `authority-id` equals the type's account header (`brand-id`, or
  `account-id` for a validation set or confdb schema) and wasn't given
  with `--set`, its row SHALL show `same as brand-id` (or `same as
  account-id`) as its value, dim, with the ID in the side pane. It
  SHALL follow that header when it changes (see "Defaults from the
  environment").
- Enter on `authority-id` SHALL offer `same as <header>` first, then
  the saved accounts. Picking another account SHALL unlink it until
  `same as <header>` is picked again.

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

#### Scenario: Unlinking and linking again
- **WHEN** the user picks account `canonical` for `authority-id`, then changes `brand-id`, then picks `same as brand-id` for `authority-id`
- **THEN** `authority-id` stays `canonical` while `brand-id` changes, and afterwards equals the new `brand-id` and follows it again

#### Scenario: Given authority not linked
- **WHEN** the user runs `idiot assertion new model --set authority-id=abcDEF123` and the brand is also `abcDEF123`
- **THEN** the `authority-id` row shows `abcDEF123` marked given, and it doesn't follow a later `brand-id` change

### Requirement: Listing published assertions
`idiot assertion list validation-set|confdb-schema [<name>] [--sequence
all|latest|<N>] [--tsv|--json] [--cred <name>]` SHALL list the
validation sets or confdb schemas the credential's account has published,
as the store reports them, using the active credential or the one
`--cred` names for that call only.

The table SHALL go to stdout, and SHALL have one row per assertion:
- for a validation set: name, sequence, revision, timestamp and number of
  snaps;
- for a confdb schema: name, revision, timestamp and number of views.

`--tsv` SHALL print the same columns, tab-separated, without a heading or
colour. `--json` SHALL print a JSON array of each assertion's headers as
the store returns them. With `<name>`, only that name SHALL be listed.

`--sequence` applies only to validation sets:
- by default, only each set's latest sequence SHALL be listed;
- `all` SHALL list every sequence;
- `<N>` SHALL list only sequence N;
- with confdb schemas, `--sequence` SHALL be refused.

An account with none SHALL get a message on stderr, empty stdout, and exit
zero.

It SHALL fail, contacting nothing:
- without a credential, saying how to activate one or pass `--cred`;
- for a type other than the two, naming them.

A refusal by the store SHALL be reported as the other store queries report
it, including a missing permission and the saved credentials that have it.
It SHALL never print or pass on a command line any part of the credential,
and SHALL be a host command.

#### Scenario: Latest sequences
- **WHEN** the account has published `base-set` sequences 1 to 3 and `extras` sequence 1, and the user runs `idiot assertion list validation-set`
- **THEN** stdout has two rows, `base-set` at sequence 3 and `extras` at sequence 1, each with its revision, timestamp and snap count

#### Scenario: Every sequence of one set
- **WHEN** the user runs `idiot assertion list validation-set base-set --sequence all --tsv`
- **THEN** stdout has three tab-separated rows, one per sequence, and no heading

#### Scenario: Confdb schemas
- **WHEN** the account has published the confdb schema `network` at revision 2 with three views, and the user runs `idiot assertion list confdb-schema`
- **THEN** stdout has one row: `network`, revision 2, its timestamp and 3 views

#### Scenario: Nothing published
- **WHEN** the account has no confdb schemas and the user runs `idiot assertion list confdb-schema`
- **THEN** stderr says the account has none, stdout is empty, and the command exits zero

#### Scenario: No credential
- **WHEN** no credential is active and the user runs `idiot assertion list validation-set` without `--cred`
- **THEN** the command fails saying to activate one (`idiot auth use`) or pass `--cred`, and contacts nothing

### Requirement: Publishing an assertion
`idiot assertion push <file|-> [--yes] [--cred <name>]` SHALL publish a
signed validation set or confdb schema to the store, with the active
credential or the one `--cred` names for that call only. The type SHALL be
read from the input. It SHALL fail, sending nothing:
- for an unsigned JSON draft, suggesting `idiot assertion sign <file>`;
- for any other type, naming the two it publishes;
- for input with no assertion, or with more than one validation set or
  confdb schema.

A stream holding one of them and its prerequisites (as `sign --chain`
writes) SHALL be accepted, and only that assertion sent.

Before sending, it SHALL check the assertion:
- its signature, as `idiot assertion show --remote` does, failing when
  that is `invalid` and warning when it is `unverified`;
- for a validation set, snapd's rules, as `idiot assertion check` applies
  them, failing on an error.

It SHALL then show on stderr what it will publish: the type, account,
name, sequence (validation sets) and revision, and what the store has now
under that name (the latest sequence and revision, or none). It SHALL ask
`[y/N]` on the terminal, and publish only on an explicit yes. Without a
terminal it SHALL publish only with `--yes`, and otherwise fail saying to
re-run with `--yes`.

On success it SHALL report on stderr the sequence and revision the store
published, and print nothing on stdout. When the store refuses, it SHALL
fail with the store's reason. It SHALL never print or pass on a command
line any part of the credential, and SHALL be a host command.

#### Scenario: Publishing a validation set
- **WHEN** the user runs `idiot assertion push base-set-4.assert` on a terminal, for a signed validation set `base-set` sequence 4 that verifies, the store's latest being sequence 3, and answers `y`
- **THEN** stderr shows the set, its sequence 4 and the store's sequence 3, the set is published, stderr reports sequence 4 revision 0 published, and stdout is empty

#### Scenario: Declining
- **WHEN** the user answers anything but yes at the prompt
- **THEN** nothing is sent and the command exits 1

#### Scenario: No terminal
- **WHEN** the user runs `idiot assertion push base-set-4.assert` with no terminal and without `--yes`
- **THEN** the command fails saying to re-run with `--yes`, and nothing is sent

#### Scenario: Unsigned draft
- **WHEN** the user runs `idiot assertion push base-set-4.json` on an unsigned draft
- **THEN** the command fails suggesting `idiot assertion sign base-set-4.json`, without a credential or the network

#### Scenario: Another type
- **WHEN** the user runs `idiot assertion push kiosk.model`
- **THEN** the command fails saying it publishes validation sets and confdb schemas, and nothing is sent

#### Scenario: Invalid signature
- **WHEN** a header of the signed validation set has been edited after signing
- **THEN** the signature is reported `invalid`, the command fails, and nothing is sent

#### Scenario: From sign --chain
- **WHEN** the user runs `idiot assertion sign base-set-4.json --chain -o - | idiot assertion push --yes -`
- **THEN** only the validation set is sent, and its account and account-key are used to check the signature

#### Scenario: Store refuses
- **WHEN** the store refuses the set (for example, its sequence is behind the latest)
- **THEN** the command fails with the store's reason

### Requirement: Confdb schemas
A confdb-schema draft SHALL hold `account-id`, `authority-id`, `name`, an
optional `summary`, `views`, `timestamp`, an optional `revision`, and
`storage`: the schema of the body. `views` and `storage` keep their JSON
form, so the values inside `storage` may be numbers, booleans or lists as
snapd's schema allows. `account-id` SHALL default as a validation set's
does (see "Defaults from the environment"), and `authority-id` SHALL be
the same account, as snapd requires.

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
- `storage` as a JSON object with a `schema` entry;
- `authority-id` equal to `account-id`.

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

### Requirement: Confdb schemas in the draft sheet
For a confdb schema, the draft sheet SHALL show its headers as for other
types, and SHALL show `views` as one row per view (its name, its number of
rules, and its summary) and `storage` as one row listing its top-level
entries. `views` and `storage` SHALL be edited with `e` (the editor), and
`d` on a view row SHALL remove that view. The sheet SHALL check the draft
with the rules above after every change.

#### Scenario: Views at a glance
- **WHEN** the user opens a confdb-schema draft with views `wifi-setup` (3 rules) and `wifi-state` (1 rule) in the sheet
- **THEN** the sheet shows both view rows with their rule counts, and the storage row lists the storage's top-level entries

### Requirement: Confdb control drafts
A confdb-control draft SHALL hold `brand-id`, `model` and `serial` (the
device it is for) and `groups`: a list of delegations, each with
`operators` (account IDs), `views` (`<account>/<confdb-schema>/<view>`)
and `authentications` (`operator-key`, `store`, or both). It has no
`authority-id`: the device signs it with its own key.

`idiot assertion new confdb-control --name <vm>` SHALL take `brand-id`,
`model` and `serial` from the VM's serial assertion and start from the
groups the VM's current confdb-control holds, if any. Without `--name`
they SHALL be given with `--set`, and `--delegate
<operator>=<view>[,<view>…][:<authentication>[,…]]` SHALL add a group
(authentication `operator-key` by default).

`idiot assertion check` SHALL check that `brand-id` and each operator are
account IDs, `serial` is set, every group has non-empty `operators`,
`views` and `authentications`, each view has the
`<account>/<confdb-schema>/<view>` form with valid names, and each
authentication is `operator-key` or `store`.

`idiot assertion sign` SHALL refuse a confdb-control draft, saying that
the device signs it and pointing at `idiot vm control <vm> <file>`.

#### Scenario: Started from a VM
- **WHEN** VM `a` has serial `abc123` of `my-brand/kiosk` and its confdb-control delegates `my-brand/network/wifi-setup` to `op-account`, and the user runs `idiot assertion new confdb-control --name a --no-edit -o -`
- **THEN** stdout holds a draft with `"brand-id": "my-brand"`, `"model": "kiosk"`, `"serial": "abc123"` and one group with that operator and view

#### Scenario: A malformed view
- **WHEN** a group's views include `network/wifi-setup`
- **THEN** `check` names the group and says a view is `<account>/<confdb-schema>/<view>`, and exits 1

#### Scenario: Not signed here
- **WHEN** the user runs `idiot assertion sign abc123-control.json`
- **THEN** the command fails saying the device signs a confdb-control and pointing at `idiot vm control`, and runs nothing
