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
- **THEN** the command fails as an unknown subcommand, with no note about a new name and nothing on stdout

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
