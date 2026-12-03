# Tasks

## 1. Shorter `fetch` keys (no Model Service)

- [x] 1.1 `cmd/assertion/fetch`:
  - `account` with no ID uses the credential in use's cached account
    (`cached_account_id`), else one whoami request through idiot-store;
    with no credential it fails before any request;
  - `account-key <name>` resolves through `snap keys`
    (`keys_local`), with an unknown name failing before any request;
  - `model <brand>/<model>` resolves the brand word as design §6 says,
    with the store-name step reading `IDIOT_STORES_DIR/.brand.<id>` (no
    file means no match).

  Add `tests/unit/fetch-keys.sh`, with stub cache files and a stub
  `snap`, covering each form and the ambiguous and unknown failures by
  checking the key words fetch builds. Expose them through a `--dry-run`
  only if one already exists; otherwise test the resolver functions,
  sourced. Verify with `make test-sh`.
- [x] 1.2 Update the help and the skill reference rows. Run `make check`,
  then commit: `feat(assertion): fetch my account, keys by name, brands
  by name`.

## 2. The assertion cache and completion

- [x] 2.1 `share/assertcache.sh` with best-effort writers and readers
  (design §5). Recording:
  - `fetch` records the models and validation sets it fetched;
  - `assertion list validation-set` replaces an account's names.

  Unit-test the safe-ID checks and that a read-only cache changes no
  exit status.
- [x] 2.2 `share/complete.sh`, for `assertion fetch`:
  - `account-key`: local key names plus cached signing keys;
  - `model`: the brand forms with `/`, then the models after
    `<brand>/`;
  - `validation-set`: cached pairs.

  Add `tests/unit/complete.sh` cases for the four shell-completion
  scenarios, and check that no network is used (the run has none).
- [x] 2.3 Run `make check`, then commit: `feat(complete): assertion
  fetch completes from what idiot has seen`.

## 3. Model Service in idiot-store

- [x] 3.1 `tools/idiot-store`:
  - the store-details request (`brand-id`);
  - `gateway-exchange` (an in-memory login → token, a token file
    written atomically at 0600, and the expiry from `time-before`);
  - `gateway-login` (the card with `store_admin` only and a 1-day
    expiry, then the brand, the exchange, and the token; prints the
    brand);
  - `model-service models|signing-keys` (always `fields=`, exit codes
    2/3/4 as in design §4).

  Add unit tests with mocked HTTP responses, as the existing query
  tests do. Cover:
  - the exact request paths and `fields`;
  - parsing a 404 "Brand … not found" as 4;
  - a 401 as 2;
  - a token file at mode 0600;
  - no token in stdout or stderr.

  Verify with `cargo test -p idiot-store`.
- [x] 3.2 Run `make check`, then commit: `feat(store): Model Service login
  and lookups in idiot-store`.

## 4. `store models`, `store signing-keys`, and `auth add`

- [ ] 4.1 Add `cmd/store/models` and `cmd/store/signing-keys` (host
  commands):
  - token present and unexpired: look up directly;
  - otherwise, on a terminal, run `gateway-login` (saving the brand to
    `.brand.<store-id>`); without one, fail;
  - exit 2: remove the token, then log in once more;
  - exit 4: say there's no Model Service;
  - the global store fails;
  - output as `store members` (`--tsv`, `--cred`);
  - record the results in the assertion cache.

  Add `cmd/store/help` entries in its labelled blocks (In the active
  store). Add unit tests with a stub idiot-store for each branch.
- [ ] 4.2 `cmd/auth/add`: when the permissions include `store_admin`,
  have the login also run the exchange (a `login --gateway-token <file>`
  option on idiot-store, so it happens before the process ends), and
  warn on failure. `cmd/auth/remove` removes `.gateway.<account>` when
  no other saved credential shares the account. `doctor` checks the
  token file's mode. Add unit tests for the remove rule and the doctor
  check.
- [ ] 4.3 Update the skill reference (store models / signing-keys, and
  auth add's token). Run `make check` and `make test`, then commit:
  `feat(store): list a brand store's models and signing keys`.

## 5. Integration

- [ ] 5.1 Against IoT Device Inc., with Lauren running the login: `idiot
  store use` the store, then:
  - `idiot store models` asks for a login once, then lists the 14
    models;
  - a second run asks nothing;
  - `idiot store signing-keys` lists `serial-key`;
  - `idiot assertion fetch model <store-name>/nas` resolves the brand;
  - `fetch account-key serial-key` works;
  - Tab offers the models;
  - the token file is mode 0600.
- [ ] 5.2 Run `openspec validate --all`.
