# installation Specification

## Purpose

How idiot is installed (from source with `make install`, or as a snap),
where each install keeps its state, and the guarantees the shell
integration relies on, such as a command path that stays valid across
upgrades.

## Requirements

### Requirement: Source install
`make install` SHALL install idiot under `PREFIX` (default `~/.local`) with a
launcher at `PREFIX/bin/idiot`; `make uninstall` SHALL remove both, and
`make purge` SHALL additionally remove idiot's user data and cache.

#### Scenario: Default prefix
- **WHEN** the user runs `make install`
- **THEN** `~/.local/bin/idiot` runs idiot and `idiot version` shows the installed version

### Requirement: Snap install
The snap SHALL be built on the core26 base (Ubuntu 26.04 LTS) for amd64,
arm64, armhf and riscv64, with every component available on each. It SHALL be strictly confined and SHALL declare
no plugs or slots. It
SHALL keep idiot's state in the snap's per-user common directory
(`~/snap/<instance>/common`), shared by all revisions and by host commands.
Tools beyond the snap's own fzf, and idiot pkg's indexes, SHALL come from
optional components (`core`, `vm`, `tpm`, `network`, `hardware`, `boot`,
`debug`, `pkg`; see the bundled-tools capability), each installed with `snap install idiot+<name>`; without the
one a command needs, the command SHALL fail naming that component.

#### Scenario: No interfaces
- **WHEN** the snap is installed
- **THEN** `snap connections idiot` lists nothing and every command works

#### Scenario: State across refreshes
- **WHEN** a credential was saved and the snap is refreshed to a new revision
- **THEN** `idiot auth list` still shows it

#### Scenario: Inspection tools without the component
- **WHEN** the snap is installed without `core`, the host has no debugfs, and the user runs `idiot run debugfs -V`
- **THEN** the command fails telling the user to install `idiot+core`

#### Scenario: TPM tools without the component
- **WHEN** the snap is installed with `core` but without `tpm`, the host has no tpm2-tools, and the user runs `idiot run tpm2_pcrread`
- **THEN** the command fails telling the user to install `idiot+tpm`

#### Scenario: Bundled tools without the host's
- **WHEN** the snap is installed and the host has no fzf
- **THEN** pickers such as `idiot store use` still work using the snap's fzf

#### Scenario: Components across refreshes
- **WHEN** `idiot+vm` is installed and the snap is refreshed to a new revision
- **THEN** `idiot vm` uses the `vm` component of the new revision without the shell integration being reloaded

#### Scenario: On an arm64 device
- **WHEN** the user runs `snap install idiot idiot+core` on an arm64 Ubuntu Core device
- **THEN** both install and `idiot run sgdisk --version` runs the arm64 build

#### Scenario: On an Ubuntu Core 24 device
- **WHEN** the user runs `snap install idiot` on an Ubuntu Core 24 device
- **THEN** snapd installs core26 alongside the device's base and idiot runs on it

### Requirement: Data directory
idiot's data directory SHALL be `${XDG_DATA_HOME:-~/.local/share}/idiot` for
a source install and `~/snap/<instance>/common` for the snap, and
`IDIOT_DATA_HOME` SHALL override it. The default locations other
capabilities name under `$XDG_DATA_HOME/idiot` (credentials, stores, models,
the Launchpad user) SHALL be read relative to this directory; their own
override variables (`IDIOT_AUTH_DIR`, `IDIOT_STORES_DIR`, …) still win.

#### Scenario: Snap credentials
- **WHEN** idiot is installed as a snap and the user runs `idiot auth add work`
- **THEN** the credential is saved in `~/snap/idiot/common/auth/work`

#### Scenario: Source and snap kept apart
- **WHEN** credentials were saved with a source install and the user switches to the snap
- **THEN** `idiot auth list` shows none until the user copies `~/.local/share/idiot` into `~/snap/idiot/common`

### Requirement: Stable command path in shell integration
`idiot init` SHALL embed a path to the idiot command that remains valid
across upgrades of the same installation: for the snap, its `/snap/bin`
command; for a source install, the installed launcher. It SHALL NOT embed a
path inside a specific snap revision.

#### Scenario: Snap refresh
- **WHEN** a shell loaded the integration and the snap is then refreshed to a new revision (and old revisions are removed)
- **THEN** `idiot status` in that shell still runs, using the new revision

### Requirement: Building for every architecture
The snap and its components SHALL build for each of its architectures
(amd64, arm64, armhf, riscv64) both on that architecture and on amd64. A
build on amd64 for another architecture SHALL produce the same files as a
native build of the same source, apart from build-specific detail inside
the binaries: the same commands, helpers, component tools and idiot pkg
indexes. Nothing used only to run the build (a helper built for the build
machine) SHALL be in the snap or a component.

After a pack, the components check (`snap/local/check-components`) SHALL
also check that every program and shared library in the snap, and in each
component file beside it, is for the snap's architecture. ELF files that a
package ships for other machines on purpose (a guest's firmware) are not
checked. It SHALL fail naming each file for another architecture, and
which architecture that is.

#### Scenario: arm64 on an amd64 machine
- **WHEN** the maintainer runs `snapcraft pack --platform arm64` on amd64
- **THEN** it produces the arm64 snap and its eight components, and `snap/local/check-components` on the snap passes

#### Scenario: Native builds unchanged
- **WHEN** the snap is built on an arm64 machine (or by Launchpad for arm64)
- **THEN** it builds natively from the same `snapcraft.yaml`, with the same tools as before

#### Scenario: The helpers are for the target
- **WHEN** an armhf snap built on amd64 is installed on an armhf device
- **THEN** `idiot auth add`, `idiot pkg install` and `idiot inspect state` run, so idiot-store, idiot-fetch and idiot-helper are armhf programs

#### Scenario: A binary for the wrong architecture
- **WHEN** a riscv64 snap holds an x86-64 program in `lib/idiot/libexec`
- **THEN** `snap/local/check-components` fails naming that file and `x86-64`

#### Scenario: Guest firmware is not a mistake
- **WHEN** the vm component of an arm64 snap holds qemu's s390x and hppa firmware ELF files under `usr/share`
- **THEN** `snap/local/check-components` doesn't count them

#### Scenario: Nothing from the build machine
- **WHEN** an arm64 snap was built on amd64
- **THEN** it holds no amd64 program, including the idiot-helper the build ran to make idiot pkg's indexes
