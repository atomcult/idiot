## MODIFIED Requirements

### Requirement: Saved stores
Stores SHALL be saved one per file in `IDIOT_STORES_DIR` (default
`$XDG_DATA_HOME/idiot/stores`), the file holding the store ID. Store names
SHALL be made of letters, digits, `-` and `_`.
`idiot store add <name> <store-id>` SHALL accept only such names, and
refuse an existing name. `idiot store use` and `idiot store remove` SHALL
reject any other name with the same invalid-name error before reading or
deleting anything. `idiot store remove <name>` SHALL delete a saved store;
when it is the active one (`IDIOT_ACTIVE_STORE`), it SHALL also queue the
unsets `idiot store unset` queues and say on stderr that the global store
is active. Under a shell wrapper too old to take them, removing the active
store SHALL fail before anything is deleted. `idiot store list` SHALL
print names and IDs on stderr, the active store marked `*`, or a hint when
none are saved; it uses only idiot's state. `idiot store list --tsv` SHALL
print the saved stores on stdout instead, one per line, as tab-separated
fields with no colour: `*` for the active store or empty, name, ID; with
none saved it SHALL print nothing on stdout.

`idiot store list --account [--tsv] [--cred <name>]` SHALL instead print on
stdout each store the account belongs to: its saved name when one has its
ID, its ID, its display name, and the account's roles (`admin`, `review`,
`view`, `access`), marking the active store. `--tsv` SHALL print the same
as tab-separated fields (active, saved name, ID, roles, display name).
When the account belongs to no store other than the global one, it SHALL
say so on stderr. `--cred` SHALL be refused without `--account`.

#### Scenario: Add
- **WHEN** the user runs `idiot store add staging abc123`
- **THEN** a store `staging` with ID `abc123` is saved

#### Scenario: Invalid name
- **WHEN** the user runs `idiot store add ../x abc123`
- **THEN** the command fails and nothing is written

#### Scenario: Duplicate
- **WHEN** `staging` exists and the user runs `idiot store add staging def456`
- **THEN** the command fails and the saved ID is unchanged

#### Scenario: Empty list
- **WHEN** no stores are saved and the user runs `idiot store list`
- **THEN** a hint to use `idiot store add` is printed

#### Scenario: The account's stores
- **WHEN** the account is an admin of `ce-team-test` and a viewer of `dsmr6`, `dsmr6` is active, and the user runs `idiot store list --account`
- **THEN** stdout lists both with their roles, `dsmr6` marked active

#### Scenario: Old name
- **WHEN** the user runs `idiot store roles --tsv`
- **THEN** stderr notes that it is now `idiot store list --account`, and stdout holds the same rows `idiot store list --account --tsv` prints

#### Scenario: Removing a credential through a store name
- **WHEN** credential `work` is saved and the user runs `idiot store remove ../auth/work`
- **THEN** the command fails with an invalid-name error and `work` is still saved

#### Scenario: A credential used as a store
- **WHEN** the user runs `idiot store use ../auth/work`
- **THEN** the command fails with an invalid-name error and `UBUNTU_STORE_ID` doesn't change

#### Scenario: Saved stores for scripts
- **WHEN** stores `staging` (`abc123`, active) and `prod` (`def456`) are saved and the user runs `idiot store list --tsv`
- **THEN** stdout is `*	staging	abc123` and `	prod	def456`, one per line, with no colour

#### Scenario: Removing the active store
- **WHEN** `staging` is active and the user runs `idiot store remove staging` through the shell wrapper
- **THEN** `staging` is deleted, `UBUNTU_STORE_ID` and `IDIOT_ACTIVE_STORE` are unset, and stderr says the global store is active

### Requirement: Activating a store
`idiot store use [<name>]` SHALL emit an export of `UBUNTU_STORE_ID` set to
the saved ID and an export of `IDIOT_ACTIVE_STORE` set to the store's
name, offering an fzf picker when no name is given (cancelling changes
nothing). `idiot store unset` SHALL emit unsets of `UBUNTU_STORE_ID` and
`IDIOT_ACTIVE_STORE`. `idiot store status` SHALL print on stdout the
active ID, or `global` when none is set, followed by a newline, in bold
only when stdout is a terminal.

#### Scenario: Use
- **WHEN** the user runs `idiot store use staging`
- **THEN** `UBUNTU_STORE_ID` is `abc123` and `IDIOT_ACTIVE_STORE` is `staging` in the current shell

#### Scenario: Unknown store
- **WHEN** the user runs `idiot store use nope`
- **THEN** the command fails with `store 'nope' not found`

