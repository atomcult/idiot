## ADDED Requirements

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
