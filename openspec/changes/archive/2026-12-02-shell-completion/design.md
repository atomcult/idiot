# Design

## Context

- **`cmd/init`** prints the `idiot` and `iot` functions and the prompt
  helper for bash/zsh (one heredoc) and fish (another). The functions
  run the executable baked in as `bin_quoted`: `/snap/bin/<instance>`
  under the snap, else the installed launcher, else the checkout's
  `idiot`.
- **The dispatcher (`idiot`)** resolves aliases, counts the invocation,
  warns once a day about the active credential's expiry, and then runs
  `cmd/<cmd>` (a file) or dispatches into `cmd/<group>/` (a directory,
  with a `help` file). Commands that change the environment call
  `require_wrapper`.
- **Commands are not all directories.** Groups like `auth`, `store` and
  `assertion` are directories, but `vm` is one 1,900-line file with its
  own subcommands (`boot`, `ssh`, `snapshot create`, …), dispatched with
  a `case` inside it.
- **Every command prints its own help** on `--help`, with
  `help_heading`, `help_command` (14-character name column) and
  `help_option` (22-character flag column), all to stderr, and none of it
  needs the shell integration (`asks_help`). With `NO_COLOR` set, the
  lines are plain text. A leaf's help runs in about 7 ms (measured:
  `cmd/vm ssh --help`, `cmd/store/metrics --help`).
- **Saved names live in idiot's own state directories:**
  `IDIOT_AUTH_DIR` (credentials, plus dot-files beside them),
  `IDIOT_STORES_DIR`, `IDIOT_PROFILES_DIR` and `IDIOT_VM_DIR`
  (`vm_names` in `share/vm.sh`). `STORE_ARCHES` is in `share/arch.sh`.
  `idiot run --list` reads the component indexes in `share/components/`.

## Goals / Non-Goals

**Goals:**
- One implementation behind all three shells.
- Commands, subcommands and options that can't drift from the help.
- Fast enough for every Tab, under the snap too.

**Non-Goals:**
- Values that need the network: snap names, channels, store IDs from
  the account, validation set names.
- Completing inside a VM (`vm ssh -- …`, `vm scp` remote paths).
- Descriptions next to candidates (zsh and fish can show them). They
  would need a second output column and per-shell formatting; the help
  is one `idiot <cmd> help` away.
- bash-completion package integration (installing a file under
  `/usr/share/bash-completion`): the init line already in every rc file
  is enough, and the snap can't install files there.

## Decisions

### `__complete` reads each command's own help

The candidates for a word come from running the command's help, not from
a list kept by hand:
- For a **directory** (`cmd/store`), the subcommands are its files
  (except `help`, which is still offered as a word).
- For a **file**, `__complete` runs `NO_COLOR=1 cmd/<path> [<sub>…]
  --help 2>&1 >/dev/null`, and reads:
  - under a `Subcommands:` heading, the `help_command` names: `vm`'s
    `boot` … `tpm`, and `vm snapshot`'s `create` … `delete`;
  - every `help_option` line: the words that start with `-` (`-f, --file
    <file>` gives `-f` and `--file`, `--gfx / --no-gfx` gives both), and
    whether a value follows (`<…>` or `[<…>]`).
- A word already typed that is one of those subcommands is walked into,
  so `vm snapshot create --name ` reads `vm snapshot create --help`.

That keeps help and completion together: an option added to a command's
help completes with no other change. It costs one help run per Tab
(~7 ms), plus the snap's startup when installed as a snap.

*Alternative:* scanning the files for `help_option` statically. That
breaks on `cmd/vm`, where one file holds every subcommand's options, so a
static scan can't tell `vm ssh`'s options from `vm boot`'s.

*Alternative:* a hand-written table per command. It would drift, and it
is about a hundred options to keep in step.

### Values from one table in `share/complete.sh`

What an option's value or a positional word completes to is a small
`case` on the command path and the option (or position), for example:
- `*:--cred`, `auth\ use:1`, … → credentials;
- `store\ use:1`, `store\ remove:1` → stores;
- `*:--name` under `vm …` → VMs;
- `*:--arch`, `arch\ set:1` → `STORE_ARCHES`;
- `inspect\ state:--view` → the five views;
- `store\ metrics:--metric` → the metric names;
- `run:1` → the tools in `share/components/*`;
- known file positions and file-valued options (`-o`, `--from`,
  `--file`, …) → `:files`.

Anything not in the table, positional or valued, is `:files`. The table
is the one place a new value source is added. Credential names are the
plain files in `IDIOT_AUTH_DIR` (never the `.store.*`/`.expires.*`
dot-files or `.new.*` temporaries).

### The protocol: candidates, or `:files`

`__complete` prints only the candidates that start with the current
word, sorted, one per line, or the one line `:files`. Each shell then
does what it does best with files (bash `compgen -f`/`compopt -o
filenames`, zsh `_files`, fish `__fish_complete_path`). Filtering in sh
keeps the three shells' functions short, and the same in behaviour.

The command never fails: unknown words, a missing help or a broken state
directory give no candidates and exit 0, and stderr is always empty, so
nothing ever prints over the user's command line.

### Routed first in the dispatcher

`__complete` is handled in `main` before alias resolution, counting, the
expiry warning and any `require_wrapper`. It isn't in `idiot_help`, and
`cmd/__complete` isn't a file (so it never shows up as a command). It
isn't a host command, so under the snap it runs confined: everything it
reads is idiot's own (`cmd/`, `share/`, `SNAP_USER_COMMON`).

### The shell functions call the executable, not `idiot`

The completion functions run `${bin_quoted} __complete …` directly. The
`idiot` function would make and evaluate an eval file on every Tab, for
nothing.

- **bash:** `complete -F _idiot_complete idiot iot`. The function passes
  `"${COMP_WORDS[@]:1:COMP_CWORD}"` (the words up to and including the
  current one), fills `COMPREPLY` with `mapfile`-free `while read`, and
  on `:files` uses `compopt -o filenames` with `compgen -f`.
- **zsh:** a `_idiot` function using `words[2,CURRENT]`, `compadd` for
  candidates and `_files` on `:files`, registered with `compdef _idiot
  idiot iot` only when `compdef` is defined (`(( $+functions[compdef]
  ))`), so loading the integration before `compinit` is silent.
- **fish:** `complete -c idiot -c iot -f -a '(__idiot_complete)'`, where
  `__idiot_complete` passes `(commandline -opc)[2..]` plus `(commandline
  -ct)`, and on `:files` prints `__fish_complete_path`'s results.

### Docs

`idiot init --help` says the integration sets up completion; the README's
shell setup says Tab works after it; the skill's commands reference
mentions `__complete` only as internal (agents don't need it).

## Risks / Trade-offs

- **[Snap startup on every Tab]** `/snap/bin/idiot` adds snap-confine's
  startup (tens of ms) to the help run. → Acceptable for Tab; measured
  in the tests, and the help runs only for leaf files, not for directory
  groups.
- **[A command whose help has side effects or is slow]** → Help is
  required not to need the integration and to be quick (the help spec);
  `__complete` runs it with stdin from `/dev/null` and a short
  `timeout` when `timeout` exists, and treats a failure as no options.
- **[zsh users who load the integration before `compinit`]** get no
  completion until they reorder their rc. → The help and README say to
  put the line after `compinit`.
- **[Values that look like options]** Credential and store names may
  start with `-` (`validate_cred_name` allows it). → The position decides,
  not the word: after a value-taking option (`--cred `) or at a name's
  position (`auth use `), the saved names are offered whatever they start
  with; a word starting with `-` is read as an option only where the
  command takes options.
