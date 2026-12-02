# Proposal

## Why

`brand-id` and `authority-id` (models and system users), and a
validation set's `account-id`, default to the account behind the active
credential. To use another of your saved logins, you have to:
1. know that account's ID;
2. type it, in the sheet as free text or at a plain-mode prompt;
3. remember to pass `--cred` as well. Otherwise the store lookups still
   run as the active account, and that brand's private or brand-store
   snaps look missing.

idiot already knows every saved login. `idiot auth status` caches each
account ID, and every credential records its store and expiry. The writer
can offer them.

## What Changes

- **`idiot auth list --tsv`** prints one line per saved credential on
  stdout: name, account ID, store ID (empty for the global store, `*`
  for any store), and expiry (Unix time, or empty).
  - The account ID comes from the whoami cache.
  - `--fetch` asks the store for any missing ID, one credential at a
    time, skipping expired ones, and caches the answer.
  - Without `--tsv` the output is unchanged.
- **The draft sheet offers saved logins** for `brand-id`,
  `authority-id` and `account-id`:
  - Enter on one of these headers opens a menu of the saved logins,
    `<account id>  <credential>  <store>`, loaded in the background like
    the snaps menu. It also accepts a typed account ID.
  - Logins whose account isn't known yet are looked up while the menu is
    open. Expired ones are shown dim and can't be picked.
- **`authority-id` follows `brand-id`.** When `brand-id` changes and
  `authority-id` was equal to it and wasn't given separately,
  `authority-id` changes with it.
- **Picking another login switches the credential.** If the account
  picked for `brand-id` or `account-id` belongs to a saved credential
  other than the one in use, the writer uses that credential for its
  store lookups from then on, and says so.
  - Snaps already looked up are looked up again when writing, under the
    new credential.
  - If that credential is paired with a different store from the active
    one, the writer warns as `store` commands do.
- **Plain mode** offers the same choice. On a terminal with fzf, when
  there is more than one saved login, the `brand-id` and `account-id`
  prompts open a picker that accepts a typed ID. The default is still
  the active credential's account.

`idiot auth list --tsv` adds data on stdout, and nothing else changes on
stdout or in the eval file. There are no new runtime dependencies.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `auth`: "Credential storage" adds `auth list --tsv` and `--fetch`.
- `assertion-writing`:
  - "Defaults from the environment" adds the saved-login choice, the
    credential switch, and `authority-id` following `brand-id`.
  - "The draft sheet" lists the account headers among those with a
    menu.

## Impact

- `cmd/auth/list`: `--tsv` and `--fetch`, and the help.
- `share/creds.sh`: a helper that reads a credential's cached account
  ID, shared with `as_account_id` from `assertion-new-faster`.
- `share/assertion.sh`:
  - the sheet's `--accounts-cmd`;
  - handling a `cred=<name>` result line;
  - `authority-id` following `brand-id`;
  - the plain-mode picker.
- `tools/idiot-helper/src/ui/draft.rs`:
  - an `--accounts-cmd` loader and menu for the three headers;
  - a `cred=<name>` result line;
  - `authority-id` following `brand-id`;
  - unit tests.
- `tests/bare-host.d/`: `auth list --tsv` with a test credential in a
  temp `IDIOT_AUTH_DIR`, and writer runs with a cached account.
- `skills/using-idiot/references/commands.md` and the README: `auth list
  --tsv`, and the account menu.
- This change is written on top of `assertion-new-faster`'s deltas, so
  apply it after that change.
