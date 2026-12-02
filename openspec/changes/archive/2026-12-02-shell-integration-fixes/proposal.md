# Proposal

## Why

Five small faults in how the shell integration carries commands and values,
each confirmed by reading the code (the first also reproduced):
- **fish reads the eval file differently.** Every value and handed-off word
  is written with POSIX single quotes (`shell_quote`). Inside fish's single
  quotes, `\\` and `\'` are escapes: fish reads `'a\\b'` as `a\b`, and a
  value ending in `\` leaves the quote open, so the whole eval file fails to
  parse ("quotes are not balanced") and nothing in it runs. Under the snap,
  `idiot run grep 'x\\.y'` hands `x\.y` to grep. `idiot init fish` uses the
  same quoting for its exports and for the command path in its functions.
- **A source integration keeps the snap's host environment.** `idiot init`
  from a source install sets no `IDIOT_SNAP`, `IDIOT_DATA_HOME` or
  `IDIOT_CACHE_DIR` and clears none. After the snap's integration, loading
  the source one (which `idiot doctor` suggests when both are installed)
  leaves the source install reading the snap's state and bundled tools, and
  doctor then reports "from the snap".
- **Host commands are counted twice.** Under the snap, the confined side
  counts a host command and hands it off; the host-side run goes through
  the dispatcher again and counts it again. Only `doctor` avoids it, by
  counting only when the wrapper's eval file is there (the host-side run
  has none).
- **`--color` is looked for anywhere.** The dispatcher's pre-scan sets
  `FORCE_COLOR` for any `--color` before `--`, but only a leading `--color`
  is removed. `idiot run ls --color` forces idiot's colours, exports
  `FORCE_COLOR` into `ls`, and adds `--color` to the handoff;
  `idiot doctor --color` turns colour on and then dies with "unknown
  option".
- **Three hints use the old form** `eval "$(idiot lp set <username>)"`
  (`idiot vm ssh --help`, `idiot lp status`, and the "no Launchpad username"
  error). `lp set` now writes to the eval file and prints nothing, so the
  `eval` does nothing useful, runs `lp set` in a subshell outside the
  wrapper (where it refuses), and is not fish syntax.

## What Changes

- Values in the eval file (exports and handed-off words) are quoted in the
  syntax of the shell that will read it: fish's when `IDIOT_SHELL` is
  `fish`, POSIX otherwise. `idiot init fish` quotes its exports and the
  command path the same way.
- `idiot init` from a source install clears `IDIOT_SNAP`, and when it was
  set, the `IDIOT_DATA_HOME` and `IDIOT_CACHE_DIR` that came with it.
- A command is counted (and the daily credential-expiry warning checked)
  only when it runs under the wrapper with its eval file, as `doctor`
  already is, so a handed-off host command counts once.
- Only leading `--color` words are idiot's option. A `--color` later on
  the command line belongs to the command (or to the tool under
  `idiot run`).
- The three lp hints say `idiot lp set <username>`.

The eval file changes: under fish, values and handed-off words containing
`\` are written with fish's escapes, and the eval file of `idiot init` from
a source install gains the unsets above. A handed-off command no longer
carries `--color` unless a leading `--color` was given or `FORCE_COLOR` was
already set. Nothing changes on stdout. No new runtime dependencies.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `shell-integration`:
  - "Eval contract for stdout": values are quoted for the reading shell.
  - "Host environment from init": a source integration clears the snap's.
  - "Colour handling": only a leading `--color` is idiot's.
- `status`:
  - "Usage level": a handed-off host command counts once.

## Impact

- `share/common.sh`: a fish quoter beside `shell_quote`, and an eval-file
  quoter choosing by `IDIOT_SHELL`, used by `emit_export` and
  `emit_handoff`.
- `cmd/init`: fish exports and the fish functions' command path quoted for
  fish; the source integration's unsets for bash, zsh and fish.
- `idiot`: the `--color` pre-scan stops at the first other word;
  `_counted` returns early without the wrapper's eval file, and the doctor
  branch's own check folds into it.
- `cmd/vm`, `cmd/lp/status`, `share/lp.sh`: the hint text.
- `tests/bare-host.d/run`, `tests/bare-host.d/doctor`: the checks in
  tasks.md. Quoting round trips also belong in the fast tests of the
  `make test` change; if it has landed first, they go there too.
- The README's integration section, if it describes switching installs.
