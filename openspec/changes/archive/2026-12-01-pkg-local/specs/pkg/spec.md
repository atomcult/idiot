## ADDED Requirements

### Requirement: Local packages
`idiot pkg install` SHALL take, among its arguments, the path of an existing
`.deb` file. It SHALL refuse a file that isn't a binary package for the
snap's architecture (or `all`), naming it. Otherwise it SHALL install that
package with its dependencies, which SHALL come from Ubuntu (the base
first, then the archive) as for a source's package, saying the file itself
is installed unverified. A local package SHALL be listed with the source
`local`, removed by `pkg remove`, and left as it is by `pkg upgrade`, which
still upgrades its Ubuntu dependencies. Installing another file with the
same package name SHALL replace it.

#### Scenario: A downloaded .deb
- **WHEN** the user runs `idiot pkg install ./hello-tool_1.0_amd64.deb` and its dependencies are in Ubuntu
- **THEN** it says the file is installed unverified, installs it and its dependencies, and `idiot pkg list` shows it with the source `local`

#### Scenario: Not a package
- **WHEN** the user runs `idiot pkg install ./notes.deb` and the file isn't a `.deb` package
- **THEN** it fails naming the file, and nothing changes

#### Scenario: Upgrade leaves it
- **WHEN** a local package is installed and the user runs `idiot pkg upgrade`
- **THEN** the local package keeps its version, and its Ubuntu dependencies are upgraded
