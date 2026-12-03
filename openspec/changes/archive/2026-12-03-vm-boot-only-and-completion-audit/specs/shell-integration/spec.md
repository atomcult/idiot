## MODIFIED Requirements

### Requirement: Host commands
Under the snap, a command that needs anything beyond idiot's own state and
the bundled fzf (host tools, the network, devices, or files the user names)
SHALL run outside confinement; every other command SHALL run confined.

Through the integration's function, the host-side idiot (from
`/snap/<instance>/current`) SHALL decide, from the words as given:
- a host command, help (bare `idiot`, or any command asked for help),
  `version`, `prompt` and `__complete` SHALL run there, outside
  confinement, without `snap run`;
- any other command SHALL run confined, through `/snap/bin/<instance>`
  with the same words and environment (the eval file included), and its
  exit status SHALL be the function's. The command SHALL be counted, and
  the integration and expiry checks made, once.

When idiot runs confined, from `/snap/bin/<instance>` without the
function or for a command that is confined in one form and host in
another, a host command SHALL write to the eval file a single invocation
of the host-side idiot with the same command and arguments, and exit
zero; the wrapper's evaluation runs it in the user's shell, and its exit
status becomes the wrapper's. Outside a snap every command SHALL run
directly.

#### Scenario: VM from the snap
- **WHEN** idiot is installed as a snap and the user runs `idiot vm boot --arch arm64`
- **THEN** QEMU runs from the user's shell, outside confinement, and the wrapper returns QEMU's exit status

#### Scenario: State-only command
- **WHEN** idiot is installed as a snap and the user runs `idiot store use prod`
- **THEN** the command runs confined and exports `UBUNTU_STORE_ID` without a handoff

#### Scenario: Survives refresh
- **WHEN** the snap is refreshed while a shell has the integration loaded
- **THEN** the next host command runs the new revision's files

#### Scenario: Help stays confined
- **WHEN** the user runs `/snap/bin/idiot vm --help`
- **THEN** the usage is shown and nothing is handed off

#### Scenario: Help without snap run
- **WHEN** the user runs `idiot vm --help` or bare `idiot` under the snap
- **THEN** the usage is shown by the host-side idiot, without `snap run`, and nothing is handed off

#### Scenario: A host command without snap run
- **WHEN** idiot is installed as a snap and the user runs `idiot inspect image pc.img`
- **THEN** it runs on the host straight away, without `snap run` or a handoff line in the eval file

#### Scenario: Tab without snap run
- **WHEN** the user presses Tab after `idiot store u` under the snap
- **THEN** the candidates come from the host-side idiot, without `snap run`

#### Scenario: A confined command still confined
- **WHEN** idiot is installed as a snap and the user runs `idiot auth use work`
- **THEN** the command runs through `snap run`, confined, exports the credential, and is counted once

#### Scenario: Confined in one form, host in another
- **WHEN** idiot is installed as a snap and the user runs `idiot store list --account`
- **THEN** it goes through `snap run`, which hands the host form over, and the account's stores are listed

#### Scenario: An older integration
- **WHEN** a shell still has the function from before this change (it runs `/snap/bin/idiot`) and the user runs `idiot vm boot --arch arm64`
- **THEN** the confined idiot hands the command over in the eval file as before, and the shell is told its integration is from another version
