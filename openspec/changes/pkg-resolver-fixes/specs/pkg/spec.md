## MODIFIED Requirements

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
