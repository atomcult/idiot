# shell-completion Specification

## Purpose
Tab completion for idiot and iot in bash, zsh and fish: commands, options and the values idiot already knows (saved names, fixed lists, snaps and channels its store commands have seen), offline and quick enough for a key press.

## Requirements

### Requirement: The completion interface
`idiot __complete <word>...` SHALL print, on stdout, one candidate per
line for the last word given: the words are what follow `idiot` on the
command line, and the last one is the word being completed (empty for a
new word). Only candidates that start with that word SHALL be printed,
in a stable order. When files are what the position takes, or nothing
else matches, it SHALL print the single line `:files`, telling the shell
to complete file names instead. It SHALL print nothing else on stdout,
nothing on stderr, and exit 0, whatever the words.

It SHALL read only idiot's own files (`cmd/`, `share/` and the user's
idiot state), with no network, store, ssh or sudo, and finish quickly
enough to answer each Tab. It SHALL run confined under the snap, SHALL NOT
need the shell integration's eval file, SHALL NOT count as an invocation
or show the daily credential-expiry warning, and SHALL NOT be listed in
`idiot help`.

#### Scenario: A group's subcommands
- **WHEN** the completion function runs `idiot __complete store u`
- **THEN** stdout is `unset` and `use`, one per line, and nothing goes to stderr

#### Scenario: Everything at the top level
- **WHEN** it runs `idiot __complete ''`
- **THEN** stdout lists every top-level command (`arch`, `assertion`, `auth`, … `vm`) and no old command name

#### Scenario: No eval file needed
- **WHEN** `idiot __complete auth ''` runs in a shell where the integration isn't loaded
- **THEN** it answers with the auth subcommands, not with the "needs the shell integration" error

#### Scenario: Files
- **WHEN** it runs `idiot __complete inspect image ''`
- **THEN** stdout is `:files`

### Requirement: Completion in each shell
The completion that `idiot init` sets up SHALL complete the `idiot` and
`iot` functions in bash, zsh and fish by running `idiot __complete` with
the words before the cursor, through the idiot executable directly (not
through the `idiot` function, so no eval file is made and nothing is
evaluated). It SHALL offer the candidates printed, and on `:files` the
shell's own file-name completion. A word with spaces or a candidate with
characters special to the shell SHALL be passed and inserted quoted as the
shell quotes file names. In zsh, when the completion system (`compinit`)
isn't loaded, `idiot init zsh` SHALL leave completion out without an error
or a message, and set it up when the integration is loaded after
`compinit`.

#### Scenario: Tab in bash
- **WHEN** the user has run `eval "$(idiot init bash)"` and presses Tab after `idiot store u`
- **THEN** bash offers `unset` and `use`

#### Scenario: iot completes too
- **WHEN** the user presses Tab after `iot auth use `
- **THEN** the saved credentials are offered, as for `idiot`

#### Scenario: Files in fish
- **WHEN** the user has run `idiot init fish | source` and presses Tab after `idiot inspect image `
- **THEN** fish offers file names

#### Scenario: zsh without compinit
- **WHEN** a zsh user's rc file evaluates `idiot init zsh` before (or without) running `compinit`
- **THEN** the integration loads with no error and no message, and the `idiot` function works as before

### Requirement: Subcommands and options
At each position the candidates SHALL be:
- after `idiot`, or after a group (`auth`, `store`, `vm`, …), that
  group's subcommands, from the commands that exist under `cmd/`;
- for a word starting with `-`, the options the command's own help
  lists (its `help_option` lines), long and short;
- for a command with a shorter form (`idiot example <repo>` for
  `idiot example clone`), once a word other than a subcommand follows it
  or the word being completed starts with `-`: the options and values of
  the subcommand the shorter form stands for, as its help says;
- after an option whose help shows a value (`--cred <name>`), that
  option's values;
- otherwise the command's positional values. For the first positional
  word, completion's own values for that command come first; without
  any, the fixed values the command's help lists (its `help_command`
  rows that aren't subcommands). A command's subcommands are the rows
  under a `Subcommands:` heading or, on a page whose usage names
  `<subcommand>`, the rows under its labelled blocks.

