## ADDED Requirements

### Requirement: Recovery systems
`idiot inspect state` SHALL show the device's recovery systems, merged
from three sources:
- the state's `data.seeded-systems` (newest first) and
  `data.default-recovery-system`;
- the seed's `systems/<label>` directories and the one-line headers of
  each one's `model`, when the source has a seed;
- ubuntu-data's modeenv (`mode`, `recovery_system`,
  `current_recovery_systems`, `good_recovery_systems`), when the source
  has one.

There SHALL be one row per label found in any of them, in label order,
showing:
- the label;
- the model as `<brand-id>/<model>` and its revision (a model without a
  `revision` header is revision 0);
- the seed time, blank when the system was never seeded from;
- its flags:
  - `current`: the system running now, as snapd decides it: the first
    entry of `seeded-systems` in run mode (or when modeenv wasn't read),
    and modeenv's `recovery_system` in any other mode;
  - `default`: it is `default-recovery-system`;
  - `recovery`: it is in `current_recovery_systems`;
  - `good`: it is in `good_recovery_systems`;
  - `not seeded`: in the seed but not in `seeded-systems`;
  - `missing`: in the state or modeenv but not in the seed, only when the
    seed was read.

The detail SHALL add:
- the model's grade and timestamp;
- the time it was made default;
- whether a seed refresh created it;
- the actions snapd offers for it in run mode, marked as derived:
  Reinstall, Recover, Factory reset and Run normally for the current
  system, and Install, Recover and Factory reset for any other.

A source without a seed (a state file or stdin) SHALL show only what the
state records, and the top line SHALL say the seed wasn't read. A source
with no recovery systems in any of the three (a classic host) SHALL show
`(none)` and say it isn't an Ubuntu Core 20+ system. Nothing in the view
SHALL change the device: no command offered reboots into, creates or
removes a system. Model headers and modeenv SHALL be read without sudo,
and SHALL be shown only through the same redaction as the state.

#### Scenario: Two systems after a remodel
- **WHEN** the image's seed holds `20240603` and `20241110`, `seeded-systems` lists `20241110` then `20240603`, and `default-recovery-system` is `20241110`, and the user runs `idiot inspect state --view systems booted.img`
- **THEN** both rows are listed with their models, `20241110` is flagged `current` and `default`, `20240603` is not, and both have seed times

#### Scenario: A system never seeded from
- **WHEN** the seed holds `20240603` and `20250101`, and `seeded-systems` lists only `20240603`
- **THEN** `20250101` is listed with a blank seed time and the flag `not seeded`, and its detail offers Install, Recover and Factory reset

#### Scenario: Actions on the current system
- **WHEN** the user highlights the `current` system
- **THEN** the detail lists Reinstall, Recover, Factory reset and Run normally, marked as what snapd offers in run mode

#### Scenario: A state file
- **WHEN** the user runs `idiot inspect state --view systems st.json` on a state with one entry in `seeded-systems`
- **THEN** that system is listed as `current`, no row is flagged `not seeded` or `missing`, and the top line says the seed wasn't read

#### Scenario: A classic host
- **WHEN** the user runs `idiot inspect state --local --view systems` on Ubuntu classic
- **THEN** the view shows `(none)` and says this isn't an Ubuntu Core 20+ system, and the explorer stays open

#### Scenario: Systems for a script
- **WHEN** the user runs `idiot inspect state --view systems --json --name a | jq -r '.[] | select(.current) | .label'`
- **THEN** jq prints the label of the system VM `a` was seeded from, and stdout carried only the JSON array

## MODIFIED Requirements

### Requirement: Image summary
`idiot inspect image <disk.img>` SHALL locate the image's `ubuntu-seed`
partition from its GPT and print, on stderr:
- the model as `<brand-id>/<model>`, from the model assertion of the first
  recovery system in the seed, or `unknown` if there is none;
- every recovery system in the seed under `Recovery systems:`, one line
  each with its label, its model as `<brand-id>/<model>` and the model's
  revision; when ubuntu-data's modeenv is readable, the system it records
  in `recovery_system` marked `installed from`, and the ones in
  `current_recovery_systems` marked `recovery`;
- whether the image is pre-seeded (`yes` when snapd's state says so);
- the first-boot state: `complete` when ubuntu-data's modeenv says `run`,
  `not yet complete` (with the mode, when one is recorded) otherwise, and
  `encrypted` when ubuntu-data is a LUKS volume;
- every snap in the seed with its revision and the model's default channel
  for it, and every optional snap the model lists but the seed lacks,
  marked `not seeded`.

When ubuntu-data is readable and holds snapd's `state.json`, it SHALL end
with one line saying the image has snapd state and naming the command
that explores it: `idiot inspect state <disk.img>`. It SHALL NOT print the
installed snaps, connections or changes.

It SHALL need sfdisk, debugfs and mtools, from the host or the `core`
component, and SHALL NOT need python3. An image without an `ubuntu-seed` partition SHALL fail
saying it may not be an Ubuntu Core image; a missing file SHALL fail with
`image not found`.

#### Scenario: Fresh image
- **WHEN** the user runs `idiot inspect image ubuntu-core-24-amd64.img` on an image that has never booted
- **THEN** it prints the model `canonical/ubuntu-core-24-amd64`, its one recovery system with that model and revision and no marks, `Pre-seeded: no`, `First boot: not yet complete`, and the seeded snaps (pc-kernel, snapd, console-conf, core24, pc) with revisions and channels

#### Scenario: Several recovery systems
- **WHEN** a booted image's seed holds `20240603` and `20241110`, and its modeenv has `recovery_system=20240603` and `current_recovery_systems=20240603,20241110`
- **THEN** `Recovery systems:` lists both, `20240603` marked `installed from` and `recovery`, and `20241110` marked `recovery`

#### Scenario: Not a Core image
- **WHEN** the user runs `idiot inspect image` on a file with no `ubuntu-seed` partition
- **THEN** the command fails saying the ubuntu-seed partition was not found

#### Scenario: Optional snap not seeded
- **WHEN** the model lists an optional snap that the seed doesn't contain
- **THEN** that snap is listed as `not seeded` with the model's channel

#### Scenario: Host without Python
- **WHEN** the host has no python3 (an Ubuntu Core 26 device with `idiot+core` installed) and the user runs `idiot inspect image ubuntu-core-24-amd64.img`
- **THEN** the same summary is printed as on a host with python3

#### Scenario: After first boot
- **WHEN** the image has completed its first boot without full-disk encryption and the user runs `idiot inspect image booted.img`
- **THEN** `First boot: complete` and the seeded snaps are printed, then a line pointing to `idiot inspect state booted.img`, and no installed snaps, connections or changes

#### Scenario: Encrypted data
- **WHEN** the image's ubuntu-data partition is a LUKS volume
- **THEN** `First boot: encrypted` is printed, the recovery systems are listed without marks, and no line points to `idiot inspect state`

### Requirement: Reading snapd's state
`idiot inspect state [options] <file|->`, `idiot inspect state [options]
--name <vm>` and `idiot inspect state [options] --local` SHALL read snapd's
`state.json` from exactly one source:
- a file: when its content starts (after whitespace) with `{`, a
  `state.json`; when it is a qcow2 disk, an Ubuntu Core disk read through
  qemu-img without changing it; otherwise an Ubuntu Core disk image, read
  as `idiot inspect image` reads one; `-` SHALL read a `state.json` from
  stdin;
- `--name <vm>`: the `idiot vm` VM of that name; while it runs, the state
  is read in the guest over its recorded ssh port as the Launchpad user
  with `sudo` that never prompts, and while it is stopped, from its disk
  overlay without booting it;
- `--local`: this machine's `/var/lib/snapd/state.json`, read directly
  when the user is root and through `sudo` otherwise.
Giving no source or more than one SHALL fail with the usage message.
Options SHALL come before a file. It SHALL fail with `file not found` for a
missing file, with `no VM named` (naming `idiot vm list`) for an unknown
VM, saying the input isn't snapd state for JSON that has no `data` object,
saying the image has no snapd state yet for an image or stopped VM that
hasn't completed its first boot, and saying ubuntu-data is encrypted for
one whose ubuntu-data is a LUKS volume. A running VM whose `sudo` asks for
a password SHALL fail saying so instead of prompting. It SHALL need
idiot-helper, and only the tools its source needs: sfdisk, debugfs and
mtools for an image, ssh for a running VM, qemu-img for a stopped VM or a
qcow2 file (each
from the host or a component), and sudo for `--local` as a non-root user.
It SHALL NOT need python3 or jq.

With the state, it SHALL read what the Recovery systems view needs from
the same source, and nothing else:
- an image, a qcow2 file or a stopped VM: the seed's `systems/` labels and
  each one's model headers, and ubuntu-data's modeenv;
- a running VM: the same from `/var/lib/snapd/seed/systems` and
  `/var/lib/snapd/modeenv` in the guest, in one more ssh call without
  sudo;
- `--local`: the same on this machine, when they exist;
- a state file or stdin: nothing more.
A seed or modeenv that can't be read SHALL NOT fail the command; the view
SHALL show what was read.

#### Scenario: A saved state file
- **WHEN** the user runs `idiot inspect state st.json` on a file saved with `idiot inspect image --extract-state st.json booted.img`
- **THEN** the explorer opens on that state

#### Scenario: A booted image
- **WHEN** the user runs `idiot inspect state booted.img` on an image that has completed its first boot without encryption
- **THEN** the explorer opens on the image's snapd state, with the seed's recovery systems in the Systems view

#### Scenario: A fresh image
- **WHEN** the user runs `idiot inspect state fresh.img` on an image that has never booted
- **THEN** the command fails saying the image has no snapd state yet

#### Scenario: A running VM
- **WHEN** the VM `a` is running and its Launchpad user has passwordless sudo, and the user runs `idiot inspect state --name a`
- **THEN** the explorer opens on the guest's current snapd state, the Systems view lists the guest's seed systems, and nothing is left in the guest

#### Scenario: A stopped VM
- **WHEN** the VM `a` has completed its first boot and is stopped, and the user runs `idiot inspect state --name a`
- **THEN** the explorer opens on the state the guest last wrote, and the VM's disk is unchanged

#### Scenario: This machine
- **WHEN** the user runs `idiot inspect state --local` on a classic host
- **THEN** sudo may ask for the user's password, and the explorer opens on this machine's snapd state

#### Scenario: From another device
- **WHEN** the user runs `ssh dev sudo cat /var/lib/snapd/state.json | idiot inspect state -`
- **THEN** the explorer opens on the device's state

#### Scenario: Two sources
- **WHEN** the user runs `idiot inspect state --local st.json`
- **THEN** the command fails with `usage: idiot inspect state [options] <file|-|--name <vm>|--local>`

### Requirement: Exploring snapd's state
On a terminal, `idiot inspect state` SHALL open the state in idiot's
full-screen terminal UI: an explorer whose top line names the source and
how many values were redacted, with one tab per view. Each view lists its
items with a detail pane beside the list for the highlighted item, or
below it when the terminal is narrower than 100 columns. The views, on
keys 1 to 5 in this order, are:
- Snaps: each snap's name, current revision, tracked channel and type.
  The detail shows whether it is active, its flags (classic, devmode,
  jailmode), every revision in its sequence with the current one marked,
  and the snap's state.
- Connections: each connection's plug and slot as `snap:name`, its
  interface, and whether it was made automatically, by the gadget, by
  hotplug or is undesired. The detail shows the connection's state.
- Changes: each change's id, status, time (ready, else spawn) and summary,
  in id order. The detail shows its tasks with their status and the
  `ERROR` lines of their logs. Enter SHALL open the change's tasks.
- Tasks of a change: each task's id, status, kind and summary. The detail
  shows its spawn and ready times, the tasks it waits for, the names of
  its data members and its whole log, with `ERROR` lines highlighted.
- Systems: the recovery systems, as the Recovery systems requirement
  describes. Enter on a system that has an entry in `seeded-systems`
  SHALL open the Tree at that entry.
- Tree: the state as a JSON tree that folds. Objects and arrays are
  folded until opened with Enter or Right, and closed with Left. Each row
  shows its key or `[n]` index and, for a scalar, its value; the detail
  shows the value under the row as indented JSON.

The bottom line SHALL show the path taken as a breadcrumb trail (for
example `Changes › 7 › tasks › 23`).

The explorer SHALL open on the Snaps view, or the one given with `--view
snaps|connections|changes|systems|tree`. Enter on a snap, connection or
task SHALL open the Tree at that item, unfolded to it.

Going back (Backspace or Escape) SHALL return to the view, row and filter
the user came from. Going back from a top-level view, or `q` anywhere,
SHALL exit zero, print nothing on stdout and leave nothing behind.

`/` SHALL filter the current view as the user types, matching anywhere in
a row's text (in the Tree, a row's dotted path), and Escape SHALL clear
the filter before it goes back.

A view with nothing in it SHALL show `(none)` and stay open. Every view
and detail SHALL show only the redacted state.

#### Scenario: Kept revisions
- **WHEN** the snap `pc-kernel` has revisions 1801, 1855 and 1900 in its sequence with 1900 current, and the user highlights it in the Snaps view
- **THEN** the detail pane lists the three revisions with 1900 marked current

#### Scenario: A failed change
- **WHEN** change 7 is in the Error state because a task's hook failed, and the user presses Enter on it in the Changes view
- **THEN** the tasks of change 7 are listed, and highlighting the failed one shows its log with the `ERROR` line highlighted

#### Scenario: Back from tasks
- **WHEN** the user is in the tasks of change 7 and presses Escape
- **THEN** the Changes view is shown again with change 7 highlighted, and a second Escape exits zero

#### Scenario: Back to where you were
- **WHEN** the user filters the Changes view to `refresh`, highlights the third row, opens its tasks and presses Backspace
- **THEN** the Changes view is shown with the `refresh` filter and the third row highlighted, and pressing Escape twice more clears the filter and then exits zero

#### Scenario: Tree at a snap
- **WHEN** the user presses Enter on `pc` in the Snaps view
- **THEN** the Tree opens unfolded to `data.snaps.pc` with that row highlighted, and the breadcrumb reads `Snaps › pc › tree`

#### Scenario: Tree at a system
- **WHEN** the user presses Enter on the `current` system in the Systems view
- **THEN** the Tree opens unfolded to `data.seeded-systems.[0]` with that row highlighted

#### Scenario: Keys for the views
- **WHEN** the user presses `4` and then `5`
- **THEN** the Systems view and then the Tree are shown

#### Scenario: Raw tree
- **WHEN** the user switches to the Tree and types `/snaps.pc.sequence`
- **THEN** only the rows whose paths contain `snaps.pc.sequence` are shown, with their parents, and each shows its value in the detail pane

#### Scenario: A preseeded image
- **WHEN** the state holds snaps but no changes and the user switches to the Changes tab
- **THEN** the view shows `(none)` and the explorer stays open

#### Scenario: No terminal
- **WHEN** the user runs `idiot inspect state st.json | cat` without `--json` or `-o`
- **THEN** the command fails saying to pass `--json` or `-o <file>`, before reading the source

### Requirement: Exporting the redacted state
With `--json`, `idiot inspect state` SHALL print the redacted state as
indented JSON on stdout instead of opening the explorer. With `-o <file>`
it SHALL write the redacted state to `<file>`, readable and writable by
the user only, refusing to overwrite an existing file unless `--force` is
given, and say where it was saved. Either SHALL work without a terminal.

`--view systems --json` SHALL instead print the Recovery systems rows as
a JSON array on stdout. Each element SHALL have `label`, `brand-id`,
`model`, `revision`, `grade`, `timestamp`, `seed-time` (null when never
seeded from), `current`, `default`, `recovery`, `good`, `seeded`,
`in-seed` (null when the seed wasn't read) and `actions` (the derived
mode names: `install`, `recover`, `factory-reset`, `run`).

`--json` and `-o` together, `-o` with `--view`, or `--json` with any
`--view` but `systems`, SHALL fail with the usage message. Messages SHALL
go to stderr.

#### Scenario: Piped to jq
- **WHEN** the user runs `idiot inspect state --name a --json | jq '.data.snaps | keys'`
- **THEN** jq prints the VM's installed snap names, and stdout carried no messages or color codes

#### Scenario: Saved to a file
- **WHEN** the user runs `idiot inspect state -o redacted.json --local`
- **THEN** `redacted.json` holds the redacted state with mode `0600`, and stderr names it

#### Scenario: File exists
- **WHEN** `redacted.json` exists and the user runs `idiot inspect state -o redacted.json st.json`
- **THEN** the command fails naming the file and `--force`, and the file is unchanged

#### Scenario: Systems as JSON
- **WHEN** the user runs `idiot inspect state --view systems --json booted.img`
- **THEN** stdout holds a JSON array with one element per recovery system, each with its label, model, flags and derived actions

#### Scenario: Another view as JSON
- **WHEN** the user runs `idiot inspect state --view changes --json st.json`
- **THEN** the command fails with the usage message
