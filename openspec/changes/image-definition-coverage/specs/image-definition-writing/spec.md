# Spec Delta

## ADDED Requirements

### Requirement: Every key has a type
`idiot image define` SHALL know every key of ubuntu-image's classic image
definition and its type: a string, an integer, a file mode, a boolean, a
list of strings, a list of entries, or a document (a multi-line string:
`customization.cloud-init`'s three keys). A value given with `--set`,
typed in the sheet or carried from `--from` SHALL be written with its
key's type: an integer and a boolean unquoted, a string quoted whenever it
would otherwise read as another type. A value that doesn't fit its key's
type (`--set customization.fstab.0.dump=maybe`, a `revision` that isn't a
whole number) SHALL be refused, naming the key and what it takes; nothing
is written. `--set` SHALL refuse a key the schema doesn't have, naming it
(a field of a list entry included), and SHALL take a document from a file
with `--set <key>=@<file>`.

#### Scenario: A boolean from --set
- **WHEN** `idiot image define --set name=desk --set rootfs.seed.vcs=false` is run with no terminal
- **THEN** the definition has `vcs: false`, unquoted

#### Scenario: A value that doesn't fit
- **WHEN** `--set customization.fstab.0.fsck-order=first` is given
- **THEN** idiot exits non-zero saying `customization.fstab.0.fsck-order` takes a whole number, and writes nothing

#### Scenario: A key the schema doesn't have
- **WHEN** `--set customization.fstab.0.colour=red` is given
- **THEN** idiot exits non-zero saying a definition has no `customization.fstab.0.colour`, and writes nothing

#### Scenario: A document from a file
- **WHEN** `--set customization.cloud-init.user-data=@user-data.yaml` is given and the file holds several lines
- **THEN** the definition holds the file's text as `user-data`, line for line

### Requirement: Values kept as they were read
A value `idiot image define` reads from a definition (`--from`, or one
reopened in the sheet or `$EDITOR`) and the user doesn't change SHALL be
written back meaning the same to ubuntu-image: a file mode written in
octal (`0755`) stays that mode, a boolean written `yes`, `no`, `on` or
`off` stays a boolean, and a user's or group's `id` keeps every digit it
had. Keys the schema doesn't have SHALL be carried as they are. Comments
are not kept, and idiot says so when the base has any.

#### Scenario: An octal mode
- **WHEN** a definition with `permissions: 0755` under `customization.manual.make-dirs` is given with `--from` and written
- **THEN** the new definition's `permissions` is `0755`

#### Scenario: A YAML 1.1 boolean
- **WHEN** a definition with `dump: yes` in an fstab entry is given with `--from` and written
- **THEN** the new definition's `dump` is an unquoted boolean that is true

#### Scenario: An ID with leading zeros
- **WHEN** a definition with `id: "0100"` for a group is given with `--from` and written
- **THEN** the new definition's `id` is the string `0100`

### Requirement: A row for every key
The definition sheet SHALL show a row for every key of the schema that
applies to the definition as it stands (a gadget's `branch` only for a git
gadget, a source's keys only for the chosen source), whether or not the
key is set, so that every key-value pair can be set, changed and removed
without `$EDITOR`. A boolean and a key with fixed values open a menu. A
document's row opens `$VISUAL`/`$EDITOR` on that value alone and returns
to the sheet. A value that must stay private (a PPA's `auth`, a user's
`password`) can be typed and replaced but is never drawn. Only keys the
schema doesn't have are listed as carried and edited with `e`.

#### Scenario: A single key that had no row
- **WHEN** the user opens the sheet, moves to `flavor` under the root filesystem and types `ubuntu`
- **THEN** the written definition has `rootfs.flavor: ubuntu`

#### Scenario: A boolean
- **WHEN** the user presses Enter on `sources-list-deb822`
- **THEN** a menu offers true and false, and the choice is written as a boolean

#### Scenario: A document
- **WHEN** the user presses Enter on cloud-init's `user-data`
- **THEN** the editor opens on that value alone, and what is saved becomes the value

#### Scenario: A secret
- **WHEN** the user types a PPA's `auth`
- **THEN** the row and the pane say it is set and never show it, and the definition is written for the user only

### Requirement: List entries in the sheet
Every list of entries in the schema — extra snaps, extra packages, extra
PPAs, `fstab`, `manual`'s `make-dirs`, `copy-file`, `execute`,
`touch-file`, `add-group` and `add-user`, and the `img`, `iso` and `qcow2`
artifacts — SHALL be a list in the sheet, shown whether or not it has
entries: `a` adds an entry, `d` removes the highlighted one, and Enter on
an entry gives each of its fields a row to set, change and clear. An entry
SHALL NOT be kept while a field its key requires is empty: the sheet marks
it as an error.

#### Scenario: An fstab entry from nothing
- **WHEN** a new definition is open, the user presses `a` on the empty fstab list and fills in `label`, `mountpoint`, `filesystem-type` and `fsck-order`
- **THEN** the written definition has that entry under `customization.fstab`, with `fsck-order` an integer

#### Scenario: A snap's revision
- **WHEN** the user presses Enter on a snap and sets `revision` to 42
- **THEN** the written definition's entry for that snap has `revision: 42`

#### Scenario: An artifact's volume
- **WHEN** the user presses Enter on an `img` artifact and sets `volume` to `pc`
- **THEN** the written definition's entry has `volume: pc`

#### Scenario: A required field left empty
- **WHEN** the user adds a `make-dirs` entry and leaves `path` empty
- **THEN** the entry's row is marked as an error and `w` is refused

### Requirement: Starting from a definition keeps its values
With `--from`, `idiot image define` SHALL change only what was asked for:
the base's artifact names stay unless a name is given (with `--set name=`
or in the sheet), its `display-name` stays unless it was the base's name,
and no key the base lacked is added on a board's behalf unless a board or
gadget is given.

#### Scenario: Artifact names without a new name
- **WHEN** `idiot image define --from desk.yaml` opens the sheet and the user writes without changing the name
- **THEN** every artifact has the file name it had in `desk.yaml`

#### Scenario: No kernel on a board's behalf
- **WHEN** `desk.yaml` has a gadget that matches a board and no `kernel`, and it is given with `--from` and written unchanged
- **THEN** the new definition has no `kernel`
