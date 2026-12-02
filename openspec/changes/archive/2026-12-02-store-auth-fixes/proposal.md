# Proposal

## Why

A review of `idiot auth` and `idiot store` found a path problem and a set
of smaller faults.

**The path problem.** Commands that take the name of something already
saved check only that a file of that name exists, never that the name is
valid:
- `store use` and `store remove`;
- `auth use`, `auth remove` and `auth export`.

So:
- `idiot store remove ../auth/work` deletes a credential;
- `idiot store use ../auth/work` exports a macaroon as `UBUNTU_STORE_ID`,
  which store commands then pass on argv as `--store`;
- `idiot auth remove .store.ci` deletes a pairing record.

The commands that create a name (`store add`, `store import`, `auth add`,
`auth import`, `auth bind`) already validate it.

**The rest:**
- `store check --channel 2.0` checks `latest/2.0`. snapd reads a bare
  track as `2.0/stable`, and so does idiot-store. `store browse --channel`
  has the same rewrite.
- idiot-store's `info`, `tracks` and `metrics` return exit 3 for a snap
  the store doesn't show. Its own header says 3 is a network or store
  error and 4 is not found. So:
  - `store channels` and `store tracks` report an outage as "doesn't show
    <snap> to you";
  - `store channels` also hides the helper's message, and says nothing
    about a rejected credential;
  - `store metrics` and the assertion writer grep the error text to tell
    the two apart.
- `auth status`:
  - shows the cached account details of an expired credential and exits
    0, though the auth spec says an expired credential is reported
    rejected, with a non-zero exit;
  - ignores its arguments, so `idiot auth status work` shows the active
    credential, not `work`;
  - reads `SNAPCRAFT_STORE_CREDENTIALS`, while the store commands read
    `UBUNTU_STORE_AUTH`. `auth use` always sets both, so this only
    matters for a credential set by hand.
- `store status` prints only on stderr, so `$(idiot store status)` is
  empty. The saved `store list` has no `--tsv` and doesn't mark the
  active store.
- Removing the active store or credential leaves it active in the shell.
  `auth status` then writes a cache entry for the deleted name.
- A partial `store snaps` matches the account's snaps to the active store
  by display name. The account API gives only that name, so two stores
  with the same display name mix their snaps, silently.
- `store browse --search` drops the store's error message ("the search
  failed (idiot-store exit 3)"), where `store search` shows it.

## What Changes

- **Names of saved things are validated wherever they are given:** `store
  use` and `store remove` take only a valid store name, and `auth use`,
  `auth remove`, `auth export` and `auth status --cred` only a valid
  credential name. An invalid name fails with the
  invalid-name error, touching nothing.
- **Channels are read as snapd reads them** in `store check --channel`
  and `store browse --channel`: a bare risk is `latest/<risk>`, a bare
  track `<track>/stable`, `<risk>/<branch>` is `latest/<risk>/<branch>`.
  In browse, a bare `*` keeps meaning any channel in `latest`.
- **idiot-store exits 4 for a snap the store doesn't show** in `info`,
  `tracks` and `metrics`, and 3 only for a network or store error.
  `store channels`, `store tracks`, `store metrics` and the assertion
  writer's lookup tell the two apart by exit status. On a store or
  network error they show the helper's message, and on exit 2 they say
  the credential was rejected. `store browse --search` shows the
  helper's message too.
- **`auth status`:**
  - **`--cred <name>`** shows a saved credential's status without
    activating it. The `auth use` and `auth remove` pickers' previews use
    it, so the preview no longer puts the credential in its environment.
  - **An expired credential** is checked against its expiry record (or
    the cached expiry) before the cache is used. It is reported expired,
    with exit 2, and its cache entry is deleted. Without `--cached` the
    store is asked again.
  - **The credential is the one store commands use:** `UBUNTU_STORE_AUTH`,
    else `SNAPCRAFT_STORE_CREDENTIALS` for one set by hand.
  - It writes a cache entry only for a credential that is saved.
- **`store status`** prints the active store's ID on stdout, or `global`
  with no store active, as plain text (bold only on a terminal).
- **`store list --tsv`** prints the saved stores on stdout as active
  marker, name and ID. The plain list marks the active store with `*`.
  `--cred` is still refused without `--account`.
- **Removing the active store or credential deactivates it:** `store
  remove` queues the unsets `store unset` queues, and `auth remove` those
  `auth unset` queues, and says so. Removing the active one under an
  outdated shell wrapper is refused before anything is deleted.
- **A partial `store snaps` warns when the match is ambiguous:** when
  another of the account's stores has the active store's display name,
  stderr says the list may include that store's snaps. The global store's
  name comes from the account's own `ubuntu` entry, not a fixed `Global`.
- **Docs:** idiot-store's exit-code header matches what it does.

**Output:** `store status` moves its output from stderr to stdout. `store
list --tsv` is new stdout. `store remove` and `auth remove` of the active
one queue unsets in the eval file; nothing else changes in the eval file.
No new runtime dependencies.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `auth`:
  - "Account status" gains `--cred`, the expiry check and the credential
    it reads.
  - "Removing a credential" deactivates the active one.
  - "Credential names" covers every command that takes a saved name.
- `store`:
  - "Saved stores" validates names on use and remove, adds `store list
    --tsv` and the active marker, and deactivates a removed active store.
  - "Activating a store" puts `store status` on stdout.
  - "Listing a store's snaps" adds the ambiguity warning.
  - Two ADDED requirements: how store commands read a channel, and how
    store queries report a snap the store doesn't show versus a failure.

## Impact

- `share/stores.sh`: `require_store` validates; `store_snap_list`'s
  display-name match and warning.
- `share/creds.sh`: `require_cred` validates.
- `share/common.sh` or `share/stores.sh`: a `store_channel` function
  matching idiot-store's `normalise_channel`.
- `cmd/store/`: `check`, `browse`, `channels`, `tracks`, `metrics`,
  `status`, `list`, `remove`, `use`.
- `cmd/auth/`: `status`, `remove`, `use`, `export`.
- `share/assertion.sh`: `as_lookup` reads exit 4 instead of grepping.
  Only the mechanism changes; the assertion-writing spec doesn't.
- `tools/idiot-store/src/cmd/query.rs`, `cmd/metrics.rs`, `main.rs`
  (header): `NotFound` for a snap not shown, and a unit test.
- `tests/bare-host`, a new `tests/bare-host.d/auth`, and
  `tests/bare-host.d/store`.
- README.md and `skills/using-idiot/references/commands.md`.
