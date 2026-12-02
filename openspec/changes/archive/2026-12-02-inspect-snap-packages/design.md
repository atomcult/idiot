## Context

- **`cmd/inspect/snap`:** a host command that prints `snap/snapcraft.yaml`
  or `meta/snap.yaml` with `unsquashfs -cat`.
- **`share/pkg.sh`:**
  - `pkg_fetch_list` fetches one suite's `InRelease` and per-component
    `Packages.xz`. It uses idiot-fetch, verifies with gpgv against a
    keyring, refuses an older `InRelease`, downloads a list only when its
    SHA256 changed, and keeps the last verified copy when anything fails.
  - It takes the architecture from `pkg_source arch`, and the archive URL
    comes from its caller via `pkg_source archive`. Both read
    `share/pkg/source`, which only the snap build writes.
  - `pkg_refresh` deletes every list directory under
    `${IDIOT_PKG_CACHE}/lists` that isn't for the base's suite.
- **`tools/idiot-helper`:**
  - `pkg.rs` reads archive `Packages` files (`read_packages`) and compares
    Debian versions (`vcmp`, dpkg's algorithm, tested).
  - It has no YAML parser, and doesn't need one here.
- **The manifest:** snapcraft writes `snap/manifest.yaml` only when
  `SNAPCRAFT_BUILD_INFO` is true (`services/package.py`), and Launchpad's
  snap builds set it. Its `primed-stage-packages` is a block list of
  `name=version` strings (the union over all parts). It also has
  top-level `base:` and `architectures: [<arch>]` (one, the build-for
  architecture).

## Goals / Non-Goals

**Goals:**
- Reuse `pkg_fetch_list`'s verification and caching unchanged in
  behaviour.
- Work from a source install as well as from the snap, on any host
  architecture, for any snap architecture.

**Non-Goals:**
- Fetching a series' release pocket. It's large (main and universe for
  one architecture are tens of MB), and the `release` status needs no
  release index.
- Checking packages that weren't primed: build-packages, or stage
  packages filtered out by `prime:`.
- USN or CVE lookups.
- Snaps from the store by name (`--packages <name>`). That can follow
  once a download command exists; a store snap built on Launchpad usually
  has a manifest.

## Decisions

### `--packages` on `inspect snap`, not a new command

It reads a snap file, like the rest of `inspect snap`, and it's where
users look first.

Alternative considered: `idiot inspect packages <snap>`. That adds a verb
to the inspect group for what is one view of a snap.

### A separate cache per series and architecture

The new lists live in `${IDIOT_PKG_CACHE}/series/<suite>-<pocket>-<arch>/`,
in the same layout `pkg_fetch_list` already writes (verified `Release`,
`<comp>.xz`, `<comp>.sha256`, `when`).

- `pkg_refresh`'s cleanup only looks at `lists/`, so these directories
  survive it.
- They also never reach `merged.idx`, which is the guarantee that
  `idiot pkg` is unchanged.
- `idiot clean pkg` already removes all of `${IDIOT_PKG_CACHE}` except
  while a pkg lock is held, so it covers them with no change.

Alternative considered: reusing `lists/<suite>-<pocket>` when the series
and architecture match the base's. It saves one download in the rare case
of a core26 snap for the host's architecture, but couples the two caches'
lifetimes. Rejected.

### `pkg_fetch_list` gets the architecture as an argument

It gains a ninth argument for the architecture, defaulting to
`pkg_source arch`, so existing callers are untouched.

A new `pkg_series_lists <suite> <arch>`:
- picks the archive: `http://archive.ubuntu.com/ubuntu` for amd64 and
  i386, `http://ports.ubuntu.com/ubuntu-ports` otherwise, the same rule as
  the snap's pkg-index part;
- picks the keyring: the snap's, else the host's;
- calls `pkg_fetch_list` for `-updates` and `-security`, with all four
  components, into the series cache.

It fails when a pocket has neither a fresh nor a previously verified
copy. `_pkg_refresh_failed` gains an optional fifth argument: what it
says in place of "resolving without it".

`pkg.sh` still calls `pkg_require_snap` only from `idiot pkg` commands.
`pkg_series_lists` needs no `share/pkg/source`, so it works from a source
install.

### The comparison is a new `idiot-helper pkg-fresh`

```
pkg-fresh [--json --snap <name> --version <v> --base <b> --series <s> --arch <a>]
          <packages file> <pocket>=<component>=<Packages[.xz]>...
```

- **Input:** the packages file holds `name=version` lines, which sh
  extracts from the manifest with awk; a `:arch` suffix on the name is
  dropped.
- **Archive version:** the newest version of each name across the given
  lists, using `vcmp`. On a tie, `security` wins.
- **Status:** `vcmp(snap, archive)` gives `outdated`, `current` or
  `newer`; a name with no record in the lists gets `release`.
- **Output:** TSV rows sorted by name, or the JSON object the spec
  describes. Rust builds the JSON so that sh never has to escape strings.
- **Exit status:** 0, or 2 for usage or unreadable input. `--check`'s
  exit status is decided in sh from the TSV (any `outdated` row whose
  pocket is `security`).

Rust because version comparison and JSON need it, and idiot-helper
already has both (`vcmp`, serde_json). It adds no network code to
idiot-helper.

Alternative considered: the merged-index format through `pkg-merge`.
That needs a release index argument, and rows with every version kept,
which this doesn't need.

### Finding the series, the architecture and the packages

A single `unsquashfs -cat` for `snap/manifest.yaml` and one for
`meta/snap.yaml`. awk reads:
- **base:** `base:` from the manifest, else from `meta/snap.yaml`;
  `type: base` means the snap's own name;
- **architecture:** the first item of `architectures`, else `uname -m`
  mapped through `uname_to_snap_arch`;
- **packages:** the items under `primed-stage-packages:`, stripping
  quotes.

The base-to-series map is a `case` in `cmd/inspect/snap`: core20 focal,
core22 jammy, core24 noble, core26 resolute. Focal gets the ESM note.
core18 and older, `bare` or none get the "can't tell" error.

### Output layout

- **Table:** sh renders the TSV on a terminal (`-t 1`, `stdout_colors`)
  as aligned columns with a header.
- **Piped:** without `--tsv`, the same aligned columns, without colour.
- **`--tsv`:** the raw rows.
- **Summary:** on stderr, as for `inspect diff`.

## Risks / Trade-offs

- **[Risk] The first run downloads a lot for a new series and
  architecture** (-updates and -security for all four components are a
  few MB each). → Progress is shown per pocket, as for `idiot pkg
  refresh`, and the lists are cached and re-fetched only when they change.
- **[Risk] The manifest's packages may not be what's in the snap:** a
  part's `prime:` filter can drop a package's files, although snapcraft
  lists only primed packages. → The manifest is the build's own record;
  the help says so.
- **[Risk] Packages from a PPA or another archive** show as `newer` or
  `release`. → That's what the statuses say; the help explains `release`.
- **[Trade-off] `release` cannot tell a package that was never in the
  archive from one that hasn't changed since release.** Telling them
  apart would need the release pocket. That's acceptable: both mean
  there's no newer version to pick up.
- **[Risk] Focal's public pockets stop getting fixes,** so `current` can
  be misleading. → An explicit ESM note on stderr.
