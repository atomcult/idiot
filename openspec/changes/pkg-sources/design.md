# Design

## Context

After core26:
- **Indexes:** idiot pkg verifies `resolute-updates` and `resolute-security`
  with gpgv against the snap's Ubuntu keyring, merges every version from
  them and the shipped release index into `merged.idx` (with a pocket
  column), and resolves with idiot-helper.
- **Components:** only main and universe, in the `pkg-index` part and in
  `PKG_COMPONENTS`.
- **What's on the device:** no core has `gpg` (checked: core22, core24,
  core26), only `gpgv`. `gpgv` reads binary keyrings, not ASCII armour.

Checked on 2026-11-30:
- **Launchpad's API** (`https://api.launchpad.net/devel/~<owner>/+archive/ubuntu/<name>`)
  returns `signing_key_fingerprint` (deadsnakes:
  `F23C5A6CF475977595C89F51BA6932366A755776`), `private` and `status`.
- **keyserver.ubuntu.com** serves the key armoured
  (`/pks/lookup?op=get&search=0x<fpr>&options=mr`).
- **deadsnakes publishes `dists/resolute/InRelease`** (component main,
  every snap arch).
- **`gpgv --status-fd 1 --keyring <that key>`** prints `VALIDSIG <fpr> …
  <primary fpr>` for it. With Ubuntu's keyring it fails: "No public key".
- **restricted and multiverse** for amd64 are 150 KB and 290 KB of
  `Packages.xz` in the release pocket.

## Goals / Non-Goals

**Goals:**
- A source can't affect anything the user didn't ask to install from it.
- Each source's trust is its own key, pinned by fingerprint at add time,
  checked on every refresh.
- The same verification chain as Ubuntu's pockets: a signed `InRelease`,
  then the `Packages` SHA256, then the `.deb` SHA256.

**Non-Goals:**
- Private PPAs and authenticated repos: they need credentials, which
  `idiot pkg` doesn't handle.
- Flat repositories (`deb url ./`), `Release` plus a detached
  `Release.gpg`, and `deb822` import.
- Key rotation by the source. A new signing key is a new `source add`
  after `source remove`. apt behaves the same with `signed-by`.
- Apt-style pinning or priorities: the "only what you name" rule replaces
  them.

## Decisions

**Sources on disk.** `${IDIOT_PKG_DIR}/sources/<id>/` holds:
- `source`, a key=value file: name, url, suite, components, fingerprint,
  kind (`ppa` or `repo`), added;
- `keyring.gpg`, binary.

The id is the name with `:` and `/` turned into `-`, so `ppa:deadsnakes/ppa`
is stored as `ppa-deadsnakes-ppa`. The data directory rather than the
cache: `idiot clean pkg` must not drop trust decisions. Each source's lists
go in `${IDIOT_PKG_CACHE}/lists/src-<id>/`, which the cache can lose.

**Keys without gpg.**
- `idiot-helper pkg-dearmor <in> <out>` turns an ASCII-armoured block
  into binary packets: base64 between the armour lines, CRC24 checked. A
  binary key passes through.
- The fingerprint shown before confirming comes from gpgv itself, not
  from parsing key packets. Add fetches the source's `InRelease`, runs
  `gpgv --status-fd 1 --keyring <the new keyring>` on it, and takes
  `VALIDSIG`'s primary-key fingerprint (its last field). That is the key
  that actually signs the repo, and it is what the user confirms and what
  is recorded.
- For a PPA, it must also equal Launchpad's `signing_key_fingerprint`.
  Otherwise the add fails, naming both.
- Every later refresh takes the same field and requires equality, so a
  keyring that somehow gained another key still can't sign for it.
- Alternative: a full OpenPGP parser in Rust. gpgv already parses, and
  `VALIDSIG` is its stable machine interface.

**Launchpad lookups.**
- `idiot-fetch` gets the API JSON (a size cap, no credentials), and
  `idiot-helper pkg-ppa <json>` prints `fingerprint\tprivate\tstatus`.
  idiot-helper already has serde_json.
- Private, disabled or unknown: the add fails.
- The PPA's archive URL is `https://ppa.launchpadcontent.net/<owner>/<name>/ubuntu`,
  for every arch, suite `pkg_suite`, components from its `InRelease`
  (`main` for deadsnakes).

