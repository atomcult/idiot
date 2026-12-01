# Tasks

## 1. One look for pickers

- [x] 1.1 Add `pick <title> [fzf args…]` to `share/fzf.sh`. It gives a rounded border with the title, a reverse layout, inline info and idiot's palette, `--color=bw` under `NO_COLOR`, and drops `--border-label` on fzf older than 0.35. `fzf_pick_from_dir` uses it. Verify by running `idiot auth use` and `NO_COLOR=1 idiot profile use` on a terminal.
- [x] 1.2 Move every `fzf` call in `cmd/` and `share/` to `pick`, with a title naming what is picked. Verify with `grep -rn '\bfzf ' cmd share`, which should show only `pick` and `require fzf`, and by opening `store use`, `arch set`, `model pick`, `store browse` and `inspect changes` once each.
- [x] 1.3 Update STYLE.md's "Interactive pickers" section to say pickers use `pick` and give the title rule. Run `make check`, then commit `feat(ui): one look for every picker`.

## 2. The terminal UI layer in idiot-helper

- [x] 2.1 Add ratatui and crossterm to `tools/idiot-helper/Cargo.toml`. Create `src/ui/mod.rs` with:
  - a terminal guard (raw mode and the alternate screen, restored on Drop, from a panic hook and on SIGTERM/SIGHUP);
  - the 60×16 and `TERM=dumb` check;
  - the event loop with resize.

  Verify with a unit test that the guard's restore sequence is written when it is dropped.
- [x] 2.2 Add `src/ui/theme.rs` (16 ANSI colours, and plain with reverse for the selection under `NO_COLOR`) and `src/ui/widgets.rs`:
  - the top line with tabs, and the bottom line with the breadcrumb and keys;
  - a filterable list that keeps its selection;
  - a folding JSON tree;
  - the `?` overlay;
  - the "terminal too small" line.

  Add TestBackend unit tests at 80×24 and 50×12, and with `NO_COLOR`.
- [x] 2.3 Note in CLAUDE.md (idiot-helper) that idiot-helper draws idiot's full-screen screens as leaves, and that sh still owns the flow. Run `make check`, then commit `feat(helper): a terminal UI layer`.

## 3. The state explorer

- [x] 3.1 Add `src/ui/state.rs` and `idiot-helper ui state <file> [--view v] [--source <label>] [--redacted <n>]`. It has:
  - the Snaps, Connections, Changes, Tasks and Tree views over the parsed state, with detail panes from the existing reports as styled lines;
  - Enter on an item opens its tasks or its place in the Tree;
  - the side-by-side layout at 100 columns or more, stacked below that.

  Unit tests cover the spec's scenarios (kept revisions, failed change, tree at a snap, filtering the tree, `(none)`).
- [x] 3.2 Add the back stack of (view, row, filter, tree path) and the filter that Escape clears first. A unit test covers "Back to where you were" with scripted keys.
- [x] 3.3 Replace `_view_once` and `_explore` in `cmd/inspect/state` with one `helper idiot-helper` call to `ui state`. Pass the source label and the redacted count, keep `--view`, and keep the no-terminal error and the `--json`/`-o` paths. Verify by running `idiot inspect state` on a saved state file at 120×40 and 80×24, and with `NO_COLOR=1`.
- [x] 3.4 Update the README, `idiot inspect state --help` and `skills/using-idiot` with the new keys (Tab/`1`–`4`, `/`, Backspace, `q`, `?`). Run `make check`, then commit `feat(inspect): the state explorer in idiot's terminal UI`.

## 4. bare-host

- [x] 4.1 In `tests/bare-host.d/inspect`, run the explorer under `script` on the booted image's state. Send `2`, `/`, a filter, Enter, Backspace and `q`, then check for exit 0, nothing on stdout, and that the alternate screen was left. Also check that a 50×12 `stty` size fails with the `--json` hint. Run `make check`, then commit `test(bare-host): the state explorer`.
- [ ] 4.2 Have the user build the snap and run `tests/bare-host` (24.04 and 26.04). Check the idiot-helper size in the snap, and fix any failures.
