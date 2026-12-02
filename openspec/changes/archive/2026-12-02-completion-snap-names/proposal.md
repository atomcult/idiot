## Why

Tab completion stops at the words idiot can't know offline: `idiot store
check <Tab>`, `store channels`, `tracks` and `metrics` offer nothing, and
neither does `store check <snap> --channel <Tab>`. Those are the words
typed most often, and idiot has usually seen them already: every
`store snaps`, `search`, `browse`, `channels`, `check` and `tracks` gets
the names and channel maps from the store and then throws them away.

## What Changes

- The store commands that get snap names or a channel map from the store
  record what they got in a small completion cache under
  `IDIOT_CACHE_DIR/complete/`, per store (the active `UBUNTU_STORE_ID`,
  or the global store): the snap names, and for each snap the channels
  its channel map had. Recording is best-effort and silent: it never
  changes a command's output, exit status or messages.
- `idiot __complete` reads that cache: the snap a `store check`,
  `store channels`, `store tracks` and `store metrics` take, and the
  snaps `store browse` takes; and `store check <snap> --channel`
  offers the four risks plus the channels recorded for that snap.
  Tab still never touches the network: a snap idiot hasn't seen offers
  nothing, as now.
- No command's stdout or eval-file output changes. No new runtime
  dependency; the snap stages nothing new.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `shell-completion`: "What completes" gains snap names and a snap's
  channels from the cache; a new requirement covers what fills the cache
  and how (per store, best-effort, never on Tab).

## Impact

- `share/complete.sh`: `complete_values` reads the cache, and gets the
  command's first positional word (for `--channel`).
- New `share/snapcache.sh`: record and read helpers.
- Writers: `share/stores.sh` (`store_snap_list`, so `store snaps` and
  `store browse`), `cmd/store/search`, `channels`, `check`, `tracks`,
  `metrics`, and `browse`'s channel-map reads.
- Under the snap the host commands write to the `IDIOT_CACHE_DIR` that
  `idiot init` exports (`~/snap/idiot/common/cache`), which the confined
  `__complete` reads: no new interface.
- `tests/bare-host.d/complete`; the using-idiot skill's command note.
