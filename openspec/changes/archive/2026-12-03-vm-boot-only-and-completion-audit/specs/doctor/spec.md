## MODIFIED Requirements

### Requirement: Tool and component checks
For each command that needs host tools (`vm boot`, `vm boot --tpm`, `vm ssh`,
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
- **THEN** a `!` line says `idiot vm boot --tpm` needs swtpm and suggests `snap install idiot+tpm` (under the snap) or the swtpm package

#### Scenario: Source install
- **WHEN** idiot is installed from source
- **THEN** tools are looked up on `PATH` only and no component list is shown

#### Scenario: Every command's tools
- **WHEN** the host has no ssh and the user runs `idiot doctor`
- **THEN** the ssh line is `!` and names both `idiot vm ssh` and `idiot inspect state`

#### Scenario: No git
- **WHEN** the host has no git
- **THEN** the git line is `!` naming `idiot kernel`, `idiot example` and `idiot model update`, and suggests the git package
