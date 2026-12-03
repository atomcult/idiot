# auth Specification

## Purpose

Saving named Snap Store credentials and switching the current shell between
them, so store tooling (snapcraft, snap store APIs) acts as the chosen
account.

## Requirements

### Requirement: Credential storage
Credentials SHALL be stored one per file, named after the credential, in
`IDIOT_AUTH_DIR` (default `$XDG_DATA_HOME/idiot/auth`, falling back to
`~/.local/share/idiot/auth`). `idiot auth list` SHALL print the saved
credential names on stderr, each followed by its expiry (`expires in <N>d`,
`expires in <N>h`, `expires in <1h`, `expired`, or `expiry unknown`) read
from the expiry record without contacting the network, then the store it
belongs to: the saved store's name when one has its ID, else the store ID,
`global` for the global store, or `any store` for a credential marked for
any store or with no recorded pairing. It SHALL print nothing when there
are none.

`idiot auth list --tsv` SHALL instead print one line per saved credential
on stdout, with tab-separated fields: the name, the account ID from the
cached account status (empty when none is cached), the paired store ID
(empty for the global store, `*` for any store or no recorded pairing),
the expiry as Unix time (empty when unknown), and how sure the account ID
is: empty when it comes from a cache newer than the credential or was
just fetched, `stale` when it comes from a cache older than the
credential (the credential was saved again since, so it may be another
account's), or, with `--fetch`, why the store couldn't say: `rejected`
when the store refused the credential, `store error` when the store
couldn't be asked. A stale cached account SHALL be printed rather than
left empty. It SHALL NOT contact the store, unless `--fetch` is also
given: then, for each unexpired credential with no cached account or a
stale one, one at a time, it SHALL ask the store for the account, cache
it as `idiot auth status` does, and print it; when the store can't say,
a stale account SHALL still be printed, with the reason in the fifth
field. A sixth field SHALL hold the account's store username from the
same cached account status, or be empty when none is cached. No
credential SHALL ever be printed.

#### Scenario: Listing credentials
- **WHEN** credentials `work` and `personal` are saved and the user runs `idiot auth list`
- **THEN** both names are printed on stderr, one per line, each with its expiry and its store

#### Scenario: Expired credential listed
- **WHEN** the saved credential `old` expired last week
- **THEN** `idiot auth list` shows `old` marked `expired`

#### Scenario: Stores listed
- **WHEN** credential `ci` is paired with store ID `abc123`, saved as store `staging`; `work` with the global store; `personal` is marked for any store; and `old` has no pairing
- **THEN** `idiot auth list` shows `staging` for `ci`, `global` for `work`, and `any store` for `personal` and `old`

#### Scenario: Custom directory
- **WHEN** `IDIOT_AUTH_DIR` is set
- **THEN** credentials are read from and written to that directory

#### Scenario: Listing for scripts
- **WHEN** credential `work` has a cached account `abcDEF123`, is paired with the global store and expires at 1798761600, and the user runs `idiot auth list --tsv`
- **THEN** stdout has the line `work<TAB>abcDEF123<TAB><TAB>1798761600<TAB><TAB>`, followed by the cached username when the cache has one, and nothing is printed on stderr

#### Scenario: Fetching missing accounts
- **WHEN** credential `ci` has no cached account and the user runs `idiot auth list --tsv --fetch`
- **THEN** the store is asked for `ci`'s account once, the answer is cached, and `ci`'s line has the account ID

#### Scenario: A stale cached account
- **WHEN** credential `work` was saved again after its account `abcDEF123` was cached, and the user runs `idiot auth list --tsv`
- **THEN** `work`'s line has `abcDEF123` as its account and `stale` as its fifth field, and the store isn't asked

#### Scenario: A lookup that fails
- **WHEN** credential `admin` has no cached account, the store refuses it, and the user runs `idiot auth list --tsv --fetch`
- **THEN** `admin`'s line has an empty account and `rejected` as its fifth field, and nothing is cached

#### Scenario: The username for scripts
- **WHEN** credential `work`'s cached account status has the account `abcDEF123` with username `lauren-brock`, and the user runs `idiot auth list --tsv`
- **THEN** `work`'s line ends with the field `lauren-brock`

### Requirement: Creating a credential
`idiot auth add <name>` SHALL create a new store credential without
snapcraft. It SHALL ask on the terminal for the Ubuntu One email and
password (the password never echoed or drawn), and for a one-time
password only when the account requires two-factor authentication.

On a terminal that can hold it, it SHALL ask in the login card (see
terminal-ui, "Inline cards"), which shows the credential's name, its
store, and the values below, each editable before logging in:
- the permissions as a checklist;
- the snaps and channels as comma-separated lists;
- the expiry, as `<N>d` or an ISO 8601 date or date/time.

In the card, the password SHALL be shown only as one dot per character. A
login the store refuses SHALL be said in the card, keeping the email and
clearing the password (or the one-time password) for another try; after
the third refusal, or when the user cancels, it SHALL save nothing and
exit non-zero. Elsewhere (`IDIOT_UI=plain`, or a terminal the card can't
use) it SHALL ask with line prompts as before, and with `--permissions`
and no value it SHALL offer the permissions in a picker.

The credential SHALL carry:
- the permissions given by `--permissions <list>`, or picked interactively
  with `--permissions` and no value, defaulting to `package_access`,
  `package_manage`, `package_metrics`, `package_push`, `package_register`,
  `package_release` and `package_update`;
- the snaps given by `--snaps <list>` and channels given by
  `--channels <list>`, unrestricted by default;
- the expiry given by `--expires` as an ISO 8601 date/time or `<N>d` days
  from now, defaulting to one year from now.
It SHALL refuse a name that already exists, an expiry in the past, or an
unknown permission, before prompting; in the card, an expiry in the past
or one it can't read SHALL be refused where it is typed. It SHALL save
nothing if the login fails, and SHALL never print, draw or log the
password, the one-time password or the credential.

#### Scenario: New credential
- **WHEN** the user runs `idiot auth add work` and enters valid credentials
- **THEN** a credential named `work` is saved with the default permissions, no snap or channel restriction and a one-year expiry, and a confirmation is printed on stderr

#### Scenario: Scoped credential
- **WHEN** the user runs `idiot auth add ci --permissions package_push,package_release --snaps my-gadget --channels edge --expires 30d`
- **THEN** `idiot auth status` for `ci` lists only those two permissions, the `edge` channel, and an expiry 30 days out

#### Scenario: Permission picker
- **WHEN** the user runs `IDIOT_UI=plain idiot auth add ci --permissions` and selects two permissions in the picker
- **THEN** the credential carries exactly those two permissions

#### Scenario: Two-factor account
- **WHEN** the account has two-factor authentication enabled
- **THEN** the user is asked for a one-time password after the password, and the credential is saved once it is accepted

#### Scenario: Failed login
- **WHEN** the store rejects the email or password three times
- **THEN** the store's error message is shown each time, no credential file is created, and the exit status is non-zero

#### Scenario: Existing name
- **WHEN** a credential named `work` exists and the user runs `idiot auth add work`
- **THEN** the command fails telling the user to remove it first, without prompting

#### Scenario: Expiry in the past
- **WHEN** the user runs `idiot auth add ci --expires 2020-01-01`
- **THEN** the command fails before prompting and saves nothing

#### Scenario: snapcraft not installed
- **WHEN** snapcraft is not installed
- **THEN** `idiot auth add` and `idiot auth status` still work

#### Scenario: The login card
- **WHEN** the user runs `idiot auth add work` on an 80×24 terminal
- **THEN** a card titled with the credential's name shows the active store, the default permissions, no snap or channel restriction, an expiry a year out, and the email and password fields

#### Scenario: Another try
- **WHEN** the user types the wrong password in the card and Ubuntu One refuses it
- **THEN** the card says so, the email is still filled in, the password field is empty and has the focus, and nothing is saved yet

#### Scenario: Permissions in the card
- **WHEN** the user unticks `package_register` in the card's checklist and logs in
- **THEN** the credential carries the other six default permissions, and `idiot auth status` lists them

#### Scenario: Expiry typed in the card
- **WHEN** the user types `30d` for the expiry in the card
- **THEN** the card shows the date 30 days out, and the saved credential and its expiry record carry it

#### Scenario: Two-factor in the card
- **WHEN** the account has two-factor authentication enabled and the user logs in from the card
- **THEN** a one-time password field appears only after Ubuntu One asks for it, and the credential is saved once it is accepted

#### Scenario: Plain prompts under script
- **WHEN** the user runs `idiot auth add ci` under `script` with its output going to a file
- **THEN** no card is drawn and `Email:` is asked on a line, as before

### Requirement: A Model Service token at login
When `idiot auth add` logs in with `store_admin` among the permissions,
it SHALL also get a Model Service token for the account at once, while
the login is fresh enough to exchange, and save it as "The Model Service
token" in the store spec describes.

Getting the token SHALL NOT fail the command. If the exchange fails, the
credential SHALL still be saved, with a warning on stderr saying Model
Service lookups will ask for their own login.

A credential without `store_admin` SHALL get no token, and nothing SHALL
be said about it.

#### Scenario: Token with store_admin
- **WHEN** the user runs `idiot auth add ce-admin --permissions store_admin,package_access` and logs in
- **THEN** the credential is saved, and `idiot store models` within the next 24 hours needs no login

#### Scenario: Exchange refused
- **WHEN** the exchange fails during `idiot auth add ce-admin --permissions store_admin`
- **THEN** the credential is still saved, and stderr warns that Model Service lookups will ask for their own login

#### Scenario: No store_admin
- **WHEN** the user runs `idiot auth add work` with the default permissions
- **THEN** no Model Service token is requested

### Requirement: Importing and exporting
`idiot auth import <name> <file>` SHALL copy an existing credential file in
under `<name>`, and SHALL fail with its usage when either argument is
missing, and refuse an existing name or a missing file.
`idiot auth export [<name>] [-f <file>]` SHALL output a saved credential, to
`<file>` when given and otherwise to stdout; without a name it SHALL offer an
fzf picker.

#### Scenario: Import
- **WHEN** the user runs `idiot auth import ci ./ci.cred`
- **THEN** a credential named `ci` with the file's contents is saved

#### Scenario: Import missing file
- **WHEN** the user runs `idiot auth import ci ./missing`
- **THEN** the command fails with `file not found`

#### Scenario: Import missing argument
- **WHEN** the user runs `idiot auth import ci`
- **THEN** the command fails with `usage: idiot auth import <name> <file>` and saves nothing

#### Scenario: Export to file
- **WHEN** the user runs `idiot auth export ci -f out.cred`
- **THEN** `out.cred` holds the credential and a confirmation is printed on stderr

### Requirement: Activating a credential
`idiot auth use [<name>]` SHALL emit exports setting `UBUNTU_STORE_AUTH`
and `SNAPCRAFT_STORE_CREDENTIALS` to the credential's contents and
`IDIOT_ACTIVE_CRED` to its name, and SHALL emit an export of
`IDIOT_CRED_EXPIRES` (the expiry as Unix time) when the credential's
expiry is known, or an unset of it when not. When the credential has
expired or expires within the warning window it SHALL say so on stderr
(and still activate it). Without a name it SHALL offer an fzf picker whose
preview shows each credential's account status; under the snap, where the
picker runs confined, the preview SHALL show only cached status (as
`auth status --cached`) and never contact the store. Cancelling the picker
SHALL change nothing. `idiot auth unset` SHALL emit unsets for all four
variables.

#### Scenario: Login by name
- **WHEN** the user runs `idiot auth use work` through the shell wrapper
- **THEN** `UBUNTU_STORE_AUTH`, `SNAPCRAFT_STORE_CREDENTIALS` and `IDIOT_ACTIVE_CRED` are set in the current shell, and `IDIOT_CRED_EXPIRES` holds its expiry

#### Scenario: Login with unknown expiry
- **WHEN** idiot is installed as a snap and the user activates a credential with no expiry record
- **THEN** the credential is activated and `IDIOT_CRED_EXPIRES` is unset

#### Scenario: Login to an expiring credential
- **WHEN** the credential `work` expires in 2 days and the user runs `idiot auth use work`
- **THEN** it is activated and stderr says it expires in 2d

#### Scenario: Unknown credential
- **WHEN** the user runs `idiot auth use nope`
- **THEN** the command fails with `credentials 'nope' not found` and no variables change

#### Scenario: Picker cancelled
- **WHEN** the user runs `idiot auth use` and cancels the picker
- **THEN** the command exits zero and no variables change

#### Scenario: Logout
- **WHEN** the user runs `idiot auth unset`
- **THEN** `UBUNTU_STORE_AUTH`, `SNAPCRAFT_STORE_CREDENTIALS`, `IDIOT_ACTIVE_CRED` and `IDIOT_CRED_EXPIRES` are unset

#### Scenario: Picker preview under the snap
- **WHEN** idiot is installed as a snap and the user runs `idiot auth use` with a credential whose status was never fetched
- **THEN** its preview says the status hasn't been fetched yet, and nothing contacts the store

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

### Requirement: Credential format compatibility
Credentials created by idiot SHALL be in the format `snapcraft export-login`
produces, usable as `SNAPCRAFT_STORE_CREDENTIALS` by snapcraft and as
`UBUNTU_STORE_AUTH` by snapd's image tooling (`snap download`,
`snap prepare-image`, `ubuntu-image`), and credentials exported by
snapcraft SHALL work with every `idiot auth` command. `idiot auth add`
SHALL save the root and discharge macaroons as the store and Ubuntu One
returned them, and no credential idiot writes SHALL contain base64 padding
(`=`) in either macaroon.

