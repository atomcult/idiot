# Tasks

## 1. The systems merge in idiot-helper

- [x] 1.1 In `tools/idiot-helper/src/snapd_state/views.rs`, add:
  - a `systems` file parser (`source`, `seed`, `modeenv` lines);
  - the merge with `data.seeded-systems` and `data.default-recovery-system`, giving rows in label order with model, revision, seed time and the flags `current`, `default`, `recovery`, `good`, `not seeded` and `missing`;
  - `current` by mode, as the spec says;
  - snapd's three action tables, with a comment naming `overlord/devicestate/devicemgr.go`;
  - `list_systems` and `show_system`, whose detail shows grade, timestamp, time made default, seed refresh and the derived actions labelled "snapd offers (run mode)";
  - `(none)` with "not an Ubuntu Core 20+ system", and the "seed not read" note for state-only sources.

  Add fixtures to `src/testdata/`: a state with two `seeded-systems` entries and a `default-recovery-system`, and a systems file with a third, unseeded label and modeenv lines. Verify with unit tests for each spec scenario: two systems after a remodel, never seeded, actions on current, a state file, classic (none), missing from the seed, and recover-mode `current` from modeenv.
- [x] 1.2 Wire it up in `snapd_state.rs`:
  - `snapd-state --list systems [--systems <file>] <state>`;
  - `--show systems <label>`;
  - `--json-systems`, printing the spec's JSON array, with `in-seed` null when state-only and `actions` as mode names.

  Verify with a unit test that the JSON round-trips through serde_json with the spec's field names, and run `cargo test -p idiot-helper`.
- [x] 1.3 In `ui/state.rs`:
  - add the Systems tab on key 4 and move the Tree to 5;
  - accept `--view systems` and `--systems <file>`;
  - Enter on a system with a `seeded-systems` entry opens the Tree at `data.seeded-systems.[i]`;
  - show the "seed not read" note in the top line;
  - update the `?` help.

  Verify with explorer tests for "Tree at a system", "Keys for the views" and the existing tab tests on their new keys.
- [x] 1.4 Run `make check`, then commit `feat(helper): the state explorer's Systems view`.

## 2. Reading the seed and modeenv in sh

- [x] 2.1 In `share/image.sh`:
  - `image_read_model` keeps every label under `systems/` and writes `systems.tsv` (label, brand-id, model, revision, grade, timestamp from each model's headers), keeping `label` and `model` as the first system's;
  - `image_read_data` also records `modeenv.tsv` (`mode`, `recovery_system`, `current_recovery_systems`, `good_recovery_systems`) from the modeenv it already reads;
  - update the file's header comment.

  Verify by loading bare-host's synthetic image locally with two labels and checking both files.
- [x] 2.2 In `cmd/inspect/state`:
  - write the `systems` file in the work directory for each source (the image path from `image_load`'s files before the image dir is removed);
  - for a running VM, one `_guest sh -c` without sudo that prints the `seed` and `modeenv` lines;
  - `--local` reads `/var/lib/snapd/seed/systems` and `/var/lib/snapd/modeenv` when present;
  - a state file or stdin gives `source state-only`;
  - pass `--systems` to `ui state`;
  - accept `--view systems` in `--view`, and `--view systems --json`, printing `snapd-state --json-systems`; fail other `--view` with `--json`, and `-o` with `--view`, with the usage message;
  - update the help (`--view` values, keys 1–5).

  Verify with `idiot inspect state --view systems --json` on a synthetic booted image and on a state file (state-only), `--view changes --json` failing, and the explorer opening on Systems with `--view systems`.
- [x] 2.3 In `cmd/inspect/image`, print `Recovery systems:` after the model: one line per `systems.tsv` row with `<brand-id>/<model>` and the revision, marked `installed from` and `recovery` from `modeenv.tsv`, with no marks when modeenv is unreadable (encrypted). Verify on a fresh synthetic image (one system, no marks) and a booted one with two systems.
- [x] 2.4 Update the README (`inspect state` lines and the explorer's tabs, `inspect image`), `skills/using-idiot/references/commands.md` (both rows) and `SKILL.md` (the Tasks table's `inspect state` row: recovery systems, `--view systems --json`). Run `make check`, then commit `feat(inspect): recovery systems in inspect state and inspect image`.

## 3. Tests

- [x] 3.1 In `tests/bare-host.d/inspect`:
  - the synthetic image gets a second label under `systems/` with its own model;
  - the synthetic `state.json` gets `seeded-systems` (the first label only) and `default-recovery-system`;
  - the booted image's modeenv gets `recovery_system` and `current_recovery_systems`.

  Check that:
  - `inspect image` lists both systems with the expected marks;
  - `inspect state --view systems --json` on the image gives two elements, the first `current` and `default`, the second `seeded: false` and `in-seed: true`;
  - on the extracted state file, `in-seed` is null;
  - `--view changes --json` fails with the usage message.

  Run `make check`, then commit `test(bare-host): recovery systems`.
- [ ] 3.2 Have the user build the snap and run `tests/bare-host` (24.04, and 26.04 with `--boot download --kvm`), and fix any failures. Also have them check, by hand, a VM with a Launchpad user: `idiot inspect state --name <vm> --view systems` shows the image's label as `current`, `recovery` and `good`. The bare-host VM can't, because its ubuntu-data is encrypted and it has no ssh user.
  - 2026-12-02: bare-host passed on 24.04 and 26.04. The manual check on a VM with a Launchpad user is still to do.
