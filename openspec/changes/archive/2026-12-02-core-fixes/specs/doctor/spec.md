## MODIFIED Requirements

### Requirement: Tool and component checks
For each command that needs host tools (`vm`, `vm --tpm`, `vm ssh`,
`inspect image`, `inspect diff`, `inspect state`, `inspect snap`,
`kernel`, `example`, `model update`, `assertion sign`, `auth keys`,
`run --sudo`, `clean`), `idiot doctor` SHALL check every tool that
command requires, as idiot itself would find it (the host's copy first,
then an installed component's), and report `✓` with where it was found
(the host path or the component), or `!` naming the command it affects
and how to get it (the host package and, under the snap,
`snap install <instance>+<component>`). Under the snap it SHALL list
which components are installed and which are available.

#### Scenario: Tool from a component
- **WHEN** the host has no qemu and `idiot+vm` is installed
- **THEN** the `qemu-system-<host arch>` line is `✓` and names the `vm` component

#### Scenario: Missing tool
- **WHEN** the host has no swtpm and `idiot+tpm` is not installed
- **THEN** a `!` line says `idiot vm --tpm` needs swtpm and suggests `snap install idiot+tpm` (under the snap) or the swtpm package

#### Scenario: Source install
- **WHEN** idiot is installed from source
- **THEN** tools are looked up on `PATH` only and no component list is shown

#### Scenario: Every command's tools
- **WHEN** the host has no ssh and the user runs `idiot doctor`
- **THEN** the ssh line is `!` and names both `idiot vm ssh` and `idiot inspect state`

#### Scenario: No git
- **WHEN** the host has no git
- **THEN** the git line is `!` naming `idiot kernel`, `idiot example` and `idiot model update`, and suggests the git package

### Requirement: Data directory checks
`idiot doctor` SHALL report `!` when the other install's data directory
holds credentials, stores or models this install does not see (under the
snap: `${XDG_DATA_HOME:-~/.local/share}/idiot`; from source:
`~/snap/<instance>/common`), with the command to copy it over; `!` when a
per-revision snap directory (`~/snap/<instance>/<revision>`) holds idiot
state; and `!` when eval files older than a day are left in the eval-file
directory, suggesting `idiot clean eval`.

#### Scenario: Data left behind after switching to the snap
- **WHEN** `~/.local/share/idiot/auth` holds credentials and the user runs `idiot doctor` from the snap
- **THEN** a `!` line says the snap does not see them and shows how to copy `~/.local/share/idiot` into `~/snap/idiot/common`

#### Scenario: Stale eval files
- **WHEN** three `idiot.*` eval files older than a day are in the eval-file directory
- **THEN** a `!` line reports three stale eval files and suggests `idiot clean eval`

## ADDED Requirements

### Requirement: Helper versions
Each of idiot's helpers (idiot-store, idiot-helper, idiot-fetch) SHALL
print `<name> <version>` for `--version`, the version being the one
idiot was built from (`git describe --tags --always --dirty`), or
`unknown` when the build was not given one. When the install has a
version (`idiot version --short` is not `dev`) and a helper reports a
known version that differs from it, `idiot doctor` SHALL report that
helper as `!`, naming both versions and suggesting `make install` (from
source). When either side has no version, it SHALL report only that the
helper runs, as before.

#### Scenario: Stale helper after a shell-only install
- **WHEN** the user commits, runs `make install-sh` (not `make install`), and runs `idiot doctor`
- **THEN** each helper's line is `!`, naming its version and the install's, and suggests `make install`

#### Scenario: Matching versions
- **WHEN** the user runs `make install` and then `idiot doctor`
- **THEN** the helpers' lines are `✓`

#### Scenario: Unversioned build
- **WHEN** a helper was built with a plain `cargo build` and reports `unknown`
- **THEN** its line is `✓` if it runs, with no version comparison
