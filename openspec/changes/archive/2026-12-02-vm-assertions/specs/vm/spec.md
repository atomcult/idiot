## ADDED Requirements

### Requirement: Acknowledging assertions in a VM
`idiot vm ack [--name <vm>] <file>...` SHALL copy each file into the
running VM and add it to the guest's assertion database with
`sudo snap ack`, in the order given. It SHALL then remove its copies. The
VM SHALL be chosen as for `idiot vm install`, and the command SHALL log in
as `vm install` does. For each file it SHALL say on stderr what was added:
each assertion's type and its identifying headers (for a model: brand-id
and model; for a validation set: account-id, name and sequence; for an
account-key: its public-key-sha3-384).

It SHALL refuse, before any ssh, a file that doesn't exist, holds no
signed assertion, or is an unsigned JSON draft. The error for a draft
SHALL name `idiot assertion sign`. When the guest's snapd refuses a file,
the command SHALL fail naming the file and showing snapd's error. Files
already added SHALL stay added. Like `vm install`, it SHALL need
passwordless sudo in the guest and SHALL say so when sudo asks for a
password. It SHALL print nothing on stdout.

#### Scenario: A chain
- **WHEN** the user runs `idiot vm ack kiosk-vs.assert`, a stream of an account, an account-key and a validation set
- **THEN** the guest's `snap known validation-set` lists it, and stderr names the three assertions

#### Scenario: A draft
- **WHEN** the user runs `idiot vm ack kiosk.json`
- **THEN** the command fails before any ssh, naming `idiot assertion sign kiosk.json`

### Requirement: Remodelling a VM
`idiot vm remodel [--name <vm>] [--offline] [--timeout <seconds>]
<file.model> [<file>.snap...]` SHALL remodel the running VM to the signed
model in `<file.model>`. It SHALL:
- refuse, before any ssh, a file that holds no signed model (an unsigned
  draft named as for `vm ack`), and a model whose `architecture` isn't
  the VM's;
- copy the file and any snaps (with the `.assert` beside each, when there
  is one) into the guest;
- ack the file;
- run `sudo snap remodel --no-wait`, with each snap as `--snap` and each
  `.assert` as `--assertion`, and `--offline` when given (snapd implies
  it when local snaps are given).

It SHALL follow the change as `vm install` does: through the guest's
reboots, waiting up to `--timeout` (default 300) for ssh each time. On
`Done`, it SHALL say on stderr the guest's model (brand-id, model and
revision, from `snap model`). When the change fails, it SHALL show the
change's tasks and exit non-zero. Whether a remodel is allowed (same
brand and model, a new serial, a store to reach) SHALL be left to snapd.
idiot SHALL report snapd's refusal and not decide it. It SHALL print
nothing on stdout.

#### Scenario: A new revision of the same model
- **WHEN** VM `a` runs `xyz/kiosk` revision 1 and the user runs `idiot vm remodel kiosk-2.model` for revision 2, which adds a snap
- **THEN** the change is followed to `Done`, stderr says the guest's model is `xyz/kiosk` revision 2, and the snap is installed in the guest

#### Scenario: A reboot during the remodel
- **WHEN** the new model changes the kernel's channel
- **THEN** the command says the guest is rebooting, waits for ssh, and follows the change until snapd finishes it

#### Scenario: Wrong architecture
- **WHEN** VM `a` is amd64 and `kiosk-arm64.model` says `architecture: arm64`
- **THEN** the command fails before any ssh, naming both architectures

### Requirement: Validation sets in a VM
`idiot vm validate [--name <vm>] [--enforce | --monitor | --forget]
[--refresh] [<file> | <account>/<name>[=<sequence>]]` SHALL manage the
running VM's validation sets with the guest's `snap validate`:
- Given a file, which SHALL hold a signed validation set (refused before
  any ssh otherwise, a draft named as for `vm ack`), it SHALL ack the
  file. It SHALL then name the set by the file's `account-id`, `name`
  and `sequence`.
- `--enforce`, `--monitor` and `--forget` SHALL be passed to
  `sudo snap validate` with the set.
- `--refresh` SHALL be allowed only with `--enforce`. snapd then installs
  or refreshes snaps to satisfy the set, and the command SHALL follow the
  change as `vm install` does.
- Without a mode, a set SHALL be an error.
- Without a mode or a set, it SHALL print the guest's `snap validate`
  table on stdout. This is the only time any of these commands writes to
  stdout.

When snapd refuses to enforce a set (snaps missing or at other
revisions), the command SHALL show snapd's message and name `--refresh`.

#### Scenario: Enforcing a local set
- **WHEN** the user runs `idiot vm validate --enforce kiosk-vs-3.assert` for `xyz/kiosk-vs` sequence 3, and the guest's snaps satisfy it
- **THEN** the set is acked, `snap validate` in the guest shows `xyz/kiosk-vs=3` enforced, and stdout is empty

#### Scenario: Enforcing with refresh
- **WHEN** the set pins `hello-world` at a revision the guest doesn't have, and the user adds `--refresh`
- **THEN** the change is followed to `Done` and the guest has that revision

#### Scenario: Listing
- **WHEN** the user runs `idiot vm validate | grep kiosk-vs`
- **THEN** grep sees the guest's validation-set table, and the messages are on stderr

#### Scenario: Refresh without enforce
- **WHEN** the user runs `idiot vm validate --monitor --refresh xyz/kiosk-vs`
- **THEN** the command fails before any ssh, saying `--refresh` goes with `--enforce`
