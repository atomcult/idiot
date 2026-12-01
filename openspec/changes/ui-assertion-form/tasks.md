# Tasks

## 1. Store fill-ins that report instead of dying

- [x] 1.1 Refactor `as_model_snap` and `as_vs_snap` in `share/assertion.sh` so that a store problem (a snap the store doesn't show, no revision in a channel) can be collected as a `level, at, message` line in `${work}/store.tsv` instead of dying. Plain mode keeps dying with today's messages. Verify that bare-host `assertion-writer` passes unchanged under `IDIOT_UI=plain`.
- [x] 1.2 In `tools/idiot-helper/src/draft.rs`, expose the checker as a function returning problems, which `check_cmd` and the sheet both call. Unit tests show `draft check` output is unchanged. Run `make check`, then commit `refactor(assertion): store problems as data, check as a function`.

## 2. The draft sheet screen

- [x] 2.1 Add `src/ui/draft.rs` and `idiot-helper ui draft <draft.json> --type T --arch A --choices <dir> [--given h,…] [--problems f] [--snaps-cmd …] [--channels-cmd …] --result <file>`. It has:
  - the header rows, with given values marked and derived values dim;
  - the snaps table;
  - a live check after each change, with ✗/! marks, the highlighted row's problems and the counts in the top line.

  TestBackend tests cover "Whole draft at once" and "Live problem marks".
- [x] 2.2 Add in-place editing, the fixed-choice menus read from `--choices`, and the snaps table's `a`/`d`/channel menu, which runs the store commands lazily with a spinner and caches their output. Unit tests use fake commands for "Only released channels".
- [x] 2.3 Add `w`, refused while there are errors. On success it prints the draft on stdout and writes the result file (`password=…`). Add Escape with a confirm when the draft changed (exit 1), and `e`, which runs the editor on a 0600 copy: suspend, resume, re-parse and re-check. Add `idiot-helper ui check-size`. Unit tests cover "Writing refused with errors", "Cancelled" and an editor stand-in for "Through the editor". Run `make check`, then commit `feat(helper): the assertion draft sheet`.

## 3. The writer uses the sheet

- [x] 3.1 In `cmd/assertion/new` and `cmd/assertion/edit`, choose `as_ui=sheet` or `plain` (terminal, no `--no-edit`, `IDIOT_UI` not `plain`, `ui check-size`). In sheet mode, run the header functions without prompts, write the choices directory, and run the loop: sheet, read back, derive, store fill-ins, then reopen with `--problems` or finish. Then the password prompt if asked, and `as_write`. Verify by writing a model, a system-user and a validation set on a real terminal against the store.
- [x] 3.2 For edit mode, pre-raise a model's `revision` and show the file's revision beside it, and add the validation set's next-revision/new-sequence choice. Verify with `idiot assertion edit kiosk.json` on revision 2: writing without changes gives revision 3.
- [x] 3.3 Update the README, `assertion new --help` and `assertion edit --help` (the sheet's keys, and `IDIOT_UI=plain`), and `skills/using-idiot`. Run `make check`, then commit `feat(assertion): write and edit assertions in a draft sheet`.

## 4. bare-host

- [ ] 4.1 In `tests/bare-host.d/assertion-writer`, set `IDIOT_UI=plain` for the existing prompt-driven checks. Add sheet checks under `script`:
  - a model written with keystrokes, giving the expected JSON;
  - `w` refused with errors;
  - Escape writing nothing and exiting 0;
  - `edit` raising the revision.

  Run `make check`, then commit `test(bare-host): the assertion draft sheet`.
- [ ] 4.2 Have the user build the snap and run `tests/bare-host` (24.04 and 26.04), and fix any failures.
