## ADDED Requirements

### Requirement: Integration id
Each install SHALL have an integration id that changes whenever the code
that prints the integration changes. `idiot init` SHALL export it as
`IDIOT_INIT_ID` in bash, zsh and fish. A command run under the wrapper and
counted (see the status capability's usage level) SHALL, when
`IDIOT_INIT_ID` is unset or differs from the install's id, print one line
on stderr saying the shell's integration is from another version of idiot
and giving the `idiot init` command for `IDIOT_SHELL`, and SHALL then run
as usual, with its stdout and eval file unchanged. Help, version, status,
prompt, init and Tab completion SHALL NOT print it. Under the snap the
line SHALL be printed once per command, not again host-side. When the
install has no recorded id (a checkout run in place), commands SHALL skip
the check.

#### Scenario: Current integration
- **WHEN** the user loads the integration and runs `idiot store list`
- **THEN** no note about the integration is printed

#### Scenario: Older integration
- **WHEN** a shell loaded the integration of an earlier release whose `cmd/init` differs, idiot was upgraded, and the user runs `idiot store list`
- **THEN** one line on stderr says to run `eval "$(idiot init bash)"` (for bash), and the store list is printed as usual

#### Scenario: Integration from before the id
- **WHEN** a shell loaded an integration with an eval file but no `IDIOT_INIT_ID` and the user runs `idiot arch set arm64`
- **THEN** the note is printed and `UBUNTU_STORE_ARCH` is set

#### Scenario: Prompt stays quiet
- **WHEN** the integration is older and the user's prompt runs `idiot prompt`
- **THEN** only the segment is printed and stderr is empty

#### Scenario: Handed-off command noted once
- **WHEN** idiot is installed as a snap, the integration is older, and the user runs `idiot run true`
- **THEN** the note appears exactly once

#### Scenario: Snap refresh without a change
- **WHEN** the snap is refreshed to a revision whose `cmd/init` is unchanged
- **THEN** no note is printed
