# Design

## Context

idiot-store gets a credential in one of two ways (`CredArgs`):
`--file <path>` (a saved login, from `--cred`), or `UBUNTU_STORE_AUTH`
(the active credential, which `idiot auth use` exports together with
`IDIOT_ACTIVE_CRED`, its name). About 47 sh call sites build
`${query_file:+--file "${query_file}"}` from `query_cred`. Renewal happens
in four places: `query::send`, `query::download_status`,
`explore::send_shared` (threads sharing one renewal per run) and the
download redirect in `download.rs`. Each replaces the credential held in
`Auth` or `SharedAuth`, and nothing outlives the process.

`auth list --tsv` treats a `whoami` cache older than the credential file
as stale, which is why a rewrite has to keep the modification time.

## Goals / Non-Goals

**Goals:**
- One renewal per lapsed discharge, not one per command.
- A saved credential is never left partial, widened or replaced by
  another account's.

**Non-Goals:**
- Updating the expiry record. Renewal changes only the discharge, and
  the record is the earliest caveat expiry. Store discharges carry no
  expiry caveat in practice, so the record comes from the root and
  doesn't move. A discharge that did carry one would leave the record
  early, which errs on the safe side.
- Updating `UBUNTU_STORE_AUTH` in the user's shell (it would need the
  eval file, which helpers never write). The saved file is preferred
  instead.
- Credentials given only through the environment with no saved file.
  They still renew per process, as today.

## Decisions

- **The save target lives in `Auth`/`SharedAuth`**, as
  `save_to: Option<PathBuf>`, set by the command layer when it resolves
  the credential. The four renewal points call one function,
  `credential::save_renewed(path, &fresh)`, after a successful refresh.
  The alternative was saving at each command's end, which would mean
  about 20 call sites and is easy to miss.
- **Atomic write with mtime kept.** Read the old file's mtime, write
  `<dir>/.<name>.renew.<pid>` with mode 0600 (created with
  `OpenOptions::mode(0o600)`, so it's never wider), fsync, set its
  mtime to the old one, then rename it over the file. A leading dot
  keeps the half-written file out of `auth list` and pickers, which skip
  dot files (as for `.store.*` and `.expires.*`). If a step fails, the
  temp file is removed and the command goes on with the renewed
  credential in memory. A failed save is not an error, just one more
  renewal next time.
- **Same root, or don't touch it.** Before saving, decode the file and
  compare its root macaroon with the in-use credential's. That holds for
  `--file` (unless the file changed meanwhile, for example after an
  `auth add` with the same name, in which case it's skipped) and decides
  the active-credential case.
- **The active credential's file reaches idiot-store as
  `IDIOT_STORE_SAVED`**, exported by `query_cred` in the command's own
  process when it chooses `UBUNTU_STORE_AUTH` and `IDIOT_ACTIVE_CRED`
  names an existing file in `IDIOT_AUTH_DIR`. This needs no change at
  the 47 call sites. When it's set and no `--file` is given, idiot-store
  reads the file. If its root matches the environment's, it uses the
  file's credential (the fresher discharge) and saves to it; otherwise
  it ignores the file. It's a path, never a credential, and it's never
  written to the eval file.
- **Tests without the network**: `query::refresh_at` already takes an
  endpoint. A local one-request server stands in for the store's 401 and
  SSO's refresh, so the tests can cover a saved file with its mode,
  mtime and content, a mismatched root left alone, a failed refresh
  writing nothing, and two concurrent saves leaving a valid file.

## Risks / Trade-offs

- [A command overwrites a credential a concurrent `auth add` just
  saved] → The root comparison happens right before the rename. The
  window is a few milliseconds, and the losing credential is still the
  same account's (same root), so nothing is lost.
- [`snap` or other tools also read the saved file] → They read whole
  files, and the rename is atomic, so they see the old or the new
  credential, both valid.
- [mtime kept means "file changed" can't be told from mtime] → That's
  intended: the content changed only in a way that doesn't affect the
  account. The account check only cares about re-logins.
