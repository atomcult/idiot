# Tasks

## 1. README: missing commands

- [ ] 1.1 Add README sections for `idiot model` (add, list, pick, remove, update), `idiot kernel`, `idiot example` (with `--subdir` and `update`), `idiot arch` (set, status, unset), `idiot lp` and `idiot clean` (every target it has when this lands), each a few `$ idiot …  # what` lines written from the command's `--help`. Verify: each example line matches its `--help` usage, and `grep -c` finds each command name in README.md.
- [ ] 1.2 Add the missing subcommands to their sections: `auth remove`, `auth unset`, `auth import` (Credentials and stores), `store add`, `store remove` (Checking a store or Credentials and stores), `pkg refresh`, `pkg show` (Ubuntu packages on the fly), `vm scp`, `vm vars`, `vm tpm` (VMs). Verify: grep finds each; each line matches `--help`.
- [ ] 1.3 Check the README's table of contents or intro list, if any, names the new sections. Verify: read through.
- [ ] 1.4 Run `make check` until it passes, then commit: `docs(readme): cover model, kernel, example, arch, lp, clean and missing subcommands`.

## 2. Skill, layout and config

- [ ] 2.1 In `skills/using-idiot/references/commands.md`'s VM table, add `--detach`, `--memory <size>`, `--cpus <n>` and `--gfx`/`--no-gfx` to the `vm boot` row (as `cmd/vm` names them) and add a `idiot vm console [--name n]` row (type into the serial console; Ctrl-] detaches; needs a terminal). Verify: each option is in `idiot vm boot --help` and `idiot vm console --help`.
- [ ] 2.2 Add `tools/idiot-ui/` to CLAUDE.md's project layout (the shared ratatui/crossterm UI crate idiot-store and idiot-helper link; a library, not installed). Verify: matches `tools/Cargo.toml`'s members.
- [ ] 2.3 Change `core24` to `core26` in `openspec/config.yaml`'s context. Verify: `openspec validate --all` passes and grep finds no `core24` there.
- [ ] 2.4 Remove `lib/version` from `.gitignore`. Verify: `make install-sh PREFIX=<tmp>` leaves `git status` clean in the checkout.
- [ ] 2.5 Run `make check` until it passes, then commit: `docs: commands.md vm options, idiot-ui in the layout, core26, drop stale ignore`.

## 3. Release process

- [ ] 3.1 Document cutting a release in the README's Development section (or a RELEASING section under it): tag `vX.Y.Z` (the version is `git describe`, so build from a clean tree: `-dirty` otherwise), `snapcraft pack`, `snap/local/check-components`, `tests/bare-host` in a `local:` container, upload with its components, and that `grade: devel` limits the snap to edge and beta until it is changed to `stable`. Ask the user to confirm the steps and channels before committing. Verify: the user confirms; the commands match `snap/snapcraft.yaml` and the Makefile.
- [ ] 3.2 Run `make check` until it passes, then commit: `docs: describe the release process`.
