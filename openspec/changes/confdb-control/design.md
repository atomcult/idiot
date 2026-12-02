## Context

The snapd source (`~/work/snapd`) defines confdb-control as follows:
- **Assertion:** `asserts/confdb.go` defines `ConfdbControlType` with
  primary key `brand-id`, `model`, `serial`, assembled `noAuthority`,
  and signed by the device key found through the serial assertion.
- **API:** `daemon/api_confdb.go` `handleConfdbControlAction` reads
  `{"action": "delegate"|"undelegate", "operator-id", "views",
  "authentications"}`, then applies it to the current control.
  `DeviceManager.SignConfdbControl` signs the next revision, which is
  added to the assertion database. It fails without a serial or a device
  key, and when either the `confdb` or the `remote-device-management`
  feature is off.
- **Validation:** `confdb/confdb_control.go`:
  - operator IDs match `^(?:[a-z0-9A-Z]{32}|[-a-z0-9]{2,28})$`;
  - views are `account/confdb/view`, each part validated;
  - authentications are `operator-key` or `store`.

There is no `snap` subcommand for delegation. `snap debug api` takes a
method, headers and a body on stdin.

## Goals / Non-Goals

**Goals:**
- Describe a device's delegations as a draft, checked before anything
  runs.
- Apply the draft to a test VM, letting the device sign.

**Non-Goals:**
- Signing a confdb-control anywhere but on the device.
- Applying a draft to a real device. `vm control` is for idiot's VMs. A
  device in the field gets its control through the operator's own
  device-management flow.
- Turning the experimental features on for the user.

## Decisions

**The draft is groups, and applying it is a diff.**
The API works one operator at a time. A draft says what the end state
should be, so `vm control` computes the difference:
1. It reads the VM's current control, with `snap known confdb-control`
   on the VM over ssh, through the existing `vm_ssh` path.
2. It flattens both sides into `(operator, view, authentication)`
   triples.
3. It groups the triples to add by operator and authentication set, and
   sends one `delegate` per group, then one `undelegate` per group of
   triples to remove.

Sending the whole draft as one action is the alternative, but the API
has no "replace", so it would leave old delegations in place.

**Undelegate after delegate.** If the command stops partway, an operator
keeps access a moment longer rather than losing access it should keep.
`vm control` re-reads the control at the end and reports the resulting
revision.

**Checks before changing anything.** On the VM, `snap model --serial
--assertion` gives `brand-id`, `model` and `serial`, and `snap get
system experimental` gives the features. A mismatch or a missing feature
fails, naming exactly what to run. No change is sent until every check
passes.

**`assertion new --name <vm>`** reads the same two things to fill the
draft, so the usual flow is: start from the VM, edit, then
`vm control <vm> <file>`.

**Login.** `vm control` uses the ssh login that `vm-system-user`
establishes, falling back to the Launchpad user, as the other ssh-based
`vm` commands do.

## Risks / Trade-offs

- **A VM with no serial.** Dangerous models from a brand without a
  serial vault never get one, and then snapd can't sign.
  → It is refused up front, saying the VM needs a serial (Canonical's
  models and brands with a serial vault have one).
- **snapd's API is experimental and may change.**
  → `vm control` names the snapd endpoint it uses in its help and
  messages. The bare-host guest check catches drift.
- **`snap debug api` on old snapd.**
  → It is checked on first use, with a message naming the snapd version
  needed if it is missing.
