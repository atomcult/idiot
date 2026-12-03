## MODIFIED Requirements

### Requirement: Explicit forms for overloaded commands
`idiot example clone <repo> [options]` SHALL clone exactly as
`idiot example <repo> [options]` does. The bare form SHALL keep working,
without a note, and `example`'s help SHALL show the explicit form first
and list the bare one as a shortcut.

`idiot vm` has no shortcut: booting is `idiot vm boot [options]
[<image>] [-- <qemu-args>]`. `idiot vm <word>`, where `<word>` isn't one
of vm's subcommands, SHALL fail saying `unknown subcommand: <word>` and
pointing at `idiot vm --help`, whether or not `--help` follows it and
even when `<word>` names an existing file. It SHALL change nothing.

`idiot vm`, `idiot vm --help` and `idiot vm help` SHALL show the group's
help: its usage (`idiot vm <subcommand> [args...]`), a description, and
its subcommands. They SHALL NOT list boot's options, and SHALL NOT end
with a line pointing at `idiot vm boot --help`. `idiot vm boot --help`
SHALL show boot's help: its usage, a description of booting, every boot
option, what a VM keeps between runs, what `--user` does, and
`IDIOT_VM_DIR`.

#### Scenario: Boot
- **WHEN** the user runs `idiot vm boot --name a core.img`
- **THEN** the VM `a` boots

#### Scenario: Clone
- **WHEN** the user runs `idiot example clone pc-gadget --bare`
- **THEN** the files of `pc-gadget` are extracted, as `idiot example pc-gadget --bare` would

#### Scenario: Shortcut kept
- **WHEN** the user runs `idiot example pc-gadget`
- **THEN** it clones as `idiot example clone pc-gadget` would, and stderr has no rename note

#### Scenario: No shortcut for boot
- **WHEN** the user runs `idiot vm core.img` and `core.img` exists
- **THEN** it fails saying `unknown subcommand: core.img`, naming `idiot vm --help`, and no VM is created

#### Scenario: An unknown word with --help
- **WHEN** the user runs `idiot vm foo --help`
- **THEN** it fails saying `unknown subcommand: foo`, and boot's help is not shown

#### Scenario: Group help without boot's options
- **WHEN** the user runs `idiot vm --help`
- **THEN** stderr lists vm's subcommands, no `--memory` or `--tpm` row is shown, and no line names `idiot vm boot --help`

#### Scenario: Boot's own help
- **WHEN** the user runs `idiot vm boot --help`
- **THEN** stderr shows `--memory`, `--tpm` and `--user` under `Options:`, says what a VM keeps between runs, and lists no subcommands
