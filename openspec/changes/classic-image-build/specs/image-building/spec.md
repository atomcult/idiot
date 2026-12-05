# Spec Delta

## MODIFIED Requirements

### Requirement: Building an image from a model
`idiot image build <file.model> [--snap <name>[=<channel>] | --snap
<file>.snap]... [--channel <channel>] [--validation enforce|ignore]
[--cred <name>] [-o <file>]` SHALL build an Ubuntu Core disk image from
the signed model in `<file.model>` with the host's `ubuntu-image snap`,
run as the user. It SHALL be a host command. A file that is a classic
image definition SHALL be built as "Building a classic image from a
definition" requires instead.

Before running `ubuntu-image` it SHALL refuse, naming the reason:
- a missing file;
- an unsigned JSON draft (naming `idiot assertion sign <file>`);
- a file that is neither a classic image definition nor a file whose
  last assertion is a model;
- a classic model (`classic: true`), saying that a classic image is
  built from an image definition that names the model in
  `model-assertion`;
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

#### Scenario: A classic model
- **WHEN** the user runs `idiot image build desk.model` for a model with `classic: true`
- **THEN** the command fails before running `ubuntu-image` or `sudo`, and stderr says a classic image is built from an image definition that names the model in `model-assertion`

#### Scenario: Neither a model nor a definition
- **WHEN** the user runs `idiot image build notes.txt` for a file that holds neither
- **THEN** the command fails before running `ubuntu-image` or `sudo`, saying the file is neither a signed model nor an image definition

## ADDED Requirements

### Requirement: Checking a classic image definition
`idiot image check <file>.yaml` SHALL check a classic image definition
(the YAML file `ubuntu-image classic` builds from) without building it,
without root and without the network. It SHALL be a host command. It
SHALL not need `ubuntu-image` or `sudo` on the host.

It SHALL report as errors, each naming the key:
- a file that isn't a YAML mapping;
- a missing or blank `name`, `display-name`, `architecture`, `series`,
  `class` or `rootfs`;
- an `architecture` that isn't one of `amd64`, `armhf`, `arm64`,
  `s390x`, `ppc64el`, `riscv64`;
- a `class` that isn't `preinstalled`, `cloud` or `installer`;
- a `gadget` without a `url`, or with a `type` that isn't `git`,
  `directory` or `prebuilt`;
- a `rootfs` that has none, or more than one, of `seed`, `tarball` and
  `archive-tasks`;
- an `img` or `qcow2` artifact with no `gadget`;
- two artifacts with the same `name`, or an artifact name that holds a
  `/`;
- a local file or directory the definition names that doesn't exist: the
  `model-assertion`, a `directory` or `prebuilt` gadget, a `file://`
  tarball, and each `copy-file` source and cloud-init file. A relative
  path SHALL be read as relative to the definition's directory;
- a `model-assertion` that isn't a signed model, that isn't a classic
  model, or whose `architecture` differs from the definition's.

It SHALL report as warnings, and still pass:
- a key it doesn't know (`ubuntu-image` may be newer than idiot);
- a definition with no `artifacts` (only a root filesystem is built);
- a `model-assertion` whose `store` header isn't the active store.

It SHALL then show what a build would run as root, as "The root
confirmation" requires, without asking anything. It SHALL write
everything to stderr, print nothing on stdout, queue nothing in the eval
file, and exit 0 when there are no errors and 1 otherwise. Text taken
from the definition SHALL be shown with control characters as text.

#### Scenario: A good definition
- **WHEN** the user runs `idiot image check desk.yaml` for a definition with every required key, a `prebuilt` gadget directory that exists and one `img` artifact
- **THEN** stderr says the definition is fine and lists what a build would run as root, stdout is empty, and the command exits 0

#### Scenario: A missing key
- **WHEN** `desk.yaml` has no `series`
- **THEN** stderr names `series` as missing, and the command exits 1

#### Scenario: A model for another architecture
- **WHEN** `desk.yaml` says `architecture: arm64` and its `model-assertion` is a signed classic model with `architecture: amd64`
- **THEN** stderr says the model is for amd64 and the definition for arm64, and the command exits 1

#### Scenario: An Ubuntu Core model
- **WHEN** `desk.yaml`'s `model-assertion` is a signed model without `classic: true`
- **THEN** stderr says a classic image needs a classic model, and the command exits 1

#### Scenario: An unknown key
- **WHEN** `desk.yaml` has a top-level key `flavour` that idiot doesn't know
- **THEN** stderr warns about `flavour`, and the command exits 0 when nothing else is wrong

