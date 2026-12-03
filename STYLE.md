# Style guide

This document describes the conventions used throughout this codebase. All
new commands and helpers should follow them so that the project reads as one
coherent thing.

---

## Shell dialect

Everything is POSIX `sh`. No bashisms — no `[[`, no `$(( ))` arrays, no
process substitution, no `local` outside a function. The shebang is always:

```sh
#!/usr/bin/env sh
```

---

## Line length

Target 80 characters. Hard limit 100 — no line should exceed it except:

- String literals that cannot be broken without changing their value (URLs,
  error messages with embedded quotes, heredoc bodies)
- `# shellcheck disable` pragmas

When a command invocation or condition would push past the limit, break it
after the operator (`|`, `||`, `&&`) or with a trailing `\`, and indent the
continuation one level. shfmt enforces this (`binary_next_line = false`, so
operators end the line rather than start the next one):

```sh
GIT_TERMINAL_PROMPT=0 git ls-remote --heads "${url}" 2>/dev/null |
	sed 's|.*refs/heads/||' | sort

[ -n "${name}" ] && [ -n "${store_id}" ] ||
	die "usage: idiot store add <name> <store-id>"
```

## Indentation

shfmt decides, via `.editorconfig`: files ending in `.sh` (the `share/`
modules) use 4 spaces; `idiot` and everything under `cmd/` (no extension)
use tabs. Run `make fmt` rather than indenting by hand.

Multi-option `fzf` calls always use one flag per line:

```sh
fzf \
    --header-lines=1 \
    --no-sort \
    --prompt="change> " \
    --preview="snap change {1}" \
    --preview-window="down:60%:wrap"
```

---

## File headers

Every script begins with a two-line header:

```sh
#!/usr/bin/env sh
# cmd/store/add - save a Dedicated Snap Store ID under a human-readable name
```

The comment on line 2 uses the actual file path relative to the project root,
followed by a dash and a one-line description in sentence-fragment style
(lowercase, no period).

Leaf commands that accept arguments add a `# Usage:` line on line 3:

```sh
#!/usr/bin/env sh
# cmd/store/add - save a Dedicated Snap Store ID under a human-readable name
# Usage: idiot store add <name> <store-id>
```

Commands that write eval-able output add an `# Outputs:` line after that:

```sh
#!/usr/bin/env sh
# cmd/arch/set - set the target architecture for store operations
# Usage: idiot arch set [<architecture>]
# Outputs: eval-able export statements (via the eval file)
```

