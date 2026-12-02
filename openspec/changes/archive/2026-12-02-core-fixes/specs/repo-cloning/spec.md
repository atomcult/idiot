## ADDED Requirements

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
