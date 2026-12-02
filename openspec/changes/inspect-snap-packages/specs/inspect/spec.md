## MODIFIED Requirements

### Requirement: Snap metadata
`idiot inspect snap <snap-file>` SHALL print the snap's `snap/snapcraft.yaml`
if the snap contains one and its `meta/snap.yaml` otherwise, on stderr,
highlighted as YAML when `bat` is available. A file that contains neither
SHALL fail naming both paths; a missing file SHALL fail with `file not
found`. It SHALL need unsquashfs. With `--packages` it SHALL instead
report the snap's stage packages (see Snap stage packages); its help SHALL
list `--packages`, `--check`, `--tsv` and `--json`.

#### Scenario: Snap without its snapcraft.yaml
- **WHEN** the user runs `idiot inspect snap idiot_v0.1.0_amd64.snap` (which carries only meta/snap.yaml)
- **THEN** the snap's `meta/snap.yaml` is printed, starting `name: idiot`

#### Scenario: Not a snap
- **WHEN** the user runs `idiot inspect snap README.md`
- **THEN** the command fails saying neither snap/snapcraft.yaml nor meta/snap.yaml was found

## ADDED Requirements

### Requirement: Snap stage packages
`idiot inspect snap --packages [--check] [--tsv | --json] <snap-file>`
SHALL read the primed stage packages (`name=version` entries) from the
snap's `snap/manifest.yaml` and compare each with the Ubuntu archive for
the snap's series and architecture:
- The series SHALL come from the snap's base (`base:` in the manifest,
  else in `meta/snap.yaml`; for a base snap, its own name): core20 focal,
  core22 jammy, core24 noble, core26 resolute. The architecture SHALL be
  the manifest's, else the first in `meta/snap.yaml`, else the host's.
- The archive's version of a package SHALL be the newest in the series'
  `-updates` and `-security` pockets for that architecture (all
  components), with the pocket it is in; when both have the same version,
  `security`.
- Each package SHALL get a status: `current` (the snap's version is the
  newest), `outdated` (the archive has a newer one), `newer` (the snap's is
  newer than the archive's) or `release` (neither pocket has the package:
  it hasn't been updated since the series was released).

The rows SHALL go to stdout, sorted by name: package, version in the snap,
archive version (empty for `release`), pocket (empty for `release`),
status. On a terminal the table SHALL have a header and colour the status
(`outdated` from -security in red, from -updates in yellow). `--tsv` SHALL
print the same columns tab-separated, with no header and no colour.
`--json` SHALL print an object with the snap's name, version, base,
series and architecture, and a `packages` array of objects with the same
fields. After the rows, stderr SHALL say how many packages are outdated
and how many of those have a fix in -security.

Without `--check` the exit status SHALL be 0 whatever the packages'
status. With `--check` it SHALL be 1 when any package has a newer version
in -security, and 0 otherwise (only -updates being newer does not fail).

The archive's indexes SHALL be fetched over the network and verified with
gpgv against the Ubuntu archive keyring, as `idiot pkg refresh` verifies
its own: an index that doesn't verify, or an `InRelease` older than the
one already verified, SHALL NOT be used. When a pocket can't be fetched,
the last verified copy SHALL be used, saying so and when it was fetched;
with none, the command SHALL fail naming the pocket. A list SHALL be
downloaded only when the archive's has changed since the last verified
copy. These indexes SHALL NOT change what `idiot pkg` installs, lists or
searches. The keyring SHALL be the one the snap ships, else the host's
`/usr/share/keyrings/ubuntu-archive-keyring.gpg`; with neither, the
command SHALL fail naming it.

A snap without `snap/manifest.yaml` SHALL fail saying the snap was built
without build info and that building it with `SNAPCRAFT_BUILD_INFO=1` (as
Launchpad does) adds it. A manifest with no stage packages SHALL say so
and exit 0. A snap with base `bare`, no base or an unknown base SHALL fail
saying idiot can't tell which Ubuntu series it was built from. For focal
(past standard support) the command SHALL run and say that later fixes go
to Ubuntu Pro (ESM), which it can't see.

#### Scenario: An outdated library
- **WHEN** a core22 amd64 snap's manifest lists `libssl3=3.0.2-0ubuntu1.10` and jammy-security has 3.0.2-0ubuntu1.19
- **THEN** stdout has a row for libssl3 with 3.0.2-0ubuntu1.10, 3.0.2-0ubuntu1.19, security and outdated

#### Scenario: Unchanged since release
- **WHEN** the manifest lists a package that neither jammy-updates nor jammy-security has
- **THEN** its row has an empty archive version and pocket and the status `release`

#### Scenario: Check in CI
- **WHEN** the user runs `idiot inspect snap --packages --check app.snap` and only jammy-updates has a newer version of one package
- **THEN** the command exits 0 and stderr says 1 package is outdated, none with a fix in -security

#### Scenario: Check fails on a security fix
- **WHEN** the user runs `idiot inspect snap --packages --check app.snap` and jammy-security has a newer libssl3
- **THEN** the command exits 1

#### Scenario: Built without build info
- **WHEN** the user runs `idiot inspect snap --packages app.snap` on a snap with no snap/manifest.yaml
- **THEN** the command fails saying to build it with `SNAPCRAFT_BUILD_INFO=1`

#### Scenario: Another architecture
- **WHEN** the user on an amd64 host inspects a core24 arm64 snap
- **THEN** the packages are compared with noble-updates and noble-security for arm64, from ports.ubuntu.com

#### Scenario: idiot pkg untouched
- **WHEN** the user inspects a core22 snap and then runs `idiot pkg search ripgrep` under the core26 snap
- **THEN** the search shows resolute's ripgrep only

#### Scenario: Second run
- **WHEN** the user inspects the same snap twice in a row
- **THEN** the second run downloads only the `InRelease` files

#### Scenario: Script output
- **WHEN** the user runs `idiot inspect snap --packages --json app.snap | jq -r '.packages[] | select(.status == "outdated") | .name'`
- **THEN** stdout is the outdated packages' names, one per line
