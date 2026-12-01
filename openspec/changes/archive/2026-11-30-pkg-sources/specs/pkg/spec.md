## MODIFIED Requirements

### Requirement: Where packages come from
idiot SHALL resolve against the resolute release pocket from an index
shipped in the snap, and against `resolute-updates` and `resolute-security`
from indexes fetched from the Ubuntu archive, all four of Ubuntu's
components (main, restricted, universe, multiverse), considering every
version those three publish; and against each package source the user has
added (see "Package sources"), from indexes fetched from that source. A
fetched Ubuntu index SHALL be used only after its `InRelease` file verifies
against the Ubuntu archive keyring the snap ships; a source's only after
its `InRelease` verifies against that source's own key, signed by the key
whose fingerprint was recorded when the source was added. Ubuntu's keyring
SHALL NOT verify a source, nor a source's key Ubuntu or another source. In
each case the index's SHA256 SHALL match the one in that `InRelease`. Every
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

## ADDED Requirements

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