#### Scenario: Options from the help
- **WHEN** it runs `idiot __complete store metrics ce-dummy --we`
- **THEN** stdout is `--weekly`

#### Scenario: A first word from the help
- **WHEN** it runs `idiot __complete init ''`
- **THEN** stdout is `bash`, `fish` and `zsh`, the shells `idiot init --help` lists

#### Scenario: The shorter form's options
- **WHEN** it runs `idiot __complete example pc-gadget --ba`
- **THEN** stdout is `--bare`, an option `idiot example clone --help` lists

#### Scenario: No shorter form for vm
- **WHEN** it runs `idiot __complete vm --mem`
- **THEN** stdout is empty: `vm` has no options of its own

#### Scenario: Subcommands from labelled blocks
- **WHEN** it runs `idiot __complete vm s`
- **THEN** stdout is `scp`, `snapshot`, `ssh` and `stop`

### Requirement: Files, and values idiot can't know
Completion SHALL offer `:files` only where the command takes a file. A
position takes a file when its placeholder in the command's help names
one:
- for an option, the placeholder its `help_option` row shows;
- for a positional word, the placeholder at that place in the command's
  usage line (options and their values don't count as places).

Placeholders that name a file are those containing `file`, `dir`,
`image`, `disk`, `src` or `dst`, or ending in `.img`, `.json` or
`.model` (`<file>`, `<file|->`, `<state-dir>`, `<a.img>`, `<file.json>`),
and `-o`'s value.

Every other position with no known candidates SHALL offer nothing,
never `:files`. That covers a value idiot can't know (a number, a date,
a glob, a search term, a URL, a new name), and a position the usage
line doesn't have at all (a command that takes no arguments).

#### Scenario: A value idiot can't know
- **WHEN** it runs `idiot __complete store browse --name ''`
- **THEN** stdout is empty (not `:files`) and it exits 0

#### Scenario: A file
- **WHEN** it runs `idiot __complete assertion new model -o ''`
- **THEN** stdout is `:files`

#### Scenario: No arguments
- **WHEN** it runs `idiot __complete status ''`, `idiot __complete vm list ''` or `idiot __complete pkg refresh ''`
- **THEN** stdout is empty

#### Scenario: A new name
- **WHEN** it runs `idiot __complete auth add ''` or `idiot __complete profile save ''`
- **THEN** stdout is empty

#### Scenario: A file option that offered nothing
- **WHEN** it runs `idiot __complete assertion new system-user --from ''`, `idiot __complete pkg source add --key ''` or `idiot __complete kernel --dest ''`
- **THEN** stdout is `:files`

#### Scenario: A value with a bracket in its placeholder
- **WHEN** it runs `idiot __complete assertion new model --snap ''`
- **THEN** stdout has no word taken from the placeholder (no `optional]`)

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
- VMs, also for `vm vars`, `vm tpm` and the `--name <vm>` of `assertion
  new` and `inspect image`;
