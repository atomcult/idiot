# pkg Specification

## Purpose

Installing Ubuntu archive packages on the fly into a per-user prefix that
idiot owns, so developers can use tools the base and the components don't
ship (especially on Ubuntu Core, which has no apt), run host-side with no
maintainer scripts.

## Requirements

### Requirement: Installing packages
`idiot pkg install <package>...` SHALL install each named Ubuntu package
(resolute, main and universe, the snap's architecture) and every dependency it
needs into idiot's package prefix under the data directory, at the newest
version idiot knows of that it can install. It SHALL skip a dependency the
core26 base already provides at a version that satisfies it. Where a
package's newest version needs a base package at a version core26 doesn't
have, it SHALL use the newest version of that package idiot knows of (from
the release, `-updates` or `-security` index) whose dependencies core26
does satisfy, and SHALL fail before downloading anything, naming the
package, the version it needs and core26's version, only when there is
none. For a dependency with alternatives (`a | b`), it SHALL use the first
alternative that has a version core26 doesn't rule out, and fail that
way only when none has. An installed dependency SHALL stay at its
version unless a package being installed needs a newer one; then it
SHALL move to the newest version that satisfies every installed and new
package that depends on it, and the install SHALL fail, naming the
dependency and the relations that disagree, only when no version does.
It SHALL print, before
downloading, the packages it will fetch and their total download size. An
unknown package name SHALL fail naming it and, where the index has close
matches, suggesting them. Installing an installed package SHALL bring it to
the newest version, as `pkg upgrade` would for it alone, and SHALL mark it
as asked for when it was installed as a dependency, saying so, even when
nothing is downloaded. Packages SHALL be
unpacked without running maintainer scripts. A failed or interrupted install
SHALL leave the packages installed before it working and unchanged, except
when it is interrupted, or its device stops, while moving files into the
prefix (after every package is downloaded and unpacked). In that case the
next idiot pkg command that changes packages SHALL first finish that
install, saying so. The same holds for `pkg upgrade` and `pkg remove`.
Package relations other than Depends, Pre-Depends and Provides
(Conflicts, Breaks, Replaces, Recommends) SHALL NOT be considered. When a
package being installed ships a file that another installed package
already owns with different contents, idiot SHALL say so on stderr,
naming the file and both packages, and install it; the file SHALL stay
until neither package is installed.

#### Scenario: A tool with dependencies
- **WHEN** the user runs `idiot pkg install bat` on Ubuntu Core 26
- **THEN** idiot lists bat, libgit2-1.9, libonig5 and libssh2-1t64 with their total size, installs them, and `idiot run batcat --version` prints bat's version

#### Scenario: Dependency the base already has
- **WHEN** the user installs ripgrep
- **THEN** only ripgrep is downloaded, and libc6 and libgcc-s1 come from core26

#### Scenario: Pinned to a base package
- **WHEN** the newest vim pins `vim-common (= 2:9.1.2141-1ubuntu4.10)`, core26 has vim-common 2:9.1.2141-1ubuntu4.9, and `-security` still publishes the vim built with ubuntu4.9
- **THEN** `idiot pkg install vim` installs that vim, whose vim-common pin core26 satisfies

#### Scenario: No version fits the base
- **WHEN** every known version of a package's dependencies needs `libc6 (= 2.43-2ubuntu2)` and core26 has 2.43-2ubuntu2.4
- **THEN** the install fails before downloading, naming libc6, the version needed and core26's version, and nothing changes

#### Scenario: The second alternative fits
- **WHEN** a package depends on `liba | libb`, every version of liba needs a newer libc6 than core26 has, and libb fits
- **THEN** the install uses libb

#### Scenario: A newer dependency for a new package
- **WHEN** tool-a is installed with libfoo 1.0 as its dependency, and the user installs tool-b, which depends on `libfoo (>= 2.0)`
- **THEN** libfoo is upgraded to its newest version, tool-b is installed, and tool-a stays at its version

#### Scenario: Dependencies that disagree
- **WHEN** tool-a is installed and depends on `libfoo (= 1.0)`, and the user installs tool-b, which depends on `libfoo (>= 2.0)`
- **THEN** the install fails before downloading, naming libfoo and both relations, and nothing changes

#### Scenario: Asking for an installed dependency
- **WHEN** bat is installed (with libonig5 as a dependency) and the user runs `idiot pkg install libonig5`
- **THEN** nothing is downloaded, idiot says libonig5 is now kept as asked for, `idiot pkg list` shows it as asked, and removing bat leaves it installed

#### Scenario: Unknown name
- **WHEN** the user runs `idiot pkg install ripgrp`
- **THEN** it fails saying there is no package `ripgrp` and suggests `ripgrep`

#### Scenario: Interrupted
- **WHEN** the network drops halfway through `idiot pkg install neovim` with tmux already installed
- **THEN** the command fails, tmux still runs, and neovim is not listed as installed

#### Scenario: Interrupted while moving files
- **WHEN** `idiot pkg upgrade` is killed after it has moved some of vim's new files into the prefix
- **THEN** the next `idiot pkg install`, `upgrade` or `remove` says it is finishing the interrupted change, completes the upgrade, and `idiot run vim --version` prints the new version

#### Scenario: Two packages ship the same file
- **WHEN** tool-a is installed and the user installs tool-b, which ships `usr/share/foo/data` with different contents
- **THEN** idiot says `usr/share/foo/data` is in both tool-a and tool-b, installs tool-b, and the file stays when either package is removed

### Requirement: Where packages come from
idiot SHALL resolve against the resolute release pocket from an index
shipped in the snap's `pkg` component, and against `resolute-updates` and `resolute-security`
from indexes fetched from the Ubuntu archive, all four of Ubuntu's
components (main, restricted, universe, multiverse), considering every
version those three publish; and against each package source the user has
added (see "Package sources"), from indexes fetched from that source. A
fetched Ubuntu index SHALL be used only after its `InRelease` file verifies
against the Ubuntu archive keyring the snap ships; a source's only after
its `InRelease` verifies against that source's own key, signed by the key
whose fingerprint was recorded when the source was added. Ubuntu's keyring
SHALL NOT verify a source, nor a source's key Ubuntu or another source. A
signature SHALL count only when gpgv reports it good; one that is expired,
or made by an expired or revoked key, SHALL NOT count, even though gpgv
reports it cryptographically valid. When an `InRelease` has several
signatures, a source's SHALL count when one good signature is by the
recorded key. A verified `InRelease` SHALL be used only when it is for the
suite asked for: Ubuntu's `Suite` SHALL be that suite (for example
`resolute-updates`); a source's `Suite` or `Codename` SHALL be the
source's suite, and one that has neither field is accepted. A newly
fetched `InRelease` with a `Valid-Until` date that has passed SHALL NOT be
used (a copy verified earlier stays usable). Any of these failing SHALL
be handled like a signature that doesn't verify. In
each case the index's SHA256 SHALL match the one in that `InRelease`. When
that `InRelease` says `Acquire-By-Hash: yes`, idiot SHALL fetch each index
by that SHA256 (from the suite's `by-hash/SHA256/` directory beside it), so
an archive that republishes during a refresh can't make a correct index
fail its check; it SHALL fall back to the index's usual path only when the
by-hash file isn't found, with the same check. Every
downloaded `.deb` SHALL match the SHA256 its index gives before it is
unpacked; a mismatch SHALL fail the install naming the file. An Ubuntu
`.deb` SHALL be fetched from the Ubuntu archive (ports.ubuntu.com for
arm64, armhf and riscv64) and, when the archive no longer has it, from
snapshot.ubuntu.com; a source's from that source. When live indexes can't
be fetched or don't verify, idiot SHALL say which, and continue with the
release pocket and whatever indexes it last verified.

#### Scenario: Signature fails
- **WHEN** a fetched `resolute-updates` `InRelease` doesn't verify against the Ubuntu archive keyring
- **THEN** idiot discards it, says the updates index could not be verified, and resolves without it

#### Scenario: Another suite's InRelease
- **WHEN** the archive (or something between it and the device) serves a correctly signed `resolute-proposed` `InRelease`, newer than the last verified one, in place of `resolute-updates`'
- **THEN** idiot sets it aside, says it is for `resolute-proposed`, not `resolute-updates`, and keeps the last verified `resolute-updates` index

#### Scenario: A source's suite by codename
- **WHEN** a source added with suite `stable` serves an `InRelease` with `Codename: stable` and no `Suite`
- **THEN** idiot uses it

#### Scenario: Expired signing key
- **WHEN** a source's `InRelease` is signed only by its recorded key, and that key has expired
- **THEN** idiot sets the new index aside, says it didn't verify, and keeps the source's last verified index

#### Scenario: Past its Valid-Until
- **WHEN** a source's `InRelease` has a `Valid-Until` date that has passed
- **THEN** idiot sets it aside, says it has expired, and keeps the source's last verified index

#### Scenario: Tampered download
- **WHEN** a downloaded `.deb`'s SHA256 differs from its index entry
- **THEN** the install fails naming the file, and nothing is unpacked

#### Scenario: Superseded file
- **WHEN** the archive returns not found for a release-pocket `.deb`
- **THEN** idiot fetches the same file from snapshot.ubuntu.com and the install continues

#### Scenario: Offline
- **WHEN** the device has no network and the user runs `idiot pkg install ripgrep`
- **THEN** idiot says it is using the last verified update indexes, then fails saying it could not reach the archive, and nothing changes

#### Scenario: Multiverse
- **WHEN** the user runs `idiot pkg install unrar` (multiverse)
- **THEN** it installs like any main or universe package

#### Scenario: A source signed by another key
- **WHEN** a source's `InRelease` is signed by a key other than the one recorded for it, even a valid Ubuntu archive key
- **THEN** idiot sets that source's new index aside, says it didn't verify, and keeps the source's last verified index

#### Scenario: The archive republishes during a refresh
- **WHEN** idiot has verified a `resolute-updates` `InRelease` that says `Acquire-By-Hash: yes`, and the archive publishes a new `main` index before idiot downloads it
- **THEN** idiot downloads the `main` index the verified `InRelease` names (by its SHA256), it matches, and `resolute-updates` is used

#### Scenario: No by-hash
- **WHEN** a source's `InRelease` has no `Acquire-By-Hash: yes`
- **THEN** idiot fetches its indexes from their usual paths, each checked against the `InRelease`'s SHA256

#### Scenario: A mirror without the by-hash file
- **WHEN** the `InRelease` says `Acquire-By-Hash: yes` but the by-hash file isn't found
- **THEN** idiot fetches the index from its usual path, and uses it only if its SHA256 matches

### Requirement: Running installed commands
For every executable an installed package ships in `bin`, `sbin`,
`usr/bin`, `usr/sbin` or `usr/games`, idiot SHALL provide a command of the
same name (Ubuntu's own names, e.g. `batcat`, `fdfind`), and for every
`update-alternatives --install` link in one of those directories that a
package's maintainer script would create, a command of the link's name
pointing at the highest-priority
installed target (e.g. `vim` for `vim.basic`). Installed ELF files SHALL
load their libraries only from the prefix and core26. A command SHALL run
with `PYTHONPATH` and `PERL5LIB` including the prefix's module directories
when it has any, and with the variables idiot knows a package needs (for
example `VIMRUNTIME` for vim), set for that command's process only. A
script whose `#!` interpreter (or `#!/usr/bin/env` name) is installed in
the prefix SHALL run with that copy of the interpreter.

#### Scenario: Ubuntu's names
- **WHEN** the user installs fd-find
- **THEN** the command is `fdfind`, and there is no `fd`

#### Scenario: A game's directory
- **WHEN** the user installs cowsay (which ships `usr/games/cowsay`)
- **THEN** `idiot run cowsay hello` runs it

#### Scenario: Alternatives link
- **WHEN** the user installs vim and runs `idiot run vim -es -c 'syntax on' -c q`
- **THEN** vim.basic runs and finds its runtime files without the user setting anything

#### Scenario: Perl script on Ubuntu Core
- **WHEN** the user installs cloc (a perl script; core26 has no perl) and runs `idiot run cloc --version`
- **THEN** cloc runs with the perl installed alongside it and finds its modules

#### Scenario: Base libraries only
- **WHEN** an installed command runs on Ubuntu Core 26, or on Ubuntu Core 24 with core26 installed alongside
- **THEN** every library it loads is under the prefix or `/snap/core26/`

### Requirement: Removing packages
`idiot pkg remove <package>...` SHALL remove the named packages, the
commands they provided, and every dependency installed only for them that
no remaining package needs. A file two packages ship SHALL stay until
neither is installed. Removing a package that isn't installed SHALL fail
naming it, and remove none of the others named. A named package that the
user asked for but another remaining package needs SHALL stay installed
as a dependency, and idiot SHALL say which package needs it. It then goes
when nothing needs it any more. A named package that was installed only
as a dependency and that a remaining package still needs SHALL fail the
command, naming the package that needs it, and remove none of the others
named. A remove SHALL never exit with no message.

#### Scenario: Shared dependency
- **WHEN** two installed packages both depend on the same library and the user removes one of them
- **THEN** that package and the libraries only it needed are gone, the shared library stays, and the other package still runs

#### Scenario: Not installed
- **WHEN** the user runs `idiot pkg remove tmux` and tmux isn't installed
- **THEN** it fails saying tmux is not installed, and nothing changes

#### Scenario: Asked for, still needed
- **WHEN** the user asked for both bat and libonig5, and runs `idiot pkg remove libonig5`
- **THEN** idiot says libonig5 is needed by bat and stays as a dependency, `idiot pkg list` shows it as a dependency, and the command succeeds

#### Scenario: A dependency still needed
- **WHEN** bat is installed with libgit2-1.9 as its dependency, and the user runs `idiot pkg remove libgit2-1.9 tmux`
- **THEN** it fails saying libgit2-1.9 is needed by bat, and tmux and libgit2-1.9 stay installed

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

### Requirement: Listing, searching and showing
`idiot pkg list` SHALL print to stdout one line per installed package:
name, version, whether it was asked for or installed as a dependency, and
the source it came from (`ubuntu` or the source's name).
`idiot pkg search <term>` SHALL print to stdout the packages whose name or
short description contains the term, case-insensitively, with their version
and short description, from Ubuntu and from every source, a source's
written `<source>/<package>`. `idiot pkg show <package>` (or
`<source>/<package>`) SHALL print the package's version, the pocket or
source it comes from, its short description, and the packages an install
would fetch with their sizes. `pkg list` and `pkg search` SHALL work
offline.

#### Scenario: List
- **WHEN** the user has installed bat and runs `idiot pkg list`
- **THEN** stdout has bat marked as asked for and libgit2-1.9, libonig5 and libssh2-1t64 marked as dependencies, all from `ubuntu`

#### Scenario: Search
- **WHEN** the user runs `idiot pkg search ripgrep`
- **THEN** stdout includes ripgrep with its version and short description

#### Scenario: Search finds a source's package
- **WHEN** `ppa:deadsnakes/ppa` is added and the user runs `idiot pkg search python3.13`
- **THEN** stdout includes `ppa:deadsnakes/ppa/python3.13` with its version

### Requirement: Where pkg runs
`idiot pkg` SHALL be available under the snap only, with its `pkg`
component installed (`snap install idiot+pkg`): from a source install
every `pkg` subcommand SHALL fail saying it comes with the snap; under the
snap without the component, every `pkg` subcommand except `--help` SHALL
fail saying to install `idiot+pkg`. Packages installed earlier SHALL keep
running without the component. Commands
that download or patch (`install`, `upgrade`, `refresh`, `show`) SHALL be
host commands; `list`, `search`, `remove`, `outdated`, `files` and `owner`
SHALL change or read only idiot's own state (`search`, `remove` and
`outdated` still run host-side, where idiot's index helper runs; `list`,
`files` and `owner` run confined). `dpkg-deb` SHALL come with the `pkg`
component and the Ubuntu archive keyring with the snap (core26 has
neither); `gpgv` SHALL be the
host's, and when it can't be found the command SHALL fail naming it.

#### Scenario: Source install
- **WHEN** idiot is installed from source and the user runs `idiot pkg install ripgrep`
- **THEN** it fails saying `idiot pkg` comes with the snap

#### Scenario: Ubuntu Core
- **WHEN** the snap is installed on Ubuntu Core 26 with only the `pkg` component and the user runs `idiot pkg install ripgrep`
- **THEN** it installs and `idiot run rg --version` prints ripgrep's version

#### Scenario: Confined lookups
- **WHEN** the user runs `idiot pkg files ripgrep` under the snap
- **THEN** it runs confined, with no host handoff, and prints ripgrep's files

#### Scenario: Without the component
- **WHEN** the snap is installed without `pkg` and the user runs `idiot pkg install ripgrep`
- **THEN** it fails telling the user to install `idiot+pkg`, and nothing is fetched

#### Scenario: Installed packages outlive the component
- **WHEN** ripgrep was installed with `idiot pkg`, then `idiot+pkg` is removed, and the user runs `idiot run rg --version`
- **THEN** ripgrep prints its version

### Requirement: Packages from an earlier series
Packages installed by an idiot built on an earlier base (noble, core24)
SHALL keep their commands for as long as that base stays installed. While
any are installed, every `pkg` command SHALL say they were installed for
the earlier series and that `idiot pkg upgrade` reinstalls them.
`idiot pkg upgrade` SHALL reinstall every package the user asked for from
the current series, with its dependencies, and remove what the earlier
series installed that the new set doesn't need; a package the current
series no longer has SHALL be removed, saying so. `idiot pkg install` and
`idiot pkg remove` SHALL refuse, naming `idiot pkg upgrade`, until it has
run. `idiot pkg list` SHALL keep listing them.

#### Scenario: After the refresh to core26
- **WHEN** ripgrep and vim were installed with the core24 idiot and the snap refreshes to the core26 build
- **THEN** `idiot run rg --version` still works, `idiot pkg list` shows both, and `idiot pkg install tmux` fails saying to run `idiot pkg upgrade` first

#### Scenario: Gone from resolute
- **WHEN** a package the user asked for under noble isn't in resolute and the user runs `idiot pkg upgrade`
- **THEN** idiot says that package isn't in resolute and removes it, and reinstalls the rest

#### Scenario: Reinstalled for resolute
- **WHEN** the user then runs `idiot pkg upgrade`
- **THEN** ripgrep and vim are installed at resolute's versions, their noble dependencies that resolute doesn't need are gone, and `idiot pkg install tmux` works

### Requirement: Package sources
`idiot pkg source add ppa:<owner>/<name>` SHALL look the PPA up on
Launchpad, fail for a PPA that is private, disabled or unknown, fetch its
signing key from keyserver.ubuntu.com, check that the key's fingerprint is
the one Launchpad gives, show the fingerprint, and add the source only
after the user confirms on the terminal or passes `--yes`. `idiot pkg
source add <name> <url> <suite> <component>... --key <file>` SHALL add any
other apt repository with the key in `<file>` (binary or ASCII-armoured),
showing its fingerprint and asking the same way. Adding SHALL fetch and
verify the source's index for the snap's architecture and fail, adding
nothing, when it can't. A name SHALL be unique and SHALL NOT be `ubuntu`.
`idiot pkg source list` SHALL print to stdout one line per source: name,
URL, suite, components, key fingerprint, and the number of installed
packages that came from it. `idiot pkg source remove <name>` SHALL remove
the source and its key, and SHALL refuse, naming them, while packages from
it are installed.

#### Scenario: Add a PPA
- **WHEN** the user runs `idiot pkg source add ppa:deadsnakes/ppa` on a terminal and answers yes
- **THEN** idiot shows `F23C5A6CF475977595C89F51BA6932366A755776`, verifies the PPA's resolute index with that key, and `idiot pkg source list` shows the source

#### Scenario: Declined
- **WHEN** the user answers no to the fingerprint
- **THEN** nothing is added

#### Scenario: Key doesn't match Launchpad
- **WHEN** the key the keyserver returns has a different fingerprint from the one Launchpad gives
- **THEN** the add fails naming both fingerprints, and nothing is added

#### Scenario: Private PPA
- **WHEN** the user adds a PPA Launchpad reports as private
- **THEN** the add fails saying private PPAs aren't supported

#### Scenario: Remove while in use
- **WHEN** python3.13 from `ppa:deadsnakes/ppa` is installed and the user runs `idiot pkg source remove ppa:deadsnakes/ppa`
- **THEN** it fails naming python3.13, and the source stays

### Requirement: Installing from a source
A source's package SHALL be installed only when the user names it from
that source: `idiot pkg install <source>/<package>` or `idiot pkg install
--from <source> <package>...`; a plain name SHALL always mean Ubuntu's. A
package named from a source SHALL come from that source, at the newest
version that fits. Each of its dependencies SHALL come from Ubuntu when
Ubuntu has a version that satisfies it and fits the base, and from that
same source only when Ubuntu has none; never from another source. Adding a
source SHALL NOT change what any install, upgrade or removal of other
packages picks. `idiot pkg upgrade` SHALL keep every package on the source
it came from, by the same rule. A name the source doesn't have SHALL fail
naming the source.

#### Scenario: Named from a PPA
- **WHEN** `ppa:deadsnakes/ppa` is added and the user runs `idiot pkg install ppa:deadsnakes/ppa/python3.13`
- **THEN** python3.13 comes from the PPA, each dependency Ubuntu has comes from Ubuntu, and the rest from the PPA

#### Scenario: Plain name stays Ubuntu's
- **WHEN** a source also publishes a newer `tmux` and the user runs `idiot pkg install tmux`
- **THEN** Ubuntu's tmux is installed

#### Scenario: Upgrade keeps the source
- **WHEN** python3.13 was installed from the PPA and the PPA publishes a newer build
- **THEN** `idiot pkg upgrade` installs the PPA's newer build, and Ubuntu packages update only from Ubuntu

#### Scenario: Not in that source
- **WHEN** the user runs `idiot pkg install --from ppa:deadsnakes/ppa ripgrep`
- **THEN** it fails saying `ppa:deadsnakes/ppa` has no package ripgrep

### Requirement: Finding a command's package
`idiot pkg provides <command>` SHALL print to stdout one line per Ubuntu
package (resolute's release pocket, the snap's architecture) that ships a
file of that name in `usr/bin`, `usr/sbin`, `bin`, `sbin` or `usr/games`:
the package, and whether it is installed with idiot pkg, comes with the
base, or neither. It SHALL work offline, from an index shipped in the snap.
With no package shipping the command, it SHALL say so and exit 1. When
`idiot pkg install <name>` finds no package of that name but a package
ships a command of that name, the error SHALL name that package and the
command to install it, before any close-name suggestions.

#### Scenario: A command in a differently named package
- **WHEN** the user runs `idiot pkg provides rg`
- **THEN** stdout has a line for `ripgrep`

#### Scenario: Ubuntu's renamed commands
- **WHEN** the user runs `idiot pkg provides fdfind`
- **THEN** stdout has a line for `fd-find`

#### Scenario: Install by command name
- **WHEN** the user runs `idiot pkg install rg`
- **THEN** it fails saying `rg` is a command in `ripgrep` and suggesting `idiot pkg install ripgrep`

#### Scenario: Nothing ships it
- **WHEN** the user runs `idiot pkg provides no-such-command`
- **THEN** it says no package ships `no-such-command`, prints nothing to stdout, and exits 1

### Requirement: Local packages
`idiot pkg install` SHALL take, among its arguments, the path of an existing
`.deb` file. It SHALL refuse a file that isn't a binary package for the
snap's architecture (or `all`), naming it. Otherwise it SHALL install that
package with its dependencies, which SHALL come from Ubuntu (the base
first, then the archive) as for a source's package, saying the file itself
is installed unverified. A local package SHALL be listed with the source
`local`, removed by `pkg remove`, and left as it is by `pkg upgrade`, which
still upgrades its Ubuntu dependencies. Installing another file with the
same package name SHALL replace it, even when its version is the same,
unless it is the same file (the same SHA256), when nothing is downloaded.

#### Scenario: A downloaded .deb
- **WHEN** the user runs `idiot pkg install ./hello-tool_1.0_amd64.deb` and its dependencies are in Ubuntu
- **THEN** it says the file is installed unverified, installs it and its dependencies, and `idiot pkg list` shows it with the source `local`

#### Scenario: Rebuilt at the same version
- **WHEN** hello-tool 1.0 is installed from a local file, the user rebuilds it with a change but the same version, and runs `idiot pkg install ./hello-tool_1.0_amd64.deb`
- **THEN** the rebuilt file is installed, and `idiot run hello-tool` runs the new build

#### Scenario: The same file again
- **WHEN** the user installs the same local `.deb` a second time
- **THEN** it says the package is already installed and up to date, and nothing changes

#### Scenario: Not a package
- **WHEN** the user runs `idiot pkg install ./notes.deb` and the file isn't a `.deb` package
- **THEN** it fails naming the file, and nothing changes

#### Scenario: Upgrade leaves it
- **WHEN** a local package is installed and the user runs `idiot pkg upgrade`
- **THEN** the local package keeps its version, and its Ubuntu dependencies are upgraded

#### Scenario: Stale eval files
- **WHEN** three `idiot.*` eval files older than a day are in the eval-file directory
- **THEN** a `!` line reports three stale eval files and how to remove them

### Requirement: One change at a time
Commands that change idiot pkg's packages, sources or indexes (`install`,
`upgrade`, `remove`, `refresh`, `source add`, `source remove`) SHALL hold
a lock for as long as they run, and a second such command SHALL fail at
once, naming the pid of the one running, and change nothing. The lock
SHALL be released when the command that holds it ends, however it ends,
so a killed command never leaves a lock behind. The lock SHALL need the
host's `flock`; when it can't be found the command SHALL fail naming it.
Commands that only read (`list`, `search`, `show`, `provides`) SHALL NOT
take the lock and SHALL NOT change anything a running command uses: a
local `.deb` given to `pkg show` SHALL NOT change what a running
`pkg install` installs.

#### Scenario: Two installs at once
- **WHEN** `idiot pkg install vim` is downloading and the user runs `idiot pkg install tmux` in another terminal
- **THEN** the second fails at once saying another idiot pkg command is running and naming its pid, and the first carries on

#### Scenario: Both start together
- **WHEN** two `idiot pkg install` commands start within the same instant
- **THEN** exactly one of them runs, and the other fails saying another idiot pkg command is running

#### Scenario: A killed command
- **WHEN** an `idiot pkg upgrade` is killed with SIGKILL and the user runs `idiot pkg install tmux`
- **THEN** the install takes the lock and runs, with no message about a lock left behind

#### Scenario: Show during a local install
- **WHEN** `idiot pkg install ./hello-tool_1.0_amd64.deb` is running and the user runs `idiot pkg show ./other_2.0_amd64.deb`
- **THEN** the install installs hello-tool, and show describes other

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

### Requirement: Packages stay inside the prefix
Whatever a package holds, `idiot pkg` SHALL never create, move, replace or
delete a file outside its prefix's root (`IDIOT_PKG_DIR/root`). Where a
file would go is decided by the tree as the change will leave it: what the
packages being installed ship, over what the root already holds.

An install, upgrade or reinstall SHALL fail before anything is moved into
the prefix, naming the package and the path, and leaving every installed
package as it was, when any of these is true of a package it would install:
- One of its files would sit in a directory that resolves outside the root.
  That covers a symlink with an absolute target, and a relative one that
  climbs out, whether it is the package's own or one already in the root.
- One of its file names holds a newline.
- Its index entry gives a package name that isn't a Debian package name
  (lowercase letters, digits, `+`, `-` and `.`, starting with a letter or
  digit).
- Its index entry gives a `.deb` file name that is empty, starts with a dot,
  or doesn't end in `.deb`.

A symlink inside the root that points outside it SHALL still be installed as
a file, as before: only putting files under it is refused.

When a change (remove, upgrade, reinstall, replacing a local package)
deletes files no package owns any more, it SHALL leave in place each file
whose directory resolves outside the root. It SHALL say which files it left
and why, and still complete.

#### Scenario: A file under a symlinked directory
- **WHEN** the user installs a local `.deb` that ships `usr/lib/x` as a symlink to a directory outside the prefix, and a file `usr/lib/x/payload`
- **THEN** the install fails naming the package and `usr/lib/x/payload`, nothing is written outside the prefix, nothing is installed, and the packages installed before are unchanged

#### Scenario: Through another package's symlink
- **WHEN** an installed package ships `usr/share/y` as a symlink to `../../../..`, and the user installs a local `.deb` with a file `usr/share/y/payload`
- **THEN** the install fails naming the package and the path, and nothing is written outside the prefix

#### Scenario: A newline in a file name
- **WHEN** the user installs a local `.deb` with a file whose name holds a newline
- **THEN** the install fails naming the package, and nothing is installed

#### Scenario: A link that stays inside
- **WHEN** a package ships `usr/bin/vi` as a symlink to `../lib/vim/vi`, and a file under a directory symlink whose target is inside the root
- **THEN** it installs as before

#### Scenario: A link to the host is still a link
- **WHEN** a package ships `usr/lib/ssl/certs` as a symlink to `/etc/ssl/certs`, with no files under it
- **THEN** it installs, and the symlink is in the root

#### Scenario: Removing never deletes through a link
- **WHEN** a file an installed package owned now sits under a directory that resolves outside the root, and the user removes the package
- **THEN** the package is removed, that file outside the root is not deleted, and idiot says it left it
