## ADDED Requirements

### Requirement: Account keys
`idiot auth keys [--tsv | --json] [--cred <name>]` SHALL list the snap
signing keys of this machine (as `snap keys` lists them) together with the
keys registered to the account of the active credential (or of `--cred
<name>`), one row per key with its name, its SHA3-384 fingerprint, the
date it was registered (when the store gives it), and one status:
- `ready`: on this machine and registered to this account;
- `elsewhere`: registered to this account but not on this machine (its
  name is the one the store holds);
- `other-account`: on this machine and registered to another account,
  which the row names;
- `unregistered`: on this machine and registered to no account.

With no active credential, it SHALL list only the local keys. It SHALL
still tell a registered key from an `unregistered` one by looking up each
key's account-key assertion anonymously: a registered key gets the status
`registered` and names the account it is registered to (with no
credential there is no account to call `ready` or `other-account`). It
SHALL say on stderr that keys registered elsewhere need a credential.

It SHALL write the rows to stdout: aligned columns by default, or one
tab-separated line per key with `--tsv` (status, name, fingerprint,
account, registered date), or a JSON array of objects with the same fields
with `--json`. A key the store can't be asked about SHALL be listed with
the status `unknown` and a warning on stderr, and the exit status SHALL be
zero. A rejected credential SHALL be reported as `auth status` reports it,
with a non-zero exit.

It SHALL never read, export or print a private key, and SHALL print no key
material beyond the SHA3-384 fingerprint. It SHALL be a host command and
SHALL queue nothing in the eval file.

#### Scenario: Ready and unregistered
- **WHEN** `snap keys` lists `brand-key` (registered to this account) and `scratch` (not registered anywhere), and the user runs `idiot auth keys --tsv`
- **THEN** stdout has a `ready` line for `brand-key` and an `unregistered` line for `scratch`, each with its fingerprint

#### Scenario: Registered elsewhere
- **WHEN** the account has a key registered that `snap keys` doesn't list
- **THEN** it is listed as `elsewhere`, with the name and fingerprint the store gives

#### Scenario: Another account's key
- **WHEN** a local key is registered to account `xyz789`, which isn't the credential's account
- **THEN** it is listed as `other-account` with `xyz789` as its account

#### Scenario: No credential
- **WHEN** no credential is active and the user runs `idiot auth keys`
- **THEN** the local keys are listed as `registered` (with their account) or `unregistered` from anonymous lookups, stderr says that registered keys not on this machine need a credential, and the exit status is zero

#### Scenario: Machine-readable
- **WHEN** the user runs `idiot auth keys --json | jq -r '.[] | select(.status == "ready") | .name'`
- **THEN** stdout carries only the JSON array, and the pipeline prints the ready keys' names

### Requirement: Registering a key
`idiot auth keys register <name> [--yes] [--cred <name>]` SHALL register
the local key `<name>` to the credential's account. Before changing
anything, it SHALL show the key's name, its fingerprint and the account,
and ask for confirmation on the terminal. `--yes` SHALL skip the question.
Without a terminal and without `--yes` it SHALL refuse, changing nothing.
It SHALL refuse a key that `snap keys` doesn't list, and SHALL report a key
that is already registered to the account as `ready`, changing nothing.

Registering needs the store permission `modify_account_key`. When the
credential lacks it, the command SHALL say so and log in once for this
registration only:
- the login is limited to `modify_account_key` and expires within a day;
- it uses the same login card or line prompts as `idiot auth add`;
- the login SHALL be kept only in a private temporary file for the length
  of the command, deleted on every exit, and never saved as a credential.

`idiot auth add` SHALL accept `modify_account_key` among its permissions
(described as "Register account keys"), not ticked by default.

The account-key request SHALL be produced by the host's `snap export-key`
for the account. It SHALL be passed directly to the store, never printed,
logged or kept, and its passphrase prompt SHALL be left to snap. On
success the command SHALL report on stderr that the key can now sign the
account's assertions. A refusal by the store SHALL be reported with the
store's reason and a non-zero exit. It SHALL write nothing to stdout, and
SHALL be a host command.

#### Scenario: Register with confirmation
- **WHEN** the active credential has `modify_account_key`, the user runs `idiot auth keys register brand-key` on a terminal and answers yes
- **THEN** the key is registered, stderr says it can now sign, and `idiot auth keys` then lists `brand-key` as `ready`

#### Scenario: One-off login
- **WHEN** the active credential lacks `modify_account_key` and the user runs `idiot auth keys register brand-key --yes`
- **THEN** it asks for a login limited to `modify_account_key`, registers the key, and leaves no new credential in `IDIOT_AUTH_DIR` and no temporary file behind

#### Scenario: No terminal
- **WHEN** an agent runs `idiot auth keys register brand-key` without a terminal and without `--yes`
- **THEN** it refuses, exits non-zero, and nothing is sent to the store

#### Scenario: Unknown key
- **WHEN** the user runs `idiot auth keys register nope` and `snap keys` has no key `nope`
- **THEN** it fails naming `snap keys` and `snap create-key nope`, and nothing is sent

#### Scenario: Already registered
- **WHEN** `brand-key` is already registered to the account
- **THEN** it says so, changes nothing, and exits zero
