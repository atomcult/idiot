## ADDED Requirements

### Requirement: Finding a command's package
`idiot pkg provides <command>` SHALL print to stdout one line per Ubuntu
package (resolute's release pocket, the snap's architecture) that ships a
file of that name in `usr/bin`, `usr/sbin`, `bin`, `sbin` or `usr/games`:
the package, and whether it is installed with idiot pkg, comes with the
base, or neither. It SHALL work offline, from an index shipped in the snap.
With no package shipping the command, it SHALL say so and exit 1. When
`idiot pkg install <name>` finds no package of that name but a package
ships a command of that name, the error SHALL name that package and the
command to install it, before any close-name suggestions.

#### Scenario: A command in a differently named package
- **WHEN** the user runs `idiot pkg provides rg`
- **THEN** stdout has a line for `ripgrep`

#### Scenario: Ubuntu's renamed commands
- **WHEN** the user runs `idiot pkg provides fdfind`
- **THEN** stdout has a line for `fd-find`

#### Scenario: Install by command name
- **WHEN** the user runs `idiot pkg install rg`
- **THEN** it fails saying `rg` is a command in `ripgrep` and suggesting `idiot pkg install ripgrep`

#### Scenario: Nothing ships it
- **WHEN** the user runs `idiot pkg provides no-such-command`
- **THEN** it says no package ships `no-such-command`, prints nothing to stdout, and exits 1
