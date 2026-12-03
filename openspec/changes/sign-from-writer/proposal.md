# Proposal

## Why

Writing an assertion and signing it are two commands. After the sheet
writes `alice.json`, you type `idiot assertion sign alice.json` with the
name again. For a system-user, which is short-lived and nearly always
signed straight away, this is the normal path, so the extra step is
friction every time. Re-signing after `idiot assertion edit` is the same.

## What Changes

- **New sheet key.** The draft sheet gains `s`: "write and sign". Like
  `w`, it refuses while the draft has errors. The sheet only records the
  choice, as it does for a password. After it closes, the writer writes
  the JSON draft as `w` does, then signs it with the same flow as
  `idiot assertion sign`:
  - the key picker, with a key registered to `authority-id` first;
  - the store check of the key's account;
  - `snap sign`, which asks for the passphrase on the terminal;
  - the signature status.
- **New command-line options.** `idiot assertion new` and `idiot
  assertion edit` gain `--sign`, `-k <key>` and `--chain` / `--no-chain`
  for the same thing without the sheet. `-o -` with `--sign` is refused.
- **`--chain` for system-users.** A system-user is signed with `--chain`
  by default: auto-import and `idiot vm boot --user` both need its
  account and account-key. `--no-chain` turns it off. Other types are
  signed without `--chain` unless asked.
- **Re-signing.** From `idiot assertion edit`, signing replaces the
  signed file that sits beside the draft (`<name>.model` /
  `<name>.assert`), saying so, because re-signing is the point. From
  `idiot assertion new`, an existing signed file is still refused, as
  `idiot assertion sign` refuses it. `idiot assertion sign` gains
  `--force` for the same replacement.
- **If signing fails,** for example a wrong passphrase, `snap sign`
  failing, or no keys, the draft stays written. The command exits
  non-zero and names the retry command: `idiot assertion sign <file>`.
- **After a plain write,** the writer says how to sign: `Sign it with:
  idiot assertion sign <file>`. This replaces nothing. It is only a
  hint on stderr.
- **`s` is not offered for a confdb-control,** which the device signs.
  For a validation set or confdb schema, `s` signs, and the usual "Publish
  it with: idiot assertion push" line follows.

Nothing changes on stdout or in the eval file. `-o -` keeps stdout for
the unsigned draft, and is refused with `--sign`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `assertion-writing`: a new requirement, "Signing from the writer"
  (the `s` key, `--sign`/`-k`/`--chain`/`--no-chain`, the default chain
  for system-users, re-signing from edit, failure handling, and `assertion
  sign --force`), and a new scenario-level hint after a plain write.

## Impact

- `tools/idiot-helper/src/ui/draft.rs`:
  - the `s` key;
  - a `sign=1` line in the result file;
  - the footer and `?` key lists (not for a confdb-control).
- `cmd/assertion/new` and `cmd/assertion/edit`: options, help, and
  running `cmd/assertion/sign` after the write.
- `share/assertion.sh`: reading `sign=` from the result, and the hint
  after `as_write`.
- `cmd/assertion/sign`: `--force`.
- Completion: `-k` reuses `assertion sign`'s key completion, if it has
  one.
- The skill reference.
- No new dependencies. Signing still needs the host's `snap` and its
  keys, as `assertion sign` does today. Both commands are already host
  commands.
