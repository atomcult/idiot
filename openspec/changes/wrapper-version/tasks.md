## 1. The integration id and its export

- [ ] 1.1 In the `Makefile`'s `install-sh`, write `cksum < cmd/init` to `$(LIBDIR)/share/init-id`, next to `share/version`. Verify: `make install-sh PREFIX=<tmp>` leaves `share/init-id`, and it changes when `cmd/init` changes.
- [ ] 1.2 In `share/common.sh`, read `${IDIOT_ROOT}/share/init-id` into the install's id when it exists (`read`, no fork), and add `init_id`, which prints that id or computes `cksum < "${IDIOT_ROOT}/cmd/init"` in a checkout. Document both in `CLAUDE.md`'s helper list. Verify: `make check`, and `init_id` prints the same value from an install and from its checkout.
- [ ] 1.3 In `cmd/init`, export `IDIOT_INIT_ID` (bash/zsh `export`, fish `set -gx`), quoted as the other exports are. Verify: after `eval "$(idiot init bash)"` and `idiot init fish | source`, `IDIOT_INIT_ID` equals `init_id`'s output.
- [ ] 1.4 Run `make check` until it passes, then commit: `feat(init): export the integration id`.

## 2. The note on commands

- [ ] 2.1 In `idiot`'s `_counted`, after the wrapper test, when the install has an id and `IDIOT_INIT_ID` differs (or is unset), `say` one line: the integration is from another version of idiot, run `<the init command for IDIOT_SHELL>`. Verify: from an install, `IDIOT_INIT_ID=x idiot store list` prints the note once on stderr and the list on stdout; `idiot prompt` and `idiot status` print no note; Tab completion still prints only words.
- [ ] 2.2 Add to `tests/bare-host.d/prompt` (it loads the snap's integration): with `IDIOT_INIT_ID` changed, `idiot run true` prints the note exactly once and `idiot prompt` prints none; with the real id, no note. Verify: bare-host in a `local:` container, or ask the user.
- [ ] 2.3 Update the README's line on upgrading ("idiot tells you when it's needed": now any change to the integration, not only the eval file), and the matching paragraph in `skills/using-idiot/references/classic-vs-core.md`. Verify: grep for `IDIOT_INIT_ID` or the note's wording in both.
- [ ] 2.4 Run `make check` until it passes, then commit: `feat(dispatch): say when the shell's integration is from another version`.

## 3. doctor's checks

- [ ] 3.1 In `cmd/doctor`'s `check_integration`, add the `!` line when `IDIOT_INIT_ID` is unset or differs from `init_id` (with `_init_hint`), and the `✗` line when `IDIOT_SNAP` is set, `SNAP` unset and `IDIOT_ROOT` isn't under `/snap/` (hint: load this install's integration). Verify: from a checkout, `IDIOT_INIT_ID=x` gives the `!` line and exit 0 otherwise healthy; `IDIOT_SNAP=/snap/idiot/current ./idiot doctor` gives the `✗` line and exit 1.
- [ ] 3.2 Add to `tests/bare-host.d/doctor`: the integration line is `✓` with the real id and `!` with `IDIOT_INIT_ID` changed; and, using the copied source tree from `shell-integration-fixes` task 2.2, the copy's doctor run in a snap-loaded shell gives the `✗` snap-integration line. Verify: bare-host in a `local:` container, or ask the user.
- [ ] 3.3 Mention both checks in the README's doctor section. Verify: grep.
- [ ] 3.4 Run `make check` until it passes, then commit: `feat(doctor): check the integration's id and origin`.
