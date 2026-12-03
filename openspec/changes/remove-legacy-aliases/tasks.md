## 1. Remove the aliases

- [ ] 1.1 Delete `share/aliases.sh`, and the `include aliases.sh` and rewrite block in `idiot`'s `main`
- [ ] 1.2 Remove `cmd/vm`'s `console-log` case and `do_console_log`, and its `include aliases.sh`
- [ ] 1.3 Check that `idiot vm console-log --previous a` fails without creating a VM state directory or starting qemu; fix the `do_run` path if it doesn't
- [ ] 1.4 Check that `idiot auth login work`, `idiot store roles --tsv`, `idiot clean all -n` and `idiot inspect changes` each fail with no note and nothing on stdout
- [ ] 1.5 Commit: `refactor!: remove the old command names`

## 2. Tests

- [ ] 2.1 Delete `tests/unit/aliases.sh`
- [ ] 2.2 `tests/unit/host-side.sh`: replace the alias check with one that `auth login work` goes confined unchanged (the host side resolves nothing)
- [ ] 2.3 Add a unit check that each of the ten old names fails with no `note:` line and empty stdout
- [ ] 2.4 Move the two help checks from `tests/bare-host.d/aliases` into `tests/bare-host.d/help`, then delete `tests/bare-host.d/aliases` and take `aliases` out of `tests/bare-host`'s check list and its usage comment
- [ ] 2.5 Remove the `inspect changes` step and its header line from `tests/bare-host.d/inspect`
- [ ] 2.6 Commit: `test: drop the old command names' checks`

## 3. Docs

- [ ] 3.1 CLAUDE.md: remove the `aliases.sh` layout line
- [ ] 3.2 `skills/using-idiot/references/commands.md`: drop "(`inspect changes` is an alias)"
- [ ] 3.3 Commit: `docs: no old command names`

## 4. Verify

- [ ] 4.1 `make check` and `make test` pass
- [ ] 4.2 `grep -rn` for the ten old names outside `openspec/changes/archive` finds only the delta specs and the removed-requirement migration text
- [ ] 4.3 `openspec validate remove-legacy-aliases --strict` passes
- [ ] 4.4 After a rebuild: `tests/bare-host` with the `help` and `inspect` checks passes
