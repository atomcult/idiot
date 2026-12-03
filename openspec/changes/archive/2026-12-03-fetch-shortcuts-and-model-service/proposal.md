# Proposal

## Why

`idiot assertion fetch` makes you type what idiot could work out:
- your own account ID for `account`;
- a 64-character SHA3-384 for `account-key`, when the key has a name;
- a brand's 32-character account ID for `model`.

Tab offers nothing after the type.

A brand store's Model Service already knows its models and signing keys.
We checked the API against IoT Device Inc.: it listed 14 models and its
serial key. Getting in needs a login that has just been issued, exchanged
once for a token that lasts 24 hours.

## What Changes

### Shorter `fetch` keys
- **`fetch account` with no ID** fetches the account of the credential
  in use (`--cred`, else the active one). The ID comes from its cached
  account status, else one whoami request.
- **`fetch account-key <name>`** accepts a key name as well as a
  SHA3-384. The name is looked up in this machine's keys (`snap keys`),
  then in the Model Service signing keys idiot has listed for the active
  store's brand. An unknown name fails, naming both places.
- **`fetch model <brand>/<model>`** accepts, for the brand:
  - an account ID;
  - a saved credential's name (its cached account);
  - an account username a saved credential's cache holds;
  - a saved store's name, when idiot has looked up that store's brand.

  An ambiguous name fails, listing what it matched.

### Model Service lookups (new)
- **`idiot store models`** lists the active store's Model Service models
  (name, series). **`idiot store signing-keys`** lists its signing keys
  (name, SHA3-384).
  - Each takes `--tsv` and `--cred`.
  - They only ever ask the API for those fields. A model's `api-key` and
    who created it are never requested, printed or stored.
- **The token.** They need a Model Service token. When idiot has none
  for the account, or it has expired, they ask for a short login on the
  terminal (Ubuntu One email, password, one-time code, the same card as
  `idiot auth add`). That login has `store_admin` and lasts one day.
  - It is used straight away to read the store's brand account and get
    the 24-hour token, then thrown away.
  - Only the token is kept, beside the credentials (mode 0600, never
    printed).
  - Without a terminal they fail, saying to run them on one.
- **Store with no Model Service.** The command says so, and says nothing
  about the login.
- **`idiot auth add`** with `store_admin` among the permissions also gets
  the token while the login is fresh. If that fails, it warns and still
  saves the credential.

### Completion from what idiot has seen
Tab never makes a network request. A new assertion cache under
`IDIOT_CACHE_DIR/complete/` is filled by:
- `store models` and `store signing-keys`;
- `assertion fetch` (models, account-keys, validation sets);
- `assertion list validation-set`.

Tab offers:
- for `fetch account-key`, local key names and the cached signing-key
  names;
- for `fetch model`, the brand forms above with a trailing `/`, then
  the brand's cached model names;
- for `fetch validation-set`, cached `<account-id>/<name>`.

### Output
Nothing changes in the eval file. `store models` and `store
signing-keys` print their lists on stdout, as `store members` does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store`:
  - "Fetching an assertion from the store" changes for the `account`,
    `account-key` and `model` key forms.
  - New requirement "Model Service models and signing keys".
  - New requirement "The Model Service token".
- `auth`: new requirement "A Model Service token at login" (`auth add`
  with `store_admin`).
- `shell-completion`: new requirement "Assertion keys from the cache"
  (what is recorded, where, and what Tab offers for `fetch`).

## Impact

- `tools/idiot-store`: new subcommands:
  - `gateway-login`: the login card with `store_admin`, the exchange,
    the store's brand, and the token file;
  - `gateway-exchange`, used by `auth add`'s login before saving;
  - `model-service models|signing-keys`.

  They use the existing credential and HTTP code. The token is never in
  argv or stdout. Exit codes keep the 0/1/2/3 convention: 2 for an
  expired or refused token, 4 for no Model Service.
- `cmd/store/models` and `cmd/store/signing-keys` (new, host commands),
  `cmd/store/help` (labelled blocks), `cmd/auth/add`, and
  `cmd/assertion/fetch` (key forms, cache recording).
- `share/`: a small assertion-cache module next to `snapcache.sh`
  (best-effort writers), and `share/complete.sh` (fetch completion).
- Tests, the skill reference, and the help.
- No new runtime dependencies. The token file is new state in
  `IDIOT_AUTH_DIR`. `idiot clean` and `auth remove` need to know about
  it, and `doctor` checks its mode.
