# Tasks

## 1. `assertion sign --force`

- [x] 1.1 Add `--force` to `cmd/assertion/sign`:
  - the help, and `USAGE`;
  - it replaces an existing output file (`as_write … 1`) and says
    `Replaced <file>`;
  - without it, the refusal message names `--force`.

  Add a unit test in `tests/unit/assertion-sign.sh` with a stub `snap`
  on PATH that prints a fixed signed assertion and lists one key. The
  test checks that sign refuses an existing `.assert` without `--force`
  and replaces it with `--force`. Verify with `make test-sh`.
- [x] 1.2 Commit: `feat(assertion): sign --force replaces the signed file`.

## 2. `--sign` on the command line

- [ ] 2.1 In `cmd/assertion/new` and `cmd/assertion/edit`:
  - parse `--sign`, `-k`, `--chain` and `--no-chain`;
  - refuse `--sign -o -`, `--sign` on a confdb-control, and `-k`/chain
    options without `--sign` and without a terminal;
  - compute the chain default (system-user: on);
  - after `as_write`, run `cmd/assertion/sign` (`--force` from edit);
    on failure, say `idiot assertion sign <draft>` and exit with its
    status;
  - add the options to the help.

  Extend `tests/unit/assertion-sign.sh`, using the stub `snap`, to
  cover:
  - `new system-user --sign` writing both files, with the chain flag
    passed to the stub;
  - `--no-chain`;
  - `--sign -o -` refused;
  - a failing stub leaving the draft and naming the retry.
- [ ] 2.2 After a plain write in `share/assertion.sh` (`as_write`'s
  callers in new and edit, not sign), say `Sign it with: idiot assertion
  sign <draft>`, or for a confdb-control the `idiot vm control` line.
  Unit-test the hint for a system-user written with `--no-edit`.
- [ ] 2.3 Add `--sign --chain --no-chain` to completion (`-k` completes
  nothing, as now). Update `skills/using-idiot/references/commands.md`
  (the `assertion new`, `assertion edit` and `assertion sign` rows). Run
  `make check`.
- [ ] 2.4 Commit: `feat(assertion): --sign writes and signs in one go`.

## 3. The `s` key in the sheet

- [ ] 3.1 In `tools/idiot-helper/src/ui/draft.rs`:
  - `s` runs `w`'s checks and quits with `sign=1` in the result;
  - the footer and `?` list it for every type but confdb-control;
  - the module doc lists `sign=1`.

  Add ui tests: `s` with an error stays open; `s` on a clean
  system-user gives `password=none\nsign=1\n`; `?` for a
  confdb-control has no `s`.
- [ ] 3.2 In `as_sheet`, read `sign=1` into `as_sign`, kept across
  reopenings, so new and edit sign as with `--sign`. Check with a
  scratch-prefix install on a pseudo-terminal: `s` on a system-user
  with the stub `snap` writes `.json` and `.assert`.
- [ ] 3.3 Run `make check` and `make test`. Commit:
  `feat(ui): s writes and signs the draft`.

## 4. Integration

- [ ] 4.1 Run `openspec validate --all`, and run `make test` once more.
