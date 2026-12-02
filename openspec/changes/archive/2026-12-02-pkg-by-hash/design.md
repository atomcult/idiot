## Context

`pkg_fetch_list` (`share/pkg.sh`) fetches `dists/<suite>/InRelease`,
verifies it with `pkg_verify`, and refuses one older than the last
verified copy. Then, for each component, it reads the `Packages.xz`
SHA256 from the `Release` text and either reuses the cached copy (same
hash) or runs `idiot-fetch <url>/dists/<suite>/<comp>/binary-<arch>/Packages.xz
<file> --sha256 <hash>`. `idiot-fetch` exits 2 for not found, 3 for a
network error, and 4 for a hash mismatch. Any failure drops the whole
suite (`_pkg_refresh_failed`), keeping the last verified copy if there is
one.

The Ubuntu archive publishes the new `Packages.xz` at its plain path and
then the new `InRelease`, or serves them from mirrors and caches that
update at different times. Either way, a plain-path fetch can return a
newer index than the `InRelease` that was verified. The archive also
keeps each index under `…/binary-<arch>/by-hash/SHA256/<hash>` for a
while after a republish, and says so with `Acquire-By-Hash: yes` in the
`InRelease`. That is the mechanism apt uses. On 2026-12-02, the archive,
ports and the deadsnakes PPA all had `Acquire-By-Hash: yes`.

## Goals / Non-Goals

**Goals:**
- A refresh never drops a suite because the archive republished
  mid-refresh, when the archive offers by-hash.
- Keep every existing check: the signature, the no-replay date, and the
  SHA256 from the verified `InRelease`.

**Non-Goals:**
- Retrying a whole suite (re-fetching `InRelease`) after a mismatch.
  With by-hash it isn't needed for Ubuntu or PPAs, and a source without
  by-hash keeps today's behaviour.
- `.deb` downloads: pool paths are immutable, so they already can't
  race.
- Diff indexes (`Packages.diff`), or other compressions.

## Decisions

**Read `Acquire-By-Hash` from the verified `Release` text.** It's read
from `${_pf_new}/Release`, the signed content after `pkg_verify`, not
from the raw download, so an unsigned header can't steer the URL. The
test is `awk '/^Acquire-By-Hash: *yes *$/ { f = 1 } END { exit !f }'`
anywhere in the file. Ubuntu's `Release` puts the field after the
checksum lists, and a checksum line always starts with a space, so a
line starting `Acquire-By-Hash:` can only be the field itself.

**Build the by-hash path from the component's directory.**
`<comp>/binary-<arch>/by-hash/SHA256/<hash>`, which is
`dirname "${_pf_path}"` plus `by-hash/SHA256/${_pf_want}`. The hash comes
from the verified `Release` and is checked by awk to be 64 hex digits
before it goes into a URL.

**Fall back to the plain path only on "not found".** If `idiot-fetch`
exits 2 for the by-hash URL, idiot fetches the plain path once with the
same `--sha256`. Any other exit code (network, mismatch) fails as today:
a network error would fail the plain path too, and a by-hash mismatch is
a real integrity failure. This handles a mirror that copies `InRelease`
but not the by-hash tree, without weakening anything.

**No message changes.** The by-hash fetch is an internal detail. When it
still fails, the existing "its package lists didn't check out" message
applies.

The change is in sh: one function, a URL choice. It needs no Rust
change, because `idiot-fetch` already takes any URL and a `--sha256`.

## Risks / Trade-offs

- [A mirror says by-hash but prunes the old hash quickly] → the fallback
  to the plain path covers a missing file, and the hash check still
  guards the result.
- [Different URLs for a caching proxy] → by-hash URLs are what apt
  requests too, so proxies already handle them. They're content-addressed,
  so they cache better than the plain path.
- [Can't reproduce the republish race on demand] → the logging-stub
  check confirms the by-hash URLs are what idiot requests, and the
  bare-host `pkg` check runs against the real archive.
