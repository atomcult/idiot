# terminal-ui Specification

## Purpose
How idiot's interactive screens behave and look: the full-screen terminal
UI's keys, size, colours and terminal handling, and the one look every fzf
picker shares, so the tool feels like one application.

## Requirements

### Requirement: Full-screen terminal UI
A full-screen screen of idiot (the state explorer, and any later one)
SHALL:
- draw on the terminal's alternate screen;
- work over a serial console or ssh with keyboard only;
- use only the 16 ANSI colours and bold, dim and reverse, so that it
  follows the terminal's colour theme;
- show a top line naming the screen, its source and its tabs, and a
  bottom line holding a breadcrumb trail and the main keys;
- redraw when the terminal is resized;
- restore the terminal as it found it (screen, cursor, echo and line
  mode) when it ends, whether it ends normally, on Ctrl-C, on SIGTERM or
  SIGHUP, or on an error.

The same keys SHALL work on every such screen:
- Up/Down and `k`/`j` move;
- PgUp/PgDn and Home/End jump;
- Enter opens;
- Backspace and Escape go back;
- Tab and Shift-Tab, or `1` to `9`, switch tabs;
- `/` starts a filter;
- `?` shows every key of the screen;
- `q` quits from anywhere.

Under `NO_COLOR` it SHALL use no colour, marking the selected row in
reverse video. It SHALL write nothing on stdout but what its command
prints, and messages only on stderr after the screen is restored.

#### Scenario: Interrupted
- **WHEN** the user presses Ctrl-C in the explorer
- **THEN** the terminal is back on its normal screen with echo on and the cursor shown, and the command exits 130

#### Scenario: Resized
- **WHEN** the terminal is resized from 120×40 to 80×24 while a screen is open
- **THEN** the screen redraws to fit, keeping the selected row

#### Scenario: No colour
- **WHEN** `NO_COLOR=1` is set and the explorer opens
- **THEN** no colour escape is drawn, and the selected row is in reverse video

### Requirement: Terminals a screen can't use
A full-screen screen SHALL need a terminal of at least 60 columns by 16
lines that isn't `TERM=dumb`. On a smaller or dumb terminal it SHALL draw
nothing and exit 1. It SHALL say on stderr what it needs, and the
command's other way to get the same data where there is one (for the
explorer, `--json` or `-o <file>`). A terminal made smaller than that while
open SHALL show only a line asking for a larger terminal, until it is
large enough again.

#### Scenario: Too small
- **WHEN** the user runs `idiot inspect state st.json` on a 50×12 terminal
- **THEN** the command exits 1 saying it needs at least 60×16 and suggesting `--json` or `-o <file>`

#### Scenario: Shrunk while open
- **WHEN** the terminal shrinks to 40×10 with the explorer open, then grows back to 80×24
- **THEN** the explorer shows only a request for a larger terminal, then the view as it was

### Requirement: One look for pickers
Every fzf picker idiot opens SHALL have the same look:
- a rounded border titled with what is being picked;
- the prompt as `"<noun>> "`;
- the list at the top under the prompt;
- the colours of the full-screen UI (prompt and pointer cyan, matches
  bold, headers and hints dim);
- with `NO_COLOR` set, fzf's monochrome theme.

The look SHALL NOT change what a picker offers, what it prints, or that
Escape cancels it. It SHALL work with fzf 0.44 or newer.

#### Scenario: Same look everywhere
- **WHEN** the user opens `idiot auth use` and then `idiot store use` without a name
- **THEN** both pickers show a rounded border titled with what they pick (`credential`, `store`) and the same colours

#### Scenario: Picker without colour
- **WHEN** `NO_COLOR=1` is set and the user runs `idiot profile use`
- **THEN** the picker is drawn in fzf's monochrome theme

### Requirement: Inline cards
A short interactive step (the login) SHALL draw as an inline card rather
than a full screen: a rounded pane, in the full-screen UI's colours (none
under `NO_COLOR`), drawn on the terminal at the cursor, with what was
above it left in place. It SHALL take only the lines it needs, and SHALL
leave its last frame in the scrollback when it ends, with a line saying
how it ended. That frame SHALL hold nothing secret.

A card SHALL draw on `/dev/tty` only, keeping stdout and stderr the
command's. It SHALL put the terminal back as it found it however it ends:
normally, on Escape, on Ctrl-C, on SIGINT, SIGTERM or SIGHUP, or on a
panic.

It SHALL need a terminal at least 60 columns wide and a few lines more
than the card is tall, that isn't `TERM=dumb`, and that answers when asked
where its cursor is. Where any of those fails, or with `IDIOT_UI=plain`,
the step SHALL ask with line prompts instead, as it did before cards, and
draw nothing.

#### Scenario: Card left in the scrollback
- **WHEN** the user finishes a login in the card
- **THEN** the shell prompt comes back under the card, which shows the values used and a success line, and no password

#### Scenario: Cancelled card
- **WHEN** the user presses Escape in the login card
- **THEN** the card's last frame says the login was cancelled, the terminal is as it was, and nothing is saved

#### Scenario: A terminal that can't say where its cursor is
- **WHEN** the login runs under `script` with its output going to a file
- **THEN** no card is drawn, and the plain prompts ask instead

#### Scenario: Plain on request
- **WHEN** the user runs `IDIOT_UI=plain idiot auth add work` on a terminal
- **THEN** no card is drawn, and the plain prompts ask instead
