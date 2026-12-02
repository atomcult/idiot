# Proposal

## Why

idiot writes and signs models and validation sets, and boots devices in
VMs. Trying an assertion on such a device still means doing it by hand:
- `vm scp` the file over;
- `vm ssh` in, run `sudo snap ack`, then `snap remodel` or
  `snap validate --enforce`;
- for a remodel, follow a change that reboots the guest, perhaps more
  than once.

`vm install` already does this dance for snaps: copy in, `snap ack`,
start a change, and follow it through reboots. Remodels and validation
sets are the other half of what a device developer tests, and the
`inspect` spec already reads the result: "Two systems after a remodel"
in "Recovery systems".

## What Changes

- **`idiot vm ack [--name <vm>] <file>...`** copies assertion files into
  the VM and acks each one with `sudo snap ack`. It reports what each
  file held (type and key, from its headers).
- **`idiot vm remodel [--name <vm>] [--offline] [--timeout <s>]
  <file.model> [<file>.snap...]`** remodels the VM to a signed model:
  - It acks the file first (a `--chain` stream works).
  - Local snaps go to `snap remodel` as `--snap`, and their `.assert`
    files as `--assertion`. Local snaps imply `--offline`, as in snapd.
  - It runs `sudo snap remodel --no-wait` and follows the change through
    the guest's reboots, as `vm install` does.
  - It ends by printing the guest's new model (brand, model, revision)
    on stderr.
- **`idiot vm validate [--name <vm>] [--enforce | --monitor | --forget]
  [--refresh] <file | <account>/<name>[=<seq>]>`**:
  - A signed validation-set file is acked first, then named by its own
    `account-id`, `name` and `sequence`.
  - `--refresh` (with `--enforce`) installs or refreshes snaps to satisfy
    the set, and is followed as a change.
  - With no mode and no set, it lists the guest's validation sets on
    stdout (`snap validate`'s own table).
- All three refuse, before any ssh:
  - a file that isn't a signed assertion of the right type;
  - an unsigned JSON draft (the error names `idiot assertion sign`).
- All three log in as `vm install` does. That is the Launchpad user
  today, and the VM's system user once `vm-system-user` lands. That
  change is a soft prerequisite. Without it the commands work on a VM
  set up through console-conf. With it they work on any VM booted with
  `--user`, and only then can bare-host test them against a guest.
- `vm install`'s change-following loop moves into a shared function, so
  `install`, `remodel` and `validate --refresh` follow changes the same
  way. `vm install`'s behaviour doesn't change.

stdout changes only for `vm validate` with no set, which prints the
guest's validation sets. The eval file is unchanged. There are no new
runtime dependencies (ssh, scp and sudo in the guest, as for
`vm install`).

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `vm`: adds "Acknowledging assertions in a VM", "Remodelling a VM" and
  "Validation sets in a VM".

## Impact

- `cmd/vm`:
  - new `do_ack`, `do_remodel` and `do_validate`;
  - `_follow_change` is moved out of `do_install` (with `_await_guest`),
    and so is the copy step, as `_guest_copy`;
  - the group help lists `ack`, `remodel` and `validate`.
- `share/complete.sh`: the three subcommands and their options.
- `tests/bare-host.d/vm-assertions` (offline argument checks) and
  `tests/bare-host.d/vm-guest` (from `vm-system-user`: ack, validate and
  a remodel against a booted guest).
- README and `skills/using-idiot/`.
