## 1. Security fixes recorded as such

- [x] 1.1 In `tools/idiot-helper/src/pkg.rs` `merge`, keep the `security` record when a name and version occur in several pockets. Update the doc comment. Verify: `cargo test -p idiot-helper` with a unit test merging the same version from `updates` and `security` (in either order) that gives `security`.
- [x] 1.2 Run `make check` until it passes, then commit: `fix(pkg): record a version in both update pockets as security`.

## 2. `idiot pkg outdated` and `upgrade --dry-run`

- [ ] 2.1 Add `pkg_outdated` to `share/pkg.sh`. It runs `idiot-helper pkg-resolve --upgrade` against `pkg_index` and `state/installed` without `pkg_resolve`'s writes, and prints tab-separated rows (name, installed version, new version, `security`/`updates`/`release`/source name) and a trailer with the counts of new and dropped packages. Verify: from a snap install, with `state/installed` copied and tmux's version edited to `3.6a-2`, the function prints a tmux row.
- [ ] 2.2 Add `cmd/pkg/outdated` (a host command):
  - the rows on stdout;
  - on stderr: the `-security` index's verification time, "N updates (M security)", the new and dropped counts with `idiot pkg upgrade --dry-run`, "Everything is up to date." when there are none, and the earlier-series note instead of rows;
  - exit 0 in each case.

  Add it to `cmd/pkg/help`. Verify: `idiot pkg outdated --help`; `idiot pkg outdated | cut -f4` lists pockets; offline (network down) it still prints rows.
- [ ] 2.3 Add `--dry-run` to `cmd/pkg/upgrade`: refresh, plan as now (both the series plan and `pkg_resolve --upgrade`), then say on stderr "Would install", "Would upgrade" (old → new, `(security)` marked) and "Would remove", with the download size. Do not call `pkg_apply`, and update the help. Verify: `idiot pkg upgrade --dry-run` with an outdated tmux names it, and `idiot pkg list` is unchanged after.
- [ ] 2.4 Add to `tests/bare-host.d/pkg`, with tmux's recorded version edited to an older one and restored after:
  - `pkg outdated` has a tmux row on stdout and exits 0;
  - `pkg upgrade --dry-run` names tmux and leaves `pkg list` unchanged;
  - after restoring, `pkg outdated` prints nothing to stdout.

  Verify: bare-host in a `local:` container, or ask the user.
- [ ] 2.5 Document `outdated` and `--dry-run` in the README's idiot pkg block and `skills/using-idiot/references/commands.md`. Verify: grep.
- [ ] 2.6 Run `make check` until it passes, then commit: `feat(pkg): show waiting updates with pkg outdated and upgrade --dry-run`.

## 3. Doctor

- [ ] 3.1 In `cmd/doctor` `check_packages`, after the security-index line, run `pkg_outdated`. When it has rows (and the series isn't an earlier one), add `! N updates waiting (M security)` with `idiot pkg upgrade`. Verify: `idiot doctor` with tmux's recorded version edited shows the line; with it restored, no line.
- [ ] 3.2 Add the `!` line for `${IDIOT_PKG_DIR}/stage/commit` (an interrupted change; the next `idiot pkg install`, `upgrade` or `remove` finishes it). This needs `pkg-resolver-fixes` applied. Verify: `mkdir -p` a stage with a `commit` file by hand; doctor shows the line.
- [ ] 3.3 Extend `tests/bare-host.d/pkg`'s doctor checks: the updates line (with the edited version) and the interrupted-change line (a hand-made `stage/commit`, removed after). Verify: bare-host in a `local:` container, or ask the user.
- [ ] 3.4 Run `make check` until it passes, then commit: `feat(doctor): count waiting pkg updates and an interrupted change`.

## 4. `idiot pkg files` and `idiot pkg owner`

- [ ] 4.1 Add `cmd/pkg/files` (confined; usage `idiot pkg files <package>`): `state/files/<package>` with the prefix's `root/` prepended, on stdout. It fails "<package> is not installed" otherwise. Verify: `idiot pkg files ripgrep | grep '/usr/bin/rg$'`.
- [ ] 4.2 Add `cmd/pkg/owner` (confined; usage `idiot pkg owner <file | command>`):
  - a name without `/`: the package from `bin/<name>`'s header comment;
  - a path: strip `${IDIOT_PKG_DIR}/root/` (or take it as relative to it) and match exactly in `state/files/*`;
  - print the package on stdout, or fail saying nothing installed with idiot pkg owns it.

  Verify: `idiot pkg owner vim` prints vim; `idiot pkg owner /usr/bin/ls` exits 1 with empty stdout.
- [ ] 4.3 Add both to `cmd/pkg/help`, the README and `skills/using-idiot/references/commands.md`. Add bare-host checks for 4.1 and 4.2. Verify: grep; bare-host in a `local:` container, or ask the user.
- [ ] 4.4 Run `make check` until it passes, then commit: `feat(pkg): list a package's files and find a file's package`.
