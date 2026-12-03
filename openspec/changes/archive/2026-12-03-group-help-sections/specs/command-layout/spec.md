## MODIFIED Requirements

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
