## ADDED Requirements

### Requirement: Help pages
Every command's help, and every group's, SHALL go to stderr and have the
same structure:
1. A `Usage:` line, then a description: at least one sentence saying what
   the command does, including what it does when an optional argument is
   left out.
2. Its sections. A group starts with `Subcommands:` and a leaf with
   `Options:`, if it has options; then its own tables, notes,
   `Environment:` and `Examples:`, in that order.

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
