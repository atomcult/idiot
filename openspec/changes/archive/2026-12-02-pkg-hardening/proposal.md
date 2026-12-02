# Proposal

## Why

idiot pkg trusts what it fetches only as far as its checks go, and three
of them have gaps:
- **The lock.** `pkg_lock` makes `lock/`, then writes `lock/pid`. A second
  command that finds the directory before the pid is written sees no pid,
  takes the lock over, and both change the prefix at once. Separately,
  `pkg show` takes no lock but truncates and then deletes the shared
  `local.idx`, so a `pkg show` during `pkg install ./tool.deb` can make
  that install resolve without its local package.
- **Which suite was signed.** The archive is fetched over plain http, and
  idiot checks an `InRelease`'s signature and that its `Date` isn't older
  than the last one verified, but not its `Suite` or `Codename`. A signed
  `resolute-proposed` (or another series') `InRelease` with a newer
  `Date`, served in place of `resolute-updates`, passes, and its packages
  are installed as updates. apt refuses this.
- **Which signatures count.** `pkg_verify` takes the first `VALIDSIG`
  status line from gpgv. GnuPG's `DETAILS` (shipped in
  `/usr/share/doc/gnupg`) says `VALIDSIG` is emitted alongside `EXPSIG`,
  `EXPKEYSIG` or `REVKEYSIG`, so a signature by an expired or revoked key,
  or an expired signature, gives a `VALIDSIG` line too. Whether gpgv then
  exits 0 isn't documented there, so idiot shouldn't rely on it. With
  several signatures, the first `VALIDSIG` may also not be the one whose
  fingerprint a source recorded.

## What Changes

- **One pkg command at a time, for real.** The lock becomes a `flock` on
  a file in the package prefix, held for the command's life and released
  by the kernel when the process ends, so there is no window and no stale
  lock to take over. The pid is still written into it, for the "another
  idiot pkg command is running (pid N)" message and for `idiot clean`.
- **`pkg show` and `pkg install` keep their local packages apart.** Each
  command's local `.deb` index lines go to a file of its own, removed when
  the command ends.
- **The suite is checked.** A verified `InRelease` is used only when it
  is for the suite asked for:
  - Ubuntu's: its `Suite` SHALL be that suite (`resolute-updates`,
    `resolute-security`, or for `inspect snap --packages`, the series'
    pockets).
  - A source's: its `Suite` or its `Codename` SHALL be the source's suite,
    as apt checks; one with neither field is accepted.
  - A `Valid-Until` date, when present, SHALL not have passed. (Ubuntu's
    pockets have none today; some sources do.)
  A mismatch is treated like a failed signature: said on stderr, the last
  verified copy kept.
- **Only good signatures count.** A signature counts only when gpgv
  reports it `GOODSIG` with a `VALIDSIG`; `EXPSIG`, `EXPKEYSIG`,
  `REVKEYSIG`, `BADSIG` and `ERRSIG` don't. For a source, one counting
  signature SHALL be by the recorded key (primary-key fingerprint), not
  merely the first one listed.

Nothing changes on stdout or in the eval file. The lock needs the host's
`flock` (util-linux): it is in core24's and core26's base, and on every
Ubuntu classic install. It runs host-side, like gpgv, so the snap doesn't
stage it; a host without it fails naming it.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `pkg`:
  - "Where packages come from" gains the suite, `Valid-Until` and
    signature-status checks.
  - New requirement "One change at a time": the lock, and `pkg show`
    not disturbing a running install.

## Impact

- `share/pkg.sh`: `pkg_lock`, `pkg_unlock`, `pkg_locked` (flock);
  `pkg_name_args` and `pkg_resolve` (a per-command local index);
  `pkg_fetch_list` (suite and `Valid-Until` checks after verification);
  `pkg_verify` (status parsed per signature).
- `share/clean.sh` and `cmd/clean`: `pkg_locked` keeps working with the
  new lock.
- `tests/bare-host.d/pkg`: concurrent commands, an expired-signature and
  wrong-suite fixture check.
- `skills/using-idiot/references/commands.md`: a line on the checks.
