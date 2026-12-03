# Tasks

## 1. auth list: stale accounts and why a lookup failed

- [x] 1.1 `cmd/auth/list --tsv`: print a stale cached account with `stale` as a fifth field, and an empty fifth field for a current one
- [x] 1.2 `--fetch`: look up missing and stale accounts. On failure keep the stale account and set field 5 to `rejected` (idiot-store exit 2) or `store error`; cache only successes; never print idiot-store's stderr
- [x] 1.3 `tests/unit/auth-list.sh`: current, stale, rejected and store-error lines, using a stub idiot-store on PATH (no network)
- [x] 1.4 Update `cmd/auth/list --help` and the using-idiot skill's auth notes for the fifth field
- [x] 1.5 `make check`, then commit `feat(auth): say when a listed account is stale or couldn't be looked up`

## 2. Account menus keep every login

- [x] 2.1 draft.rs `account_choices`: list `stale` accounts labelled `not checked`, and empty ones as non-choosable `account unknown — <reason>` entries; picking one says to run `idiot auth status <name>` (or `idiot auth add <name>` after `rejected`)
- [x] 2.2 draft.rs tests: two logins for one account both listed; unknown not choosable; stale marked
- [x] 2.3 `share/assertion.sh` `as_pick_account`: the same rows in fzf (unknown ones shown with their reason; picking one is refused and asked again); offered when more than one unexpired login is listed and at least one is choosable
- [x] 2.4 `as_account_id`: fall back to a stale cache when the store can't say, with a stderr note that it wasn't checked
- [x] 2.5 Find why `admin`'s whoami fails. Both logins failed, and the cause was idiot's: idiot-store's whoami treated an expired discharge as rejected instead of refreshing it with SSO and asking again, as `query::send` does for every other store query. whoami now goes through `query::send`
- [x] 2.6 `make check`, then commit `fix(assertion): list every saved login in the account menus`

## 3. Optional snaps and the sheet's redundancies

- [x] 3.1 A model snap row: `*` after an optional snap's name; type left out when it equals the name
- [x] 3.2 Snaps heading: drop `a: add`
- [x] 3.3 Left pane title: only `* optional`
- [x] 3.4 Detail pane: a header's value only when the row cuts it short or it is a list; drop "Set when writing; not edited here."; for a snap, skip the fields its row shows (show ID, a model snap's presence, raw fields)
- [x] 3.5 `?` help built per type (no snap keys for system-user or confdb types; the type's account header; `invalid` only for a validation set)
- [x] 3.6 draft.rs tests: optional snap marked, nothing said twice, help for system-user; update tests that expect the old title or detail text
- [x] 3.7 `make check`, then commit `feat(assertion): mark optional snaps in the draft sheet, say each thing once`

## 4. Plain mode

- [x] 4.1 `as_account_headers`: stop asking for `authority-id`; take it from `--set`, the file being edited, else brand-id/account-id
- [x] 4.2 `as_model_kind`: "Ubuntu Core or Classic model (core/classic)" and "answer core or classic" wording with Classic capitalised
- [x] 4.3 Test that authority-id isn't asked and follows brand-id (`tests/unit/pick-account.sh`: bare-host has no terminal plain-mode prompt sequences to change)
- [x] 4.4 `cmd/assertion/new` help and the using-idiot skill: authority-id isn't asked for
- [x] 4.5 `make check`, then commit `feat(assertion): plain mode takes authority-id from the brand`

## 5. Verify

- [x] 5.1 `make test` passes
- [ ] 5.2 After Lauren rebuilds the snap: bare-host assertion-writer on `local:`
- [x] 5.3 `openspec validate --all`