#### Scenario: A relative path
- **WHEN** `images/desk.yaml` says `model-assertion: file://desk.model`, `images/desk.model` exists, and the user runs `idiot image check images/desk.yaml` from the directory above
- **THEN** the model is found and checked

### Requirement: Building a classic image from a definition
`idiot image build [--cred <name>] [--yes] <file>.yaml` SHALL build the
artifacts a classic image definition names, with the host's
`ubuntu-image classic`, run as root as "Root for a classic build"
requires. It SHALL be the same host command as a model build, choosing by
the file's content, not its name.

Before running `sudo` or `ubuntu-image` it SHALL refuse, naming the
reason:
- everything `idiot image check` reports as an error for the file;
- `--snap`, `--channel`, `--validation`, `--user` or `-o`, saying the
  definition carries these (`customization.extra-snaps`, the artifact
  names);
- a definition with no `artifacts`;
- an artifact whose file already exists in the current directory;
- a current directory whose path is too long for `ubuntu-image`'s work
  directory (it allows 80 characters), naming the limit.

Warnings from the check SHALL be shown and the build SHALL go on.
Without `ubuntu-image` on the host it SHALL fail with the hint `snap
install ubuntu-image --classic`; without `sudo`, naming `sudo`.

It SHALL build in a private temporary directory in the current
directory. Each artifact SHALL be written to the current directory under
the name the definition gives it. It SHALL say on stderr where it wrote
each one, and SHALL name `idiot vm boot <file>` when there is exactly one
`img` artifact. It SHALL print nothing on stdout and queue nothing in the
eval file. When `ubuntu-image` fails, its output SHALL be shown and the
command SHALL exit non-zero, writing no artifact.

When the definition's `model-assertion` names a store that isn't the
active one, the command SHALL warn as a model build does, and still
build.

#### Scenario: A definition
- **WHEN** the user runs `idiot image build desk.yaml` on a terminal, confirms, and sudo accepts their password, for a definition with `artifacts.img` named `desk.img` and `artifacts.manifest` named `desk.manifest`
- **THEN** `ubuntu-image classic` is run as root with the definition, `desk.img` and `desk.manifest` are written in the current directory, stderr names `idiot vm boot desk.img`, and stdout is empty

#### Scenario: Chosen by content
- **WHEN** the user runs `idiot image build desk.def` for a file that holds a classic image definition
- **THEN** it is built as a definition

#### Scenario: A model option with a definition
- **WHEN** the user runs `idiot image build --snap hello-world desk.yaml`
- **THEN** the command fails before `sudo` runs, saying a definition lists its snaps in `customization.extra-snaps`

#### Scenario: A definition with errors
- **WHEN** `desk.yaml` has no `rootfs`
- **THEN** the command fails as `idiot image check desk.yaml` does, and neither `sudo` nor `ubuntu-image` runs

#### Scenario: Existing artifact
- **WHEN** `desk.img` exists and `desk.yaml` names an `img` artifact `desk.img`
- **THEN** the command fails naming `desk.img`, and nothing is built

#### Scenario: Only a root filesystem
- **WHEN** `desk.yaml` has no `artifacts`
- **THEN** the command fails saying the definition names no artifacts, so nothing would be kept

#### Scenario: ubuntu-image fails
- **WHEN** `ubuntu-image classic` exits non-zero
- **THEN** its output is shown, the command exits non-zero, and no artifact is in the current directory

### Requirement: Root for a classic build
A classic build SHALL run `ubuntu-image classic` through `sudo`, which
idiot calls itself. A model build SHALL never call `sudo`. Nothing else
in the build SHALL run as root except what "After a classic build"
requires.

