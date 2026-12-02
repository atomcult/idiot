## ADDED Requirements

### Requirement: Pending updates
`idiot pkg outdated` SHALL print to stdout one line per installed package
whose version `idiot pkg upgrade` would change, tab-separated: the name,
the installed version, the version upgrade would install, and where that
version comes from (`security`, `updates`, `release`, or the source's
name). It SHALL work from the last verified indexes, offline, without
refreshing and without waiting for a running pkg command. On stderr it
SHALL say when the `-security` index was last verified and how many of
the updates come from `-security`. When upgrade would also install or
remove packages, it SHALL say how many on stderr and suggest `idiot pkg
upgrade --dry-run`. With nothing to upgrade, it SHALL print nothing to
stdout and say everything is up to date. When the installed packages are
from an earlier series, it SHALL print nothing to stdout and say that
`idiot pkg upgrade` reinstalls them. It SHALL exit 0 in each of these
cases.

#### Scenario: A security fix waiting
- **WHEN** tmux 3.6a-2 is installed and the last verified `resolute-security` index has 3.6a-2ubuntu0.1
- **THEN** stdout has `tmux	3.6a-2	3.6a-2ubuntu0.1	security`, and stderr says one of the updates is a security fix

#### Scenario: Up to date
- **WHEN** every installed package is at the newest version the last verified indexes have
- **THEN** stdout is empty, stderr says everything is up to date, and the exit status is 0

#### Scenario: Offline
- **WHEN** the device has no network and the user runs `idiot pkg outdated`
- **THEN** it lists the updates from the last verified indexes, and no download is attempted

#### Scenario: A source's update
- **WHEN** python3.13 was installed from `ppa:deadsnakes/ppa` and its last verified index has a newer build
- **THEN** stdout has a line for python3.13 ending in `ppa:deadsnakes/ppa`

### Requirement: A package's files
`idiot pkg files <package>` SHALL print to stdout the full path of every
file an installed package put in the prefix, one per line, and SHALL fail
naming the package when it isn't installed. `idiot pkg owner <file |
command>` SHALL print to stdout the installed package that owns a file
in the prefix (given as a full path, or relative to the prefix's root),
or that provides an idiot pkg command (a name with no `/`). It SHALL fail
saying nothing installed with idiot pkg owns it otherwise. Neither SHALL
use the network.

#### Scenario: Files of a package
- **WHEN** ripgrep is installed and the user runs `idiot pkg files ripgrep`
- **THEN** stdout includes the full path of `usr/bin/rg` under the prefix's root

#### Scenario: Owner of a command
- **WHEN** vim is installed and the user runs `idiot pkg owner vim`
- **THEN** stdout is the package whose alternatives link the `vim` command runs (vim)

#### Scenario: Owner of a library
- **WHEN** bat is installed and the user runs `idiot pkg owner` with the full path of libgit2's shared library under the prefix
- **THEN** stdout is `libgit2-1.9`

#### Scenario: Not idiot's
- **WHEN** the user runs `idiot pkg owner /usr/bin/ls`
- **THEN** it fails saying nothing installed with idiot pkg owns it, and prints nothing to stdout

## MODIFIED Requirements

### Requirement: Upgrading and refreshing
`idiot pkg refresh` SHALL fetch and verify the current `resolute-updates` and
`resolute-security` indexes, downloading an index only when the archive's has
changed since the last verified copy. `idiot pkg install` and
`idiot pkg upgrade` SHALL refresh first. `idiot pkg upgrade` SHALL bring
every installed package to the newest version idiot knows of, installing
any new dependencies and removing ones no longer needed, and SHALL say when
everything is already current. `idiot pkg upgrade --dry-run` SHALL refresh,
then say on stderr which packages the upgrade would install, upgrade (from
which version to which, marking those from `-security`) and remove, with
the total download size, and SHALL change no installed package. A version
published in both `-updates` and `-security` SHALL count as coming from
`-security` wherever idiot says where a version comes from.

#### Scenario: Security fix
- **WHEN** tmux 3.6a-2 is installed and resolute-security publishes 3.6a-2ubuntu0.1
- **THEN** `idiot pkg upgrade` installs 3.6a-2ubuntu0.1

#### Scenario: Nothing changed
- **WHEN** the user runs `idiot pkg refresh` twice in a row
- **THEN** the second run downloads only the `InRelease` files

#### Scenario: Dry run
- **WHEN** tmux 3.6a-2 is installed, resolute-security publishes 3.6a-2ubuntu0.1, and the user runs `idiot pkg upgrade --dry-run`
- **THEN** stderr says tmux would go from 3.6a-2 to 3.6a-2ubuntu0.1 as a security fix, with its download size, and `idiot pkg list` still shows tmux 3.6a-2

#### Scenario: In both pockets
- **WHEN** libevent-core-2.1-7t64 2.1.12-stable-10ubuntu0.2 is published in both `resolute-updates` and `resolute-security`
- **THEN** `idiot pkg show libevent-core-2.1-7t64` gives its pocket as `security`

### Requirement: Where pkg runs
`idiot pkg` SHALL be available under the snap only; from a source install
every `pkg` subcommand SHALL fail saying it comes with the snap. Commands
that download or patch (`install`, `upgrade`, `refresh`, `show`) SHALL be
host commands; `list`, `search`, `remove`, `outdated`, `files` and `owner`
SHALL change or read only idiot's own state (`search`, `remove` and
`outdated` still run host-side, where idiot's index helper runs; `list`,
`files` and `owner` run confined). `dpkg-deb` and the Ubuntu archive
keyring SHALL come with the snap (core26 has neither); `gpgv` SHALL be the
host's, and when it can't be found the command SHALL fail naming it.

#### Scenario: Source install
- **WHEN** idiot is installed from source and the user runs `idiot pkg install ripgrep`
- **THEN** it fails saying `idiot pkg` comes with the snap

#### Scenario: Ubuntu Core
- **WHEN** the snap is installed on Ubuntu Core 26 with no components and the user runs `idiot pkg install ripgrep`
- **THEN** it installs and `idiot run rg --version` prints ripgrep's version

#### Scenario: Confined lookups
- **WHEN** the user runs `idiot pkg files ripgrep` under the snap
- **THEN** it runs confined, with no host handoff, and prints ripgrep's files
