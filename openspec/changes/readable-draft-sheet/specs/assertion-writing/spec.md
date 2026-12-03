## MODIFIED Requirements

### Requirement: Defaults from the environment
The writer SHALL default:
- `authority-id`, `brand-id` (model, system-user) and `account-id`
  (validation set) to the account ID behind the credential (the active
  one, or `--cred <name>`);
- `series` to `16`;
- a model's `architecture` to `--arch`, else `UBUNTU_STORE_ARCH`, else the
  host's;
- a model's `store` to `UBUNTU_STORE_ID`, leaving `store` out when the
  global store is active;
- `timestamp` (model, validation set) to the current UTC time;
- a system-user's `since` to one hour before the current UTC time (so a
  device whose clock is a little behind still accepts it), and `until`
  to one day after `since` (see "System-user validity").

With no credential it SHALL still work, without account defaults: those
headers SHALL be asked for, or be required with `--set` when there is no
terminal. A credential SHALL be used only to read the account ID and to
see the store as that account does. For a saved credential that has a
cached account (from `idiot auth status`) and hasn't expired, the writer
SHALL take the account ID from the cache without asking the store;
otherwise it SHALL ask the store.

The writer SHALL offer the saved credentials' accounts for `brand-id`
(model, system-user) and `account-id` (validation set): in the draft sheet
as a menu (see "The draft sheet"), and in plain mode on a terminal, when
more than one credential is saved, as a picker that also accepts a typed
account ID, with the active credential's account first. Every saved
credential that hasn't expired SHALL be listed, each with its own
credential and store, even when two belong to the same account. A
credential whose account is only known from a stale cache (see `idiot
auth list --tsv`) SHALL be offered marked `not checked`; one whose account
isn't known at all SHALL be listed as `account unknown` with the reason
the store gave, and SHALL NOT be choosable. Expired credentials SHALL NOT
be offered in plain mode. When the active credential's account is only
known from a stale cache and the store can't say, the writer SHALL use
the stale account as the default, saying on stderr that it wasn't
checked. When the account picked belongs to a
saved credential other than the one in use, the writer SHALL use that
credential for its store lookups from then on, say so on stderr, look up
again when writing the snaps already looked up, and warn when that
credential is paired with a different store from the active one.

`authority-id` SHALL NOT be asked for in plain mode: it SHALL be the
given value (`--set`, or read from the file being edited), else equal to
`brand-id` (model, system-user) or `account-id` (validation set). When
`brand-id` changes and `authority-id` was equal to it and wasn't given
with a different value, `authority-id` SHALL change with it. This SHALL
also hold when editing a file whose `authority-id` equals its `brand-id`
(or `account-id`).

#### Scenario: Brand from the credential
- **WHEN** the active credential belongs to account `abcDEF123` and the user runs `idiot assertion new model`
- **THEN** the `brand-id` prompt defaults to `abcDEF123`, `authority-id` isn't asked for, and the model's `authority-id` is `abcDEF123`

#### Scenario: Brand store active
- **WHEN** `UBUNTU_STORE_ID` is `acme-store-id` and the user writes a model accepting the defaults
- **THEN** the model's `store` header is `acme-store-id`

#### Scenario: Global store active
- **WHEN** no store is active and the user writes a model accepting the defaults
- **THEN** the model has no `store` header

#### Scenario: Cached account
- **WHEN** the active credential `work` has a cached account `abcDEF123`, hasn't expired, and the user runs `idiot assertion new model`
- **THEN** `brand-id` defaults to `abcDEF123` without a `whoami` request to the store

#### Scenario: Another saved login as the brand
- **WHEN** credentials `work` (account `abcDEF123`, active) and `acme` (account `xyzACME99`) are saved, and the user picks `xyzACME99` for `brand-id` in a model's sheet
- **THEN** `brand-id` and `authority-id` are both `xyzACME99`, stderr says the store lookups use `acme`, and the snaps are looked up with `acme` when writing

#### Scenario: Authority given separately
- **WHEN** the user runs `idiot assertion new model --set authority-id=canonical` and then picks another account for `brand-id`
- **THEN** `authority-id` stays `canonical`

#### Scenario: Two logins for one account
- **WHEN** credentials `lauren` and `admin` are both saved for account `614iAngR4rHH2bVbZO4LNL85289fPJkG`, and the user opens the menu for `brand-id`
- **THEN** both are listed with that account, each with its own credential and store

#### Scenario: An account that can't be looked up
- **WHEN** credential `admin` has no cached account and the store refuses it while the menu for `brand-id` is open
- **THEN** `admin` is listed dim as `account unknown` with `rejected`, and can't be chosen

