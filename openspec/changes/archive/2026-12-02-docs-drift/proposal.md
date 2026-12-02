# Proposal

## Why

The docs have fallen behind the `cmd/` tree. Checked against it:
- **README.md has no section** for `idiot model` (add, list, pick,
  remove, update), `idiot kernel`, `idiot example`, `idiot arch` (set,
  status, unset), `idiot lp` or `idiot clean` (only `idiot clean pkg`
  appears, in the pkg section).
- **README.md never mentions** `auth remove`, `auth unset`, `auth
  import`, `store add`, `store remove`, `pkg refresh`, `pkg show`,
  `vm scp`, `vm vars` or `vm tpm`, though all exist.
- **`skills/using-idiot/references/commands.md`**'s VM table (line 68)
  has no `vm console`, and its `vm boot` row omits `--detach`,
  `--memory`, `--cpus` and `--gfx`/`--no-gfx` (SKILL.md mentions some
  of them in prose).
- **`.gitignore`** lists `lib/version`, which nothing writes: the
  Makefile writes the version to `$(LIBDIR)/share/version` in the
  installed tree, and a checkout has none (`idiot version` says `dev`).
- **CLAUDE.md**'s project layout leaves out `tools/idiot-ui`, the shared
  terminal UI crate that idiot-store and idiot-helper link (a workspace
  member in `tools/Cargo.toml`).
- **`openspec/config.yaml`**'s context says the snap is core24; it is
  core26 (`snap/snapcraft.yaml`).
- **The release process is written down nowhere.** The snap's version
  is `version: git` and `idiot version`'s comes from `git describe
  --tags --always --dirty`, so a tag is the release; the snap is
  `grade: devel`, so it can only go to edge and beta channels.

## What Changes

- README: short sections (or a combined "Repositories and targets"
  section) for `model`, `kernel`, `example`, `arch`, `lp` and `clean`,
  each with a few example lines in the README's `$ idiot …  # what`
  style; the missing auth, store, pkg and vm subcommands added to their
  sections' examples.
- `skills/using-idiot/references/commands.md`: a `vm console` row, and
  `--detach`, `--memory`, `--cpus`, `--gfx` in the `vm boot` row.
- `.gitignore`: drop `lib/version`.
- CLAUDE.md: `tools/idiot-ui/` in the layout.
- `openspec/config.yaml`: core26.
- README (Development) or a short RELEASING section: how a release is
  cut (tag, `snapcraft pack`, `check-components`, bare-host, upload),
  and what `grade: devel` means for channels.

Docs only: no command, stdout or eval-file change, no new dependencies.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

(none: documentation only; `skip_specs: true`)

## Impact

README.md, skills/using-idiot/references/commands.md, .gitignore,
CLAUDE.md, openspec/config.yaml. Each section is checked against the
command's `--help` as it is when this lands, since other pending
changes (core-fixes' `clean eval`/`complete`, optional-snaps' `--snap`
presence) touch the same docs.
