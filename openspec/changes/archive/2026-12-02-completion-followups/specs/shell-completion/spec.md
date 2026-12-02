## ADDED Requirements

### Requirement: Subcommands and options
At each position the candidates SHALL be:
- after `idiot`, or after a group (`auth`, `store`, `vm`, …), that
  group's subcommands, from the commands that exist under `cmd/`;
- for a word starting with `-`, the options the command's own help
  lists (its `help_option` lines), long and short;
- after an option whose help shows a value (`--cred <name>`), that
  option's values;
- otherwise the command's positional values.

#### Scenario: Options from the help
- **WHEN** it runs `idiot __complete store metrics ce-dummy --we`
- **THEN** stdout is `--weekly`

### Requirement: Files, and values idiot can't know
A position that takes a file (images, snaps, drafts, signed assertions,
`-o` and similar) SHALL offer `:files`. A value idiot can't know (a
number, a date, a glob, a search term, a key, a tag) SHALL offer
nothing, never `:files`. Any other position with no known candidates
SHALL fall back to files.

#### Scenario: A value idiot can't know
- **WHEN** it runs `idiot __complete store browse --name ''`
- **THEN** stdout is empty (not `:files`) and it exits 0

#### Scenario: A file
- **WHEN** it runs `idiot __complete assertion new model -o ''`
- **THEN** stdout is `:files`

### Requirement: What the snap cache records
The store commands SHALL record for completion:
- snap names, from `store snaps`, `store search`, `store browse`, and
  any snap whose channel map `store channels`, `store check`, `store
  tracks` or `store browse` got, or whose metrics `store metrics` got;
- a snap's channels (`<track>/<risk>`, and branches as the store names
  them), from the channel maps those commands got.

#### Scenario: store snaps fills it
- **WHEN** `idiot store snaps` lists `ce-dummy` and `ce-tools` in the active store
- **THEN** both names are recorded for that store, and `store snaps`' output is unchanged

