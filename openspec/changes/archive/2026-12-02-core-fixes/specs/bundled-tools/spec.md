## MODIFIED Requirements

### Requirement: Finding a tool
When a host command needs a tool, idiot SHALL use the host's copy if it is
on `PATH`, otherwise an executable of that name in the user's own directory
(`${IDIOT_DATA_HOME}/bin`, which idiot never changes), otherwise the
command installed with `idiot pkg`, and otherwise the copy in any installed
component. Only an executable file counts as the host's copy: a shell
function, builtin or alias of the same name (such as idiot's own `git`
wrapper) SHALL NOT.
If none exists it SHALL fail naming the component that provides the tool
(`install it with: snap install idiot+<component>`), or, for a tool no
component provides, saying it is not bundled. Tool names that are not shell
identifiers (`qemu-system-x86_64`, `qemu-img`) SHALL be found like any
other. The user's `PATH` and `LD_LIBRARY_PATH` SHALL NOT change; whatever a
bundled or `idiot pkg` tool needs is set for its own process only. A source
install SHALL use only the host's tools.

#### Scenario: Host copy preferred
- **WHEN** the host has qemu installed and `idiot+vm` is installed
- **THEN** `idiot vm` runs the host's qemu

#### Scenario: Installed package before component
- **WHEN** the host has no jq, `idiot+debug` is installed, and the user has run `idiot pkg install jq`
- **THEN** `idiot run jq --version` runs the jq installed with `idiot pkg`

#### Scenario: Missing tool names its component
- **WHEN** no component providing `smartctl` is installed, the host has no smartctl, and the user runs `idiot run smartctl -a /dev/sda`
- **THEN** the command fails with an error naming `snap install idiot+hardware`

#### Scenario: Tool nobody bundles
- **WHEN** the user runs `idiot run no-such-tool`
- **THEN** the command fails saying `no-such-tool` is not on PATH and not bundled with idiot

#### Scenario: Shell unchanged
- **WHEN** the user runs any bundled tool through idiot
- **THEN** `PATH` and `LD_LIBRARY_PATH` in the user's shell are the same afterwards

#### Scenario: A static binary of the user's
- **WHEN** the user copies a static `hx` into `~/snap/idiot/common/bin` and runs `idiot run hx --version`
- **THEN** that `hx` runs, unchanged by idiot

#### Scenario: A function is not the tool
- **WHEN** the host has no git and a command requires git
- **THEN** the command fails before running anything, saying git is required and how to get it, rather than failing later with the shell's `git: not found`
