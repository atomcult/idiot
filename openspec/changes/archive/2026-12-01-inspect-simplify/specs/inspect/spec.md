## MODIFIED Requirements

### Requirement: Image summary
`idiot inspect image <disk.img>` SHALL locate the image's `ubuntu-seed`
partition from its GPT and print, on stderr:
- the model as `<brand-id>/<model>`, from the model assertion of the first
  recovery system in the seed, or `unknown` if there is none;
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
- **THEN** it prints the model `canonical/ubuntu-core-24-amd64`, `Pre-seeded: no`, `First boot: not yet complete`, and the seeded snaps (pc-kernel, snapd, console-conf, core24, pc) with revisions and channels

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
- **THEN** `First boot: encrypted` is printed, and no line pointing to `idiot inspect state`

### Requirement: Extracting snapd's state
`--extract-state` SHALL be the older form of `idiot inspect state -o
<file> <disk.img>`: it keeps working, but SHALL NOT be listed in
`inspect image`'s help, and SHALL say on stderr that `idiot inspect state
-o <file> <disk.img>` is the way to save the state.

With `--extract-state [<file>]` (or `--extract-state=<file>`), given
before the image, `idiot inspect image` SHALL also save the image's snapd
`state.json`, redacted as `idiot inspect state` redacts it, to `<file>`,
or to `./state.json` when no file is given, readable and writable by the
user only (replacing a file already there, as it always has), and say
where it was saved and how many values were redacted.
The argument after `--extract-state` SHALL be taken
as the file only when another argument follows it. `--extract-state=` with
no file SHALL fail before inspecting. When the image has no readable snapd
state (never booted, or its ubuntu-data encrypted), the command SHALL print
the summary and then fail saying no state could be saved. Options SHALL
come before the image; an option after it SHALL fail with the usage
message.

#### Scenario: Save the state
- **WHEN** the user runs `idiot inspect image --extract-state st.json booted.img` on a booted image
- **THEN** `st.json` holds the image's snapd state as valid JSON with its secrets redacted, with mode `0600`, and the command exits zero

#### Scenario: Option after the image
- **WHEN** the user runs `idiot inspect image booted.img --extract-state`
- **THEN** the command fails with `usage: idiot inspect image [options] <disk.img>`

#### Scenario: Default file
- **WHEN** the user runs `idiot inspect image --extract-state booted.img` on a booted image
- **THEN** the redacted state is saved to `./state.json`

#### Scenario: Empty file name
- **WHEN** the user runs `idiot inspect image --extract-state= booted.img`
- **THEN** the command fails saying `--extract-state=` needs a file name, before inspecting

#### Scenario: No state in the image
- **WHEN** the user runs `idiot inspect image --extract-state st.json fresh.img` on an image that has never booted
- **THEN** the summary is printed, then the command fails saying the image has no snapd state to save, and `st.json` isn't created

#### Scenario: Secrets left behind
- **WHEN** the image's snapd state holds a device session macaroon and the user runs `idiot inspect image --extract-state st.json booted.img`
- **THEN** `st.json`'s `data.auth.device.session-macaroon` is `<redacted>`

#### Scenario: The newer form named
- **WHEN** the user runs `idiot inspect image --extract-state st.json booted.img`
- **THEN** stderr says `idiot inspect state -o st.json booted.img` is the way to save the state, and `idiot inspect image --help` doesn't list `--extract-state`

## REMOVED Requirements

### Requirement: Booted image details
**Reason**: The installed snaps, connections and changes of a booted image
are the state explorer's Snaps, Connections and Changes tabs, which open
on an image (`idiot inspect state <disk.img>`) with each item's detail and
the redacted state; `inspect image` printed a plain copy of them.
**Migration**: `idiot inspect state <disk.img>` explores them; `idiot
inspect state --json <disk.img>` gives them to scripts. `inspect image`
names the command on a booted image.

### Requirement: Browsing changes
**Reason**: The state explorer's Changes tab shows this machine's changes
with their tasks, logs and `ERROR` lines, which the fzf list of `snap
changes` only previewed.
**Migration**: `idiot inspect state --local --view changes`; `idiot inspect
changes` keeps working as an alias for it (command-layout, "Old command
names"). It reads snapd's state with sudo, where `snap changes` didn't.
