# Tasks

## 1. help as the default goal

- [x] 1.1 Add `help` as the Makefile's first target. It prints each `name: … ## description` target, aligned, and the `## VAR:` variable lines (ARCH, BOOT, REMOTE, PREFIX). Give every existing target a `## ` description. Verify: plain `make` prints the list and doesn't touch `core.hooksPath`; `make hooks` still sets it.
- [x] 1.2 Add `tests/unit/make-targets.sh`. Every `.PHONY` target appears in `make help` with a description, and plain `make` runs `help` (the output starts with its heading). `make check` passes; commit `build(make): make help, the default goal`.

## 2. Snap targets

- [ ] 2.1 `snap`: `ARCH ?=` from `dpkg --print-architecture`; refuse an ARCH outside amd64/arm64/armhf/riscv64, naming them; empty `build/$(ARCH)/` of `*.snap`/`*.comp`; `snapcraft pack --platform $(ARCH) -o build/$(ARCH)`; then `snap/local/check-components`. `snaps`: `snap` for each architecture in turn. Verify: `make snap ARCH=sparc` fails naming the four without running snapcraft; `make snap` (amd64) and `make snap ARCH=arm64` pack and pass check-components.
- [ ] 2.2 `snap-clean`: `snapcraft clean $(SNAP_SCRIPT_PARTS) --platform $(ARCH)`. `make-targets.sh` checks that `SNAP_SCRIPT_PARTS` equals the parts in `snap/snapcraft.yaml` whose override-build, or the anchor it uses, calls a `snap/local/` script. Verify: the test passes, and fails when a name is dropped from the list; `make snap-clean ARCH=arm64` says `Cleaning parts:` with the ten parts.
- [ ] 2.3 `bare-host`: `tests/bare-host` with `--boot download --kvm` when `BOOT` is set, `--remote $(REMOTE)` when `REMOTE` is set, and `build/$(ARCH)/`'s snap and every component. Refuse when there's no snap, naming `make snap ARCH=$(ARCH)`. Verify: with no snap built for riscv64, `make bare-host ARCH=riscv64` refuses; `make bare-host` on the amd64 pack passes. `make check` passes; commit `build(make): snap, snaps, snap-clean and bare-host targets`.

## 3. Docs

- [x] 3.1 CLAUDE.md Commands: `make help` first; `make snap [ARCH=]`, `snaps`, `snap-clean`, `bare-host [BOOT=1] [REMOTE=]` instead of the raw snapcraft, check-components and bare-host lines (keep `tests/bare-host`'s own options for running a single check by hand).
- [x] 3.2 README Development, bare-host and Releasing: the same targets, release steps with `build/amd64/` paths (`snapcraft upload build/amd64/idiot_*_amd64.snap --component core=build/amd64/idiot+core.comp …`), and plain `make` described as listing the targets. `make check`, `make test` and `openspec validate --all` pass; commit `docs: the make targets for packing and testing the snap`.
