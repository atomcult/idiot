# Design

## Context

See proposal.md for why. Today:

- **Building the helpers:** `make helper` runs
  `IDIOT_VERSION='$(VERSION)' cargo build`, with `VERSION` from
  `git describe`. The snap's helpers part writes `IDIOT_VERSION` into
  `.cargo/config.toml` `[env]`.
- **`--version`:** each helper prints
  `option_env!("IDIOT_VERSION").unwrap_or("unknown")`. idiot-store does it
  through clap's `version`, the other two by hand.
- **The install side:** `make install-sh` writes `share/version` (and
  `share/init-id`). The snap's idiot part runs it in its build directory,
  a copy of the tracked tree with no `.git`, so it computes `VERSION` with
  `git -C "${CRAFT_PROJECT_DIR}"` and passes it in.
- **Checks:** `cmd/doctor`'s `_helper_version` compares field 2 of
  `--version` with `share/version`. `tests/unit/helper-version.sh` and
  `tests/bare-host.d/data` check the same.

## Goals / Non-Goals

**Goals:**
- A helper and its install disagree only when they come from different
  `tools/` sources.
- One definition of the identity, used by every build path.
- `--version` still tells a person which idiot they have.

**Non-Goals:**
- Forcing snapcraft to rebuild the helpers part (`make snap-clean`
  remains for script changes).
- The User-Agent strings: they use the crates' own `CARGO_PKG_VERSION` and
  stay as they are.

## Decisions

### `snap/local/tools-id [<repo>]`

`snap/local/tools-id [<repo>]` prints the identity of `<repo>/tools`
(default: the current directory's repository):

- `git -C <repo> rev-parse --short=12 HEAD:tools`;
- plus `-dirty` when `git -C <repo> status --porcelain -- tools` prints
  anything (uncommitted or untracked, `.gitignore`'s `target/` excluded);
- `unknown` when `<repo>` isn't a git checkout or has no `tools`.

Every caller uses it:

- **The Makefile:** `TOOLS_ID ?= $(shell snap/local/tools-id)`, exported to
  cargo as `IDIOT_TOOLS_ID` in `helper`, and written to `share/tools-id`
  by `install-sh`.
- **The snap's idiot part:** `make … TOOLS_ID="$(… tools-id
  "${CRAFT_PROJECT_DIR}")" install-sh`, as it already passes `VERSION`.
- **The snap's helpers part:** `IDIOT_TOOLS_ID` in `.cargo/config.toml`
  `[env]`, from the same script, replacing `IDIOT_VERSION`.

**Why the tree hash:** git's own name for the contents of `tools/`. It
changes exactly when `tools/` does, needs no extra state, and is the same
on every machine.
**Alternative:** hashing the files ourselves. Rejected: it means choosing
which files count, and getting the ignores right, which git already does.

### `--version` from a shared source file

`tools/version.rs` holds:

- `pub fn line(name: &str) -> String`, which returns
  `<name> <version> tools <id>`, with the id from
  `option_env!("IDIOT_TOOLS_ID")` (else `unknown`);
- the version, from the running binary's `../share/version`
  (`std::env::current_exe()`, then its parent's parent). That's
  `lib/idiot/libexec/<helper>` beside `lib/idiot/share/version` in both
  `make install` and the snap. Otherwise it's `dev`, for a build run from
  `tools/target`.

Each helper includes it with `#[path = "../../version.rs"] mod version;`.

- idiot-fetch and idiot-helper print `version::line(...)` for
  `-V`/`--version`.
- idiot-store disables clap's version flag and handles `-V`/`--version`
  itself, so the output has the same shape.

**Alternative:** a new workspace crate. Rejected: three small functions
don't need a crate, its manifest and its place in CLAUDE.md's layout.
(`idiot-ui` is linked by two of the three helpers, not idiot-fetch.)

### doctor compares field 4

`_helper_version` reads `tools <id>` from the helper's `--version`, and the
install's id from `share/tools-id`. It returns quietly when either is
empty or `unknown`. A mismatch gives
`! <helper> was built from tools <a>, idiot's are <b>`, with the existing
hints. A helper printing the old format (no `tools` field) is treated as
`unknown`.

## Risks / Trade-offs

- **[Risk]** A dirty `tools/` gives the same `<hash>-dirty` for different
  uncommitted edits, so doctor can't tell two dirty builds apart. →
  That's developer-only; `make install` rebuilds both sides together.
- **[Risk]** snapcraft doesn't rebuild the helpers part after a `tools/`
  change. → The ids then differ, and doctor and bare-host say so: the
  check catches it instead of hiding it, and `make snap-clean` fixes the
  build.
- **[Trade-off]** `--version` reads a file. → Only when asked, and it falls
  back to `dev`.
