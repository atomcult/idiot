## ADDED Requirements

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
- **THEN** it builds natively from the same `snapcraft.yaml`, with the same contents as before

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
