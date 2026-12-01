## ADDED Requirements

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
