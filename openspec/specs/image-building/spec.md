# image-building Specification

## Purpose
Building a bootable disk image with `idiot image build` without leaving
idiot: an Ubuntu Core image from a signed model, as the user, or a
classic Ubuntu image from an image definition, as root through sudo.
`idiot image check` checks a definition without building it.

## Requirements

### Requirement: Building an image from a model
`idiot image build <file.model> [--snap <name>[=<channel>] | --snap
<file>.snap]... [--channel <channel>] [--validation enforce|ignore]
[--cred <name>] [-o <file>]` SHALL build an Ubuntu Core disk image from
the signed model in `<file.model>` with the host's `ubuntu-image snap`,
run as the user. It SHALL be a host command.

Before running `ubuntu-image` it SHALL refuse, naming the reason:
- a missing file;
- an unsigned JSON draft (naming `idiot assertion sign <file>`);
- a file whose last assertion isn't a model;
- a classic model (`classic: true`);
- an output file that already exists.

Without `ubuntu-image` on the host it SHALL fail with the hint
`snap install ubuntu-image --classic`.

It SHALL pass `--snap`, `--channel` and `--validation` through to
`ubuntu-image` unchanged, and build in a private temporary directory that
it removes afterwards, even on failure or interruption. When the gadget
gives one volume, the image SHALL be written to `-o <file>`, or by default
to `<model>.img` in the current directory, `<model>` being the model's
`model` header. When it gives several, each SHALL be written as
`<model>-<volume>.img`, and `-o` SHALL be refused. It SHALL say on stderr
where it wrote each image, and name `idiot vm boot <file>`. It SHALL print
nothing on stdout and queue nothing in the eval file. When
`ubuntu-image` fails, its output SHALL be shown and the command SHALL
exit non-zero, writing no image.

#### Scenario: A signed model
- **WHEN** the user runs `idiot image build kiosk.model` for a signed core24 model named `kiosk` with a single-volume gadget
- **THEN** `kiosk.img` is written in the current directory, stderr names `idiot vm boot kiosk.img`, and stdout is empty

#### Scenario: A draft
- **WHEN** the user runs `idiot image build kiosk.json`
- **THEN** the command fails before running `ubuntu-image`, naming `idiot assertion sign kiosk.json`

#### Scenario: No ubuntu-image
- **WHEN** `ubuntu-image` isn't on the host's PATH
- **THEN** the command fails with the hint `snap install ubuntu-image --classic`

#### Scenario: Existing output
- **WHEN** `kiosk.img` exists and the user runs `idiot image build kiosk.model`
- **THEN** the command fails naming `kiosk.img`, and nothing is built

#### Scenario: Extra snaps
- **WHEN** the user runs `idiot image build kiosk.model --snap hello-world=edge --snap ./my-app_1.0_amd64.snap`
- **THEN** `ubuntu-image` is run with `--snap hello-world=edge --snap ./my-app_1.0_amd64.snap`

### Requirement: The shell's store for image builds
`idiot image build` SHALL fetch snaps from the store as the shell is set
up for it. `UBUNTU_STORE_ID` and `UBUNTU_STORE_AUTH` SHALL reach
`ubuntu-image` as they are. `--cred <name>` SHALL set `UBUNTU_STORE_AUTH`
to that saved credential in `ubuntu-image`'s environment only. An unknown
name SHALL fail before `ubuntu-image` runs. A credential SHALL never be
put on a command line, printed or written to a file. When the model's
`store` header differs from `UBUNTU_STORE_ID`, the command SHALL warn on
stderr naming both, and still build.

#### Scenario: Brand store
- **WHEN** a brand store `abc` and a credential for it are active and the user builds a model with `store: abc`
- **THEN** `ubuntu-image` runs with `UBUNTU_STORE_ID=abc` and the active `UBUNTU_STORE_AUTH` in its environment, and no warning is shown

#### Scenario: Another credential
- **WHEN** the user runs `idiot image build --cred ci kiosk.model`
- **THEN** `ubuntu-image` sees `ci`'s credential in `UBUNTU_STORE_AUTH`, the shell's own variables are unchanged, and no process's arguments contain it

#### Scenario: Store mismatch
- **WHEN** the model says `store: abc` and no brand store is active
- **THEN** stderr warns that the model is for store `abc` and the global store is active, and the build goes on

### Requirement: A system user in a dangerous image
`idiot image build --user <file>` SHALL, for a model with
`grade: dangerous`, write the signed system-user in `<file>` into the
built image's seed as `systems/<label>/auto-import.assert`. That is on
the `ubuntu-seed` partition, for the image's recovery system, and is
written without root. snapd imports it at the device's first boot. The
file SHALL be checked against the model as `idiot vm boot --user` checks
it, before `ubuntu-image` runs. For any other grade, `--user` SHALL fail
before `ubuntu-image` runs, saying snapd reads the seed's assertion only
for dangerous models and naming `idiot vm boot --user`. It SHALL need
`sfdisk` and `mcopy`, the host's or the `core` component's.

#### Scenario: Dangerous model
- **WHEN** the user runs `idiot image build --user ada.assert dev.model` for a dangerous model and a system-user for its brand and model
- **THEN** the image's `ubuntu-seed` holds `systems/<label>/auto-import.assert` equal to `ada.assert`, and `idiot inspect image` still reads the image

#### Scenario: Signed model
- **WHEN** the model's grade is `signed`
- **THEN** `--user` fails before `ubuntu-image` runs, naming `idiot vm boot --user`
