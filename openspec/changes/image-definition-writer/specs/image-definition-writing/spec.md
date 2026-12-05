# Spec Delta

## Purpose

Writing a classic image definition (the YAML `ubuntu-image classic`
builds from) with `idiot image define`: defaults that keep its parts
consistent, a sheet that checks it as it is edited, and a file that
`idiot image check` passes.

## ADDED Requirements

### Requirement: Writing a definition
`idiot image define [--model <file>] [--arch <arch>] [--series <series>]
[--class <class>] [--board <board>] [--gadget <url|dir>] [--snap
<name>[=<channel>]]... [--package <name>]... [--set <key>=<value>]...
[--from <file.yaml>] [--cred <name>] [--no-edit] [-o <file>|-o -]` SHALL
write a new classic image definition as YAML. It SHALL be a host command.

On a terminal it SHALL open the definition sheet with the given values
and the defaults filled in. In plain mode it SHALL instead ask on stderr
for `name` and for each required value that has no default, showing a
default where there is one so that Enter accepts it. Plain mode applies
with `--no-edit`, with `IDIOT_UI=plain`, or when the terminal is too
small or `dumb` for the sheet. Without a terminal it SHALL take only the
given values and defaults, ask nothing, and fail naming the first
required value that is missing.

It SHALL write to `-o <file>`, to stdout with `-o -`, or by default to
`<name>.yaml` in the current directory. It SHALL refuse to overwrite an
existing file, naming `-o`. It SHALL say on stderr where it wrote, and
name `idiot image check <file>` and `idiot image build <file>`.
Cancelling the sheet or a prompt SHALL write nothing and exit zero. It
SHALL print nothing on stdout except the definition with `-o -`, and
queue nothing in the eval file.

The file SHALL be readable YAML in block style, with its top-level keys
in the order `name`, `display-name`, `revision`, `architecture`,
`series`, `class`, `kernel`, `gadget`, `model-assertion`, `rootfs`,
`customization`, `artifacts`, and no key whose value is empty.

#### Scenario: On a terminal
- **WHEN** the user runs `idiot image define` on a terminal, types the name `desk` in the sheet and presses `w`
- **THEN** `desk.yaml` is written in the current directory, stderr names it with `idiot image check desk.yaml` and `idiot image build desk.yaml`, and stdout is empty

#### Scenario: Without a terminal
- **WHEN** the user runs `idiot image define --set name=desk -o - </dev/null`
- **THEN** a definition with `name: desk` and the defaults is printed on stdout, and nothing is asked

#### Scenario: A required value missing without a terminal
- **WHEN** the user runs `idiot image define </dev/null` with no name given
- **THEN** the command fails naming `name`, and nothing is written

#### Scenario: An existing file
- **WHEN** `desk.yaml` exists and the user writes a definition named `desk`
- **THEN** the command refuses, naming `-o <file>`, and `desk.yaml` is unchanged

#### Scenario: Cancelled
- **WHEN** the user presses Escape in the sheet
- **THEN** nothing is written and the command exits 0

#### Scenario: Plain mode
- **WHEN** the user runs `idiot image define --no-edit` on a terminal
- **THEN** stderr asks for the name, then for each value with its default, and no sheet opens

### Requirement: Defaults that agree with each other
A new definition SHALL start with these values, each replaced by an
option or by what the user enters:
- `display-name`: the name, until it is given;
- `revision`: `1`;
- `architecture`: the model's when `--model` is given, else `--arch`,
  else `UBUNTU_STORE_ARCH`, else this machine's;
- `series`: the Ubuntu series of the model's `base` when a model with a
  base is given (`core22`: `jammy`, `core24`: `noble`, `core26`:
  `resolute`), else `resolute`;
- `class`: `preinstalled`;
- `gadget` and `kernel`: those of the board (see "Boards");
- `rootfs.seed`: Ubuntu's seeds
  (`git://git.launchpad.net/~ubuntu-core-dev/ubuntu-seeds/+git/`), the
  names `server`, `minimal`, `standard` and `cloud-image`, and a
  `branch` equal to the series;
