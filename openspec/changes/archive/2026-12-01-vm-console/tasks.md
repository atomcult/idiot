# Tasks

## 1. idiot-helper

- [x] 1.1 `console <socket>`: connect, relay stdin→socket and socket→stdout on two threads, stop at `0x1d` from stdin or when the socket closes; exit 0 on detach, 1 when it can't connect; unit test the escape scan
- [x] 1.2 `make check`; commit `feat(helper): relay a terminal to a unix-socket console`

## 2. cmd/vm

- [x] 2.1 Detached boots: the socket chardev with `logfile`; the success message names `idiot vm console`
- [x] 2.2 `vm console [--name <n> | <n>]`: choose the VM like `ssh`; refuse not running / no socket (foreground, or detached by an older idiot) / already attached (a `console.lock` with a live pid) / no terminal; save the terminal with `stty -g`, `stty raw -echo`, restore in a trap; say `Ctrl-] to detach` first
- [x] 2.3 Help, `vm help`; `make check`; commit `feat(vm): vm console attaches to a detached VM`

## 3. Docs and tests

- [x] 3.1 README, the using-idiot skill (attach, Ctrl-] to leave)
- [x] 3.2 `tests/bare-host.d/vm-second`: a detached blank-image VM has `console.sock`; a scripted console session (under `script`, sending keys then `Ctrl-]`) returns 0 with the VM still running; a second attach while one is held is refused; a foreground VM is refused; the log grows meanwhile — not run here (needs the snap's vm and tpm components); the same steps were run by hand against the host qemu
- [x] 3.3 `make check`; commits `docs: …`, `test(bare-host): …`
