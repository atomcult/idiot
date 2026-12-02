## MODIFIED Requirements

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
