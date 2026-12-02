## 1. idiot-store: account keys and registration

- [x] 1.1 Parse `account_id` and `account_keys` (`name`, `public-key-sha3-384`, optional `since`) from the `/dev/api/account` reply in `store/query.rs`, with a fixture reply shaped like snapcraft's test data
- [x] 1.2 Add `idiot-store keys`: print `account <id>`, then `key <sha3-384> <name> <since|->` lines; exit 2 on a rejected credential, 3 on a store error
- [x] 1.3 Add `idiot-store register-key`: read an `account-key-request` on stdin (refusing anything else), POST `{"account_key_request": …}` to `{DASHBOARD}/dev/api/account/account-key`, print `registered` or `refused <reason>`; never echo the request
- [x] 1.4 Fixture tests: the keys parse (with and without `since`), the register request body, a refused reply, and non-request stdin
- [x] 1.5 Commit: `feat(store): account keys and key registration in idiot-store`

## 2. The shared key lookup

- [x] 2.1 Add `share/keys.sh`: `keys_local` (from sign's `_keys`), `keys_account` (from `_key_account`, returning 4 for not registered), and `keys_table` (the join into `ready`/`elsewhere`/`other-account`/`unregistered`/`unknown` rows)
- [x] 2.2 Switch `cmd/assertion/sign` to `share/keys.sh`; point the "not registered" and "no keys" messages at `idiot auth keys register <name>`
- [x] 2.3 Commit: `refactor(assertion): share the key lookup in share/keys.sh`

## 3. `idiot auth keys`

- [x] 3.1 Add `cmd/auth/keys` (`# idiot: host`): list with `--tsv`, `--json` and `--cred <name>`; aligned and coloured columns by default; the no-credential path with its stderr note; a rejected credential reported as `auth status` does
- [x] 3.2 Add `register <name> [--yes]`: refuse unknown keys and no terminal without `--yes`; report already-`ready` keys; one confirmation before anything; use the credential when `idiot-store permissions` lists `modify_account_key`
- [x] 3.3 Otherwise do a one-off login: a 0700 `mktemp -d` with an EXIT/INT/TERM/HUP trap removing it (`"${dir:?}"`), then `idiot-store login --permissions modify_account_key --expires 1d`, so nothing reaches `IDIOT_AUTH_DIR`
- [x] 3.4 Pipe `snap export-key --account=<id> <name>` straight into `idiot-store register-key` and report the result on stderr
- [x] 3.5 Add `modify_account_key	Register account keys` to `STORE_PERMISSIONS` (not in `DEFAULT_PERMISSIONS`), and `keys` to `cmd/auth/help` and doctor's command list if it lists them
- [x] 3.6 Commit: `feat(auth): list and register signing keys`

## 4. Docs and tests

- [x] 4.1 README: a short `idiot auth keys` example near the assertion signing section
- [x] 4.2 skills/using-idiot:
  - SKILL.md: a Tasks row; and in the Rules, `auth keys register` asks for a login, so leave it to the user;
  - references/commands.md: both subcommands and their flags.
- [x] 4.3 bare-host: `auth keys --help`, and `auth keys` without a credential and with no keys (lists nothing, exits zero); `auth keys register` without a terminal and `--yes` refuses
- [x] 4.4 Run `make check` and `openspec validate auth-keys`
- [x] 4.5 Commit: `docs(auth): document auth keys` and `test(bare-host): auth keys`

## 5. Before archiving

- [x] 5.1 (Archived before assertion-store: nothing to rebase.) If `assertion-store` was archived first, rebase this delta's MODIFIED "Signing an assertion" on the main spec (keep its `idiot assertion push` suggestion) before `openspec archive`
