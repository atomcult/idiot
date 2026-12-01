# Tasks

## 1. cmd/vm

- [ ] 1.1 `--memory <n[M|G]>` and `--cpus <n>` for `boot` and the bare form; help and usage line
- [ ] 1.2 Checks before qemu: memory 256 MB to `MemTotal` (`/proc/meminfo`), CPUs 1 to `nproc`, each failure naming the limit
- [ ] 1.3 `vm.conf` keys `memory` (MB) and `cpus`, recorded when given, read otherwise; defaults 2048 and `nproc`; the qemu command line uses them
- [ ] 1.4 `vm list`: MEMORY and CPUS columns
- [ ] 1.5 `make check`; commit `feat(vm): --memory and --cpus, remembered per VM`

## 2. Docs and tests

- [ ] 2.1 README and the using-idiot skill
- [ ] 2.2 `tests/bare-host.d/vm-second`: a VM booted with `--memory 512M --cpus 1` runs with them (qemu's command line), `vm list` shows them, a later boot without them keeps them; `--memory 99999G` and `--cpus 999` refused before qemu
- [ ] 2.3 `make check`; commit `docs: vm --memory and --cpus` and `test(bare-host): vm --memory and --cpus`
