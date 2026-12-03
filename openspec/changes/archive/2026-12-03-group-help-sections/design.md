## Context

Group help comes from two places. Most groups have a `cmd/<group>/help`
script with one `Subcommands:` heading (`store` and `auth` already split
theirs into blocks with blank lines). `vm` is a single file: its `main`
sends bare `idiot vm` to `do_run --help`, and `do_run` (boot's argument
parser) prints the one page used for `vm`, `vm help`, `vm --help` and
`vm boot --help`. That page lists the subcommands and boot's options
together.

`tests/unit/help.sh` checks every help page's shape: Usage first, a
description, option rows only under `Options:`, Environment and Examples
last. Its only mention of `Subcommands:` is that a group may start with it
without a description; every group here has one.

## Goals / Non-Goals

**Goals:**
- Labelled subcommand blocks for the four groups past eight subcommands.
- A `vm` group page without boot's options, and a `vm boot` page with them.
- One rule, in STYLE.md and the spec, that the unit check enforces.

**Non-Goals:**
- Changing any subcommand's name, description or behaviour.
- Collapsing or paging help, or a `--all` help mode.
- Labelling the main help's commands differently.

## Decisions

**Labels replace `Subcommands:`.** A grouped page has headings like
`Manage VMs:` and no `Subcommands:` above them. Nesting labels under
`Subcommands:` would need a second indent level that `help_command`'s
14-character column doesn't have, and the main help already uses plain
headings for blocks of commands. The headings use `help_heading`, so they
look like every other heading.

**The threshold is "more than eight".** That splits `vm` (17), `store`
(15), `pkg` (12) and `auth` (10), and leaves `assertion` (8) and the rest
flat. Eight rows fit on screen with their heading and read fine as one
list.

**Labels say what the commands act on.** The same as the main help:
`Active store` / `Saved stores` / `In the active store` mirror the
existing blocks in `store`, and `auth` follows the same pattern.
`vm`'s blocks: the VMs themselves, what you change inside a running one,
how you get into one, and its firmware and TPM. `logs` goes with
`Connect`, because it is how you see into a VM, stopped or running.

**`vm`'s group help is its own function.** `main` sends `""`, `-h`,
`--help` and `help` to a new `_vm_help`, which prints the usage (boot's
explicit form first, the shortcut, then `<subcommand> [args...]`), a
description, the four blocks, and "Boot's options: idiot vm boot --help".
`do_run`'s help keeps only boot: its usage (both forms), a description of
booting, `Options:`, the paragraphs about state and `--user`, and
`Environment:`. The bare form with options and `--help`
(`idiot vm --name a --help`) still reaches `do_run`, so it shows boot's
page, which is the one its options belong to.

**The check reads the headings.** `tests/unit/help.sh` gains a check for
every group page: count the subcommand rows (two-space indent, a name,
then the description column) under each heading before `Options:`,
`Environment:` or `Examples:`. More than eight in all with a
`Subcommands:` heading, or more than eight under any one heading, fails.
So does a row listed twice. It also checks that `vm --help` has no
`--memory` row and names `idiot vm boot --help`, and that `vm boot --help`
has `--memory` under `Options:` and no `install` row.

**Completion follows the help.** `share/complete.sh` builds Tab
completion from each command file's help: subcommands from rows under
`Subcommands:`, options from `help_option` rows. (Groups that are
directories, such as `store`, `auth` and `pkg`, list their subcommands from
`cmd/`, so their labels don't matter to it.) Two changes keep `vm`
completing as before. On a page whose usage names `<subcommand>`, rows
under any heading other than Options, Environment and Examples are
subcommands. And the usage line just before "(the same, shorter)" names
the subcommand a shorter form stands for (`boot` for `vm`, `clone` for
`example`): once a word that isn't a subcommand follows the command, or
the word being completed is an option, completion reads that
subcommand's help instead. `vm <Tab>` still lists the subcommands.

## Risks / Trade-offs

- Someone who looked up boot's options in `idiot vm --help` → that page
  names `idiot vm boot --help` on its own line.
- A new subcommand pushes a group past eight → the unit check fails and
  says so, pointing at the rule in STYLE.md.
