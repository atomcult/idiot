# Proposal

## Why

A confdb-control assertion says which operators may use which confdb
views on one device, and how they may authenticate (`operator-key`,
`store`). Unlike every other assertion idiot writes, it is signed by the
**device's own key**, not by an account key. snapd's assembly is
`noAuthority`, and its primary key is `brand-id`, `model` and `serial`.

Nothing off the device can sign one. snapd makes it itself when asked
through its API (`POST /v2/confdb` with action `delegate` or
`undelegate`), then signs it with the device key and adds it to its own
database. Both `experimental.confdb` and
`experimental.remote-device-management` must be on, and the device must
have a serial.

So "writing a confdb-control" means two things: writing the delegations
as a draft that idiot can check, and having the device apply and sign
them. Today the second needs `snap debug api` by hand on the device.

## What Changes

- **`idiot assertion new confdb-control`** writes a draft:
  - `brand-id`, `model` and `serial`;
  - `groups`, each with `operators`, `views`
    (`<account>/<confdb-schema>/<view>`) and `authentications`.
  - With `--name <vm>`, the device and the current delegations come from
    the VM. `--delegate <operator>=<views>[:<auths>]` adds a group.
  - The default file name is `<serial>-control.json`.
- **`idiot assertion check`** checks a confdb-control draft against
  snapd's rules: account IDs, the view form and names, and the
  authentication methods.
- **`idiot assertion sign`** refuses a confdb-control draft and points at
  `vm control`.
- **`idiot vm control <vm>`** prints the VM's current delegations on
  stdout, or the draft with `--json`.
- **`idiot vm control <vm> <file.json>`** applies a draft:
  1. It compares the draft with the VM's delegations and shows what will
     be delegated and undelegated.
  2. It asks `[y/N]` (or takes `--yes`).
  3. It runs `snap debug api -X POST /v2/confdb` for each change on the
     VM, with sudo, so the device signs the new confdb-control.

  It refuses a draft for another device, a VM with no serial, and a VM
  without the two experimental features, naming the `snap set system …`
  that enables them. idiot never sets them itself.

`vm control` without a file prints data on stdout. Nothing changes in
the eval file. There are no new runtime dependencies on the host. On the
VM it needs snapd's `snap debug api`.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `assertion-writing`:
  - Adds "Confdb control drafts".
  - Modifies "Writing an assertion", adding the type and its default
    name. This is written on top of `confdb-schema-writer`'s version, so
    apply that change first.
- `vm`: adds "Confdb delegations on a VM".

## Impact

- `tools/idiot-helper/src/draft.rs`: the confdb-control type,
  `check_confdb_control`, and unit tests from snapd's
  `confdb_control_test.go` cases.
- `share/assertion.sh` and `cmd/assertion/new`: the headers, `--name`
  (the VM's serial and current control, over ssh), `--delegate`, and the
  default name.
- `cmd/assertion/sign`: the refusal.
- `cmd/vm`: `vm control` (print, `--json`, apply with the diff, the
  checks and the confirmation), and the help.
- `tests/bare-host.d/`:
  - offline checks: the draft from `--set` and `--delegate`, the check's
    refusals, and sign's refusal;
  - a booted-guest check of `vm control`, which needs a VM with a serial
    and the features on. It runs only with the guest fixtures from
    `vm-system-user`.
- `skills/using-idiot/references/commands.md` and the README.
- **Order:** after `confdb-schema-writer` (the shared requirement) and
  `vm-system-user` (logging in to the VM).
