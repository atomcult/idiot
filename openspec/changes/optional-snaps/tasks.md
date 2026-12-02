## 1. Presence on `--snap`

- [x] 1.1 In `share/assertion.sh` `as_given_snaps`, parse `<name>[=<channel>][,<presence>]`:
  - `=optional`, `=required` and `=invalid` with no comma are a presence with no channel.
  - A presence other than `required` or `optional` after a comma is refused.
  - `invalid` after a comma is refused: `invalid` goes without a channel.

  Verify: `make check`, and the bare-host checks in 1.4.
- [x] 1.2 Give `as_model_snap`, `as_vs_snap` and `as_refresh_snap` a presence argument (empty: keep the draft's, or the default).
  - Refuse a presence on an essential snap: by name (snapd, the base, `as_essentials`' gadget and kernel names) before any lookup, and by looked-up type before writing the record.
  - Keep "an invalid snap given a channel becomes required" only when no presence is given.
  - Update the functions' header comments.

  Verify: on amd64, `idiot assertion new validation-set --no-edit -o - --snap core24=latest/stable,optional` gives `optional` with a revision; `--snap hello=optional` gives no revision; a model with `--snap pc=24/stable,optional` fails before contacting the store.
- [x] 1.3 Make `as_sheet_fill` pass each snap's presence from the records to those functions, so the sheet's choice holds. Verify: covered by 3.3's bare-host check.
- [x] 1.4 Add checks to `tests/bare-host.d/assertion-writer`:
  - a validation set with `=optional` (no revision) and `=latest/stable,optional` (revision);
  - an edit making a pinned snap optional (revision kept);
  - a model with `--snap <app>=latest/stable,optional`;
  - an essential snap given a presence (refused, nothing written).

  Verify: run in a `local:` container with the built snap, or ask the user to run bare-host.
- [x] 1.5 Update the `--snap` help in `cmd/assertion/new` and `cmd/assertion/edit`, the `--snap` syntax in `skills/using-idiot/references/commands.md`, and the README's assertion section. Verify: `--help` output, and grep for `,optional` in both docs.
- [x] 1.6 Run `make check` until it passes, then commit: `feat(assertion): give a snap's presence with --snap`.

## 2. console-conf and `--no-snap`

- [x] 2.1 Add the console-conf line to `as_essentials` for Ubuntu Core models whose base is `core24` or later (`console-conf <track>/stable`, optional, as an `extra` role). Handle `extra` in `as_model_essentials`:
  - Look it up and check for a revision for the architecture.
  - On a terminal, ask with the proposal as the default; `none` leaves it out.
  - Without a terminal, include it.
  - With no revision, leave it out with a note on stderr.
  - Skip it when editing, and for `--from` and `--from-store`.

  Verify: on amd64, `idiot assertion new model --no-edit -o - --set model=t --set base=core24` lists console-conf at `24/stable`, `optional`; `--set base=core22` doesn't.
- [x] 2.2 Parse `--no-snap <name>` in `cmd/assertion/new` (and pass it to `share/assertion.sh`). It leaves a proposed non-essential snap out and refuses an essential one. Add it to the help. Verify: `--no-snap console-conf` leaves it out; `--no-snap snapd` fails.
- [x] 2.3 Update the existing bare-host essentials checks in `tests/bare-host.d/assertion-writer` that list the snaps of a new core24 or core26 model, so they expect console-conf. Add checks for `--no-snap console-conf`, for a core22 model with no console-conf, and for `--from` adding none. Verify: bare-host in a `local:` container, or ask the user.
- [x] 2.4 Mention console-conf and `--no-snap` in `skills/using-idiot/references/commands.md` and the README. Verify: grep.
- [x] 2.5 Run `make check` until it passes, then commit: `feat(assertion): propose console-conf in new Ubuntu Core models`.

## 3. `p` in the draft sheet

- [ ] 3.1 In `tools/idiot-helper/src/ui/draft.rs`, add `p` on a snap row:
  - A model cycles `required` and `optional`.
  - A validation set cycles `required`, `optional` and `invalid`; `invalid` removes `revision`.
  - On an essential snap (snapd, the base, type gadget or kernel), `p` changes nothing and shows a message.

  The checks run again after `p`, as after any change. Verify: `cargo test -p idiot-helper`, with unit tests for each cycle and the essential-snap message.
- [ ] 3.2 Add `p` to the sheet's help overlay and the snap row's hint ("Enter picks its channel · p presence · d removes it"). Verify: a unit test on the rendered help text, or an existing render test extended.
- [ ] 3.3 Add a bare-host check that sends `p` to console-conf in a model's sheet and checks the written presence, if the existing sheet checks drive keys. Otherwise, note in the test file that 3.1's unit tests cover it. Verify: bare-host, or the note.
- [ ] 3.4 Run `make check` until it passes, then commit: `feat(ui): change a snap's presence with p in the draft sheet`.
