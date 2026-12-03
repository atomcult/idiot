## MODIFIED Requirements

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