#### Scenario: idiot credential used by snapcraft
- **WHEN** a credential made by `idiot auth add` is activated with `idiot auth use`
- **THEN** `snapcraft whoami` reports the same account

#### Scenario: idiot credential used by snapd
- **WHEN** a credential made by `idiot auth add` for an account with access to brand store `ce-team-test` is activated with that store active
- **THEN** `snap download ce-dummy` downloads the snap instead of failing with a 404

#### Scenario: No padding
- **WHEN** `idiot auth add` saves a credential
- **THEN** neither of its macaroons ends in `=`

#### Scenario: snapcraft credential used by idiot
- **WHEN** a file from `snapcraft export-login` is imported with `idiot auth import`
- **THEN** `idiot auth status` for it shows the account details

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

### Requirement: Private credential files
The credentials directory SHALL be accessible only by its owner (0700) and
every credential file idiot writes, including the target of
`auth export -f`, SHALL be readable and writable only by its owner (0600),
regardless of the source file's mode or the user's umask.

#### Scenario: Import from a world-readable file
- **WHEN** the user imports a credential from a file with mode 0664
- **THEN** the saved credential has mode 0600

#### Scenario: Export to a file
- **WHEN** the user runs `idiot auth export ci -f out.cred`
- **THEN** `out.cred` has mode 0600

