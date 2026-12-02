## MODIFIED Requirements

### Requirement: Assertion and model groups
Every command that fetches, shows, writes, checks, signs, lists published
or publishes an assertion SHALL be under `idiot assertion`: `fetch`,
`show`, `new`, `edit`, `check`, `sign`, `list` and `push`. The model
repositories and picking a model from them SHALL be their own group,
`idiot model`: `list`, `add`, `remove`, `update` and `pick`. `idiot
assertion help` SHALL point at `idiot model` for models kept in
repositories.

#### Scenario: Assertion help
- **WHEN** the user runs `idiot assertion help`
- **THEN** it lists `fetch`, `show`, `new`, `edit`, `check`, `sign`, `list` and `push`, and names `idiot model` for the model repositories

#### Scenario: Model help
- **WHEN** the user runs `idiot model help`
- **THEN** it lists `list`, `add`, `remove`, `update` and `pick` and the configured repositories
