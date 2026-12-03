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
`brand-id` changes and `authority-id` was equal to it and wasn't given,
`authority-id` SHALL change with it.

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

## ADDED Requirements

### Requirement: System-user validity
A system-user's `until` SHALL be settable as a length after `since`
as well as a time. A length SHALL be a whole number followed by `m`
(minutes), `h` (hours), `d` (days) or `w` (weeks), such as `90m`, `8h`,
`3d` or `2w`. The writer SHALL always write `since` and `until` as
RFC 3339 UTC times. Lengths are only a way of entering them.

Where `until` is entered, the writer SHALL accept:
- a length, counted from `since`;
- a date (`YYYY-MM-DD`), meaning midnight UTC at its start;
- an RFC 3339 time.

Where `since` is entered, it SHALL accept a date or an RFC 3339 time.
Anything else SHALL be refused, saying which forms are accepted.

In the draft sheet:
- Enter on `until` SHALL open a menu: `1 hour`, `8 hours`, `1 day`,
  `1 week`, `30 days` and `1 year`. When the draft has no `models`, the
  `1 year` choice SHALL say it is the most allowed without models. A
  typed length, date or time SHALL also be accepted. The menu SHALL
  highlight the current length when `until` was set as one.
- Enter on `since` SHALL open a menu: `an hour ago`, `start of today
  (UTC)` and `now`, accepting a typed date or time.
- An `until` set as a length SHALL keep that length when `since` changes.
  An `until` set as a date or time SHALL stay as it is. The default
  `until` counts as the length `1 day`. An `until` read from a file
  being edited, or given with `--set`, counts as a time.
- The `until` row SHALL show its length after `since` as a dim note
  beside the time, in the largest whole unit that divides it evenly
  (for example `+1 day`, `+36 hours`), keeping the whole time visible on
  an 80-column terminal. The `since` row SHALL show how far it is from
  now, rounded down (`1 hour ago`, `in 2 days`).
- `e` SHALL keep editing the raw values, as for every header. An `until`
  changed in the editor SHALL count as a time.

In plain mode, the `Valid until` question SHALL accept a length as well
as a time, and the `Valid from` question a date as well as a time.

`idiot assertion new system-user --for <length>` (also with `--from`)
SHALL set `until` to that length after `since` without asking for it.
`--for` together with `--set until=<time>` SHALL fail before writing
anything, saying to give only one. `--for` on any other type SHALL fail
saying it applies only to a system-user. A length that would put
`until` more than 365 days after `since` when there are no `models`
SHALL be reported like any other `until` (see "Checking an assertion").

#### Scenario: Picking a length
- **WHEN** the user highlights `until` in a system-user's sheet, presses Enter and picks `8 hours`, with `since` at `2026-12-03T09:00:00Z`
- **THEN** `until` is `2026-12-03T17:00:00Z` and its row shows `+8 hours`

#### Scenario: A length follows since
- **WHEN** `until` was picked as `1 week` and the user then picks `now` for `since` at 2026-12-03T10:00:00Z
- **THEN** `since` is `2026-12-03T10:00:00Z` and `until` is `2026-12-10T10:00:00Z`

#### Scenario: A typed date stays fixed
- **WHEN** the user types `2026-12-12` for `until` and then picks `now` for `since`
- **THEN** `until` stays `2026-12-12T00:00:00Z`

#### Scenario: A typed length
- **WHEN** the user types `90m` for `until` with `since` at `2026-12-03T09:00:00Z`
- **THEN** `until` is `2026-12-03T10:30:00Z` and its row shows `+90 minutes`

#### Scenario: Something that isn't a length or a time
- **WHEN** the user types `tomorrow` for `until`
- **THEN** the sheet refuses it, saying a length (`8h`, `3d`, `2w`), a date or an RFC 3339 time is expected, and `until` is unchanged

#### Scenario: The longest without models
- **WHEN** a system-user's draft has no `models` and the user opens the menu for `until`
- **THEN** the `1 year` choice says it is the most allowed without models

#### Scenario: Length on the command line
- **WHEN** at 2026-12-03T10:00:00Z the user runs `idiot assertion new system-user --for 8h` and accepts the other defaults
- **THEN** the draft's `since` is `2026-12-03T09:00:00Z` and its `until` is `2026-12-03T17:00:00Z`, and `Valid until` is not asked in plain mode

#### Scenario: Length and time together
- **WHEN** the user runs `idiot assertion new system-user --for 1d --set until=2026-12-31T00:00:00Z`
- **THEN** the command fails saying to give only one of `--for` and `until`, and writes nothing

#### Scenario: A length in plain mode
- **WHEN** in plain mode the user answers `3d` to `Valid until` with `since` at `2026-12-03T09:00:00Z`
- **THEN** the draft's `until` is `2026-12-06T09:00:00Z`

#### Scenario: Editing keeps the file's times
- **WHEN** the user runs `idiot assertion edit alice.json` on a system-user whose `until` is `2027-01-01T00:00:00Z` and picks `now` for `since`
- **THEN** `until` stays `2027-01-01T00:00:00Z`
