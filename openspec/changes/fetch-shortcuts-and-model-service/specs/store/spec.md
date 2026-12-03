## MODIFIED Requirements

### Requirement: Fetching an assertion from the store
`idiot assertion fetch <type> [<key>...]` SHALL fetch one assertion from
the store's assertions service and accept these forms:
- `account [<account-id>]`, the account of the credential in use (`--cred`,
  else the active one) when none is given: from its cached account status,
  else from one account request; failing before contacting the store when
  there is no credential;
- `account-key <sha3-384>` or `account-key <name>`: a name is looked up
  first among this machine's keys (`snap keys`), then among the Model
  Service signing keys idiot has listed for the active store's brand (see
  "Model Service models and signing keys"), without contacting the store;
  an unknown name SHALL fail naming both places;
- `store [<store-id>]`, the active store's ID (`UBUNTU_STORE_ID`) when
  none is given, failing before contacting the store when neither is set;
- `model <brand>/<model>`, where `<brand>` is an account ID, a saved
  credential's name (its cached account), an account username a saved
  credential's cached account status has, or a saved store's name whose
  brand idiot has looked up; resolved without contacting the store, in that
  order. A word that matches more than one account SHALL fail listing the
  matches;
- `snap-declaration <snap-name>`, the snap-id looked up in the active store
  (`UBUNTU_STORE_ID`, else the global store);
