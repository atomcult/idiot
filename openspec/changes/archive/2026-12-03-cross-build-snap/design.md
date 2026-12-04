# Design

## Context

See proposal.md for why. The relevant state of `snap/snapcraft.yaml`:

- **`platforms`** uses the short form (`arm64:`), which means build-on =
  build-for. `snapcraft pack --platform arm64` on amd64 finds no matching
  build.
- **`helpers`** (rust plugin, `rust-channel: "1.91.1"`, `rust-path`:
  idiot-store, idiot-helper, idiot-fetch) runs `cargo install --path` for
  each crate. The plugin has no cross support: no `--target`, no linker
  setup (checked in craft-parts' `rust_plugin.py` in snapcraft 9.3).
  `override-pull` installs the toolchain, and `override-build` writes
  `.cargo/config.toml` (`[env] IDIOT_VERSION`) before `craftctl default`.
  `build-attributes: [enable-patchelf]` points the helpers at core26's
  loader when they're primed.
- **Crates that compile C:** `ring` (through reqwest's rustls, in
  idiot-store and idiot-fetch) and `xz2` with `static` (liblzma, in
  idiot-helper). Both use the `cc` crate, which picks the target's C
  compiler.
- **`pkg-index`** runs `${CRAFT_STAGE}/lib/idiot/libexec/idiot-helper`
  (`pkg-strip`, `pkg-commands`) during its build. It uses the stage copy,
  which isn't patched yet.
- **Everything else** uses the build machine's own tools on the
  target's files (`patchelf`, `readelf`, `dpkg-deb`, `curl`), or
  `CRAFT_ARCH_BUILD_FOR`/`CRAFT_ARCH_TRIPLET_BUILD_FOR`. snapcraft fetches
  stage-packages for build-for itself (foreign architecture, ports
  archive).

## Goals / Non-Goals

**Goals:**
- `snapcraft pack --platform <arch>` on amd64 for arm64, armhf and
  riscv64, producing the same files as a native build.
- Native builds are untouched: same `snapcraft.yaml`, same steps when
  build-on = build-for.
- A wrong-architecture binary can't ship unnoticed.

**Non-Goals:**
- Building on arm64 for other architectures (only amd64 as the cross
  host).
- CI wiring (none exists yet). This makes local cross packs possible;
  running them in CI is a separate decision.
- Running the cross-built snap on its architecture as part of the build.
  The tasks test it once by hand (see tasks.md).

## Decisions

### Platforms: one entry each, built on itself or on amd64

```yaml
platforms:
  amd64:
  arm64:
    build-on: [amd64, arm64]
    build-for: [arm64]
  armhf:
    build-on: [amd64, armhf]
    build-for: [armhf]
  riscv64:
    build-on: [amd64, riscv64]
    build-for: [riscv64]
```

Each architecture keeps one platform entry, and so one artifact name.
Launchpad and `remote-build` pick the native build-on.
**Alternative:** separate `arm64-cross` entries. Rejected: two names for
one artifact, and `--platform` would need to know which kind of build it
is.

### Cross-compiling the helpers in the part, not the plugin

Only when `CRAFT_ARCH_BUILD_ON != CRAFT_ARCH_BUILD_FOR`:

- **`override-pull`** installs the toolchain with the target:
  `rustup toolchain install 1.91.1 --profile minimal --target <triple>`.
- **`override-build`** adds to the `.cargo/config.toml` it already
  writes:
  - `[build] target = "<triple>"`
  - `[target.<triple>] linker = "<gnu>-gcc"`
  - `[env] CC_<triple_> = "<gnu>-gcc"`, so ring's and liblzma's C goes
    through the cross GCC as well.

  `cargo install` honours `build.target` and still installs into
  `<root>/bin`, so the plugin's install step and the part's `organize`
  are unchanged.

| build-for | Rust triple | GNU triplet / cross GCC package |
|---|---|---|
| arm64 | aarch64-unknown-linux-gnu | aarch64-linux-gnu / gcc-aarch64-linux-gnu |
| armhf | armv7-unknown-linux-gnueabihf | arm-linux-gnueabihf / gcc-arm-linux-gnueabihf |
| riscv64 | riscv64gc-unknown-linux-gnu | riscv64-linux-gnu / gcc-riscv64-linux-gnu |

The cross GCC comes in through snapcraft's grammar
(`- on amd64 to arm64: [gcc-aarch64-linux-gnu]`, and so on), so a native
build installs nothing extra.

**Alternatives:**
- `rust-cargo-parameters: [--target, …]`. Rejected: it's static YAML and
  can't differ per platform.
- `cross` or `cargo-zigbuild`. Rejected: a container tool, or a new
  toolchain, for what plain cargo and Ubuntu's cross GCC do.
- Another plugin. Rejected: nil with hand-written cargo would lose the
  plugin's toolchain pinning for nothing.

### A native idiot-helper for pkg-index, kept out of the snap

In a cross build, the helpers part also runs
`cargo build --release --locked -p idiot-helper --target <build machine's triple>`
(its own target directory) and installs the result as
`native/idiot-helper`. The part's `prime: [-native]` keeps it out of the
snap. `pkg-index` (after helpers) runs `${CRAFT_STAGE}/native/idiot-helper`
when that exists, else the staged target helper, as now.

**Why in helpers:** it already has the pinned toolchain and the tracked
source.
**Alternative:** pkg-index builds its own. Rejected: a second toolchain
pull and source copy.

**Why not qemu-user:** binfmt on the build machine would let pkg-index
run the target binary. Rejected: an extra build dependency that's slow,
and it depends on the build machine's kernel setup.

### Patching the helpers with patchelf-host, not enable-patchelf

The first arm64 cross pack showed that snapcraft's `enable-patchelf`
gives cross-built binaries the build machine's loader:
`/snap/core26/current/lib64/ld-linux-x86-64.so.2` on aarch64 helpers.
That's the risk recorded below. The helpers part now patches its `bin/`
with `snap/local/patchelf-host` for `CRAFT_ARCH_TRIPLET_BUILD_FOR`, as
the components already are. `patchelf-host` keeps the loader each binary
asks for, under core26, so an aarch64 helper gets
`/snap/core26/current/lib/ld-linux-aarch64.so.1`, and a native build gets
what `enable-patchelf` gave it.

Since the staged helpers are now patched, `pkg-index` always runs
`native/idiot-helper`, which is unpatched. In a native build it's a copy
of the helper just built.

### Stage-packages for the target

craft-parts in snapcraft 9.3 fetches every unqualified stage-package for
the build machine (`part_handler.py`: `arch=step_info.host_arch`). The
first arm64 pack came out with amd64 tools in all eight components.

- **Qualify every stage-package** with `${CRAFT_ARCH_BUILD_FOR}`.
  craft-application expands it for the build-for architecture before the
  build, so natively it's the native architecture.
- **Leave `ubuntu-keyring` unqualified.** It's `Architecture: all`, the
  same for every architecture.
- **Add the ports archive** as a `package-repositories` entry for arm64,
  armhf and riscv64 (signed with Ubuntu's 2018 archive key, like resolute
  itself), so an amd64 build machine can fetch those packages.

Even then, apt settles some dependencies with the build machine's
package: `Multi-Arch: same` libraries behind `foreign` or `:any`
dependencies, and `foreign` tools such as xz-utils and uuid-runtime. Two
measures handle that:

- **List them explicitly**, qualified, in their part:
  `libpython3.14-minimal` and `libpython3.14-stdlib` for vm (gdb links
  libpython, and core ships python3), `xz-utils` for debug,
  `uuid-runtime` for hardware.
- **`component-build` removes the leftovers** in a cross build only,
  through `elf_dedupe` in `snap/local/elf-lib`, shared with
  check-components. A build machine's binary goes when the target's copy
  is at the same path with the target's triplet, and so do the links that
  pointed at it. One with no target copy fails the build, naming it, so a
  missing dependency is caught there instead of shipping.

perl's libraries (libperl, gdbm) are dropped along with perl, which
component-build already removes. Nothing links them, so native components
lose only those dead files.

### Architecture check in check-components

`check-components` unpacks the snap, and each `idiot+*.comp` beside it,
into its work directory. It checks ELF programs and shared objects
(e_type 2 or 3), choosing them the way `patchelf-host` chooses what to
patch:

- any of them under a `bin`, `sbin` or `libexec` directory;
- shared objects (`*.so`, `*.so.*`) under a `lib` directory;
- anything else under `lib` that has a loader (a PT_INTERP program
  header, read with `od` like the rest).

Static files that aren't shared objects are left out (OpenSBI's
`fw_dynamic.elf` sits in `usr/lib/<triplet>/opensbi`), and so are
`share/` and `lib/firmware`.

