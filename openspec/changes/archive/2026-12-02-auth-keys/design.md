# Design

## Context

- `cmd/assertion/sign` reads `snap keys` (`_keys`). For each key it asks
  the store for the key's account-key assertion anonymously, through
  `idiot-store assertion account-key public-key-sha3-384=<sha>`
  (`_key_account`; exit 4 means not registered).
- `idiot-store account` fetches `{DASHBOARD}/dev/api/account` with the
  credential, but `parse_account` keeps only `stores` and `snaps["16"]`.
  The same reply has `account_id` and `account_keys` (each with `name` and
  `public-key-sha3-384`; snapcraft's `keys` command reads them).
- snapcraft registers a key by:
  1. logging in with a one-day credential limited to `modify_account_key`;
  2. running `snap export-key --account=<account_id> <name>`;
  3. posting `{"account_key_request": <that text>}` to
     `{DASHBOARD}/dev/api/account/account-key`.
- `modify_account_key` is not in `STORE_PERMISSIONS`, and not in idiot's
  default permissions.

## Goals / Non-Goals

**Goals:**
- One key lookup, shared by `auth keys` and `assertion sign`.
- Registration without snapcraft, with the login and the request never
  saved or printed.

**Non-Goals:**
- Creating keys (`snap create-key` stays snap's; idiot only names it).
- Removing or revoking keys: the store has no API for it that snapcraft
  uses.
- Signing builds (`snapcraft sign-build`).

## Decisions

### idiot-store gets `keys` and `register-key`, and `account` stays as it is

- **`idiot-store keys [--cred-file]`** prints `account <account_id>`, then
  one `key <sha3-384> <name> <since|->` line per entry of `account_keys`.
  It reuses the account request in `store/query.rs`.
- **`idiot-store register-key`:**
  - reads the account-key request on stdin and checks that it starts with
    `type: account-key-request`;
  - posts it, and prints `registered`, or `refused <reason>` with the
    store's error message;
  - exits 0, 2 (auth) or 3 (store), as the other subcommands do.

Rejected alternatives:
- Adding `key` lines to `account`'s output would put a new line type in
  front of every existing reader (`store list --account`) for no gain.
- Doing the POST in sh needs curl, which Ubuntu Core lacks, and would put
  the credential in argv.

### The join happens in sh: `share/keys.sh`

- **`keys_local`** is `snap keys` turned into name and SHA3-384 lines
  (moved from `sign`).
- **`keys_account <sha>`** is the anonymous account-key lookup (moved from
  `sign`'s `_key_account`). It sets the account and since, and returns 4
  when the key isn't registered.
- **`keys_table`** joins the local keys with `idiot-store keys` with awk:
  - a local fingerprint in the account's list is `ready`;
  - an account fingerprint not here is `elsewhere`;
  - a local key not in the account's list falls back to `keys_account`,
    giving `other-account`, `unregistered`, or `unknown` when the store
    can't be asked.

  With no credential, every local key takes the anonymous path.

The output modes:
- `--tsv`: tab-separated lines.
- `--json`: plain `printf`. Key names (snap allows letters, digits and `-`)
  and fingerprints (base64url) need no escaping beyond `"` and `\`, which
  are escaped anyway.
- The default: aligned columns as in `store members`, with the status
  coloured on a terminal (`stdout_colors`).

`sign` keeps its own flow and picker, but calls these functions, so a key
is judged the same way in both commands.

### Registration logs in only for itself

`idiot-store permissions` checks the active credential offline. When it
has `modify_account_key`, that credential is used. Otherwise:

1. A private `mktemp -d` directory is made (0700), with an EXIT, INT, TERM
   and HUP trap that removes it (`rm -rf "${dir:?}"`).
2. `idiot-store login` runs with `--permissions modify_account_key
   --expires 1d --output "${dir}/cred"`, the card's title naming the
   purpose, and `--choices` offering only that permission.
   - The card and the plain prompts are the ones `auth add` uses, so
     `IDIOT_UI=plain` and the small-terminal fallbacks behave the same.
   - The login is the user's: agents are told to leave it to them.
3. `idiot-store keys` with that file gives the `account_id`.
4. `snap export-key --account=<id> <name> | idiot-store register-key`
   runs with `UBUNTU_STORE_AUTH` pointing at the temporary file.
   - The request is a public-key assertion, not a secret. It is still
     never written to disk or shown, so a transcript never carries it.
   - The passphrase prompt is `snap`'s (gpg-agent) on the terminal.

The temporary credential never touches `IDIOT_AUTH_DIR`, so `auth list`,
the expiry records and the whoami cache don't see it.

Rejected alternatives:
- Asking the user to `auth add` a credential with `modify_account_key`
  first. That leaves a broad, long-lived credential lying around for a
  one-off act; snapcraft's one-day login is the better precedent.
- Adding `modify_account_key` to the default permissions: it would widen
  every new credential.

### Confirmation

The question is asked once, before any login or request, so a "no" costs
nothing. It goes on stderr and reads `/dev/tty`, as `store remove` does,
and reads:
- with a usable credential: `Register brand-key (<fingerprint>) to account
  <account_id>? [y/N]`;
- with a one-off login: `… to the account you log in with next? [y/N]`,
  because the account isn't known until the login.

## Risks / Trade-offs

- [Risk] The account reply's `account_keys` entries may carry more fields
  than snapcraft uses, or omit `since`. → Only `name` and
  `public-key-sha3-384` are required; `since` shows as `-` when missing.
  The fixture follows snapcraft's test replies; checking it against a real
  reply needs the user's credential, so ask first.
- [Risk] The store may reject `modify_account_key` in an ACL request for
  some accounts. → The refusal is reported with the store's message; the
  fixture tests cover the refused path.
- [Risk] A second login prompt surprises users mid-flow. → The command says
  before the login why it needs one and that nothing is saved.
- [Trade-off] Anonymous account-key lookups cost one request per local key.
  That is fine for the few keys a machine has, and it already happens in
  `sign`'s picker.

## Open Questions

Checked live on 2026-12-02 with the user's credential: `idiot-store
keys` read both of the account's registered keys (name and since) from
the real `/dev/api/account` reply, and `idiot auth keys` showed them as
`ready`, with a third local key as `other-account`. Registration was not
tried live (it needs the user's login and key passphrase).

- Does the store echo the new account-key assertion in the register reply?
  If it does, `register-key` could check that the reply's fingerprint
  matches before saying "registered". If not, `auth keys` afterwards shows
  the result.
