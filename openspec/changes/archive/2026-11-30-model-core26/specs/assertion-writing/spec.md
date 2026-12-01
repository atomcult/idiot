## MODIFIED Requirements

### Requirement: Model essentials
For a model, the writer SHALL ask for `model`, `base` (default `core26`),
`grade` (`dangerous`, `signed` or `secured`; default `signed`) and an
optional `display-name`. For an Ubuntu Core model (see "Classic models"),
before asking for other snaps, it SHALL propose the essential snaps for
that base and architecture:
- `snapd` in `latest/stable`;
- the base in `latest/stable`;
- for amd64, `pc` and `pc-kernel`, and for arm64 and armhf, `pi` and
  `pi-kernel`, each in the base's track (`26/stable` for `core26`), each
  only when the store has a revision for the model's architecture in that
  channel.

For any other architecture, and for a proposed gadget or kernel the store
has no revision of for the architecture in that channel, it SHALL ask for
the gadget or kernel with no default, saying on stderr which proposal had
no revision; without a terminal it SHALL fail naming the snap and the
channels that have a revision for the architecture, and write nothing. The user SHALL be able to replace each essential snap.
Essential snaps SHALL carry no `presence` or `modes`. Other snaps SHALL
default to `presence` `required`. A model SHALL be able to list validation
sets (`account-id`, `name`, optional `sequence`, `mode` `enforce` or
`prefer-enforce`).

#### Scenario: Essentials for core24 on amd64
- **WHEN** the user writes an amd64 model with base `core24` and accepts the proposed essentials
- **THEN** `snaps` holds `pc` and `pc-kernel` with `default-channel` `24/stable`, and `core24` and `snapd` with `latest/stable`, none with `presence`

#### Scenario: An Ubuntu Core model is still the default
- **WHEN** the user runs `idiot assertion new model --no-edit -o -` without a terminal, with no `--classic` and no `classic` header given
- **THEN** the draft has no `classic` or `distribution` header, and lists a gadget and a kernel

#### Scenario: Other architecture
- **WHEN** the target architecture is `riscv64`
- **THEN** the writer asks for the gadget and the kernel without proposing one

#### Scenario: core26 by default
- **WHEN** the user writes an amd64 model without giving a base and accepts the proposed essentials
- **THEN** `base` is `core26`, and `snaps` holds `pc` and `pc-kernel` with `default-channel` `26/stable` and `core26` and `snapd` with `latest/stable`

#### Scenario: No revision for the architecture
- **WHEN** the user writes an armhf model with base `core26` on a terminal, and `pi-kernel` has no armhf revision in `26/stable`
- **THEN** stderr says `pi-kernel` has no armhf revision in `26/stable`, and the writer asks for the kernel with no default

#### Scenario: No revision without a terminal
- **WHEN** the same armhf model is written with `--no-edit` and no `--snap` for the kernel, without a terminal
- **THEN** the command fails naming `pi-kernel` and the channels where it has an armhf revision, and writes nothing

### Requirement: Classic models
`idiot assertion new model` SHALL write an Ubuntu Core model or a classic
model. On a terminal it SHALL ask which, defaulting to Ubuntu Core, unless
the kind is already given: by `--classic`, by `--set classic=true` or
`--set classic=false`, or by the template of `--from` or `--from-store`.
Without a terminal and without any of those, it SHALL write an Ubuntu
Core model. `idiot assertion edit` SHALL keep the kind the draft has and
not ask.

For a classic model the writer SHALL:
- set `classic` to `true`;
- ask for `distribution` (default `ubuntu`), refusing a value that isn't
  an os-release ID (lowercase letters, digits, `.`, `_` and `-`);
- propose `snapd` and the base in `latest/stable`, as for an Ubuntu Core
  model;
- ask for a gadget with no default, where an empty answer means none;
- ask for a kernel only when a gadget was given, where an empty answer
  again means none;
- without a terminal, add a gadget or kernel only when `--snap` names one;
- give `classic: true` to every app snap the store releases with classic
  confinement in the chosen channel.

For an Ubuntu Core model, a snap the store releases with classic
confinement SHALL be added with a warning on stderr that an Ubuntu Core
device can't install it.

#### Scenario: Classic without a terminal
- **WHEN** the user runs `idiot assertion new model --classic --set model=desk --no-edit -o -` without a terminal
- **THEN** the draft has `classic` `true`, `distribution` `ubuntu`, and `snaps` holding `snapd` and `core26` but no gadget or kernel, and `idiot assertion check` passes it

#### Scenario: Asked on a terminal
- **WHEN** the user runs `idiot assertion new model` on a terminal and answers `classic`
- **THEN** the writer asks for `distribution` and then a gadget, and asks for a kernel only if a gadget was given

#### Scenario: Classic-confined app snap
- **WHEN** a classic model adds a snap the store releases with classic confinement in `latest/stable`
- **THEN** its entry has `classic` `true`

#### Scenario: Classic-confined snap in an Ubuntu Core model
- **WHEN** an Ubuntu Core model adds a snap the store releases with classic confinement
- **THEN** the snap is added without `classic`, and stderr warns that an Ubuntu Core device can't install it

#### Scenario: Editing keeps the kind
- **WHEN** the user runs `idiot assertion edit desk.json` on a classic model
- **THEN** the writer doesn't ask which kind of model it is, keeps `classic` and `distribution`, and doesn't propose a gadget or kernel

#### Scenario: Invalid distribution
- **WHEN** the user runs `idiot assertion new model --classic --set distribution=Ubuntu`
- **THEN** the command fails saying `Ubuntu` isn't an os-release ID, and writes nothing
