# Proposal

## Why

A review found small faults in the shared plumbing, `clean` and
`doctor`:
- **`require git` never fails.** `share/common.sh` defines a `git()`
  function (the dimmed wrapper), so `require`'s `command -v git`
  always succeeds. Without git, `idiot kernel` and `idiot example` get
  past `require git` and fail later with the shell's `git: not found`
  (status 127), with no install hint. `idiot model update` calls git
  with no `require` at all. `doctor` works around it with `unset -f`.
- **`idiot clean snaps` offers to remove idiot itself.** It lists every
  snap with an `x<N>` revision, so a sideloaded idiot (the usual
  development setup) is in its own list.
- **doctor's tool table has drifted** from the commands. It has no rows
  for `inspect state` (sfdisk, debugfs, mcopy, mdir, qemu-img, sudo,
  ssh), `assertion sign` and `auth keys` (snap), `model update` (git)
  or `run --sudo` (sudo). Nothing checks that it stays in step.
- **doctor can't tell a stale helper.** idiot-store, idiot-helper and
  idiot-fetch all say `0.1.0`, and doctor only checks that
  `--version` runs. After `make install-sh`, or a failed `make install`,
  old helpers run against new shell code.
- **Two leftovers have no `clean` target.** doctor tells the user to
  delete stale eval files with a long `find … -delete`, and the
  completion cache (`IDIOT_CACHE_DIR/complete/`) can only be removed by
  hand.
- **The bare-host help check** says it covers every command but checks
  ten hard-coded ones.

## What Changes

- **`require` ignores shell functions.** A tool counts as the host's
  only when `command -v` gives a path, as `tool_path` already does. So
  `require git` without git fails with git's install hint. `idiot model
  update` gets `require git "install the git package"`. doctor drops its
  `unset -f` workaround.
- **`idiot clean snaps` skips the running idiot.** Under the snap, the
  instance idiot runs from is never listed or removed.
- **`idiot clean eval`** lists and removes eval files older than a day
  in the eval-file directory (the user's own `idiot.??????` files only).
  **`idiot clean complete`** lists the completion cache with its size
  and removes it. Both work like `clean pkg`: listed first, confirmed,
  `-n` and `-y`. `idiot clean` with no word now covers all five.
  doctor's stale-eval-file hint becomes `idiot clean eval`.
- **doctor's tool table** gains the missing rows, and a test compares it
  with the literal `require`/`tool`/`tool_path` calls in `cmd/`.
- **The helpers report idiot's version.** `--version` prints
  `<name> <version>`, the version being `git describe --tags --always
  --dirty` at build time (`unknown` for a plain `cargo build`). doctor
  reports `!` for a helper whose version differs from the install's
  `share/version`, suggesting `make install`.
- **The bare-host help check** loops over every leaf and group in the
  installed `cmd/` tree.

stdout: `idiot clean` prints nothing on stdout, now as before. The
helpers' `--version` line (on their own stdout, read only by doctor)
changes from `0.1.0` to idiot's version. Nothing changes in the eval
file. No new runtime dependencies; the snap stages nothing new.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `bundled-tools`: "Finding a tool" says a shell function is not the
  host's copy.
- `clean`: "Confirmed removal" gains `eval` and `complete`, and skips
  the running idiot snap.
- `doctor`: "Tool and component checks" lists the commands it now
  covers; "Data directory checks" points stale eval files at
  `idiot clean eval`; a new "Helper versions" requirement.
- `repo-cloning`: a new "Git is required" requirement.

## Impact

- `share/common.sh`: `require`.
- `cmd/model/update`: `require git`.
- `share/clean.sh`, `cmd/clean`: `clean_list_snaps` excludes the
  instance; `eval` and `complete` list/remove functions; help.
- `cmd/doctor`: `_tool_table`, `check_tools` (no `unset -f`), the
  helper version lines, the stale-eval hint.
- `tools/idiot-store`, `tools/idiot-helper`, `tools/idiot-fetch`:
  `--version` from `IDIOT_VERSION`; `Makefile` (`helper`) and
  `snap/snapcraft.yaml` (the `helpers` part) pass it.
- Tests: `tests/unit/` from the `fast-tests` change if it has landed
  (tool table, `require`, `clean eval`/`complete`), else
  `tests/bare-host.d/`; `tests/bare-host.d/help`, `doctor`.
- README (clean, doctor), `skills/using-idiot/` (clean targets).
