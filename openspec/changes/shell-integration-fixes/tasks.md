## 1. Quoting for fish

- [ ] 1.1 In `share/common.sh`, add `fish_quote` beside `shell_quote` (inside `'…'`, `\` becomes `\\` and `'` becomes `\'`) and `eval_quote` (fish's when `IDIOT_SHELL` is `fish`, else `shell_quote`), with header comments. Make `emit_export` and `emit_handoff` call `eval_quote`. Verify: in fish, `eval "export X=$(IDIOT_SHELL=fish sh -c '. share/common.sh; eval_quote "$1"' sh 'a\\b\')"` (or an equivalent script) leaves `$X` as `a\\b\`; values with `'`, `$` and spaces still round-trip under both shells.
- [ ] 1.2 In `cmd/init`, quote the fish exports and the command path in the fish `idiot` and `__idiot_complete` functions with `fish_quote`; bash and zsh keep `shell_quote`. Verify: `idiot init fish` from a checkout whose path contains a `'` loads in fish and `idiot version` runs.
- [ ] 1.3 Update the eval-output section of `STYLE.md` (`emit_export` quotes for the reading shell) and the helper list in `CLAUDE.md`. Verify: grep for `eval_quote` in both.
- [ ] 1.4 Add to `tests/bare-host.d/run`, when fish is installed (as `tests/bare-host.d/complete` does): through the snap's fish integration, `idiot run printf '%s\n'` with an argument containing `\\` and one ending in `\` prints them exactly, and `idiot lp set` with such a username leaves `IDIOT_LP_USER` exactly that (then `idiot lp unset`). Note in the file that the fast tests of the `make test` change cover `fish_quote` and `eval_quote` directly. Verify: bare-host in a `local:` container, or ask the user.
- [ ] 1.5 Run `make check` until it passes, then commit: `fix(shell): quote eval-file values for fish`.

## 2. A source integration clears the snap's

- [ ] 2.1 In `cmd/init`'s source branch, add the guarded unsets: bash/zsh `if [ -n "${IDIOT_SNAP:-}" ]; then unset IDIOT_SNAP IDIOT_DATA_HOME IDIOT_CACHE_DIR; fi`, fish `if set -q IDIOT_SNAP; set -e -g IDIOT_SNAP IDIOT_DATA_HOME IDIOT_CACHE_DIR; end`. Verify: from a checkout, `IDIOT_SNAP=/snap/idiot/current IDIOT_DATA_HOME=/x bash -c 'eval "$(./idiot init bash)"; echo "${IDIOT_SNAP-unset} ${IDIOT_DATA_HOME-unset}"'` prints `unset unset`, and `IDIOT_DATA_HOME=/x bash -c …` without `IDIOT_SNAP` keeps `/x`; the same in fish.
- [ ] 2.2 Add to `tests/bare-host.d/doctor`: copy `/snap/idiot/current/lib/idiot` to a directory in the user's home, load the snap's integration and then the copy's, and check that `IDIOT_SNAP`, `IDIOT_DATA_HOME` and `IDIOT_CACHE_DIR` are unset and the copy's `idiot doctor` reports `✓ source`. Verify: bare-host in a `local:` container, or ask the user.
- [ ] 2.3 If the README's integration section or `skills/using-idiot/references/classic-vs-core.md` talks about having both installs, add that loading one integration replaces the other's. Verify: grep for `source install` in both.
- [ ] 2.4 Run `make check` until it passes, then commit: `fix(init): clear the snap's host environment in a source integration`.

## 3. Count a command once

- [ ] 3.1 In `idiot`, make `_counted` return at once unless `IDIOT_EVAL_FILE` is a writable file, and reduce the `doctor` branch to `_counted doctor` followed by its existing `run_cmd`/`exec` choice (the choice keeps its own test). Update `_counted`'s comment. Verify: from a checkout with the wrapper, `idiot store list` raises `invoke-count` by one; `IDIOT_SHELL=bash ./idiot store list` (no wrapper) leaves it unchanged.
- [ ] 3.2 Add to `tests/bare-host.d/run`: `idiot run true` raises `~/snap/idiot/common/cache/invoke-count` by exactly one, like the doctor check. Verify: bare-host in a `local:` container, or ask the user.
- [ ] 3.3 Run `make check` until it passes, then commit: `fix(dispatch): count a handed-off command once`.

## 4. Leading `--color` only

- [ ] 4.1 In `idiot`, make the pre-scan loop stop at the first word that isn't `--color` (the same loop `main` strips with), and update its comment. Verify: `idiot doctor --color 2>&1 | cat -v` shows the unknown-option error with no escapes; `idiot --color version 2>&1 | cat -v` shows escapes.
- [ ] 4.2 Add to `tests/bare-host.d/run`: `idiot run sh -c 'echo "${FORCE_COLOR:-unset}"' sh --color` prints `unset`. Verify: bare-host in a `local:` container, or ask the user.
- [ ] 4.3 Run `make check` until it passes, then commit: `fix(dispatch): take --color only before the command`.

## 5. lp hints

- [ ] 5.1 Change the hint in `cmd/vm` (`vm ssh --help`), `cmd/lp/status` and `share/lp.sh` (`require_lp_user`) to `idiot lp set <username>`. Verify: `grep -rn 'eval "\$(idiot lp' cmd share` finds nothing.
- [ ] 5.2 Run `make check` until it passes, then commit: `fix(lp): suggest idiot lp set without eval`.
