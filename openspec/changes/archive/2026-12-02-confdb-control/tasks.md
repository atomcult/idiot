## 1. The draft and its check

- [x] 1.1 In `tools/idiot-helper/src/draft.rs`, add the confdb-control type:
  - primary keys `brand-id`, `model` and `serial`, and no `authority-id`;
  - `groups` as a list of maps of string lists;
  - `check_confdb_control` with snapd's rules: operator account-ID regex, the `account/confdb/view` form with each part validated, `operator-key` or `store`, and non-empty lists.

  Verify: `cargo test -p idiot-helper`, with cases taken from snapd's `confdb_control_test.go`.
- [x] 1.2 In `share/assertion.sh`, `cmd/assertion/new` and `cmd/assertion/sign`:
  - the type's headers via `--set`;
  - `--delegate <operator>=<view>[,<view>…][:<auth>[,…]]`;
  - the default name `<serial>-control.json`;
  - sign's refusal, pointing at `idiot vm control`.

  Verify: `idiot assertion new confdb-control --set brand-id=b --set model=m --set serial=s1 --delegate op=b/net/wifi --no-edit -o -` prints the draft; `assertion sign` on it fails with the pointer.
- [x] 1.3 Add offline bare-host checks to `tests/bare-host.d/assertion-writer` for 1.2 and two check refusals. Document the type in the README and `skills/using-idiot/references/commands.md`. Verify: bare-host in a `local:` container, or ask the user; grep the docs.
- [x] 1.4 Run `make check` until it passes, then commit: `feat(assertion): write and check confdb-control drafts`.

## 2. `vm control`

- [x] 2.1 In `cmd/vm`, add `vm control <vm> [--json]`. Over ssh it runs `snap known confdb-control`, then prints one line per operator, view and authentication, or the draft with `--json` (through `idiot-helper draft read`). Verify: by hand on a VM, or the guest check in 2.4.
- [x] 2.2 Add `vm control <vm> <file.json> [--yes]`:
  - check the device (`snap model --serial --assertion`) and the features (`snap get system experimental`), and that `snap debug api` exists;
  - compute the delegate and undelegate groups from the triples;
  - show them and confirm;
  - send each with `sudo snap debug api -X POST -H 'Content-Type: application/json' /v2/confdb` (delegations first);
  - re-read and report the new revision.

  Verify: `make check`, and the guest check in 2.4.
- [x] 2.3 Add `assertion new confdb-control --name <vm>`, filling the device and the current groups from 2.1's reads. Verify: on a VM with a delegation, the draft matches `vm control <vm> --json`.
- [x] 2.4 Add a booted-guest bare-host check, alongside `vm-system-user`'s guest checks: enable both features on the guest, delegate one view, list it, remove it, list again. It runs only when the guest fixture has a serial. Verify: bare-host with the guest fixtures, or ask the user.
- [x] 2.5 Document `vm control` in the README and the skill. Note that it needs a VM with a serial and the two experimental features, and that idiot doesn't enable them. Verify: grep.
- [x] 2.6 Run `make check` until it passes, then commit: `feat(vm): show and apply confdb delegations with vm control`.