#### Scenario: A stale account offered
- **WHEN** credential `work` was saved again after its account `abcDEF123` was cached, and the store can't be asked
- **THEN** the menu offers `abcDEF123` for `work`, marked `not checked`

#### Scenario: A short-lived system-user by default
- **WHEN** at 2026-12-03T10:00:00Z the user runs `idiot assertion new system-user` and accepts the defaults
- **THEN** the draft's `since` is `2026-12-03T09:00:00Z` and its `until` is `2026-12-04T09:00:00Z`

#### Scenario: Authority follows when editing
- **WHEN** the user runs `idiot assertion edit kiosk.json`, whose `brand-id` and `authority-id` are both `abcDEF123`, and picks `xyzACME99` for `brand-id`
- **THEN** `authority-id` is `xyzACME99` too

## ADDED Requirements

### Requirement: Readable values in the draft sheet
The draft sheet SHALL show values for a person to read, and SHALL write
them exactly as the assertion needs them.

Times (a system-user's `since` and `until`, and a `timestamp`):
- A row SHALL show the time as `<weekday> <day> <month> <year>, <hh:mm>
  UTC` (for example `Fri 4 Dec 2026, 09:00 UTC`), adding `:ss` only when
  the seconds aren't zero. A row too narrow for it SHALL drop the
  weekday and comma (`4 Dec 2026 09:00 UTC`).
- The side pane SHALL show the exact RFC 3339 value for the highlighted
  time.
- Typing a time SHALL still accept what it accepted before. The written
  draft SHALL hold RFC 3339 times.

Accounts (`brand-id`, `authority-id`, `account-id`):
- A row SHALL add a dim note with the account's store username and the
  saved credential it belongs to (`lauren-brock (work)`), when a saved
  credential's cached account status has that account. Several
  credentials for one account SHALL be named together (`lauren-brock
  (work, admin)`).
- An account ID that no saved credential's cached status has SHALL be
  noted `not a saved login`.
- The account menu SHALL show each account's username beside its ID.
- The names SHALL come only from cached account status, with no store
  request of their own.

`authority-id`:
- While `authority-id` equals the type's account header (`brand-id`, or
  `account-id` for a validation set or confdb schema) and wasn't given
  with `--set`, its row SHALL show `same as brand-id` (or `same as
  account-id`) as its value, dim, with the ID in the side pane. It
  SHALL follow that header when it changes (see "Defaults from the
  environment").
- Enter on `authority-id` SHALL offer `same as <header>` first, then
  the saved accounts. Picking another account SHALL unlink it until
  `same as <header>` is picked again.

#### Scenario: A readable until
- **WHEN** a system-user's `until` is `2026-12-04T09:00:00Z`, on a terminal wide enough for it
- **THEN** its row shows `Fri 4 Dec 2026, 09:00 UTC` (`4 Dec 2026 09:00 UTC` on a narrower one), the side pane shows `2026-12-04T09:00:00Z`, and the written draft has `"until": "2026-12-04T09:00:00Z"`

#### Scenario: Seconds shown only when set
- **WHEN** a model's `timestamp` is `2026-12-03T17:30:22Z`, on a wide terminal
- **THEN** its row shows `Thu 3 Dec 2026, 17:30:22 UTC`

#### Scenario: Whose account
- **WHEN** saved credentials `work` and `admin` both have cached account `abcDEF123` with username `lauren-brock`, and the draft's `brand-id` is `abcDEF123`
- **THEN** the `brand-id` row notes `lauren-brock (work, admin)`

#### Scenario: An unknown account
- **WHEN** the draft's `brand-id` is `zzz999` and no saved credential has that account cached
- **THEN** the `brand-id` row notes `not a saved login`

#### Scenario: Authority shown as linked
- **WHEN** a new model's `brand-id` and `authority-id` are both `abcDEF123`
- **THEN** the `authority-id` row shows `same as brand-id`

#### Scenario: Unlinking and linking again
- **WHEN** the user picks account `canonical` for `authority-id`, then changes `brand-id`, then picks `same as brand-id` for `authority-id`
- **THEN** `authority-id` stays `canonical` while `brand-id` changes, and afterwards equals the new `brand-id` and follows it again

#### Scenario: Given authority not linked
- **WHEN** the user runs `idiot assertion new model --set authority-id=abcDEF123` and the brand is also `abcDEF123`
- **THEN** the `authority-id` row shows `abcDEF123` marked given, and it doesn't follow a later `brand-id` change
