# Spec Delta

## ADDED Requirements

### Requirement: A row for every header
The draft sheet SHALL show a row for every header snapd accepts for the
assertion's type that applies to the draft as it stands (a model's
`distribution` only when classic, its `gadget`, `kernel` and
`required-snaps` only in the old format), whether or not the header is
set, so every header can be set, changed and removed without `$EDITOR`.
That includes a model's `storage-safety` and `store`, a system-user's
`serials`, `user-presence` and `force-password-change`, and `revision` in
a new assertion. A header with fixed values opens a menu. A header snapd
doesn't define for the type, already in the draft, keeps its row; `a` on
the headers adds one by name. A document — a confdb schema's storage —
opens `$VISUAL`/`$EDITOR` on that value alone and returns to the sheet.

#### Scenario: A header that wasn't set
- **WHEN** a new model's sheet is open and the user presses Enter on `storage-safety`
- **THEN** a menu offers `encrypted`, `prefer-encrypted` and `prefer-unencrypted`, and the choice is written

#### Scenario: A system-user's serials
- **WHEN** a system-user with one model is open and the user types two serials on the `serials` row
- **THEN** the written assertion has `serials` as a list of the two and `format` 1

#### Scenario: A header snapd doesn't define
- **WHEN** the user presses `a` on a header row and types `x-fleet` and then `blue`
- **THEN** the written assertion has `x-fleet: blue` and the sheet shows it as a row

### Requirement: Authority delegation in a model
A model's sheet SHALL show, as a section of their own, who may sign for
its devices: `serial-authority`, `system-user-authority` and
`preseed-authority`, each set or not. Each row's menu offers the brand
alone (the header left out), accounts to add (the saved logins' accounts,
or one typed), and for `system-user-authority` any account (`*`). `*`
SHALL be written as the string `*`, never as a list. `--add` and `--set`
set the same headers from the command line. `idiot assertion check` SHALL
refuse an entry that isn't an account ID, `*` anywhere but as
`system-user-authority`'s whole value, and SHALL check these headers in
the old model format too.

#### Scenario: Delegating serials
- **WHEN** the user picks an account on `serial-authority`
- **THEN** the written model has `serial-authority` as a list holding that account ID

#### Scenario: Any account for system users
- **WHEN** the user picks any account on `system-user-authority`, then opens the row again and closes it unchanged
- **THEN** the written model has `system-user-authority: "*"`, a string

#### Scenario: A wildcard where snapd refuses it
- **WHEN** a draft has `serial-authority: ["*"]`
- **THEN** `idiot assertion check` reports an error at `serial-authority`

