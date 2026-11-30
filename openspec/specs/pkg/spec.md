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
none. It SHALL print, before
downloading, the packages it will fetch and their total download size. An
unknown package name SHALL fail naming it and, where the index has close
matches, suggesting them. Installing an installed package SHALL bring it to
the newest version, as `pkg upgrade` would for it alone. Packages SHALL be
unpacked without running maintainer scripts. A failed or interrupted install
SHALL leave the packages installed before it working and unchanged.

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

#### Scenario: Unknown name
- **WHEN** the user runs `idiot pkg install ripgrp`
- **THEN** it fails saying there is no package `ripgrp` and suggests `ripgrep`

#### Scenario: Interrupted
- **WHEN** the network drops halfway through `idiot pkg install neovim` with tmux already installed
- **THEN** the command fails, tmux still runs, and neovim is not listed as installed

### Requirement: Where packages come from
idiot SHALL resolve against the resolute release pocket from an index
shipped in the snap, and against `resolute-updates` and `resolute-security`
from indexes fetched from the Ubuntu archive, considering every version
those three publish. A fetched index SHALL be used only after
its `InRelease` file verifies against the Ubuntu archive keyring the snap
ships and the
index's SHA256 matches the one in that `InRelease`. Every downloaded `.deb`
SHALL match the SHA256 its index gives before it is unpacked; a mismatch
SHALL fail the install naming the file. A `.deb` SHALL be fetched from the
Ubuntu archive (ports.ubuntu.com for arm64, armhf and riscv64) and, when the
archive no longer has it, from snapshot.ubuntu.com. When the live indexes
can't be fetched, idiot SHALL say so and continue with the release pocket
and whatever update indexes it last verified.

#### Scenario: Signature fails
- **WHEN** a fetched `resolute-updates` `InRelease` doesn't verify against the Ubuntu archive keyring
- **THEN** idiot discards it, says the updates index could not be verified, and resolves without it

#### Scenario: Tampered download
- **WHEN** a downloaded `.deb`'s SHA256 differs from its index entry
- **THEN** the install fails naming the file, and nothing is unpacked

#### Scenario: Superseded file
- **WHEN** the archive returns not found for a release-pocket `.deb`
- **THEN** idiot fetches the same file from snapshot.ubuntu.com and the install continues

#### Scenario: Offline
- **WHEN** the device has no network and the user runs `idiot pkg install ripgrep`
- **THEN** idiot says it is using the last verified update indexes, then fails saying it could not reach the archive, and nothing changes

### Requirement: Running installed commands
For every executable an installed package ships in `bin`, `sbin`,
`usr/bin` or `usr/sbin`, idiot SHALL provide a command of the same name
(Ubuntu's own names, e.g. `batcat`, `fdfind`), and for every
`update-alternatives --install` link a package's maintainer script would
create, a command of the link's name pointing at the highest-priority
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
naming it, and remove none of the others named.

#### Scenario: Shared dependency
- **WHEN** two installed packages both depend on the same library and the user removes one of them
- **THEN** that package and the libraries only it needed are gone, the shared library stays, and the other package still runs

#### Scenario: Not installed
- **WHEN** the user runs `idiot pkg remove tmux` and tmux isn't installed
- **THEN** it fails saying tmux is not installed, and nothing changes

### Requirement: Upgrading and refreshing
`idiot pkg refresh` SHALL fetch and verify the current `resolute-updates` and
`resolute-security` indexes, downloading an index only when the archive's has
changed since the last verified copy. `idiot pkg install` and
`idiot pkg upgrade` SHALL refresh first. `idiot pkg upgrade` SHALL bring
every installed package to the newest version idiot knows of, installing
any new dependencies and removing ones no longer needed, and SHALL say when
everything is already current.

#### Scenario: Security fix
- **WHEN** tmux 3.6a-2 is installed and resolute-security publishes 3.6a-2ubuntu0.1
- **THEN** `idiot pkg upgrade` installs 3.6a-2ubuntu0.1

#### Scenario: Nothing changed
- **WHEN** the user runs `idiot pkg refresh` twice in a row
- **THEN** the second run downloads only the `InRelease` files

### Requirement: Listing, searching and showing
`idiot pkg list` SHALL print to stdout one line per installed package:
name, version, and whether it was asked for or installed as a dependency.
`idiot pkg search <term>` SHALL print to stdout the packages whose name or
short description contains the term, case-insensitively, with their version
and short description. `idiot pkg show <package>` SHALL print the package's
version, the pocket it comes from, its short description, and the packages
an install would fetch with their sizes. `pkg list` and `pkg search` SHALL
work offline.

#### Scenario: List
- **WHEN** the user has installed bat and runs `idiot pkg list`
- **THEN** stdout has bat marked as asked for and libgit2-1.7, libssh2-1t64 and libhttp-parser2.9 marked as dependencies

#### Scenario: Search
- **WHEN** the user runs `idiot pkg search ripgrep`
- **THEN** stdout includes ripgrep with its version and short description

### Requirement: Where pkg runs
`idiot pkg` SHALL be available under the snap only; from a source install
every `pkg` subcommand SHALL fail saying it comes with the snap. Commands
that download or patch (`install`, `upgrade`, `refresh`, `show`) SHALL be
host commands; `list`, `search` and `remove` SHALL change or read only
idiot's own state (`search` and `remove` still run host-side, where idiot's
index helper runs). `dpkg-deb` and the Ubuntu archive keyring SHALL come
with the snap (core26 has neither); `gpgv` SHALL be the host's, and when it
can't be found the command SHALL fail naming it.

#### Scenario: Source install
- **WHEN** idiot is installed from source and the user runs `idiot pkg install ripgrep`
- **THEN** it fails saying `idiot pkg` comes with the snap

#### Scenario: Ubuntu Core
- **WHEN** the snap is installed on Ubuntu Core 26 with no components and the user runs `idiot pkg install ripgrep`
- **THEN** it installs and `idiot run rg --version` prints ripgrep's version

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
