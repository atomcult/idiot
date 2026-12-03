# Proposal

## Why

An audit of `idiot assertion new`/`edit` found two bugs and a set of
places where the draft sheet and the plain prompts say the same thing
twice. A model's snaps never show whether they are optional, although
headers do. The account menus for `brand-id`, `authority-id` and
`account-id` come up empty whenever the account behind a login isn't
cached and the store lookup fails, as it does for both of Lauren's
logins: one's cache is older than its credential (it was saved again),
the other has never been looked up, and `auth list --tsv --fetch`
drops a login it can't resolve without saying why.

## What Changes

- A model's snap rows mark an optional snap with `*` after its name, as
  headers are marked.
- `idiot auth list --tsv` gains a fifth field saying how sure the
  account ID is: empty (cached and current, or just fetched), `stale`
  (from a cache older than the credential, not checked), or why the store
  lookup with `--fetch` failed (`rejected`, `store error`). A stale cached
  account is printed instead of an empty one. The first four fields are
  unchanged.
- The account menus (sheet) and the plain-mode picker list every saved,
  unexpired login: a stale account marked `not checked`, a login with no
  account shown dim as `account unknown` with the reason, and not
  choosable. Two logins with the same account are both listed (each picks
  its own credential for the store lookups).
- Redundancies removed from the sheet:
  - the right pane shows a header's value only when the row cuts it short
    or it is a list;
  - a value set when writing says so once (the row's note), not also in
    the right pane;
  - the Snaps heading drops `a: add` (the footer has it);
  - a snap's right pane shows only what its row doesn't (its ID, a
    model snap's presence, raw fields), not channel or type again;
  - the left pane's title is only the `* optional` legend, not the type
    the top line already names;
  - the `?` help lists only the keys that apply to the draft's type (no
    snap keys for a system-user, `account-id` for a validation set, no
    `invalid` for a model);
  - a model snap's type column is left out when it is the snap's own
    name (`snapd snapd`).
- Plain mode stops asking for `authority-id`: it follows `brand-id` (or
  `account-id`) unless given with `--set` or read from the file being
  edited. Its kind prompt says `Classic`.

stdout and the eval file: only `idiot auth list --tsv`'s stdout changes
(a fifth field; stale accounts printed). No new runtime dependencies.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `assertion-writing`: "Defaults from the environment" (authority-id no
  longer asked in plain mode; every unexpired login offered, unknown and
  unchecked accounts marked) and "The draft sheet" (optional snaps
  marked, detail pane, pane title, per-type help, account menu entries).
- `auth`: "Credential storage" — `auth list --tsv`'s fifth field and
  stale accounts.

## Impact

- `tools/idiot-helper/src/ui/draft.rs`: row and detail drawing, help
  table, account choices.
- `cmd/auth/list`: the fifth field, stale fallback, fetch failure reason.
- `share/assertion.sh`: `as_pick_account`, `as_account_headers`,
  `as_model_kind`; `as_account_id` falls back to a stale cache too.
- Tests: draft.rs unit tests, `tests/unit/` for auth list,
  `tests/bare-host.d/assertion-writer` prompt sequences (one fewer
  prompt), docs (`cmd/assertion/new` help, the using-idiot skill).
