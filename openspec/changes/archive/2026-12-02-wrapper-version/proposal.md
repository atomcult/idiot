# Proposal

## Why

The functions `idiot init` prints change between releases (completion, the
prompt segment, the eval-file handling), but a shell keeps the ones it
loaded until the user runs `idiot init` again. Nothing records which
integration a shell loaded, so neither the commands nor `idiot doctor` can
say "re-run init". The README says idiot tells you when a reload is needed;
that is only true for wrappers older than the eval file (`require_wrapper`).

## What Changes

- **An integration id.** Installing idiot (`make install-sh`, and so the
  snap build) writes `share/init-id`: the checksum of `cmd/init`, the file
  that prints the integration. A checkout run in place works it out when
  asked.
- **`idiot init` exports `IDIOT_INIT_ID`** with that id, for bash, zsh and
  fish, from either install.
- **Commands say when the shell's integration is older.** A command run
  under the wrapper (one that is counted) whose `IDIOT_INIT_ID` is unset or
  differs from the install's prints one line on stderr, naming the
  `idiot init` command for the shell, then runs as usual. Help, version,
  status, prompt, init and Tab completion never print it. A checkout with
  no `share/init-id` skips the check.
- **`idiot doctor` checks it:**
  - `!` when the integration is from another version of `cmd/init`, with
    the command to reload it;
  - `✗` when the shell loaded the snap's integration (`IDIOT_SNAP` set) but
    the idiot running is a source install, so its state and tools come
    from the snap.
- The README's "idiot tells you when it's needed" becomes true; the skill
  mentions the note.

The eval file doesn't change. `idiot init`'s stdout gains one export
(`IDIOT_INIT_ID`). Commands' stdout doesn't change; the note is on stderr.
No new runtime dependency: `cksum` runs at install time, and at run time
only in a checkout (`idiot init`, `idiot doctor`). The snap stages nothing
new.

This change lands after `shell-integration-fixes`, which makes counting
happen once per command (the note uses the same point).

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `shell-integration`: an ADDED requirement, "Integration id", for the
  export and the note.
- `doctor`: "Shell integration and install checks" gains the id check and
  the snap-integration-on-a-source-install check.

## Impact

- `Makefile` (`install-sh`): writes `share/init-id`. `snap/snapcraft.yaml`
  needs nothing if its part runs `install-sh`; check.
- `share/common.sh`: `IDIOT_INIT_ID` of the install (read from
  `share/init-id`, or empty), and `init_id` for a checkout (cksum).
- `cmd/init`: the export in all three shells.
- `idiot` (`_counted`): the note.
- `cmd/doctor` (`check_integration`): the two checks.
- `tests/bare-host.d/doctor`, `tests/bare-host.d/prompt`: checks in
  tasks.md.
- README (integration section, the line on upgrading),
  `skills/using-idiot/references/classic-vs-core.md`.
