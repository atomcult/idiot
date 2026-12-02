# Tasks

Tests go in `tests/unit/` when the `fast-tests` change's group 1 (the sh
runner) has landed; otherwise in `tests/bare-host.d/`, to move later.

## 1. `require` and git

- [x] 1.1 In `share/common.sh` `require`, return early only when `command -v "$1"` prints a path (`/*`); anything else falls through to `tool_path`. Update the comment above it. Verify: `sh -c '. share/common.sh; PATH=/nonexistent require git "install the git package"'` (with `IDIOT_ROOT` set) fails with `git is required but not found — install the git package`.
- [x] 1.2 In `cmd/model/update`, `require git "install the git package"` after the help handling and before `_migrate_old_layout`. Verify: with git hidden from PATH, `idiot model update` fails with the hint and the models directory is unchanged.
- [x] 1.3 Add the hint to `require git` in `cmd/kernel` and `cmd/example` if they lack one (`install the git package`). Verify: with git hidden, `idiot kernel noble` and `idiot example pc-gadget` fail with the hint and create nothing.
- [x] 1.4 Remove the `unset -f` subshell from `cmd/doctor` `check_tools` (call `tool_path` directly) and its comment. Verify: `idiot doctor` still reports git's host path.
- [x] 1.5 Test: a check that, with a `PATH` holding only `sh`'s directory and core utilities but not git, `require git` fails and `require sh` succeeds. Verify: it passes, and fails if 1.1 is reverted.
- [x] 1.6 Run `make check` until it passes, then commit: `fix(common): make require ignore functions, so require git can fail`.

## 2. `clean`

- [x] 2.1 `share/clean.sh` `clean_list_snaps`: when `snap_root` is non-empty, drop the line whose name is `$(snap_instance)`. Verify: bare-host with the sideloaded idiot and a sideloaded test snap: `idiot clean snaps -n` lists the test snap and not idiot. Verify: bare-host in a `local:` container, or ask the user.
- [x] 2.2 Add `clean_list_eval`/`clean_remove_eval` (the eval-file directory, as cmd/init and doctor compute it; `find -maxdepth 1 -type f -name 'idiot.??????' -user <uid> -mtime +0`; list prints the directory and the count) and `clean_list_complete`/`clean_remove_complete` (`IDIOT_CACHE_DIR/complete` with `du -sh`, like `clean_list_pkg`). Put the eval-file directory in one function in `share/clean.sh` that doctor also uses. Verify: the tests in 2.4.
- [x] 2.3 In `cmd/clean`, accept `eval` and `complete`, include both when no word is given, show them in the listing, dry run and confirmation, update the usage, the help's "What:" list (`(none)  All five`), the unknown-word message and the header comment. Verify: `idiot clean help` lists five targets; `idiot clean bogus` names the five.
- [x] 2.4 Tests: with a temporary `XDG_RUNTIME_DIR` holding two `idiot.XXXXXX` files dated two days back (`touch -d`) and one fresh, `idiot clean eval -n` lists two, `--yes` removes those two and keeps the fresh one; with a temporary `IDIOT_CACHE_DIR/complete/global/snaps`, `idiot clean complete --yes` removes the directory; with neither, `idiot clean eval` says there is nothing to clean and exits 0. Verify: the checks pass.
- [x] 2.5 Document `idiot clean`'s targets in the README (it only mentions `idiot clean pkg` today: add a short list next to it, or extend the clean section if the `docs-drift` change has added one) and `skills/using-idiot/references/commands.md` with `eval`, `complete`, and that `snaps` skips idiot itself. Verify: grep both for `clean eval`.
- [x] 2.6 Run `make check` until it passes, then commit: `feat(clean): add eval and complete, and never remove the running idiot`.

## 3. doctor's tool table and stale eval hint

