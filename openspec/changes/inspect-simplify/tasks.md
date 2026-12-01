# Tasks

## 1. inspect changes as an alias

- [x] 1.1 Add `inspect changes|inspect state --local --view changes` to `IDIOT_ALIASES` in `share/aliases.sh`. Delete `cmd/inspect/changes`, its line in `cmd/inspect/help`, and its two rows in `cmd/doctor`'s tool table. Verify that `idiot inspect changes` notes the new name and opens the explorer on the Changes tab (as root in a container, or with sudo here), and that `idiot inspect help` no longer lists it.
- [x] 1.2 Run `make check`, then commit `refactor(inspect): changes is the state explorer's Changes tab`.

## 2. inspect image: the seed side

- [x] 2.1 In `cmd/inspect/image`, drop `print_installed_snaps`, `print_connections` and `print_changes`. When `state.json` is readable, end with `snapd state: idiot inspect state <disk.img>`. Take `--extract-state` out of the help, and after saving say that `idiot inspect state -o <file> <disk.img>` is the way. Verify on a booted test image (bare-host's `mkbooted`, or a VM's disk) and a fresh one.
- [x] 2.2 Update the README (`inspect image` line and the `--extract-state` sentence), `skills/using-idiot/references/commands.md` and `SKILL.md`. Run `make check`, then commit `refactor(inspect): image shows the seed and points to inspect state`.

## 3. bare-host

- [ ] 3.1 In `tests/bare-host.d/inspect`, check that `inspect image` on the booted image has the `idiot inspect state` line and no `Installed snaps:`, that the fresh image has no such line, and that `--extract-state` still saves the redacted 0600 file and names `inspect state -o` on stderr. Add a check that `idiot inspect changes` under `script` notes the new name and exits zero on `q`. Run `make check`, then commit `test(bare-host): inspect image's summary and the changes alias`.
- [ ] 3.2 Have the user build the snap and run `tests/bare-host` (24.04 and 26.04), and fix any failures.