- `rootfs.mirror`: `http://ports.ubuntu.com/` for every architecture but
  `amd64`, and none for `amd64` (`ubuntu-image`'s own default);
- `artifacts`: an `img` named `<name>.img` and a `manifest` named
  `<name>.manifest`.

Values that follow another SHALL keep following it until the user sets
them: the display name and the artifact names follow the name, the seed
branch follows the series, and the mirror follows the architecture. Once
set by the user or an option, a value SHALL NOT change when the value it
followed changes.

#### Scenario: The seed branch follows the series
- **WHEN** the user changes `series` from `resolute` to `noble` in the sheet without having set the seed branch
- **THEN** `rootfs.seed.branch` becomes `noble`

#### Scenario: A set value stays
- **WHEN** the user runs `idiot image define --set rootfs.seed.branch=noble --series jammy --set name=desk -o -`
- **THEN** the definition has `series: jammy` and the seed branch `noble`

#### Scenario: The mirror follows the architecture
- **WHEN** the user runs `idiot image define --arch arm64 --set name=pi -o -`
- **THEN** the definition has `rootfs.mirror: http://ports.ubuntu.com/`

#### Scenario: amd64
- **WHEN** the user runs `idiot image define --arch amd64 --set name=desk -o -`
- **THEN** the definition has no `rootfs.mirror`

#### Scenario: Artifact names
- **WHEN** the user runs `idiot image define --set name=desk -o -`
- **THEN** the definition names an `img` artifact `desk.img` and a `manifest` `desk.manifest`

### Requirement: Boards
idiot SHALL hold a short list of boards, each a name, the architectures
it is for, a gadget (URL, type, branch) and a kernel package. A new
definition SHALL take its `gadget` and `kernel` from the first board for
its architecture, or from `--board <name>`. An architecture with no
board SHALL get no `gadget` and no `kernel`; the gadget is then required
of the user, since the default artifacts include an `img`. `--gadget
<url|dir>` SHALL replace the board's gadget: a directory that exists
gives `type: directory`, anything else `type: git`. A `--board` idiot
doesn't know, or one that isn't for the definition's architecture, SHALL
be refused, listing the boards for that architecture.

The list SHALL be a data file in idiot's `share/`, so a board is added
without changing code. The sheet SHALL show which board the gadget and
kernel came from, and SHALL say they are a proposal to check against the
board's own documentation.

#### Scenario: A PC
- **WHEN** the user runs `idiot image define --arch amd64 --set name=desk -o -`
- **THEN** the definition's gadget and kernel are the `pc` board's

#### Scenario: No board
- **WHEN** the user runs `idiot image define --arch riscv64 --set name=rv -o - </dev/null`
- **THEN** the command fails saying the definition needs a gadget, naming `--gadget`

#### Scenario: A gadget directory
- **WHEN** `./gadget` is a directory and the user runs `idiot image define --gadget ./gadget --set name=desk -o -`
- **THEN** the gadget has `type: directory` and that path as its `url`

#### Scenario: A board for another architecture
- **WHEN** the user runs `idiot image define --arch amd64 --board raspi`
- **THEN** the command fails, listing the boards for amd64

### Requirement: Options
`--model <file>` SHALL set `model-assertion` to that file, written
relative to the definition's directory when the file is in or below it,
else as an absolute path. The file SHALL be checked as `idiot image
check` checks a definition's model, before anything is asked. `--arch`
SHALL be refused when it differs from the model's architecture.

`--series`, `--class` and `--arch` SHALL set those keys; a `--class` or
`--arch` that `idiot image check` would call an error SHALL be refused.
`--snap <name>[=<channel>]` SHALL add to `customization.extra-snaps`
(repeatable), and `--package <name>` to `customization.extra-packages`
(repeatable). `--set <key>=<value>` SHALL set any scalar by its path
(`rootfs.pocket`, `gadget.branch`), refusing a path that isn't a scalar
of a definition. `--cred <name>` SHALL be the credential the sheet's
snap menus use.

`--from <file.yaml>` SHALL start from another definition: everything in
it is the default, except `name`, `display-name`, `revision` and the
artifact names, which are new. Parts of it the sheet doesn't show
(`customization.manual`, `cloud-init`, `fstab`, `installer`) SHALL be
carried over unchanged. Its comments are not carried, and the command
SHALL say so once. A file that isn't a definition SHALL be refused.
Paths in it that are relative SHALL be rewritten so they name the same
files from the new definition's directory.

#### Scenario: A model
- **WHEN** the user runs `idiot image define --model desk.model --set name=desk -o -` for a signed classic arm64 model with `base: core24`
- **THEN** the definition has `model-assertion: file://desk.model`, `architecture: arm64` and `series: noble`

#### Scenario: An Ubuntu Core model
- **WHEN** `--model` names a model without `classic: true`
- **THEN** the command fails as `idiot image check` would report it, before the sheet opens

#### Scenario: Snaps and packages
- **WHEN** the user runs `idiot image define --snap hello=edge --package vim --set name=desk -o -`
- **THEN** `customization.extra-snaps` holds `hello` with channel `edge`, and `customization.extra-packages` holds `vim`

#### Scenario: A path that isn't a scalar
- **WHEN** the user runs `idiot image define --set rootfs=x`
- **THEN** the command fails naming `rootfs`

#### Scenario: From another definition
- **WHEN** the user runs `idiot image define --from old/kiosk.yaml --set name=desk -o desk.yaml`, and `old/kiosk.yaml` has a `customization.manual.copy-file` source `files/motd`
- **THEN** `desk.yaml` has kiosk's series, gadget, rootfs and snaps, the name `desk`, artifacts named `desk.img` and `desk.manifest`, and the source `old/files/motd`; stderr says comments aren't carried over

### Requirement: The definition sheet
The definition sheet SHALL be a screen of idiot's full-screen terminal
UI that shows the whole definition at once, in sections:
- the image: `name`, `display-name`, `revision`, `architecture`,
  `series`, `class`, `kernel`;
- the gadget: board, `type`, `url`, `branch` or `ref`, `target`;
- the model: `model-assertion`;
- the root filesystem: its source (`seed` or `tarball`) and that
  source's keys, `mirror`, `pocket`, `components`;
- snaps (`extra-snaps`: name, channel), packages (`extra-packages`) and
  PPAs (`extra-ppas`: name);
- artifacts: one row per artifact, its kind and file name;
- one row for each part it doesn't edit that the definition has
  (`customization.manual`, `cloud-init`, `fstab`, `installer`), showing
  how many entries it holds.

A row SHALL show its value, or `(required)` or `(empty)` when it has
none, with `*` after the label of a key that may be left out. A value
that follows another SHALL say what it follows. The pane beside the rows
SHALL show the highlighted row's value in full when the row cuts it
short, then its problems.

The sheet SHALL check the definition with the structural rules of
`idiot image check` when it opens and after every change, mark each row
that has a problem (✗ for an error, ! for a warning), and show the
number of errors and warnings in its top line.

Enter on a row SHALL edit it in place. A key with fixed choices SHALL
offer them in a menu: `architecture`, `class`, the board, the gadget's
`type`, the root filesystem's source, `pocket`, an artifact's kind, and
`series` (the Ubuntu LTS series idiot knows, accepting a typed one). In
the lists, `a` SHALL add an entry and `d` remove the highlighted one;
adding a snap SHALL offer the snaps the credential sees in the active
store, accepting a typed name, and Enter on a snap's channel SHALL offer
the channels with a revision for the definition's architecture. The
store's lists SHALL load in the background, and the sheet SHALL stay
usable without them.

`e` SHALL open the definition as YAML in `$VISUAL` or `$EDITOR`, then
return to the sheet with what was saved; text that isn't a definition
SHALL be reported and the editor reopened, or the edit dropped. `w`
SHALL write, and SHALL do nothing but say why while there are errors.
Escape SHALL cancel, asking first when something was changed. `?` SHALL
list the keys. The sheet SHALL need a terminal of at least 60 by 16.

#### Scenario: A problem as it is made
- **WHEN** the user empties `series` in the sheet
- **THEN** the row shows `(required)` with ✗, the top line counts one error, and `w` doesn't write

#### Scenario: A menu
- **WHEN** the user presses Enter on `class`
- **THEN** a menu offers `preinstalled`, `cloud` and `installer`

#### Scenario: Adding a snap
- **WHEN** the user presses `a` in the snaps list with a credential active
- **THEN** a menu offers the snaps that credential sees, and a typed name is accepted while they load

#### Scenario: A part the sheet doesn't edit
- **WHEN** the sheet opens on a definition from `--from` that has two `customization.manual.execute` entries
- **THEN** a row shows `customization.manual` with its entry count, and `e` is the way to change it

#### Scenario: The editor
- **WHEN** the user presses `e`, adds `kernel: linux-image-raspi` in the editor and saves
- **THEN** the sheet shows that kernel

#### Scenario: A small terminal
- **WHEN** the terminal is 50 columns wide
- **THEN** the command asks line by line instead

### Requirement: Checked before it is written
Before writing, the command SHALL check the definition with every rule
of `idiot image check`, including the local files it names and its
model, as if the file were already where it will be written. An error
SHALL stop the write: from the sheet, the sheet SHALL reopen with the
problem marked on its row; in plain mode or without a terminal, the
command SHALL fail showing the problems. Warnings SHALL be shown and the
file written. With `-o -` the paths SHALL be read as relative to the
current directory.

#### Scenario: A gadget directory that isn't there
- **WHEN** the user sets the gadget to `type: prebuilt` with `url: file://gadget`, no `gadget` directory exists beside the output file, and presses `w`
- **THEN** the sheet reopens with the gadget's `url` marked ✗, and nothing is written

#### Scenario: What it writes passes the check
- **WHEN** `idiot image define` writes `desk.yaml` with no problems shown
- **THEN** `idiot image check desk.yaml` exits 0

### Requirement: Secrets in a definition
The command SHALL never show the value of a PPA's `auth` or a user's
`password` (from `--from`, `--set` or the editor): the sheet and every
message SHALL say only that one is set. A definition that holds either
SHALL be written readable and writable by the user only, and the
command SHALL say why. The command SHALL NOT ask for either value in the
sheet or in plain mode.

#### Scenario: A private PPA carried over
- **WHEN** the user runs `idiot image define --from old.yaml --set name=desk`, and `old.yaml` has a PPA with `auth`
- **THEN** `desk.yaml` has that `auth`, its mode is 0600, stderr says the file holds a PPA's credentials, and the value appears in no message

#### Scenario: Nothing secret
- **WHEN** the definition holds no `auth` and no `password`
- **THEN** the file gets the mode the umask gives a new file
