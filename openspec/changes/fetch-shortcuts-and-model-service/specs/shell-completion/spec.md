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
- **after `model`:** `<name>/<model>` for each cached model of a
  brand, or `<name>/` for a brand with none cached. `<name>` is a name
  `fetch` accepts for the brand: a saved credential's name (for its
  cached account), a saved store whose brand has been looked up, or
  otherwise the brand's account ID (a brand seen only through `fetch`,
  such as `canonical`);
- **after `validation-set`:** the cached `<account-id>/<name>` pairs.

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
- **WHEN** nothing has been recorded, credential `work` is saved with a cached account, and it runs `idiot __complete assertion fetch model ''`
- **THEN** stdout is `work/`, and no request is made
