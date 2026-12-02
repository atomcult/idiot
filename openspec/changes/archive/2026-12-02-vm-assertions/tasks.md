## 1. Shared guest steps and `vm ack`

- [x] 1.1 Move `do_install`'s copy step into `_guest_copy` and its change loop into `_follow_change <change>` in `cmd/vm`, and make `do_install` call them. Verify: `make check`, and `vm install` against a guest (`tests/bare-host.d/vm-guest` from `vm-system-user`, or ask the user) still installs a local and a store snap and follows a kernel reboot.
- [x] 1.2 Add `_assert_file <file> <type>` in `cmd/vm`:
  - It refuses a missing file, a JSON draft (naming `idiot assertion sign <file>`), and a file with no assertion of `<type>` (`any` for `vm ack`).
  - It sets the last such assertion's headers (`type`, `architecture`, `account-id`, `name`, `sequence`, `brand-id`, `model`, `revision`).

  Verify: the offline checks in 1.4.
- [x] 1.3 Add `do_ack`: parse `--name` and files, check each with `_assert_file`, then `_vm_target`, the sudo probe and `_guest_copy`. Ack in order, and say each assertion's type and key on stderr. Add `ack` to the vm help and `share/complete.sh`. Verify: `idiot vm ack --help`, and `vm ack` against a guest (1.4).
- [x] 1.4 Add `tests/bare-host.d/vm-assertions` with offline checks (no VM: they fail before any ssh): a draft, a missing file, and a non-assertion are each refused with their message. Add `vm ack` of the fixture's `user.assert`-style stream to `tests/bare-host.d/vm-guest`, checking `snap known` in the guest. List the new check in `tests/bare-host`'s header. Verify: bare-host in a `local:` container, or ask the user.
- [x] 1.5 Document `vm ack` in the README and `skills/using-idiot/`. Verify: grep.
- [x] 1.6 Run `make check` until it passes, then commit: `feat(vm): ack assertions in a running VM`.

## 2. `vm remodel`

- [x] 2.1 Add `do_remodel`:
  - parse `--name`, `--offline`, `--timeout`, the model and `.snap` files;
  - check the model with `_assert_file <f> model` and its architecture against the VM's recorded arch;
  - copy, ack, then run `sudo snap remodel --no-wait` with `--snap`/`--assertion`/`--offline`;
  - `_follow_change`, then say `snap model`'s brand-id, model and revision.

  Add it to the help and completion. Verify: `idiot vm remodel --help`, and the wrong-architecture check in 2.2.
- [x] 2.2 Add offline checks to `tests/bare-host.d/vm-assertions`: an arm64 model for an amd64 VM (a hand-made `vm.conf`, as `vm-snapshot` does) and a validation set given as a model are refused. Extend `tests/bare-host-user-fixture` to also sign `kiosk-2.model` (the same model, revision 2, adding `hello-world`). In `vm-guest`, remodel to it and check `snap model` and `snap list hello-world`. Verify: bare-host with `--boot-user`, or ask the user.
- [x] 2.3 Document `vm remodel` in the README and `skills/using-idiot/`. Point at `idiot inspect state --view systems --name <vm>` to see the recovery systems after it. Verify: grep.
- [x] 2.4 Run `make check` until it passes, then commit: `feat(vm): remodel a running VM`.

## 3. `vm validate`

- [x] 3.1 Check on a guest whether `snap validate --enforce <acct>/<name>=<seq>` works with only the acked set and no store access. Record the result in design.md's Risks, and in the help if it needs the store. Verify: the note (ask the user if no guest is available).
- [x] 3.2 Add `do_validate`:
  - parse `--name`, `--enforce`/`--monitor`/`--forget`, `--refresh`, and a file or `<account>/<name>[=<seq>]`;
  - refuse `--refresh` without `--enforce`, and a set without a mode;
  - for a file, `_assert_file <f> validation-set`, copy and ack, then name the set from its headers;
  - run `sudo snap validate`. With `--refresh`, it gives a change: run it with `--no-wait` (snapd's `snap validate` takes it) and follow it with `_follow_change`.
  - With no mode and no set, print `snap validate`'s table on stdout.

  Add it to the help and completion. Verify: `idiot vm validate --help`, and 3.3.
- [x] 3.3 Add offline checks to `tests/bare-host.d/vm-assertions` (`--refresh` without `--enforce`, a set without a mode). Extend the fixture to sign a validation set for the fixture's brand pinning `hello-world`. In `vm-guest`, enforce it with `--refresh`, check `snap validate`'s table on stdout, then `--forget` it. Verify: bare-host with `--boot-user`, or ask the user.
- [x] 3.4 Document `vm validate` in the README and `skills/using-idiot/`. Verify: grep.
- [x] 3.5 Run `make check` until it passes, then commit: `feat(vm): manage a running VM's validation sets`.
