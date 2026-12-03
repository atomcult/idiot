## Context

`share/aliases.sh` maps nine old word pairs to their new commands
(`IDIOT_ALIASES`). The dispatcher (`idiot`, around line 128) rewrites `$@`
before it picks a command, so counting, help and the snap's host-side
decision all see the new words. It prints `note: 'idiot <old>' is now
'idiot <new>'` first. `vm console-log` is the tenth alias. It is a
`case` arm in `cmd/vm` (`do_console_log`), because its VM is a
positional argument where `vm logs --console` takes `--name`.

Nothing else reads the module. Help and Tab completion already leave the
old names out.

## Goals / Non-Goals

**Goals:**
- Remove all ten old names and the code that serves them.
- Old names fail the way any unknown word fails in that place, with no
  note and nothing on stdout.
- Keep the useful help checks that lived in the aliases bare-host check.

**Non-Goals:**
- Other compatibility code that isn't a command name: repairing
  credentials saved by v0.2.0 and earlier, the note about packages from a
  core24 build, and the integration-version note. Each of those protects
  data or shells, not muscle memory, and is decided separately.
- Suggesting the new name for a removed one ("did you mean").

## Decisions

**Delete the module instead of emptying the list.** An empty
`IDIOT_ALIASES` would keep the mechanism for the next rename. But a
project with no users yet can rename without it, and adding the module
back is a revert away. Deleting it also takes an `include` off every
dispatch.

**Old names fail through the existing paths.** `auth`, `store`,
`inspect` and `assertion` reach `dispatch_subcmd`'s "unknown subcommand".
`clean all` reaches `clean`'s unknown-word error. `vm console-log` falls
to `vm`'s default arm, which takes the word as an image or VM name. The
spec says that must fail without booting or creating a VM. The apply step
checks that `do_run` refuses a name that is neither a file nor a saved VM
before it creates any state, and fixes that path if it doesn't.

**Spec scenarios are rewritten, not dropped.** The validator won't let a
MODIFIED requirement lose a scenario. The three "Old name" scenarios
(`clean`, `store`, `vm`) now say the old name fails. That is also the
behaviour worth checking. `command-layout`'s whole requirement is
REMOVED. Its Purpose line still mentions "old names that keep working
after a rename", and the archive's sync edits that by hand.

**The help checks move to `tests/bare-host.d/help`.** "The main help
lists every command once" and "no help lists an old name" guard help, not
aliases. The second becomes "no help lists a removed name", with the same
patterns.

## Risks / Trade-offs

- Someone on edge with an old name in a script → it fails. The
  release notes list the ten old names and their new ones.
- `vm console-log` might make `do_run` create state for a VM named
  `console-log` → checked and covered by the vm scenario (above).
