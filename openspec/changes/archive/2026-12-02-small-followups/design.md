# Design

## Context

- **`cmd/example`** dispatches its subcommands in `main`'s `case`:
  - `list` calls `list_known`;
  - `add`, `remove`, `drop` and `update` call `do_<name> "$@"`, which
    read `$1` as a name or URL.

  Only the bare `-h|--help|help` and `clone --help` reach the help.
  The dispatcher's `asks_help` already lets these run without the
  integration and without a handoff: it is the command that misreads the
  flag.
- **`complete_words`** (`share/complete.sh`) answers the first positional
  word from the help's `s` and `p` rows when there are any. Only when
  there are none does it call `complete_values` for `#1`.
  `cmd/kernel`'s help prints its series and flavours with two-space
  indented rows. `_cp_help` reads those as `p` rows, but `kernel --help`
  shows only the newest six series.
- **`cmd/assertion/sign`** ends with `Publish it with: idiot assertion
  push <file>` for a validation set or confdb schema written to a file. It
  quotes the file name with `shell_quote` when it needs quoting.

## Goals / Non-Goals

**Goals:**
- Help for every `example` subcommand, as every other command has.
- `kernel <Tab>` offering every shipped series.
- A pointer from a signed model to `image build`.

**Non-Goals:**
- Reworking how `_cp_help` reads help rows.
- Making `kernel --help` list every series: the help stays short on
  purpose, and the fzf picker shows them all.
- A doctor check for `ubuntu-image`: core-fixes added it.

## Decisions

**`example`: a help check at the top of each subcommand's branch.**
Each branch checks its first argument for `-h`, `--help` or `help`
before calling `do_*` or `list_known`. It then prints a small usage
function, `_usage_<sub>`, with `help_heading` and `help_option`, and
exits 0. This is the pattern `clone` already uses.

A saved example called `help`, `-h` or `--help` couldn't be removed by
that name afterwards. `add` accepts letters, digits, hyphens and
underscores in any position today, so it would save `-h`. It will also
refuse a name starting with `-`, and the name `help`, so no new example
gets one of those names.

**Completion: the value table first, then the help, for the first word.**
In `complete_words`' first-word branch, call
`complete_values "${_cw_path}" '#1' …` first. Use its answer when it is
non-empty and not `:files`; otherwise use the help's `s`/`p` rows as
today; otherwise fall back to the table's answer (`:files` or nothing).
This order is general rather than a kernel special case: when idiot keeps
a first word's values, they are the authority, and help rows are a
fallback for commands with no entry.

Today's `#1` entries were written for commands whose help has no `p`
rows, so for most of them nothing changes. Task 1.2 compares every `#1`
entry's output before and after, to catch one whose help rows differed
from its table.

**`kernel:#1` reads `share/kernels/series`** with `_cp_column`, beside
the `--series` entry.

**`sign`: one more closing line, for models.** When `type` is `model` and
`out` isn't `-`, it prints `Build an image with: idiot image build
<file>`, with the same quoting as the push line. A classic model
(`classic: true`) gets no line, since `image build` refuses classic
models.

## Risks / Trade-offs

- [The first-word reorder changes some other command's first word] →
  Task 1.2 diffs every `#1` entry before and after. Any difference
  is either kept, as a fix, or its entry is changed so the old answer
  comes back.
- [`help` as an example name] → Refused by `add` from now on. An
  existing saved `help`, if anyone has one, needs removing by deleting
  its file under the data directory.