#### Scenario: Back to the global store
- **WHEN** the user runs `idiot store unset`
- **THEN** `UBUNTU_STORE_ID` and `IDIOT_ACTIVE_STORE` are unset and `idiot store status` prints `global`

#### Scenario: Status in a script
- **WHEN** `staging` (`abc123`) is active and the user runs `id="$(idiot store status)"`
- **THEN** `id` is `abc123`, with no colour

### Requirement: Listing a store's snaps
`idiot store snaps` SHALL print on stdout the snaps in the active store,
one per line (name, then publisher and whether it is private), using the
store's full list when the account is an admin of the store and the
credential has `store_admin`. Otherwise it SHALL print the snaps in that
store that the account publishes or collaborates on, and say on stderr
that the list is partial and what the full list needs. With the global
store active it SHALL list the snaps the account publishes or collaborates
on there, without a partial-list note. The account's snaps name their
store only by display name, so when another store the account belongs to
has the same display name as the active one, stderr SHALL say that the
list may hold that store's snaps too. `--tsv` SHALL print tab-separated
fields; `--pick` SHALL open an fzf picker over the list and print only the
chosen name.

#### Scenario: Full list for an admin
- **WHEN** the account is an admin of the active store and the credential has `store_admin`
- **THEN** stdout lists every snap registered in or added to the store

#### Scenario: Partial list
- **WHEN** the account is a viewer of the active store
- **THEN** stdout lists only the snaps it publishes or collaborates on there, and stderr says the list is partial because the full list needs an admin with `store_admin`

#### Scenario: Picking a snap
- **WHEN** the user runs `idiot store check "$(idiot store snaps --pick)"` and picks `ce-dummy`
- **THEN** `store check` runs for `ce-dummy`

#### Scenario: Two stores with one display name
- **WHEN** the account is a viewer of stores `abc123` and `def456`, both named `Example Store`, and `abc123` is active
- **THEN** `idiot store snaps` says on stderr that the list may include the snaps of `def456`, which has the same name

## ADDED Requirements

### Requirement: Channels given to store commands
`idiot store check --channel <channel>` and `idiot store browse --channel
<channel>` SHALL read a channel as snapd does:
- a risk alone (`stable`, `candidate`, `beta`, `edge`) is
  `latest/<risk>`;
- a risk and a branch (`edge/fix`) is `latest/<risk>/<branch>`;
- any other name without a `/` is a track, `<track>/stable`;
- anything else is used as given.

In `store browse`, `*` alone SHALL keep matching any channel in the
`latest` track. The channel shown in a command's report SHALL be the one
it read.

#### Scenario: A bare track
- **WHEN** the user runs `idiot store check ce-dummy --channel 2.0`
- **THEN** the report checks `2.0/stable`

#### Scenario: A bare risk
- **WHEN** the user runs `idiot store check ce-dummy --channel edge`
- **THEN** the report checks `latest/edge`

#### Scenario: Browsing a track
- **WHEN** the user runs `idiot store browse --channel 2.0 --tsv`
- **THEN** only rows in `2.0/stable` are printed

### Requirement: Store query failures
`idiot store channels`, `idiot store tracks` and `idiot store metrics`
SHALL tell three failures apart when they ask the store about a snap:
- the store doesn't show the snap to the credential: fail with a message
  that the active store doesn't show it, suggesting `idiot store check
  <snap>`;
- the store rejected the credential: fail saying so, suggesting `idiot
  auth status`;
- any other store or network error: fail with the store's or the
  network's own message, never with the not-shown message.

`idiot store browse --search` SHALL fail on a store or network error with
the store's or network's message, as `idiot store search` does.

#### Scenario: Store unreachable
- **WHEN** the store can't be reached and the user runs `idiot store channels ce-dummy`
- **THEN** the command fails with the network error, and doesn't say the store doesn't show `ce-dummy`

#### Scenario: Tracks of a hidden snap
- **WHEN** the store doesn't show `nope` to the credential and the user runs `idiot store tracks nope`
- **THEN** the command fails saying the active store doesn't show `nope` to you, suggesting `idiot store check nope`

#### Scenario: Rejected credential
- **WHEN** the active credential has been revoked and the user runs `idiot store channels ce-dummy`
- **THEN** the command fails saying the store rejected the credential, suggesting `idiot auth status`

#### Scenario: Search failure in browse
- **WHEN** the store answers a search with an error and the user runs `idiot store browse --search hello`
- **THEN** the command fails with the store's message
