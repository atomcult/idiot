## ADDED Requirements

### Requirement: Listing published assertions
`idiot assertion list validation-set|confdb-schema [<name>] [--sequence
all|latest|<N>] [--tsv|--json] [--cred <name>]` SHALL list the
validation sets or confdb schemas the credential's account has published,
as the store reports them, using the active credential or the one
`--cred` names for that call only.

The table SHALL go to stdout, and SHALL have one row per assertion:
- for a validation set: name, sequence, revision, timestamp and number of
  snaps;
- for a confdb schema: name, revision, timestamp and number of views.

`--tsv` SHALL print the same columns, tab-separated, without a heading or
colour. `--json` SHALL print a JSON array of each assertion's headers as
the store returns them. With `<name>`, only that name SHALL be listed.

`--sequence` applies only to validation sets:
- by default, only each set's latest sequence SHALL be listed;
- `all` SHALL list every sequence;
- `<N>` SHALL list only sequence N;
- with confdb schemas, `--sequence` SHALL be refused.

An account with none SHALL get a message on stderr, empty stdout, and exit
zero.

It SHALL fail, contacting nothing:
- without a credential, saying how to activate one or pass `--cred`;
- for a type other than the two, naming them.

A refusal by the store SHALL be reported as the other store queries report
it, including a missing permission and the saved credentials that have it.
It SHALL never print or pass on a command line any part of the credential,
and SHALL be a host command.

#### Scenario: Latest sequences
- **WHEN** the account has published `base-set` sequences 1 to 3 and `extras` sequence 1, and the user runs `idiot assertion list validation-set`
- **THEN** stdout has two rows, `base-set` at sequence 3 and `extras` at sequence 1, each with its revision, timestamp and snap count

#### Scenario: Every sequence of one set
- **WHEN** the user runs `idiot assertion list validation-set base-set --sequence all --tsv`
- **THEN** stdout has three tab-separated rows, one per sequence, and no heading

#### Scenario: Confdb schemas
- **WHEN** the account has published the confdb schema `network` at revision 2 with three views, and the user runs `idiot assertion list confdb-schema`
- **THEN** stdout has one row: `network`, revision 2, its timestamp and 3 views

#### Scenario: Nothing published
- **WHEN** the account has no confdb schemas and the user runs `idiot assertion list confdb-schema`
- **THEN** stderr says the account has none, stdout is empty, and the command exits zero

#### Scenario: No credential
- **WHEN** no credential is active and the user runs `idiot assertion list validation-set` without `--cred`
- **THEN** the command fails saying to activate one (`idiot auth use`) or pass `--cred`, and contacts nothing

### Requirement: Publishing an assertion
`idiot assertion push <file|-> [--yes] [--cred <name>]` SHALL publish a
signed validation set or confdb schema to the store, with the active
credential or the one `--cred` names for that call only. The type SHALL be
read from the input. It SHALL fail, sending nothing:
- for an unsigned JSON draft, suggesting `idiot assertion sign <file>`;
- for any other type, naming the two it publishes;
- for input with no assertion, or with more than one validation set or
  confdb schema.

A stream holding one of them and its prerequisites (as `sign --chain`
writes) SHALL be accepted, and only that assertion sent.

Before sending, it SHALL check the assertion:
- its signature, as `idiot assertion show --remote` does, failing when
  that is `invalid` and warning when it is `unverified`;
- for a validation set, snapd's rules, as `idiot assertion check` applies
  them, failing on an error.

It SHALL then show on stderr what it will publish: the type, account,
name, sequence (validation sets) and revision, and what the store has now
under that name (the latest sequence and revision, or none). It SHALL ask
`[y/N]` on the terminal, and publish only on an explicit yes. Without a
terminal it SHALL publish only with `--yes`, and otherwise fail saying to
re-run with `--yes`.

On success it SHALL report on stderr the sequence and revision the store
published, and print nothing on stdout. When the store refuses, it SHALL
fail with the store's reason. It SHALL never print or pass on a command
line any part of the credential, and SHALL be a host command.

#### Scenario: Publishing a validation set
- **WHEN** the user runs `idiot assertion push base-set-4.assert` on a terminal, for a signed validation set `base-set` sequence 4 that verifies, the store's latest being sequence 3, and answers `y`
- **THEN** stderr shows the set, its sequence 4 and the store's sequence 3, the set is published, stderr reports sequence 4 revision 0 published, and stdout is empty

