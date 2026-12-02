## ADDED Requirements

### Requirement: Confdb delegations on a VM
`idiot vm control <vm>` SHALL print, on stdout, the delegations in the
running VM's confdb-control: one line per operator, view and
authentication, or nothing when it has none, with `--json` printing it as
a confdb-control draft instead. `idiot vm control <vm> <file.json>` SHALL
make the VM's delegations match the draft: it SHALL compare the draft's
groups with the VM's current ones, show the operators and views that will
be delegated and undelegated, ask `[y/N]` on a terminal (`--yes`
without one), and then ask snapd on the VM to delegate or undelegate
each, so that the device signs the new confdb-control itself. It SHALL
fail before changing anything when the draft's `brand-id`, `model` or
`serial` isn't the VM's, when the VM has no serial, or when snapd's
`experimental.confdb` or `experimental.remote-device-management` isn't
enabled on the VM, naming the `snap set system …` command that enables
it. It SHALL be a host command, and SHALL log in to the VM as the other
ssh-based `vm` commands do.

#### Scenario: Delegations listed
- **WHEN** VM `a`'s confdb-control delegates `my-brand/network/wifi-setup` to `op-account` with `operator-key`, and the user runs `idiot vm control a`
- **THEN** stdout has one line with `op-account`, `my-brand/network/wifi-setup` and `operator-key`

#### Scenario: A draft applied
- **WHEN** the draft adds the view `my-brand/network/wifi-state` for `op-account` and the user runs `idiot vm control a abc123-control.json --yes`
- **THEN** the VM's confdb-control has a new revision delegating both views to `op-account`, and stderr names the view that was delegated

#### Scenario: Another device's draft
- **WHEN** the draft's `serial` is `zzz999` and VM `a`'s serial is `abc123`
- **THEN** the command fails naming both serials and changes nothing

#### Scenario: Features not enabled
- **WHEN** `experimental.remote-device-management` isn't enabled on VM `a`
- **THEN** the command fails naming `snap set system experimental.remote-device-management=true`, and changes nothing
