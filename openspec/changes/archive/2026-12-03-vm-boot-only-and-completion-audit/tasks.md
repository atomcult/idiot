# Tasks

## 1. vm has no boot shortcut

- [x] 1.1 `cmd/vm`:
  - `main`'s unknown-word case dies with `unknown subcommand: <word> —
    see: idiot vm --help`;
  - `_vm_help`'s usage is `idiot vm <subcommand> [args...]` only, and
    its closing boot lines go;
  - boot's help loses `(the same, shorter)`.

  Add `tests/unit/help.sh` checks:
  - `vm --help` has no `boot --help` line;
  - `vm foo --help` and `vm core.img` (with an existing file) fail with
    `unknown subcommand`;
  - `vm boot --help` is unchanged.
- [x] 1.2 Rewrite the shortcut uses as `idiot vm boot …` in:
  - `cmd/doctor`'s hints and `share/vm.sh` comments;
  - README.md, STYLE.md (the long-group example's ending) and
    `skills/using-idiot`;
  - `tests/bare-host.d/{vm,data,no-python,doctor}`.

  Check with `grep -rn 'idiot vm -'` and the `idiot vm <file>` forms
  that nothing but help-text examples of `vm boot` is left. Run `make
  check`.
- [x] 1.3 Commit: `feat(vm)!: drop the boot shortcut; unknown words fail`.

## 2. Files only where a file goes

- [x] 2.1 In `share/complete.sh`'s `_cp_help`:
  - add `v` (an option's placeholder) and `u` (positional placeholders
    from the usage line) records;
  - fix the literal-value parser so `[,optional]` gives nothing;
  - change the fallback to files only for a file-ish placeholder, else
    nothing.

  Update `tests/unit/complete.sh`:
  - the vm shorter-form cases become `example`'s;
  - add the spec scenarios "No arguments", "A new name", "A file option
    that offered nothing" and the `--snap` bracket.
- [x] 2.2 Fix help placeholders the fallback depends on, wherever a
  position's placeholder doesn't say what it takes (for example
  `--name <vm>` where `<name>` means a VM, and a missing `<file>` in a
  usage line). List each change in the commit message. (None needed:
  the sweep found every file position's placeholder already names a
  file; `vm install` and `image build --snap`, a snap or a `.snap`
  file, get table rows instead.)
- [x] 2.3 Run `make check`, then commit: `fix(complete): files only where
  the help says a file goes`.

## 3. Names from idiot's state

- [x] 3.1 Add `complete_values` cases for:
  - VM names (`vm vars`, `vm tpm`, `--name <vm>`);
  - model repositories (`model remove`, `model update`);
  - installed packages (`pkg remove`, `pkg files`, `pkg show`);
  - sources (`pkg source remove`);
  - proposed snaps (`assertion new --no-snap`).

  Fix `vm install --cred`. Add `tests/unit/complete.sh` cases with
  seeded state for each.
- [x] 3.2 Run `make check`, then commit: `feat(complete): VMs, model
  repos, packages and sources from idiot's state`.

## 4. The sweep test

- [x] 4.1 Add `tests/unit/complete-all.sh` and
  `tests/unit/complete-all.table` (design §4). Fill the table from the
  sweep after groups 1–3, reviewing each row's kind against its help
  rather than copying output blindly. Check that removing a row makes
  the test fail with a message naming the missing position.
- [x] 4.2 Keep the test under 5 s (`time tests/unit/run complete-all`),
  and note the time in the commit. Run `make check`, then commit:
  `test(complete): every argument has a completion rule`.

## 5. Integration

- [x] 5.1 Run `make test`, then `openspec validate --all`. Lauren
  rebuilds the snap (`snapcraft clean idiot` first) and runs bare-host's
  `vm` and `complete` checks.
