# Tasks

## 1. The identity

- [x] 1.1 Add `snap/local/tools-id [<repo>]`: `git -C <repo> rev-parse --short=12 HEAD:tools`, plus `-dirty` when `git status --porcelain -- tools` prints anything, else `unknown`. Add it to the Makefile's shfmt and shellcheck lists. Verify: in this checkout it prints the 12-digit hash; with a touched file under `tools/` it ends in `-dirty`; outside a checkout it prints `unknown`.
- [x] 1.2 Makefile: `TOOLS_ID ?= $(shell snap/local/tools-id)`. `helper` builds with `IDIOT_TOOLS_ID='$(TOOLS_ID)'` instead of `IDIOT_VERSION`, and `install-sh` writes `share/tools-id`. Verify: `make install-sh PREFIX=<tmp>` writes the id.

## 2. The helpers

- [x] 2.1 Add `tools/version.rs` with `line(name)` (version from the binary's `../share/version` else `dev`; id from `option_env!("IDIOT_TOOLS_ID")` else `unknown`), with unit tests for the formatting and the `dev`/`unknown` fallbacks. Include it in idiot-store, idiot-helper and idiot-fetch with `#[path]`, and print it for `-V`/`--version`; idiot-store handles the flag itself instead of through clap's `version`. Verify: `cargo test`; a `cargo build` binary prints `<name> dev tools unknown`; a `make install PREFIX=<tmp>` one prints the install's version and id.
- [x] 2.2 `make check` passes; commit `feat(helpers): --version names the tools/ sources they were built from`.

## 3. doctor and the snap

- [x] 3.1 `cmd/doctor` `_helper_version`: compare the helper's `tools` id with `share/tools-id`, skipping when either is empty or `unknown`. The `!` line names both ids. Update `tests/unit/helper-version.sh`: fakes print the new format; three `!` lines for another id, none for the same id, none for `unknown`, none for the old two-field format.
- [x] 3.2 snapcraft.yaml: the helpers part writes `IDIOT_TOOLS_ID` from `snap/local/tools-id "${CRAFT_PROJECT_DIR}"` instead of `IDIOT_VERSION`; the idiot part passes `TOOLS_ID` to `make install-sh` the same way. `tests/bare-host.d/data`: each helper's `--version` has field 2 equal to `idiot version --short` and field 4 equal to the snap's `share/tools-id`.
- [x] 3.3 CLAUDE.md: `share/tools-id` beside `share/version` in the state paths and layout notes. `make check` and `make test` pass; commit `fix(doctor): compare the helpers' tools/ identity, not idiot's version`.

## 4. Verify in the snap

- [x] 4.1 `make snap`, then commit a change outside `tools/` and `make snap` again without cleaning: the helpers part is reused, and `make bare-host` passes the version and doctor checks (the run that found this had four failures). `openspec validate --all` passes; commit the tasks as done.
  - First pack at a7cdd0c: share/tools-id 88848879f3ae (= snap/local/tools-id), version v0.12.0-87-ga7cdd0c. This note is the commit outside tools/ before the second pack.
  - Second pack at 04cb985 without cleaning: "Skipping build for helpers (already ran)"; make bare-host 826 passed, 0 failed: each helper prints idiot-<x> v0.12.0-88-g04cb985 tools 88848879f3ae, matching idiot version and share/tools-id; doctor's install checks pass.
