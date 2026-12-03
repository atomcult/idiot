# Design

## Context

- `cmd/vm`'s `main` sends any unknown word to `do_run` (boot). Both
  `_vm_help` and boot's help print `idiot vm [options] <image> (the
  same, shorter)`, and `share/complete.sh` turns that line into a `d`
  record. `example` uses the same mechanism for `idiot example <repo>`.
- `complete_values` (`share/complete.sh`) is a table of `path:position`
  cases ending in `*) printf ':files'`. Commands not in the table get
  files for every positional and every option value.
- `_cp_help` already parses each command's help into records: `s`
  subcommands, `p` fixed values, `o` options, `l` literal values, `d`
  the default subcommand.

## Goals / Non-Goals

**Goals:**
- Completion is decided by what the help says the position is, so a
  help page is enough to complete right.
- A test that fails when a position has no rule.

**Non-Goals:**
- Network lookups on Tab (unchanged: never).
- Completing package names for `pkg install`. The index is large, and
  idiot pkg's search exists for that.
- Removing `example`'s shortcut. It isn't overloaded the way `vm` was,
  because `example`'s subcommands are few and its repo names are known.

## Decisions

### 1. Placeholders decide files

`_cp_help` gains two records:
- `v <option> <placeholder>`, for each `help_option` with a value;
- `u <n> <placeholder>`, for the nth positional placeholder in the usage
  line. The parser skips `[--opt <x>]` pairs and option words, takes
  `<x>` and `[<x>]` in order, and treats `<x>...` as repeating.

`complete_values`' table still wins. When it has no case, the fallback
looks up the placeholder:
- a file-ish placeholder (`file`, `dir`, `image`, `disk`, `src`, `dst`,
  `.img`, `.json`, `.model`) gives `:files`;
- anything else, or no placeholder at all, gives nothing.

`-o` stays files explicitly.

**Rejected:** listing every file position in the table. That's the
drift that caused this; the help is already the source of truth.

### 2. The `optional]` bug

The `l` (literal values) parser splits `<name>[=<channel>][,optional]`
on `[`/`,`. Literal values will only come from a placeholder written as
a choice (`<a|b|c>` or `(a|b)`), never from text after `]`.

### 3. State lists

New `complete_values` cases, each reading only local state:
- VMs: `"vm vars:#1" | "vm tpm:#1" | *:--name` (the `--name <vm>`
  rows; `vm` already has these);
- model repositories: the directory names under `IDIOT_MODELS_DIR`;
- `pkg` installed packages: idiot pkg's state file (the installed list
  `pkg list` reads), names only;
- `pkg source remove`: `IDIOT_PKG_DIR/sources/*` ids;
- `--no-snap`: the model essentials sh already knows (`as_essentials`
  for the host arch, names only), plus `console-conf`.

`vm install --cred` failed because `vm`'s subcommand options are parsed
from `idiot vm <sub> --help` and the `*:--cred` case was keyed on a path
that didn't match. The fix is in the path normalisation, not a special
case.

### 4. The sweep test

`tests/unit/complete-all.sh`:
1. walks `cmd/` (and `vm`'s subcommands from its help);
2. for each command, collects positions `#1..` from the `u` records,
   and each `v` option;
3. runs `idiot __complete` in a seeded state (a VM, a credential, a
   store, a profile, a model repository, an installed package stub);
4. classifies each answer as `files`, `values` or `nothing`, and
   compares it with `tests/unit/complete-all.table`, one
   `command<TAB>position<TAB>kind` row per line. Splitting `values` into
   state, fixed and cache would only restate `complete_values`' table.
   The three kinds catch the drift that matters: files where none go, a
   name list gone missing, or a new option with no rule.

It runs the completion functions in its own shell, not `idiot`. Each
help page is parsed once (`IDIOT_COMPLETE_MEMO`, a directory kept only
while the test runs), and each command file is swept in the background.
That takes about 1.5 s, where about 250 separate `idiot __complete` runs
took 8 s. `COMPLETE_ALL_WRITE=1` writes the table from the current
answers, for review with `git diff`.

A position missing from the table fails with a message to add a row.

### 5. Removing vm's shortcut

`main`'s `*)` becomes `die "unknown subcommand: ${1} — see: idiot vm
--help"`. That covers `--tpm` and other options too, since they start
with `-` and were also boot's. Boot's help loses the shorter usage
line, so completion's `d` record for vm disappears on its own.

## Risks / Trade-offs

- **Scripts and muscle memory using `idiot vm --tpm core.img` break.**
  There are no announced users, and the error says what to run instead
  (`idiot vm --help` lists `boot` first).
- **A help placeholder that names a file badly gives wrong completion.**
  The sweep test pins every position, so a change shows up there.
- **The sweep test may be slow.** There are about 200 `__complete` runs
  of roughly 10 ms each. If it's over a few seconds, it runs per command
  in one shell.
