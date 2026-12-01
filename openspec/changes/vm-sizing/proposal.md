# Proposal

## Why

Every VM boots with 2 GB of memory and all of the host's CPUs (`-m 2048
-smp $(nproc)`). There's no way to give a guest more memory, or several
side-by-side VMs fewer CPUs each.

## What Changes

- **`idiot vm boot --memory <size>`**:
  - a number with an optional `M` or `G`; no suffix means megabytes;
  - at least 256 MB, and refused when more than the host has in total;
  - default 2 GB, as now.
- **`idiot vm boot --cpus <n>`:** from 1 to the host's CPU count; default
  all of them, as now.
- **Both are recorded in the VM's settings, like its forwards,** and used
  again by later boots of that VM. Giving them again changes them.
- **`idiot vm list`** gains MEMORY and CPUS columns.

stdout: `vm list`'s columns. The eval file: unchanged.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `vm`: new requirement "VM size"; "Listing VMs" gains the two columns.

## Impact

- `cmd/vm`: option parsing, checks against `/proc/meminfo` and `nproc`,
  `vm.conf` keys `memory` and `cpus`, the qemu command line, `vm list`.
- README and the using-idiot skill; `tests/bare-host.d/vm-second` (sizes on
  the blank-image VMs).
