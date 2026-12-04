# Proposal

## Why

The snap ships for amd64, arm64, armhf and riscv64, but `snapcraft.yaml`
builds each one only on its own architecture (the short platform form,
build-on = build-for). Testing an arm64, armhf or riscv64 build today means
Launchpad's `remote-build`, which uploads the source and waits in a queue,
or owning hardware for each architecture.

The aim is to pack any architecture's snap and components locally on an
amd64 machine, so a change that might break another architecture shows up
before it ships. Two parts can't do that today:

- **`helpers`:** snapcraft's Rust plugin has no cross support. It runs
  `cargo install` for the build machine. Two of the crates compile C:
  `ring` (through rustls) and `xz2`.
- **`pkg-index`:** it runs the freshly built `idiot-helper` during the
  build. In a cross build that binary is for the target architecture.

## What Changes

- Each platform in `snapcraft.yaml` can be built on amd64 as well as on
  itself (`build-on: [amd64, <arch>]`, `build-for: [<arch>]`), so
  `snapcraft pack --platform arm64` works on an amd64 machine. Native
  builds (Launchpad, `remote-build`, native CI) build from the same file,
  unchanged.
- The `helpers` part compiles the three Rust helpers for the target's Rust
  triple, using that architecture's cross GCC as linker and C compiler
  (build-packages chosen per build-on/build-for). A native build is
  unchanged.
- A cross build also builds a native `idiot-helper` for the build machine.
  `pkg-index` runs that copy, and it is never primed into the snap.
- `snap/local/check-components` also checks that every ELF file in the
  snap and in each component beside it is for the snap's architecture, and
  names any that aren't.
- The build steps in CLAUDE.md and README cover packing another
  architecture.

Nothing changes on stdout or in the eval file, and the snap stages nothing
new at runtime. New build-only dependencies: the cross GCC packages for
arm64, armhf and riscv64 when building on amd64, and the matching Rust
targets.

## Capabilities

### New Capabilities

### Modified Capabilities
- `installation`: a new requirement that every architecture's snap and
  components can be built on amd64 as well as natively, with the same
  contents, and that the build checks each binary's architecture.

## Impact

- `snap/snapcraft.yaml`: `platforms`, the `helpers` part (Rust target,
  cross linker and C compiler, a native `idiot-helper` kept out of prime)
  and the `pkg-index` part (runs the native copy).
- `snap/local/check-components`: an ELF architecture check over the snap
  and the components beside it.
- `tests/unit`: a test for that check, with small ELF headers made up for
  each architecture.
- Docs: CLAUDE.md (Commands) and README (building).
- Not changed: idiot's commands, the shell code, and the components'
  contents.
