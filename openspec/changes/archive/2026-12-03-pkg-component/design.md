# Design

## Context

Measured on `idiot_v0.11.0+git27.c596c55_amd64.snap` (13.69MB, xz):

| item | xz size |
|---|---|
| `lib/idiot/share/pkg/release.idx.xz` | 5.99 MB |
| `lib/idiot/share/pkg/commands.idx.xz` | 0.29 MB |
| `host/bin/patchelf`, `host/bin/dpkg-deb` | ~0.2 MB |
| the second fzf, gone in 5a4a02e | 1.46 MB |
| opt-level "s", c9c1981 | −0.68 MB |

Today's layout:
- The `packages` part stages fzf, patchelf, dpkg and ubuntu-keyring. It
  moves patchelf and dpkg-deb to `host/bin`, prunes the rest of dpkg,
  keeps only the archive keyring, and runs `patchelf-host` on `host/`.
- The `pkg-index` part builds the two indexes and `source` into
  `lib/idiot/share/pkg`.
- `share/pkg.sh` reads them through `PKG_SHARE=${IDIOT_ROOT}/share/pkg`,
  and finds dpkg-deb and patchelf at `$(snap_root)/host/bin/…`.
- Tool components are built by `snap/local/component-build`, which
  patches, prunes and writes `idiot-index/<name>`. `component-index`
  copies the indexes into the base snap, so a missing tool's error can
  name its component. They are mounted at
  `/snap/<instance>/components/<rev>/<name>` (`snap_components_root`), and
  `IDIOT_COMPONENTS` lists them.

`inspect snap --packages` uses `pkg_series_lists`, which needs
`idiot-fetch` and the archive keyring but not the release index. Both
stay in the base snap.

## Goals / Non-Goals

**Goals:**
- The base snap carries nothing only `idiot pkg` needs.
- Without the component, `idiot pkg` says what to install, in the same
  words as a missing tool's component.
- Packages already installed keep working when the component goes.

**Non-Goals:**
- Moving `idiot-fetch` (shared with `inspect snap --packages`), or
  merging it into `idiot-store`.
- Fetching the release pocket at runtime instead of shipping it.
- Changing the index format (dropping descriptions, say).

## Decisions

- **A component, not a download.** Shipping the index in a component
  keeps `idiot pkg` working offline for search, show and resolve, keeps
  the reproducible snapshot index, and needs no new code path: snapd
  delivers and refreshes it with the snap's revision. A runtime download
  of the archive's own Packages files would fetch more than the compact
  index weighs.
- **Layout in the component:**
  - `share/pkg/{release.idx.xz,commands.idx.xz,source}`;
  - `usr/bin/patchelf` and `usr/bin/dpkg-deb`, with whatever libraries
    they need, through `component-build` like any tool component, so
    they're patched for the host and listed in `idiot-index/pkg`.

  `pkg-index` keeps building the indexes. Its output is organised into
  `(component/pkg)/share/pkg/`. A new `pkg-packages` part stages
  `patchelf` and `dpkg`, and keeps only `dpkg-deb` of dpkg: the same
  prune list the `packages` part has today, moved before
  `component-build` runs.
- **The base `packages` part** keeps fzf and the archive keyring. It no
  longer stages patchelf or dpkg, and no longer runs `patchelf-host` on
  `host/`: only fzf's wrapper is left there (5a4a02e).
- **Finding things:**
  - `PKG_SHARE` becomes `$(snap_components_root)/pkg/share/pkg` under the
    snap (confined, `SNAP_COMPONENTS`; host side, the revision behind
    `IDIOT_SNAP`).
  - dpkg-deb and patchelf are found with `tool_path`, which already
    searches the components (host's first for dpkg-deb, as today).
    Patchelf is the snap's own first, because `patchelf-host` must use a
    patchelf that matches its expectations. The `pkg` component's comes
    first, then `debug`'s.
  - `pkg_require_snap` fails with `idiot pkg needs its component:
    snap install idiot+pkg` when the snap is there but `PKG_SHARE` has no
    index.
- **`IDIOT_COMPONENTS` gains `pkg`**, so `idiot run --list`, `doctor`'s
  component line and `missing_tool` all know it. `doctor`'s pkg checks
  (sources, pending updates, interrupted changes) run with the
  component. Without it, they say only that packages are installed and
  the component is missing.
- **Installed packages** live in `IDIOT_DATA_HOME/pkg`. Their files were
  patched at install time against core26, and their launchers start them
  through core26's loader, with nothing pointing into the component. So
  removing `idiot+pkg` leaves them working. `pkg upgrade` or `remove`
  then needs the component again.

## Risks / Trade-offs

- [Ubuntu Core users who relied on `idiot pkg` out of the box] → The
  error names the exact command (`snap install idiot+pkg`). The skill and
  the help say so too.
- [The index is now refreshed only with the component] → Component
  revisions follow the snap's revision, so a snap refresh carries the
  component's new index, as it did when the index was in the snap.
- [Confined `pkg list`/`files`/`owner` read the component] → Components
  are mounted inside the snap's namespace and readable confined
  (`SNAP_COMPONENTS`), like the tool indexes `missing_tool` reads.
