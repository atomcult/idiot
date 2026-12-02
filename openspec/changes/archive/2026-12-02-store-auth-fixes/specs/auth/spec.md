## MODIFIED Requirements

### Requirement: Account status
`idiot auth status [--refresh | --cached] [--cred <name>]` SHALL show, on
stderr, the account details of the active credential (email, username, id,
permissions, channels and expiry) fetched from the Snap Store by idiot
itself, with permission codes translated to readable descriptions and the
expiry followed by how long is left (`in 41d`) or `expired`. The active
credential SHALL be the one store queries use: `UBUNTU_STORE_AUTH`, or
`SNAPCRAFT_STORE_CREDENTIALS` when only that is set. `--cred <name>` SHALL
show the saved credential `<name>` instead, without changing any
environment variable, failing as `auth use` does for an invalid or unknown
name. When the credential was activated by name, or given with `--cred`,
the result SHALL be cached per credential under `IDIOT_CACHE_DIR` and
reused until `--refresh` is given; a credential that is no longer saved
SHALL NOT be cached. With `--cached` it SHALL show only a cached result,
and otherwise say the status hasn't been fetched yet, without contacting
the store. With no active credential and no `--cred` it SHALL report
`Not logged in` and exit zero. A rejected or expired credential SHALL be
reported as such with a non-zero exit, and SHALL NOT be cached. Before a
cached result is shown, the credential's expiry (its expiry record, else
the cached expiry) SHALL be checked: once it has passed, the cache entry
SHALL be deleted, and the credential SHALL be reported expired with exit
2 under `--cached`, or the store asked again otherwise.

#### Scenario: Cached status
- **WHEN** the status for credential `work` was fetched before, `work` hasn't expired, and the user runs `idiot auth status`
- **THEN** the cached details are shown without contacting the store

#### Scenario: Refresh
- **WHEN** the user runs `idiot auth status --refresh`
- **THEN** the cache is discarded and fresh details are fetched

#### Scenario: Time left
- **WHEN** the active credential expires in 41 days
- **THEN** the expiry line shows the timestamp followed by `in 41d`

#### Scenario: Not logged in
- **WHEN** no credential is active
- **THEN** `Not logged in` is printed and the exit status is zero

#### Scenario: Cached only
- **WHEN** no status is cached for the active credential `work` and the user runs `idiot auth status --cached`
- **THEN** it says the status hasn't been fetched yet, exits zero, and contacts nothing

#### Scenario: Expired credential
- **WHEN** the active credential has expired
- **THEN** the command reports that the store rejected it, exits non-zero, and writes no cache entry

#### Scenario: Expired since it was cached
- **WHEN** the status for `work` was cached while it was valid, `work` has since expired, and the user runs `idiot auth status --cached`
- **THEN** it says `work` has expired, exits 2, deletes the cache entry, and contacts nothing

#### Scenario: Another credential's status
- **WHEN** credential `work` is active and the user runs `idiot auth status --cred ci`
- **THEN** the details shown are `ci`'s, and afterwards `work` is still the active credential

#### Scenario: Invalid name
- **WHEN** the user runs `idiot auth status --cred ../x`
- **THEN** the command fails with an invalid-name error and contacts nothing

#### Scenario: Set by hand for snapd
- **WHEN** only `UBUNTU_STORE_AUTH` is set, by hand, and the user runs `idiot auth status`
- **THEN** that credential's details are shown, not `Not logged in`

### Requirement: Removing a credential
`idiot auth remove [<name>]` SHALL delete the saved credential, its cached
status and its expiry record, offering an fzf picker when no name is
given. When the credential removed is the active one (`IDIOT_ACTIVE_CRED`),
it SHALL also queue the unsets `idiot auth unset` queues and say on stderr
that no credential is active. Under a shell wrapper too old to take them,
removing the active credential SHALL fail before anything is deleted.

#### Scenario: Remove
- **WHEN** the user runs `idiot auth remove work`
- **THEN** the credential file, its cached status and its expiry record are deleted

#### Scenario: Remove the active credential
- **WHEN** `work` is active and the user runs `idiot auth remove work` through the shell wrapper
- **THEN** `work` is deleted, `UBUNTU_STORE_AUTH`, `SNAPCRAFT_STORE_CREDENTIALS`, `IDIOT_ACTIVE_CRED` and `IDIOT_CRED_EXPIRES` are unset, and stderr says no credential is active

#### Scenario: Remove another credential
- **WHEN** `work` is active and the user runs `idiot auth remove ci`
- **THEN** `ci` is deleted and `work` stays active

### Requirement: Credential names
Credential names SHALL be made of letters, digits, `.`, `-` and `_`, and
SHALL NOT start with `.`. Commands that create a credential (`auth add`,
`auth import`) SHALL reject any other name without writing anything.
Commands that take the name of a saved credential (`auth use`, `auth
remove`, `auth export`, `auth bind`, `auth status --cred`, and every
`--cred <name>`) SHALL reject any other name with the same invalid-name
error, before reading, deleting or exporting anything, so that no name
reaches a file outside the credentials or one of idiot's hidden records.

#### Scenario: Path in name
- **WHEN** the user runs `idiot auth import ../../.bashrc ./ci.cred`
- **THEN** the command fails with an invalid-name error and nothing is written

#### Scenario: Removing a pairing record by name
- **WHEN** credential `ci` is saved with its pairing record and the user runs `idiot auth remove .store.ci`
- **THEN** the command fails with an invalid-name error and the pairing record is still there

#### Scenario: Exporting outside the credentials
- **WHEN** the user runs `idiot auth export ../stores/staging`
- **THEN** the command fails with an invalid-name error and prints nothing on stdout