- `snap-revision <snap-name> <revision>`, the revision's SHA3-384 looked up
  in the active store, for the target architecture (`--arch <arch>`, else
  `UBUNTU_STORE_ARCH`, else the host's) where the lookup needs one;
- `snap-revision <snap-name> [<channel>]`, the revision released in that
  channel for the target architecture, `stable` when no channel is given. A
  word of digits only is a revision; anything else is a channel (`<risk>`,
  `<track>/<risk>` or `<track>/<risk>/<branch>`; a risk alone means the
  snap's default track, and a track alone must be written
  `<track>/stable`). A risk with nothing released SHALL follow the next
  more stable risk in its track, as snapd does, and the summary SHALL say
  which channel and revision were used. When nothing is released there for
  that architecture it SHALL fail naming the snap, channel and
  architecture and suggesting `idiot store channels <snap>`;
- `snap-revision <sha3-384>`, given in hex or base64url (a word too long to
  be a snap name);
- `validation-set <account-id>/<name>[=<sequence>]`, the latest sequence
  when none is given;
- for any type the store serves, `<type> <header>=<value>...`: the type's
  primary-key headers, with `series` defaulting to `16` and an optional
  trailing primary-key header (such as `provenance`) to the store's default.
It SHALL fail before contacting the store, naming the expected headers,
when a primary-key header is missing or an unknown header is given, and
SHALL fail on a type it doesn't know, listing the types it does. It SHALL
use the active credential, or the saved credential named by `--cred
<name>` for that call only without changing any environment variable, and
fetch anonymously when there is neither. It SHALL fail with `credentials
'<name>' not found` for an unknown name, before contacting the store. When
the store has no such assertion it SHALL fail saying so, naming the type
and key, and that the store may also be hiding it from this credential; a
snap name the store doesn't show SHALL fail suggesting `idiot store check
<snap>`. It SHALL NOT print, log or pass on a command line any part of a
credential, SHALL NOT change snapd's assertion database, and SHALL be a
host command.

#### Scenario: A snap's declaration by name
- **WHEN** the global store is active and the user runs `idiot assertion fetch snap-declaration hello-world`
- **THEN** the `snap-declaration` with series `16` and snap-id `buPKUD3TKqCOgLEjjHx5kSiCpIs5cMuQ` is fetched and summarised, showing snap name `hello-world` and publisher `canonical`

#### Scenario: A revision by number
- **WHEN** the user runs `idiot assertion fetch snap-revision hello-world 29`
- **THEN** the `snap-revision` for revision 29's SHA3-384 is fetched and the summary shows revision 29, its size and its SHA3-384

#### Scenario: A revision by channel
- **WHEN** revision 29 of `hello-world` is in `latest/stable` for amd64 and the user runs `idiot assertion fetch snap-revision hello-world stable --arch amd64`
- **THEN** the `snap-revision` for revision 29 is fetched, and the summary says it came from `latest/stable`

#### Scenario: Default channel
- **WHEN** the user runs `idiot assertion fetch snap-revision hello-world`
- **THEN** the revision in `stable` for the target architecture is fetched, as with `stable` given

#### Scenario: Closed risk follows down
- **WHEN** `edge` has nothing released for amd64, `beta` has revision 30, and the user runs `idiot assertion fetch snap-revision hello-world edge --arch amd64`
- **THEN** revision 30's `snap-revision` is fetched, and the summary says `edge` follows `beta`

#### Scenario: Nothing released for the architecture
- **WHEN** a snap has no release in any risk of `latest` for riscv64 and the user runs `idiot assertion fetch snap-revision <snap> --arch riscv64`
- **THEN** the command fails naming the snap, `latest/stable` and riscv64, suggesting `idiot store channels <snap>`, and fetches no assertion

#### Scenario: A revision by hash
- **WHEN** the user runs `idiot assertion fetch snap-revision` with the hex SHA3-384 of a snap the store has
- **THEN** the same `snap-revision` is fetched as with its base64url form

#### Scenario: Latest validation set
- **WHEN** the user runs `idiot assertion fetch validation-set acme/base-set` and the store holds sequences 1 to 3
- **THEN** sequence 3 is fetched

#### Scenario: Any type by its primary key
- **WHEN** the user runs `idiot assertion fetch serial brand-id=acme model=gw serial=1234`
- **THEN** that `serial` assertion is requested by its primary key

#### Scenario: Missing key
- **WHEN** the user runs `idiot assertion fetch model canonical`
- **THEN** the command fails saying a model is fetched by `<brand-id>/<model>`, and contacts nothing

#### Scenario: Unknown type
- **WHEN** the user runs `idiot assertion fetch nope x`
- **THEN** the command fails listing the assertion types it knows, and contacts nothing

#### Scenario: Not in the store
- **WHEN** the user runs `idiot assertion fetch account no-such-account`
- **THEN** the command fails saying the store has no `account` `no-such-account`, or doesn't show it to this credential

#### Scenario: No store active
- **WHEN** no store is active and the user runs `idiot assertion fetch store`
- **THEN** the command fails saying no store is active and to name a store ID, and contacts nothing

#### Scenario: Anonymous fetch
- **WHEN** no credential is active and the user runs `idiot assertion fetch account canonical`
- **THEN** Canonical's `account` assertion is fetched without credentials and summarised

#### Scenario: Unknown credential
- **WHEN** the user runs `idiot assertion fetch account canonical --cred nope` and no credential `nope` is saved
- **THEN** the command fails with `credentials 'nope' not found` and contacts nothing

#### Scenario: My own account
- **WHEN** the active credential `work` has the cached account `abcDEF123` and the user runs `idiot assertion fetch account`
- **THEN** the account assertion for `abcDEF123` is fetched, with no whoami request

#### Scenario: A key by name
- **WHEN** `snap keys` lists `brand-key` with SHA3-384 `Xy12…` and the user runs `idiot assertion fetch account-key brand-key`
- **THEN** the account-key with `public-key-sha3-384` `Xy12…` is fetched

#### Scenario: An unknown key name
- **WHEN** no local key and no listed signing key is named `nope`
- **THEN** `idiot assertion fetch account-key nope` fails before contacting the store, naming `snap keys` and `idiot store signing-keys`

#### Scenario: A brand by credential or store name
- **WHEN** credential `work` has the cached account `abcDEF123`, and saved store `iot` has the looked-up brand `SgO2EXiK`
- **THEN** `fetch model work/kiosk` fetches `brand-id=abcDEF123`, and `fetch model iot/nas` fetches `brand-id=SgO2EXiK`

## ADDED Requirements

### Requirement: Model Service models and signing keys
`idiot store models` SHALL print on stdout the models registered in the
active store's Model Service: one per line, sorted by name, with the
name and series. `idiot store signing-keys` SHALL print the Model
Service's signing keys the same way, with each key's name and SHA3-384.
- `--tsv` SHALL print the same fields tab-separated, with no heading.
- `--cred <name>` SHALL choose the account, as for other store queries.
- With the global store active, each SHALL fail saying the global store
  has no Model Service.

The brand looked up SHALL be the store's brand account, not its store ID.
The command SHALL record it with the saved store, so later lookups and
`fetch model <store>/…` need no store request.

The requests SHALL ask the Model Service only for the fields listed: a
model's name and series, and a key's name and SHA3-384. A model's API key
and the people who created or changed an entry SHALL never be requested,
printed or stored.

They SHALL record what they list for completion (see "Assertion keys from
the cache" in shell-completion).

A store whose brand has no Model Service SHALL fail saying so. A refused
token SHALL fail the same way as an expired one (see "The Model Service
token"). Both commands SHALL be host commands, SHALL change nothing in
the store, and SHALL never print a credential or token.

#### Scenario: Models listed
- **WHEN** store `IoTh4moam7vahMab9coo` (brand `SgO2EXiK2bwgtciB1mNjMYM6zcljwXZt`) is active, idiot has a valid Model Service token, and the user runs `idiot store models`
- **THEN** stdout lists each model's name and series, such as `iotdevice-model  16`, and nothing about API keys or creators

#### Scenario: Signing keys listed
- **WHEN** the user runs `idiot store signing-keys --tsv` for the same store
- **THEN** stdout has the line `serial-key<TAB>hQclOJhY…` with the key's whole SHA3-384

#### Scenario: Global store
- **WHEN** no store is active and the user runs `idiot store models`
- **THEN** it fails saying the global store has no Model Service, without contacting the store

### Requirement: The Model Service token
The Model Service lookups SHALL use a Model Service token kept per
account in `IDIOT_AUTH_DIR`. It SHALL be written atomically with mode
0600, with its expiry beside it, and SHALL never be printed, logged,
put in the environment or passed on a command line.

When the account has no token, or it has expired:
- **On a terminal,** the lookup SHALL log in for it: the same login card
  as `idiot auth add`, for the account's Ubuntu One login, asking for
  `store_admin` only and expiring after one day. That login SHALL be
  used at once to read the store's brand account and to get the token,
  and then SHALL be discarded, never saved as a credential.
- **Without a terminal,** the lookup SHALL fail saying a Model Service
  login needs a terminal and lasts 24 hours.

A token the Model Service refuses SHALL be removed, and the lookup SHALL
log in again as above. When the account isn't an admin of the store, the
lookup SHALL fail saying so. `idiot auth remove` SHALL remove the token
of a credential's account when no other saved credential has that
account, and `idiot doctor` SHALL check its mode as it checks
credentials.

#### Scenario: A login once a day
- **WHEN** the token expired yesterday and the user runs `idiot store models` on a terminal
- **THEN** the login card asks for the Ubuntu One login, the models are listed, and a new token is saved for the next 24 hours with no new credential in `idiot auth list`

#### Scenario: No terminal
- **WHEN** there is no token and `idiot store models` runs without a terminal
- **THEN** it fails saying a Model Service login needs a terminal, without contacting the store

#### Scenario: The token stays secret
- **WHEN** the token is saved
- **THEN** its file is mode 0600, and the token appears in no output, argument list or environment variable
