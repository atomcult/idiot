# Tasks

## 1. Saving a renewed credential in idiot-store

- [x] 1.1 `credential::save_renewed(path, fresh)`: compare the roots, write `.<name>.renew.<pid>.<seq>` 0600 beside it, fsync, give it the old mtime, rename; on any failure remove the temp file and return quietly
- [x] 1.2 The run's save target (set by `resolve`); every renewal goes through `query::refresh_at`, which saves after a successful refresh (covers `query::send`, `download_status`, `explore::send_shared` and download's redirect)
- [x] 1.3 Resolve the credential in one place: `--file` (save to it), else `UBUNTU_STORE_AUTH` with `IDIOT_STORE_SAVED` (same root: use the file's credential and save to it; else ignore the file); whoami and the cmd layer use it
- [x] 1.4 Tests: a renewal saved (content, 0600, mtime kept, no temp file left); another login or a non-credential untouched; two saves at once leave a whole credential; the active credential's file chosen only for the same root. A failed or absent renewal never reaches the save (it's after `refresh_at`'s success), so that's covered by construction, not a server stand-in
- [x] 1.5 `make check`, then commit `feat(store): keep a renewed credential in its saved file`

## 2. The active credential's saved file

- [x] 2.1 `share/creds.sh`: export `IDIOT_STORE_SAVED` (the command's process only) when `UBUNTU_STORE_AUTH` is set and `IDIOT_ACTIVE_CRED` names a saved file; unset it otherwise. Done when creds.sh loads, not in `query_cred`: many commands call idiot-store with `UBUNTU_STORE_AUTH` without `query_cred`
- [x] 2.2 `tests/unit/store-saved.sh`: creds.sh sets and clears `IDIOT_STORE_SAVED` as it should; nothing about it reaches the eval file
- [x] 2.3 CLAUDE.md (idiot-store's credentials note) and the using-idiot skill: renewed credentials are saved
- [x] 2.4 `make check`, then commit `feat(auth): renew the active credential into its saved file`

## 3. Verify

- [x] 3.1 `make test` passes
- [x] 3.2 With Lauren's go-ahead, on her machine: `idiot auth status --refresh --cred admin` once (it renews and saves), then again: no SSO request, and `auth list --tsv` still shows the account current
- [x] 3.3 `openspec validate --all`