Each checked file's e_machine (`od -j18 -N2`, as `patchelf-host` reads
it) must be the snap's architecture's: 62, 183, 40 or 243. The four
architectures are all little-endian, and the offset is the same for 32-
and 64-bit ELF. It prints each mismatch with its path and architecture
name, then fails. The scan is a function with a `--elf <dir> <arch>`
entry point, so a unit test can run it on hand-made ELF files without a
snap.

**Why not `file` or `readelf`:** check-components runs on the build
machine after a pack, and `od` is everywhere.

## Risks / Trade-offs

- **[Risk]** snapcraft's enable-patchelf patches a cross-built helper with
  the wrong loader, or none. → check-components runs the e_machine check.
  The tasks also inspect the primed helper's interpreter
  (`patchelf --print-interpreter`), which must be core26's for the target
  (for example `/snap/core26/current/lib/ld-linux-aarch64.so.1`).
- **[Risk]** Some stage-package's cross fetch differs from the native one
  (ports mirror timing). → Both use the archive at pack time, as native
  builds already do. The arm64 file-list comparison in the tasks catches
  a difference.
- **[Risk]** ring or liblzma can't find the cross C compiler. → `CC_<triple>`
  is set explicitly, and the build fails loudly if it can't.
- **[Trade-off]** A cross build compiles idiot-helper twice. → Only in
  cross builds, and about 30 s.
