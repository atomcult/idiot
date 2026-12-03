## Why

`idiot vm --help` is 59 lines: 17 subcommands in one flat list, then
boot's 14 options and two paragraphs about booting. `idiot vm boot --help`
prints the same page, so one page does two jobs and neither is easy to
read. `store` (15 subcommands), `pkg` (12) and `auth` (10) are long flat
lists too. `store` and `auth` already split theirs into blocks with blank
lines, but nothing says what a block is.

## What Changes

- A group with more than eight subcommands lists them under labelled
  headings instead of one `Subcommands:` heading. Each label says what its
  commands act on, like the main help's headings:
  - `vm`: **Manage VMs** (boot, list, stop, reset, delete, snapshot),
    **In a running VM** (install, ack, remodel, validate, control),
    **Connect** (ssh, scp, console, logs), **Firmware and TPM** (vars,
    tpm).
  - `store`: **Active store** (use, unset, status), **Saved stores** (add,
    remove, list, import), **In the active store** (search, check,
    channels, tracks, snaps, browse, members, metrics).
  - `auth`: **Active credential** (use, unset, status), **Saved
    credentials** (add, remove, list, import, bind, export), **Signing
    keys** (keys).
  - `pkg`: **Install and update** (install, remove, upgrade, outdated,
    refresh), **Look up** (search, show, provides, list, files, owner),
    **Sources** (source).
  - Groups with eight or fewer (`assertion`, `profile`, `model`,
    `example`, `clean`, …) keep `Subcommands:`.
- `vm` and `vm boot` get their own pages. `idiot vm`, `idiot vm --help`
  and `idiot vm help` show the usage, the description, the labelled
  subcommands and a line naming `idiot vm boot --help` for boot's
  options. `idiot vm boot --help` (and `idiot vm --name a --help`, the
  bare form with options) shows boot's usage, a description of booting,
  its options, the paragraphs about state and `--user`, and
  `IDIOT_VM_DIR`.
- STYLE.md states the rule, and the unit help check enforces it.
- Tab completion reads subcommands from labelled blocks too, and completes
  `vm`'s shorter form (`idiot vm --mem<Tab>`) with `vm boot`'s options,
  which `vm --help` no longer lists.

Only help text on stderr changes. Nothing changes on stdout or in the eval
file, and there are no new runtime dependencies.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-layout`: "Help pages" allows labelled subcommand headings and
  requires them past eight subcommands; "Explicit forms for overloaded
  commands" says what `vm`'s help and `vm boot`'s help each show.
- `shell-completion`: "Subcommands and options" reads subcommands from
  labelled blocks, and gives a shorter form its subcommand's options.

## Impact

- Code: `cmd/vm` (a group help apart from boot's), `cmd/store/help`,
  `cmd/auth/help`, `cmd/pkg/help`, `share/complete.sh` (which parses
  help for subcommands and options).
- Docs: STYLE.md's help rules and its group example.
- Tests: `tests/unit/help.sh` (labelled headings accepted; more than
  eight subcommands under one heading refused; `vm --help` and
  `vm boot --help` checked apart), `tests/unit/complete.sh`.
