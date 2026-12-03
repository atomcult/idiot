# Proposal

## Why

When a credential's SSO discharge has lapsed, every store request from
idiot-store renews it with Ubuntu SSO and asks again (since 77c3be5,
whoami too). The renewed credential only lives in that process, so once
a saved credential's discharge lapses, every later authenticated command
renews again. A draft sheet session runs several idiot-store processes
(the background lookups, the snaps, channels and account menus, whoami),
and each one pays an extra round trip to SSO. snapcraft and snapd both
keep the renewed credential.

## What Changes

- idiot-store saves a renewed credential back to the saved credential
  file it was read from:
  - written atomically: a new 0600 file beside it, then renamed over it;
  - the file keeps its modification time, so a cached account status
    (`whoami` cache) doesn't turn stale (see `auth list --tsv`);
  - only the discharge changes, and only when the store asked for a
    renewal and SSO gave a new discharge. The file isn't touched in any
    other case, and nothing is written when the renewal fails.
- The active credential (`UBUNTU_STORE_AUTH`, exported by `idiot auth
  use`) is matched with its saved file when `IDIOT_ACTIVE_CRED` names
  one. When the file holds the same root macaroon, idiot-store uses the
  file's credential (whose discharge may be fresher than the
  environment's) and saves a renewal to it. When it holds a different one
  (`UBUNTU_STORE_AUTH` changed by hand), the file is neither read nor
  written.
- No credential is ever printed, logged or passed on a command line.
  The path reaches idiot-store as `--file` or as an environment variable
  set for that process only.

stdout and the eval file: unchanged. No new runtime dependencies.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `auth`: a new requirement, "Renewed credentials are kept", and
  "Private credential files" covers the rewritten file.

## Impact

- `tools/idiot-store`: `Auth` and `SharedAuth` carry where to save;
  `query::send`, `download_status`, `explore::send_shared` and download's
  redirect save after a renewal; the credential is resolved in one place
  from `--file`, or from `UBUNTU_STORE_AUTH` plus the active saved file.
- `share/creds.sh` `query_cred`: for the active credential, exports the
  saved file's path to idiot-store's environment (the command's own
  process, never the user's shell).
- Tests: idiot-store unit tests (atomic write, mode, mtime kept, root
  mismatch ignored, renewal failure writes nothing) with a local SSO
  stand-in; `tests/unit/` for `query_cred`.
