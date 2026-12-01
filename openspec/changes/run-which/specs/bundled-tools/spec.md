## MODIFIED Requirements

### Requirement: Running bundled tools
`idiot run <tool> [args...]` SHALL run the bundled copy of a tool (the
snap's, one installed with `idiot pkg`, or an installed component's, in
that order), or the host's when none is bundled, with the given arguments,
passing its stdin, stdout, stderr and exit status through unchanged; a
missing tool fails as in "Finding a tool". `idiot run --sudo <tool>
[args...]` SHALL run the same tool as root through `sudo`. `idiot run
--shell` SHALL open a shell whose `PATH` starts with the commands installed
with `idiot pkg` and then the bundled tool directories of every installed
component. `idiot run --list` SHALL print to stdout every component, whether
it is installed, and the tools it provides, and SHALL work without any
component installed. `idiot run --which <tool>...` SHALL print to stdout,
per tool, a tab-separated line: the tool, the path `idiot run` would run,
and where it comes from (`host`, `snap`, `pkg:<package>` or
`component:<name>`); with `--all`, every copy found, in the order they are
looked at. For a tool found nowhere the line SHALL say `missing` and the
component that provides it, or `-`, and the exit status SHALL be 1.

#### Scenario: Exit status passed through
- **WHEN** the user runs `idiot run dig nonexistent.invalid +short; echo $?`
- **THEN** the printed status is dig's own

#### Scenario: As root
- **WHEN** `idiot+network` is installed and the user runs `idiot run --sudo tcpdump -i any -c 1`
- **THEN** sudo asks for the user's password if it needs one and the bundled tcpdump captures one packet as root

#### Scenario: Shell with every component
- **WHEN** `idiot+vm` and `idiot+debug` are installed and the user runs `idiot run --shell`
- **THEN** `qemu-img` and `strace` both resolve to the bundled copies in that shell, and the parent shell's `PATH` is unchanged after it exits

#### Scenario: Shell with installed packages
- **WHEN** the user has run `idiot pkg install ripgrep` and runs `idiot run --shell`
- **THEN** `rg` resolves to the installed copy in that shell, and the parent shell's `PATH` is unchanged after it exits

#### Scenario: Listing components
- **WHEN** only `idiot+core` is installed and the user runs `idiot run --list`
- **THEN** stdout lists all seven components with `core` marked installed and the others not, each with its tools

#### Scenario: Source install
- **WHEN** idiot is installed from source and the user runs `idiot run --list`
- **THEN** it says the components are only available with the snap and exits zero

#### Scenario: Which copy
- **WHEN** the host has jq, `idiot+debug` is installed, and the user runs `idiot run --which jq lspci`
- **THEN** stdout has `jq`, the bundled jq's path and `component:debug` (bundled copies come first for `idiot run`), and a `lspci` line saying `missing` with `hardware`, and the exit status is 1

#### Scenario: Every copy
- **WHEN** the user installed jq with `idiot pkg` and `idiot+debug` is installed and runs `idiot run --which --all jq`
- **THEN** stdout has the pkg copy (`pkg:jq`) first, then the debug component's, then the host's