### Requirement: Renewed credentials are kept
When the store asks for a credential's discharge to be renewed and
Ubuntu SSO gives a new one, idiot SHALL save the renewed credential to
the saved credential file it was read from, so later commands don't
renew again. The saved file SHALL:
- change only in its discharge macaroon;
- be replaced atomically, by writing a new file in the same directory
  and renaming it over the old one, so a reader never sees a partial
  credential, and two commands renewing at once leave one whole
  credential;
- keep its modification time, so a cached account status stays current.

A saved file SHALL NOT be written when no renewal happened, when the
renewal failed, or when the credential in use didn't come from it.

The active credential (`UBUNTU_STORE_AUTH`) SHALL be matched with the
saved file `IDIOT_ACTIVE_CRED` names. When that file holds the same root
macaroon, idiot SHALL use the file's credential for the request, and
save a renewal to it. When it holds a different root macaroon, or there
is no such file, idiot SHALL use `UBUNTU_STORE_AUTH` as it is and SHALL
NOT read or write any saved file.

No part of a credential SHALL be printed, logged, or passed on a command
line while doing so.

#### Scenario: A renewal saved
- **WHEN** saved credential `work`'s discharge has lapsed and the user runs `idiot store list --cred work`
- **THEN** the listing succeeds, `work`'s file holds the renewed discharge with mode 0600 and its old modification time, and a second `idiot store list --cred work` doesn't contact Ubuntu SSO

