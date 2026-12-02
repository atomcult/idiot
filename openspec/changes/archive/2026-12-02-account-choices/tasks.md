## 1. `idiot auth list --tsv`

- [x] 1.1 In `share/creds.sh`, add a helper that prints a credential's cached account ID when the cache is usable: not expired, and the credential file is not newer than the cache. Make `as_account_id` (from `assertion-new-faster`) use it. Verify: `make check`; covered by the checks in 1.3.
- [x] 1.2 Add `--tsv` and `--fetch` to `cmd/auth/list`:
  - `--tsv` prints the four tab-separated fields per credential (name, account ID, store ID or empty or `*`, expiry or empty) on stdout and nothing on stderr.
  - `--fetch` asks the store for missing accounts of unexpired credentials, one at a time, caching each answer with private permissions; a rejected credential gets an empty ID.

  Update the help. Verify: with a temp `IDIOT_AUTH_DIR` and a hand-written whoami cache, `idiot auth list --tsv` prints the expected line and makes no network call.
- [x] 1.3 Add bare-host checks in `tests/bare-host.d/` (next to the existing auth list checks): `--tsv` output for a cached test credential, an expired one, and the any-store marker. `--fetch` is exercised only when the run has a real credential. Verify: bare-host in a `local:` container, or ask the user.
- [x] 1.4 Document `auth list --tsv [--fetch]` in `skills/using-idiot/references/commands.md` and the README. Verify: grep.
- [x] 1.5 Run `make check` until it passes, then commit: `feat(auth): list credentials for scripts with auth list --tsv`.

## 2. The account menu in the sheet

- [x] 2.1 In `tools/idiot-helper/src/ui/draft.rs`, add `--accounts-cmd`, a background loader like `--snaps-cmd`, and a menu for `brand-id`, `authority-id` and `account-id`:
  - rows `<account id>  <credential>  <store>`;
  - expired rows dim and unselectable;
  - a typed ID accepted.

  Update the module doc and the help overlay. Verify: `cargo test -p idiot-helper`, with unit tests that feed loader output and pick a row, type an ID, and try an expired row.
- [x] 2.2 Make `authority-id` follow `brand-id` when it was equal to it and isn't given or kept. Verify: unit tests for following, and for staying when given.
- [x] 2.3 Emit `cred=<name>` in the result when the picked account belongs to a credential other than the one in use (the shell passes the current credential's name, for example in `--choices/cred`), and show the switch in the message line. Verify: a unit test on `result()`.
- [x] 2.4 In `share/assertion.sh` `as_sheet`, pass `--accounts-cmd`. On a `cred=` result line:
  - set `cred`;
  - remove the prefetched `info.*` files;
  - mark every snap pending;
  - say which credential is now used;
  - call `warn_store_mismatch`.

  Verify: with a stub `idiot-store` (logging `--file`) in a copied tree and two test credentials, picking the second account makes the lookups at `w` use the second credential's file.
- [x] 2.5 Run `make check` until it passes, then commit: `feat(assertion): pick brand and account from saved logins`.

## 3. Plain mode

- [x] 3.1 In `as_account_headers` (and the validation set's `account-id`), on a terminal with fzf and more than one saved credential, offer `pick --print-query` over `auth list --tsv --fetch`, with the active account first and expired credentials left out. Apply the same switch as in 2.4 when another credential's account is picked. Verify: run by hand on a terminal with two test credentials (stub helper); the non-terminal path is unchanged, as the existing bare-host checks show.
- [x] 3.2 Update the skill's and the README's description of the account defaults. Verify: grep.
- [x] 3.3 Run `make check` until it passes, then commit: `feat(assertion): offer saved logins at the brand prompt`.
