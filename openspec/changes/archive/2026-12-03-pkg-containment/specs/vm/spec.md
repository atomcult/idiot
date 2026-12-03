## ADDED Requirements

### Requirement: Forwards stay on this machine
A VM's ssh port and its `--port` forwards SHALL listen on 127.0.0.1 only,
never on the host's other interfaces: a dev VM can have a password user and
passwordless sudo. idiot's own ssh and scp to a VM (`vm ssh`, `scp`,
`install`, `logs`, `ack` and the rest) SHALL never forward the user's ssh
agent or X11, whatever the user's ssh configuration says.

#### Scenario: ssh port on loopback
- **WHEN** the user runs `idiot vm boot core.img` and the VM's ssh is forwarded from 8022
- **THEN** port 8022 is listened on at 127.0.0.1 only, not on 0.0.0.0 or the host's other addresses

#### Scenario: A forward on loopback
- **WHEN** the user runs `idiot vm boot --port 8080:80 core.img`
- **THEN** port 8080 is listened on at 127.0.0.1 only

#### Scenario: No agent in the VM
- **WHEN** the user's ssh configuration has `ForwardAgent yes` for every host and they run `idiot vm ssh`
- **THEN** the session in the VM has no `SSH_AUTH_SOCK`