Host commands (see CLAUDE.md: anything needing tools other than fzf, the
network, or the user's files) add `# idiot: host` on the line after the
name line; the dispatcher reads it, so spell it exactly:

```sh
#!/usr/bin/env sh
# cmd/vm - launch and connect to a QEMU VM
# idiot: host
```

When more context is essential (e.g. `cmd/init`), additional comment lines
follow the header block before the first blank line.

---

## Sourcing `share/common.sh`

Every command sources `share/common.sh` immediately after the header, using a
path relative to its own location:

```sh
# One level deep (cmd/<command>):
. "$(dirname "${0}")/../share/common.sh"

# Two levels deep (cmd/<group>/<subcommand>):
. "$(dirname "${0}")/../../share/common.sh"
```

---

## Comments

Write a comment only when the **why** is not obvious from the code itself.
Don't narrate what the code does — a reader can see that.

Good (explains a non-obvious constraint):

```sh
# Launchpad does not support shallow clones
git clone "${url}" "${dest}"
```

Bad (restates the code):

```sh
# Clone the repository
git clone "${url}" "${dest}"
```

**Function headers in `share/common.sh`** use a short prose description followed
by `# $N:` lines for each parameter when the argument contract is not obvious
from the name alone:

```sh
# Dispatch to a subcommand within a command group directory.
# $1: display name of the parent command (e.g. "auth")
# $2: path to the command group directory
# Remaining args are passed through to the subcommand.
dispatch_subcmd() { ... }
```

Leaf commands in `cmd/` do not need per-function headers — the file header
serves that purpose.

**Section markers** inside a long `main()` body are a lightweight alternative
to splitting everything into functions. Use a single-line comment that names
the logical phase:

```sh
# Auth
...
# Store
...
```

**Shellcheck pragmas** go on the line immediately before the line they suppress,
not at the top of the file:

```sh
# shellcheck disable=SC2016
preview_cmd='...'
```

---

## Structure: the `main()` pattern

Every script wraps its logic in `main()` and calls it at the end of the file:

```sh
main() {
	case "${1:-}" in
	-h | --help | help)
		...
		exit 0
		;;
	esac
	...
}
main "$@"
```

Commands do not use `set -e`/`set -u`: failures are handled explicitly with
`|| die`. The `idiot` dispatcher is the one exception (`set -e` at the top);
it does little more than locate and `exec` the command.

### `main()` should read as a high-level narrative

`main()` is for sequencing: parse arguments, validate preconditions, do the
work, report results. Implementation detail — anything with a meaningful name
that could live independently — belongs in a named helper function.

A well-structured `main()` reads like a table of contents for the command. A
reader should understand the full flow without having to trace through
implementation details:

```sh
setup_firmware() { ... }
start_vm() { ... }

main() {
    # parse flags ...
    arch=$(resolve_arch "${arch_flag}")
    setup_firmware "${arch}"
    start_vm "${arch}" "${image}"
}
```

Contrast with an unstructured `main()` where 80 lines of logic sit in a single
body — that style makes commands hard to read, test mentally, and extend.

**When to extract a function:**

- The block has a clear, nameable purpose distinct from argument parsing
- The block is more than ~10 lines
- The same logic is needed in more than one place
- A section comment names a logical phase that could just as well be a function

Private helpers (used only within the file) are prefixed with `_`:

```sh
_row() { ... }
_pick_from() { ... }

main() { ... }
main "$@"
```

---

## Help pages

The first `case` branch in `main()` always handles help (`-h`, `--help`,
`help`), and exits 0. Every help page, a group's or a leaf's, goes to
stderr and has the same shape; `tests/unit/help.sh` checks it.

1. **`Usage:`** first: `help_heading "Usage:" "idiot …"`, more forms
   aligned under it. A group's usage is `idiot <group> <subcommand>
   [args...]`.
2. **A description**: at least one sentence, right after the usage, saying
   what the command does, and what it does when an optional argument is
   left out ("Without a name: pick one in fzf."). Descriptions say what
   the command does: "Lists the saved stores…", "Prints…".
3. **Sections**, in this order:
   - a group: its subcommands (see below); a leaf: `Options:` (when it
     has any);
   - the command's own tables (`Fields:`, `Types:`, `Metrics:`,
     `Permissions:`, `Filters:`, `Sheet keys:`…);
   - more prose (a note on one option may follow Options);
   - `Environment:`, then `Examples:`.

Rules for the rows:

- **Every option is under `Options:`** (or `Filters:`), never bare.
- **Subcommand rows are commands**: "List saved stores", "Show the active
  store", not "Lists…" or "The stores…".
- **The picker** is "Without a name: pick one in fzf."; an option with an
  optional value says "no value: pick in fzf".
- **Output files**: `-o <file>`, with "(- for stdout)" in its description.
- **No saved state in help** (repositories, examples, credentials,
  stores): name the command that lists it instead.
- **Long groups are labelled**: a group with eight subcommands or fewer
  lists them under one `Subcommands:` heading. One with more lists them in
  blocks, each under its own heading saying what its commands act on
  (`Active store:`, `Saved stores:`, `In the active store:`), with no
  `Subcommands:` heading. Every subcommand appears once. `tests/unit/help.sh`
  checks it.

A leaf:

```sh
main() {
    case "${1:-}" in
    -h | --help | help)
        help_heading "Usage:" "idiot store use [<name>]"
        echo >&2
        say "Makes a saved store the active one in this shell. Without a"
        say "name: pick one in fzf."
        exit 0
        ;;
    esac
    ...
}
```

A group's `help` file:

```sh
main() {
    help_heading "Usage:" "idiot arch <subcommand> [args...]"
    echo >&2
    say "The target architecture store commands and builds use."
    echo >&2
    help_heading "Subcommands:"
    help_command "set"    "Set the target architecture"
    help_command "unset"  "Clear the target architecture"
    help_command "status" "Show the active architecture"
    echo >&2
    help_heading "Environment:"
    help_env "UBUNTU_STORE_ARCH" "Target architecture override"
}
main "$@"
```

A long group's `help` file labels its blocks:

```sh
    help_heading "Active store:"
    help_command "use"    "Activate a saved store"
    help_command "unset"  "Clear the active store"
    help_command "status" "Show the active store"
    echo >&2
    help_heading "Saved stores:"
    help_command "add"    "Save a store"
    ...