#### Scenario: The active credential
- **WHEN** `idiot auth use work` was run, `work`'s discharge has lapsed, and the user runs `idiot store list`
- **THEN** the renewed credential is saved to `work`'s file, and the next `idiot store list` in that shell uses it without contacting Ubuntu SSO

#### Scenario: Set by hand
- **WHEN** `IDIOT_ACTIVE_CRED` is `work` but `UBUNTU_STORE_AUTH` holds another account's credential, and the store asks for a renewal
- **THEN** the renewal is used for that command only, and `work`'s file isn't read or changed

#### Scenario: A failed renewal
- **WHEN** the store asks for a renewal and Ubuntu SSO refuses it
- **THEN** the command reports the credential rejected and the saved file is unchanged

#### Scenario: The account cache stays current
- **WHEN** `work`'s account was cached, then a command renews and saves `work`'s credential, and the user runs `idiot auth list --tsv`
- **THEN** `work`'s line has its account with an empty fifth field (not `stale`)

### Requirement: Credential store pairing
idiot SHALL record, per saved credential, the store the credential belongs
to: a store ID, the global store, or any store. `idiot auth add <name>`
SHALL record the store active when it saves the credential
(`UBUNTU_STORE_ID`, or global when unset), or any store with `--any`, and
name it in its confirmation. `idiot auth bind [<name>]` SHALL record the
active store for the named credential, or for the active credential when no
name is given, failing when there is neither, and print the pairing on
stderr; with `--any` it SHALL record any store instead. `idiot auth import`
SHALL record no pairing. A credential marked for any store, or with no
recorded pairing, SHALL be treated as belonging to every store. The record
SHALL hold no credential contents, and SHALL live with the credential under
`IDIOT_AUTH_DIR` without appearing as a credential in `idiot auth list` or
any credential picker.