`UBUNTU_STORE_ID` and `UBUNTU_STORE_AUTH` SHALL reach `ubuntu-image`
through its environment: idiot SHALL ask `sudo` to keep those two
variables by name, and no others. `--cred <name>` SHALL set
`UBUNTU_STORE_AUTH` to that saved credential for the `sudo` call only. A
credential SHALL never be on a command line (idiot's, `sudo`'s or
`ubuntu-image`'s), printed or written to a file. When `sudo` refuses to
keep the variables, the command SHALL fail saying so, and SHALL not run
the build without them.

`sudo` SHALL ask for the password on the user's terminal. Without a
terminal, the build SHALL run only when `--yes` is given and `sudo` needs
no password; otherwise it SHALL fail before anything is built, saying a
classic build needs a terminal for sudo.

#### Scenario: The credential under sudo
- **WHEN** a credential is active and the user builds `desk.yaml`
- **THEN** `ubuntu-image` sees `UBUNTU_STORE_AUTH` and `UBUNTU_STORE_ID` in its environment, and no process's arguments contain the credential

#### Scenario: Another credential
- **WHEN** the user runs `idiot image build --cred ci desk.yaml`
- **THEN** `ubuntu-image` sees `ci`'s credential in `UBUNTU_STORE_AUTH`, and the shell's own variables are unchanged

#### Scenario: Nothing else is kept
- **WHEN** the shell has `MY_SECRET` exported and the user builds `desk.yaml`
- **THEN** idiot doesn't ask `sudo` to keep `MY_SECRET`

#### Scenario: A model build
- **WHEN** the user runs `idiot image build kiosk.model`
- **THEN** `sudo` isn't run

#### Scenario: No terminal
- **WHEN** the command runs without a terminal and `sudo` would need a password
- **THEN** it fails before `ubuntu-image` runs, saying a classic build needs a terminal for sudo

#### Scenario: sudo won't keep the variables
- **WHEN** the host's sudo policy refuses to keep `UBUNTU_STORE_AUTH`
- **THEN** the command fails naming the variable and the sudo policy, and nothing is built

### Requirement: The root confirmation
Before a classic build calls `sudo`, and at the end of `idiot image
check`, idiot SHALL list on stderr what the definition makes
`ubuntu-image` run or fetch as root:
- each `customization.manual.execute` path;
- a `git` gadget's URL (its build runs as root, with the store
  credential in its environment);
- each `customization.extra-ppas` name;
- a `rootfs.tarball` URL, and whether it has a `sha256sum` or `gpg`;
- each `rootfs.seed` URL, and a `rootfs.mirror` that isn't Ubuntu's own
  archive or ports mirror.

A definition with none of these SHALL be said to run only Ubuntu's own
packages. `idiot image build` SHALL then ask the user on the terminal to
confirm the build, defaulting to no. `--yes` SHALL skip the question, not
the list. Without a terminal and without `--yes`, the command SHALL fail
naming `--yes`. Declining SHALL exit non-zero with nothing built and
`sudo` not run.

#### Scenario: A script in the definition
- **WHEN** `desk.yaml` has `customization.manual.execute` with path `/usr/local/bin/setup.sh` and the user runs `idiot image build desk.yaml`
- **THEN** stderr lists `/usr/local/bin/setup.sh` as run as root before the question is asked

#### Scenario: A git gadget
- **WHEN** `desk.yaml`'s gadget has `type: git`
- **THEN** stderr names the gadget's URL and says its build runs as root and sees the store credential

#### Scenario: Declined
- **WHEN** the user answers no
- **THEN** the command exits non-zero, `sudo` isn't run, and nothing is written

#### Scenario: --yes
- **WHEN** the user runs `idiot image build --yes desk.yaml`
- **THEN** the list is shown, no question is asked, and the build goes on to `sudo`

#### Scenario: No terminal, no --yes
- **WHEN** the command runs without a terminal and without `--yes`
- **THEN** it fails naming `--yes`, and `sudo` isn't run

### Requirement: After a classic build
After `ubuntu-image classic` succeeds, each artifact SHALL be given to
the user who ran idiot (owner and group) before it is moved into place,
so nothing idiot leaves in the current directory is owned by root.

The temporary directory SHALL be removed after the build, whether it
succeeded, failed or was interrupted. Because root wrote in it, it is
removed through `sudo`. Before removing it, idiot SHALL check whether
anything is still mounted beneath it. When something is, idiot SHALL
remove nothing, SHALL name the directory and each mount point on stderr,
and SHALL exit non-zero even if the artifacts were written. The removal
SHALL never cross into another filesystem. When `sudo` can't be used for
the removal without asking again and there is no terminal to ask on,
idiot SHALL leave the directory and name it.

#### Scenario: Ownership
- **WHEN** a classic build succeeds for user `ada`
- **THEN** every artifact in the current directory is owned by `ada` and their group

#### Scenario: Clean-up
- **WHEN** a classic build succeeds or fails
- **THEN** no temporary directory is left in the current directory

#### Scenario: A mount left behind
- **WHEN** `ubuntu-image` is killed and leaves a filesystem mounted inside the temporary directory
- **THEN** idiot removes nothing, names the directory and the mount point, and exits non-zero

#### Scenario: Interrupted
- **WHEN** the user presses Ctrl-C during the build and nothing is left mounted
- **THEN** the temporary directory is removed and no artifact is written