```

### Help formatting functions

All help output goes through the helpers in `share/common.sh`, which pad
names by characters (not bytes):

| Function | Purpose | Column width |
|---|---|---|
| `help_heading "Label:" ["text"]` | Bold blue section heading | — |
| `help_command "name" "desc"` | Cyan command name + description | 14 chars |
| `help_option  "--flag" "desc"` | Bold option name + description | 22 chars |
| `help_env     "VAR" "desc"` | Bold env var name + description | 22 chars |

Blank lines between sections use `echo >&2`, never `say ""`.

---

## Output discipline

Messages, progress and errors go to **stderr**. **stdout** carries only data
the user asked a command to print, so it stays usable in pipes. Environment
changes go to neither: they are queued in the eval file.

| Situation | How to output |
|---|---|
| Message to the user | `say "text"` |
| Blank line | `echo >&2` |
| Error + exit | `die "message"` |
| Data output (`auth export`, `version --short`) | `printf`/`cat` to **stdout** |
| Eval-able env change | `emit_export VAR "${val}"` to the **eval file** |
| Eval-able env unset | `emit_unset VARNAME` to the **eval file** |

Never use bare `printf ... >&2` for user messages — use `say`. The only
legitimate `printf` to stderr calls are inside helpers in `share/common.sh`
itself.

---

## Eval-able output

The shell wrapper (`idiot()` function installed by `idiot init`) runs each
command with `IDIOT_EVAL_FILE` set to a fresh 0600 temp file; when the
command exits it reads the file, deletes it, and evaluates what it read.
It returns the command's status, or, if that was zero, the evaluation's
(so a handed-off host command's status comes back). Commands that modify the shell
environment append their statements there through two helpers, never by
writing to stdout.

**Guard first.** Call `require_wrapper` right after help handling, before
any side effect (writing files, prompting), so an outdated wrapper — one that
still evals stdout and sets no `IDIOT_EVAL_FILE` — changes nothing:

```sh
	esac
	require_wrapper
```

**Setting a variable:**

```sh
emit_export UBUNTU_STORE_ID "${store_id}"
```

`emit_export` single-quotes the value with `eval_quote`, in the syntax of
the shell that reads the eval file (`fish_quote` under fish, whose single
quotes treat `\\` and `\'` as escapes; `shell_quote` otherwise), so
credentials, paths and names with spaces, quotes, backslashes or `$`
round-trip literally. `emit_handoff` quotes its words the same way.

**Unsetting a variable:**

```sh
emit_unset UBUNTU_STORE_ID
```

`emit_unset` in `share/common.sh` writes `unset VAR` for bash/zsh and
`set --erase VAR` for fish, keyed on `$IDIOT_SHELL`.

`share/common.sh` also sets `trap 'exit 130' INT`: a command killed by
SIGINT would make the shell abort the wrapper before it cleans up. A command
that installs its own INT trap must still end by exiting, not by
re-raising the signal.

---

## Error messages

`die` messages are lowercase, no trailing period. Describe what went wrong;
add a hint after ` — ` when it's not obvious what to do next:

```sh
die "credentials '${name}' not found"
die "destination '${dest}' already exists"
die "no credentials found — use 'idiot auth import' to add credentials"
die "unsupported shell: ${shell} (supported: bash, zsh, fish)"
```

---

## Dependency checks

Use `require` for mandatory external commands, not inline `command -v` tests:

```sh
require git
require fzf "install fzf for interactive selection"
require unsquashfs "install squashfs-tools"
```

The second argument is an install hint. Omit it only when the command name is
self-explanatory. Use `command -v` directly only for **optional** tools where
the code has a fallback path rather than dying.

---

## Variable quoting and defaults

Always double-quote variable expansions. Use `${VAR:-}` (empty default) for
variables that might be unset to avoid `set -e` / `set -u` failures:

```sh
[ -n "${IDIOT_ACTIVE_CRED:-}" ] || ...
name="${1:-}"
```

Never use unquoted `$VAR` except inside `[ ]` numeric comparisons where the
value is known safe.

---

## Colors

Color variables are defined in `share/common.sh` and are empty strings when
output is not a TTY or `NO_COLOR` is set. Never hardcode ANSI escape sequences
— always use the variables.

