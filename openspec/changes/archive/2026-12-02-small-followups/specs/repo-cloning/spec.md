## ADDED Requirements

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
