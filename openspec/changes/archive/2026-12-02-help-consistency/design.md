# Design

## Context

- **Help formatters** (`share/common.sh`): `help_heading`,
  `help_command` (14-column name), `help_option` and `help_env`
  (22-column name). They pad with `$((N - ${#1}))`. `${#}` counts bytes
  in dash, the snap's and Ubuntu's `sh`, so a name with `…` comes out two
  columns short.
- **Free-form rows:** some help is written with `say` directly:
  `kernel`'s Series and Flavours, `example`'s Examples, the
  `Sheet keys:`/`Explorer keys:` tables (via `help_option`), and
  `auth keys`' status table.
- **Completion reads help** (`_cp_help` in `share/complete.sh`):
  - a `help_option`-shaped row starting with `-` is an option;
  - a `help_command`-shaped row (description at column 16 or less) under
    a `Subcommands` heading is a subcommand;
  - under any other heading, such a row is a fixed value for the first
    word.

  So moving rows between headings, or changing a row's shape, can change
  what Tab offers. For example, `prompt`'s Fields rows make `idiot prompt
  <Tab>` offer `arch cred lp profile store`, which `prompt` doesn't take.
- **`tests/bare-host.d/help`** checks that every command's help has
  `Usage:`, through the snap. There is no offline check of the help's
  shape.

## Goals / Non-Goals

**Goals:**
- One structure for all help, written in STYLE.md and checked by a unit
  test.
- The wrong text fixed, and no saved state in help.

**Non-Goals:**
- New flags or aliases (`-y`, `-n`): that would change what commands
  accept.
- Rewording the main help or moving `model` between its groups.
- Changing `_cp_help`'s parsing.

## Decisions

**Pad by characters: count the bytes that aren't UTF-8 continuation
bytes.**
`printf '%s' "$1" | LC_ALL=C tr -d '\200-\277' | wc -c` gives the
character count in any locale: under the snap the locale may be C, so
`wc -m` can't be relied on. All three padding helpers use it, through
one `_help_pad <width> <name>`. It is called once per help row, and
help isn't on a hot path.

**Sections: Usage, description, then the rest in a fixed order.**
- A group: `Subcommands:` first.
- A leaf: `Options:` first.
- Then the command's own tables (`Fields:`, `Types:`, `Metrics:`,
  `Permissions:`, `Filters:`, `Sheet keys:`, `Explorer keys:`), then
  more prose, `Environment:`, `Examples:`.

A note on one option may stay as prose after Options, as `vm boot`'s
paragraph on `--user` does. The description is what has to come first.

**Wording:**
- **Rows** in Subcommands are commands ("List saved stores", "Show the
  active store"). That is how most rows read today.
- **Descriptions** say what the command does ("Lists the saved stores…",
  "Prints…"), as most leaf descriptions read today.
- **The picker** is "Without a name: pick one in fzf." For an option
  with an optional value it is "no value: pick in fzf". `example
  --subdir` uses nnn, and says so the same way.

**No saved state in help.**
`model help` drops its Built-in and User lists, and `example --help` its
Built-in and Saved lists. Each ends with a line naming its `list`
command. `list` prints exactly what help printed.

**The unit check (`tests/unit/help.sh`)** walks `cmd/` as
`bare-host.d/help` does, from the source tree with `NO_COLOR=1`, and
runs each command's `--help` (vm's and example's own subcommands
included). For each it checks:
- the first line starts with `Usage:`;
- the first section heading comes after at least one prose line,
  except for groups, whose `Subcommands:` may come straight after the
  usage;
- every line starting with two spaces and a `-` follows an `Options:`
  or `Filters:` heading (or another table that lists options);
- `Environment:` and `Examples:`, when present, come after `Options:`
  and `Subcommands:`;
- a group's usage ends `<subcommand> [args...]`.

It never needs the network or a snap, and runs in `make test-sh`.

**Completion stays as it is.**
Before the edits, record `idiot __complete <path> ''` for every command
and group, and `<path> --` (options). Compare afterwards: only
deliberate differences may remain, and the commit message names each.
`prompt`'s stray first-word values are one of these: Fields keeps its
rows, so they stay. Fixing that belongs to completion, not here.

## Risks / Trade-offs

- [A large, mechanical diff across almost every `cmd/` file] → It is
  split by group, one commit each, with the unit check added first, so
  each commit shows the check getting further.
- [Completion changes as rows move] → The before/after diff of
  `__complete` answers.
- [Users who read the repositories in `model --help`] → `idiot model
  list` shows them, and the help says so.
