## MODIFIED Requirements

### Requirement: Helper versions
Each of idiot's helpers (idiot-store, idiot-helper, idiot-fetch) SHALL
print `<name> <version> tools <id>` for `--version`:
- the version is the install's `share/version`, read when the helper runs,
  or `dev` when the helper isn't in an install;
- the id is the identity of the `tools/` sources the helper was built
  from: git's tree hash of `tools/`, shortened to 12 hex digits, with
  `-dirty` when `tools/` had uncommitted or untracked changes, or
  `unknown` when the build was not given one.

An install (`make install-sh`, and so the snap) SHALL record the identity
of its `tools/` sources in `share/tools-id`. When the install has one and a
helper reports a known one that differs from it, `idiot doctor` SHALL
report that helper as `!`, naming both identities and suggesting
`make install` (from source) or reinstalling the snap. When either side
has none or `unknown`, it SHALL report only that the helper runs, as
before. Commits that don't touch `tools/` SHALL NOT make the helpers
differ.

#### Scenario: Stale helper after a shell-only install
- **WHEN** the user changes something under `tools/`, commits, runs `make install-sh` (not `make install`), and runs `idiot doctor`
- **THEN** each helper's line is `!`, naming its `tools` identity and the install's, and suggests `make install`

#### Scenario: Matching versions
- **WHEN** the user runs `make install` and then `idiot doctor`
- **THEN** the helpers' lines are `✓`

#### Scenario: Unversioned build
- **WHEN** a helper was built with a plain `cargo build` and reports `tools unknown`
- **THEN** its line is `✓` if it runs, with no comparison

#### Scenario: Commits outside tools/
- **WHEN** the snap is packed again after commits that change only the shell code, and snapcraft reuses the helpers part
- **THEN** `idiot doctor` reports the helpers `✓`, and each helper's `--version` prints the new install's version

#### Scenario: Version follows the install
- **WHEN** the user runs `/snap/idiot/current/lib/idiot/libexec/idiot-store --version`
- **THEN** it prints `idiot-store`, the same version `idiot version --short` prints, `tools` and the snap's `share/tools-id`