| Variable | Use for |
|---|---|
| `${BOLD}` | Active values, important names |
| `${DIM}` | Default/inactive values, hints, annotations |
| `${CYAN}` | Command/label names in help output |
| `${RED}` | Errors (via `die` — don't use directly) |
| `${BOLD}${BLUE}` | Section headings (via `help_heading` — don't use directly) |
| `${RESET}` | Always close every color open |

Active (explicitly set) values are bold; default/fallback values are dim:

```sh
[ -n "${UBUNTU_STORE_ARCH:-}" ] \
    && say "${BOLD}${UBUNTU_STORE_ARCH}${RESET}" \
    || say "${DIM}amd64${RESET}"   # host default — not explicitly set
```

---

## Interactive pickers (fzf)

When an argument is optional and fzf is available, offer an interactive picker.
Guard the picker with `require fzf "..."`, and open it with `pick` (from
`share/fzf.sh`, so `include fzf.sh`), never with `fzf` directly: `pick` gives
every picker idiot's look (a rounded border titled with what is picked, the
list at the top, idiot's palette, monochrome under `NO_COLOR`). Use `|| exit 0`
after the call so that pressing Escape cancels cleanly:

```sh
name="${1:-}"
[ -n "${name}" ] || {
    require fzf "install fzf for interactive selection"
    name=$(printf '%s\n' "${entries}" | pick store --prompt="store> ") || exit 0
    [ -n "${name}" ] || exit 0
}
```

The title is the noun being picked (`store`, `credential`, `snap`), lowercase.
Prompt format is `"noun> "` — lowercase, matches the thing being selected,
space before `>`. Arguments after the title go to fzf and override the look.

Full-screen screens (the state explorer) are idiot-helper's `ui` screens, not
fzf; they use the same palette.

---

## Directory layout

```
idiot               Main entry point and dispatcher
cmd/                Command implementations
  <command>         Leaf command (executable file)
  <group>/          Command group (directory)
    help            Required: usage text for the group
    <subcommand>    Leaf subcommand (executable file)
share/              Sourced helper modules and bundled read-only data
  common.sh         Core helpers — every command sources this
  <module>.sh       Topic helpers, loaded with `include <module>.sh`
  examples/ …       Bundled data (keyed by data type)
```

Every command group directory **must** have a `help` executable. The
`dispatch_subcmd` router in `share/common.sh` calls it when the user runs
`idiot <group>` with no arguments or with `help`/`-h`/`--help`.

---

## The dispatcher and `IDIOT_SHELL`

Most commands require the shell wrapper to be active (`IDIOT_SHELL` set).
The check lives in `dispatch_subcmd` and in the main `idiot` dispatcher.

Commands that work without shell initialisation — currently `version`, `init`,
`status`, `prompt` and `doctor` — are special-cased **before** the `IDIOT_SHELL`
check in the main `idiot` script. A command belongs in this set only if it is
purely display-only and cannot modify the shell environment. `doctor` is a host
command: with a current integration it is counted and handed off as usual;
without one it runs directly (confined under the snap) and reports, in a
limited form, that the integration is what's missing.

---

## `share/common.sh` helpers reference

| Helper | Signature | Notes |
|---|---|---|
| `say` | `say "text"` | Print to stderr |
| `die` | `die "message"` | Print error to stderr and exit 1 |
| `require` | `require cmd ["hint"]` | Die if `cmd` not in PATH; host side of the snap falls back to the bundled copy |
| `shell_quote` | `shell_quote "${val}"` | POSIX single-quote escaping, for sh code |
| `eval_quote` | `eval_quote "${val}"` | Quoted for the eval file's shell (`fish_quote` under fish, else `shell_quote`) |
| `require_wrapper` | `require_wrapper` | Die unless `IDIOT_EVAL_FILE` is usable (call before side effects) |
| `emit_export` | `emit_export VARNAME "${val}"` | Queue a quoted export in the eval file |
| `emit_unset` | `emit_unset VARNAME` | Queue a shell-appropriate unset in the eval file |
| `snap_app` | `snap_app cmd [args...]` | Run a bundled tool (snap, then `core` component); setup only in its process |
| `emit_handoff` | `emit_handoff word...` | Queue a host-side `idiot word...` (the dispatcher's job) |
| `file_preview_cmd` | `file_preview_cmd VARNAME` | Return fzf `--preview` string for a directory |
| `help_heading` | `help_heading "Label:" ["text"]` | Section heading |
| `help_command` | `help_command "name" "desc"` | Command row (14-char column) |
| `help_option` | `help_option "--flag" "desc"` | Option row (22-char column) |
| `help_env` | `help_env "VAR" "desc"` | Env var row (22-char column) |
| `git` | `git [args...]` | `command git` wrapped with DIM colour |