- [x] 3.1 Add the missing rows to `cmd/doctor` `_tool_table`: `inspect state` (sfdisk, debugfs, mcopy, mdir from fdisk, e2fsprogs, mtools; qemu-img from qemu-utils; sudo; ssh from openssh-client), `assertion sign|snap|snapd`, `auth keys|snap|snapd`, `model update|git|git`, `run --sudo|sudo|sudo`. Update the comment that lists the source commands. Verify: `idiot doctor` shows ssh's line naming `idiot vm ssh, idiot inspect state`.
- [x] 3.2 Test (needs the `fast-tests` runner, or as a bare-host check until then): for each `cmd/` file except `cmd/doctor`, collect the literal tool names from non-comment `require`, `tool` and `tool_path` calls, derive the command from the path, and check `_tool_table` (extracted from the heredoc with sed; `qemu-system-${_tt_qemu}` matches `qemu-system-*`) has a row whose command starts with it for that tool. Exempt fzf and idiot pkg's tools (gpgv, dpkg-deb, patchelf) by name, with a comment saying why. Verify: it passes, and deleting the `model update|git` row makes it fail naming `cmd/model/update` and git.
- [x] 3.3 Make doctor's stale-eval-file hint `remove them: idiot clean eval`, using the eval-file directory function from 2.2. Verify: with an old `idiot.XXXXXX` file in the directory, `idiot doctor` shows the new hint; `tests/bare-host.d/doctor` updated if it matches the old text.
- [x] 3.4 Run `make check` until it passes, then commit: `fix(doctor): check every command's tools and point stale eval files at clean eval`.

## 4. Helper versions

- [ ] 4.1 In idiot-store, idiot-helper and idiot-fetch, print `option_env!("IDIOT_VERSION").unwrap_or("unknown")` for `--version` (idiot-store: clap's `version = …`). Verify: `IDIOT_VERSION=x cargo build -p idiot-helper` then `idiot-helper --version` prints `idiot-helper x`; a plain build prints `unknown`.
- [ ] 4.2 Pass `IDIOT_VERSION='$(VERSION)'` to cargo in the Makefile's `helper` target. Verify: after `make install`, every helper's `--version` equals `idiot version --short`.
- [ ] 4.3 In `snap/snapcraft.yaml`'s `helpers` part, add an `override-build` that exports `IDIOT_VERSION` computed like the `idiot` part's `VERSION` and then runs `craftctl default`. Verify: after `snapcraft pack`, bare-host checks that `/snap/idiot/current/lib/idiot/libexec/idiot-helper --version` matches `idiot version --short`. Verify: bare-host in a `local:` container, or ask the user.
- [ ] 4.4 In `cmd/doctor`, for each helper that runs: read its version from `--version`; when `share/version` exists and neither is `unknown`/`dev` and they differ, `_warn "<helper> is <v>, idiot is <v>" "rebuild it with: make install"` (from source; under the snap, say the snap's helpers don't match its version). Verify: `make install-sh` after a new commit makes the three lines `!`; `make install` makes them `✓`.
- [ ] 4.5 Test: a fast check that builds nothing but runs `idiot doctor` against fake helpers (scripts printing a chosen version) via `IDIOT_ROOT`'s libexec in a temporary install from `make install-sh`, expecting `!` on a mismatch and `✓` on a match. Verify: it passes.
- [ ] 4.6 Run `make check` until it passes, then commit: `feat(doctor): warn when a helper was built from another version`.

## 5. bare-host help for every command

- [ ] 5.1 In `tests/bare-host.d/help`, replace the hard-coded list: walk `/snap/idiot/current/lib/idiot/cmd`, and for each file (a leaf) or directory (a group, through its `help` file) check `idiot <words> --help` prints `Usage:` without the wrapper. Skip files that aren't commands (group `help` files themselves, anything starting with `_`). Keep the vm subcommand words and the "still needs the wrapper" checks. Verify: bare-host in a `local:` container, or ask the user; the check prints one `ok` line per command.
- [ ] 5.2 Run `make check` until it passes, then commit: `test(bare-host): check help for every command in the cmd tree`.