#### Scenario: Pairing at creation
- **WHEN** `UBUNTU_STORE_ID` is `abc123` and the user runs `idiot auth add ci` and logs in
- **THEN** credential `ci` is paired with store `abc123`, and the confirmation names that store

#### Scenario: Global at creation
- **WHEN** `UBUNTU_STORE_ID` is unset and the user runs `idiot auth add work`
- **THEN** credential `work` is paired with the global store

#### Scenario: Any store at creation
- **WHEN** `UBUNTU_STORE_ID` is `abc123` and the user runs `idiot auth add --any personal` and logs in
- **THEN** credential `personal` is marked for any store, and the confirmation says so

#### Scenario: Re-pairing
- **WHEN** credential `ci` is active and paired with the global store, `UBUNTU_STORE_ID` is `abc123`, and the user runs `idiot auth bind`
- **THEN** `ci` is paired with `abc123`

#### Scenario: Marking for any store
- **WHEN** credential `personal` is paired with the global store and the user runs `idiot auth bind --any personal`
- **THEN** `personal` is marked for any store, and stderr says so

#### Scenario: Back to one store
- **WHEN** credential `personal` is marked for any store, `UBUNTU_STORE_ID` is `abc123`, and the user runs `idiot auth bind personal`
- **THEN** `personal` is paired with `abc123`

