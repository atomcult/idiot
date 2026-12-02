## 1. The cache module

- [x] 1.1 Add `share/snapcache.sh`: `snapcache_dir` (the key from `UBUNTU_STORE_ID`, or `global`; fails for an ID outside `[A-Za-z0-9_-]+`), `snapcache_valid` (snap-name check), `snapcache_add_snaps` (stdin names, merged with `sort -u`, capped at 5000) and `snapcache_set_channels <snap>` (replaces that snap's channels, adds the snap). Writes go through `mktemp` and `mv` under `umask 077`; never `die` or `say`, always return 0
- [x] 1.2 Add `snapcache_snaps` and `snapcache_channels <snap>` readers (print nothing when absent or invalid)
- [x] 1.3 Add an `IDIOT_CACHE_DIR/complete` line to CLAUDE.md's state paths and list `snapcache.sh` in the layout
- [x] 1.4 `make check`; commit `feat(store): a snap-name cache for completion`

## 2. Recording from the store commands

- [x] 2.1 `store_snap_list` (`share/stores.sh`) records field 1 of `store_snap_rows` (covers `store snaps` and `store browse`'s list)
- [x] 2.2 `cmd/store/search` records the `result` names after a successful search
- [x] 2.3 `cmd/store/channels`, `cmd/store/check` and `cmd/store/browse` record each channel map they read (`snapcache_set_channels`), only on success
- [x] 2.4 `cmd/store/tracks` and `cmd/store/metrics` record the snap on a successful answer
- [x] 2.5 Check by hand with a read-only `IDIOT_CACHE_DIR`: stdout, stderr and exit status are unchanged
- [x] 2.6 `make check`; commit `feat(store): record snap names and channels for completion`

## 3. Completing from the cache

- [x] 3.1 `complete_words` keeps the first positional word (cut at `+`) and passes it to `complete_values` as a third argument
- [x] 3.2 `complete_values`: `store check|channels|tracks|metrics:#1` and `store browse:#*` read `snapcache_snaps`; `store check:--channel` prints the four risks plus `snapcache_channels <snap>`, before the "nothing" list; neither falls back to `:files`
- [x] 3.3 Check the spec's scenarios with seeded cache files (one store, another store, the global store, no cache, a `../` snap word)
- [x] 3.4 `make check`; commit `feat(complete): snap names and channels from the cache`

## 4. Tests and docs

- [x] 4.1 `tests/bare-host.d/complete`: seed `~/snap/idiot/common/cache/complete/…` and check `store check ce-`, `store check ce-dummy --channel ''`, another store's names hidden, an empty cache giving no `:files`; remove what it made
- [x] 4.2 Live check, with the user's consent: `idiot store snaps` then Tab after `idiot store check ` in the user's shell (run here with --cred and a scratch cache: store snaps listed 5, the cache held the same 5, __complete offered them; channels, check and metrics on one snap filled its channels)
- [x] 4.3 Update the using-idiot skill's `idiot init` row (completion knows the snaps idiot's store commands have seen)
- [x] 4.4 `make check`; commit `test(bare-host): completion from the snap cache` and `docs(skill): snap-name completion`
- [x] 4.5 bare-host run (`snapcraft pack`, then `tests/bare-host --image local:… idiot_*.snap`) passes (the user ran it: all pass)
