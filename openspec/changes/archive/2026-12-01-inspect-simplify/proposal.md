# Proposal

## Why

`idiot inspect state` now explores snapd's state in a full-screen
explorer, and two older `inspect` commands repeat parts of it, less well.
`inspect changes` is an fzf list of `snap changes`. The explorer's Changes
tab has the same changes, with their tasks, logs and highlighted `ERROR`
lines. `inspect image` prints a booted image's installed snaps,
connections and changes as plain text after its summary. Those are the
explorer's Snaps, Connections and Changes tabs, which already open on an
image (`idiot inspect state <img>`). Two ways to do one thing make idiot
harder to learn, and the plain-text copies drift from the explorer's.

## What Changes

- **BREAKING (with an alias):** `idiot inspect changes` is removed. The
  old name keeps working as an alias for `idiot inspect state --local
  --view changes`, with the usual one-line note that it has moved. That
  reads snapd's state with sudo, where `snap changes` didn't need it.
- **BREAKING:** `idiot inspect image` prints only what the seed says:
  - the model;
  - whether the image is pre-seeded;
  - the first-boot state;
  - the seeded snaps.

  On an image with readable snapd state, it ends with one line pointing to
  `idiot inspect state <img>`. It no longer prints the installed snaps,
  connections and changes.
- `inspect image --extract-state [<file>]` keeps working, but is no longer
  in the help. It saves the state as before (redacted, 0600,
  `./state.json` by default), and notes that `idiot inspect state -o
  <file> <img>` is the way to do it.
- `inspect diff` and `inspect snap` are unchanged.
- Nothing changes on stdout or in the eval file. Every one of these
  commands prints its report on stderr, and the explorer draws on the
  terminal.
- No new runtime dependencies. `inspect changes` no longer needs fzf and
  `snap`; `inspect state --local` needs sudo, as it already does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities
- `inspect`:
  - "Image summary" adds the pointer to `inspect state`;
  - "Booted image details" is removed;
  - "Extracting snapd's state" is described as the deprecated form of
    `inspect state -o`;
  - "Browsing changes" is removed (the alias stands in for it).
- `command-layout`: "Old command names" gains `inspect changes` →
  `inspect state --local --view changes`.

## Impact

- **cmd/inspect/changes:** removed.
- **share/aliases.sh:** `inspect changes|inspect state --local --view
  changes`.
- **cmd/inspect/image:** the installed-snaps, connections and changes
  sections go, with their helper calls. `--extract-state` leaves the help
  and gains its note.
- **cmd/inspect/help, cmd/doctor:** `changes` comes out of the group's
  help and doctor's tool table.
- **Docs:** README, `skills/using-idiot` (commands.md, SKILL.md).
- **Tests:** bare-host `inspect` checks that the summary has no state
  sections, has the pointer line, and that `--extract-state` still saves
  the redacted state. A new check runs the `inspect changes` alias.