### Requirement: Where the snap cache records
The snap cache SHALL live under `IDIOT_CACHE_DIR/complete/`, kept apart
per store (the active `UBUNTU_STORE_ID`, or the global store when none
is set). Only names the store answered with SHALL be recorded (a snap
the store says it doesn't know is not), and only valid snap names.

#### Scenario: A failed query records nothing
- **WHEN** `idiot store channels no-such-snap` fails because the store doesn't show that snap
- **THEN** nothing is recorded for `no-such-snap`

#### Scenario: Under the snap
- **WHEN** the snap's host-side `idiot store search ce` records names and the user then presses Tab after `idiot store check ce`
- **THEN** the confined `idiot __complete` reads the names that search recorded

### Requirement: A snap's channels and components in the cache
The snap cache SHALL record a snap's component names, from `store
channels`, `store browse`, and `store check` given a component, next to
its channels. A snap's channels, or its components, SHALL replace what
was recorded for it before, and an answer with no components SHALL leave
none recorded. Only valid component names (the snap name rule) SHALL be
recorded.

#### Scenario: Components replaced
- **WHEN** `ce-kernel` had `old-modules` recorded, and `idiot store channels ce-kernel` now shows only the component `wifi-modules`
- **THEN** only `wifi-modules` is recorded for `ce-kernel`

### Requirement: Values from idiot's state
Values SHALL come from idiot's saved state for:
- credentials: `--cred`, and the name for `auth use`, `auth remove`,
  `auth export` and `auth bind` (not the hidden files beside them);
- stores: `store use` and `store remove`;
- profiles: `profile use` and `profile remove`;
- VMs: `--name`, and the VM name `vm stop` and the `vm` commands that
  take one positionally expect;
- `run`: the tools `idiot run --list` lists.

With nothing saved, they SHALL offer nothing.

#### Scenario: A saved credential
- **WHEN** credentials `work` and `ce-admin` are saved and it runs `idiot __complete auth use ''`
- **THEN** stdout is `ce-admin` and `work`

#### Scenario: An option's value
- **WHEN** VMs `a` and `b` exist and it runs `idiot __complete vm ssh --name ''`
- **THEN** stdout is `a` and `b`

#### Scenario: Nothing saved yet
- **WHEN** no profiles are saved and it runs `idiot __complete profile use ''`
- **THEN** stdout is empty and it exits 0

#### Scenario: The VM to inspect
- **WHEN** VMs `a` and `b` exist and it runs `idiot __complete inspect state --name ''`
- **THEN** stdout is `a` and `b`

### Requirement: Fixed values
These SHALL offer their fixed set of values:
- architectures: `arch set` and `--arch` (the store's architectures);
- `init`: `bash`, `zsh` and `fish`;
- `inspect state --view`: `snaps`, `connections`, `changes`, `systems`
  and `tree`;
- assertion types: `assertion new` and `edit` (model, system-user,
  validation-set), `assertion list` (validation-set, confdb-schema),
  and `assertion fetch` (the types it fetches);
- `store metrics --metric`: its metric names.

#### Scenario: A fixed list
- **WHEN** it runs `idiot __complete inspect state --view s`
- **THEN** stdout is `snaps` and `systems`

### Requirement: Fixed store and kernel values
These SHALL offer their fixed set of values, never files:
- `store members --role`: `admin`, `review`, `view` and `access`;
- `store browse --confinement`: `strict`, `classic` and `devmode`;
- `store browse --type`: `app`, `base`, `gadget`, `kernel`, `snapd` and
  `os`;
- `kernel --series`, `kernel --flavour` and the kernel's second word:
  the series and flavours idiot ships.

#### Scenario: A member's role
- **WHEN** it runs `idiot __complete store members --role ''`
- **THEN** stdout is `access`, `admin`, `review` and `view` (not `:files`)

#### Scenario: A kernel flavour
- **WHEN** it runs `idiot __complete kernel noble ra`
- **THEN** stdout is the shipped flavours starting `ra`, among them `raspi`

### Requirement: Comma-separated values
An option that takes a comma-separated list SHALL complete the item after
the last comma, keeping the items before it: `auth add --permissions`
(the store permissions idiot knows), `profile save --fields` (`auth`,
`store`, `arch`, `lp`), `prompt --format` (the fields `idiot prompt`
prints) and `store browse --arch` (the store's architectures). An item
already in the list SHALL NOT be offered again.

#### Scenario: The first permission
- **WHEN** it runs `idiot __complete auth add ci --permissions package_p`
- **THEN** stdout is `package_push`

#### Scenario: After a comma
- **WHEN** it runs `idiot __complete profile save work --fields auth,`
- **THEN** stdout is `auth,arch`, `auth,lp` and `auth,store`

### Requirement: Snaps and channels
Snap and channel positions SHALL offer what the snap cache recorded for
the active store, and never fall back to files:
- snaps: the snap `store check`, `store channels`, `store tracks` and
  `store metrics` take, and the snaps `store browse` takes;
- channels: `store check <snap> --channel`, the risks `stable`,
  `candidate`, `beta` and `edge`, and the channels recorded for that
  snap.

With nothing recorded, a snap position SHALL offer nothing, and
`--channel` only the risks.

#### Scenario: A snap seen before
- **WHEN** `idiot store snaps` listed `ce-dummy` and `ce-tools` in the active store, and it runs `idiot __complete store check ce-`
- **THEN** stdout is `ce-dummy` and `ce-tools`

#### Scenario: A snap never seen
- **WHEN** nothing has been recorded for the active store and it runs `idiot __complete store channels ''`
- **THEN** stdout is empty (not `:files`) and it exits 0

#### Scenario: Another store's snaps
- **WHEN** `ce-dummy` was recorded in store `a1b2` and the active store is the global one, and it runs `idiot __complete store tracks ce`
- **THEN** stdout is empty

#### Scenario: A snap's channels
- **WHEN** `idiot store channels ce-dummy` showed `latest/stable` and `2.0/edge`, and it runs `idiot __complete store check ce-dummy --channel ''`
- **THEN** stdout is `2.0/edge`, `beta`, `candidate`, `edge`, `latest/stable` and `stable`

### Requirement: Components
`store check` SHALL complete a snap's component from the components the
snap cache recorded for that snap in the active store: a word
`<snap>+<prefix>` SHALL offer `<snap>+<component>` for each one, and the
word after `<snap>` SHALL offer the component names. With none
recorded it SHALL offer nothing, never files.

#### Scenario: snap+component
- **WHEN** `idiot store channels ce-kernel` showed the components `wifi-modules` and `gpu-modules`, and it runs `idiot __complete store check ce-kernel+w`
- **THEN** stdout is `ce-kernel+wifi-modules`

#### Scenario: The component as its own word
- **WHEN** the same components are recorded and it runs `idiot __complete store check ce-kernel ''`
- **THEN** stdout is `gpu-modules` and `wifi-modules`

#### Scenario: No components recorded
- **WHEN** nothing is recorded for `ce-dummy`'s components and it runs `idiot __complete store check ce-dummy ''`
- **THEN** stdout is empty (not `:files`) and it exits 0

### Requirement: Recording is best-effort and private
Recording in the snap cache SHALL be best-effort: when it fails (no
space, read-only cache) the command's stdout, messages and exit status
SHALL be as if it hadn't tried, and it SHALL never print anything about
the cache. The cache SHALL hold no credential, account or private detail
beyond snap, channel and component names, and SHALL be written with the
user's own permissions only. Completion SHALL only read it: Tab never
queries the store.

#### Scenario: A read-only cache
- **WHEN** `IDIOT_CACHE_DIR` can't be written and the user runs `idiot store snaps --tsv`
- **THEN** stdout, stderr and the exit status are what they'd be with a writable cache

### Requirement: The snap cache's size
The snap cache SHALL keep at most 5000 snap names per store, the most
recently recorded first: a name the store answers with again SHALL move
to the front, and past 5000 the least recently recorded SHALL be dropped,
with the channels and components recorded for it. Completion SHALL offer
the names in sorted order whatever the cache's order.

#### Scenario: A new name in a full cache
- **WHEN** 5000 names are recorded for the active store and `idiot store search zz` records `zz-new`
- **THEN** `zz-new` is recorded, and the least recently recorded name is dropped with its channels

#### Scenario: A name seen again
- **WHEN** `aa-old` was the least recently recorded of 5000 names, `idiot store channels aa-old` records it again, and then one new name is recorded
- **THEN** `aa-old` is kept and the next least recently recorded name is dropped

## REMOVED Requirements

### Requirement: What completes
**Reason**: Split into smaller requirements with no change in behaviour.
**Migration**: Its rules and scenarios are now in "Subcommands and
options", "Files, and values idiot can't know", "Values from idiot's
state", "Fixed values", and "Snaps and channels".

### Requirement: The snap cache
**Reason**: Split into smaller requirements; it also gains components.
**Migration**: Its rules and scenarios are now in "What the snap cache
records", "Where the snap cache records" and "Recording is best-effort
and private".
