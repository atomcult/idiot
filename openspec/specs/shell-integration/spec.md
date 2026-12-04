# shell-integration Specification

## Purpose

How idiot changes the user's current shell: the generated shell wrapper, the
contract that environment changes travel through a private eval file while
stdout stays plain output, and how commands are dispatched and gated on the
wrapper being installed.

## Requirements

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

### Requirement: Eval contract for stdout
Commands that change the user's environment SHALL write their
`export`/`unset` statements (`set --erase` under fish) only to the file named
by `IDIOT_EVAL_FILE`, with values single-quoted in the syntax of the shell
that reads the file (fish's when `IDIOT_SHELL` is `fish`, POSIX sh's
otherwise) so any value round-trips literally. A command handed off to the
host SHALL be written with its words quoted the same way. Nothing written
to stdout SHALL ever be evaluated. stdout SHALL be reserved for a
command's data output (including the output of child tools such as
`idiot run`), so it can be piped or redirected; messages, progress, help
and errors SHALL go to stderr.

#### Scenario: Message output
- **WHEN** a command reports progress or results
- **THEN** the text appears on stderr

#### Scenario: Value with special characters
- **WHEN** a command exports a value containing spaces, quotes or `$`
- **THEN** after evaluation the variable holds exactly that value

#### Scenario: Backslashes under fish
- **WHEN** `IDIOT_SHELL` is `fish` and a command exports a value that contains `\\` and ends in `\`
- **THEN** the eval file parses and after evaluation the variable holds exactly that value

#### Scenario: Handed-off words under fish
- **WHEN** idiot is installed as a snap, the shell is fish, and the user runs `idiot run printf '%s\n'` with arguments that contain `\\` or end in `\`
- **THEN** printf receives each argument exactly as the user gave it

#### Scenario: Unset under fish
- **WHEN** a command clears a variable and `IDIOT_SHELL` is `fish`
- **THEN** it writes `set --erase VAR`; under other shells it writes `unset VAR`

#### Scenario: Tool output is not evaluated
- **WHEN** the user runs `idiot run cat notes.txt` and the file contains `touch /tmp/pwned`
- **THEN** the line is printed to stdout and `/tmp/pwned` is not created

#### Scenario: Data output in a pipe
- **WHEN** the user runs `idiot auth export work | wc -c`
- **THEN** `wc` receives the credential and nothing is evaluated or echoed to the terminal

#### Scenario: Interactive shell
- **WHEN** the user runs `idiot run --shell`
- **THEN** the shell is interactive with its output on the terminal as it happens

### Requirement: Command dispatch
`idiot <command> [args]` SHALL run the matching executable under `cmd/`; a
command group (a directory) SHALL dispatch its first argument to the matching
subcommand, up to two levels deep. `help`, `-h` or `--help` (or no
subcommand) SHALL show the group's usage on stderr. A renamed command's old
name SHALL be resolved to its new one before dispatch (see the
command-layout capability). An unknown command or subcommand SHALL fail
with an error naming it.

#### Scenario: Group subcommand
- **WHEN** the user runs `idiot store use prod`
- **THEN** the `store use` subcommand runs with `prod` as its argument

#### Scenario: Group help
- **WHEN** the user runs `idiot auth` with no subcommand
- **THEN** the auth usage is printed on stderr and the exit status is zero

#### Scenario: Two levels deep
- **WHEN** a group holds a subgroup directory and the user runs `idiot <group> <subgroup> <command> <arg>`
- **THEN** that command runs with `<arg>` as its argument

#### Scenario: Unknown command
- **WHEN** the user runs `idiot frobnicate`
- **THEN** the command exits non-zero with `unknown command: frobnicate`

### Requirement: Wrapper required for commands
Apart from help, version, status, prompt, `init` and `doctor` (which then
runs a limited report, see the doctor capability), a command SHALL refuse
to run when `IDIOT_SHELL` is unset, with an error telling the user how to install
the shell integration. Help SHALL never need the integration: a group's
help, and a command's help asked for with `help`, `-h` or `--help` as its
first argument or `-h`/`--help` anywhere before `--` (for `idiot run`,
only as its first argument), SHALL be shown without it, and under the snap
SHALL be shown without handing off to the host. A command that changes the
environment SHALL refuse to run when `IDIOT_SHELL` is set but
`IDIOT_EVAL_FILE` is not (an outdated wrapper), telling the user to reload
the integration, and SHALL change nothing.

#### Scenario: Not initialised
- **WHEN** `IDIOT_SHELL` is unset and the user runs `idiot store use prod`
- **THEN** the command exits non-zero and suggests `eval "$(idiot init bash)"` or `idiot init fish | source`

#### Scenario: Help without wrapper
- **WHEN** `IDIOT_SHELL` is unset and the user runs `idiot store help`
- **THEN** the store usage is shown

#### Scenario: Command help without wrapper
- **WHEN** `IDIOT_SHELL` is unset and the user runs `idiot vm list --help` or `idiot store browse --help`
- **THEN** that command's usage is shown and the exit status is zero

#### Scenario: A tool's own help still needs the wrapper
- **WHEN** `IDIOT_SHELL` is unset and the user runs `idiot run ls --help`
- **THEN** the command exits non-zero suggesting `idiot init`

#### Scenario: Prompt without wrapper
- **WHEN** `IDIOT_SHELL` is unset and the user runs `idiot prompt`
- **THEN** the segment is printed and the exit status is zero

#### Scenario: Doctor without wrapper
- **WHEN** `IDIOT_SHELL` is unset and the user runs `idiot doctor`
- **THEN** a report is shown that marks the shell integration as broken

#### Scenario: Outdated wrapper
- **WHEN** a shell loaded the previous integration and the user runs `idiot store use prod`
- **THEN** the command exits non-zero telling the user to re-run `idiot init` and `UBUNTU_STORE_ID` is unchanged

### Requirement: Colour handling
Colour escapes SHALL be used only when stderr is a terminal or `--color`
(or `FORCE_COLOR`) is given, and never when `NO_COLOR` is set. `--color`
SHALL be idiot's option only before the command name; a `--color`
anywhere after it SHALL be left to the command (or, under `idiot run`, to
the tool) and SHALL NOT turn on idiot's colours or set `FORCE_COLOR`.

#### Scenario: Piped stderr
- **WHEN** stderr is not a terminal and neither `--color` nor `FORCE_COLOR` is set
- **THEN** output contains no ANSI escape sequences

#### Scenario: NO_COLOR wins
- **WHEN** `NO_COLOR` is set and `--color` is given
- **THEN** output contains no ANSI escape sequences

#### Scenario: Leading --color
- **WHEN** stderr is not a terminal and the user runs `idiot --color store list`
- **THEN** idiot's messages carry colour escapes

#### Scenario: A tool's --color
- **WHEN** `FORCE_COLOR` is unset and the user runs `idiot run sh -c 'echo "${FORCE_COLOR:-unset}"' sh --color`
- **THEN** it prints `unset` and the tool receives `--color` as its argument

#### Scenario: A command's unknown --color
- **WHEN** stderr is not a terminal and the user runs `idiot doctor --color`
- **THEN** the error naming the unknown option carries no colour escapes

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

### Requirement: Host environment from init
Under the snap, the integration printed by `idiot init` SHALL also export
`IDIOT_SNAP` (`/snap/<instance>/current`), `IDIOT_DATA_HOME` and
`IDIOT_CACHE_DIR` (in the snap's per-user common directory), so host
commands find the snap's files and the same state as confined ones. It
SHALL NOT export `SNAP`. The integration printed by a source install SHALL
clear `IDIOT_SNAP` and, when `IDIOT_SNAP` was set, `IDIOT_DATA_HOME` and
`IDIOT_CACHE_DIR`, so a shell that loaded the snap's integration first
uses the source install's own state. Values in fish's integration SHALL be
quoted for fish. A host command run without `IDIOT_SNAP` SHALL fail
telling the user to re-run `idiot init`. Under either install, the
integration SHALL also maintain `IDIOT_PROMPT` (see the prompt
capability), which is exported only while the segment is non-empty.

#### Scenario: Snap integration
- **WHEN** the user loads the integration from the snap
- **THEN** `IDIOT_SNAP` is `/snap/idiot/current`, `IDIOT_DATA_HOME` is `~/snap/idiot/common`, and `SNAP` is unset

#### Scenario: Source integration
- **WHEN** the user loads the integration from a source install in a shell with no store, arch or credential active
- **THEN** `IDIOT_SHELL` is exported, and `IDIOT_SNAP`, `IDIOT_DATA_HOME`, `IDIOT_CACHE_DIR` and `IDIOT_PROMPT` are not set

#### Scenario: Source integration after the snap's
- **WHEN** the user loads the snap's integration, then a source install's, in the same shell
- **THEN** `IDIOT_SNAP`, `IDIOT_DATA_HOME` and `IDIOT_CACHE_DIR` are unset, and `idiot doctor` reports the source install with its own data directory

#### Scenario: Own data directory kept
- **WHEN** `IDIOT_SNAP` is unset, the user has set `IDIOT_DATA_HOME`, and loads a source install's integration
- **THEN** `IDIOT_DATA_HOME` keeps the user's value

### Requirement: PATH and LD_LIBRARY_PATH only as needed
Neither `idiot init` nor any command SHALL change PATH or LD_LIBRARY_PATH in
the user's shell. A tool bundled in the snap SHALL get any PATH or library
setup it needs only in its own process; host tools SHALL run with the
user's PATH and libraries. `idiot run --shell` SHALL start a child shell
with the bundled tools first on PATH, leaving the calling shell unchanged.

#### Scenario: After init
- **WHEN** the user runs `eval "$(idiot init bash)"`
- **THEN** PATH and LD_LIBRARY_PATH are exactly as before

#### Scenario: After a host command
- **WHEN** the user runs `idiot vm` under the snap and it exits
- **THEN** PATH and LD_LIBRARY_PATH in the shell are exactly as before

#### Scenario: Host tools see the user's environment
- **WHEN** a host command runs `qemu-system-x86_64` or `lxc`
- **THEN** that process sees the user's PATH and no LD_LIBRARY_PATH added by idiot

#### Scenario: Child shell
- **WHEN** the user runs `idiot run --shell` and exits that shell
- **THEN** inside it the bundled tools were found first, and the original shell's PATH is unchanged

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

### Requirement: Confined only inside the idiot snap
idiot SHALL treat itself as running confined in its snap only when the
environment is the idiot snap's own: `SNAP` is set and `SNAP_NAME` is
`idiot`. With `SNAP` set by another snap (a shell or terminal that a
snap started), an idiot installed from source SHALL behave exactly as it
does with `SNAP` unset: the same state and cache directories, and an
`idiot init` whose integration runs that install. Inside the idiot snap,
an empty or unset `SNAP_USER_COMMON` SHALL fail every command, naming the
variable, before anything is read or written.

#### Scenario: A source install in another snap's shell
- **WHEN** idiot is installed in `~/.local`, the shell has `SNAP=/snap/code/123`, `SNAP_NAME=code` and `SNAP_USER_COMMON=/home/u/snap/code/common`, and the user runs `idiot auth list`
- **THEN** it lists the credentials in `~/.local/share/idiot/auth`, and nothing is created under `/home/u/snap/code`

#### Scenario: Its integration, too
- **WHEN** the same shell runs `idiot init bash`
- **THEN** the function it prints runs the `~/.local` install, and exports no `IDIOT_SNAP`

#### Scenario: The snap, as before
- **WHEN** the idiot snap runs a command confined (`SNAP_NAME=idiot`, or a parallel install whose `SNAP_INSTANCE_NAME` is `idiot_dev`)
- **THEN** its state is the snap's common directory, as before

#### Scenario: No common directory
- **WHEN** a command runs with `SNAP_NAME=idiot`, `SNAP` set and `SNAP_USER_COMMON` empty
- **THEN** it fails naming `SNAP_USER_COMMON`, and creates nothing under `/`
