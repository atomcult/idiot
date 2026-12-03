## ADDED Requirements

### Requirement: Assertion keys from the cache
Commands that see assertion keys SHALL record them for completion, under
`IDIOT_CACHE_DIR/complete/`:
- per brand account: model names, and signing-key names with their
  SHA3-384, from `idiot store models`, `idiot store signing-keys` and
  `idiot assertion fetch model`;
- per account: validation-set names, from `idiot assertion list
  validation-set` and `idiot assertion fetch validation-set`.

Recording SHALL be best-effort and private, as the snap cache's is. A
listing SHALL replace that brand's or account's names, and a fetch SHALL
add one.

`idiot __complete` SHALL make no network request. For `idiot assertion
fetch` it SHALL offer:
- **after `account-key`:** the names of this machine's keys (`snap
  keys`), and the cached signing-key names of the active store's brand;
- **after `model`:** the brand forms `fetch` accepts, each with a
  trailing `/`: the saved credentials' cached account IDs, the saved
  credentials' names, and the saved stores whose brand has been looked
  up. Then, after `<brand>/`, that brand's cached model names;
- **after `validation-set`:** the cached `<account-id>/<name>` pairs,
  the credential in use's account first.

#### Scenario: Models after a listing
- **WHEN** `idiot store models` has listed `nas` and `ls-demo` for the brand of saved store `iot`, and it runs `idiot __complete assertion fetch model iot/`
- **THEN** stdout is `iot/ls-demo` and `iot/nas`

#### Scenario: Keys by name
- **WHEN** `snap keys` lists `brand-key` and `idiot store signing-keys` has listed `serial-key` for the active store's brand, and it runs `idiot __complete assertion fetch account-key ''`
- **THEN** stdout is `brand-key` and `serial-key`

#### Scenario: Validation sets seen
- **WHEN** `idiot assertion list validation-set` listed `kiosk-set` for account `abcDEF123`, and it runs `idiot __complete assertion fetch validation-set ''`
- **THEN** stdout includes `abcDEF123/kiosk-set`

#### Scenario: Nothing seen yet
- **WHEN** nothing has been recorded and it runs `idiot __complete assertion fetch model ''`
- **THEN** stdout has only the saved credentials' brand forms, and no request is made
