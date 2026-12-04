# Spec Delta

## ADDED Requirements

### Requirement: Confined only inside the idiot snap
idiot SHALL treat itself as running confined in its snap only when the
environment is the idiot snap's own: `SNAP` is set and `SNAP_NAME` is
`idiot`. With `SNAP` set by another snap (a shell or terminal that a
snap started), an idiot installed from source SHALL behave exactly as it
does with `SNAP` unset: the same state and cache directories, and an
`idiot init` whose integration runs that install. Inside the idiot snap,
an empty or unset `SNAP_USER_COMMON` SHALL fail every command, naming the
variable, before anything is read or written.

#### Scenario: A source install in another snap's shell
- **WHEN** idiot is installed in `~/.local`, the shell has `SNAP=/snap/code/123`, `SNAP_NAME=code` and `SNAP_USER_COMMON=/home/u/snap/code/common`, and the user runs `idiot auth list`
- **THEN** it lists the credentials in `~/.local/share/idiot/auth`, and nothing is created under `/home/u/snap/code`

#### Scenario: Its integration, too
- **WHEN** the same shell runs `idiot init bash`
- **THEN** the function it prints runs the `~/.local` install, and exports no `IDIOT_SNAP`

#### Scenario: The snap, as before
- **WHEN** the idiot snap runs a command confined (`SNAP_NAME=idiot`, or a parallel install whose `SNAP_INSTANCE_NAME` is `idiot_dev`)
- **THEN** its state is the snap's common directory, as before

#### Scenario: No common directory
- **WHEN** a command runs with `SNAP_NAME=idiot`, `SNAP` set and `SNAP_USER_COMMON` empty
- **THEN** it fails naming `SNAP_USER_COMMON`, and creates nothing under `/`
