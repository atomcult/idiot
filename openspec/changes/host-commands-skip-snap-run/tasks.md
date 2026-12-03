# Tasks

## 1. The dispatcher decides

- [ ] 1.1 `share/common.sh` `run_cmd`: on the host side of the snap (`IDIOT_SNAP` set, `SNAP` unset, an eval file), a confined command not asked for help re-runs through `/snap/bin/<instance>` with the resolved words, `FORCE_COLOR` kept and `IDIOT_COUNTED=1` exported; the confined path (`SNAP` set) hands host commands off as before
- [ ] 1.2 `idiot`: `_counted` returns at once when `IDIOT_COUNTED=1` and `SNAP` is set; the dispatcher drops an `IDIOT_COUNTED` it didn't set itself
- [ ] 1.3 `tests/unit/`: a stub `/snap/bin`-style launcher (on a path given through a test hook) shows confined commands re-run with the same words and environment, host commands and help run in place, an alias resolves before deciding, and counting happens once
- [ ] 1.4 `make check`, then commit `perf(snap): run host commands without snap run`

## 2. init calls the host-side idiot

- [ ] 2.1 `cmd/init`: under the snap, `IDIOT_BIN` is `$(snap_current)/lib/idiot/idiot` for the function and for completion in bash, zsh and fish
- [ ] 2.2 `tests/unit/`: init's output under a simulated snap calls the host-side path in all three shells
- [ ] 2.3 CLAUDE.md ("Confined and host commands") and the using-idiot skill: the function runs host commands, help and completion host-side; only confined commands go through `snap run`
- [ ] 2.4 `make check`, then commit `perf(init): call the snap's host-side idiot from the shell function`

## 3. Verify

- [ ] 3.1 `make test` passes
- [ ] 3.2 `tests/bare-host.d/`: from the function, a host command (`inspect`), a confined one (`store use`, exporting), `store list --account`, help and a Tab completion all work
- [ ] 3.3 After Lauren rebuilds: hyperfine through the function for `idiot` (help), `idiot version`, a host command's help, `idiot store use` and `__complete`, against today's numbers
- [ ] 3.4 `openspec validate --all`
