## ADDED Requirements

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

## MODIFIED Requirements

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
