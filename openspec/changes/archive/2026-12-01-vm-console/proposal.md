# Proposal

## Why

A VM booted with `--detach` writes its serial console to a log, so it can
be watched (`idiot vm logs --console -f`) but not typed into. On Ubuntu
Core, first boot's console-conf, a recovery prompt or a kernel's login
prompt needs typing. Today the only way in is to stop the VM and boot it
again in the foreground.

## What Changes

- **A detached VM's serial console becomes a socket QEMU listens on**
  (`console.sock` in the VM's directory), still logged to `serial.log` as
  now.
- **`idiot vm console [--name <n> | <n>]`** connects the terminal to it:
  - you type into the guest and see its output;
  - `Ctrl-]` detaches, leaving the VM running;
  - one connection at a time: a second is refused, saying the console is
    already attached.
- **Refusals:** a VM that isn't running; a VM booted in the foreground,
  whose console is on the terminal that booted it; and when there's no
  terminal.
- **Detached boots now print** `idiot vm console` alongside `vm logs
  --console -f` and `vm stop`.

stdout: the guest's console while attached. The eval file: unchanged.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `vm`:
  - "Detached VMs": the console is a socket, and its message names
    `vm console`;
  - new: "Attaching to a VM's console".

## Impact

- `cmd/vm`:
  - the detached chardev becomes
    `socket,id=con0,path=<dir>/console.sock,server=on,wait=off,logfile=<dir>/serial.log`;
  - a new `console` subcommand: VM choice as for `ssh`, `stty raw -echo`
    with a trap to restore the terminal, the relay, and the refusals.
- `tools/idiot-helper`: `console <socket>` relays stdin and stdout to the
  unix socket and stops at the first `0x1d` (`Ctrl-]`). It sits beside the
  qmp and swtpm socket code; no new dependencies.
- README, the using-idiot skill, and `tests/bare-host.d/vm-second` (a
  scripted attach to a blank-image VM's firmware console).
