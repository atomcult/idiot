## Why

Ten renamed commands still run under their old names (`auth login`,
`store roles`, `vm console-log`, …), each with a note pointing at the new
one. They were kept so existing users wouldn't break, but no one depends
on the snap yet. Before the first announced release is the cheapest time
to drop them: help, completion and docs already show only the new names,
and every alias is more dispatcher code and more bare-host checks to keep
working.

## What Changes

- **BREAKING** The old names stop working. `store assertion`,
  `inspect assertion`, `assertion pick`, `assertion repos`, `auth login`,
  `auth logout`, `clean all`, `store roles`, `inspect changes` and
  `vm console-log` fail the way any unknown word does, with no note.
- `share/aliases.sh` (`IDIOT_ALIASES`, `alias_resolve`, `alias_note`) and
  the dispatcher's rewrite before dispatch are removed.
- `cmd/vm`'s `console-log` case and `do_console_log` are removed.
- The checks for the aliases go: `tests/unit/aliases.sh`,
  `tests/bare-host.d/aliases` and the `inspect changes` step in
  `tests/bare-host.d/inspect`. Its two help checks move to
  `tests/bare-host.d/help`: the main help lists every command once, and no
  help lists a removed name.
- The scenarios in other specs that ran an old name now say it fails.

Stdout and the eval file are unchanged for every remaining command. The
old names printed what the new commands print, so a script that still
uses one now fails instead. No new runtime dependencies; the snap stages
nothing new.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-layout`: the "Old command names" requirement is removed.
- `shell-integration`: the host side decides where a command runs from
  its words as given, with no alias resolved first.
- `clean`: the `clean all` scenario now fails as an unknown word.
- `store`: the `store roles` scenario now fails as an unknown subcommand.
- `vm`: the `vm console-log` scenario now fails without touching a VM.

## Impact

- Code: `idiot` (dispatcher), `share/aliases.sh` (deleted), `cmd/vm`.
- Tests: `tests/unit/aliases.sh` (deleted), `tests/unit/host-side.sh`,
  `tests/bare-host.d/aliases` (deleted), `tests/bare-host.d/inspect`,
  `tests/bare-host.d/help`, and the check list in `tests/bare-host`.
- Docs: CLAUDE.md's layout line for `aliases.sh`, and the "`inspect
  changes` is an alias" note in `skills/using-idiot/references/commands.md`.
- Users: anyone with an old name in a script or in their shell history
  has to use the new one. The release notes should list the ten.