### Requirement: Nested entries in the draft sheet
Every list of entries SHALL be a list in the sheet, shown whether or not
it has entries, with `a` to add an entry, `d` to remove one, and Enter on
an entry giving each of its keys a row: a model's `validation-sets`
(`account-id`, `name`, `sequence`, `mode`); a model snap's `modes`,
`classic` and `components` (each component's `presence` and `modes`),
with its `id` and `type` shown and editable; a validation set snap's
`revision` (a number, or none) and `components` (`presence`, `revision`);
a confdb control's `groups` (`operators`, `authentications`, `views`);
and a confdb schema's views and each view's rules (`request`, `storage`,
`access`). A rule's nested `content` is a document, opened in the editor
on that value alone.

#### Scenario: A validation set in a model
- **WHEN** the user presses `a` on a model's empty validation sets, picks an account and a name, and chooses `enforce`
- **THEN** the written model has that entry under `validation-sets` with `mode: enforce`

#### Scenario: A snap's modes
- **WHEN** the user opens a non-essential model snap and sets `modes` to `run` and `recover`
- **THEN** the written entry has `modes` as a list of the two

#### Scenario: A pinned revision
- **WHEN** the user opens a validation set's snap and types `42` for `revision`
- **THEN** the written entry has `revision: "42"` and no channel is looked up for it

#### Scenario: A confdb control group
- **WHEN** the user presses `a` on a confdb control's groups and fills in an operator, `operator-key` and a view
- **THEN** the written assertion has `groups` as a list holding that entry, and `idiot assertion check` passes it

### Requirement: Paths on the command line
`--set <path>=<value>` and `--add <path>=<value>` on `idiot assertion new`
and `idiot assertion edit` SHALL take a path into an entry, written as the
checker writes it: `snaps[<name>].<key>`,
`snaps[<name>].components[<component>].<key>`,
`validation-sets[<account-id>/<name>].<key>` and `groups[<n>].<key>`. A
path naming an entry that doesn't exist creates it for `validation-sets`
and `groups` and is an error for `snaps` (a snap is added with `--snap`).
A value given with `--set` for a time (`since`, `until`) SHALL take the
same forms as the sheet (`3d`, a date).

#### Scenario: A snap's modes from the command line
- **WHEN** `idiot assertion edit m.json --set 'snaps[hello].modes=run,recover' --no-edit` is run
- **THEN** `hello`'s entry has `modes` as a list of `run` and `recover`

#### Scenario: A validation set from the command line
- **WHEN** `--set 'validation-sets[acme/base].mode=prefer-enforce'` is given to `idiot assertion new model`
- **THEN** the model has a `validation-sets` entry for `acme/base` with that mode

#### Scenario: A snap that isn't there
- **WHEN** `--set 'snaps[nosuch].modes=run'` is given
- **THEN** idiot exits non-zero saying the assertion has no snap `nosuch`

### Requirement: Format follows the headers
A system-user's `format` SHALL be the lowest snapd accepts for its
headers (1 with `serials`, 2 with `user-presence`) whenever it is
written, wherever those headers were set — an option, the sheet or the
editor — unless `--set format=` gave one. The sheet SHALL show the format
that will be written and SHALL NOT report a format error the write would
settle. `idiot assertion check` SHALL refuse a `format` above the highest
snapd knows for the type.

#### Scenario: Serials added in the sheet
- **WHEN** the user adds `serials` in a system-user's sheet and presses `w`
- **THEN** the assertion is written with `format: "1"` without the user setting it

#### Scenario: A format snapd doesn't know
- **WHEN** a system-user draft has `format: "9"`
- **THEN** `idiot assertion check` reports an error at `format`

### Requirement: An assertion kept as it was read
`idiot assertion edit` SHALL change only what was asked for. An empty
list (`snaps: []`, `validation-sets: []`) is kept. A header written as a
JSON number is read as its value, not replaced by a default. A model that
lacked a `snapd` or base snap entry or a `grade` gains none; what snapd
requires and the model lacks is reported by the check. A model's `base`
may be any snap name: one outside core16 to core26 needs a snap entry of
type `base` for it, which `assertion new` adds from the store. A classic
model with no `snaps` and no `base` can be written and edited.
`idiot assertion edit` SHALL take a confdb control.

#### Scenario: A base idiot doesn't list
- **WHEN** `idiot assertion edit` is given a signed model with `base: core22-desktop` and a `core22-desktop` snap of type `base`, and `--set display-name=Kiosk --no-edit`
- **THEN** the draft is written with the base and its snap entry as they were, and only `display-name` changed

#### Scenario: An empty list
- **WHEN** a draft with `snaps: []` is read and written unchanged
- **THEN** the written draft has `snaps: []`

#### Scenario: A numeric revision
- **WHEN** a draft with `"revision": 3` as a number is given to `idiot assertion edit --no-edit`
- **THEN** the new draft's revision is 4

#### Scenario: Nothing added
- **WHEN** a model without a `snapd` entry is given to `idiot assertion edit --set display-name=Kiosk --no-edit`
- **THEN** the written model has no `snapd` entry

### Requirement: Checks that agree with snapd
`idiot assertion check` SHALL agree with snapd on these, each of which
the audit found different: a model `validation-sets` entry's `account-id`
is optional (the brand's when left out); a model snap's `components` are
checked (a presence, or `presence` and `modes` within the snap's own
modes; no other key) and its `modes` are mode names; a snap's `classic`
is `true` or `false`, only on an app in a classic model; an old-format
model's `gadget` and `kernel` are `name` or `name=track`, and
`required-snaps` are snap names; a validation set component written as a
map needs `presence`; a confdb control's `model` is a model name; a
header snapd reads as a string is refused as a list; and a system-user's
`authority-id` differing from its `brand-id` is not reported as something
snapd refuses.

#### Scenario: A validation set without an account
- **WHEN** a model's `validation-sets` entry has `name` and `mode` and no `account-id`
- **THEN** `idiot assertion check` passes it

#### Scenario: A component with an unknown key
- **WHEN** a model snap's component is `{"presence": "optional", "colour": "red"}`
- **THEN** `idiot assertion check` reports an error at that component

#### Scenario: A system-user signed by another account
- **WHEN** a system-user has `authority-id` different from `brand-id`
- **THEN** `idiot assertion check` does not say snapd refuses to sign it
