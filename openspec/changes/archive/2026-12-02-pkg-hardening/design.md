## Context

`share/pkg.sh`:
- `pkg_lock` is a `mkdir` lock with a pid file written after the
  `mkdir`. A lock with no readable pid, or a dead one, is taken over by
  `rm -rf` and `mkdir` again. `pkg_locked` (for `idiot clean`) reads the
  pid and runs `kill -0`.
- `PKG_LOCAL_IDX` is one fixed path, `${IDIOT_PKG_CACHE}/local.idx`.
  `pkg_name_args` truncates it and `pkg_resolve` deletes it, and
  `cmd/pkg/show` calls both without the lock.
- `pkg_fetch_list` verifies `InRelease` with `pkg_verify`, then refuses a
  `Date` older than the last verified copy's. It is used for Ubuntu's
  pockets (`pkg_refresh`), for sources (`pkg_refresh`, `source add`) and
  for other series' pockets (`pkg_series_lists`, `inspect snap
  --packages`).
- `pkg_verify` runs `gpgv --status-fd 1` and takes the last field of the
  first `[GNUPG:] VALIDSIG` line.

## Goals / Non-Goals

**Goals:**
- No window in which two commands both hold the lock.
- An `InRelease` from another suite, an expired one, or one signed only
  by an expired or revoked key is never used.

**Non-Goals:**
- https for the Ubuntu archive. The signature, the suite and the date
  checks are what apt relies on, and ports.ubuntu.com and snapshot fetches
  stay as they are.
- Locking `inspect snap --packages`' `series/` lists. They are a separate
  directory that `pkg_refresh` never touches.

## Decisions

**`flock` instead of a mkdir lock.**
`pkg_lock` opens `${IDIOT_PKG_DIR}/.lock` on a spare descriptor
(`exec 9>>…`) and runs `flock -n 9`. On success it writes `$$` into the
file, truncating it first. On failure it reads the pid for the message.
- The kernel drops the lock when the process ends, so the takeover code
  and its message go.
- `pkg_locked` runs `flock -n` on the same file in a subshell: it
  succeeds (the file is locked) when that fails.
- A leftover `lock/` directory from an older idiot is removed while the
  new lock is held.
- Child processes (dpkg-deb, patchelf, gpgv) inherit descriptor 9. That
  is harmless: they end before the command does. `idiot run` never runs
  under the lock.

Alternatives:
- Writing the pid before the lock is visible (a temporary directory
  renamed into place). Takeover of a stale lock still races, because two
  commands can both decide it is stale.
- `ln -s <pid> lock`. It is atomic, but has the same takeover race.

`flock` is in util-linux, which every Ubuntu classic install and the
core24/core26 bases have. pkg commands are host commands, so it is the
host's. `require flock` gives the usual error elsewhere.

**A local index per command.**
`pkg_name_args` makes `PKG_LOCAL_IDX` with `mktemp` under
`${IDIOT_PKG_CACHE}`, and it is removed on exit. The trap it needs is
combined with the lock's trap.

**The suite check sits in `pkg_fetch_list`, after verification.**
`pkg_fetch_list` already knows the suite it asked for (`$3`) and whether
the list is Ubuntu's (`$6` is empty) or a source's. A new
`_pkg_release_for <Release> <suite> <ubuntu|source>` reads `Suite`,
`Codename` and `Valid-Until` from the verified text and prints why it
doesn't match (nothing when it does). Its result goes to
`_pkg_refresh_failed` like the other reasons.
- Ubuntu needs `Suite` to match exactly. Its `Codename` is the series
  (`resolute`) for every pocket, so it says nothing about the pocket.
- A source gets apt's rule, `Suite` or `Codename`. Some third-party
  repositories (for example Tailscale's) publish only `Codename`.
- `source add` already runs `pkg_fetch_list` before writing anything, so
  a source added with a suite that doesn't match is refused there too.

**Signatures are judged one by one.**
`pkg_verify` splits gpgv's status output at each `NEWSIG`. A signature
counts only when its block has `GOODSIG` and `VALIDSIG`, and none of
`EXPSIG`, `EXPKEYSIG`, `REVKEYSIG`, `BADSIG` or `ERRSIG`. The function
prints the primary-key fingerprint (the last `VALIDSIG` field) of each
counting signature.
- With `$4`, one of them must equal it.
- Without `$4` (Ubuntu's, and `source add` finding the key), the first
  counting one is printed.

gpgv's non-zero exit still fails, as now. The parsing is a function of
its own (`_pkg_good_sigs`, status text on stdin), so fixture status lines
can test it without keys.

Why status lines rather than gpgv's exit status: GnuPG's `DETAILS` says
`VALIDSIG` comes "similar to GOODSIG, EXPSIG, EXPKEYSIG, or REVKEYSIG",
and doesn't say gpgv fails for the last three. This is defensive. apt
parses the same lines for the same reason.

## Risks / Trade-offs

- **A host without `flock`** (a minimal non-Ubuntu distribution).
  → `require flock` names it, and util-linux is near-universal. pkg is
  snap-only and mostly used on Ubuntu.
- **A source whose `Suite` and `Codename` both differ from the suite
  it was added with** (a repository renamed its suite) stops refreshing.
  → It is said on every refresh, and doctor's "no verified index" check
  still applies. The fix is to remove and re-add the source.
- **Ubuntu adds `Valid-Until` to `-updates`.** Then a device that hasn't
  refreshed for a long time can't use its last verified copy.
  → That copy stays usable: only a newly fetched `InRelease` is checked.
  The check runs before replacing, never on the kept copy.
