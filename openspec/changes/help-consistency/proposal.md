# Proposal

## Why

A read of all 112 commands' and subcommands' help found it accurate on the
whole, but laid out in several ways. Each command's help was written as it
landed, and STYLE.md only shows two examples, so it has drifted:

- **Wrong or broken:**
  - `assertion --help` says `new` writes "a model, system-user or
    validation-set", leaving out confdb-schema and confdb-control.
    `assertion check --help` leaves out confdb-control.
  - `help_option` pads by bytes, so `store browse`'s
    `--arch <a>[,<a>…]` row is two columns short.
  - `auth keys`' second usage line isn't aligned.
  - `pkg`, `pkg files` and `pkg owner` print `~/snap/idiot/common/pkg/…`
    even in a source install.
- **State in help:** `model --help` lists the saved repositories, private
  URLs included, and `example --help` the built-in and saved examples.
  No other group's help shows saved state.
- **Structure:**
  - Options sometimes have no `Options:` heading: `auth list`,
    `auth status`, `run` and `pkg source add`.
  - Ten commands put Options before the description; the rest put it
    after.
  - About twenty leaf commands show only a usage line, so an optional
    `[<name>]` (a picker when left out) is never explained.
  - Groups' usage lines are `<subcommand>` in some and
    `<subcommand> [args...]` in others.
  - Environment sections are missing from `vm`, `pkg` and `example`.
  - `-o <file>|-o -` and `-o <file>` with "(- for stdout)" are both used.
  - `vm reset` and `vm delete` take `--yes` but don't list it.
  - `vm tpm`'s usage has no brackets.
  - `example --help` puts Options before Subcommands.
- **Wording:**
  - Subcommand rows mix commands ("List…"), descriptions ("Lists…")
    and noun phrases ("The snaps in…").
  - The picker is described three ways.
  - A few lines read oddly: `doctor`'s split paragraph, `init`'s "Bash
    shell integration", `status`'s "store credential", `vm vars`' "SB".

## What Changes

- **STYLE.md writes the help rules down**, and every command follows them:
  1. **Order:** `Usage:`, a description, then the sections. A group's
     sections are `Subcommands:` first; a leaf's are `Options:` first.
     Then its own tables (Fields, Types, Metrics, Permissions, keys),
     notes, `Environment:` and `Examples:`.
  2. **A description for every leaf:** at least one sentence, saying
     what the command does without its arguments where that matters
     ("Without a name: pick one in fzf.").
  3. **Every option under `Options:`** (or another named table such as
     `Filters:`), never bare.
  4. **Wording:**
     - Subcommand rows start with a verb, as a command ("List saved
       stores").
     - Descriptions say what the command does ("Lists the saved
       stores…").
     - The picker is "pick one in fzf" (an option: "no value: pick in
       fzf").
  5. **Group usage** is `idiot <group> <subcommand> [args...]`.
  6. **No saved state in help:** groups that list state name the command
     that does (`idiot model list`, `idiot example list`).
  7. **`-o <file>`** with "(- for stdout)" in its description.
- **`help_option`, `help_env` and `help_command` pad by characters**, not
  bytes.
- **The wrong and odd text listed above is fixed.** `pkg`'s help prints
  the real prefix (`IDIOT_PKG_DIR`). `vm`, `pkg` and `example` get
  Environment sections (`IDIOT_VM_DIR`, `IDIOT_PKG_DIR`/`IDIOT_PKG_CACHE`,
  `IDIOT_EXAMPLES_DIR`).
- **A unit check walks every command's help from the source tree.** It
  checks the rules a script can: Usage first, a description before the
  first section, no bare option rows, and the section order.

Help is on stderr, so no stdout and no eval-file changes. No command's
behaviour changes, and there are no new dependencies. Not included:
adding short flags (`-y` everywhere, `-n` for `pkg upgrade --dry-run`),
which would change what the commands accept, and moving `model` to a
different main-help group.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `command-layout`: adds "Help pages": every command's help has the same
  structure (usage, description, sections in order, options under a
  heading) and shows no saved state.

## Impact

- `share/common.sh`: the three padding helpers.
- Nearly every `cmd/` file's help block, and the groups' `help` files.
- `STYLE.md`: a "Help pages" section replacing the two examples.
- `tests/unit/help.sh` (new). `tests/bare-host.d/help` is unchanged: it
  already walks the tree for `Usage:`.
- `skills/using-idiot/`: no change needed. Its commands.md has its own
  wording, and no help text is quoted in it.
