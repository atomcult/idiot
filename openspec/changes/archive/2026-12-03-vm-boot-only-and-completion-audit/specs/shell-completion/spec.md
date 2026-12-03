## MODIFIED Requirements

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

## ADDED Requirements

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
