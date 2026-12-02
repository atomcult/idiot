# repo-cloning Specification

## Purpose

How idiot clones and fetches git repositories for kernels, example projects
and model assertions, and how it reports the outcome.

## Requirements

### Requirement: Git failures are reported
When a clone, fetch, pull or archive performed by `idiot kernel`,
`idiot example` (including `update`) or `idiot model update` fails, the
command SHALL report the failure on stderr and exit non-zero, and SHALL NOT
print a success message for that repository. When updating several
repositories, a failure in one SHALL be reported as a warning, the rest SHALL
still be processed, and the command SHALL exit non-zero at the end.

#### Scenario: Kernel clone fails
- **WHEN** the user runs `idiot kernel noble` and the clone fails (e.g. network loss)
- **THEN** the command exits non-zero with `clone failed` and does not print `Cloned to`

#### Scenario: Example fetch fails
- **WHEN** the user runs `idiot example pc-gadget` and fetching the mirror fails
- **THEN** the command exits non-zero with `fetch failed` and creates no destination directory

#### Scenario: One of several model repos fails
- **WHEN** the user runs `idiot model update` and one repo cannot be pulled
- **THEN** a warning names that repo, the other repos are still updated, and the exit status is non-zero

### Requirement: Multi-subdirectory extraction stops on failure
When `idiot example <name> --subdir` extracts several selected
subdirectories and one of them is missing or fails to extract, the command
SHALL stop, report which subdirectory failed, and exit non-zero.

#### Scenario: Missing subdirectory
- **WHEN** two subdirectories are selected and the second does not exist at the chosen ref
- **THEN** the command exits non-zero naming the second subdirectory and does not report success

### Requirement: Git is required
`idiot kernel`, `idiot example` and `idiot model update` SHALL check for
git before cloning, fetching or pulling anything, and without it SHALL
fail saying git is required and suggesting the git package, with nothing
created or changed.

#### Scenario: No git for a kernel
- **WHEN** the host has no git and the user runs `idiot kernel noble`
- **THEN** the command fails saying git is required, suggests the git package, and no directory is created

#### Scenario: No git for model repositories
- **WHEN** the host has no git and the user runs `idiot model update`
- **THEN** the command fails saying git is required before any repository is touched, and the exit status is non-zero

### Requirement: Example subcommand help
`idiot example list`, `add`, `remove`, `drop` and `update` SHALL show
their own help on stderr, and exit 0 without listing, saving, removing or
fetching anything, when their first argument is `-h`, `--help` or `help`.
The help SHALL give the subcommand's usage line and its options (`--all`
for `remove` and `drop`). `idiot example add` SHALL refuse the name
`help` and names starting with `-`, which the help would shadow.

#### Scenario: Remove's help
- **WHEN** the user runs `idiot example remove --help`
- **THEN** stderr shows `idiot example remove` usage, with `--all`, and the command exits 0 without an error about an example named `--help`

#### Scenario: List's help
- **WHEN** the user runs `idiot example list -h`
- **THEN** stderr shows its usage instead of the list of examples, and the command exits 0

#### Scenario: Add's help
- **WHEN** the user runs `idiot example add help`
- **THEN** stderr shows `idiot example add <name> <user>/<repo>|<uri>` as usage, not as an error, and nothing is saved

#### Scenario: A name the help would shadow
- **WHEN** the user runs `idiot example add -x canonical/my-snap`
- **THEN** the command fails naming the invalid name, and nothing is saved
