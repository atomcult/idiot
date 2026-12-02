## 1. The lock and the local index

- [x] 1.1 Rewrite `pkg_lock` in `share/pkg.sh` as a `flock -n` on `${IDIOT_PKG_DIR}/.lock`:
  - `require flock` first.
  - Write the pid into the lock file once it is held. On failure, die naming the pid read from it.
  - Remove a leftover `lock/` directory once the lock is held.
  - Drop the takeover branch and its message.

  Update the header comment and the `lock/` line in the file's top comment. Verify: `make check`; on a snap install, `idiot pkg refresh & idiot pkg refresh` has one fail with "another idiot pkg command is running (pid N)"; after `kill -9` of a running `idiot pkg upgrade`, the next `idiot pkg refresh` runs with no lock message.
- [x] 1.2 Rewrite `pkg_locked` to test the same lock (`flock -n` in a subshell), so `idiot clean pkg` still leaves the cache alone while a pkg command runs. Verify: `idiot clean pkg -n` during `idiot pkg refresh` says an idiot pkg command is running.
- [x] 1.3 Make `PKG_LOCAL_IDX` per command: `pkg_name_args` creates it with `mktemp` under `${IDIOT_PKG_CACHE}`; `pkg_resolve` still removes it; an EXIT trap (combined with `pkg_lock`'s, which must not replace it) removes it on failure. Verify: after `idiot pkg show ./x.deb` and a failed `idiot pkg install ./bad.deb`, no `local.*` file is left in the cache.
- [x] 1.4 Add to `tests/bare-host.d/pkg`:
  - two `idiot pkg refresh` started together: exactly one fails, naming the lock;
  - a `kill -9`'d `idiot pkg upgrade` followed by `idiot pkg list` and `idiot pkg install` working;
  - `idiot pkg show` of a second local `.deb` while `idiot pkg install` of the first runs (the install's package is installed).

  Verify: bare-host in a `local:` container, or ask the user.
- [x] 1.5 Run `make check` until it passes, then commit: `fix(pkg): lock with flock and keep each command's local index apart`.

## 2. Suite, Valid-Until and signature checks

- [x] 2.1 Split `pkg_verify`'s status parsing into `_pkg_good_sigs` (gpgv status text on stdin; prints the primary-key fingerprint of each signature with `GOODSIG` and `VALIDSIG` and none of `EXPSIG`, `EXPKEYSIG`, `REVKEYSIG`, `BADSIG`, `ERRSIG`, split at `NEWSIG`). `pkg_verify` then requires one of them to equal `$4` when given, and otherwise prints the first. Verify: from the source tree, feed `_pkg_good_sigs` fixture status text (one good; one `EXPKEYSIG`+`VALIDSIG`; one `REVKEYSIG`+`VALIDSIG`; two signatures with the recorded key second) and check its output; `idiot pkg refresh` still verifies Ubuntu's pockets and a PPA.
- [x] 2.2 Add `_pkg_release_for <Release> <suite> <ubuntu|source>` and call it in `pkg_fetch_list` after `pkg_verify`, before the date check:
  - Ubuntu: `Suite` must equal the suite.
  - A source: `Suite` or `Codename` must; neither field present passes.
  - A `Valid-Until` in the past fails.

  The reason (for example "its InRelease is for resolute-proposed, not resolute-updates") goes to `_pkg_refresh_failed`. Verify: from the source tree, run it on fixture Release headers (Ubuntu `Suite: resolute-proposed` asked `resolute-updates`; a source with only `Codename: stable`; an expired `Valid-Until`); `idiot pkg refresh`, `idiot pkg source add ppa:deadsnakes/ppa --yes` and `idiot inspect snap --packages` on a core24 snap still work.
- [x] 2.3 Add the fixture checks from 2.1 and 2.2 to `tests/bare-host.d/pkg`. Run them against the snap's own `share/pkg.sh`: source `/snap/idiot/current/lib/idiot/share/common.sh` with `IDIOT_ROOT` set, then `include pkg.sh`. Serving a wrong-suite or expired-key `InRelease` for real would need a signing key and a web server in the container. Verify: bare-host in a `local:` container, or ask the user.
- [x] 2.4 Say in `skills/using-idiot/references/commands.md` (idiot pkg section) that only good signatures from the expected suite are used. Verify: grep.
- [x] 2.5 Run `make check` until it passes, then commit: `fix(pkg): check an InRelease's suite, expiry and signature status`.
