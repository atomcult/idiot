## Context

The data comes from three places:
- **Account IDs:** `idiot auth status` writes
  `IDIOT_CACHE_DIR/whoami/<cred>` (lines `email`, `username`, `id`,
  `permissions`, `channels`, `expires`), but only for the active
  credential. `assertion-new-faster` adds reading `id:` from that cache
  in `as_account_id`.
- **Store pairing:** `.store.<cred>`, read with `cred_store_id`.
- **Expiry:** `.expires.<cred>`, read with `read_expiry`.

`cmd/auth/list` prints all of this, except the account, on stderr for
people.

The sheet loads the snaps menu with `--snaps-cmd`, in the background the
first time it is needed (`start_load` / `poll_load`), and accepts a typed
name there. Header menus with fixed choices come from `--choices` files.

## Goals / Non-Goals

**Goals:**
- Picking a saved login's account needs no typing and no `--cred`.
- No network before the sheet opens, which keeps `assertion-new-faster`'s
  gain.

**Non-Goals:**
- Choosing the signing key: `assertion sign -k` is unchanged.
- Changing the model's `store` header when the credential changes.
  There is only a warning.
- Listing accounts the user has no credential for (for example brands
  from saved models).

## Decisions

**A loader, not a choices file.** The account menu runs
`--accounts-cmd` (`idiot auth list --tsv --fetch`) in the background the
first time it opens, as the snaps menu does.
- Cached accounts come back at once.
- Uncached ones are fetched while the menu shows "loading".
- A choices file was the alternative. It would have to be built before
  the sheet opens, which means a `whoami` for each uncached credential at
  startup: the delay `assertion-new-faster` removes.

**`auth list --tsv` is the one source,** for both the sheet and plain
mode's picker, and it is useful for scripts in its own right. The
cache-reading helper lives in `creds.sh`, so `as_account_id` and
`auth list` agree on when a cached ID is good:
- it hasn't expired;
- the credential file is not newer than the cache.

`--fetch` writes the cache with private permissions. It never prints
anything but the four fields.

**The switch is a result line.** When the picked account belongs to a
credential that isn't the one in use, the sheet adds `cred=<name>` to its
result file. It shows the switch at once in its message line ("lookups
will use acme when writing").

The shell, reading the result:
1. sets `cred`;
2. removes the prefetched `info.*` files;
3. marks every snap pending, so `as_sheet_fill` looks them all up under
   the new credential;
4. calls `warn_store_mismatch` for that credential.

The sheet's own snap and channel menus keep their cached answers for the
rest of that sheet session. Its lists can differ only for private snaps,
and the lookups at `w` are authoritative.

**`authority-id` follows `brand-id` in the sheet itself.** It updates
when `brand-id` changes, if:
- `authority-id` equalled the old `brand-id`;
- it isn't in `--given` or `--kept`.

In plain mode `authority-id` is asked after `brand-id`, with it as the
default, which is already the behaviour.

**Plain mode uses `pick`** (fzf) with `--print-query`, like
`as_pick_snap`, only when there is more than one saved credential and
fzf is there. Otherwise the prompt is unchanged.

## Risks / Trade-offs

- **The store's rate limit on `--fetch` with many credentials.**
  → One at a time, only for uncached and unexpired credentials. After
  the first run they are cached.
- **A stale menu if a credential is removed while the sheet is open.**
  → Picking it fails the lookups at `w` with the usual credential error.
  This is rare, and there is no data loss.
- **A user who picks another account by mistake** and gets the switch.
  → It is said on stderr and in the sheet. Picking the original account
  switches back.
