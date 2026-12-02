## Why

A snap carries the Ubuntu packages its parts staged, and those copies go
stale: every security fix published after the build stays missing until the
snap is rebuilt. Today nothing local says so. The store's review tools email
the publisher about stage-package notices after upload, and only for snaps
in the store. idiot already fetches and verifies Ubuntu's -updates and
-security indexes for `idiot pkg`, so it can answer the question before
upload, on any snap file, in CI.

## What Changes

- `idiot inspect snap --packages <file.snap>` reads the snap's
  `snap/manifest.yaml` (written when the snap is built with build info, as
  Launchpad builds are). It lists each primed stage package with:
  - the version in the snap;
  - the newest version the archive has in the -updates and -security
    pockets of the snap's series (from its base: core20 focal, core22
    jammy, core24 noble, core26 resolute) and architecture;
  - the pocket that newest version comes from;
  - a status: `current`, `outdated`, `newer` (the snap's is newer than the
    archive's, e.g. from a PPA) or `release` (no update since the series
    was released).
- `--check` makes the command exit 1 when -security has a newer version of
  any package, for CI. Without it, the exit status is 0 whatever the
  result.
- `--tsv` and `--json` print the same rows for scripts. Rows go to stdout;
  the summary and notes go to stderr.
- A snap with no `snap/manifest.yaml` fails, saying how to build one with
  build info (`SNAPCRAFT_BUILD_INFO=1`). A snap based on `bare`, an unknown
  base or a series past standard support gets its own message (the last
  with a note that fixes go to ESM, which idiot can't see).
- The archive indexes for series and architectures other than idiot's own
  base and host are fetched on demand into their own cache, verified with
  gpgv against the Ubuntu archive keyring exactly as `idiot pkg refresh`
  does. They never change `idiot pkg`'s indexes or what it installs.
- `idiot inspect snap <file>` without `--packages` is unchanged.
- Stdout: only new output (the rows) under the new flag. Nothing is queued
  in the eval file.
- Out of scope: cross-referencing Ubuntu Security Notices or CVEs. The
  `-security` pocket is the signal; which USN fixed a package is left for
  later.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `inspect`: a new requirement, "Snap stage packages", for
  `inspect snap --packages`. The existing "Snap metadata" requirement
  gains the flag in its usage line.

## Impact

- **Code:**
  - `cmd/inspect/snap`;
  - `share/pkg.sh`: `pkg_fetch_list` takes the architecture and archive
    URL as arguments, and a new `pkg_series_lists` fetches another series'
    pockets;
  - `tools/idiot-helper/src/pkg.rs`: a new `pkg-fresh` subcommand.
- **Dependencies:**
  - unsquashfs (already needed);
  - idiot-fetch and idiot-helper (built by `make install` and shipped in
    the snap);
  - gpgv (the host's, as for `idiot pkg`);
  - the Ubuntu archive keyring: the snap ships one; from a source install,
    the host's `/usr/share/keyrings/ubuntu-archive-keyring.gpg`.

  Nothing new is staged in the snap.
- **Network:** the first run for a series and architecture downloads its
  -updates and -security Packages lists. Later runs fetch only `InRelease`
  unless a list has changed.
- **Docs:** the `inspect snap` help text, README, and skills/using-idiot
  (SKILL.md, references/commands.md).