#### Scenario: Nothing to bind
- **WHEN** no credential is active and the user runs `idiot auth bind` or `idiot auth bind --any`
- **THEN** the command fails with its usage and records nothing

#### Scenario: Imported credential
- **WHEN** the user imports a credential with `idiot auth import`
- **THEN** it has no pairing and no command warns about its store

#### Scenario: Listing unaffected
- **WHEN** credential `ci` has a pairing and the user runs `idiot auth list`
- **THEN** only `ci` is listed

### Requirement: Store mismatch warning
When the active credential (`IDIOT_ACTIVE_CRED`) is paired with a store
other than the active one (`UBUNTU_STORE_ID`, or global when unset),
`idiot status`, `idiot auth use`, `idiot store use`, `idiot store unset`,
`idiot profile use` and `idiot profile save` SHALL print a warning on
stderr naming the credential, the store it is paired with and the active
store (by saved store name where one matches, else by ID), and how to
switch store, re-pair with `idiot auth bind`, or mark it for any store with
`idiot auth bind --any`. For commands that change the environment the check
SHALL use the settings as they are after the command. The warning SHALL NOT
change the exit status, what is exported or unset, or stdout, and SHALL
never contact the network. No warning SHALL be printed when the credential
is marked for any store, has no pairing, or no named credential is active.

#### Scenario: Login into the wrong store
- **WHEN** credential `ci` is paired with store `staging` (`abc123`), `UBUNTU_STORE_ID` is unset, and the user runs `idiot auth use ci`
- **THEN** `ci` is activated, the command exits zero, and stderr warns that `ci` belongs to `staging` while the global store is active, suggesting `idiot store use staging`, `idiot auth bind ci` and `idiot auth bind --any ci`

#### Scenario: Matching store
- **WHEN** credential `ci` is paired with `abc123` and the user runs `idiot auth use ci` with `UBUNTU_STORE_ID` `abc123`
- **THEN** no warning is printed

#### Scenario: Any-store credential in a brand store
- **WHEN** credential `personal` is marked for any store and the user runs `idiot store use dsmr6`, `idiot auth use personal` and `idiot status`
- **THEN** none of them prints a store mismatch warning

#### Scenario: Unpaired credential
- **WHEN** the active credential has no pairing
- **THEN** no command prints a store mismatch warning

### Requirement: Credential expiry record
idiot SHALL record when each saved credential expires, without the
network where possible: the earliest expiry among the credential's
macaroon caveats (root and discharge), or, when the caveats carry none,
the expiry the store reports for it. `idiot auth add` and
`idiot auth import` SHALL record it when they save a credential;
`idiot auth status` SHALL record it for the active named credential when
no record exists; `idiot auth use` SHALL record it when no record exists
and idiot is not installed as a snap. The record SHALL live in
`IDIOT_AUTH_DIR`, SHALL be readable and writable only by its owner, SHALL
hold no part of the credential, and SHALL NOT appear as a credential in
`auth list` or any picker. Reading the expiry SHALL NOT print, log or pass
on the command line any part of the credential. A credential whose expiry
cannot be read SHALL still be saved, with its expiry unknown.

#### Scenario: Recorded at creation
- **WHEN** the user runs `idiot auth add ci --expires 30d` and the login succeeds
- **THEN** `idiot auth list` shows `ci` expiring in 30 days (or 29 days and some hours) without contacting the store

#### Scenario: Recorded on import
- **WHEN** the user imports a `snapcraft export-login` file that expires on 2027-03-01
- **THEN** the credential's expiry is recorded as 2027-03-01 without contacting the store

