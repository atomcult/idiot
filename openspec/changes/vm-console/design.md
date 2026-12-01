# Design

## Context

A detached boot uses `-chardev file,id=con0,path=serial.log` because QEMU's
`-daemonize` refuses stdio chardevs. The VM directory already holds unix
sockets (`qmp.sock`, swtpm's) under a short path; socket paths must stay
under 107 bytes, and they do.

idiot-helper has socket code (`sockets.rs`: qmp, swtpm-shutdown) with no
dependencies. QEMU 10.2 accepted
`-chardev socket,id=con0,path=…,server=on,wait=off,logfile=…` with
`-daemonize` in a quick check: the socket and the log were both created.

## Goals / Non-Goals

**Goals:** type into a detached VM's console and leave it again, without
disturbing the VM or its log.

**Non-Goals:**
- Attaching to a foreground VM: its console is already a terminal.
- The QEMU monitor over the console (detached VMs have none).
- Multiple simultaneous viewers: `vm logs --console -f` already watches.

## Decisions

**A socket chardev with a log.** The detached chardev becomes
`socket,id=con0,path=<dir>/console.sock,server=on,wait=off,logfile=<dir>/serial.log`.
- `wait=off`: the guest runs whether or not anyone is attached.
- `logfile`: `serial.log` keeps everything, so `vm logs --console` is
  unchanged.
- QEMU accepts one client at a time and refuses or queues a second
  connection, so `console` takes a lock (`console.lock`, created with
  `mkdir`, holding the pid, as pkg's lock does) and refuses clearly instead.

**The relay in idiot-helper.**
- `idiot-helper console <socket>` connects, then pumps stdin to the socket
  and the socket to stdout on two threads. It returns when it reads `0x1d`
  from stdin or the socket closes (the VM powered off).
- The terminal's raw mode is set in sh (`stty raw -echo`, saved with
  `stty -g` and restored in an EXIT/INT/TERM trap), so idiot-helper needs no
  termios code.
- `Ctrl-]` is the telnet convention, and nothing a guest's console needs
  uses it.
- Alternatives: `socat`, a host tool (in the network component), which
  would make the console depend on a component; and `screen` or `minicom`,
  which aren't installed on Core.

**Which VMs.** `console` picks the VM like `ssh` does, then refuses:
- no qemu pid: not running;
- no `console.sock`: booted in the foreground;
- the lock held by a live pid: already attached.

## Risks / Trade-offs

- [The terminal is left raw if idiot is killed with SIGKILL] → Unavoidable
  for any terminal program; `reset` fixes it, and the help says so.
- [VMs detached by an older idiot have no socket] → They're reported as
  "booted without a console socket: stop it and boot it again with
  --detach".
