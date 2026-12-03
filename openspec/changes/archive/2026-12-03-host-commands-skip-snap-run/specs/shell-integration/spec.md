## MODIFIED Requirements

### Requirement: Shell wrapper generation
`idiot init <shell>` SHALL print, on stdout, shell code for bash, zsh or fish
that sets `IDIOT_SHELL` to the shell's name and defines an `idiot` function
(and an `iot` alias function). For each call the function SHALL create a
private eval file readable only by the user, in a directory the idiot
executable can write (under the snap, the snap's per-user runtime
directory), pass its path to the executable in `IDIOT_EVAL_FILE` (under the snap, the
host-side idiot in `/snap/<instance>/current`, see "Host commands"; else
the installed or checkout idiot), and let
the executable's stdout and stderr reach the caller unchanged. Afterwards it
SHALL read the eval file, delete it, and evaluate what it read in the
current shell. It SHALL return the executable's exit status when that is
non-zero, and otherwise the status of the evaluation. The same code SHALL
set up Tab completion for `idiot` and `iot` in that shell (see Completion
in each shell). Any other shell name SHALL fail with an error naming the
supported shells.

#### Scenario: bash integration
- **WHEN** the user runs `eval "$(idiot init bash)"`
- **THEN** `IDIOT_SHELL` is `bash`, `idiot` and `iot` are shell functions in the current shell, and both complete on Tab

#### Scenario: fish integration
- **WHEN** the user runs `idiot init fish | source`
- **THEN** `IDIOT_SHELL` is `fish`, `idiot` and `iot` are fish functions that evaluate the eval file, and both complete on Tab

#### Scenario: exit status preserved
- **WHEN** a wrapped command exits non-zero
- **THEN** the wrapper function returns that same status after evaluating anything the command wrote to the eval file

#### Scenario: eval file cleaned up
- **WHEN** a wrapped command finishes, fails, or is interrupted, including during a command handed off to the host
- **THEN** its eval file no longer exists

#### Scenario: unsupported shell
- **WHEN** the user runs `idiot init tcsh`
- **THEN** the command exits non-zero with an error listing bash, zsh and fish

#### Scenario: The snap's function runs the host-side idiot
- **WHEN** the user loads the integration from the snap `idiot`
- **THEN** the `idiot` function and its Tab completion run `/snap/idiot/current/lib/idiot/idiot`, not `/snap/bin/idiot`

### Requirement: Host commands
Under the snap, a command that needs anything beyond idiot's own state and
the bundled fzf (host tools, the network, devices, or files the user names)
SHALL run outside confinement; every other command SHALL run confined.

Through the integration's function, the host-side idiot (from
`/snap/<instance>/current`) SHALL decide, after resolving aliases:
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
- **WHEN** idiot is installed as a snap and the user runs `idiot vm --arch arm64`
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
- **WHEN** a shell still has the function from before this change (it runs `/snap/bin/idiot`) and the user runs `idiot vm --arch arm64`
- **THEN** the confined idiot hands the command over in the eval file as before, and the shell is told its integration is from another version
