# Design

## Context

The Model Service API was checked on 2026-12-03 against IoT Device Inc.
(store `IoTh4moam7vahMab9coo`, brand
`SgO2EXiK2bwgtciB1mNjMYM6zcljwXZt`).

**Endpoints:**
- `GET https://api.charmhub.io/v1/brand/<brand-account-id>/model?fields=name,series`
  lists the models.
- `.../signing_key?fields=name,sha3-384` lists the signing keys. They
  are ordinary account-keys of the brand: `serial-key` can be fetched
  anonymously.
- The path takes the brand's account ID. A store ID gives a 404.

**Finding the brand:** `GET https://dashboard.snapcraft.io/api/v2/stores/<store-id>`
returns `store.brand-id`. It needs a login with `store_admin`.

**The token:**
- It comes from `POST https://api.charmhub.io/v1/tokens/dashboard/exchange`,
  with body `{}` and the usual `Macaroon root=…, discharge=…` header. The
  response's `macaroon` is the token, sent back as `Authorization:
  Macaroon <token>`.
- The exchange takes only a freshly issued login: a saved one gets
  "Exchange window expired".
- Each login can be exchanged only once: "already exchanged".
- The token had a `time-before` caveat 24 hours after the exchange.
- The USSO exchange rejects Snap Store logins.

**What idiot-store has:** login (the card), credential encoding and the
auth header, `expiries()` for caveat times, and a blocking reqwest
client.

**Completion:** Tab reads only caches. `share/snapcache.sh` is the
pattern: best-effort writers, nothing said, never die.

## Goals / Non-Goals

**Goals:**
- No new network request on Tab, and none in `fetch` beyond what it
  makes today (except `account` with no cached account, which makes
  one).
- The token handled like a credential.

**Non-Goals:**
- Saving the short login as a credential, or renewing the token without
  a login (there is no refresh).
- Listing models for the global store or for brands without a Model
  Service.
- Model *assertions*: the Model Service has registrations, and
  `fetch model` still fetches the assertion.

## Decisions

### 1. A one-shot login inside idiot-store

New `idiot-store gateway-login --store <id> --token <file> [--cred
<file>]`. In one process, it:
1. shows the login card, asking for `store_admin` only and expiring in
   one day, with the email from `--cred`'s whoami cache as the default;
2. reads the store's `brand-id`;
3. exchanges the login;
4. writes the token atomically with mode 0600, and its expiry from the
   `time-before` caveat;
5. prints the brand ID on stdout.

It hands the account and brand back as `account=` and `brand=` lines in
its `--result` file, never on stdout: the card and the prompts write
terminal queries there (seen on 2026-12-03 as a cursor-position query
caught in the account ID). The caller sends the login's stdout to the
terminal, as `auth add` does.

The login lives only in memory. Keeping all of this in one process means
nothing secret crosses a process boundary, and the exchange happens
within its window.

`auth add` uses the same exchange (`gateway-exchange`) on the login it
has just made, before saving it. That covers the case where the
credential is saved with `store_admin`.

**Rejected:** saving the short login as a hidden credential. It would
show up in `auth` and `doctor` edge cases, and it can't be exchanged
again anyway.

### 2. Token storage

The token goes in `IDIOT_AUTH_DIR/.gateway.<account-id>`, with
`.gateway.<account-id>.expires` holding Unix time. It is per account,
not per credential, because the login is the account's. The file holds
only the token. A token is treated as expired 5 minutes early.
`auth remove` deletes it when no other saved credential shares the
account. `doctor` checks the mode, and `clean` leaves it alone, because
it is state, not cache.

With no credential in use to say whose token to use, the one unexpired
token is used when there is exactly one.

### 3. Brand per store

`brand-id` is stored as `IDIOT_STORES_DIR/.brand.<store-id>`, so
`fetch model <store-name>/…` can resolve it without a request.
`gateway-login` prints it. `store models` reuses the cached value when
the token is still good.

### 4. Lookups

`idiot-store model-service <models|signing-keys> --brand <id> --token
<file>` prints TSV and always sends `fields=`.

Exit codes:
- 2: the token was refused. sh then removes it and logs in again once.
- 4: no Model Service (404 "Brand … not found").
- 3: any other store error.

`cmd/store/models` and `cmd/store/signing-keys` are host commands. They
sort the output, format it as `store members` does, and record the
results in the completion cache.

### 5. The assertion cache

`share/assertcache.sh` writes:
- `complete/brand/<brand-id>/models`;
- `complete/brand/<brand-id>/signing-keys` (`name<TAB>sha3`);
- `complete/account/<account-id>/validation-sets`.

IDs are checked as safe path segments. The writers never fail. `fetch`
adds what it fetched: a model's brand and name, and a validation set's
account and name. The `assertion list validation-set` TSV replaces an
account's names.

Completion offers `<name>/<model>` pairs, not bare `<name>/` forms
(except for a brand with nothing cached). The shell integrations add a
space after a completed word, so a `<name>/` that then needs the model
typed would be awkward.

### 6. Resolving the brand for `fetch model`

The brand word is resolved in this order:
1. 32 alphanumeric characters: an account ID;
2. a saved credential's name, through its cached account;
3. a cached username, matched across saved credentials;
4. a saved store's name, through `.brand.<store-id>`.

More than one different account across steps 2–4 fails, listing them.
None of this makes a network request.

### 7. Key names

`snap keys` first, then the active store's brand's cached signing keys.
`fetch account-key <name>` with a name found in neither place fails
before any request.

## Risks / Trade-offs

- **The Model Service API is published in charmhub's docs but called
  unsupported in the Dedicated Snap Store docs.** idiot touches only two
  read endpoints. A change shows up as a clear store error, and
  `fetch` itself doesn't depend on it.
- **A login a day is a chore.** Only `store models` and `store
  signing-keys` ask for it, and Tab keeps working from the cache in
  between.
- **The token is a bearer secret for 24 hours.** It gets the same
  handling as credentials (0600, never printed or in argv), and its
  scope is what that login could do.
- **A username can belong to several cached accounts.** That fails
  listing them, rather than guessing.
