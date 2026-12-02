## ADDED Requirements

### Requirement: Reading a VM's state as its login user
When `idiot inspect state --name <vm>` reads a running VM's state over
ssh, it SHALL log in as the VM's recorded login user (see the `vm`
capability, "The VM's login user"). Without one, it SHALL log in as the
Launchpad user. Its errors about ssh and sudo SHALL name the user it
tried.

#### Scenario: A VM with a system user
- **WHEN** VM `a` runs, was booted with `--user` for the system-user `ada`, and no Launchpad user is set
- **THEN** `idiot inspect state --name a --json` reads the state over ssh as `ada`, and stdout carries only the JSON
