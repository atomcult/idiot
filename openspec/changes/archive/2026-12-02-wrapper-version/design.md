## Context

`idiot init` prints the integration from `cmd/init` alone: the wrapper
function, `_idiot_prompt`/`__idiot_prompt`, and the completion functions
(which talk to `share/complete.sh` through `idiot __complete`'s plain
output). The only staleness idiot detects today is a wrapper with no eval
file (`require_wrapper`, doctor's `✗`).

`make install-sh` already writes `share/version`; the snap's part runs
`make … install-sh`, so anything it writes reaches the snap too.

After `shell-integration-fixes`, `_counted` in the dispatcher runs once per
command, under the wrapper only, and is skipped for help, version, status,
prompt, init and `__complete`.

## Goals / Non-Goals

**Goals:**
- The note appears exactly when the shell's functions differ from what
  this install would print, and costs no extra process per command.
- No step a developer has to remember when changing `cmd/init`.

**Non-Goals:**
- Reloading the integration automatically. Re-sourcing would run
  `idiot init` inside every wrapped call and could clobber a function the
  user wraps.
- Detecting a changed `share/complete.sh` protocol. `cmd/init` and
  `complete.sh` change together when the protocol does.

## Decisions

**The id is the checksum of `cmd/init`, recorded at install.** `make
install-sh` writes `cksum < cmd/init` (sum and size) to `share/init-id`.
`share/common.sh` reads it with `read` (no fork) into the install's id.
In a checkout with no `share/init-id`, `idiot init` and `idiot doctor`
compute it with `cksum`; the dispatcher skips the check rather than fork
on every command.
- A protocol number bumped by hand was the alternative. It needs
  discipline, and a missed bump means the check says nothing.
- The release version was the other alternative. Every snap refresh would
  then ask for a reload, contradicting "after a snap refresh nothing needs
  reloading".
- A change to `cmd/init`'s comments alone triggers a note. That's a
  harmless false positive, and rare.

**The note lives in `_counted`.** That is already the one point a command
passes once, under the wrapper, and never for prompt or completion. It
compares `IDIOT_INIT_ID` with the install's id and `say`s one line, using
the same `idiot init` hint `require_wrapper` gives for the shell.

**A snap integration on a source install is `✗` in doctor, not a note.**
Before `shell-integration-fixes` it was reached by loading the source
integration after the snap's. Afterwards it needs the source executable
run in a snap-loaded shell (`~/.local/bin/idiot doctor`). It's rare
enough for doctor alone. The test is `IDIOT_SNAP` set, `SNAP` unset, and
`IDIOT_ROOT` not under `/snap/`.

## Risks / Trade-offs

- [`share/init-id` missing from an install made by hand] → The check is
  skipped, which is today's behaviour.
- [A long-lived shell sees the note on every command until it reloads] →
  It's one line, and the fix is the command it names.
