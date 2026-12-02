## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Writing an assertion
`idiot assertion new <model|system-user|validation-set|confdb-schema> [--set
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
- `<name>.json` for a confdb schema.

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