**Index and resolver.**
- `merged.idx`'s pocket column carries `src:<name>` for a source's
  records, next to release, updates and security. `pkg-merge` takes
  `<pocket>=<component>=<file>` as now, with the pocket `src:<name>`.
  The merge key adds each source's list hashes.
- `pkg-resolve` gains `--from <source>=<package>`, given once per named
  package; plain names are `--install` as now.
  - A relation's candidates are Ubuntu's (release, updates, security).
  - A package named from a source has only that source's candidates.
  - A dependency of a package from source S looks at Ubuntu first, then
    S. That is, S is used only when no Ubuntu version satisfies it and fits
    the base.
  - The source travels down the chain: a dependency that itself came
    from S passes S to its own dependencies.
  - Nothing else ever considers a source's records, so adding a source
    can't move an Ubuntu install.
- Installed packages keep their pocket in `state/installed`. `--upgrade`
  and the keep logic read it, so a source's package keeps its source on
  upgrade: its candidates are that source's, and its dependencies follow
  the rule above.
- Search: Ubuntu's newest records, then the sources' (as
  `<source>/<package>`). Show takes either form.

**Command forms.**
- `install <source>/<package>`: package names never contain `/`, so the
  last `/` splits the source from the package.
- `install --from <source> <a> <b>`: everything after `--from <source>`
  comes from it, until another `--from`.
- `pkg list` gains a fourth column: `ubuntu` or the source's name.
- `pkg source` is a subgroup, `cmd/pkg/source/`, which the dispatcher
  handles as three levels like `assertion repos`.
- `add` and `remove` are host commands: add fetches and runs gpgv, and
  remove takes the pkg lock, whose stale-lock check signals a host process.
  `list` is plain sh over the sources directory and `state/installed`, so
  it runs confined.

**Confirmation.** The fingerprint is shown in groups of four, with the
PPA's Launchpad display name or the repo's URL, and the question goes to
`/dev/tty` like `clean_confirm` (`--yes` skips it). Without a terminal and
without `--yes`, the add fails saying to pass `--yes`. It never adds
silently.

**restricted and multiverse.** `PKG_COMPONENTS='main restricted universe
multiverse'` in pkg.sh, and the `pkg-index` part loops over the same four.
There's no opt-in: nothing from them installs unless named, the same as
universe today. Search shows each package's component, so it's visible.

**Non-PIE programs (found applying this).**
- deadsnakes builds python3.13 as a non-PIE executable (ET_EXEC, at
  0x400000).
- patchelf 0.18 moves the interpreter by adding a LOAD segment below that
  address, and the program segfaults. The existing guard only caught the
  other variant of the bug, gdb's uncovered PHDR.
- So `patchelf-host` now never sets an interpreter on an ET_EXEC program.
  It sets only the RPATH, on a hidden `.<name>.real` copy, and puts a
  wrapper in its place that runs it through core26's loader with
  `--argv0`, as gdb already was.
- Launchers skip the hidden copies.

## Risks / Trade-offs

- [A PPA's package depends on a newer Ubuntu library than resolute has,
  as PPAs that track development series do] → "no version fits",
  naming the dependency, before anything is downloaded, as for Ubuntu.
- [A source drops a package that's installed] → `upgrade` keeps the
  installed version and says the source no longer has it. It isn't
  removed silently.
- [keyserver.ubuntu.com is unreachable] → `source add ppa:` fails saying
  so. The user can pass `--key` with a key they got elsewhere; the
  Launchpad fingerprint check still applies.
- [A source serves the same package name as Ubuntu with a lower or higher
  version] → Irrelevant by the rule: plain names never look at it.
- [More indexes to fetch on refresh] → One `InRelease` per source, and a
  `Packages.xz` only when changed, as for the pockets.

## Migration Plan

New state only: `sources/` appears with the first source. An older idiot
ignores `sources/` and the `src:` pocket. Its upgrade would try to resolve
a source's package from Ubuntu and fail naming it, which the README notes.
Archive the core26 change before this one: the deltas here build on its
spec text.