#### Scenario: Declining
- **WHEN** the user answers anything but yes at the prompt
- **THEN** nothing is sent and the command exits 1

#### Scenario: No terminal
- **WHEN** the user runs `idiot assertion push base-set-4.assert` with no terminal and without `--yes`
- **THEN** the command fails saying to re-run with `--yes`, and nothing is sent

#### Scenario: Unsigned draft
- **WHEN** the user runs `idiot assertion push base-set-4.json` on an unsigned draft
- **THEN** the command fails suggesting `idiot assertion sign base-set-4.json`, without a credential or the network

#### Scenario: Another type
- **WHEN** the user runs `idiot assertion push kiosk.model`
- **THEN** the command fails saying it publishes validation sets and confdb schemas, and nothing is sent

#### Scenario: Invalid signature
- **WHEN** a header of the signed validation set has been edited after signing
- **THEN** the signature is reported `invalid`, the command fails, and nothing is sent

#### Scenario: From sign --chain
- **WHEN** the user runs `idiot assertion sign base-set-4.json --chain -o - | idiot assertion push --yes -`
- **THEN** only the validation set is sent, and its account and account-key are used to check the signature

#### Scenario: Store refuses
- **WHEN** the store refuses the set (for example, its sequence is behind the latest)
- **THEN** the command fails with the store's reason

## MODIFIED Requirements

### Requirement: Signing an assertion
`idiot assertion sign <file.json> [-k <key>] [--chain] [-o <file>|-o -]`
SHALL run `check` and then sign the assertion with `snap sign`, passing the
key's name with `-k` and `--chain` when given.

Choosing the key:
- Without `-k`, on a terminal, it SHALL pick the key from the keys `snap
  keys` lists, preselecting a key registered to the assertion's
  `authority-id`.
- Without a terminal, it SHALL use snap's `default` key.
- With no keys, it SHALL fail saying how to create one (`snap create-key
  <name>`) and register it (`idiot auth keys register <name>`).

Before signing, it SHALL look up the key's account-key in the store, as
`idiot auth keys` does. It SHALL warn on stderr, and still sign, when:
- the key isn't registered (pointing at `idiot auth keys register <key>`);
- the key is registered to another account than `authority-id`;
- the store can't be reached.

It SHALL write the signed assertion:
- to `-o <file>`, or to stdout with `-o -`;
- by default beside the input, as `<name>.model` for a model and
  `<name>.assert` otherwise;

refusing to overwrite an existing file. A system-user's file SHALL be mode
0600. It SHALL then report the signed assertion's signature status on
stderr, as `idiot assertion show --remote` determines it. For a validation
set written to a file, it SHALL end with a line on stderr suggesting
`idiot assertion push <file>`. It SHALL exit
non-zero, writing nothing, when `check` finds an error or `snap sign`
fails. It SHALL never read, copy, export or print a private key or
passphrase, and SHALL leave the passphrase prompt to `snap sign`. It SHALL
be a host command.

#### Scenario: Signed and verified
- **WHEN** the user runs `idiot assertion sign kiosk.json -k brand-key` and `brand-key` is registered to the model's `authority-id`
- **THEN** `kiosk.model` holds the signed model (starting `type: model`), and stderr reports it `verified`

#### Scenario: Key for another account
- **WHEN** the chosen key is registered to account `xyz789` and the model's `authority-id` is `abcDEF123`
- **THEN** stderr warns that the key belongs to `xyz789`, not `abcDEF123`, before `snap sign` runs

#### Scenario: Unregistered key
- **WHEN** the chosen key `scratch` isn't registered to any account
- **THEN** stderr warns that it isn't registered and suggests `idiot auth keys register scratch`, and the assertion is still signed

#### Scenario: Invalid draft
- **WHEN** the user signs a draft that `check` reports an error for
- **THEN** the errors are printed, `snap sign` isn't run, and nothing is written

#### Scenario: No keys
- **WHEN** `snap keys` lists no keys and the user runs `idiot assertion sign kiosk.json`
- **THEN** the command fails explaining `snap create-key` and `idiot auth keys register`

#### Scenario: To stdout
- **WHEN** the user runs `idiot assertion sign kiosk.json -k brand-key -o - | idiot assertion show -`
- **THEN** stdout carries only the signed assertion, and the inspection summarises it

#### Scenario: Push suggested
- **WHEN** the user signs the validation-set draft `base-set-4.json` and `base-set-4.assert` is written
- **THEN** stderr ends with a line suggesting `idiot assertion push base-set-4.assert`