- model repositories: `model remove` and `model update`;
- idiot pkg's installed packages: `pkg remove`, `pkg files` and `pkg
  show`; its sources: `pkg source remove`;
- the snaps a model's writer proposes: `assertion new --no-snap`.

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

#### Scenario: A VM for vm vars
- **WHEN** VM `a` exists and it runs `idiot __complete vm vars ''`
- **THEN** stdout is `a`

#### Scenario: Every --cred
- **WHEN** credential `work` is saved and it runs `idiot __complete vm install --cred ''`
- **THEN** stdout is `work`

### Requirement: Every argument has a completion rule
The unit tests SHALL check every command's positional words and every
option that takes a value against the kind of completion it should give,
in a seeded state (a VM, a credential, a store, a profile, a model
repository, an installed package, a source):
- files (`:files`);
- values (names from idiot's state, fixed values, or the caches);
- nothing.

They SHALL fail for a position with no expected kind recorded, so a new
command or option has to say how it completes.

#### Scenario: A new option without a rule
- **WHEN** a command's help gains `--widget <name>` and the test's table has no row for it
- **THEN** the completion check fails naming that command and option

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
- `kernel --series` and the kernel's first word: every series idiot
  ships, not only those its help shows;
- `kernel --flavour` and the kernel's second word: the flavours idiot
  ships.

#### Scenario: A member's role
- **WHEN** it runs `idiot __complete store members --role ''`
- **THEN** stdout is `access`, `admin`, `review` and `view` (not `:files`)

#### Scenario: A kernel flavour
- **WHEN** it runs `idiot __complete kernel noble ra`
- **THEN** stdout is the shipped flavours starting `ra`, among them `raspi`

#### Scenario: An older kernel series
- **WHEN** it runs `idiot __complete kernel bi`
- **THEN** stdout is `bionic`, though `idiot kernel --help` shows only the newest series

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

### Requirement: Assertion keys from the cache
Commands that see assertion keys SHALL record them for completion, under
`IDIOT_CACHE_DIR/complete/`:
- per brand account: model names, and signing-key names with their
  SHA3-384, from `idiot store models`, `idiot store signing-keys` and
  `idiot assertion fetch model`;
- per account: validation-set names, from `idiot assertion list
  validation-set` and `idiot assertion fetch validation-set`.

Recording SHALL be best-effort and private, as the snap cache's is. A
listing SHALL replace that brand's or account's names, and a fetch SHALL
add one.

`idiot __complete` SHALL make no network request. For `idiot assertion
fetch` it SHALL offer:
- **after `account-key`:** the names of this machine's keys (`snap
  keys`), and the cached signing-key names of the active store's brand;
- **after `model`:** `<name>/<model>` for each cached model of a
  brand, or `<name>/` for a brand with none cached. `<name>` is a name
  `fetch` accepts for the brand: a saved credential's name (for its
  cached account), a saved store whose brand has been looked up, or
  otherwise the brand's account ID (a brand seen only through `fetch`,
  such as `canonical`);
- **after `validation-set`:** the cached `<account-id>/<name>` pairs.

#### Scenario: Models after a listing
- **WHEN** `idiot store models` has listed `nas` and `ls-demo` for the brand of saved store `iot`, and it runs `idiot __complete assertion fetch model iot/`
- **THEN** stdout is `iot/ls-demo` and `iot/nas`

#### Scenario: Keys by name
- **WHEN** `snap keys` lists `brand-key` and `idiot store signing-keys` has listed `serial-key` for the active store's brand, and it runs `idiot __complete assertion fetch account-key ''`
- **THEN** stdout is `brand-key` and `serial-key`

#### Scenario: Validation sets seen
- **WHEN** `idiot assertion list validation-set` listed `kiosk-set` for account `abcDEF123`, and it runs `idiot __complete assertion fetch validation-set ''`
- **THEN** stdout includes `abcDEF123/kiosk-set`

#### Scenario: Nothing seen yet
- **WHEN** nothing has been recorded, credential `work` is saved with a cached account, and it runs `idiot __complete assertion fetch model ''`
- **THEN** stdout is `work/`, and no request is made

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

### Requirement: Candidates are plain words
Every candidate `idiot __complete` prints SHALL be a plain word: letters,
digits and `. _ / + : = , @ -` only (`:files` aside, which asks the shell
for files). A value from idiot's state or caches with any other character
SHALL NOT be offered. The cache of models, signing keys and validation
sets idiot has seen SHALL record only names made of those characters, so
a store's answer can't put anything else there.

#### Scenario: A cached name a shell would act on
- **WHEN** the cache of a brand's models holds the lines `pi5-model` and `x;touch /tmp/owned`, and the user completes `idiot assertion fetch model <brand> ` with Tab in bash
- **THEN** `pi5-model` is offered and the other line is not

#### Scenario: Never recorded
- **WHEN** the Model Service's answer for a brand names a model `a$(id)` and idiot records what it saw
- **THEN** the cache for that brand doesn't hold that name

#### Scenario: Ordinary names unchanged
- **WHEN** `idiot store channels ce-dummy` showed `latest/stable` and `2.0/edge`, and it runs `idiot __complete store check ce-dummy --channel ''`
- **THEN** both are printed, as before
