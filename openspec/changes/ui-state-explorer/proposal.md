# Proposal

## Why

idiot's interactive parts feel hacky next to the rest of the tool.
`idiot inspect state` starts a new fzf for every view, so the screen
flickers, the cursor's place is lost on the way back, and going back
depends on remembered state. Every picker also styles fzf its own way, or
not at all. A real terminal UI for the explorer, and one look for every
picker, make idiot feel like one modern application. This change also
lays the groundwork for the assertion draft sheet (`ui-assertion-form`).

## What Changes

- `idiot inspect state` on a terminal opens a full-screen terminal UI in
  place of the fzf explorer:
  - tabs for Snaps, Connections, Changes and Tree;
  - a list with a detail pane, and a breadcrumb trail;
  - Backspace/Escape goes back to the row you came from;
  - the detail pane holds a JSON tree that folds;
  - `/` filters as you type;
  - `?` shows the keys;
  - it never relaunches.

  The views, what they show and redaction are unchanged. `--json`, `-o`
  and the no-terminal error are unchanged.
- The terminal UI works at 80×24 over a serial console. It needs no mouse
  and uses only the 16 ANSI colours, so it follows the terminal's theme.
  It is monochrome under `NO_COLOR`, restores the terminal on exit, on
  Ctrl-C and on signals, and redraws on resize. When the terminal is too
  small, or is a `dumb` terminal, it says so and points at `--json`.
- Every fzf picker (`auth use`, `store use`, `profile use`, `arch set`,
  `model pick`, the VM and snap pickers, `store browse`, `inspect changes`
  and others) gets one shared look:
  - a rounded border titled with what is being picked;
  - the list at the top;
  - idiot's palette, the same as the terminal UI's;
  - fzf's monochrome theme under `NO_COLOR`.

  What each picker offers, returns and does on Escape is unchanged.
- **BREAKING (minor):** the explorer's view keys change from fzf's
  `alt-s`/`alt-c`/`alt-h`/`alt-t` to Tab, Shift-Tab and `1`–`4`. Only
  people who learned the old keys are affected.
- Nothing changes on stdout or in the eval file: the explorer and the
  pickers print and queue exactly what they do today.

## Capabilities

### New Capabilities
- `terminal-ui`: how idiot's interactive screens behave and look. It
  covers the full-screen terminal UI's conventions (keys, minimum size,
  colours, restoring the terminal, serial consoles) and the shared look of
  fzf pickers.

### Modified Capabilities
- `inspect`: "Exploring snapd's state" becomes the terminal UI explorer.
  The same views and previews stay, plus tabs, breadcrumbs, returning to
  the row you left, a folding tree and a filter. The old fzf keys are
  replaced.

## Impact

- **tools/idiot-helper:**
  - a new `ui` module (ratatui and crossterm, both pure Rust, statically
    linked);
  - a new `idiot-helper ui state <file>` subcommand that uses the existing
    `snapd_state` parser and redaction in-process;
  - the binary grows by about 1 MB.
- **New runtime dependencies:** none. The crates are built into
  idiot-helper, so the snap stages nothing new, and the idiot-helper part
  still builds with cargo.
- **cmd/inspect/state:** `_view_once` and `_explore` are replaced by one
  call to the helper. The `--view` option and redaction stay in place.
- **share/fzf.sh:** a new `pick` wrapper. Every `fzf` call in `cmd/` and
  `share/` goes through it. STYLE.md's picker section is updated to match.
- **Tests:**
  - Rust unit tests render the explorer to a test backend;
  - bare-host drives it under `script` with keystrokes, as the vm console
    test does.
- **Docs:** README, STYLE.md, and `skills/using-idiot` (the explorer's
  keys).
