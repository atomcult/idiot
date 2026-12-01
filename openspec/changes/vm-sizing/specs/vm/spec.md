## MODIFIED Requirements

### Requirement: Listing VMs
`idiot vm list` SHALL print one line per VM to stdout, under a header
line: its name, image path, architecture, `running` or `stopped`, ssh
port, its `--port` forwards (`host:guest`, comma-separated, `-` for
none), its memory and its number of CPUs. A VM SHALL be `running` only while its qemu process is alive. With
no VMs it SHALL print nothing to stdout and say so on stderr.

#### Scenario: Running and stopped
- **WHEN** the VM `a` is running on 8022 and the VM `b` is stopped
- **THEN** `idiot vm list` prints `a` as running with port 8022 and `b` as stopped with its recorded port

#### Scenario: Forwards
- **WHEN** the VM `a` was booted with `--port 8080:80 --port 8443:443`
- **THEN** `idiot vm list` shows `8080:80,8443:443` for `a`, and `-` for a VM without forwards

#### Scenario: Stale pid
- **WHEN** a VM's qemu was killed with SIGKILL and its pid file remains
- **THEN** `idiot vm list` shows the VM as stopped

#### Scenario: Pipeable
- **WHEN** the user runs `idiot vm list | grep running`
- **THEN** grep prints the running VMs' lines

#### Scenario: Sizes
- **WHEN** the VM `a` was booted with `--memory 4G --cpus 2` and `b` with neither, on an 8-CPU host
- **THEN** `idiot vm list` shows 4G and 2 for `a`, and 2G and 8 for `b`

## ADDED Requirements

### Requirement: VM size
`idiot vm boot` (and `idiot vm <image>`) SHALL take `--memory <size>`, a
number of megabytes or a number followed by `M` or `G`, and `--cpus <n>`. A
VM SHALL get 2 GB of memory and all of the host's CPUs unless told
otherwise. The values a boot is given SHALL be recorded in the VM's
settings and used by its later boots until given again. Memory SHALL be
refused below 256 MB or above the host's total memory; CPUs below 1 or
above the host's count, in each case before qemu starts and naming the
limit.

#### Scenario: A bigger guest, remembered
- **WHEN** the user runs `idiot vm boot --name a --memory 4G --cpus 2 core.img`, stops it, and runs `idiot vm boot --name a`
- **THEN** both boots give the guest 4 GB and 2 CPUs

#### Scenario: Defaults
- **WHEN** the user boots a new VM without `--memory` or `--cpus` on an 8-CPU host
- **THEN** the guest gets 2 GB and 8 CPUs

#### Scenario: Too much
- **WHEN** the host has 16 GB and the user runs `idiot vm boot --memory 64G core.img`
- **THEN** the command fails before qemu starts, saying the host has 16 GB
