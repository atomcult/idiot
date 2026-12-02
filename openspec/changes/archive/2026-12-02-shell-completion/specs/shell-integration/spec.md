## MODIFIED Requirements

### Requirement: Shell wrapper generation
`idiot init <shell>` SHALL print, on stdout, shell code for bash, zsh or fish
that sets `IDIOT_SHELL` to the shell's name and defines an `idiot` function
(and an `iot` alias function). For each call the function SHALL create a
private eval file readable only by the user, in a directory the idiot
executable can write (under the snap, the snap's per-user runtime
directory), pass its path to the executable in `IDIOT_EVAL_FILE`, and let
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
