# Design

## Context

`cmd/vm`'s `do_install` already holds every piece these commands need:
- `_vm_target` picks the VM and the login user;
- a passwordless-sudo probe;
- `_guest mktemp -d` and `vm_scp` to copy the files in, removed by
  `_install_cleanup` on exit;
- `sudo snap ack`;
- a `--no-wait` change, followed by `snap watch`. A lost connection
  (255) means a reboot, and `_await_guest` waits for ssh.

In snapd (`~/work/snapd`, `cmd/snapd/cli`):
- `snap remodel` takes `--snap`, `--assertion` and `--offline`, and local
  files imply `--offline`.
- `snap validate` takes `--monitor`, `--enforce`, `--forget` and
  `--refresh`.
- When enforcing, `validationSetAssertionForEnforce` looks in the
  device's database first, then in the store. So a set acked from a file
  can be enforced. Whether that works with no store at all is to be
  checked (task 3.1).

## Goals / Non-Goals

**Goals:**
- One way to copy in, ack and follow a change, shared by `install`,
  `remodel` and `validate --refresh`.
- Catch on the host the mistakes it can see: unsigned drafts, the wrong
  type, the wrong architecture.

**Non-Goals:**
- Deciding whether a remodel is allowed, which needs snapd's own rules
  (brand or model changes, serials, stores).
- Downloading snaps on the host for a remodel (`vm install`'s store
  path). The guest's snapd fetches what the new model needs. Local
  `.snap` files cover the offline case.
- Remodelling a stopped VM's image.

## Decisions

**Move `do_install`'s steps out, don't copy them.** `_guest_copy <files>`
(mktemp, scp, and the cleanup trap) and `_follow_change <change>` (the
watch, reboot and status loop, with `_await_guest`) become functions
above `do_install`, which calls them. `vm install`'s scenarios are its
regression test.

**Check the file's type on the host.** The headers before the first blank
line give `type`, plus `architecture` for a model and `account-id`,
`name` and `sequence` for a validation set. A stream's last assertion of
the wanted type is the one meant, as `--chain` puts it last. Signatures
aren't checked on the host. The guest's `snap ack` checks them, and its
error is shown. A JSON draft starts with `{`, which is how it is told
apart.

**Subcommands of `vm`, not of `assertion`.** They act on a VM and choose
it as every `vm` subcommand does. `assertion` acts on files and the
store. That keeps the command-layout rule of one group per subject.

## Risks / Trade-offs

- [Enforcing an acked set may still contact the store] → Not checked yet
  (task 3.1 needs a booted guest, which `tests/bare-host.d/vm-guest`
  provides with `--boot-user`; no guest was available when this was
  applied). From snapd's source, `validationSetAssertionForEnforce` uses
  the device's database first, so an acked set should enforce offline;
  `--refresh` fetches snaps and needs the store. The help says the file
  is acked first and doesn't promise offline enforcement.
- [A remodel that needs a new serial hangs waiting on the store] → the
  change is followed with the same `--timeout`. The follower shows
  snapd's tasks when the change ends in `Error`. A change still
  `Doing` when the time runs out ends with the `snap change <id>` hint,
  as `vm install` does.
- [Bare-host can't remodel without a second signed model] → the
  `vm-system-user` fixture script also signs a revision 2 of the same
  model, adding one snap.
