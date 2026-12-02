## ADDED Requirements

### Requirement: Image group
Commands that make disk images SHALL be under `idiot image`, starting
with `idiot image build`. Reading an image SHALL stay
`idiot inspect image`, and booting one SHALL stay `idiot vm boot`.
`idiot image help` SHALL list its subcommands and name
`idiot inspect image` and `idiot vm boot` for what comes next.

#### Scenario: Image help
- **WHEN** the user runs `idiot image help`
- **THEN** it lists `build`, and names `idiot inspect image` and `idiot vm boot`
