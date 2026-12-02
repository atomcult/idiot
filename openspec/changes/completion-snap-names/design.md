## Context

`idiot __complete` (`share/complete.sh`) is offline by design: it reads
`cmd/`, `share/` and idiot's state, and `complete_values` answers per
`<command path>:<option or #position>`. Positions it can't know, like a
snap, a channel or a snapshot, are in a "nothing" list. The store
commands that would know get snap names and channel maps on every run
and keep none of it:
- `store_snap_list` (`share/stores.sh`, used by `store snaps` and
  `store browse`) gives rows with the name in field 1;
- `idiot-store info` (`channels`, `check`, `browse`) prints
  `channel<TAB><channel><TAB><arch>…` lines;
- `idiot-store find` (`search`) prints `result<TAB><name>…` lines;
- `tracks` and `metrics` take one snap and succeed only when the store
  knows it.

Under the snap these store commands are host commands. They run outside
confinement with the `IDIOT_CACHE_DIR` that `idiot init` exports
(`~/snap/idiot/common/cache`), and that is also the confined
`__complete`'s cache dir. Outside the snap both use `~/.cache/idiot`.

## Goals / Non-Goals

**Goals:**
- Complete a snap name for the store commands that take one, and
  `store check --channel`, from what idiot's own store queries saw.
- Never touch the network on Tab, and never change a store command's
  output or exit status.

**Non-Goals:**
- Component names (`store check <snap>+<comp>`). They are in the same
  `info --components` answer and could follow later.
- Snap names for `assertion fetch snap-declaration`, `vm`, or the
  installed snaps on the machine (`snap list` would be the source, which
  needs snapd; that's separate).
- Expiry or pruning. Names stay until a channel map replaces a snap's
  channels, or the user deletes `IDIOT_CACHE_DIR/complete`
  (`make purge` removes the whole cache dir). A stale name only costs a
  wrong suggestion.
- A `clean` category for it. It's small and can be added later.

## Decisions

**Layout: plain files, one name per line, per store.**
`IDIOT_CACHE_DIR/complete/<key>/snaps` holds the snap names, and
`IDIOT_CACHE_DIR/complete/<key>/channels/<snap>` that snap's channels.
`<key>` is `UBUNTU_STORE_ID` or `global`. Completion then only needs
`cat`, the same kind of read `_cp_names` already does, and each Tab
stays a few file reads. A single TSV with awk lookups was the
alternative; it gains nothing, and replacing one snap's channels would
mean rewriting the whole file. A store ID is used as a directory name
only when it matches `[A-Za-z0-9_-]+`; any other ID records nothing.

**Writing: one sh module, best-effort, atomic.**
New `share/snapcache.sh`:
- `snapcache_add_snaps` reads names on stdin, keeps the valid ones
  (`^[a-z0-9]([a-z0-9-]*[a-z0-9])?$`, at most 40 characters, the store's
  rule), merges them with the existing file (`sort -u`), and caps the
  file at 5000 names;
- `snapcache_set_channels <snap>` reads the channel names on stdin and
  replaces that snap's file (and adds the snap to `snaps`).

Both write to a `mktemp` file in the same directory and `mv` it into
place, with `umask 077`, so a concurrent Tab never reads half a file.
Every step is `2>/dev/null || return 0`, and they never call `die` or
`say`. Callers run them after their output is printed, as
`… | snapcache_add_snaps || :`, so a failure can't reach the exit status.
This is plain sh: no Rust needed, because it's line filtering and file
moves.

**Where to record (the writers):**
- `store_snap_list`: field 1 of `store_snap_rows`, which covers
  `store snaps` and `store browse`'s list;
- `cmd/store/search`: the `result` names;
- `cmd/store/channels`, `check`, `browse` (each channel-map read): the
  `channel` lines' field 2 for that snap;
- `cmd/store/tracks`: only the snap name, because a track on its own
  isn't a channel;
- `cmd/store/metrics`: the snap, on a successful answer.

All of these record only after a successful answer, never in the
failure branches.

**Reading (complete_values):**
- `"store check:#1" | "store channels:#1" | "store tracks:#1" |
  "store metrics:#1" | "store browse:#"*` read `<key>/snaps`;
- `"store check:--channel"` prints `stable candidate beta edge`, then
  `<key>/channels/<snap>`.

The snap for `--channel` is the command's first positional word, so
`complete_words` passes it as a third argument
(`complete_values <path> <key> <first positional>`). The positional walk
already counts positions, so it can keep the first one. A
`<snap>+<comp>` word is cut at `+`. The snap word is used as a file name
only after the same validity check as on write, so `../x` reads nothing.
These cases go before the "nothing" list's `*:--channel`, and the snap
cases never print `:files`.

**Which store:** completion uses the same `UBUNTU_STORE_ID` the shell
has, which is the store the next command would query. A `--cred` on the
line doesn't change the store, so it's ignored.

## Risks / Trade-offs

- [Stale names after a snap is renamed or made private] → acceptable:
  completion only suggests; the command still says the store doesn't
  show it. Re-running `store snaps` doesn't remove names (a partial list
  can't tell "gone" from "not shown to you").
- [Private snap names on disk] → they're already in the user's own
  terminal history and the store's answers; the files are mode 600 in
  the user's cache dir, beside the whoami cache, which holds more. No
  credential or account ID is written.
- [Many snaps (store admin of a big brand store)] → capped at 5000
  names, and reading is a `cat` plus an awk prefix filter, well within a
  Tab.
- [Bare-host has no store access] → the checks fill the cache through
  the writers with `idiot-store` stubbed, or seed the files and check the
  reader. The live check runs here, with the user's consent.
