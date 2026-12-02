## Context

- `require_store` (`share/stores.sh`) and `require_cred`
  (`share/creds.sh`) test only `[ -f "${dir}/${1}" ]`. `store_id`,
  `emit_store_use`, `emit_cred_login` and the commands all go through
  them. `validate_store_name` and `validate_cred_name` exist, but only the
  creating paths call them (`store_save`, `auth add/import/bind`,
  `query_cred` for `--cred`).
- idiot-store's `StoreError::NotFound` already maps to exit 4, and
  `assertion` uses it. `info`, `tracks` and `metrics` build their own
  `Failure { code: 3, "…: not found in this store" }` when the lookup
  returns `None`. The shell callers are:
  - `cmd/store/channels`: `-eq 3` means not shown, stderr to /dev/null;
  - `cmd/store/tracks`: `3)` means not shown, stderr to /dev/null;
  - `cmd/store/metrics`: `3)` plus a grep of the text;
  - `share/assertion.sh` `as_lookup`: a grep of the text;
  - `cmd/store/check`: `info` only to list other channels, with
    `&&`, so any failure just leaves the list out.
- idiot-store's `normalise_channel` (`store/query.rs`) is what the helper
  applies to `--channel` and to channel-map names. `store check` and
  `store browse` rewrite the channel in sh first, with a simpler rule
  (no `/` → `latest/`).
- `auth status` is a host command. It reads `SNAPCRAFT_STORE_CREDENTIALS`
  and passes it to `idiot-store whoami` as `UBUNTU_STORE_AUTH`. The `auth
  use` / `auth remove` previews run it directly (confined under the snap,
  hence `--cached`), after exporting the credential's contents into the
  preview's environment.

## Goals / Non-Goals

**Goals:**
- One place decides whether a saved name is acceptable, for every reader.
- The helper's exit status alone says "not shown" versus "failed".

**Non-Goals:**
- The snap cache's eviction and completion values (other changes).
- `auth list`'s scripting output (a pending change modifies "Credential
  storage").
- Telling apart, in a partial `store snaps`, two stores with one display
  name. The account API names a snap's store only by display name, so
  this change warns instead.

## Decisions

**Validate in `require_store` and `require_cred`.** Every reader of a
saved name already calls one of them, so adding `validate_*_name` there
covers `use`, `remove`, `export`, `store_id`, profiles and `--cred` at
once, with nothing to forget in a future command.
- `require_no_store` / `require_no_cred` follow callers that validate
  already, so they're unchanged.
- The alternative, a validate call in each command, is what left the gap.
- Profiles that hold an invalid name (never written by idiot) now fail
  with the invalid-name error instead of "not found", which is correct.

**Exit 4 from the helper, and every caller reads the status.** `info`,
`tracks` and `metrics` return `StoreError::NotFound` (or `Failure` with
code 4). The callers stop sending stderr to /dev/null:
- they capture it in a temp file, as `store search` and `metrics` do;
- on exit 3 (or anything not 0, 2 or 4) they show its first line, with
  `idiot-store: ` stripped.

`as_lookup` tests `rc -eq 4` instead of grepping. The message text stays
the same, so anything reading it still works.
- This is a helper-side fix, not a sh workaround, because the exit code
  is the helper's documented contract (`main.rs`, `error.rs`).
- The helper and sh ship together (the snap stages both, `make install`
  builds both), so no caller sees an old helper. A dev tree with a stale
  `target/` build is fixed by `make install`.

**One channel rule in sh, matching the helper.** A `store_channel`
function in `share/stores.sh` implements `normalise_channel`'s rule:
- a risk first is `latest/…`;
- no `/` is `…/stable`;
- else as given.

`store check` and `store browse` call it. Browse keeps a bare `*` as
`latest/*`, its documented "any risk in latest" meaning, before applying
the rule.

Not passing the raw value to the helper: the sh needs the normalised
name for its messages and for matching channel-map rows, which the helper
prints normalised.

**`auth status` reads the credential the way `query_cred` does.**
- `--cred <name>` → `query_cred "${name}"`, then `whoami --file`, and the
  cache under that name.
- Otherwise `UBUNTU_STORE_AUTH`, falling back to
  `SNAPCRAFT_STORE_CREDENTIALS`.

`emit_cred_login` always sets both, so for idiot's own logins nothing
changes. Someone who set only `UBUNTU_STORE_AUTH` by hand, as snapd's
docs suggest, now sees a status instead of `Not logged in`.

The previews become `status [--cached] --cred {}`. The credential then no
longer passes through the preview's `sh -c` environment, and `{}` is
validated.

**Expiry before cache.** The expiry comes from `read_expiry` (the
record, Unix time), else from the cache's `expires:` line via `date -d`.
When it is at or before now:
- the cache entry is removed;
- with `--cached`, stderr says the credential has expired (and how to
  replace it: `idiot auth add`), exit 2;
- without it, the store is asked again, which answers rejected (exit 2,
  nothing cached) as today.

So the spec's "expired is reported, non-zero" holds whether or not a
cache entry exists.

**Removing the active one queues unsets, so it needs the wrapper.**
`store remove` and `auth remove` are confined, and stay confined: unsets
are eval-file work.
- When the name equals `IDIOT_ACTIVE_STORE` / `IDIOT_ACTIVE_CRED`, they
  call `require_wrapper` before deleting, then `emit_store_unset` /
  `emit_cred_logout`.
- Removing some other name doesn't need the wrapper, so scripts that
  remove stale entries without the shell function keep working.

Matching on the name, not on `UBUNTU_STORE_ID` equal to the file's ID:
another saved store with the same ID can still be active by its own name.

**`store status` on stdout.** It prints the ID or `global`, with
`stdout_colors` (bold only on a terminal). The interactive look is the
same, and `$(idiot store status)` works.
- `idiot status` and the prompt don't call it, so nothing else reads its
  stderr.

**`store list --tsv` for saved stores.** The fields are active, name and
ID, in the same order as the first three of `--account --tsv`. `--cred`
alone stays refused without `--account`.

**Ambiguous display names in `store_snap_list`.** From the account
output:
- the active store's display name, and whether another `store` row has
  the same name: if so, `store snaps` warns on stderr naming the other
  store (by `store_label`);
- the global store's display name from the `ubuntu` row, falling back to
  `Global`.

## Risks / Trade-offs

- [`store status` output moves to stdout] → Anyone who captured
  `2>&1` still gets it; anyone who relied on stdout being empty didn't
  have a reason to. Noted in the proposal.
- [Removing the active one fails under an outdated wrapper] → The message
  is `require_wrapper`'s, which says how to update. Other removals are
  unaffected.
- [A stale dev helper returns 3 for "not shown"] → Channels and tracks
  would show the "not found in this store" text as an error message,
  still readable. `make install` rebuilds.
