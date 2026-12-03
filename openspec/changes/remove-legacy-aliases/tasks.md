## 1. Remove the aliases

- [x] 1.1 Delete `share/aliases.sh`, and the `include aliases.sh` and rewrite block in `idiot`'s `main`
- [x] 1.2 Remove `cmd/vm`'s `console-log` case and `do_console_log`, and its `include aliases.sh`
- [x] 1.3 Check that `idiot vm console-log --previous a` fails without creating a VM state directory or starting qemu; fix the `do_run` path if it doesn't
- [x] 1.4 Check that `idiot auth login work`, `idiot store roles --tsv`, `idiot clean all -n` and `idiot inspect changes` each fail with no note and nothing on stdout
- [x] 1.5 Commit: `refactor!: remove the old command names` (with group 2: the pre-commit hook's unit tests need both)

## 2. Tests

- [x] 2.1 Delete `tests/unit/aliases.sh`
- [x] 2.2 `tests/unit/host-side.sh`: replace the alias check with one that `auth login work` fails on the host side, with no snap run (an unknown subcommand never goes confined)
- [x] 2.3 Add a unit check that each of the ten old names fails with no `note:` line and empty stdout
- [x] 2.4 Move the two help checks from `tests/bare-host.d/aliases` into `tests/bare-host.d/help`, then delete `tests/bare-host.d/aliases` and take `aliases` out of `tests/bare-host`'s check list and its usage comment
- [x] 2.5 Remove the `inspect changes` step and its header line from `tests/bare-host.d/inspect`
- [x] 2.6 Commit: in 1.5's `refactor!: remove the old command names`

## 3. Docs

- [x] 3.1 CLAUDE.md: remove the `aliases.sh` layout line
- [x] 3.2 `skills/using-idiot/references/commands.md`: drop "(`inspect changes` is an alias)", and `store assertion --chain --raw` becomes `assertion fetch --chain --raw`
- [x] 3.3 Commit: `docs: no old command names`

## 4. Verify

- [x] 4.1 `make check` and `make test` pass
- [x] 4.2 `grep -rn` for the ten old names outside `openspec/changes/archive` finds only the delta specs and the removed-requirement migration text
- [x] 4.3 `openspec validate remove-legacy-aliases --strict` passes
- [x] 4.4 After a rebuild: `tests/bare-host` with the `help` and `inspect` checks passes (v0.12.0+git7: 812/818; the 6 failures are pkg's PPA check, a 503 from ppa.launchpadcontent.net)
