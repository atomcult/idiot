## 1. Saved names validated on every read

- [x] 1.1 In `share/stores.sh` `require_store`, call `validate_store_name "${1}"` first; in `share/creds.sh` `require_cred`, call `validate_cred_name "${1}"` first. Update both header comments. Verify: `idiot store remove ../auth/x`, `idiot store use ../auth/x`, `idiot auth remove .store.x` and `idiot auth export ../stores/x` each fail with the invalid-name error, and the target files are untouched.
- [x] 1.2 Add a new offline check file `tests/bare-host.d/auth` (fake credentials built as in `tests/bare-host.d/expiry`), register it in `tests/bare-host`'s check list and header, and cover:
  - `auth export <name>` to stdout (the file's exact bytes) and `-f <file>` (mode 0600 under `umask 022`);
  - `auth remove .store.<name>` and `auth export ../stores/<name>` refused, nothing touched;
  - `store remove ../auth/<name>` and `store use ../auth/<name>` refused, the credential still there and `UBUNTU_STORE_ID` unchanged.

  Verify: bare-host in a `local:` container, or ask the user.
- [x] 1.3 Add to `tests/bare-host.d/store` the refusals of `store add ../x <id>` (nothing written) and `store add <existing> <id>` (ID unchanged). Verify: bare-host in a `local:` container, or ask the user.
- [x] 1.4 Run `make check` until it passes, then commit: `fix(store,auth): validate saved store and credential names on every use`.

## 2. Not shown versus failed

- [x] 2.1 In `tools/idiot-store/src/cmd/query.rs` (`run_info`, `run_tracks`) and `cmd/metrics.rs`, return code 4 (`StoreError::NotFound`'s) for a snap the lookup doesn't find, keeping the `<snap>: not found in this store` message. Add a unit test that the not-found failure's code is 4. Fix the exit-status header in `src/main.rs` (4 is not found for `assertion`, `info`, `tracks` and `metrics`). Verify: `cargo test -p idiot-store`.
- [x] 2.2 `cmd/store/channels` and `cmd/store/tracks`: keep the helper's stderr in a temp file (removed on exit). Map exit 4 to the existing "doesn't show <snap> to you" message, 2 to the rejected-credential message the other store commands use, and anything else to the helper's first stderr line (`idiot-store: ` stripped). Verify: with the network blocked in the bare-host container (or `https_proxy=http://127.0.0.1:9`), `idiot store channels hello` fails with a network error, not "doesn't show".
- [x] 2.3 `cmd/store/metrics`: replace the `3)` grep with a `4)` case. `share/assertion.sh` `as_lookup`: test `_al_rc -eq 4` instead of grepping (its comment too). Verify: grep finds no `not found in this store` in `cmd/` or `share/`; the existing assertion-writer bare-host checks for an unknown snap still pass.
- [x] 2.4 `cmd/store/browse` `_list`: keep the search's stderr in a temp file and show its first line on failure, as `cmd/store/search` does. Verify: with the network blocked, `idiot store browse --search hello --tsv` fails with the network message.
- [x] 2.5 Add to `tests/bare-host.d/store`, with the store unreachable (a proxy to a closed port for that one command): `store channels hello` and `store tracks hello` fail without saying "doesn't show". When the container reaches the store, `store tracks zzz-no-such-snap` does say it. Verify: bare-host in a `local:` container, or ask the user.
- [x] 2.6 Run `make check` until it passes, then commit: `fix(store): tell a snap the store doesn't show from a store error`.

## 3. Channels as snapd reads them

- [x] 3.1 Add `store_channel` to `share/stores.sh` with the rule of idiot-store's `normalise_channel` (header comment naming it, to keep them in step). Use it in `cmd/store/check` and in `cmd/store/browse`'s `--channel`, where a bare `*` stays `latest/*`. Verify: `idiot store check hello --channel 2.0` reports `2.0/stable`; `--channel edge/fix` reports `latest/edge/fix`.
- [x] 3.2 Add bare-host checks in `tests/bare-host.d/store`: the header line of `store check hello --channel 2.0` names `2.0/stable`, and of `--channel beta` names `latest/beta`. Verify: bare-host in a `local:` container, or ask the user.
- [x] 3.3 Say how a channel is read in `cmd/store/check`'s and `cmd/store/browse`'s `--channel` help and in `skills/using-idiot/references/commands.md`. Verify: `idiot store check --help`.
- [x] 3.4 Run `make check` until it passes, then commit: `fix(store): read a bare track as <track>/stable`.

## 4. auth status

- [x] 4.1 `cmd/auth/status`: parse every argument (`--refresh`, `--cached`, `--cred <name>`, and refuse anything else with the usage). With `--cred`, use `query_cred` and `whoami --file`, caching under that name. Without it, use `UBUNTU_STORE_AUTH`, else `SNAPCRAFT_STORE_CREDENTIALS`. Write the cache only when `${IDIOT_AUTH_DIR}/<name>` exists. Update the help and header. Verify: `idiot auth status --cred ci` with `work` active shows `ci`'s account; `idiot auth status work` fails with the usage.
- [x] 4.2 Before using a cache entry, read the expiry (`read_expiry`, else the cached `expires:` line). When it has passed, remove the entry, then with `--cached` say the credential has expired and exit 2, else fetch. Verify: the bare-host check in 4.4.
- [x] 4.3 In `cmd/auth/use` and `cmd/auth/remove`, make the picker preview `status [--cached] --cred {}`, with no credential exported into its environment. Where store commands suggest `idiot auth status` for a rejected `--cred` credential, suggest `idiot auth status --cred <name>`. Verify: `idiot auth use` preview shows each credential's cached status; grep finds no `SNAPCRAFT_STORE_CREDENTIALS="$(cat` in `cmd/`.
- [x] 4.4 Add to `tests/bare-host.d/auth`:
  - a credential imported with an expiry in the past and a hand-written cache entry: `auth status --cached --cred <name>` exits 2, says expired, and the entry is gone;
  - `auth status --cred ../x` is refused;
  - with only `UBUNTU_STORE_AUTH` set, `auth status --cached` doesn't say `Not logged in`.

  Verify: bare-host in a `local:` container, or ask the user.
- [x] 4.5 Document `--cred` in README.md's credentials section and `skills/using-idiot/references/commands.md`. Verify: grep for `auth status --cred` in both.
- [x] 4.6 Run `make check` until it passes, then commit: `fix(auth): auth status takes --cred and reports an expired cache`.

## 5. Removing the active one, and status for scripts

- [x] 5.1 `cmd/store/remove`: when the name is `IDIOT_ACTIVE_STORE`, call `require_wrapper` before deleting, then `emit_store_unset` and say the global store is active. `cmd/auth/remove`: the same with `IDIOT_ACTIVE_CRED`, `emit_cred_logout`, and say no credential is active. Verify: through the wrapper, removing the active store leaves `UBUNTU_STORE_ID` unset; removing another leaves it set.
- [x] 5.2 `cmd/store/status`: print the ID or `global` on stdout with `stdout_colors`. `cmd/store/list`: mark the active saved store `*`, and accept `--tsv` without `--account` (active, name, ID on stdout; nothing when none saved). Keep refusing `--cred` without `--account`. Update the help. Verify: `idiot store status | cat` prints the ID with no escape codes; `idiot store list --tsv` prints the rows.
- [x] 5.3 Add to `tests/bare-host.d/store`:
  - `store status` on stdout, active and global;
  - `store list --tsv` with two stores, one active;
  - `store remove` of the active store unsets both variables;
  - `store remove` of another one doesn't.

  Add to `tests/bare-host.d/auth`: `auth remove` of the active credential unsets all four variables and writes no whoami cache for it afterwards (`auth status --cached`). Verify: bare-host in a `local:` container, or ask the user.
- [x] 5.4 Update README.md and `skills/using-idiot/references/commands.md`: `store status` on stdout, `store list --tsv`, and removing the active one deactivating it. Verify: grep for `store list --tsv` in both.
- [x] 5.5 Run `make check` until it passes, then commit: `feat(store): store status and store list --tsv on stdout; deactivate a removed store or credential`.

## 6. Same-named stores in a partial snap list

- [x] 6.1 In `share/stores.sh`, add `store_same_name <id>` reading idiot-store account's lines on stdin: it prints the IDs of the other `store` rows with the display name of `<id>`'s row. In `store_snap_list`, take the global store's display name from the `ubuntu` row (fallback `Global`) and set `store_snap_ambiguous` from `store_same_name`; `store snaps` then says on stderr that the list may hold those stores' snaps, naming each with `store_label`. Verify: in `sh`, with `IDIOT_ROOT` set to the tree, source `share/common.sh` and `share/stores.sh` and pipe `tools/idiot-store/src/testdata/store/account.json`-shaped `store` lines (two rows sharing a name) to `store_same_name`: it prints the other ID, and nothing for a unique name.
- [x] 6.2 Run `make check` until it passes, then commit: `fix(store): warn when a partial snap list can't tell two stores apart`.
