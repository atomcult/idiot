# Tasks

## 1. The architecture check

- [x] 1.1 In `snap/local/check-components`, add the ELF scan as a function with a `--elf <dir> <arch>` entry point. It covers programs and shared objects (e_type 2 or 3) under `bin`, `sbin`, `libexec` and `lib`, excluding `lib/firmware` and `share/`. Each one's e_machine must be 62, 183, 40 or 243 for amd64, arm64, armhf or riscv64; mismatches are printed as `path: <machine name>`, and the scan fails if there are any. Call it after a pack on the unpacked snap and on each `idiot+*.comp` beside it. Verify: `snap/local/check-components` on the current amd64 snap still passes.
- [x] 1.2 Add `tests/unit/check-components-elf.sh`. It writes 20-byte ELF headers (e_type and e_machine set) into a temporary tree: a matching program, a wrong-machine one in `lib/idiot/libexec`, one under `usr/share/qemu`, and one in `lib/firmware`. `--elf <dir> riscv64` must fail naming only the libexec file and `x86-64`, and must pass once that file is removed. `make check` passes; commit `build(snap): check-components checks each binary's architecture`.

## 2. Cross-building the snap

- [x] 2.1 Rewrite `platforms` in long form: amd64 as before; arm64, armhf and riscv64 each `build-on: [amd64, <arch>]`, `build-for: [<arch>]`. Add the grammar build-packages (`on amd64 to arm64: [gcc-aarch64-linux-gnu]`, and the armhf and riscv64 ones) to `helpers`. Verify: `snapcraft pack --platform amd64` still builds, and check-components passes.
  - amd64 native pack (e2794ea): check-components passes, binaries all amd64; bare-host 826 passed, 0 failed.
- [x] 2.2 `helpers`, cross only (`CRAFT_ARCH_BUILD_ON` differs from `CRAFT_ARCH_BUILD_FOR`): `override-pull` installs the target, and `override-build` writes `build.target`, `target.<triple>.linker` and `CC_<triple>` into the `.cargo/config.toml` it already writes. Also build `idiot-helper` for the build machine into `native/idiot-helper`, with `prime: [-native]`. Verify: in an arm64 pack, the primed `lib/idiot/libexec/*` are aarch64 with core26's aarch64 loader (`patchelf --print-interpreter`), and nothing under `native/` is in the snap.
  - arm64 cross pack (7391fe5): idiot-store, idiot-helper and idiot-fetch are aarch64 with core26's aarch64 loader (after switching to patchelf-host: enable-patchelf gave them ld-linux-x86-64); no native/ in the snap.
- [x] 2.3 `pkg-index` runs `${CRAFT_STAGE}/native/idiot-helper` when it exists, else the staged helper. Verify: an arm64 pack's pkg component has `release.idx.xz` and `commands.idx.xz` with more than 1000 lines each, and its `source` says `arch=arm64`.
  - arm64 cross pack: the pkg component's source says arch=arm64 (ports), release.idx 74,484 lines, commands.idx 50,942.
- [ ] 2.4 Pack arm64, armhf and riscv64 on amd64 (`snapcraft pack --platform <arch>`). Each snap and its eight components pass check-components, including the ELF check.
  - First arm64 pack (7391fe5): every stage-package was fetched for amd64 (craft-parts 9.3 passes host_arch to fetch_stage_packages), 893 x86-64 files. Fixed by qualifying stage-packages with ${CRAFT_ARCH_BUILD_FOR} plus the ports archive (44e5fe0), listing leaked dependencies (1346e12), elf_dedupe in component-build (fbd7f06), and base-filter for what craft-parts' base filter misses on qualified names (99165ea, d56b442, e2794ea).
  - e2794ea/9d89b52: arm64, riscv64: every tool, every binary for the arch, helpers on core26's loader for the arch. armhf: the same, except vm lacks qemu-system-x86_64, -aarch64 and -riscv64: Ubuntu's QEMU 10.2 builds no 64-bit guests on 32-bit armhf (its qemu-system-x86 has only qemu-system-i386), so a native armhf build lacks them too; the bundled-tools spec promises them everywhere (needs the maintainer's decision, outside this change).
  - riscv64 needed libsodium-dev (9d89b52): libsodium-sys gives autoconf Rust's riscv64gc triple, unknown to its config.sub, natively too.
- [ ] 2.5 Compare the arm64 cross pack with a native arm64 build. Get the native one from `snapcraft remote-build --build-for arm64`, run by the maintainer since it uploads the source to Launchpad, or skip it if they decline. Without it, compare the arm64 file lists with the amd64 native pack's, with triplet paths normalised. Only expected differences remain: per-arch firmware and qemu binaries as the bundled-tools spec lists them.
- [ ] 2.6 Run the arm64 cross-built snap once on arm64. Boot an Ubuntu Core arm64 image with `idiot vm boot --arch arm64`, install the snap and the core component (`--dangerous` inside the VM), then run `idiot version`, `idiot auth list`, `idiot run sgdisk --version` and `idiot-helper`'s `pkg-vcmp` through `idiot pkg` (or `idiot inspect state --local`). Record the result in this task. `make check` passes; commit `build(snap): pack every architecture on amd64`.

## 3. Docs and finish

- [x] 3.1 CLAUDE.md Commands: `snapcraft pack --platform <arch>` on amd64 for another architecture, then check-components. README's build section: the same in one line. Commit `docs: packing another architecture on amd64`.
- [x] 3.2 `make check`, `make test` and `openspec validate --all` pass; a bare-host run on the amd64 pack (unchanged build path) passes; commit the tasks as done.
  - make check, make test (cargo and 348 unit) and openspec validate --all pass; bare-host on the amd64 pack 826/0.
