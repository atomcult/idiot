## 1. `--snap <name>=optional` in the writer

- [ ] 1.1 In `share/assertion.sh`, make `as_vs_snap` handle `optional` beside `invalid`: the snap's `id` from the lookup, `presence optional`, no revision. Update its header comment. Verify: `idiot assertion new validation-set --snap hello=optional -o -` (with a credential, off a terminal) prints an entry with `"presence": "optional"` and no `revision`.
- [ ] 1.2 In `as_refresh_snap`, handle `optional` by setting `presence optional` and keeping any revision. Leave the existing rule that a channel turns only `invalid` back to `required`, and update the header comment. Verify: `idiot assertion edit <set.json> --snap core24=optional` on a pinned snap keeps its revision; `--snap core24=latest/stable` afterwards keeps it `optional`.
- [ ] 1.3 Update the `--snap` help lines in `cmd/assertion/new` and `cmd/assertion/edit` to name `=optional` and `=invalid` for validation sets. Verify: `idiot assertion new --help` and `idiot assertion edit --help`.
- [ ] 1.4 Add bare-host checks to `tests/bare-host.d/assertion-writer`, next to the existing validation-set ones: `--snap <snap>=optional` gives `"presence": "optional"` and no revision, and an edit making a pinned snap optional keeps its revision. Verify: run the checks in a `local:` container with the built snap, or ask the user to run bare-host.
- [ ] 1.5 Mention `=optional` in `skills/using-idiot/references/commands.md` and in the README's validation-set text. Verify: grep for `=optional` in both.
- [ ] 1.6 Run `make check` until it passes, then commit: `feat(assertion): mark a validation set's snap optional`.

## 2. "optional" in the draft sheet

- [ ] 2.1 In `tools/idiot-helper/src/ui/draft.rs` `channel_menu`, add an `optional` choice before `invalid` for validation sets, labelled something like "optional (it may be installed; a revision, if set, still holds)". Check that choosing it stores `optional` as the snap's pending channel, which the sheet already passes back for the writer to apply. Verify: `cargo test -p idiot-helper` with a new unit test that selects a validation-set snap, picks `optional`, and finds it pending as `optional`.
- [ ] 2.2 Check the pending row text reads well for `optional` ("→ optional when writing"), and adjust the wording if needed. Verify: the unit test from 2.1 or a render check.
- [ ] 2.3 Run `make check` until it passes, then commit: `feat(ui): offer optional in a validation-set snap's menu`.
