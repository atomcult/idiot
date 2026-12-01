# Design

## Context

The explorer is in `cmd/inspect/state`. `_explore` loops over
`_view_once`, and each pass pipes the output of `idiot-helper snapd-state
--list <view>` into a new fzf. That fzf's preview runs `idiot-helper
snapd-state --show <view> <key>` once per highlighted row. The parser,
redaction and every report already live in Rust, in
`tools/idiot-helper/src/snapd_state.rs`, `snapd_state/views.rs` and
`snapd_state/redact.rs`. The shell side only finds the source (a file,
stdin, a VM over ssh or its overlay, or `--local`) and writes the redacted
copy that the helper reads.

There are about 20 commands with fzf pickers, and each passes its own
flags. `share/fzf.sh` has one helper, `fzf_pick_from_dir`. The fzf
version varies:
- the snap runs resolute's fzf, packaged in the snap;
- a source install uses the host's (noble ships 0.44.1).

`inspect state` is a host command. idiot-helper runs host-side only.

## Goals / Non-Goals

**Goals:**
- One process for the whole exploration, so there is no relaunch, and
  going back keeps the row and the filter.
- One terminal UI layer in idiot-helper that `ui-assertion-form` reuses.
  It owns the layout, palette, keys, terminal restore and size checks.
- A modern look that holds up on a serial console: 80×24, 16 colours, no
  mouse.

**Non-Goals:**
- Replacing the fzf pickers with the terminal UI. They are confined
  commands, and fzf is the one tool confined commands may run.
- Mouse support, themes, or user-configurable keys.
- Changing what any view shows, or how redaction works.
- Any network access from idiot-helper.

## Decisions

### The terminal UI lives in idiot-helper, built with ratatui and crossterm
The user chose Rust in idiot-helper. ratatui gives layout, tables, tabs
and scrolling. crossterm gives raw mode, the alternate screen, key and
resize events and signal-safe restore, with no C dependencies, and it
links statically as the rest of idiot-helper does.

Alternatives considered:
- **Better fzf** (one fzf run with `reload`/`transform` bindings): that
  removes the relaunch, but fzf still can't fold a tree, keep two panes'
  state or draw tabs. The hacky feel would stay.
- **A separate `idiot-ui` binary**: it would need the `snapd_state` code
  shared through a workspace crate, and it would be one more binary to
  find, patch and test. idiot-helper already owns terminal code (the
  console relay), so it is the natural home.
- **dialog or whiptail**: they look dated, can't do a split pane, and
  would have to be staged in a component.

This changes the rule "sh owns the UX" in one bounded way. A screen is a
leaf, like fzf: sh decides when to open it and what to do with its
result, and the screen only draws and edits. CLAUDE.md's description of
idiot-helper is updated to say so.

### Module layout
```
tools/idiot-helper/src/ui/
  mod.rs       Terminal guard (raw mode + alt screen, restored on Drop,
               panic hook, SIGTERM/SIGHUP via crossterm), size check,
               the event loop: draw, then read a key or a resize
  theme.rs     the palette: 16 ANSI colours, NO_COLOR -> plain
               + reverse for the selection
  widgets.rs   the chrome (top line with tabs, bottom breadcrumb and
               keys), a filterable list keeping the selection,
               a folding JSON tree, the help overlay
  state.rs     the explorer: views over the parsed, redacted state,
               a back stack of (view, selection, filter, tree path)
```
`main.rs` gains `"ui" => ui::run(rest)` with `ui state <file> [--view v]
[--source <label>] [--redacted <n>]`. The explorer reuses the existing
report functions for its detail text. Those functions build strings, so
they gain a variant that returns ratatui `Line`s instead of ANSI.

### The back stack holds the whole place
Each step pushes `(view, selected index, filter text, tree path)`. Going
back pops one entry and restores it exactly, as the "Back to where you
were" scenario requires. Escape clears an active filter before it pops.

### Narrow terminals stack the panes
At 100 columns or more, the list and the detail sit side by side (about
45/55). Below that, the list is on top and the detail below. This keeps
80×24 serial consoles readable. The minimum is 60×16: below it, a single
line asks for more room.

### Picker look through one `pick` wrapper
`share/fzf.sh` gains `pick <title> [fzf args…]`. It runs `fzf` with:
- `--border=rounded --border-label=" <title> "`;
- `--layout=reverse --info=inline-right`;
- the palette as `--color=prompt:6,pointer:6,hl:-1:bold,hl+:-1:bold,header:-1:dim,info:-1:dim,border:-1:dim`,
  or `--color=bw` under `NO_COLOR`;

and then the caller's own arguments, so a caller can still override
anything. Every fzf call in `cmd/` and `share/` moves to `pick`, and
`fzf_pick_from_dir` uses it. All of these options exist in fzf 0.44, so
the pickers work on a noble host.

Alternative: setting `FZF_DEFAULT_OPTS`. That would leak into fzf runs the
user starts under `idiot run --shell`, and would mix with the user's own
`FZF_DEFAULT_OPTS`. A wrapper scopes the look to idiot.

### Testing
- **Rust unit tests:** render each view into ratatui's `TestBackend`
  (80×24, 120×40, 50×12, `NO_COLOR`) and send scripted keys, to check
  rows, the breadcrumb, back-with-position and the size message.
- **bare-host:** a new check runs `idiot inspect state` on the booted
  image's state under `script`, as the vm console test does. It sends
  keys (`2`, `/`, a filter, Enter, Backspace, `q`), then checks the exit
  code and that the terminal was restored: the captured output ends by
  leaving the alternate screen.

## Risks / Trade-offs

- **Binary size:** ratatui and crossterm add about 1 MB. → That is
  acceptable next to the components, which are far larger. Check the size
  in the snap build.
- **Odd serial terminals** (a missing terminfo entry, no alternate
  screen). → crossterm emits plain VT100 sequences and needs no terminfo.
  `TERM=dumb` is refused with the `--json` hint.
- **An old fzf on a host install** (older than 0.44, no `--border-label`).
  → `pick` drops `--border-label` when `fzf --version` is older than
  0.35, so the look degrades and nothing breaks.
- **The UX moves partly into Rust.** → Screens stay leaves with plain
  inputs and outputs, and every command keeps its no-terminal path in sh.
- **Muscle memory for the old alt-keys.** → `?` lists the keys, and the
  bottom line always shows the main ones.

## Migration Plan

Nothing to migrate: no stored data changes. To roll back, revert the
commits. The fzf explorer is gone in a single commit, so reverting that
commit brings it back.
