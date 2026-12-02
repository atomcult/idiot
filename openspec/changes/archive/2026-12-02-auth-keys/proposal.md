# Proposal

## Why

Signing a model or validation set needs a key that is both on this machine
and registered to the right account. The only way to see this today is
`snapcraft keys`, and the only way to register a key is `snapcraft
register-key`. `idiot auth` otherwise works without snapcraft.

`idiot assertion sign` already checks one key at a time, but when a key
isn't registered it can only say "run snapcraft register-key". The account
reply idiot-store already fetches (`/dev/api/account`) lists the account's
registered keys, and idiot-store throws that list away.

## What Changes

- New `idiot auth keys [--tsv | --json] [--cred <name>]`. It lists this
  machine's `snap keys` joined with the keys registered to the account. Each
  key gets one status:
  - `ready`: here and registered to this account, so it can sign;
  - `elsewhere`: registered to this account, but not on this machine;
  - `other-account`: here, but registered to another account (that account
    is named);
  - `unregistered`: here, but not registered anywhere.

  With no credential, it still lists the local keys, using anonymous
  account-key lookups (the same lookup `assertion sign` does today).
- New `idiot auth keys register <name> [--yes]`. It registers a local key to
  the account, so snapcraft is no longer needed:
  - It confirms first, because it changes the account.
  - It needs a credential with the store's `modify_account_key` permission.
  - When the active credential lacks it, it runs a one-off login limited to
    `modify_account_key` for one day. That credential lives in a private
    temporary file, is deleted afterwards, and is never saved.
  - The request comes from `snap export-key --account=<id> <name>` and goes
    straight to the store; idiot never prints or keeps it.
- `idiot assertion sign` uses the same key lookup. Its "not registered" and
  "no keys" messages now point at `idiot auth keys register <name>` instead
  of `snapcraft register-key`.
- `modify_account_key` is added to the permissions `idiot auth add` knows
  (`STORE_PERMISSIONS`). It is not ticked by default.
- idiot-store gains two subcommands:
  - `keys`: the account's id and its registered keys;
  - `register-key`: reads an account-key-request on stdin and posts it.

**stdout and the eval file:**
- `auth keys` writes the key table (or `--tsv`/`--json`) to stdout, as
  `store members` does. Messages and the confirmation prompt go to stderr.
- `auth keys register` writes nothing to stdout.
- Neither queues anything in the eval file.

**Dependencies:** no new runtime dependency.
- `snap` is already needed by `assertion sign`. Both subcommands are host
  commands, because they run the host's `snap keys` and `snap export-key`.
- idiot-store already has the HTTP client and the login card.
- The snap stages nothing new.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `auth`: adds the requirements for listing account keys and registering a
  key, and `modify_account_key` as a known permission.
- `assertion-writing`: "Signing an assertion" points at `idiot auth keys
  register` and shares its key lookup.

## Impact

- New: `cmd/auth/keys`, `share/keys.sh` (local keys, the anonymous
  account-key lookup, and the join).
- Changed:
  - `cmd/auth/help` and `cmd/assertion/sign` (moves its `_keys` and
    `_key_account` into `share/keys.sh`);
  - `share/creds.sh` (`STORE_PERMISSIONS`);
  - `tools/idiot-store`: `main.rs`, `store/query.rs` (account keys,
    register), `cmd/` and fixtures.
- Docs: README, `skills/using-idiot` (SKILL.md and
  `references/commands.md`), and the help text.
- Tests: idiot-store fixture tests, and bare-host checks for help and for
  the no-credential path.
