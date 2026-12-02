# shell-completion Specification

## Purpose
TBD - created by archiving change shell-completion. Update Purpose after archive.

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

### Requirement: What completes
At each position the candidates SHALL be:
- after `idiot`, or after a group (`auth`, `store`, `vm`, …), that
  group's subcommands, from the commands that exist under `cmd/`;
- for a word starting with `-`, the options the command's own help
  lists (its `help_option` lines), long and short;
- after an option whose help shows a value (`--cred <name>`), that
  option's values;
- otherwise the command's positional values.

The values SHALL come from:
- credentials: `--cred`, and the name for `auth use`, `auth remove`,
  `auth export` and `auth bind` (the saved credentials, not the hidden
  files beside them);
- stores: `store use` and `store remove`;
- profiles: `profile use` and `profile remove`;
- VMs: `--name`, and the VM name `vm stop` and the `vm` commands that
  take one positionally expect;
- architectures: `arch set` and `--arch` (the store's architectures);
- `init`: `bash`, `zsh` and `fish`;
- `inspect state --view`: `snaps`, `connections`, `changes`, `systems`
  and `tree`;
- assertion types: `assertion new` and `edit` (model, system-user,
  validation-set), `assertion list` (validation-set, confdb-schema),
  and `assertion fetch` (the types it fetches);
- `store metrics --metric`: its metric names;
- `run`: the tools `idiot run --list` lists;
- files: the positions that take a file (images, snaps, drafts,
  signed assertions, `-o` and similar), as `:files`.

A position with no known candidates SHALL fall back to files.

#### Scenario: Options from the help
- **WHEN** it runs `idiot __complete store metrics ce-dummy --we`
- **THEN** stdout is `--weekly`

#### Scenario: A saved credential
- **WHEN** credentials `work` and `ce-admin` are saved and it runs `idiot __complete auth use ''`
- **THEN** stdout is `ce-admin` and `work`

#### Scenario: An option's value
- **WHEN** VMs `a` and `b` exist and it runs `idiot __complete vm ssh --name ''`
- **THEN** stdout is `a` and `b`

#### Scenario: A fixed list
- **WHEN** it runs `idiot __complete inspect state --view s`
- **THEN** stdout is `snaps` and `systems`

#### Scenario: Nothing saved yet
- **WHEN** no profiles are saved and it runs `idiot __complete profile use ''`
- **THEN** stdout is empty and it exits 0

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
