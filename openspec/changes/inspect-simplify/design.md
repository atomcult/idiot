# Design

## Context

See proposal.md for why. Today:
- `cmd/inspect/changes` pipes `snap changes` into `pick`, previewing
  `snap change {1}`.
- `cmd/inspect/image` loads the image (`image_load`: partitions, model,
  seed, first boot, and ubuntu-data's `state.json` when readable). It
  prints the summary, then three sections from `idiot-helper snapd-state
  --report snaps|connections|changes`, then saves the redacted state for
  `--extract-state`.
- `share/aliases.sh` maps old words to new ones, and the new words may
  carry options (`store roles|store list --account`). The dispatcher
  rewrites, notes the change on stderr, and counts and hands over the new
  command.
- `cmd/doctor` lists, per command, the tools it needs. `inspect changes`
  has two rows there (snap, fzf).

## Goals / Non-Goals

**Goals:**
- One way to look at snapd's state: the explorer, from a file, an image,
  a VM or this machine.
- Nothing anyone typed before stops working: `inspect changes` and
  `--extract-state` still run.

**Non-Goals:**
- Model or Seed tabs in the explorer, or `inspect image` as a screen. They
  could come later, and are what would let the summary go too.
- `inspect image --json`.
- Changing `inspect diff --state`. It compares two images' snaps and
  connections, which the explorer doesn't do.
- Removing `snapd-state --report snaps|connections|changes`. The explorer
  and `diff` use the same reports.

## Decisions

### `inspect changes` becomes an alias, not a wrapper
`inspect changes|inspect state --local --view changes` goes in
`IDIOT_ALIASES`, and `cmd/inspect/changes` is deleted. The alias
machinery already gives the note, hides the name from help and counts it
as the new command, as the spec asks.

The difference users will notice is sudo: `--local` reads
`/var/lib/snapd/state.json` with `sudo cat`, where `snap changes` asked
snapd over its socket. On a development machine or a Core device with
sudo, that's a password prompt at most.

Alternative: keep `inspect changes` as its own command that runs `snap
changes --abs-time` and `snap tasks` into the explorer's list. That would
mean a second data source for the same screen, and the state is a
superset (every change, with its task logs) anyway.

### The summary points to the explorer
On an image with readable state, `inspect image` ends with:
```
snapd state: idiot inspect state <disk.img>
```
(the label bold, the command as the user would type it, with the path
they gave). It replaces the three sections, so a booted image's summary is
as short as a fresh one's and says where the rest is. With no readable
state (a fresh image, or encrypted data) there is no such line: the
first-boot line already says why.

### `--extract-state` stays, unlisted, and saves as it does now
The image is already loaded, with `state.json` in the work directory, by
the time the option is acted on. So it keeps its one `snapd-state
--redact` call rather than running `inspect state -o`, which would load
the image again (and, for a qcow2, convert it again). What changes:
- it leaves the help;
- after saving, it says on stderr that `idiot inspect state -o <file>
  <disk.img>` is the way to save the state.

It keeps replacing an existing file, as it always has; `inspect state -o`
asks for `--force`.

Alternative: remove the option. Scripts and the earlier docs use it, and
keeping it costs a few lines.

## Risks / Trade-offs

- **sudo where there was none** for `inspect changes`. → The alias's note
  names the new command. `--local` already explains a refused sudo.
- **Scripts that parsed the booted sections** of `inspect image`. → They
  were on stderr, not meant for parsing. `inspect state --json <img>` is
  the stable form, and the summary names it.
- **Bare-host's `inspect` check** covers `--extract-state`. → It keeps
  passing (same file, same mode), and gains checks for the note and the
  pointer line.

## Migration Plan

Nothing is stored differently. To roll back, revert the commits. The
alias line, and later the hidden `--extract-state`, can be deleted in a
future release.
