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
