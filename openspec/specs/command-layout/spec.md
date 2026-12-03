# command-layout Specification

## Purpose

How idiot's commands are named and grouped so a user can guess them: one
verb per kind of action across groups, one group per subject, explicit
forms for overloaded commands.

## Requirements

### Requirement: Verbs for the active setting
A group that keeps an active setting in the shell SHALL name its commands
by what they do to it: `use` activates something saved by name (`auth use`,
`store use`, `profile use`), `set` takes a free value (`arch set`,
`lp set`), `unset` clears the active setting, and `status` shows it. Every
such group (`auth`, `store`, `profile`, `arch`, `lp`) SHALL have `unset`
and `status`.

#### Scenario: Same verbs everywhere
- **WHEN** the user runs `idiot auth help`, `idiot store help` and `idiot profile help`
- **THEN** each lists `use`, `unset` and `status`

#### Scenario: Free values
- **WHEN** the user runs `idiot arch help` and `idiot lp help`
- **THEN** each lists `set`, `unset` and `status`

### Requirement: Explicit forms for overloaded commands
`idiot vm boot [options] [<image>] [-- <qemu-args>]` SHALL boot a VM exactly
as `idiot vm [options] [<image>] [-- <qemu-args>]` does, and
`idiot example clone <repo> [options]` SHALL clone exactly as
`idiot example <repo> [options]` does. The bare forms SHALL keep working,
without a note. Help for `vm` and `example` SHALL show the explicit form
first and list the bare one as a shortcut.

`idiot vm`, `idiot vm --help` and `idiot vm help` SHALL show the group's
help: its usage, a description, its subcommands, and a line naming
`idiot vm boot --help` for boot's options. They SHALL NOT list boot's
options. `idiot vm boot --help`, and the bare form asked for help after
options (`idiot vm --name a --help`), SHALL show boot's help: its usage,
a description of booting, every boot option, what a VM keeps between
runs, what `--user` does, and `IDIOT_VM_DIR`.

#### Scenario: Boot
- **WHEN** the user runs `idiot vm boot --name a core.img`
- **THEN** the VM `a` boots, as `idiot vm --name a core.img` would

#### Scenario: Clone
- **WHEN** the user runs `idiot example clone pc-gadget --bare`
- **THEN** the files of `pc-gadget` are extracted, as `idiot example pc-gadget --bare` would

#### Scenario: Shortcut kept
- **WHEN** the user runs `idiot vm core.img`
- **THEN** the VM boots and stderr has no rename note

#### Scenario: Group help without boot's options
- **WHEN** the user runs `idiot vm --help`
- **THEN** stderr lists vm's subcommands and names `idiot vm boot --help`, and no `--memory` or `--tpm` row is shown

#### Scenario: Boot's own help
- **WHEN** the user runs `idiot vm boot --help`
- **THEN** stderr shows `--memory`, `--tpm` and `--user` under `Options:`, says what a VM keeps between runs, and lists no subcommands

### Requirement: Main help
`idiot help` SHALL list every top-level command under a heading that
describes it:
- **Store & environment**: `status`, `profile`, `auth`, `store`, `arch`, `lp`;
- **Assertions & inspection**: `assertion`, `inspect`;
- **VM & device**: `image`, `vm`;
- **Tools & packages**: `run`, `pkg`;
- **Get sources**: `kernel`, `example`, `model`;
- **Setup & upkeep**: `init`, `prompt`, `doctor`, `clean`, `version`.

The headings SHALL appear in that order.

#### Scenario: Every command listed
- **WHEN** the user runs `idiot help`
- **THEN** every command under `cmd/` (and `version`) appears under exactly one heading, `model`, `image` and `pkg` among them

#### Scenario: Tools together
- **WHEN** the user runs `idiot help`
- **THEN** `run` and `pkg` are the only commands under **Tools & packages**, which comes right after **VM & device**, and `clean` is under **Setup & upkeep**

### Requirement: Assertion and model groups
Every command that fetches, shows, writes, checks, signs, lists published
or publishes an assertion SHALL be under `idiot assertion`: `fetch`,
`show`, `new`, `edit`, `check`, `sign`, `list` and `push`. The model
repositories and picking a model from them SHALL be their own group,
`idiot model`: `list`, `add`, `remove`, `update` and `pick`. `idiot
assertion help` SHALL point at `idiot model` for models kept in
repositories.

#### Scenario: Assertion help
- **WHEN** the user runs `idiot assertion help`
- **THEN** it lists `fetch`, `show`, `new`, `edit`, `check`, `sign`, `list` and `push`, and names `idiot model` for the model repositories

#### Scenario: Model help
- **WHEN** the user runs `idiot model help`
- **THEN** it lists `list`, `add`, `remove`, `update` and `pick` and the configured repositories

### Requirement: Image group
Commands that make disk images SHALL be under `idiot image`, starting
with `idiot image build`. Reading an image SHALL stay
`idiot inspect image`, and booting one SHALL stay `idiot vm boot`.
`idiot image help` SHALL list its subcommands and name
`idiot inspect image` and `idiot vm boot` for what comes next.

#### Scenario: Image help
- **WHEN** the user runs `idiot image help`
- **THEN** it lists `build`, and names `idiot inspect image` and `idiot vm boot`

### Requirement: Help pages
Every command's help, and every group's, SHALL go to stderr and have the
same structure:
1. A `Usage:` line, then a description: at least one sentence saying what
   the command does, including what it does when an optional argument is
   left out.
2. Its sections. A group starts with its subcommands and a leaf with
   `Options:`, if it has options; then its own tables, notes,
   `Environment:` and `Examples:`, in that order.

A group with eight subcommands or fewer SHALL list them under one
`Subcommands:` heading. A group with more than eight SHALL list them in
blocks, each under its own heading that says what its commands act on
(for `vm`: `Manage VMs:`, `In a running VM:`, `Connect:`, `Firmware and
TPM:`), with no `Subcommands:` heading. Every subcommand SHALL be listed
exactly once.

Every option row SHALL be under `Options:` or another named table. A
group's usage SHALL be `idiot <group> <subcommand> [args...]`. Help SHALL
show no saved state (repositories, examples, credentials or stores),
naming the command that lists it instead. Name columns SHALL be aligned
by characters, whatever bytes the names take.

#### Scenario: A leaf without options
- **WHEN** the user runs `idiot auth use --help`
- **THEN** stderr shows its usage and a description that says a picker opens without a name

#### Scenario: Options under a heading
- **WHEN** the user runs `idiot auth list --help`
- **THEN** `--tsv` and `--fetch` are listed under `Options:`

#### Scenario: Description before the options
- **WHEN** the user runs `idiot vm stop --help`
- **THEN** the description comes before `Options:`

#### Scenario: No saved state
- **WHEN** the user has saved model repositories and runs `idiot model --help`
- **THEN** stderr doesn't list them, and names `idiot model list`

#### Scenario: A multibyte option name
- **WHEN** the user runs `idiot store browse --help`
- **THEN** the description of `--arch <a>[,<a>…]` starts in the same column as the other options'

#### Scenario: Labelled blocks
- **WHEN** the user runs `idiot store --help`
- **THEN** `use`, `unset` and `status` are under `Active store:`, `add` under `Saved stores:` and `check` under `In the active store:`, and there is no `Subcommands:` heading

#### Scenario: A short group
- **WHEN** the user runs `idiot profile --help`
- **THEN** its subcommands are under one `Subcommands:` heading