#### Scenario: Earliest caveat wins
- **WHEN** a credential's root macaroon expires on 2027-11-09 and its discharge on 2027-05-01
- **THEN** its recorded expiry is 2027-05-01

#### Scenario: Unreadable expiry
- **WHEN** the user imports a file that is not a store credential
- **THEN** it is still saved, a message on stderr says its expiry is unknown, and `idiot auth list` shows `expiry unknown` for it

#### Scenario: Secret stays secret
- **WHEN** the expiry of any credential is read or recorded
- **THEN** no part of the credential appears on stdout, stderr, in the process list, or in the record file

#### Scenario: Private record
- **WHEN** an expiry record is written under a umask of 022
- **THEN** the record file has mode 0600

### Requirement: Expiry warning
When the active credential's expiry is known and it has expired, or
expires within `IDIOT_CRED_WARN_DAYS` days (default 7; `0` disables this
early warning but not the expired one; a value that is not a non-negative
integer means 7), the first command dispatched each day (excluding help,
version, status, prompt and init) SHALL print one warning on stderr naming
the credential and how long it has left or that it has expired, before the
command's own output. The warning SHALL be shown at most once per
credential per calendar day (UTC) across all the user's shells, SHALL NOT
change the command's exit status, output or eval file, and SHALL NOT
contact the network.

#### Scenario: Expiring soon
- **WHEN** the active credential `work` expires in 3 days and the user runs `idiot store list` for the first time today
- **THEN** stderr starts with a warning that `work` expires in 3d, and the store list follows

#### Scenario: Only once a day
- **WHEN** the user then runs `idiot store list` again, in the same or another shell
- **THEN** no expiry warning is printed

#### Scenario: Expired
- **WHEN** the active credential expired yesterday and the user runs any counted command
- **THEN** the first such command today warns that it has expired and suggests `idiot auth add`

#### Scenario: Window configured
- **WHEN** `IDIOT_CRED_WARN_DAYS` is `30` and the active credential expires in 20 days
- **THEN** the warning is shown; with the default it is not

#### Scenario: Early warning disabled
- **WHEN** `IDIOT_CRED_WARN_DAYS` is `0` and the active credential expires in 2 days
- **THEN** no warning is shown

#### Scenario: Expiry unknown
- **WHEN** the active credential has no expiry record
- **THEN** no warning is shown

### Requirement: Repairing padded credentials
When `idiot auth use`, `idiot profile use` or `idiot auth export` uses a
saved credential whose root or discharge macaroon has base64 padding, it
SHALL first rewrite the saved file without the padding, keeping the file
private, and print on stderr that the credential was repaired. It SHALL
then use the repaired credential: what `auth use` and `profile use`
export, and what `auth export` outputs. The repair SHALL change nothing
else in the credential, SHALL never contact the network, and SHALL never
print the credential or pass it as a command argument. A credential
without padding SHALL be left untouched, with nothing printed. When the
idiot-store helper is missing, the command SHALL use the credential as
saved and warn that it could not be checked.

#### Scenario: Repaired on login
- **WHEN** the saved credential `work` has a padded root macaroon and the user runs `idiot auth use work`
- **THEN** the saved file no longer has the padding, stderr says `work` was repaired, and `UBUNTU_STORE_AUTH` and `SNAPCRAFT_STORE_CREDENTIALS` hold the repaired credential

#### Scenario: Unpadded credential untouched
- **WHEN** the saved credential `ci` has no padding and the user runs `idiot auth use ci`
- **THEN** the file is unchanged and no repair message is printed

#### Scenario: Repaired on export
- **WHEN** the saved credential `work` is padded and the user runs `idiot auth export work -f out.cred`
- **THEN** both the saved file and `out.cred` hold the repaired credential

#### Scenario: Private after repair
- **WHEN** a credential is repaired
- **THEN** its file is still readable and writable only by its owner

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
