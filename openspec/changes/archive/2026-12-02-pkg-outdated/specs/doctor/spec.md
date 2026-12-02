## MODIFIED Requirements

### Requirement: Package checks
Under the snap, when idiot pkg has installed packages or has a source,
`idiot doctor` SHALL report a packages section:
- `✓` with the number of installed packages, from Ubuntu and from each
  source;
- `!` when they were installed for an earlier series than the snap's
  (for example noble under the core26 build), and `!` when the base's
  revision differs from the one they were resolved against, each with
  `idiot pkg upgrade`;
- `!` when an idiot pkg change was interrupted while moving files and is
  waiting to be finished, saying the next `idiot pkg install`, `upgrade`
  or `remove` finishes it;
- `✗` for each command whose launcher points at a missing file or one of
  whose libraries isn't found, naming the command and suggesting
  `idiot pkg upgrade` or reinstalling its package;
- `!` for each command with a library found outside the package prefix
  and the base, naming the command and the library;
- `!` for each source with no verified index, with `idiot pkg refresh`;
- `!` when the last verified `-security` index is more than 7 days old,
  with `idiot pkg upgrade`;
- `!` when the last verified indexes have newer versions of installed
  packages: the number of packages `idiot pkg upgrade` would change and
  how many of those come from `-security`, with `idiot pkg upgrade`
  (left out under packages from an earlier series, which have their own
  line).
With nothing installed and no source, the section SHALL be left out. It
SHALL be skipped, like the other host-side sections, when doctor runs
confined. These checks SHALL be as read-only and offline as the rest of
the report.

#### Scenario: Healthy packages
- **WHEN** ripgrep and tmux are installed at the newest versions the indexes have, the indexes were refreshed today, and the user runs `idiot doctor`
- **THEN** the packages section has a `✓` line counting them, and nothing else

#### Scenario: Earlier series
- **WHEN** packages installed by the core24 build are still there under the core26 build
- **THEN** a `!` line says they were installed for noble and suggests `idiot pkg upgrade`

#### Scenario: Broken command
- **WHEN** a library file in the package prefix was deleted by hand
- **THEN** the command that needs it is reported `✗`, naming it, and the exit status is 1

#### Scenario: Stale security index
- **WHEN** the last verified `resolute-security` index is ten days old
- **THEN** a `!` line says so and suggests `idiot pkg upgrade`

#### Scenario: Updates waiting
- **WHEN** three installed packages have newer versions in the last verified indexes, one of them from `resolute-security`, and the device is offline
- **THEN** a `!` line says 3 updates are waiting (1 security) and suggests `idiot pkg upgrade`, and nothing is downloaded

#### Scenario: Interrupted change
- **WHEN** an `idiot pkg upgrade` was killed while moving files into the prefix
- **THEN** a `!` line says an interrupted change is waiting and that the next `idiot pkg install`, `upgrade` or `remove` finishes it

#### Scenario: No packages
- **WHEN** idiot pkg was never used
- **THEN** the report has no packages section
